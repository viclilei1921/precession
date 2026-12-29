//! 成长模块用到的固定值。

/// 成长记录在共用引用表里的 owner。
pub const OWNER: &str = "growth";

/// 里程碑
pub const KIND_MILESTONE: &str = "milestone";
/// 瞬间
pub const KIND_MOMENT: &str = "moment";

/// 允许的成长记录类型
pub const KINDS: &[&str] = &[KIND_MILESTONE, KIND_MOMENT];
