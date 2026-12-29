use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::db_vault::DbError;
use crate::utils::{INTERNAL, LOCKED};

/// 成长操作失败。
///
/// 传给前端的是 `{ "code": 1501 }`。模块号 `15`。未解锁和内部失败走公共码 `1001` / `1002`。已经发出的码不再改。
#[derive(Debug, thiserror::Error)]
pub enum GrowthError {
  /// 标题不能为空
  #[error("标题不能为空")]
  TitleEmpty,
  /// 类型不正确
  #[error("类型不正确")]
  KindInvalid,
  /// 扩展字段不正确
  #[error("扩展字段不正确")]
  ExtraInvalid,
  /// 测量数值不正确
  #[error("测量数值不正确")]
  MeasureInvalid,
  /// 成长记录不存在
  #[error("成长记录不存在")]
  NotFound,
  /// 测量不存在
  #[error("测量不存在")]
  MeasureNotFound,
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

impl GrowthError {
  /// 记下底层原因，对外返回内部错误。
  ///
  /// # returns
  ///
  /// * `GrowthError::Internal` - 操作失败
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
      Self::TitleEmpty => 1501,
      Self::KindInvalid => 1502,
      Self::ExtraInvalid => 1503,
      Self::MeasureInvalid => 1504,
      Self::NotFound => 1530,
      Self::MeasureNotFound => 1531,
      Self::ReferencedMissing => 1532,
      Self::Locked => LOCKED,
      Self::Internal => INTERNAL,
    }
  }
}

impl From<DbError> for GrowthError {
  fn from(err: DbError) -> Self {
    match err {
      DbError::Locked => GrowthError::Locked,
      _ => GrowthError::Internal,
    }
  }
}

impl Serialize for GrowthError {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("GrowthError", 1)?;
    state.serialize_field("code", &self.code())?;
    state.end()
  }
}

#[cfg(test)]
mod tests {
  use super::GrowthError;
  use crate::utils::{INTERNAL, LOCKED};

  #[test]
  fn serializes_code() {
    let cases = [
      (GrowthError::TitleEmpty, 1501),
      (GrowthError::KindInvalid, 1502),
      (GrowthError::ExtraInvalid, 1503),
      (GrowthError::MeasureInvalid, 1504),
      (GrowthError::NotFound, 1530),
      (GrowthError::MeasureNotFound, 1531),
      (GrowthError::ReferencedMissing, 1532),
      (GrowthError::Locked, LOCKED),
      (GrowthError::Internal, INTERNAL),
    ];

    for (err, code) in cases {
      assert_eq!(err.code(), code);
      let value = serde_json::to_value(&err).expect("serialize");
      assert_eq!(value, serde_json::json!({ "code": code }));
    }
  }
}
