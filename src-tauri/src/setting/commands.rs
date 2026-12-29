use serde_json::Value;
use tauri::State;
use tauri::async_runtime::spawn_blocking;

use super::dto::Setting;
use super::error::SettingError;
use super::service;
use crate::db_open::OpenState;

/// 按键列表读取设置。没有的键不会出现在结果里。不传或空列表时返回全部。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `keys` - 要读取的键
///
/// # Returns
///
/// * `Ok(Vec<Setting>)` - 已存在的设置
/// * `Err(SettingError)` - 读取失败
///
/// # Errors
///
/// * [`SettingError::KeyEmpty`] - 某个键为空
/// * [`SettingError::ValueInvalid`] - 库里的值不是合法 JSON
/// * [`SettingError::Internal`] - 内部错误
#[tauri::command]
pub async fn setting_load(
  state: State<'_, OpenState>,
  keys: Option<Vec<String>>,
) -> Result<Vec<Setting>, SettingError> {
  let open = state.inner().clone();
  let keys = keys.unwrap_or_default();
  spawn_blocking(move || service::load(&open, keys))
    .await
    .map_err(|err| SettingError::internal("setting load task", err))?
}

/// 写入一条设置。键去掉首尾空白后不能为空。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `key` - 设置键
/// * `value` - JSON 值
///
/// # Returns
///
/// * `Ok(Setting)` - 写入后的设置
/// * `Err(SettingError)` - 写入失败
///
/// # Errors
///
/// * [`SettingError::KeyEmpty`] - 设置键为空
/// * [`SettingError::Internal`] - 内部错误
#[tauri::command]
pub async fn setting_save(state: State<'_, OpenState>, key: String, value: Value) -> Result<Setting, SettingError> {
  let open = state.inner().clone();
  spawn_blocking(move || service::save(&open, key.as_str(), value))
    .await
    .map_err(|err| SettingError::internal("setting save task", err))?
}
