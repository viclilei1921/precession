use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::constants::{REPEAT_KINDS, STATUS_DRAFT};

/// 新建计划时的默认状态。
fn default_status() -> String {
  STATUS_DRAFT.to_string()
}

/// 重复规则的默认间隔。
fn default_interval() -> i64 {
  1
}

/// 计划里的一步。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStep {
  pub id: String,
  pub title: String,
  pub done: bool,
  /// 在该计划步骤中的顺序，从 0 起。
  pub sort: i64,
}

/// 写入步骤。保存时整份替换，顺序按数组位置。
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStepInput {
  pub title: String,
  pub done: bool,
}

/// 重复规则。只存规则，不生成实例。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRepeat {
  pub id: String,
  /// `daily` / `weekly` / `monthly` / `yearly`。
  pub kind: String,
  /// 每隔多少个周期重复一次，至少为 1。
  pub interval: i64,
  /// 每周重复时的星期，逗号分隔，例如 `1,3`。
  pub weekdays: String,
  /// 重复截止时间，Unix 毫秒。空表示不截止。
  pub until_at: Option<i64>,
}

/// 写入重复规则。保存时整份替换。
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRepeatInput {
  pub kind: String,
  #[serde(default = "default_interval")]
  pub interval: i64,
  #[serde(default)]
  pub weekdays: String,
  #[serde(default)]
  pub until_at: Option<i64>,
}

/// 一条提醒。本期只落库，不发系统通知。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanReminder {
  pub id: String,
  /// 提醒时间，Unix 毫秒。
  pub remind_at: i64,
  pub note: String,
  pub triggered: bool,
  pub triggered_at: Option<i64>,
  pub created_at: i64,
}

/// 写入提醒。保存时整份替换。
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanReminderInput {
  pub remind_at: i64,
  #[serde(default)]
  pub note: String,
}

/// 计划上的一条评论。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanComment {
  pub id: String,
  pub body: String,
  pub created_at: i64,
  pub updated_at: i64,
}

/// 挂在计划上的附件
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanUpload {
  pub id: String,
  pub kind: String,
  pub name: String,
  pub mime: String,
  pub size: i64,
  pub sort: i64,
}

/// 一条计划。列表不带评论，详情带评论。时间都是 Unix 毫秒。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
  pub id: String,
  pub title: String,
  pub body: String,
  /// `draft` / `scheduled` / `done`。
  pub status: String,
  pub priority: i64,
  /// 安排时间。空表示还没排期。
  pub scheduled_at: Option<i64>,
  /// 截止时间。空表示没有截止。
  pub due_at: Option<i64>,
  /// 完成时间。未完成时为空。
  pub completed_at: Option<i64>,
  /// 完成时写下的结果。
  pub result: String,
  pub locked: bool,
  pub highlight: bool,
  /// 所属清单。空表示不在任何清单里。
  pub group_id: Option<String>,
  /// 父计划。空表示这是顶层计划。
  pub parent_id: Option<String>,
  pub all_day: bool,
  /// 已归档。和软删分开。
  pub archived: bool,
  /// 同一清单内的排序。
  pub sort: i64,
  pub time_zone: String,
  /// 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  pub extra: Option<Value>,
  pub steps: Vec<PlanStep>,
  pub member_ids: Vec<String>,
  pub tag_ids: Vec<String>,
  pub place_ids: Vec<String>,
  pub repeat: Option<PlanRepeat>,
  pub reminders: Vec<PlanReminder>,
  pub uploads: Vec<PlanUpload>,
  /// 详情才有。列表里是空数组。
  pub comments: Vec<PlanComment>,
  pub created_at: i64,
  pub updated_at: i64,
}

/// 列出计划的条件。`from` 含、`to` 不含。
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlanQuery {
  pub from: Option<i64>,
  pub to: Option<i64>,
  pub group_id: Option<String>,
}

/// 新建计划。省略的字段用默认值。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanInput {
  pub title: String,
  #[serde(default)]
  pub body: String,
  #[serde(default = "default_status")]
  pub status: String,
  #[serde(default)]
  pub priority: i64,
  #[serde(default)]
  pub scheduled_at: Option<i64>,
  #[serde(default)]
  pub due_at: Option<i64>,
  #[serde(default)]
  pub result: String,
  #[serde(default)]
  pub locked: bool,
  #[serde(default)]
  pub highlight: bool,
  #[serde(default)]
  pub group_id: Option<String>,
  #[serde(default)]
  pub parent_id: Option<String>,
  #[serde(default)]
  pub all_day: bool,
  #[serde(default)]
  pub archived: bool,
  #[serde(default)]
  pub sort: i64,
  #[serde(default)]
  pub time_zone: String,
  #[serde(default)]
  pub extra: Option<Value>,
  #[serde(default)]
  pub steps: Vec<PlanStepInput>,
  #[serde(default)]
  pub member_ids: Vec<String>,
  #[serde(default)]
  pub tag_ids: Vec<String>,
  #[serde(default)]
  pub place_ids: Vec<String>,
  #[serde(default)]
  pub repeat: Option<PlanRepeatInput>,
  #[serde(default)]
  pub reminders: Vec<PlanReminderInput>,
}

/// 更新计划。没传的字段保持原值。要把可空字段清掉时，用对应的 `clear_*`。
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlanPatch {
  pub title: Option<String>,
  pub body: Option<String>,
  pub status: Option<String>,
  pub priority: Option<i64>,
  pub scheduled_at: Option<i64>,
  pub due_at: Option<i64>,
  pub result: Option<String>,
  pub locked: Option<bool>,
  pub highlight: Option<bool>,
  pub group_id: Option<String>,
  pub parent_id: Option<String>,
  pub all_day: Option<bool>,
  pub archived: Option<bool>,
  pub sort: Option<i64>,
  pub time_zone: Option<String>,
  pub extra: Option<Value>,
  pub steps: Option<Vec<PlanStepInput>>,
  pub member_ids: Option<Vec<String>>,
  pub tag_ids: Option<Vec<String>>,
  pub place_ids: Option<Vec<String>>,
  pub repeat: Option<PlanRepeatInput>,
  pub reminders: Option<Vec<PlanReminderInput>>,
  /// 清掉安排时间。
  pub clear_scheduled_at: bool,
  /// 清掉截止时间。
  pub clear_due_at: bool,
  /// 把计划移出清单。
  pub clear_group_id: bool,
  /// 取消父计划。
  pub clear_parent_id: bool,
  /// 清掉扩展字段。
  pub clear_extra: bool,
}

impl PlanPatch {
  /// 没有任何要改的字段。
  pub(super) fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

/// 计划清单。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanGroup {
  pub id: String,
  pub name: String,
  pub color: String,
  /// 系统清单。不能删除。
  pub system: bool,
  pub sort: i64,
  pub created_at: i64,
  pub updated_at: i64,
}

/// 新建清单。
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanGroupInput {
  pub name: String,
  #[serde(default)]
  pub color: String,
  #[serde(default)]
  pub system: bool,
  #[serde(default)]
  pub sort: i64,
}

/// 更新清单。没传的字段保持原值。
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlanGroupPatch {
  pub name: Option<String>,
  pub color: Option<String>,
  pub sort: Option<i64>,
}

impl PlanGroupPatch {
  /// 没有任何要改的字段。
  pub(super) fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

/// 重复种类是否在允许的四种之内。
pub(super) fn repeat_kind_ok(kind: &str) -> bool {
  REPEAT_KINDS.contains(&kind)
}
