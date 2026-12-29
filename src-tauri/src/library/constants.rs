//! 书库模块用到的固定值。

/// 书籍在附件表里的 owner。
pub const OWNER_BOOK: &str = "book";

/// 书摘在附件表里的 owner。
pub const OWNER_NOTE: &str = "book_note";

/// 想读
pub const STATUS_WANT: &str = "want";
/// 在读
pub const STATUS_READING: &str = "reading";
/// 读完
pub const STATUS_FINISHED: &str = "finished";
/// 放下
pub const STATUS_DROPPED: &str = "dropped";

/// 允许的阅读状态
pub const STATUSES: &[&str] = &[STATUS_WANT, STATUS_READING, STATUS_FINISHED, STATUS_DROPPED];

/// 书摘
pub const KIND_EXCERPT: &str = "excerpt";
/// 笔记
pub const KIND_NOTE: &str = "note";

/// 允许的书摘类型
pub const NOTE_KINDS: &[&str] = &[KIND_EXCERPT, KIND_NOTE];
