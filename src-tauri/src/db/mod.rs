pub mod commands;
mod constants;
mod crypto;
mod dto;
mod error;
mod migrate;
mod state;
mod storage;

use std::path::PathBuf;

pub(crate) use error::DbError;
pub(crate) use state::DbState;

/// 用应用数据目录创建数据库句柄。建库和解锁后会跑 `migrations/` 里的脚本。
pub fn app_state(app_data_dir: PathBuf) -> state::DbState {
  state::DbState::new(app_data_dir)
}
