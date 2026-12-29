//! 计划的业务判断。参数整理在 commands，读写在 repository。

use rusqlite::Connection;

use super::constants::{STATUS_DONE, STATUSES};
use super::dto::{
  Plan, PlanComment, PlanGroup, PlanGroupInput, PlanGroupPatch, PlanInput, PlanPatch, PlanQuery, PlanRepeatInput,
  PlanStepInput, repeat_kind_ok,
};
use super::error::PlanError;
use super::repository;
use crate::db_vault::DbState;
use crate::utils::now_unix_ms;
use serde_json::Value;

/// 列出未删除的计划。列表不带评论。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `query` - 筛选条件
///
/// # Errors
///
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn list_plans(db: &DbState, query: &PlanQuery) -> Result<Vec<Plan>, PlanError> {
  db.with_conn(|conn| repository::list_plans(conn, query))
}

/// 读取一条计划，带评论。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 计划 id
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn get_plan(db: &DbState, id: &str) -> Result<Plan, PlanError> {
  db.with_conn(|conn| repository::get_plan(conn, id))
}

/// 新建计划。清单和父计划必须指向仍存在的行。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `input` - 已整理过的计划内容
///
/// # Errors
///
/// * [`PlanError::ReferencedMissing`] - 清单或父计划不存在
/// * [`PlanError::ParentInvalid`] - 父计划不正确
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn create(db: &DbState, input: PlanInput) -> Result<Plan, PlanError> {
  db.with_conn(|conn| {
    if let Some(group_id) = &input.group_id {
      ensure_group(conn, group_id)?;
    }
    if let Some(parent_id) = &input.parent_id {
      ensure_parent(conn, None, parent_id)?;
    }
    repository::create(conn, &input)
  })
}

/// 更新计划。空补丁直接返回当前行。父链不能成环。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 计划 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::ReferencedMissing`] - 清单或父计划不存在
/// * [`PlanError::ParentInvalid`] - 父链成环或父计划不正确
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn update(db: &DbState, id: &str, patch: PlanPatch) -> Result<Plan, PlanError> {
  db.with_conn(|conn| {
    if patch.is_empty() {
      return repository::get_plan(conn, id);
    }
    if let Some(group_id) = &patch.group_id {
      if !patch.clear_group_id {
        ensure_group(conn, group_id)?;
      }
    }
    if let Some(parent_id) = &patch.parent_id {
      if !patch.clear_parent_id {
        ensure_parent(conn, Some(id), parent_id)?;
      }
    }
    repository::update(conn, id, &patch)
  })
}

/// 把计划标成已完成，并记下完成时间和结果。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 计划 id
/// * `result` - 完成结果
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn complete(db: &DbState, id: &str, result: &str) -> Result<Plan, PlanError> {
  let now = now_unix_ms();
  db.with_conn(|conn| repository::complete(conn, id, STATUS_DONE, result, now))
}

/// 软删计划，并清掉关联数据。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 计划 id
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn delete(db: &DbState, id: &str) -> Result<(), PlanError> {
  db.with_conn(|conn| repository::delete(conn, id))
}

/// 列出未删除的清单。
///
/// # Arguments
///
/// * `db` - 数据库句柄
///
/// # Errors
///
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn group_list(db: &DbState) -> Result<Vec<PlanGroup>, PlanError> {
  db.with_conn(repository::group_list)
}

/// 新建清单。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `input` - 已整理过的清单内容
///
/// # Errors
///
/// * [`PlanError::NameTaken`] - 名称已被使用
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn group_create(db: &DbState, input: PlanGroupInput) -> Result<PlanGroup, PlanError> {
  db.with_conn(|conn| repository::group_create(conn, &input))
}

/// 更新清单。空补丁直接返回当前行。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 清单 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`PlanError::GroupNotFound`] - 清单不存在
/// * [`PlanError::NameTaken`] - 名称已被使用
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn group_update(db: &DbState, id: &str, patch: PlanGroupPatch) -> Result<PlanGroup, PlanError> {
  db.with_conn(|conn| {
    if patch.is_empty() {
      return repository::group_get(conn, id);
    }
    repository::group_update(conn, id, &patch)
  })
}

/// 软删清单。系统清单拒绝删除。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 清单 id
///
/// # Errors
///
/// * [`PlanError::GroupProtected`] - 系统清单不能删除
/// * [`PlanError::GroupNotFound`] - 清单不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn group_delete(db: &DbState, id: &str) -> Result<(), PlanError> {
  db.with_conn(|conn| {
    let group = repository::group_get(conn, id)?;
    if group.system {
      return Err(PlanError::GroupProtected.note());
    }
    repository::group_delete(conn, id)
  })
}

/// 给仍存在的计划加一条评论。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `plan_id` - 计划 id
/// * `body` - 已整理过的评论正文
///
/// # Errors
///
/// * [`PlanError::NotFound`] - 计划不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn comment_create(db: &DbState, plan_id: &str, body: &str) -> Result<PlanComment, PlanError> {
  db.with_conn(|conn| {
    if !repository::exists(conn, plan_id)? {
      return Err(PlanError::NotFound.note());
    }
    repository::comment_create(conn, plan_id, body)
  })
}

/// 改一条评论。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 评论 id
/// * `body` - 已整理过的评论正文
///
/// # Errors
///
/// * [`PlanError::CommentNotFound`] - 评论不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn comment_update(db: &DbState, id: &str, body: &str) -> Result<PlanComment, PlanError> {
  db.with_conn(|conn| repository::comment_update(conn, id, body))
}

/// 删一条评论。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 评论 id
///
/// # Errors
///
/// * [`PlanError::CommentNotFound`] - 评论不存在
/// * [`PlanError::Locked`] - 数据库未解锁
/// * [`PlanError::Internal`] - 内部错误
pub(super) fn comment_delete(db: &DbState, id: &str) -> Result<(), PlanError> {
  db.with_conn(|conn| repository::comment_delete(conn, id))
}

/// 整理新建参数：去掉空白，并检查标题、状态、扩展、步骤和重复。
///
/// # Arguments
///
/// * `input` - 前端传来的新建内容
///
/// # Errors
///
/// * [`PlanError::TitleEmpty`] - 标题为空
/// * [`PlanError::StatusInvalid`] - 状态不正确
/// * [`PlanError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`PlanError::StepTitleEmpty`] - 步骤标题为空
/// * [`PlanError::RepeatInvalid`] - 重复设置不正确
pub(super) fn prepare_input(mut input: PlanInput) -> Result<PlanInput, PlanError> {
  input.title = input.title.trim().to_string();
  if input.title.is_empty() {
    return Err(PlanError::TitleEmpty.note());
  }
  if !STATUSES.contains(&input.status.as_str()) {
    return Err(PlanError::StatusInvalid.note());
  }
  check_extra(&input.extra)?;
  check_steps(&input.steps)?;
  check_repeat(input.repeat.as_ref())?;
  input.time_zone = input.time_zone.trim().to_string();
  Ok(input)
}

/// 整理更新参数。只检查这次传来的字段。
///
/// # Arguments
///
/// * `patch` - 前端传来的更新内容
///
/// # Errors
///
/// * [`PlanError::TitleEmpty`] - 标题为空
/// * [`PlanError::StatusInvalid`] - 状态不正确
/// * [`PlanError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`PlanError::StepTitleEmpty`] - 步骤标题为空
/// * [`PlanError::RepeatInvalid`] - 重复设置不正确
pub(super) fn prepare_patch(mut patch: PlanPatch) -> Result<PlanPatch, PlanError> {
  if let Some(title) = &patch.title {
    let title = title.trim().to_string();
    if title.is_empty() {
      return Err(PlanError::TitleEmpty.note());
    }
    patch.title = Some(title);
  }
  if let Some(status) = &patch.status {
    if !STATUSES.contains(&status.as_str()) {
      return Err(PlanError::StatusInvalid.note());
    }
  }
  if patch.extra.is_some() {
    check_extra(&patch.extra)?;
  }
  if let Some(steps) = &patch.steps {
    check_steps(steps)?;
  }
  check_repeat(patch.repeat.as_ref())?;
  if let Some(time_zone) = &patch.time_zone {
    patch.time_zone = Some(time_zone.trim().to_string());
  }
  Ok(patch)
}

/// 整理清单名称。去掉空白后不能为空。
pub(super) fn prepare_group(mut input: PlanGroupInput) -> Result<PlanGroupInput, PlanError> {
  input.name = input.name.trim().to_string();
  if input.name.is_empty() {
    return Err(PlanError::NameEmpty.note());
  }
  Ok(input)
}

/// 整理清单更新。传来的名称去掉空白后不能为空。
pub(super) fn prepare_group_patch(mut patch: PlanGroupPatch) -> Result<PlanGroupPatch, PlanError> {
  if let Some(name) = &patch.name {
    let name = name.trim().to_string();
    if name.is_empty() {
      return Err(PlanError::NameEmpty.note());
    }
    patch.name = Some(name);
  }
  Ok(patch)
}

/// 整理评论正文。去掉空白后不能为空。
pub(super) fn prepare_comment(body: &str) -> Result<String, PlanError> {
  let body = body.trim().to_string();
  if body.is_empty() {
    return Err(PlanError::CommentEmpty.note());
  }
  Ok(body)
}

/// 扩展字段省略或为空时通过；有值时必须是 JSON 对象。
fn check_extra(extra: &Option<Value>) -> Result<(), PlanError> {
  match extra {
    None | Some(Value::Null) => Ok(()),
    Some(Value::Object(_)) => Ok(()),
    Some(_) => Err(PlanError::ExtraInvalid.note()),
  }
}

/// 每一步的标题去掉空白后都不能为空。
fn check_steps(steps: &[PlanStepInput]) -> Result<(), PlanError> {
  if steps.iter().any(|step| step.title.trim().is_empty()) {
    return Err(PlanError::StepTitleEmpty.note());
  }
  Ok(())
}

/// 重复种类必须合法，间隔至少为 1。
fn check_repeat(repeat: Option<&PlanRepeatInput>) -> Result<(), PlanError> {
  if let Some(repeat) = repeat {
    if !repeat_kind_ok(&repeat.kind) || repeat.interval < 1 {
      return Err(PlanError::RepeatInvalid.note());
    }
  }
  Ok(())
}

/// 清单必须仍存在且未删除。
fn ensure_group(conn: &Connection, id: &str) -> Result<(), PlanError> {
  if repository::group_exists(conn, id)? { Ok(()) } else { Err(PlanError::ReferencedMissing.note()) }
}

/// 父计划必须仍存在，且沿父链向上不能回到自己。
///
/// `parent_of` 返回两层 `Option`：`None` 表示当前节点不存在；`Some(None)` 表示已走到没有父计划的根。
fn ensure_parent(conn: &Connection, plan_id: Option<&str>, parent_id: &str) -> Result<(), PlanError> {
  let mut cursor = parent_id.to_string();
  for _ in 0..64 {
    if plan_id.is_some_and(|id| cursor == id) {
      return Err(PlanError::ParentInvalid.note());
    }
    match repository::parent_of(conn, &cursor)? {
      None => return Err(PlanError::ReferencedMissing.note()),
      Some(None) => return Ok(()),
      Some(Some(next)) => cursor = next,
    }
  }
  Err(PlanError::ParentInvalid.note())
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::plan::dto::{PlanGroupInput, PlanPatch, PlanQuery, PlanRepeatInput, PlanStepInput};

  fn setup() -> (tempfile::TempDir, DbState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let db = DbState::new(dir.path().to_path_buf());
    db.create("test-password-123", "test-password-123").expect("create db");
    (dir, db)
  }

  fn sample() -> PlanInput {
    PlanInput {
      title: "晨跑".into(),
      status: "scheduled".into(),
      priority: 1,
      scheduled_at: Some(10),
      due_at: Some(10),
      steps: vec![PlanStepInput { title: "热身".into(), done: false }],
      extra: Some(serde_json::json!({ "source": "test" })),
      ..PlanInput::default()
    }
  }

  #[test]
  fn create_complete_and_lock() {
    let (_dir, db) = setup();
    let item = create(&db, prepare_input(sample()).expect("input")).expect("create");
    assert_eq!(item.steps.len(), 1);
    assert_eq!(item.extra, Some(serde_json::json!({ "source": "test" })));

    let done = complete(&db, &item.id, "到了公园").expect("complete");
    assert_eq!(done.status, STATUS_DONE);
    assert_eq!(done.result, "到了公园");
    assert!(done.completed_at.is_some());

    db.lock().expect("lock");
    assert!(matches!(list_plans(&db, &PlanQuery::default()), Err(PlanError::Locked)));
  }

  #[test]
  fn relations_and_cleanup() {
    let (_dir, db) = setup();
    let group = group_create(
      &db,
      prepare_group(PlanGroupInput { name: "生活".into(), color: String::new(), system: false, sort: 0 })
        .expect("name"),
    )
    .expect("group");
    assert!(matches!(
      group_create(
        &db,
        prepare_group(PlanGroupInput { name: "生活".into(), color: String::new(), system: false, sort: 1 })
          .expect("dup")
      ),
      Err(PlanError::NameTaken)
    ));
    let protected = group_create(
      &db,
      prepare_group(PlanGroupInput { name: "系统".into(), color: String::new(), system: true, sort: 0 }).expect("sys"),
    )
    .expect("system");
    assert!(matches!(group_delete(&db, &protected.id), Err(PlanError::GroupProtected)));

    let mut input = sample();
    input.group_id = Some(group.id.clone());
    input.repeat = Some(PlanRepeatInput { kind: "weekly".into(), interval: 1, weekdays: "1,3".into(), until_at: None });
    let item = create(&db, prepare_input(input).expect("input")).expect("plan");
    assert_eq!(item.group_id.as_deref(), Some(group.id.as_str()));
    assert_eq!(item.repeat.as_ref().map(|rule| rule.kind.as_str()), Some("weekly"));

    let mut child_input = sample();
    child_input.title = "拉伸".into();
    child_input.parent_id = Some(item.id.clone());
    let child = create(&db, prepare_input(child_input).expect("child input")).expect("child");

    let mut cycle = PlanPatch::default();
    cycle.parent_id = Some(child.id.clone());
    assert!(matches!(
      update(&db, &item.id, prepare_patch(cycle).expect("cycle")),
      Err(PlanError::ParentInvalid)
    ));

    comment_create(&db, &item.id, "记得带水").expect("comment");
    let detail = get_plan(&db, &item.id).expect("detail");
    assert_eq!(detail.comments.len(), 1);
    let listed = list_plans(&db, &PlanQuery::default()).expect("list");
    let listed_item = listed.iter().find(|plan| plan.id == item.id).expect("listed");
    assert!(listed_item.comments.is_empty());

    delete(&db, &item.id).expect("delete plan");
    assert!(matches!(get_plan(&db, &item.id), Err(PlanError::NotFound)));
    let child = get_plan(&db, &child.id).expect("child remains");
    assert!(child.parent_id.is_none());

    let mut parked = sample();
    parked.title = "买菜".into();
    parked.group_id = Some(group.id.clone());
    let parked = create(&db, prepare_input(parked).expect("parked input")).expect("parked");
    group_delete(&db, &group.id).expect("delete group");
    assert!(get_plan(&db, &parked.id).expect("parked").group_id.is_none());
  }
}
