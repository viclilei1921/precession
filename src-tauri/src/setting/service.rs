//! 设置的业务判断。参数整理在 commands，读写在 repository。

use serde_json::Value;

use super::dto::Setting;
use super::error::SettingError;
use super::repository;
use crate::db_open::OpenState;

/// 按键列表读取设置。没有的键不会出现在结果里。键列表为空时返回全部。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `keys` - 要读取的键
///
/// # Errors
///
/// * [`SettingError::KeyEmpty`] - 某个键为空
/// * [`SettingError::ValueInvalid`] - 库里的值不是合法 JSON
/// * [`SettingError::Internal`] - 内部错误
pub(super) fn load(open: &OpenState, keys: Vec<String>) -> Result<Vec<Setting>, SettingError> {
  let keys = prepare_keys(keys)?;
  open.with_conn(|conn| repository::load(conn, &keys))
}

/// 写入一条设置。键去掉首尾空白后不能为空。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `key` - 设置键
/// * `value` - JSON 值
///
/// # Errors
///
/// * [`SettingError::KeyEmpty`] - 设置键为空
/// * [`SettingError::Internal`] - 内部错误
pub(super) fn save(open: &OpenState, key: &str, value: Value) -> Result<Setting, SettingError> {
  let key = prepare_key(key)?;
  open.with_conn(|conn| repository::save(conn, &key, &value))
}

/// 整理键列表。去掉空白后不能有空键。
///
/// # Arguments
///
/// * `keys` - 前端传来的键
///
/// # Errors
///
/// * [`SettingError::KeyEmpty`] - 某个键为空
pub(super) fn prepare_keys(keys: Vec<String>) -> Result<Vec<String>, SettingError> {
  let mut prepared = Vec::with_capacity(keys.len());
  for key in keys {
    prepared.push(prepare_key(&key)?);
  }
  Ok(prepared)
}

/// 整理单个键。去掉首尾空白后不能为空。
fn prepare_key(key: &str) -> Result<String, SettingError> {
  let key = key.trim().to_string();
  if key.is_empty() {
    return Err(SettingError::KeyEmpty.note());
  }
  Ok(key)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db_open::OpenState;

  fn setup() -> (tempfile::TempDir, OpenState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let open = OpenState::open(dir.path().to_path_buf()).expect("open");
    (dir, open)
  }

  #[test]
  fn save_load_and_reject_empty_key() {
    let (_dir, open) = setup();
    assert!(matches!(
      save(&open, "  ", serde_json::json!(true)),
      Err(SettingError::KeyEmpty)
    ));
    assert!(matches!(load(&open, vec![" ".into()]), Err(SettingError::KeyEmpty)));

    let saved = save(&open, " reading.fontSize ", serde_json::json!(25)).expect("save");
    assert_eq!(saved.key, "reading.fontSize");
    assert_eq!(saved.value, serde_json::json!(25));

    save(&open, "reading.theme", serde_json::json!("paper")).expect("save theme");

    let loaded = load(&open, vec!["reading.fontSize".into(), "missing".into()]).expect("load");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].key, "reading.fontSize");
    assert_eq!(loaded[0].value, serde_json::json!(25));

    let all = load(&open, Vec::new()).expect("all");
    assert_eq!(all.len(), 2);

    let updated = save(&open, "reading.fontSize", serde_json::json!(19)).expect("update");
    assert_eq!(updated.value, serde_json::json!(19));
  }
}
