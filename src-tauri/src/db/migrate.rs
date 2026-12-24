//! 本地 SQLite 迁移。脚本在 `src-tauri/migrations/`，按文件名顺序执行。
//! 已执行的版本记在 `schema_migrations`，同一版本不会再跑。

use rusqlite::Connection;

use super::error::DbError;
use crate::utils::now_unix_ms;

/// 一份迁移脚本。
struct Migration {
  /// 版本号。
  version: &'static str,
  /// 迁移脚本。
  sql: &'static str,
}

/// 所有迁移脚本。
const MIGRATIONS: &[Migration] = &[
  Migration { version: "0001_shared", sql: include_str!("../../migrations/0001_shared.sql") },
  Migration { version: "0002_plan", sql: include_str!("../../migrations/0002_plan.sql") },
];

/// 迁移数据库。
///
/// 主要步骤:
///
/// 1. 打开外键。
/// 2. 建版本表。
/// 3. 按序跑未执行的脚本。
/// 4. 返回结果。
///
/// # parameters
///
/// * `conn`: 数据库连接
///
/// # returns
///
/// * `Ok(())`: 迁移成功
/// * `Err(DbError)`: 迁移失败
///
/// # errors
///
/// * `DbError::Internal`: 内部错误
///
/// # examples
///
/// ```rust
/// let conn = Connection::open("test.db").expect("open");
/// apply(&conn).expect("apply");
/// ```
pub(super) fn apply(conn: &Connection) -> Result<(), DbError> {
  conn.execute_batch("PRAGMA foreign_keys = ON;").map_err(|err| fail("foreign_keys", err))?;
  // 建版本表。
  conn
    .execute_batch(
      "CREATE TABLE IF NOT EXISTS schema_migrations (
         version TEXT PRIMARY KEY NOT NULL,
         applied_at INTEGER NOT NULL
       );",
    )
    .map_err(|err| fail("schema_migrations", err))?;

  // 按序跑未执行的脚本。
  for migration in MIGRATIONS {
    let count: i64 = conn
      .query_row(
        "SELECT COUNT(*) FROM schema_migrations WHERE version = ?1",
        [migration.version],
        |row| row.get(0),
      )
      .map_err(|err| fail("schema_migrations read", err))?;
    if count > 0 {
      continue;
    }

    // 在一个事务里执行一份脚本，并记下版本。
    apply_one(conn, migration)?;
  }
  Ok(())
}

/// 在一个事务里执行一份脚本，并记下版本。
fn apply_one(conn: &Connection, migration: &Migration) -> Result<(), DbError> {
  let tx = conn.unchecked_transaction().map_err(|err| fail("migrate begin", err))?;
  tx.execute_batch(migration.sql).map_err(|err| fail(migration.version, err))?;
  let now = now_unix_ms();
  tx.execute(
    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
    (migration.version, now),
  )
  .map_err(|err| fail("schema_migrations write", err))?;
  tx.commit().map_err(|err| fail("migrate commit", err))?;
  Ok(())
}

/// 记下迁移失败，对外只返回内部错误。
fn fail(context: &str, err: rusqlite::Error) -> DbError {
  log::error!("migrate {context}: {err}");
  DbError::Internal
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::crypto::create_dek;
  use crate::db::state::DbState;
  use crate::db::storage::create_db;

  #[test]
  fn apply_creates_plan_tables_once() {
    let dir = tempfile::tempdir().expect("tempdir");
    let state = DbState::new(dir.path().to_path_buf());
    let (dek, header) = create_dek("test-password", 8, 1, 1).expect("create dek");
    let conn = create_db(&state, &dek, &header).expect("create");

    apply(&conn).expect("first apply");
    apply(&conn).expect("second apply");

    let tables: i64 = conn
      .query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('plan', 'plan_group', 'tag', 'upload')",
        [],
        |row| row.get(0),
      )
      .expect("tables");
    assert_eq!(tables, 4);

    let versions: i64 =
      conn.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| row.get(0)).expect("versions");
    assert_eq!(versions, 2);
  }
}
