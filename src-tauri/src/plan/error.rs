use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::db_vault::DbError;
use crate::utils::{INTERNAL, LOCKED};

/// 计划操作失败。
///
/// 传给前端的是 `{ "code": 1301 }`。模块号 `13`。未解锁和内部失败走公共码 `1001` / `1002`。已经发出的码不再改。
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
  /// 清单不存在
  #[error("清单不存在")]
  GroupNotFound,
  /// 评论不存在
  #[error("评论不存在")]
  CommentNotFound,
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
  /// # returns
  ///
  /// * `PlanError::Internal` - 操作失败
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
      Self::TitleEmpty => 1301,
      Self::StepTitleEmpty => 1302,
      Self::NameEmpty => 1303,
      Self::CommentEmpty => 1304,
      Self::StatusInvalid => 1305,
      Self::ExtraInvalid => 1306,
      Self::RepeatInvalid => 1307,
      Self::ParentInvalid => 1308,
      Self::NameTaken => 1320,
      Self::GroupProtected => 1321,
      Self::NotFound => 1330,
      Self::GroupNotFound => 1331,
      Self::CommentNotFound => 1332,
      Self::ReferencedMissing => 1333,
      Self::Locked => LOCKED,
      Self::Internal => INTERNAL,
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
  use crate::utils::{INTERNAL, LOCKED};

  #[test]
  fn serializes_code() {
    let cases = [
      (PlanError::TitleEmpty, 1301),
      (PlanError::StepTitleEmpty, 1302),
      (PlanError::NameEmpty, 1303),
      (PlanError::CommentEmpty, 1304),
      (PlanError::StatusInvalid, 1305),
      (PlanError::ExtraInvalid, 1306),
      (PlanError::RepeatInvalid, 1307),
      (PlanError::ParentInvalid, 1308),
      (PlanError::NameTaken, 1320),
      (PlanError::GroupProtected, 1321),
      (PlanError::NotFound, 1330),
      (PlanError::GroupNotFound, 1331),
      (PlanError::CommentNotFound, 1332),
      (PlanError::ReferencedMissing, 1333),
      (PlanError::Locked, LOCKED),
      (PlanError::Internal, INTERNAL),
    ];

    for (err, code) in cases {
      assert_eq!(err.code(), code);
      let value = serde_json::to_value(&err).expect("serialize");
      assert_eq!(value, serde_json::json!({ "code": code }));
    }
  }
}
