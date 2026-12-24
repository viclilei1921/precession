//! 计划模块用到的固定值。

/// 计划在共用引用表里的 owner。
pub const OWNER: &str = "plan";

/// 草稿
pub const STATUS_DRAFT: &str = "draft";
/// 已安排
pub const STATUS_SCHEDULED: &str = "scheduled";
/// 已完成
pub const STATUS_DONE: &str = "done";

/// 允许的状态
pub const STATUSES: &[&str] = &[STATUS_DRAFT, STATUS_SCHEDULED, STATUS_DONE];

/// 每天
pub const REPEAT_DAILY: &str = "daily";
/// 每周
pub const REPEAT_WEEKLY: &str = "weekly";
/// 每月
pub const REPEAT_MONTHLY: &str = "monthly";
/// 每年
pub const REPEAT_YEARLY: &str = "yearly";

/// 允许的重复种类
pub const REPEAT_KINDS: &[&str] = &[REPEAT_DAILY, REPEAT_WEEKLY, REPEAT_MONTHLY, REPEAT_YEARLY];
