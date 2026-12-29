//! 手记模块用到的固定值。

/// 手记在共用引用表里的 owner。
pub const OWNER: &str = "journal";

/// 日记
pub const KIND_DIARY: &str = "diary";
/// 灵感
pub const KIND_SPARK: &str = "spark";
/// 写作
pub const KIND_WRITING: &str = "writing";

/// 允许的手记类型
pub const KINDS: &[&str] = &[KIND_DIARY, KIND_SPARK, KIND_WRITING];

/// 灵感到写作
pub const LINK_SPARK_TO_WRITING: &str = "spark_to_writing";
/// 写作到日记
pub const LINK_WRITING_TO_DIARY: &str = "writing_to_diary";

/// 允许的流转种类
pub const LINK_KINDS: &[&str] = &[LINK_SPARK_TO_WRITING, LINK_WRITING_TO_DIARY];
