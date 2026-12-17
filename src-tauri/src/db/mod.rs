pub mod commands;
mod constants;
mod crypto;
mod dto;
mod error;
mod state;
mod storage;

use std::path::PathBuf;

/// 用应用数据目录创建数据库句柄。业务表以后通过 `with_migrators` 挂上。
pub fn app_state(app_data_dir: PathBuf) -> state::DbState {
  state::DbState::new(app_data_dir)
}
