use tauri::State;
use tauri::async_runtime::spawn_blocking;

use super::dto::DbStatus;
use super::error::DbError;
use super::state::DbState;

/// 返回数据库是否存在、当前进程是否已解锁。
#[tauri::command]
pub fn db_status(state: State<'_, DbState>) -> Result<DbStatus, DbError> {
  Ok(state.status())
}

/// 用密码和确认密码创建数据库。Argon2id 放在阻塞线程上，避免卡住界面。
#[tauri::command]
pub async fn db_create(state: State<'_, DbState>, password: String, password_confirm: String) -> Result<(), DbError> {
  let state = state.inner().clone();
  let result = spawn_blocking(move || state.create(password.as_str(), password_confirm.as_str()))
    .await
    .map_err(|_| DbError::Internal)
    .flatten();
  log_db_result(result)
}

/// 用密码解锁数据库。
#[tauri::command]
pub async fn db_unlock(state: State<'_, DbState>, password: String) -> Result<(), DbError> {
  let state = state.inner().clone();
  let result = spawn_blocking(move || state.unlock(password.as_str())).await.map_err(|_| DbError::Internal).flatten();
  log_db_result(result)
}

/// 锁定数据库，只清掉内存中的会话。
#[tauri::command]
pub fn db_lock(state: State<'_, DbState>) -> Result<(), DbError> {
  log_db_result(state.lock())
}

/// 在命令边界记下失败。不记录密码。
fn log_db_result<T>(result: Result<T, DbError>) -> Result<T, DbError> {
  if let Err(err) = &result {
    match err {
      DbError::Io | DbError::Corrupt | DbError::Internal => log::error!("{err}"),
      DbError::WrongPassword
      | DbError::PasswordMismatch
      | DbError::PasswordEmpty
      | DbError::PasswordTooShort
      | DbError::AlreadyExists
      | DbError::NotFound
      | DbError::Locked
      | DbError::AlreadyUnlocked => log::debug!("{err}"),
    }
  }
  result
}
