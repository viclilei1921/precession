use tauri::State;
use tauri::async_runtime::spawn_blocking;

use super::dto::{
  Growth, GrowthInput, GrowthMeasure, GrowthMeasureInput, GrowthMeasurePatch, GrowthPatch, GrowthQuery,
};
use super::error::GrowthError;
use super::service;
use crate::db_vault::DbState;

/// 列出未删除的成长记录。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `query` - 筛选条件。空则列出全部
///
/// # Returns
///
/// * `Ok(Vec<Growth>)` - 成长记录列表
/// * `Err(GrowthError)` - 读取失败
///
/// # Errors
///
/// * [`GrowthError::KindInvalid`] - 类型不正确
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_list(state: State<'_, DbState>, query: Option<GrowthQuery>) -> Result<Vec<Growth>, GrowthError> {
  let db = state.inner().clone();
  let query = query.unwrap_or_default();
  spawn_blocking(move || {
    let query = service::prepare_query(query)?;
    service::list_growths(&db, &query)
  })
  .await
  .map_err(|err| GrowthError::internal("growth list task", err))?
}

/// 读取一条成长记录。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 成长记录 id
///
/// # Returns
///
/// * `Ok(Growth)` - 成长记录详情
/// * `Err(GrowthError)` - 读取失败
///
/// # Errors
///
/// * [`GrowthError::NotFound`] - 成长记录不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_get(state: State<'_, DbState>, id: String) -> Result<Growth, GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::get_growth(&db, id.as_str()))
    .await
    .map_err(|err| GrowthError::internal("growth get task", err))?
}

/// 新建成长记录。标题去掉首尾空白后不能为空。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `input` - 成长记录内容
///
/// # Returns
///
/// * `Ok(Growth)` - 新建后的成长记录
/// * `Err(GrowthError)` - 创建失败
///
/// # Errors
///
/// * [`GrowthError::TitleEmpty`] - 标题为空
/// * [`GrowthError::KindInvalid`] - 类型不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_create(state: State<'_, DbState>, input: GrowthInput) -> Result<Growth, GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_input(input)?;
    service::create(&db, input)
  })
  .await
  .map_err(|err| GrowthError::internal("growth create task", err))?
}

/// 更新成长记录。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 成长记录 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(Growth)` - 更新后的成长记录
/// * `Err(GrowthError)` - 更新失败
///
/// # Errors
///
/// * [`GrowthError::TitleEmpty`] - 标题为空
/// * [`GrowthError::KindInvalid`] - 类型不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::NotFound`] - 成长记录不存在
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_update(state: State<'_, DbState>, id: String, patch: GrowthPatch) -> Result<Growth, GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_patch(patch)?;
    service::update(&db, id.as_str(), patch)
  })
  .await
  .map_err(|err| GrowthError::internal("growth update task", err))?
}

/// 软删成长记录，并清掉共用引用。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 成长记录 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(GrowthError)` - 删除失败
///
/// # Errors
///
/// * [`GrowthError::NotFound`] - 成长记录不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_delete(state: State<'_, DbState>, id: String) -> Result<(), GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::delete(&db, id.as_str()))
    .await
    .map_err(|err| GrowthError::internal("growth delete task", err))?
}

/// 按成员列出未删除的测量。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `member_id` - 成员 id
///
/// # Returns
///
/// * `Ok(Vec<GrowthMeasure>)` - 测量列表
/// * `Err(GrowthError)` - 读取失败
///
/// # Errors
///
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_measure_list(
  state: State<'_, DbState>,
  member_id: String,
) -> Result<Vec<GrowthMeasure>, GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let member_id = service::prepare_member_id(&member_id)?;
    service::list_measures(&db, member_id.as_str())
  })
  .await
  .map_err(|err| GrowthError::internal("growth measure list task", err))?
}

/// 读取一条测量。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 测量 id
///
/// # Returns
///
/// * `Ok(GrowthMeasure)` - 测量详情
/// * `Err(GrowthError)` - 读取失败
///
/// # Errors
///
/// * [`GrowthError::MeasureNotFound`] - 测量不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_measure_get(state: State<'_, DbState>, id: String) -> Result<GrowthMeasure, GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::get_measure(&db, id.as_str()))
    .await
    .map_err(|err| GrowthError::internal("growth measure get task", err))?
}

/// 新建一次身高体重。身高、体重必须大于 0。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `input` - 测量内容
///
/// # Returns
///
/// * `Ok(GrowthMeasure)` - 新建后的测量
/// * `Err(GrowthError)` - 创建失败
///
/// # Errors
///
/// * [`GrowthError::MeasureInvalid`] - 测量数值不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_measure_create(
  state: State<'_, DbState>,
  input: GrowthMeasureInput,
) -> Result<GrowthMeasure, GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_measure_input(input)?;
    service::create_measure(&db, input)
  })
  .await
  .map_err(|err| GrowthError::internal("growth measure create task", err))?
}

/// 更新一次身高体重。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 测量 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(GrowthMeasure)` - 更新后的测量
/// * `Err(GrowthError)` - 更新失败
///
/// # Errors
///
/// * [`GrowthError::MeasureInvalid`] - 测量数值不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::MeasureNotFound`] - 测量不存在
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_measure_update(
  state: State<'_, DbState>,
  id: String,
  patch: GrowthMeasurePatch,
) -> Result<GrowthMeasure, GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_measure_patch(patch)?;
    service::update_measure(&db, id.as_str(), patch)
  })
  .await
  .map_err(|err| GrowthError::internal("growth measure update task", err))?
}

/// 软删一次身高体重。
///
/// # Arguments
///
/// * `state` - 数据库句柄
/// * `id` - 测量 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(GrowthError)` - 删除失败
///
/// # Errors
///
/// * [`GrowthError::MeasureNotFound`] - 测量不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
#[tauri::command]
pub async fn growth_measure_delete(state: State<'_, DbState>, id: String) -> Result<(), GrowthError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::delete_measure(&db, id.as_str()))
    .await
    .map_err(|err| GrowthError::internal("growth measure delete task", err))?
}
