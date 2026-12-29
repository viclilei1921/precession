use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::db_vault::DbError;
use crate::utils::{INTERNAL, LOCKED};

/// 手记操作失败。
///
/// 传给前端的是 `{ "code": 1401 }`。模块号 `14`。未解锁和内部失败走公共码 `1001` / `1002`。已经发出的码不再改。
#[derive(Debug, thiserror::Error)]
pub enum JournalError {
  /// 标题不能为空
  #[error("标题不能为空")]
  TitleEmpty,
  /// 类型不正确
  #[error("类型不正确")]
  KindInvalid,
  /// 扩展字段不正确
  #[error("扩展字段不正确")]
  ExtraInvalid,
  /// 流转不正确
  #[error("流转不正确")]
  LinkInvalid,
  /// 流转已存在
  #[error("流转已存在")]
  LinkTaken,
  /// 手记不存在
  #[error("手记不存在")]
  NotFound,
  /// 流转不存在
  #[error("流转不存在")]
  LinkNotFound,
  /// 引用不存在
  #[error("引用不存在")]
  ReferencedMissing,
  /// 数据库未解锁
  #[error("数据库未解锁")]
  Locked,
  /// 操作失败
  #[error("操作失败")]
  Internal,
}

impl JournalError {
  /// 记下底层原因，对外返回内部错误。
  ///
  /// # returns
  ///
  /// * `JournalError::Internal` - 操作失败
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
      Self::TitleEmpty => 1401,
      Self::KindInvalid => 1402,
      Self::ExtraInvalid => 1403,
      Self::LinkInvalid => 1404,
      Self::LinkTaken => 1420,
      Self::NotFound => 1430,
      Self::LinkNotFound => 1431,
      Self::ReferencedMissing => 1432,
      Self::Locked => LOCKED,
      Self::Internal => INTERNAL,
    }
  }
}

impl From<DbError> for JournalError {
  fn from(err: DbError) -> Self {
    match err {
      DbError::Locked => JournalError::Locked,
      _ => JournalError::Internal,
    }
  }
}

impl Serialize for JournalError {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("JournalError", 1)?;
    state.serialize_field("code", &self.code())?;
    state.end()
  }
}

#[cfg(test)]
mod tests {
  use super::JournalError;
  use crate::utils::{INTERNAL, LOCKED};

  #[test]
  fn serializes_code() {
    let cases = [
      (JournalError::TitleEmpty, 1401),
      (JournalError::KindInvalid, 1402),
      (JournalError::ExtraInvalid, 1403),
      (JournalError::LinkInvalid, 1404),
      (JournalError::LinkTaken, 1420),
      (JournalError::NotFound, 1430),
      (JournalError::LinkNotFound, 1431),
      (JournalError::ReferencedMissing, 1432),
      (JournalError::Locked, LOCKED),
      (JournalError::Internal, INTERNAL),
    ];

    for (err, code) in cases {
      assert_eq!(err.code(), code);
      let value = serde_json::to_value(&err).expect("serialize");
      assert_eq!(value, serde_json::json!({ "code": code }));
    }
  }
}
