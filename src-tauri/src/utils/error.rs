//! 跨模块共用的对外错误码。
//!
//! 模块号从 10 起。`10` 是公共段：`1001` 未解锁，`1002` 操作失败。
//! 各业务模块的 Locked / Internal 变体序列化时走这里的码。

/// 数据库未解锁。
pub(crate) const LOCKED: u16 = 1001;
/// 操作失败。
pub(crate) const INTERNAL: u16 = 1002;
