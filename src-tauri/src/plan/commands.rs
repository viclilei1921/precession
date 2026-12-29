use tauri::State;
use tauri::async_runtime::spawn_blocking;

use super::dto::{Plan, PlanComment, PlanGroup, PlanGroupInput, PlanGroupPatch, PlanInput, PlanPatch, PlanQuery};
use super::error::PlanError;
use super::service;
use crate::db_vault::DbState;

/// 列出未删除的计划。列表不带评论。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `query` - 筛选条件。空则列出全部
///
/// # Returns
///
/// * `Ok(Vec<Plan>)` - 计划列表
/// * `Err(PlanError)` - 读取失败
///
/// # Errors
///
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_list(state: State<'_, DbState>, query: Option<PlanQuery>) -> Result<Vec<Plan>, PlanError> {
  let db = state.inner().clone();
  let query = query.unwrap_or_default();
  spawn_blocking(move || service::list_plans(&db, &query))
    .await
    .map_err(|err| PlanError::internal("plan list task", err))?
}

/// 读取一条计划，带评论。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 计划 id
///
/// # Returns
///
/// * `Ok(Plan)` - 计划详情
/// * `Err(PlanError)` - 读取失败
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_get(state: State<'_, DbState>, id: String) -> Result<Plan, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::get_plan(&db, id.as_str()))
    .await
    .map_err(|err| PlanError::internal("plan get task", err))?
}

/// 新建计划。标题去掉首尾空白后不能为空。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `input` - 计划内容
///
/// # Returns
///
/// * `Ok(Plan)` - 新建后的计划
/// * `Err(PlanError)` - 创建失败
///
/// # Errors
///
/// * [`PlanError::TitleEmpty`] - 标题为空
/// * [`PlanError::StatusInvalid`] - 状态不正确
/// * [`PlanError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`PlanError::ReferencedMissing`] - 清单或父计划不存在
/// * [`PlanError::ParentInvalid`] - 父计划不正确
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_create(state: State<'_, DbState>, input: PlanInput) -> Result<Plan, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_input(input)?;
    service::create(&db, input)
  })
  .await
  .map_err(|err| PlanError::internal("plan create task", err))?
}

/// 更新计划。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 计划 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(Plan)` - 更新后的计划
/// * `Err(PlanError)` - 更新失败
///
/// # Errors
///
/// * [`PlanError::TitleEmpty`] - 标题为空
/// * [`PlanError::StatusInvalid`] - 状态不正确
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::ParentInvalid`] - 父计划不正确
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_update(state: State<'_, DbState>, id: String, patch: PlanPatch) -> Result<Plan, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_patch(patch)?;
    service::update(&db, id.as_str(), patch)
  })
  .await
  .map_err(|err| PlanError::internal("plan update task", err))?
}

/// 把计划标成已完成，并记下完成时间和结果。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 计划 id
/// * `result` - 完成结果
///
/// # Returns
///
/// * `Ok(Plan)` - 完成后的计划
/// * `Err(PlanError)` - 完成失败
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_complete(state: State<'_, DbState>, id: String, result: String) -> Result<Plan, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::complete(&db, id.as_str(), result.as_str()))
    .await
    .map_err(|err| PlanError::internal("plan complete task", err))?
}

/// 软删计划，并清掉步骤、重复、提醒、评论和共用引用。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 计划 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(PlanError)` - 删除失败
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_delete(state: State<'_, DbState>, id: String) -> Result<(), PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::delete(&db, id.as_str()))
    .await
    .map_err(|err| PlanError::internal("plan delete task", err))?
}

/// 列出未删除的清单。
///
/// # Arguments
///
/// * `state` - 数据库句柄
///
/// # Returns
///
/// * `Ok(Vec<PlanGroup>)` - 清单列表
/// * `Err(PlanError)` - 读取失败
///
/// # Errors
///
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_group_list(state: State<'_, DbState>) -> Result<Vec<PlanGroup>, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::group_list(&db))
    .await
    .map_err(|err| PlanError::internal("plan group list task", err))?
}

/// 新建清单。未删除的名称不能重复。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `input` - 清单内容
///
/// # Returns
///
/// * `Ok(PlanGroup)` - 新建后的清单
/// * `Err(PlanError)` - 创建失败
///
/// # Errors
///
/// * [`PlanError::NameEmpty`] - 名称为空
/// * [`PlanError::NameTaken`] - 名称已被使用
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_group_create(state: State<'_, DbState>, input: PlanGroupInput) -> Result<PlanGroup, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_group(input)?;
    service::group_create(&db, input)
  })
  .await
  .map_err(|err| PlanError::internal("plan group create task", err))?
}

/// 更新清单。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 清单 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(PlanGroup)` - 更新后的清单
/// * `Err(PlanError)` - 更新失败
///
/// # Errors
///
/// * [`PlanError::NameEmpty`] - 名称为空
/// * [`PlanError::NameTaken`] - 名称已被使用
/// * [`PlanError::GroupNotFound`] - 清单不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_group_update(
  state: State<'_, DbState>,
  id: String,
  patch: PlanGroupPatch,
) -> Result<PlanGroup, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_group_patch(patch)?;
    service::group_update(&db, id.as_str(), patch)
  })
  .await
  .map_err(|err| PlanError::internal("plan group update task", err))?
}

/// 软删清单，并把其中计划的清单引用置空。系统清单不能删。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 清单 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(PlanError)` - 删除失败
///
/// # Errors
///
/// * [`PlanError::GroupProtected`] - 系统清单不能删除
/// * [`PlanError::GroupNotFound`] - 清单不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_group_delete(state: State<'_, DbState>, id: String) -> Result<(), PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::group_delete(&db, id.as_str()))
    .await
    .map_err(|err| PlanError::internal("plan group delete task", err))?
}

/// 给计划加一条评论。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `plan_id` - 计划 id
/// * `body` - 评论正文
///
/// # Returns
///
/// * `Ok(PlanComment)` - 新建后的评论
/// * `Err(PlanError)` - 创建失败
///
/// # Errors
///
/// * [`PlanError::CommentEmpty`] - 评论为空
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_comment_create(
  state: State<'_, DbState>,
  plan_id: String,
  body: String,
) -> Result<PlanComment, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let body = service::prepare_comment(&body)?;
    service::comment_create(&db, plan_id.as_str(), &body)
  })
  .await
  .map_err(|err| PlanError::internal("plan comment create task", err))?
}

/// 改一条评论。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 评论 id
/// * `body` - 评论正文
///
/// # Returns
///
/// * `Ok(PlanComment)` - 更新后的评论
/// * `Err(PlanError)` - 更新失败
///
/// # Errors
///
/// * [`PlanError::CommentEmpty`] - 评论为空
/// * [`PlanError::CommentNotFound`] - 评论不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_comment_update(
  state: State<'_, DbState>,
  id: String,
  body: String,
) -> Result<PlanComment, PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let body = service::prepare_comment(&body)?;
    service::comment_update(&db, id.as_str(), &body)
  })
  .await
  .map_err(|err| PlanError::internal("plan comment update task", err))?
}

/// 删一条评论。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 评论 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(PlanError)` - 删除失败
///
/// # Errors
///
/// * [`PlanError::CommentNotFound`] - 评论不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
#[tauri::command]
pub async fn plan_comment_delete(state: State<'_, DbState>, id: String) -> Result<(), PlanError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::comment_delete(&db, id.as_str()))
    .await
    .map_err(|err| PlanError::internal("plan comment delete task", err))?
}
