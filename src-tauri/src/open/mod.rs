//! 启动即可打开的明文库。语言、外观、阅读设置和书库都放在这里，不走档案密码。

mod migrate;

pub mod commands;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use rusqlite::Connection;
use serde_json::Value;

use crate::db::error::DbError;

const DATA_DIR: &str = "data";

const SQLITE_NAME: &str = "open.sqlite";

static CURRENT: OnceLock<OpenDb> = OnceLock::new();

/// 进程里已打开的明文库。媒体读取用来找书籍文件。
pub fn current() -> Option<&'static OpenDb> {
  CURRENT.get()
}

/// 明文库句柄。进程启动时打开，锁定档案不会关掉它。
#[derive(Clone)]
pub struct OpenDb {
  /// `app_local_data/data`
  root: PathBuf,
  conn: Arc<Mutex<Connection>>,
}

impl OpenDb {
  /// 打开或创建 `data/open.sqlite`，并建好偏好、书库和书籍文件表。
  ///
  /// # 参数
  /// - `app_data_dir`: 应用本地数据目录
  ///
  /// # 错误
  /// 建目录、打开库或建表失败时返回 `Io` 或 `Internal`
  pub fn open(app_data_dir: &Path) -> Result<Self, DbError> {
    let root = app_data_dir.join(DATA_DIR);
    fs::create_dir_all(root.join("library")).map_err(|_| DbError::Io)?;
    let sqlite = root.join(SQLITE_NAME);
    let conn = Connection::open(&sqlite).map_err(|err| {
      tauri_plugin_log::log::error!("open db: {err}");
      DbError::Internal
    })?;
    // 这版 SQLCipher 拒绝 `PRAGMA key = ''`。不设密钥时，文件就是普通 SQLite。
    conn
      .execute_batch(
        "CREATE TABLE IF NOT EXISTS db_meta (
           key TEXT PRIMARY KEY NOT NULL,
           value TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS preference (
           key TEXT PRIMARY KEY NOT NULL,
           value TEXT NOT NULL
         );",
      )
      .map_err(|err| {
        tauri_plugin_log::log::error!("open db schema: {err}");
        DbError::Internal
      })?;
    crate::library::migrate(&conn)?;
    crate::upload::migrate(&conn)?;
    let db = Self { root, conn: Arc::new(Mutex::new(conn)) };
    let _ = CURRENT.set(db.clone());
    Ok(db)
  }

  /// 数据根目录，和加密库的 `data/` 是同一个目录。
  pub fn root(&self) -> &Path {
    &self.root
  }

  /// 在明文连接上执行一次操作。
  pub fn with_conn<T, E, F>(&self, work: F) -> Result<T, E>
  where
    E: From<DbError>,
    F: FnOnce(&Connection) -> Result<T, E>,
  {
    let conn = self.conn.lock().map_err(|_| E::from(DbError::Internal))?;
    work(&conn)
  }

  /// 读出若干偏好。没有的键不会出现在结果里。
  pub fn preference_load(&self, keys: &[String]) -> Result<serde_json::Map<String, Value>, DbError> {
    self.with_conn(|conn| {
      let mut out = serde_json::Map::new();
      for key in keys {
        let value: Option<String> = conn
          .query_row("SELECT value FROM preference WHERE key = ?1", [key], |row| row.get(0))
          .ok();
        if let Some(raw) = value {
          if let Ok(parsed) = serde_json::from_str(&raw) {
            out.insert(key.clone(), parsed);
          }
        }
      }
      Ok(out)
    })
  }

  /// 写入一条偏好。值按 JSON 保存。
  pub fn preference_save(&self, key: &str, value: &Value) -> Result<(), DbError> {
    let raw = serde_json::to_string(value).map_err(|_| DbError::Internal)?;
    self.with_conn(|conn| {
      conn.execute(
        "INSERT INTO preference (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [key, raw.as_str()],
      )
      .map_err(|err| {
        tauri_plugin_log::log::error!("preference save: {err}");
        DbError::Internal
      })?;
      Ok(())
    })
  }
}
