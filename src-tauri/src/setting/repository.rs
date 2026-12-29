//! 明文设置表的读写。
//!
//! 约定：`key` 为设置键；`value` 为 JSON 文本；时间字段为 Unix 毫秒。
//!
//! 设置域：
//! - `setting`：明文设置

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use super::dto::Setting;
use super::error::SettingError;
use crate::utils::now_unix_ms;

/// 把库里的 JSON 文本收成值。损坏时返回值不正确。
fn parse_value(raw: &str) -> Result<Value, SettingError> {
  serde_json::from_str(raw).map_err(|_| SettingError::ValueInvalid.note())
}

/// 按键列表读取设置。没有的键不会出现在结果里。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `keys` - 要读取的键。空则返回全部
///
/// # Returns
///
/// * `Vec<Setting>` - 已存在的设置
/// * `SettingError` - 读取失败
///
/// # Errors
///
/// * `SettingError::ValueInvalid` - 库里的值不是合法 JSON
/// * `SettingError::Internal` - 内部错误
pub(super) fn load(conn: &Connection, keys: &[String]) -> Result<Vec<Setting>, SettingError> {
  if keys.is_empty() {
    return load_all(conn);
  }

  let mut items = Vec::new();
  for key in keys {
    let row: Option<(String, i64)> = conn
      .query_row("SELECT value, updated_at FROM setting WHERE key = ?1", [key], |row| {
        Ok((row.get(0)?, row.get(1)?))
      })
      .optional()
      .map_err(|err| SettingError::internal("setting load", err))?;
    if let Some((raw, updated_at)) = row {
      items.push(Setting { key: key.clone(), value: parse_value(&raw)?, updated_at });
    }
  }
  Ok(items)
}

/// 读出全部设置，按键排序。
fn load_all(conn: &Connection) -> Result<Vec<Setting>, SettingError> {
  let mut stmt = conn
    .prepare("SELECT key, value, updated_at FROM setting ORDER BY key")
    .map_err(|err| SettingError::internal("setting load all", err))?;
  let rows = stmt
    .query_map([], |row| {
      Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?))
    })
    .map_err(|err| SettingError::internal("setting load all", err))?;

  let mut items = Vec::new();
  for row in rows {
    let (key, raw, updated_at) = row.map_err(|err| SettingError::internal("setting load all", err))?;
    items.push(Setting { key, value: parse_value(&raw)?, updated_at });
  }
  Ok(items)
}

/// 写入一条设置。键已存在时覆盖。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `key` - 已整理过的设置键
/// * `value` - JSON 值
///
/// # Returns
///
/// * `Setting` - 写入后的设置
/// * `SettingError` - 写入失败
///
/// # Errors
///
/// * `SettingError::ValueInvalid` - 值无法收成 JSON 文本
/// * `SettingError::Internal` - 内部错误
pub(super) fn save(conn: &Connection, key: &str, value: &Value) -> Result<Setting, SettingError> {
  let raw = serde_json::to_string(value).map_err(|_| SettingError::ValueInvalid.note())?;
  let now = now_unix_ms();
  conn
    .execute(
      "INSERT INTO setting (key, value, updated_at) VALUES (?1, ?2, ?3)
       ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
      params![key, raw, now],
    )
    .map_err(|err| SettingError::internal("setting save", err))?;
  Ok(Setting { key: key.to_string(), value: value.clone(), updated_at: now })
}
