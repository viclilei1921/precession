use std::{
  path::PathBuf,
  sync::{Arc, Mutex},
};

use std::fs::read_to_string;

use rusqlite::Connection;

use super::constants::{DATA_DIR, DB_DIR, DB_HEADER, DB_SQLITE, KDF_M_KIB, KDF_P, KDF_T, MIN_PASSWORD_LEN};
use super::crypto::{create_dek, decrypt_dek};
use super::dto::DbStatus;
use super::error::DbError;
use super::migrate;
use super::storage::{create_db, open_db, remove_create_artifacts};

/// 已解锁的会话。只留当前这条连接。
struct Session {
  conn: Connection,
}

/// 进程级数据库句柄。
///
/// 解锁后的连接放在这里，跨 Tauri command 复用。`rusqlite::Connection` 不能并行使用，所以会话放在 `Mutex` 里。
#[derive(Clone)]
pub struct DbState {
  pub(super) dir: PathBuf,
  pub(super) sqlite: PathBuf,
  pub(super) header: PathBuf,
  session: Arc<Mutex<Option<Session>>>,
}

impl DbState {
  /// 目录是 `app_data_dir/data/db`。会话为空。
  ///
  /// # parameters
  ///
  /// * `app_data_dir`: 应用数据目录
  ///
  /// # returns
  ///
  /// * `DbState`: 数据库状态
  ///
  /// # examples
  ///
  /// ```rust
  /// use std::path::PathBuf;
  ///
  /// let db = DbState::new(PathBuf::from("test"));
  /// ```
  pub(crate) fn new(app_data_dir: PathBuf) -> Self {
    let dir = app_data_dir.join(DATA_DIR).join(DB_DIR);
    Self { sqlite: dir.join(DB_SQLITE), header: dir.join(DB_HEADER), dir, session: Arc::new(Mutex::new(None)) }
  }

  /// 获取库状态
  pub(super) fn status(&self) -> DbStatus {
    let exists = self.sqlite.exists() || self.header.exists();
    let unlocked = self.session.lock().expect("db session").is_some();
    DbStatus { exists, unlocked }
  }

  /// 校验密码后创建加密库，并留下解锁会话。失败时删掉本次留下的文件。
  ///
  /// 主要步骤:
  ///
  /// 1. 校验库是否存在
  /// 2. 校验密码
  /// 3. 创建加密库
  /// 4. 按注册顺序跑迁移
  /// 5. 创建会话
  /// 6. 返回结果
  ///
  /// # parameters
  ///
  /// * `password`: 密码
  /// * `password_confirm`: 确认密码
  ///
  /// # returns
  ///
  /// * `Ok(())`: 创建成功
  /// * `Err(DbError)`: 创建失败
  ///
  /// # errors
  ///
  /// * `DbError::AlreadyExists`: 库已存在
  /// * `DbError::PasswordEmpty`: 密码为空
  /// * `DbError::PasswordTooShort`: 密码太短
  /// * `DbError::PasswordMismatch`: 密码不匹配
  /// * `DbError::Internal`: 内部错误
  ///
  /// # examples
  ///
  /// ```rust
  /// use std::path::PathBuf;
  ///
  /// let db = DbState::new(PathBuf::from("test"));
  /// db.create("test-password", "test-password").expect("create");
  /// ```
  pub(crate) fn create(&self, password: &str, password_confirm: &str) -> Result<(), DbError> {
    // 校验库是否存在
    let DbStatus { exists, unlocked } = self.status();
    if exists || unlocked {
      return Err(DbError::AlreadyExists.note());
    }

    // 校验密码
    if password.is_empty() {
      return Err(DbError::PasswordEmpty.note());
    }
    if password.len() < MIN_PASSWORD_LEN {
      return Err(DbError::PasswordTooShort.note());
    }
    if password != password_confirm {
      return Err(DbError::PasswordMismatch.note());
    }

    let (m_kib, t, p) = (KDF_M_KIB, KDF_T, KDF_P);

    let (dek, header) = create_dek(password, m_kib, t, p)?;

    let conn = create_db(self, &dek, &header).map_err(|err| {
      remove_create_artifacts(self);
      err
    })?;

    drop(dek);

    // 跑迁移。失败时先关连接，再删掉本次留下的文件。
    if let Err(err) = migrate::apply(&conn) {
      drop(conn);
      remove_create_artifacts(self);
      return Err(err);
    }

    // 创建会话
    *self.session.lock().expect("db session") = Some(Session { conn });
    Ok(())
  }

  /// 用密码解开密钥头并打开数据库。
  ///
  /// 主要步骤:
  ///
  /// 1. 校验库是否存在
  /// 2. 校验是否已解锁
  /// 3. 读出密钥头
  /// 4. 解密密钥
  /// 5. 打开数据库
  /// 6. 按注册顺序跑迁移
  /// 7. 创建会话
  /// 8. 返回结果
  ///
  /// # parameters
  ///
  /// * `password`: 密码
  ///
  /// # returns
  ///
  /// * `Ok(())`: 解锁成功
  /// * `Err(DbError)`: 解锁失败
  ///
  /// # errors
  ///
  /// * `DbError::NotFound`: 库不存在
  /// * `DbError::AlreadyUnlocked`: 已解锁
  /// * `DbError::PasswordEmpty`: 密码为空
  /// * `DbError::PasswordTooShort`: 密码太短
  /// * `DbError::Io`: 读出密钥头失败
  /// * `DbError::WrongPassword`: 密码错误
  /// * `DbError::Internal`: 内部错误
  ///
  /// # examples
  ///
  /// ```rust
  /// use std::path::PathBuf;
  ///
  /// let db = DbState::new(PathBuf::from("test"));
  /// db.unlock("test-password").expect("unlock");
  /// ```
  pub(super) fn unlock(&self, password: &str) -> Result<(), DbError> {
    let DbStatus { exists, unlocked } = self.status();

    if !exists {
      return Err(DbError::NotFound.note());
    }
    if unlocked {
      return Err(DbError::AlreadyUnlocked.note());
    }
    if password.is_empty() {
      return Err(DbError::PasswordEmpty.note());
    }
    if password.len() < MIN_PASSWORD_LEN {
      return Err(DbError::PasswordTooShort.note());
    }

    let header = read_to_string(&self.header).map_err(|err| DbError::io("read key header", err))?;

    let dek = decrypt_dek(password, &header)?;

    let conn = open_db(&self.sqlite, &dek)?;

    drop(dek);

    migrate::apply(&conn)?;

    *self.session.lock().expect("db session") = Some(Session { conn });
    Ok(())
  }

  /// 丢掉进程内会话。不写锁定标记文件。
  ///
  /// 主要步骤:
  ///
  /// 1. 丢掉进程内会话
  /// 2. 返回结果
  ///
  /// # parameters
  ///
  /// # returns
  ///
  /// * `Ok(())`: 锁定成功
  /// * `Err(DbError)`: 锁定失败
  ///
  /// # errors
  ///
  /// * `DbError::Internal`: 内部错误
  ///
  /// # examples
  ///
  /// ```rust
  /// use std::path::PathBuf;
  ///
  /// let db = DbState::new(PathBuf::from("test"));
  /// db.lock().expect("lock");
  /// ```
  pub(crate) fn lock(&self) -> Result<(), DbError> {
    *self.session.lock().expect("db session") = None;
    Ok(())
  }

  /// 在已解锁的连接上执行一次操作。未解锁时返回 `Locked`。
  ///
  pub fn with_conn<T, E>(&self, work: impl FnOnce(&Connection) -> Result<T, E>) -> Result<T, E>
  where
    E: From<DbError>,
  {
    let session = self.session.lock().expect("db session");
    match &*session {
      Some(session) => work(&session.conn),
      None => Err(E::from(DbError::Locked.note())),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db_vault::constants::PROBE_VALUE;

  /// 创建临时目录和数据库状态
  fn setup() -> (tempfile::TempDir, DbState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let db = DbState::new(dir.path().to_path_buf());
    (dir, db)
  }

  /// 创建时校验密码
  #[test]
  fn create_rejects_bad_passwords() {
    let (_dir, db) = setup();
    assert!(matches!(db.create("", ""), Err(DbError::PasswordEmpty)));
    assert!(matches!(db.create("short", "short"), Err(DbError::PasswordTooShort)));
    assert!(matches!(db.create("12345678", "87654321"), Err(DbError::PasswordMismatch)));
  }

  /// 创建、解锁、锁定
  #[test]
  fn create_unlock_and_lock() {
    let (dir, db) = setup();

    // 创建
    db.create("test-password", "test-password").expect("create");
    assert!(db.status().exists);
    assert!(db.status().unlocked);

    // 校验探针
    let probe: String = db
      .with_conn(|conn| {
        conn.query_row("SELECT value FROM db_meta WHERE key = 'ok'", [], |row| row.get(0)).map_err(|_| DbError::Corrupt)
      })
      .expect("probe failed!!!!");
    assert_eq!(probe, PROBE_VALUE);

    let versions: i64 = db
      .with_conn(|conn| {
        conn.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| row.get(0)).map_err(|_| DbError::Internal)
      })
      .expect("migrations");
    assert_eq!(versions, 5);

    let journal_tables: i64 = db
      .with_conn(|conn| {
        conn
          .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('journal', 'journal_link')",
            [],
            |row| row.get(0),
          )
          .map_err(|_| DbError::Internal)
      })
      .expect("journal tables");
    assert_eq!(journal_tables, 2);

    let growth_tables: i64 = db
      .with_conn(|conn| {
        conn
          .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('growth', 'growth_measure')",
            [],
            |row| row.get(0),
          )
          .map_err(|_| DbError::Internal)
      })
      .expect("growth tables");
    assert_eq!(growth_tables, 2);

    let library_tables: i64 = db
      .with_conn(|conn| {
        conn
          .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('book', 'book_note')",
            [],
            |row| row.get(0),
          )
          .map_err(|_| DbError::Internal)
      })
      .expect("library tables");
    assert_eq!(library_tables, 2);

    // 校验sqlite文件
    let bytes = std::fs::read(&db.sqlite).expect("read sqlite failed!!!");
    assert_ne!(&bytes[..16], b"SQLite format 3\0");

    // 创建失败 - 库已存在
    assert!(matches!(
      db.create("test-password", "test-password"),
      Err(DbError::AlreadyExists)
    ));

    // 锁定
    db.lock().expect("lock failed!!!");
    assert!(db.status().exists);
    assert!(!db.status().unlocked);
    assert!(matches!(db.with_conn(|_conn| Ok::<(), DbError>(())), Err(DbError::Locked)));

    // 解锁失败 - 密码错误
    assert!(matches!(db.unlock("wrong-password"), Err(DbError::WrongPassword)));
    db.unlock("test-password").expect("unlock failed!!!");
    assert!(db.status().unlocked);

    // 重启 - 库已存在
    let restarted = DbState::new(dir.path().to_path_buf());
    assert!(restarted.status().exists);
    assert!(!restarted.status().unlocked);
    assert!(matches!(restarted.unlock("nope-nope"), Err(DbError::WrongPassword)));
  }
}
