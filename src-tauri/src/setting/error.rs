use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::db_vault::DbError;
use crate::utils::INTERNAL;

/// 设置操作失败。
///
/// 传给前端的是 `{ "code": 1701 }`。模块号 `17`。内部失败走公共码 `1002`。已经发出的码不再改。
#[derive(Debug, thiserror::Error)]
pub enum SettingError {
  /// 设置键不能为空
  #[error("设置键不能为空")]
  KeyEmpty,
  /// 设置值不是合法 JSON
  #[error("设置值不是合法 JSON")]
  ValueInvalid,
  /// 操作失败
  #[error("操作失败")]
  Internal,
}

impl SettingError {
  /// 记下底层原因，对外返回内部错误。
  ///
  /// # returns
  ///
  /// * `SettingError::Internal` - 操作失败
  pub(crate) fn internal(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Internal
  }

  /// 在发生处记下用户可见失败。内部错误已经在 `internal` 里写过底层原因。
  pub(crate) fn note(self) -> Self {
    if !matches!(self, Self::Internal) {
      log::debug!("{self}");
    }
    self
  }

  /// 稳定错误码。
  pub const fn code(&self) -> u16 {
    match self {
      Self::KeyEmpty => 1701,
      Self::ValueInvalid => 1702,
      Self::Internal => INTERNAL,
    }
  }
}

impl From<DbError> for SettingError {
  fn from(_: DbError) -> Self {
    SettingError::Internal
  }
}

impl Serialize for SettingError {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("SettingError", 1)?;
    state.serialize_field("code", &self.code())?;
    state.end()
  }
}

#[cfg(test)]
mod tests {
  use super::SettingError;
  use crate::utils::INTERNAL;

  #[test]
  fn serializes_code() {
    let cases =
      [(SettingError::KeyEmpty, 1701), (SettingError::ValueInvalid, 1702), (SettingError::Internal, INTERNAL)];

    for (err, code) in cases {
      assert_eq!(err.code(), code);
      let value = serde_json::to_value(&err).expect("serialize");
      assert_eq!(value, serde_json::json!({ "code": code }));
    }
  }
}
