use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::db::DbError;

/// 计划操作失败。
///
/// 传给前端的是 `{ "code": 3001 }`。码从 3001 起按变体顺序固定，已经发出的码不再改。
#[derive(Debug, thiserror::Error)]
pub enum PlanError {
  /// 标题不能为空
  #[error("标题不能为空")]
  TitleEmpty,
  /// 步骤标题不能为空
  #[error("步骤标题不能为空")]
  StepTitleEmpty,
  /// 状态不正确
  #[error("状态不正确")]
  StatusInvalid,
  /// 名称不能为空
  #[error("名称不能为空")]
  NameEmpty,
  /// 名称已被使用
  #[error("名称已被使用")]
  NameTaken,
  /// 系统清单不能删除
  #[error("系统清单不能删除")]
  GroupProtected,
  /// 父计划不正确
  #[error("父计划不正确")]
  ParentInvalid,
  /// 重复设置不正确
  #[error("重复设置不正确")]
  RepeatInvalid,
  /// 评论不能为空
  #[error("评论不能为空")]
  CommentEmpty,
  /// 计划不存在
  #[error("计划不存在")]
  NotFound,
  /// 引用不存在
  #[error("引用不存在")]
  ReferencedMissing,
  /// 数据库未解锁
  #[error("数据库未解锁")]
  Locked,
  /// 扩展字段不正确
  #[error("扩展字段不正确")]
  ExtraInvalid,
  /// 操作失败
  #[error("操作失败")]
  Internal,
}

impl PlanError {
  /// 记下底层原因，对外返回内部错误。
  ///
  /// # parameters
  ///
  /// * `context` - 上下文
  /// * `err` - 错误
  ///
  /// # returns
  ///
  /// * `PlanError::Internal` - 操作失败
  pub(crate) fn internal(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Internal
  }

  /// 稳定错误码。
  pub const fn code(&self) -> u16 {
    match self {
      Self::TitleEmpty => 3001,
      Self::StepTitleEmpty => 3002,
      Self::StatusInvalid => 3003,
      Self::NameEmpty => 3004,
      Self::NameTaken => 3005,
      Self::GroupProtected => 3006,
      Self::ParentInvalid => 3007,
      Self::RepeatInvalid => 3008,
      Self::CommentEmpty => 3009,
      Self::NotFound => 3010,
      Self::ReferencedMissing => 3011,
      Self::Locked => 3012,
      Self::ExtraInvalid => 3013,
      Self::Internal => 3014,
    }
  }
}

impl From<DbError> for PlanError {
  fn from(err: DbError) -> Self {
    match err {
      DbError::Locked => PlanError::Locked,
      _ => PlanError::Internal,
    }
  }
}

impl Serialize for PlanError {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("PlanError", 1)?;
    state.serialize_field("code", &self.code())?;
    state.end()
  }
}

#[cfg(test)]
mod tests {
  use super::PlanError;

  #[test]
  fn serializes_code() {
    let err = PlanError::NotFound;
    assert_eq!(err.code(), 3010);
    let value = serde_json::to_value(&err).expect("serialize");
    assert_eq!(value, serde_json::json!({ "code": 3010 }));
  }
}
