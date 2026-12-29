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
  Migration { version: "0003_journal", sql: include_str!("../../migrations/0003_journal.sql") },
  Migration { version: "0004_growth", sql: include_str!("../../migrations/0004_growth.sql") },
  Migration { version: "0005_library", sql: include_str!("../../migrations/0005_library.sql") },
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
  conn.execute_batch("PRAGMA foreign_keys = ON;").map_err(|err| DbError::internal("migrate foreign_keys", err))?;
  // 建版本表。
  conn
    .execute_batch(
      "CREATE TABLE IF NOT EXISTS schema_migrations (
         version TEXT PRIMARY KEY NOT NULL,
         applied_at INTEGER NOT NULL
       );",
    )
    .map_err(|err| DbError::internal("migrate schema_migrations", err))?;

  // 按序跑未执行的脚本。
  for migration in MIGRATIONS {
    let count: i64 = conn
      .query_row(
        "SELECT COUNT(*) FROM schema_migrations WHERE version = ?1",
        [migration.version],
        |row| row.get(0),
      )
      .map_err(|err| DbError::internal("migrate schema_migrations read", err))?;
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
  let tx = conn.unchecked_transaction().map_err(|err| DbError::internal("migrate begin", err))?;
  tx.execute_batch(migration.sql).map_err(|err| DbError::internal(migration.version, err))?;
  let now = now_unix_ms();
  tx.execute(
    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
    (migration.version, now),
  )
  .map_err(|err| DbError::internal("migrate schema_migrations write", err))?;
  tx.commit().map_err(|err| DbError::internal("migrate commit", err))?;
  Ok(())
}
