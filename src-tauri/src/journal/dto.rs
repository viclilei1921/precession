use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 挂在手记上的附件
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalUpload {
  pub id: String,
  /// 附件类型。`image` / `video` / `audio` / `file`。
  pub kind: String,
  /// 附件名称。
  pub name: String,
  /// 附件 MIME 类型。
  pub mime: String,
  /// 附件大小，字节。
  pub size: i64,
  /// 在手记中的排序，从 0 起。
  pub sort: i64,
}

/// 手记之间的流转。灵感到写作，写作到日记。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalLink {
  pub id: String,
  /// 来源手记。
  pub from_id: String,
  /// 目标手记。
  pub to_id: String,
  /// `spark_to_writing` / `writing_to_diary`。
  pub kind: String,
  /// 创建时间，Unix 毫秒。
  pub created_at: i64,
}

/// 一条手记。列表不带流转，详情带流转。时间都是 Unix 毫秒。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Journal {
  pub id: String,
  /// `diary` / `spark` / `writing`。
  pub kind: String,
  /// 发生时间，Unix 毫秒。
  pub occurred_at: i64,
  pub title: String,
  pub body: String,
  /// 心情。空字符串表示未填。
  pub mood: String,
  /// 是否锁定，0 / 1。
  pub locked: bool,
  /// 是否高亮，0 / 1。
  pub highlight: bool,
  /// 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  pub extra: Option<Value>,
  /// 成员。
  pub member_ids: Vec<String>,
  /// 标签。
  pub tag_ids: Vec<String>,
  /// 地点。
  pub place_ids: Vec<String>,
  /// 附件。
  pub uploads: Vec<JournalUpload>,
  /// 详情才有。列表里是空数组。
  pub links: Vec<JournalLink>,
  /// 创建时间，Unix 毫秒。
  pub created_at: i64,
  /// 更新时间，Unix 毫秒。
  pub updated_at: i64,
}

/// 列出手记的条件。`from` 含、`to` 不含。
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JournalQuery {
  /// `diary` / `spark` / `writing`。空则不限类型。
  pub kind: Option<String>,
  /// 开始时间。Unix 毫秒。
  pub from: Option<i64>,
  /// 结束时间。Unix 毫秒。
  pub to: Option<i64>,
  /// 是否只看高亮。空则不限。
  pub highlight: Option<bool>,
}

/// 新建手记。省略的字段用默认值。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalInput {
  /// `diary` / `spark` / `writing`。
  pub kind: String,
  /// 发生时间。省略则用当前 Unix 毫秒。
  #[serde(default)]
  pub occurred_at: Option<i64>,
  pub title: String,
  #[serde(default)]
  pub body: String,
  /// 心情。空字符串表示未填。
  #[serde(default)]
  pub mood: String,
  /// 是否锁定，0 / 1。
  #[serde(default)]
  pub locked: bool,
  /// 是否高亮，0 / 1。
  #[serde(default)]
  pub highlight: bool,
  #[serde(default)]
  pub extra: Option<Value>,
  /// 成员。写入引用前会确认成员仍存在且未删除。
  #[serde(default)]
  pub member_ids: Vec<String>,
  #[serde(default)]
  pub tag_ids: Vec<String>,
  #[serde(default)]
  pub place_ids: Vec<String>,
}

/// 更新手记。没传的字段保持原值。要把扩展字段清掉时，用 `clear_extra`。
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JournalPatch {
  pub kind: Option<String>,
  pub occurred_at: Option<i64>,
  pub title: Option<String>,
  pub body: Option<String>,
  pub mood: Option<String>,
  pub locked: Option<bool>,
  pub highlight: Option<bool>,
  pub extra: Option<Value>,
  pub member_ids: Option<Vec<String>>,
  pub tag_ids: Option<Vec<String>>,
  pub place_ids: Option<Vec<String>>,
  /// 清掉扩展字段。
  pub clear_extra: bool,
}

impl JournalPatch {
  /// 没有任何要改的字段。
  pub(super) fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}
