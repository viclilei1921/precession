//! 计划相关表的读写。
//!
//! 约定：`id` 为 UUID 文本；时间字段为 Unix 毫秒；布尔值用 INTEGER 存 `0` / `1`；
//! `deleted_at` 为空表示仍有效，有值表示已软删。计划、清单走软删。
//! 步骤、重复、提醒、评论在计划软删时由这里清掉。
//!
//! 计划域：
//! - `plan`：计划
//! - `plan_group`：清单
//! - `plan_step`：步骤
//! - `plan_repeat`：重复规则
//! - `plan_reminder`：提醒
//! - `plan_comment`：评论
//!
//! 共用表。计划这边 `owner` 为 `plan`：
//! - `member` / `member_ref`：成员。写入引用前会确认成员仍存在且未删除。
//! - `tag` / `tag_ref`：标签。写入引用前会确认标签仍存在且未删除。
//! - `place` / `place_ref`：地点。写入引用前会确认地点仍存在且未删除。
//! - `upload`：附件元数据。这里只读、只删，不写入。

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use super::constants::OWNER;
use super::dto::{
  Plan, PlanComment, PlanGroup, PlanGroupInput, PlanGroupPatch, PlanInput, PlanPatch, PlanQuery, PlanReminder,
  PlanReminderInput, PlanRepeat, PlanRepeatInput, PlanStep, PlanStepInput, PlanUpload,
};
use super::error::PlanError;
use crate::utils::{new_id, now_unix_ms};

/// 是否是唯一约束冲突，用来识别清单重名。
fn is_constraint(err: &rusqlite::Error) -> bool {
  matches!(err, rusqlite::Error::SqliteFailure(code, _) if code.code == rusqlite::ErrorCode::ConstraintViolation)
}

/// 把布尔值收成 SQLite 用的 0/1。
fn flag(value: bool) -> i64 {
  i64::from(value)
}

/// 把扩展字段收成库里的 JSON 文本。空值存空。
fn extra_text(extra: &Option<Value>) -> Result<Option<String>, PlanError> {
  match extra {
    None => Ok(None),
    Some(Value::Null) => Ok(None),
    Some(value @ Value::Object(_)) => {
      serde_json::to_string(value).map(Some).map_err(|_| PlanError::ExtraInvalid.note())
    }
    Some(_) => Err(PlanError::ExtraInvalid.note()),
  }
}

/// 把 SQLite 查出的一行，转成 Rust 里的 Plan 结构体
///
/// # Arguments
///
/// * `row` - 数据库行
///
/// # Returns
///
/// * `Plan` - 计划详情
/// * `rusqlite::Error` - 读取失败
///
///
/// # Errors
///
/// * `rusqlite::Error::Io` - 读取失败
/// * `rusqlite::Error::SqliteFailure` - 数据库错误
/// * `rusqlite::Error::ToSqlConversionFailure` - 转换失败
/// * `rusqlite::Error::FromSqlConversionFailure` - 转换失败
/// * `rusqlite::Error::FromSqlConversionFailure` - 转换失败
fn map_plan(row: &rusqlite::Row<'_>) -> rusqlite::Result<Plan> {
  let extra_raw: Option<String> = row.get(17)?;
  Ok(Plan {
    id: row.get(0)?,
    title: row.get(1)?,
    body: row.get(2)?,
    status: row.get(3)?,
    priority: row.get(4)?,
    scheduled_at: row.get(5)?,
    due_at: row.get(6)?,
    completed_at: row.get(7)?,
    result: row.get(8)?,
    locked: row.get::<_, i64>(9)? != 0,
    highlight: row.get::<_, i64>(10)? != 0,
    group_id: row.get(11)?,
    parent_id: row.get(12)?,
    all_day: row.get::<_, i64>(13)? != 0,
    archived: row.get::<_, i64>(14)? != 0,
    sort: row.get(15)?,
    time_zone: row.get(16)?,
    extra: extra_raw.and_then(|text| serde_json::from_str(&text).ok()),
    steps: Vec::new(),
    member_ids: Vec::new(),
    tag_ids: Vec::new(),
    place_ids: Vec::new(),
    repeat: None,
    reminders: Vec::new(),
    uploads: Vec::new(),
    comments: Vec::new(),
    created_at: row.get(18)?,
    updated_at: row.get(19)?,
  })
}

/// 未删除的计划是否存在。数据库错误收成计划错误。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
///
/// # Returns
///
/// * `bool` - 是否存在
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
pub(super) fn exists(conn: &Connection, id: &str) -> Result<bool, PlanError> {
  let found: Option<i64> = conn
    .query_row("SELECT 1 FROM plan WHERE id = ?1 AND deleted_at IS NULL", [id], |row| {
      row.get(0)
    })
    .optional()
    .map_err(|err| PlanError::internal("plan exists", err))?;
  Ok(found.is_some())
}

/// 未删除的清单是否存在。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 清单 id
///
/// # Returns
///
/// * `bool` - 是否存在
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::GroupNotFound` - 清单不存在
pub(super) fn group_exists(conn: &Connection, id: &str) -> Result<bool, PlanError> {
  let found: Option<i64> = conn
    .query_row("SELECT 1 FROM plan_group WHERE id = ?1 AND deleted_at IS NULL", [id], |row| {
      row.get(0)
    })
    .optional()
    .map_err(|err| PlanError::internal("plan group", err))?;
  Ok(found.is_some())
}

/// 读未删除计划的父计划 id。
///
/// 查询可能没有对应行，`parent_id` 列本身也可空，所以返回两层 `Option`，把这两种空分开：
///
/// - `None`：计划不存在或已删除
/// - `Some(None)`：计划存在，没有父计划
/// - `Some(Some(parent_id))`：计划存在，父计划是 `parent_id`
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
///
/// # Returns
///
/// * `Option<Option<String>>` - 见上文三种取值
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
pub(super) fn parent_of(conn: &Connection, id: &str) -> Result<Option<Option<String>>, PlanError> {
  conn
    .query_row("SELECT parent_id FROM plan WHERE id = ?1 AND deleted_at IS NULL", [id], |row| {
      row.get(0)
    })
    .optional()
    .map_err(|err| PlanError::internal("plan parent", err))
}

/// 列出未删除的计划。不带评论。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `filter` - 筛选条件
///
/// # Returns
///
/// * `Vec<Plan>` - 计划列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
pub(super) fn list_plans(conn: &Connection, filter: &PlanQuery) -> Result<Vec<Plan>, PlanError> {
  query(conn, None, filter.from, filter.to, filter.group_id.as_deref())
}

/// 读取一条未删除的计划，带评论。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
///
/// # Returns
///
/// * `Plan` - 计划详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
/// * `PlanError::Locked` - 数据库未解锁
pub(super) fn get_plan(conn: &Connection, id: &str) -> Result<Plan, PlanError> {
  let mut items = query(conn, Some(id), None, None, None)?;
  let mut plan = items.pop().ok_or_else(|| PlanError::NotFound.note())?;
  plan.comments = comments_for(conn, id)?;
  Ok(plan)
}

/// 写入计划，并整份写入步骤、重复、提醒和共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `input` - 计划输入
///
/// # Returns
///
/// * `Plan` - 计划详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
/// * `PlanError::Locked` - 数据库未解锁
pub(super) fn create(conn: &Connection, input: &PlanInput) -> Result<Plan, PlanError> {
  let id = new_id();
  let now = now_unix_ms();
  let extra = extra_text(&input.extra)?;
  let tx = conn.unchecked_transaction().map_err(|err| PlanError::internal("plan create tx", err))?;
  tx.execute(
    "INSERT INTO plan
       (id, title, body, status, priority, scheduled_at, due_at, result, locked, highlight,
        group_id, parent_id, all_day, archived, sort, time_zone, extra, created_at, updated_at)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?18)",
    params![
      id,
      input.title,
      input.body,
      input.status,
      input.priority,
      input.scheduled_at,
      input.due_at,
      input.result,
      flag(input.locked),
      flag(input.highlight),
      input.group_id,
      input.parent_id,
      flag(input.all_day),
      flag(input.archived),
      input.sort,
      input.time_zone,
      extra,
      now
    ],
  )
  .map_err(|err| PlanError::internal("plan create", err))?;
  replace_steps(&tx, &id, &input.steps)?;
  replace_repeat(&tx, &id, input.repeat.as_ref(), now)?;
  replace_reminders(&tx, &id, &input.reminders, now)?;
  replace_refs(&tx, &id, Some(&input.member_ids), Some(&input.tag_ids), Some(&input.place_ids))?;
  tx.commit().map_err(|err| PlanError::internal("plan create commit", err))?;
  get_plan(conn, &id)
}

/// 按补丁更新计划。传来的步骤、重复、提醒和引用会整份替换。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
/// * `patch` - 计划补丁
///
/// # Returns
///
/// * `Plan` - 计划详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
pub(super) fn update(conn: &Connection, id: &str, patch: &PlanPatch) -> Result<Plan, PlanError> {
  let current = get_plan(conn, id)?;
  let now = now_unix_ms();
  let title = patch.title.clone().unwrap_or(current.title);
  let body = patch.body.clone().unwrap_or(current.body);
  let status = patch.status.clone().unwrap_or(current.status);
  let priority = patch.priority.unwrap_or(current.priority);
  let scheduled_at = if patch.clear_scheduled_at { None } else { patch.scheduled_at.or(current.scheduled_at) };
  let due_at = if patch.clear_due_at { None } else { patch.due_at.or(current.due_at) };
  let result = patch.result.clone().unwrap_or(current.result);
  let locked = patch.locked.unwrap_or(current.locked);
  let highlight = patch.highlight.unwrap_or(current.highlight);
  let group_id = if patch.clear_group_id { None } else { patch.group_id.clone().or(current.group_id) };
  let parent_id = if patch.clear_parent_id { None } else { patch.parent_id.clone().or(current.parent_id) };
  let all_day = patch.all_day.unwrap_or(current.all_day);
  let archived = patch.archived.unwrap_or(current.archived);
  let sort = patch.sort.unwrap_or(current.sort);
  let time_zone = patch.time_zone.clone().unwrap_or(current.time_zone);
  let extra = if patch.clear_extra {
    None
  } else if patch.extra.is_some() {
    extra_text(&patch.extra)?
  } else {
    extra_text(&current.extra)?
  };

  let tx = conn.unchecked_transaction().map_err(|err| PlanError::internal("plan update tx", err))?;
  let n = tx
    .execute(
      "UPDATE plan SET title = ?1, body = ?2, status = ?3, priority = ?4, scheduled_at = ?5, due_at = ?6,
         result = ?7, locked = ?8, highlight = ?9, group_id = ?10, parent_id = ?11, all_day = ?12,
         archived = ?13, sort = ?14, time_zone = ?15, extra = ?16, updated_at = ?17
       WHERE id = ?18 AND deleted_at IS NULL",
      params![
        title,
        body,
        status,
        priority,
        scheduled_at,
        due_at,
        result,
        flag(locked),
        flag(highlight),
        group_id,
        parent_id,
        flag(all_day),
        flag(archived),
        sort,
        time_zone,
        extra,
        now,
        id
      ],
    )
    .map_err(|err| PlanError::internal("plan update", err))?;
  if n == 0 {
    return Err(PlanError::NotFound.note());
  }
  if let Some(steps) = &patch.steps {
    replace_steps(&tx, id, steps)?;
  }
  if let Some(repeat) = &patch.repeat {
    replace_repeat(&tx, id, Some(repeat), now)?;
  }
  if let Some(reminders) = &patch.reminders {
    replace_reminders(&tx, id, reminders, now)?;
  }
  replace_refs(
    &tx,
    id,
    patch.member_ids.as_deref(),
    patch.tag_ids.as_deref(),
    patch.place_ids.as_deref(),
  )?;
  tx.commit().map_err(|err| PlanError::internal("plan update commit", err))?;
  get_plan(conn, id)
}

/// 写入完成状态、结果和完成时间。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
/// * `status` - 完成状态
/// * `result` - 完成结果
/// * `now` - 完成时间
///
/// # Returns
///
/// * `Plan` - 计划详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
pub(super) fn complete(conn: &Connection, id: &str, status: &str, result: &str, now: i64) -> Result<Plan, PlanError> {
  let n = conn
    .execute(
      "UPDATE plan SET status = ?1, result = ?2, completed_at = ?3, updated_at = ?3
       WHERE id = ?4 AND deleted_at IS NULL",
      params![status, result, now, id],
    )
    .map_err(|err| PlanError::internal("plan complete", err))?;
  if n == 0 {
    return Err(PlanError::NotFound.note());
  }
  get_plan(conn, id)
}

/// 软删计划，清步骤/重复/提醒/评论和共用引用，子计划 `parent_id` 置空。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
///
/// # Returns
///
/// * `()` - 成功
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
/// * `PlanError::Locked` - 数据库未解锁
pub(super) fn delete(conn: &Connection, id: &str) -> Result<(), PlanError> {
  let now = now_unix_ms();
  let tx = conn.unchecked_transaction().map_err(|err| PlanError::internal("plan delete tx", err))?;
  let n = tx
    .execute(
      "UPDATE plan SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
      params![now, id],
    )
    .map_err(|err| PlanError::internal("plan delete", err))?;
  if n == 0 {
    return Err(PlanError::NotFound.note());
  }
  tx.execute(
    "UPDATE plan SET parent_id = NULL, updated_at = ?1 WHERE parent_id = ?2",
    params![now, id],
  )
  .map_err(|err| PlanError::internal("plan children", err))?;
  tx.execute("DELETE FROM plan_step WHERE plan_id = ?1", [id]).map_err(|err| PlanError::internal("plan steps", err))?;
  tx.execute("DELETE FROM plan_repeat WHERE plan_id = ?1", [id])
    .map_err(|err| PlanError::internal("plan repeat", err))?;
  tx.execute("DELETE FROM plan_reminder WHERE plan_id = ?1", [id])
    .map_err(|err| PlanError::internal("plan reminders", err))?;
  tx.execute("DELETE FROM plan_comment WHERE plan_id = ?1", [id])
    .map_err(|err| PlanError::internal("plan comments", err))?;
  clear_refs(&tx, id)?;
  tx.commit().map_err(|err| PlanError::internal("plan delete commit", err))?;
  Ok(())
}

/// 列出未删除的清单，按排序和创建时间。
///
/// # Arguments
///
/// * `conn` - 数据库连接
///
/// # Returns
///
/// * `Vec<PlanGroup>` - 清单列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
pub(super) fn group_list(conn: &Connection) -> Result<Vec<PlanGroup>, PlanError> {
  let mut stmt = conn
    .prepare(
      "SELECT id, name, color, system, sort, created_at, updated_at
       FROM plan_group WHERE deleted_at IS NULL ORDER BY sort, created_at",
    )
    .map_err(|err| PlanError::internal("plan group list", err))?;
  let rows = stmt
    .query_map([], |row| {
      Ok(PlanGroup {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
        system: row.get::<_, i64>(3)? != 0,
        sort: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
      })
    })
    .map_err(|err| PlanError::internal("plan group list", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| PlanError::internal("plan group list", err))
}

/// 读取一条未删除的清单。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 清单 id
///
/// # Returns
///
/// * `PlanGroup` - 清单详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::GroupNotFound` - 清单不存在
pub(super) fn group_get(conn: &Connection, id: &str) -> Result<PlanGroup, PlanError> {
  conn
    .query_row(
      "SELECT id, name, color, system, sort, created_at, updated_at
       FROM plan_group WHERE id = ?1 AND deleted_at IS NULL",
      [id],
      |row| {
        Ok(PlanGroup {
          id: row.get(0)?,
          name: row.get(1)?,
          color: row.get(2)?,
          system: row.get::<_, i64>(3)? != 0,
          sort: row.get(4)?,
          created_at: row.get(5)?,
          updated_at: row.get(6)?,
        })
      },
    )
    .map_err(|err| match err {
      rusqlite::Error::QueryReturnedNoRows => PlanError::GroupNotFound.note(),
      other => PlanError::internal("plan group get", other),
    })
}

/// 新建清单。未删除名称冲突时返回重名。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `input` - 清单输入
///
/// # Returns
///
/// * `PlanGroup` - 清单详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NameTaken` - 名称已被使用
pub(super) fn group_create(conn: &Connection, input: &PlanGroupInput) -> Result<PlanGroup, PlanError> {
  let id = new_id();
  let now = now_unix_ms();
  conn
    .execute(
      "INSERT INTO plan_group (id, name, color, system, sort, created_at, updated_at)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
      params![id, input.name, input.color, flag(input.system), input.sort, now],
    )
    .map_err(|err| {
      if is_constraint(&err) { PlanError::NameTaken.note() } else { PlanError::internal("plan group create", err) }
    })?;
  group_get(conn, &id)
}

/// 更新清单。未删除名称冲突时返回重名。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 清单 id
/// * `patch` - 清单补丁
///
/// # Returns
///
/// * `PlanGroup` - 清单详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NameTaken` - 名称已被使用
pub(super) fn group_update(conn: &Connection, id: &str, patch: &PlanGroupPatch) -> Result<PlanGroup, PlanError> {
  let current = group_get(conn, id)?;
  let now = now_unix_ms();
  let name = patch.name.clone().unwrap_or(current.name);
  let color = patch.color.clone().unwrap_or(current.color);
  let sort = patch.sort.unwrap_or(current.sort);
  conn
    .execute(
      "UPDATE plan_group SET name = ?1, color = ?2, sort = ?3, updated_at = ?4 WHERE id = ?5 AND deleted_at IS NULL",
      params![name, color, sort, now, id],
    )
    .map_err(|err| {
      if is_constraint(&err) { PlanError::NameTaken.note() } else { PlanError::internal("plan group update", err) }
    })?;
  group_get(conn, id)
}

/// 软删清单，并把计划的 `group_id` 置空。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 清单 id
///
/// # Returns
///
/// * `()` - 成功
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::GroupNotFound` - 清单不存在
pub(super) fn group_delete(conn: &Connection, id: &str) -> Result<(), PlanError> {
  let now = now_unix_ms();
  let tx = conn.unchecked_transaction().map_err(|err| PlanError::internal("plan group delete tx", err))?;
  let n = tx
    .execute(
      "UPDATE plan_group SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
      params![now, id],
    )
    .map_err(|err| PlanError::internal("plan group delete", err))?;
  if n == 0 {
    return Err(PlanError::GroupNotFound.note());
  }
  tx.execute(
    "UPDATE plan SET group_id = NULL, updated_at = ?1 WHERE group_id = ?2",
    params![now, id],
  )
  .map_err(|err| PlanError::internal("plan group detach", err))?;
  tx.commit().map_err(|err| PlanError::internal("plan group delete commit", err))?;
  Ok(())
}

/// 写入一条评论。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
/// * `body` - 评论内容
///
/// # Returns
///
/// * `PlanComment` - 评论详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
/// * `PlanError::CommentEmpty` - 评论不能为空
pub(super) fn comment_create(conn: &Connection, plan_id: &str, body: &str) -> Result<PlanComment, PlanError> {
  let id = new_id();
  let now = now_unix_ms();
  conn
    .execute(
      "INSERT INTO plan_comment (id, plan_id, body, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
      params![id, plan_id, body, now],
    )
    .map_err(|err| PlanError::internal("plan comment create", err))?;
  comment_get(conn, &id)
}

/// 更新一条评论。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 评论 id
/// * `body` - 评论内容
///
/// # Returns
///
/// * `PlanComment` - 评论详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::CommentNotFound` - 评论不存在
/// * `PlanError::CommentEmpty` - 评论不能为空
pub(super) fn comment_update(conn: &Connection, id: &str, body: &str) -> Result<PlanComment, PlanError> {
  let now = now_unix_ms();
  let n = conn
    .execute(
      "UPDATE plan_comment SET body = ?1, updated_at = ?2 WHERE id = ?3",
      params![body, now, id],
    )
    .map_err(|err| PlanError::internal("plan comment update", err))?;
  if n == 0 {
    return Err(PlanError::CommentNotFound.note());
  }
  comment_get(conn, id)
}

/// 删除一条评论。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 评论 id
///
/// # Returns
///
/// * `()` - 成功
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::CommentNotFound` - 评论不存在
/// * `PlanError::CommentEmpty` - 评论不能为空
pub(super) fn comment_delete(conn: &Connection, id: &str) -> Result<(), PlanError> {
  let n = conn
    .execute("DELETE FROM plan_comment WHERE id = ?1", [id])
    .map_err(|err| PlanError::internal("plan comment delete", err))?;
  if n == 0 {
    return Err(PlanError::CommentNotFound.note());
  }
  Ok(())
}

/// 按 id、时间范围和清单查出计划，并填上步骤、重复、提醒和共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
/// * `from` - 开始时间
/// * `to` - 结束时间
/// * `group_id` - 清单 id
///
/// # Returns
///
/// * `Vec<Plan>` - 计划列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::NotFound` - 计划不存在
/// * `PlanError::GroupNotFound` - 清单不存在
fn query(
  conn: &Connection,
  id: Option<&str>,
  from: Option<i64>,
  to: Option<i64>,
  group_id: Option<&str>,
) -> Result<Vec<Plan>, PlanError> {
  let sql = "SELECT id, title, body, status, priority, scheduled_at, due_at, completed_at, result, locked,
     highlight, group_id, parent_id, all_day, archived, sort, time_zone, extra, created_at, updated_at
     FROM plan
     WHERE deleted_at IS NULL
       AND (?1 IS NULL OR id = ?1)
       AND (?2 IS NULL OR COALESCE(scheduled_at, created_at) >= ?2)
       AND (?3 IS NULL OR COALESCE(scheduled_at, created_at) < ?3)
       AND (?4 IS NULL OR group_id = ?4)
     ORDER BY COALESCE(scheduled_at, created_at), sort, created_at";
  let mut stmt = conn.prepare(sql).map_err(|err| PlanError::internal("plan list", err))?;
  let rows =
    stmt.query_map(params![id, from, to, group_id], map_plan).map_err(|err| PlanError::internal("plan list", err))?;
  let mut items = rows.collect::<Result<Vec<_>, _>>().map_err(|err| PlanError::internal("plan list", err))?;
  for item in &mut items {
    fill_related(conn, item)?;
  }
  Ok(items)
}

/// 填上步骤、重复、提醒、标签、成员、地点和附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan` - 计划
///
/// # Returns
///
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn fill_related(conn: &Connection, plan: &mut Plan) -> Result<(), PlanError> {
  if let Some(extra) = &plan.extra {
    if !extra.is_object() {
      return Err(PlanError::internal("plan extra", "扩展字段不是 JSON 对象"));
    }
  }
  plan.steps = steps_for(conn, &plan.id)?;
  plan.repeat = repeat_for(conn, &plan.id)?;
  plan.reminders = reminders_for(conn, &plan.id)?;
  plan.member_ids = ref_ids(conn, "member_ref", "member_id", &plan.id)?;
  plan.tag_ids = ref_ids(conn, "tag_ref", "tag_id", &plan.id)?;
  plan.place_ids = ref_ids(conn, "place_ref", "place_id", &plan.id)?;
  plan.uploads = uploads_for(conn, &plan.id)?;
  Ok(())
}

/// 按计划 id 查出步骤。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
///
/// # Returns
///
/// * `Vec<PlanStep>` - 步骤列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn steps_for(conn: &Connection, plan_id: &str) -> Result<Vec<PlanStep>, PlanError> {
  let mut stmt = conn
    .prepare("SELECT id, title, done, sort FROM plan_step WHERE plan_id = ?1 ORDER BY sort")
    .map_err(|err| PlanError::internal("plan steps", err))?;
  let rows = stmt
    .query_map([plan_id], |row| {
      Ok(PlanStep { id: row.get(0)?, title: row.get(1)?, done: row.get::<_, i64>(2)? != 0, sort: row.get(3)? })
    })
    .map_err(|err| PlanError::internal("plan steps", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| PlanError::internal("plan steps", err))
}

/// 按计划 id 查出重复规则。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
///
/// # Returns
///
/// * `Option<PlanRepeat>` - 重复规则
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn repeat_for(conn: &Connection, plan_id: &str) -> Result<Option<PlanRepeat>, PlanError> {
  conn
    .query_row(
      "SELECT id, kind, interval, weekdays, until_at FROM plan_repeat WHERE plan_id = ?1",
      [plan_id],
      |row| {
        Ok(PlanRepeat {
          id: row.get(0)?,
          kind: row.get(1)?,
          interval: row.get(2)?,
          weekdays: row.get(3)?,
          until_at: row.get(4)?,
        })
      },
    )
    .optional()
    .map_err(|err| PlanError::internal("plan repeat", err))
}

/// 按计划 id 查出提醒。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
///
/// # Returns
///
/// * `Vec<PlanReminder>` - 提醒列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn reminders_for(conn: &Connection, plan_id: &str) -> Result<Vec<PlanReminder>, PlanError> {
  let mut stmt = conn
    .prepare(
      "SELECT id, remind_at, note, triggered, triggered_at, created_at
       FROM plan_reminder WHERE plan_id = ?1 ORDER BY remind_at, created_at",
    )
    .map_err(|err| PlanError::internal("plan reminders", err))?;
  let rows = stmt
    .query_map([plan_id], |row| {
      Ok(PlanReminder {
        id: row.get(0)?,
        remind_at: row.get(1)?,
        note: row.get(2)?,
        triggered: row.get::<_, i64>(3)? != 0,
        triggered_at: row.get(4)?,
        created_at: row.get(5)?,
      })
    })
    .map_err(|err| PlanError::internal("plan reminders", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| PlanError::internal("plan reminders", err))
}

/// 按计划 id 查出评论。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
///
/// # Returns
///
/// * `Vec<PlanComment>` - 评论列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn comments_for(conn: &Connection, plan_id: &str) -> Result<Vec<PlanComment>, PlanError> {
  let mut stmt = conn
    .prepare("SELECT id, body, created_at, updated_at FROM plan_comment WHERE plan_id = ?1 ORDER BY created_at")
    .map_err(|err| PlanError::internal("plan comments", err))?;
  let rows = stmt
    .query_map([plan_id], |row| {
      Ok(PlanComment { id: row.get(0)?, body: row.get(1)?, created_at: row.get(2)?, updated_at: row.get(3)? })
    })
    .map_err(|err| PlanError::internal("plan comments", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| PlanError::internal("plan comments", err))
}

/// 按评论 id 查出评论。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 评论 id
///
/// # Returns
///
/// * `PlanComment` - 评论详情
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::CommentNotFound` - 评论不存在
fn comment_get(conn: &Connection, id: &str) -> Result<PlanComment, PlanError> {
  conn
    .query_row(
      "SELECT id, body, created_at, updated_at FROM plan_comment WHERE id = ?1",
      [id],
      |row| Ok(PlanComment { id: row.get(0)?, body: row.get(1)?, created_at: row.get(2)?, updated_at: row.get(3)? }),
    )
    .map_err(|err| match err {
      rusqlite::Error::QueryReturnedNoRows => PlanError::CommentNotFound.note(),
      other => PlanError::internal("plan comment get", other),
    })
}

/// 按计划 id 查出附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
///
/// # Returns
///
/// * `Vec<PlanUpload>` - 附件列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn uploads_for(conn: &Connection, plan_id: &str) -> Result<Vec<PlanUpload>, PlanError> {
  let mut stmt = conn
    .prepare("SELECT id, kind, name, mime, size, sort FROM upload WHERE owner = ?1 AND owner_id = ?2 ORDER BY sort")
    .map_err(|err| PlanError::internal("plan uploads", err))?;
  let rows = stmt
    .query_map(params![OWNER, plan_id], |row| {
      Ok(PlanUpload {
        id: row.get(0)?,
        kind: row.get(1)?,
        name: row.get(2)?,
        mime: row.get(3)?,
        size: row.get(4)?,
        sort: row.get(5)?,
      })
    })
    .map_err(|err| PlanError::internal("plan uploads", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| PlanError::internal("plan uploads", err))
}

/// 按引用表和计划 id 查出引用 id 列表。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `table` - 引用表
/// * `column` - 引用列
/// * `owner_id` - 计划 id
///
/// # Returns
///
/// * `Vec<String>` - 引用 id 列表
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn ref_ids(conn: &Connection, table: &str, column: &str, owner_id: &str) -> Result<Vec<String>, PlanError> {
  let sql = format!("SELECT {column} FROM {table} WHERE owner = ?1 AND owner_id = ?2");
  let mut stmt = conn.prepare(&sql).map_err(|err| PlanError::internal("plan refs", err))?;
  let rows =
    stmt.query_map(params![OWNER, owner_id], |row| row.get(0)).map_err(|err| PlanError::internal("plan refs", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| PlanError::internal("plan refs", err))
}

/// 用新步骤整份替换旧步骤。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
/// * `steps` - 步骤列表
///
/// # Returns
///
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::StepInvalid` - 步骤不正确
/// * `PlanError::StepNotFound` - 步骤不存在
fn replace_steps(conn: &Connection, plan_id: &str, steps: &[PlanStepInput]) -> Result<(), PlanError> {
  conn
    .execute("DELETE FROM plan_step WHERE plan_id = ?1", [plan_id])
    .map_err(|err| PlanError::internal("plan steps", err))?;
  for (index, step) in steps.iter().enumerate() {
    conn
      .execute(
        "INSERT INTO plan_step (id, plan_id, title, done, sort) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![new_id(), plan_id, step.title, flag(step.done), index as i64],
      )
      .map_err(|err| PlanError::internal("plan step", err))?;
  }
  Ok(())
}

/// 用新提醒整份替换旧提醒。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
/// * `reminders` - 提醒列表
/// * `now` - 提醒时间
///
/// # Returns
///
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::ReminderInvalid` - 提醒不正确
/// * `PlanError::ReminderNotFound` - 提醒不存在
fn replace_reminders(
  conn: &Connection,
  plan_id: &str,
  reminders: &[PlanReminderInput],
  now: i64,
) -> Result<(), PlanError> {
  conn
    .execute("DELETE FROM plan_reminder WHERE plan_id = ?1", [plan_id])
    .map_err(|err| PlanError::internal("plan reminders", err))?;
  for reminder in reminders {
    conn
      .execute(
        "INSERT INTO plan_reminder (id, plan_id, remind_at, note, triggered, created_at)
         VALUES (?1, ?2, ?3, ?4, 0, ?5)",
        params![new_id(), plan_id, reminder.remind_at, reminder.note, now],
      )
      .map_err(|err| PlanError::internal("plan reminder", err))?;
  }
  Ok(())
}

/// 用新规则替换重复。没有规则时只删掉旧规则。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `plan_id` - 计划 id
/// * `repeat` - 重复规则
/// * `now` - 重复时间
///
/// # Returns
///
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::RepeatInvalid` - 重复规则不正确
/// * `PlanError::RepeatNotFound` - 重复规则不存在
fn replace_repeat(
  conn: &Connection,
  plan_id: &str,
  repeat: Option<&PlanRepeatInput>,
  now: i64,
) -> Result<(), PlanError> {
  conn
    .execute("DELETE FROM plan_repeat WHERE plan_id = ?1", [plan_id])
    .map_err(|err| PlanError::internal("plan repeat", err))?;
  if let Some(repeat) = repeat {
    conn
      .execute(
        "INSERT INTO plan_repeat (id, plan_id, kind, interval, weekdays, until_at, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![new_id(), plan_id, repeat.kind, repeat.interval, repeat.weekdays, repeat.until_at, now],
      )
      .map_err(|err| PlanError::internal("plan repeat", err))?;
  }
  Ok(())
}

/// 按传来的 id 列表替换成员、标签、地点引用。没传的种类保持原样。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
/// * `member_ids` - 成员 id 列表
/// * `tag_ids` - 标签 id 列表
/// * `place_ids` - 地点 id 列表
///
/// # Returns
///
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::ReferencedMissing` - 引用不存在
fn replace_refs(
  conn: &Connection,
  id: &str,
  member_ids: Option<&[String]>,
  tag_ids: Option<&[String]>,
  place_ids: Option<&[String]>,
) -> Result<(), PlanError> {
  if let Some(ids) = member_ids {
    replace_ref(conn, "member_ref", "member_id", "member", id, ids)?;
  }
  if let Some(ids) = tag_ids {
    replace_ref(conn, "tag_ref", "tag_id", "tag", id, ids)?;
  }
  if let Some(ids) = place_ids {
    replace_ref(conn, "place_ref", "place_id", "place", id, ids)?;
  }
  Ok(())
}

/// 替换一种共用引用。目标行必须仍存在且未删除。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `table` - 引用表
/// * `column` - 引用列
/// * `source` - 源表
/// * `owner_id` - 计划 id
/// * `ids` - 引用 id 列表
///
/// # Returns
///
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
/// * `PlanError::ReferencedMissing` - 引用不存在
fn replace_ref(
  conn: &Connection,
  table: &str,
  column: &str,
  source: &str,
  owner_id: &str,
  ids: &[String],
) -> Result<(), PlanError> {
  let delete_sql = format!("DELETE FROM {table} WHERE owner = ?1 AND owner_id = ?2");
  conn.execute(&delete_sql, params![OWNER, owner_id]).map_err(|err| PlanError::internal("plan refs", err))?;
  let exists_sql = format!("SELECT 1 FROM {source} WHERE id = ?1 AND deleted_at IS NULL");
  let insert_sql = format!("INSERT INTO {table} ({column}, owner, owner_id) VALUES (?1, ?2, ?3)");
  for id in ids {
    let found: Option<i64> = conn
      .query_row(&exists_sql, [id], |row| row.get(0))
      .optional()
      .map_err(|err| PlanError::internal("plan refs", err))?;
    if found.is_none() {
      return Err(PlanError::ReferencedMissing.note());
    }
    conn.execute(&insert_sql, params![id, OWNER, owner_id]).map_err(|err| PlanError::internal("plan refs", err))?;
  }
  Ok(())
}

/// 清掉计划上的成员、标签、地点引用和附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 计划 id
///
/// # Returns
///
/// * `PlanError` - 读取失败
///
/// # Errors
///
/// * `PlanError::Internal` - 内部错误
fn clear_refs(conn: &Connection, id: &str) -> Result<(), PlanError> {
  conn
    .execute("DELETE FROM member_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| PlanError::internal("plan refs", err))?;
  conn
    .execute("DELETE FROM tag_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| PlanError::internal("plan refs", err))?;
  conn
    .execute("DELETE FROM place_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| PlanError::internal("plan refs", err))?;
  conn
    .execute("DELETE FROM upload WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| PlanError::internal("plan uploads", err))?;
  Ok(())
}
