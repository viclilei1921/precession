use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 挂在书籍或书摘上的附件。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookUpload {
  pub id: String,
  /// 附件类型。`book` / `cover` / `image` / `file`。
  pub kind: String,
  /// 附件名称。
  pub name: String,
  /// 附件 MIME 类型。
  pub mime: String,
  /// 附件大小，字节。
  pub size: i64,
  /// 显示顺序，从 0 起。
  pub sort: i64,
}

/// 书架上的一本书。时间都是 Unix 毫秒。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
  pub id: String,
  pub title: String,
  /// 副标题。空字符串表示未填。
  pub subtitle: String,
  /// 作者。空字符串表示未填。
  pub author: String,
  /// 出版社。空字符串表示未填。
  pub publisher: String,
  /// ISBN。空字符串表示未填。
  pub isbn: String,
  /// `want` / `reading` / `finished` / `dropped`。
  pub status: String,
  /// 阅读进度，0 到 1。
  pub progress: f64,
  /// 当前页。空表示还没有页码进度。
  pub current_page: Option<i64>,
  /// 总页数。空表示未知。
  pub total_pages: Option<i64>,
  /// 评分。空表示未评。
  pub rating: Option<i64>,
  /// 开始阅读时间，Unix 毫秒。
  pub started_at: Option<i64>,
  /// 读完时间，Unix 毫秒。
  pub finished_at: Option<i64>,
  /// 书架内排序。
  pub sort: i64,
  /// 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  pub extra: Option<Value>,
  /// 附件。
  pub uploads: Vec<BookUpload>,
  /// 创建时间，Unix 毫秒。
  pub created_at: i64,
  /// 更新时间，Unix 毫秒。
  pub updated_at: i64,
}

/// 列出书籍的条件。
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BookQuery {
  /// `want` / `reading` / `finished` / `dropped`。空则不限状态。
  pub status: Option<String>,
}

/// 新建书籍。省略的字段用默认值。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookInput {
  pub title: String,
  #[serde(default)]
  pub subtitle: String,
  #[serde(default)]
  pub author: String,
  #[serde(default)]
  pub publisher: String,
  #[serde(default)]
  pub isbn: String,
  /// 省略则用 `want`。
  #[serde(default)]
  pub status: Option<String>,
  /// 省略则用 0。
  #[serde(default)]
  pub progress: Option<f64>,
  #[serde(default)]
  pub current_page: Option<i64>,
  #[serde(default)]
  pub total_pages: Option<i64>,
  #[serde(default)]
  pub rating: Option<i64>,
  #[serde(default)]
  pub started_at: Option<i64>,
  #[serde(default)]
  pub finished_at: Option<i64>,
  #[serde(default)]
  pub sort: Option<i64>,
  #[serde(default)]
  pub extra: Option<Value>,
}

/// 更新书籍。没传的字段保持原值。要把可空字段清掉时，用对应的 `clear_*`。
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BookPatch {
  pub title: Option<String>,
  pub subtitle: Option<String>,
  pub author: Option<String>,
  pub publisher: Option<String>,
  pub isbn: Option<String>,
  pub status: Option<String>,
  pub progress: Option<f64>,
  pub current_page: Option<i64>,
  pub total_pages: Option<i64>,
  pub rating: Option<i64>,
  pub started_at: Option<i64>,
  pub finished_at: Option<i64>,
  pub sort: Option<i64>,
  pub extra: Option<Value>,
  /// 清掉当前页。
  pub clear_current_page: bool,
  /// 清掉总页数。
  pub clear_total_pages: bool,
  /// 清掉评分。
  pub clear_rating: bool,
  /// 清掉开始阅读时间。
  pub clear_started_at: bool,
  /// 清掉读完时间。
  pub clear_finished_at: bool,
  /// 清掉扩展字段。
  pub clear_extra: bool,
}

impl BookPatch {
  /// 没有任何要改的字段。
  pub(super) fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

/// 一条书摘或读书笔记。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookNote {
  pub id: String,
  /// 所属书籍。
  pub book_id: String,
  /// `excerpt` / `note`。
  pub kind: String,
  /// 发生时间，Unix 毫秒。
  pub occurred_at: i64,
  /// 标题。空字符串表示未填。
  pub title: String,
  pub body: String,
  /// 章节。空字符串表示未填。
  pub chapter: String,
  /// 书内位置。空字符串表示未填。
  pub location: String,
  /// 是否高亮，0 / 1。
  pub highlight: bool,
  /// 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  pub extra: Option<Value>,
  /// 附件。
  pub uploads: Vec<BookUpload>,
  /// 创建时间，Unix 毫秒。
  pub created_at: i64,
  /// 更新时间，Unix 毫秒。
  pub updated_at: i64,
}

/// 新建书摘或笔记。省略的字段用默认值。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookNoteInput {
  /// 所属书籍。
  pub book_id: String,
  /// `excerpt` / `note`。
  pub kind: String,
  /// 发生时间。省略则用当前 Unix 毫秒。
  #[serde(default)]
  pub occurred_at: Option<i64>,
  #[serde(default)]
  pub title: String,
  #[serde(default)]
  pub body: String,
  #[serde(default)]
  pub chapter: String,
  #[serde(default)]
  pub location: String,
  #[serde(default)]
  pub highlight: bool,
  #[serde(default)]
  pub extra: Option<Value>,
}

/// 更新书摘或笔记。没传的字段保持原值。要把扩展字段清掉时，用 `clear_extra`。
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BookNotePatch {
  pub kind: Option<String>,
  pub occurred_at: Option<i64>,
  pub title: Option<String>,
  pub body: Option<String>,
  pub chapter: Option<String>,
  pub location: Option<String>,
  pub highlight: Option<bool>,
  pub extra: Option<Value>,
  /// 清掉扩展字段。
  pub clear_extra: bool,
}

impl BookNotePatch {
  /// 没有任何要改的字段。
  pub(super) fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}
