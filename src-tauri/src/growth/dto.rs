use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 挂在成长记录上的附件
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthUpload {
  pub id: String,
  /// 附件类型。`image` / `video` / `audio` / `file`。
  pub kind: String,
  /// 附件名称。
  pub name: String,
  /// 附件 MIME 类型。
  pub mime: String,
  /// 附件大小，字节。
  pub size: i64,
  /// 在成长记录中的排序，从 0 起。
  pub sort: i64,
}

/// 一条成长记录。时间都是 Unix 毫秒。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Growth {
  pub id: String,
  /// `milestone` / `moment`。
  pub kind: String,
  /// 这条记录属于谁。
  pub member_id: String,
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
  /// 一起出现的成员。不含主体 `member_id`。
  pub member_ids: Vec<String>,
  /// 标签。
  pub tag_ids: Vec<String>,
  /// 地点。
  pub place_ids: Vec<String>,
  /// 附件。
  pub uploads: Vec<GrowthUpload>,
  /// 创建时间，Unix 毫秒。
  pub created_at: i64,
  /// 更新时间，Unix 毫秒。
  pub updated_at: i64,
}

/// 列出成长记录的条件。`from` 含、`to` 不含。
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GrowthQuery {
  /// 主体成员。空则不限。
  pub member_id: Option<String>,
  /// `milestone` / `moment`。空则不限类型。
  pub kind: Option<String>,
  /// 开始时间。Unix 毫秒。
  pub from: Option<i64>,
  /// 结束时间。Unix 毫秒。
  pub to: Option<i64>,
  /// 是否只看高亮。空则不限。
  pub highlight: Option<bool>,
}

/// 新建成长记录。省略的字段用默认值。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthInput {
  /// `milestone` / `moment`。
  pub kind: String,
  /// 这条记录属于谁。
  pub member_id: String,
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
  /// 一起出现的成员。写入引用前会确认成员仍存在且未删除。
  #[serde(default)]
  pub member_ids: Vec<String>,
  #[serde(default)]
  pub tag_ids: Vec<String>,
  #[serde(default)]
  pub place_ids: Vec<String>,
}

/// 更新成长记录。没传的字段保持原值。要把扩展字段清掉时，用 `clear_extra`。
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GrowthPatch {
  pub kind: Option<String>,
  pub member_id: Option<String>,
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

impl GrowthPatch {
  /// 没有任何要改的字段。
  pub(super) fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

/// 一次身高体重。身高和头围是毫米，体重是克。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthMeasure {
  pub id: String,
  /// 这次测量属于谁。
  pub member_id: String,
  /// 测量时间，Unix 毫秒。
  pub occurred_at: i64,
  /// 身高，毫米。
  pub height_mm: i64,
  /// 体重，克。
  pub weight_g: i64,
  /// 头围，毫米。空表示这次没量。
  pub head_mm: Option<i64>,
  /// 备注。空字符串表示未填。
  pub note: String,
  /// 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  pub extra: Option<Value>,
  /// 创建时间，Unix 毫秒。
  pub created_at: i64,
  /// 更新时间，Unix 毫秒。
  pub updated_at: i64,
}

/// 新建一次身高体重。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthMeasureInput {
  /// 这次测量属于谁。
  pub member_id: String,
  /// 测量时间。省略则用当前 Unix 毫秒。
  #[serde(default)]
  pub occurred_at: Option<i64>,
  /// 身高，毫米。必须大于 0。
  pub height_mm: i64,
  /// 体重，克。必须大于 0。
  pub weight_g: i64,
  /// 头围，毫米。空表示这次没量。有值时必须大于 0。
  #[serde(default)]
  pub head_mm: Option<i64>,
  /// 备注。空字符串表示未填。
  #[serde(default)]
  pub note: String,
  #[serde(default)]
  pub extra: Option<Value>,
}

/// 更新一次身高体重。没传的字段保持原值。要把可空字段清掉时，用对应的 `clear_*`。
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GrowthMeasurePatch {
  pub member_id: Option<String>,
  pub occurred_at: Option<i64>,
  pub height_mm: Option<i64>,
  pub weight_g: Option<i64>,
  pub head_mm: Option<i64>,
  pub note: Option<String>,
  pub extra: Option<Value>,
  /// 清掉这次没量的头围。
  pub clear_head_mm: bool,
  /// 清掉扩展字段。
  pub clear_extra: bool,
}

impl GrowthMeasurePatch {
  /// 没有任何要改的字段。
  pub(super) fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}
