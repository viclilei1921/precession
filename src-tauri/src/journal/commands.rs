use tauri::State;
use tauri::async_runtime::spawn_blocking;

use super::dto::{Journal, JournalInput, JournalLink, JournalPatch, JournalQuery};
use super::error::JournalError;
use super::service;
use crate::db_vault::DbState;

/// 列出未删除的手记。列表不带流转。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `query` - 筛选条件。空则列出全部
///
/// # Returns
///
/// * `Ok(Vec<Journal>)` - 手记列表
/// * `Err(JournalError)` - 读取失败
///
/// # Errors
///
/// * [`JournalError::KindInvalid`] - 类型不正确
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_list(
  state: State<'_, DbState>,
  query: Option<JournalQuery>,
) -> Result<Vec<Journal>, JournalError> {
  let db = state.inner().clone();
  let query = query.unwrap_or_default();
  spawn_blocking(move || {
    let query = service::prepare_query(query)?;
    service::list_journals(&db, &query)
  })
  .await
  .map_err(|err| JournalError::internal("journal list task", err))?
}

/// 读取一条手记，带流转。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 手记 id
///
/// # Returns
///
/// * `Ok(Journal)` - 手记详情
/// * `Err(JournalError)` - 读取失败
///
/// # Errors
///
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_get(state: State<'_, DbState>, id: String) -> Result<Journal, JournalError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::get_journal(&db, id.as_str()))
    .await
    .map_err(|err| JournalError::internal("journal get task", err))?
}

/// 新建手记。标题去掉首尾空白后不能为空。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `input` - 手记内容
///
/// # Returns
///
/// * `Ok(Journal)` - 新建后的手记
/// * `Err(JournalError)` - 创建失败
///
/// # Errors
///
/// * [`JournalError::TitleEmpty`] - 标题为空
/// * [`JournalError::KindInvalid`] - 类型不正确
/// * [`JournalError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`JournalError::ReferencedMissing`] - 引用不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_create(state: State<'_, DbState>, input: JournalInput) -> Result<Journal, JournalError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_input(input)?;
    service::create(&db, input)
  })
  .await
  .map_err(|err| JournalError::internal("journal create task", err))?
}

/// 更新手记。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 手记 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(Journal)` - 更新后的手记
/// * `Err(JournalError)` - 更新失败
///
/// # Errors
///
/// * [`JournalError::TitleEmpty`] - 标题为空
/// * [`JournalError::KindInvalid`] - 类型不正确
/// * [`JournalError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::LinkInvalid`] - 已有流转与新类型对不上
/// * [`JournalError::ReferencedMissing`] - 引用不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_update(
  state: State<'_, DbState>,
  id: String,
  patch: JournalPatch,
) -> Result<Journal, JournalError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_patch(patch)?;
    service::update(&db, id.as_str(), patch)
  })
  .await
  .map_err(|err| JournalError::internal("journal update task", err))?
}

/// 软删手记，并清掉流转和共用引用。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 手记 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(JournalError)` - 删除失败
///
/// # Errors
///
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_delete(state: State<'_, DbState>, id: String) -> Result<(), JournalError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::delete(&db, id.as_str()))
    .await
    .map_err(|err| JournalError::internal("journal delete task", err))?
}

/// 列出与手记相关的流转。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `journal_id` - 手记 id
///
/// # Returns
///
/// * `Ok(Vec<JournalLink>)` - 流转列表
/// * `Err(JournalError)` - 读取失败
///
/// # Errors
///
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_link_list(
  state: State<'_, DbState>,
  journal_id: String,
) -> Result<Vec<JournalLink>, JournalError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::link_list(&db, journal_id.as_str()))
    .await
    .map_err(|err| JournalError::internal("journal link list task", err))?
}

/// 建立手记流转。两端类型必须和流转种类对得上。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `from_id` - 来源手记
/// * `to_id` - 目标手记
/// * `kind` - 流转种类
///
/// # Returns
///
/// * `Ok(JournalLink)` - 新建后的流转
/// * `Err(JournalError)` - 创建失败
///
/// # Errors
///
/// * [`JournalError::KindInvalid`] - 流转种类不正确
/// * [`JournalError::LinkInvalid`] - 两端类型对不上，或两端是同一条手记
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::LinkTaken`] - 流转已存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_link_create(
  state: State<'_, DbState>,
  from_id: String,
  to_id: String,
  kind: String,
) -> Result<JournalLink, JournalError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let kind = service::prepare_link_kind(&kind)?;
    service::link_create(&db, from_id.as_str(), to_id.as_str(), &kind)
  })
  .await
  .map_err(|err| JournalError::internal("journal link create task", err))?
}

/// 删一条流转。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 流转 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(JournalError)` - 删除失败
///
/// # Errors
///
/// * [`JournalError::LinkNotFound`] - 流转不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
#[tauri::command]
pub async fn journal_link_delete(state: State<'_, DbState>, id: String) -> Result<(), JournalError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::link_delete(&db, id.as_str()))
    .await
    .map_err(|err| JournalError::internal("journal link delete task", err))?
}
