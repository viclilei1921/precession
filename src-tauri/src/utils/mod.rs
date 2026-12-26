//! 各模块共用的小方法。

mod error;
mod time;

pub(crate) use error::{INTERNAL, LOCKED};
pub(crate) use time::{new_id, now_unix_ms};
