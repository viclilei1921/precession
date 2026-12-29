use std::{
  fs,
  path::PathBuf,
  sync::{Arc, Mutex},
};

use rusqlite::Connection;

use super::constants::{DATA_DIR, DB_DIR, LIBRARY_DIR, OPEN_SQLITE};
use super::migrate;
use crate::db_vault::DbError;

/// 进程级明文库句柄。
///
/// 启动时打开，锁定加密库时不关闭。`rusqlite::Connection` 不能并行使用，所以连接放在 `Mutex` 里。
#[derive(Clone)]
pub struct OpenState {
  conn: Arc<Mutex<Connection>>,
}

impl OpenState {
  /// 打开或创建 `data/db/open.sqlite`，并跑明文迁移。
  ///
  /// 不执行 `PRAGMA key`。当前 SQLCipher 在不设密钥时按普通 SQLite 打开。
  ///
  /// # parameters
  ///
  /// * `app_data_dir`: 应用数据目录
  ///
  /// # returns
  ///
  /// * `OpenState`: 明文库状态
  ///
  /// # errors
  ///
  /// * `DbError::Io`: 建目录失败
  /// * `DbError::Internal`: 打开库或迁移失败
  pub(crate) fn open(app_data_dir: PathBuf) -> Result<Self, DbError> {
    let dir = app_data_dir.join(DATA_DIR).join(DB_DIR);
    fs::create_dir_all(dir.join(LIBRARY_DIR)).map_err(|err| DbError::io("open library dir", err))?;
    let sqlite = dir.join(OPEN_SQLITE);
    let conn = Connection::open(&sqlite).map_err(|err| DbError::internal("open sqlite", err))?;
    migrate::apply(&conn)?;
    Ok(Self { conn: Arc::new(Mutex::new(conn)) })
  }

  /// 在明文连接上执行一次操作。
  pub fn with_conn<T, E>(&self, work: impl FnOnce(&Connection) -> Result<T, E>) -> Result<T, E>
  where
    E: From<DbError>,
  {
    let conn = self.conn.lock().expect("open db");
    work(&conn)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn setup() -> (tempfile::TempDir, OpenState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let open = OpenState::open(dir.path().to_path_buf()).expect("open");
    (dir, open)
  }

  /// 启动后明文库文件和书库目录都在 `data/db/`。
  #[test]
  fn open_creates_sqlite_beside_vault_dir() {
    let (dir, _open) = setup();
    let db_dir = dir.path().join("data").join("db");
    assert!(db_dir.join("open.sqlite").is_file());
    assert!(db_dir.join("library").is_dir());
  }

  /// 明文迁移会建出 setting 和书库表。
  #[test]
  fn open_applies_setting_and_library_tables() {
    let (_dir, open) = setup();
    open
      .with_conn(|conn| {
        let tables: i64 = conn
          .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('setting', 'book', 'book_note', 'upload')",
            [],
            |row| row.get(0),
          )
          .map_err(|err| DbError::internal("open tables", err))?;
        assert_eq!(tables, 4);
        Ok::<(), DbError>(())
      })
      .expect("tables");
  }

  /// 再次打开同一目录不会重复跑迁移。
  #[test]
  fn open_is_idempotent() {
    let dir = tempfile::tempdir().expect("tempdir");
    OpenState::open(dir.path().to_path_buf()).expect("first");
    let open = OpenState::open(dir.path().to_path_buf()).expect("second");
    open
      .with_conn(|conn| {
        let versions: i64 = conn
          .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| row.get(0))
          .map_err(|err| DbError::internal("open versions", err))?;
        assert_eq!(versions, 2);
        Ok::<(), DbError>(())
      })
      .expect("versions");
  }
}
