use serde_json::Value;
use tauri::State;

use super::OpenDb;
use crate::db::error::DbError;

/// 读出启动时需要的偏好。
#[tauri::command]
pub fn preference_load(open: State<'_, OpenDb>, keys: Vec<String>) -> Result<serde_json::Map<String, Value>, DbError> {
  open.preference_load(&keys)
}

/// 写入一条偏好。
#[tauri::command]
pub fn preference_save(open: State<'_, OpenDb>, key: String, value: Value) -> Result<(), DbError> {
  open.preference_save(key.as_str(), &value)
}
