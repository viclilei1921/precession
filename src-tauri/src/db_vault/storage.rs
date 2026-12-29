//! 数据库的看门人：建库、用 DEK 打开、读写密钥头。
//!
//! 目录是应用数据目录下的 `data/db/`。
//! `data.sqlite` 没有正确 DEK 时内容不可读。
//! `key.header.json` 保存盐、Argon2id 参数和被包住的 DEK。

use std::fs;
use std::path::Path;

use rusqlite::Connection;
use zeroize::Zeroizing;

use super::constants::{DB_HEADER_TMP, DEK_LEN, PROBE_KEY, PROBE_VALUE};
use super::error::DbError;
use super::state::DbState;

/// 建目录、用 DEK 打开库、写入探针并原子保存密钥头。
///
/// # parameters
///
/// * `state`: 数据库状态
/// * `dek`: 32 字节 DEK
/// * `header`: 密钥头
///
/// # returns
///
/// * `Ok(Connection)`: 数据库连接
/// * `Err(DbError)`: 创建失败
///
/// # errors
///
/// * `DbError::Io`: 创建目录失败
/// * `DbError::Internal`: 内部错误
///
/// # examples
///
/// ```rust
/// use std::path::PathBuf;
///
/// let db = DbState::new(PathBuf::from("test"));
/// let (dek, header) = create_dek("test-password", 8, 1, 1).expect("create dek");
/// create_db(&db, &dek, &header).expect("create");
/// ```
pub(super) fn create_db(state: &DbState, dek: &[u8; DEK_LEN], header: &str) -> Result<Connection, DbError> {
  fs::create_dir_all(&state.dir).map_err(|err| DbError::io("create db dir", err))?;

  let conn = Connection::open(&state.sqlite).map_err(|err| DbError::internal("create db open", err))?;

  //  把 32 字节 DEK 以原始密钥形式交给 SQLCipher
  let hex_key = Zeroizing::new(hex::encode(dek));
  let sql = Zeroizing::new(format!("PRAGMA key = \"x'{}'\";", hex_key.as_str()));
  conn.execute_batch(sql.as_str()).map_err(|err| DbError::internal("create db key", err))?;

  // 创建探针表
  conn
    .execute(
      "CREATE TABLE db_meta (
         key TEXT PRIMARY KEY NOT NULL,
         value TEXT NOT NULL
       )",
      [],
    )
    .map_err(|err| DbError::internal("create db meta", err))?;
  conn
    .execute("INSERT INTO db_meta (key, value) VALUES (?1, ?2)", [PROBE_KEY, PROBE_VALUE])
    .map_err(|err| DbError::internal("create db probe", err))?;

  // 校验探针
  let value: String = conn
    .query_row("SELECT value FROM db_meta WHERE key = ?1", [PROBE_KEY], |row| row.get(0))
    .map_err(|err| DbError::corrupt("create db probe read", err))?;
  if value != PROBE_VALUE {
    return Err(DbError::corrupt("create db probe", "探针值不匹配"));
  }

  // 写入密钥头
  let tmp = state.dir.join(DB_HEADER_TMP);
  fs::write(&tmp, header).map_err(|err| DbError::io("write key header tmp", err))?;
  fs::rename(&tmp, &state.header).map_err(|err| DbError::io("save key header", err))?;

  Ok(conn)
}

/// 用 DEK 打开已有库并核对探针。
///
/// # parameters
///
/// * `path`: 数据库文件路径
/// * `dek`: 32 字节 DEK
///
/// # returns
///
/// * `Ok(Connection)`: 数据库连接
/// * `Err(DbError)`: 打开失败
///
/// # errors
///
/// * `DbError::Io`: 打开数据库失败
/// * `DbError::Internal`: 内部错误
///
/// # examples
///
/// ```rust
/// use std::path::PathBuf;
///
/// let db = DbState::new(PathBuf::from("test"));
/// let (dek, header) = create_dek("test-password", 8, 1, 1).expect("create dek");
/// create_db(&db, &dek, &header).expect("create");
/// open_db(&db.sqlite, &dek).expect("open");
/// ```
pub(super) fn open_db(path: &Path, dek: &[u8; DEK_LEN]) -> Result<Connection, DbError> {
  let conn = Connection::open(path).map_err(|err| DbError::internal("open db", err))?;

  //  把 32 字节 DEK 以原始密钥形式交给 SQLCipher
  let hex_key = Zeroizing::new(hex::encode(dek));
  let sql = Zeroizing::new(format!("PRAGMA key = \"x'{}'\";", hex_key.as_str()));
  conn.execute_batch(sql.as_str()).map_err(|err| DbError::internal("open db key", err))?;

  // 校验探针
  let value: String = conn
    .query_row("SELECT value FROM db_meta WHERE key = ?1", [PROBE_KEY], |row| row.get(0))
    .map_err(|err| DbError::corrupt("open db probe", err))?;
  if value != PROBE_VALUE {
    return Err(DbError::corrupt("open db probe", "探针值不匹配"));
  }

  Ok(conn)
}

/// 删除建库留下的库文件、密钥头和临时头。删除失败时忽略。
pub(super) fn remove_create_artifacts(state: &DbState) {
  let _ = fs::remove_file(&state.sqlite);
  let _ = fs::remove_file(&state.header);
  let _ = fs::remove_file(state.dir.join(DB_HEADER_TMP));
}

#[cfg(test)]
mod tests {
  use super::super::crypto::create_dek;
  use super::*;

  /// 错误的 DEK 无法打开数据库
  #[test]
  fn wrong_dek_cannot_open() {
    let dir = tempfile::tempdir().expect("tempdir");
    let state = DbState::new(dir.path().to_path_buf());
    let (dek, header) = create_dek("test-password", 8, 1, 1).expect("create dek");
    create_db(&state, &dek, &header).expect("create");

    let mut wrong = *dek;
    wrong[0] ^= 0xff;
    let err = open_db(&state.sqlite, &wrong).expect_err("wrong dek");
    assert!(matches!(err, DbError::Corrupt));
  }
}
