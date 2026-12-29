use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::db_vault::DbError;
use crate::utils::{INTERNAL, LOCKED};

/// 书库操作失败。
///
/// 传给前端的是 `{ "code": 1601 }`。模块号 `16`。未解锁和内部失败走公共码 `1001` / `1002`。已经发出的码不再改。
#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
  /// 标题不能为空
  #[error("标题不能为空")]
  TitleEmpty,
  /// 状态不正确
  #[error("状态不正确")]
  StatusInvalid,
  /// 进度不正确
  #[error("进度不正确")]
  ProgressInvalid,
  /// 类型不正确
  #[error("类型不正确")]
  KindInvalid,
  /// 扩展字段不正确
  #[error("扩展字段不正确")]
  ExtraInvalid,
  /// 页码或评分不正确
  #[error("页码或评分不正确")]
  FieldInvalid,
  /// 书籍不存在
  #[error("书籍不存在")]
  NotFound,
  /// 笔记不存在
  #[error("笔记不存在")]
  NoteNotFound,
  /// 数据库未解锁
  #[error("数据库未解锁")]
  Locked,
  /// 操作失败
  #[error("操作失败")]
  Internal,
}

impl LibraryError {
  /// 记下底层原因，对外返回内部错误。
  ///
  /// # returns
  ///
  /// * `LibraryError::Internal` - 操作失败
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
      Self::TitleEmpty => 1601,
      Self::StatusInvalid => 1602,
      Self::ProgressInvalid => 1603,
      Self::KindInvalid => 1604,
      Self::ExtraInvalid => 1605,
      Self::FieldInvalid => 1606,
      Self::NotFound => 1630,
      Self::NoteNotFound => 1631,
      Self::Locked => LOCKED,
      Self::Internal => INTERNAL,
    }
  }
}

impl From<DbError> for LibraryError {
  fn from(err: DbError) -> Self {
    match err {
      DbError::Locked => LibraryError::Locked,
      _ => LibraryError::Internal,
    }
  }
}

impl Serialize for LibraryError {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("LibraryError", 1)?;
    state.serialize_field("code", &self.code())?;
    state.end()
  }
}

#[cfg(test)]
mod tests {
  use super::LibraryError;
  use crate::utils::{INTERNAL, LOCKED};

  #[test]
  fn serializes_code() {
    let cases = [
      (LibraryError::TitleEmpty, 1601),
      (LibraryError::StatusInvalid, 1602),
      (LibraryError::ProgressInvalid, 1603),
      (LibraryError::KindInvalid, 1604),
      (LibraryError::ExtraInvalid, 1605),
      (LibraryError::FieldInvalid, 1606),
      (LibraryError::NotFound, 1630),
      (LibraryError::NoteNotFound, 1631),
      (LibraryError::Locked, LOCKED),
      (LibraryError::Internal, INTERNAL),
    ];

    for (err, code) in cases {
      assert_eq!(err.code(), code);
      let value = serde_json::to_value(&err).expect("serialize");
      assert_eq!(value, serde_json::json!({ "code": code }));
    }
  }
}
