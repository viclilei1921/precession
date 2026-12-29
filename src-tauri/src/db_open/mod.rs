//! 明文库。启动即可打开，锁定加密库时不关闭。设置和日常书库走这里。

mod constants;
mod migrate;
mod state;

use std::path::PathBuf;

pub(crate) use state::OpenState;

/// 用应用数据目录打开明文库。失败时应用启动失败。
pub fn app_state(app_data_dir: PathBuf) -> Result<state::OpenState, crate::db_vault::DbError> {
  state::OpenState::open(app_data_dir)
}
