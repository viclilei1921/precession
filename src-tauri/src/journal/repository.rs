//! 手记相关表的读写。
//!
//! 约定：`id` 为 UUID 文本；时间字段为 Unix 毫秒；布尔值用 INTEGER 存 `0` / `1`；
//! `deleted_at` 为空表示仍有效，有值表示已软删。手记走软删。
//! 流转在手记软删时由这里清掉。
//!
//! 手记域：
//! - `journal`：手记
//! - `journal_link`：流转
//!
//! 共用表。手记这边 `owner` 为 `journal`：
//! - `member` / `member_ref`：成员。写入引用前会确认成员仍存在且未删除。
//! - `tag` / `tag_ref`：标签。写入引用前会确认标签仍存在且未删除。
//! - `place` / `place_ref`：地点。写入引用前会确认地点仍存在且未删除。
//! - `upload`：附件元数据。这里只读、只删，不写入。

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use super::constants::OWNER;
use super::dto::{Journal, JournalInput, JournalLink, JournalPatch, JournalQuery, JournalUpload};
use super::error::JournalError;
use crate::utils::{new_id, now_unix_ms};

/// 是否是唯一约束冲突，用来识别重复流转。
fn is_constraint(err: &rusqlite::Error) -> bool {
  matches!(err, rusqlite::Error::SqliteFailure(code, _) if code.code == rusqlite::ErrorCode::ConstraintViolation)
}

/// 把布尔值收成 SQLite 用的 0/1。
fn flag(value: bool) -> i64 {
  i64::from(value)
}

/// 把扩展字段收成库里的 JSON 文本。空值存空。
fn extra_text(extra: &Option<Value>) -> Result<Option<String>, JournalError> {
  match extra {
    None => Ok(None),
    Some(Value::Null) => Ok(None),
    Some(value @ Value::Object(_)) => {
      serde_json::to_string(value).map(Some).map_err(|_| JournalError::ExtraInvalid.note())
    }
    Some(_) => Err(JournalError::ExtraInvalid.note()),
  }
}

/// 把 SQLite 查出的一行，转成 Rust 里的 Journal 结构体
///
/// # Arguments
///
/// * `row` - 数据库行
///
/// # Returns
///
/// * `Journal` - 手记详情
/// * `rusqlite::Error` - 读取失败
///
/// # Errors
///
/// * `rusqlite::Error::FromSqlConversionFailure` - 转换失败
fn map_journal(row: &rusqlite::Row<'_>) -> rusqlite::Result<Journal> {
  let extra_raw: Option<String> = row.get(8)?;
  Ok(Journal {
    id: row.get(0)?,
    kind: row.get(1)?,
    occurred_at: row.get(2)?,
    title: row.get(3)?,
    body: row.get(4)?,
    mood: row.get(5)?,
    locked: row.get::<_, i64>(6)? != 0,
    highlight: row.get::<_, i64>(7)? != 0,
    extra: extra_raw.and_then(|text| serde_json::from_str(&text).ok()),
    member_ids: Vec::new(),
    tag_ids: Vec::new(),
    place_ids: Vec::new(),
    uploads: Vec::new(),
    links: Vec::new(),
    created_at: row.get(9)?,
    updated_at: row.get(10)?,
  })
}

/// 未删除的手记是否存在。数据库错误收成手记错误。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
///
/// # Returns
///
/// * `bool` - 是否存在
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
pub(super) fn exists(conn: &Connection, id: &str) -> Result<bool, JournalError> {
  let found: Option<i64> = conn
    .query_row("SELECT 1 FROM journal WHERE id = ?1 AND deleted_at IS NULL", [id], |row| {
      row.get(0)
    })
    .optional()
    .map_err(|err| JournalError::internal("journal exists", err))?;
  Ok(found.is_some())
}

/// 读未删除手记的类型。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
///
/// # Returns
///
/// * `Option<String>` - 类型。手记不存在时为空
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
pub(super) fn kind_of(conn: &Connection, id: &str) -> Result<Option<String>, JournalError> {
  conn
    .query_row("SELECT kind FROM journal WHERE id = ?1 AND deleted_at IS NULL", [id], |row| {
      row.get(0)
    })
    .optional()
    .map_err(|err| JournalError::internal("journal kind", err))
}

/// 列出未删除的手记。不带流转。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `filter` - 筛选条件
///
/// # Returns
///
/// * `Vec<Journal>` - 手记列表
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
pub(super) fn list_journals(conn: &Connection, filter: &JournalQuery) -> Result<Vec<Journal>, JournalError> {
  query(conn, None, filter.kind.as_deref(), filter.from, filter.to, filter.highlight)
}

/// 读取一条未删除的手记，带流转。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
///
/// # Returns
///
/// * `Journal` - 手记详情
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::NotFound` - 手记不存在
pub(super) fn get_journal(conn: &Connection, id: &str) -> Result<Journal, JournalError> {
  let mut items = query(conn, Some(id), None, None, None, None)?;
  let mut journal = items.pop().ok_or_else(|| JournalError::NotFound.note())?;
  journal.links = link_list(conn, id)?;
  Ok(journal)
}

/// 写入手记，并整份写入共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `input` - 手记输入
///
/// # Returns
///
/// * `Journal` - 手记详情
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::NotFound` - 手记不存在
/// * `JournalError::ExtraInvalid` - 扩展字段不正确
/// * `JournalError::ReferencedMissing` - 引用不存在
pub(super) fn create(conn: &Connection, input: &JournalInput) -> Result<Journal, JournalError> {
  let id = new_id();
  let now = now_unix_ms();
  let occurred_at = input.occurred_at.unwrap_or(now);
  let extra = extra_text(&input.extra)?;
  let tx = conn.unchecked_transaction().map_err(|err| JournalError::internal("journal create tx", err))?;
  tx.execute(
    "INSERT INTO journal
       (id, kind, occurred_at, title, body, mood, locked, highlight, extra, created_at, updated_at)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
    params![
      id,
      input.kind,
      occurred_at,
      input.title,
      input.body,
      input.mood,
      flag(input.locked),
      flag(input.highlight),
      extra,
      now
    ],
  )
  .map_err(|err| JournalError::internal("journal create", err))?;
  replace_refs(&tx, &id, Some(&input.member_ids), Some(&input.tag_ids), Some(&input.place_ids))?;
  tx.commit().map_err(|err| JournalError::internal("journal create commit", err))?;
  get_journal(conn, &id)
}

/// 按补丁更新手记。传来的引用会整份替换。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
/// * `patch` - 手记补丁
///
/// # Returns
///
/// * `Journal` - 手记详情
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::NotFound` - 手记不存在
/// * `JournalError::ExtraInvalid` - 扩展字段不正确
/// * `JournalError::ReferencedMissing` - 引用不存在
pub(super) fn update(conn: &Connection, id: &str, patch: &JournalPatch) -> Result<Journal, JournalError> {
  let current = get_journal(conn, id)?;
  let now = now_unix_ms();
  let kind = patch.kind.clone().unwrap_or(current.kind);
  let occurred_at = patch.occurred_at.unwrap_or(current.occurred_at);
  let title = patch.title.clone().unwrap_or(current.title);
  let body = patch.body.clone().unwrap_or(current.body);
  let mood = patch.mood.clone().unwrap_or(current.mood);
  let locked = patch.locked.unwrap_or(current.locked);
  let highlight = patch.highlight.unwrap_or(current.highlight);
  let extra = if patch.clear_extra {
    None
  } else if patch.extra.is_some() {
    extra_text(&patch.extra)?
  } else {
    extra_text(&current.extra)?
  };

  let tx = conn.unchecked_transaction().map_err(|err| JournalError::internal("journal update tx", err))?;
  let n = tx
    .execute(
      "UPDATE journal SET kind = ?1, occurred_at = ?2, title = ?3, body = ?4, mood = ?5,
         locked = ?6, highlight = ?7, extra = ?8, updated_at = ?9
       WHERE id = ?10 AND deleted_at IS NULL",
      params![kind, occurred_at, title, body, mood, flag(locked), flag(highlight), extra, now, id],
    )
    .map_err(|err| JournalError::internal("journal update", err))?;
  if n == 0 {
    return Err(JournalError::NotFound.note());
  }
  replace_refs(
    &tx,
    id,
    patch.member_ids.as_deref(),
    patch.tag_ids.as_deref(),
    patch.place_ids.as_deref(),
  )?;
  tx.commit().map_err(|err| JournalError::internal("journal update commit", err))?;
  get_journal(conn, id)
}

/// 软删手记，清流转和共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
///
/// # Returns
///
/// * `()` - 成功
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::NotFound` - 手记不存在
pub(super) fn delete(conn: &Connection, id: &str) -> Result<(), JournalError> {
  let now = now_unix_ms();
  let tx = conn.unchecked_transaction().map_err(|err| JournalError::internal("journal delete tx", err))?;
  let n = tx
    .execute(
      "UPDATE journal SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
      params![now, id],
    )
    .map_err(|err| JournalError::internal("journal delete", err))?;
  if n == 0 {
    return Err(JournalError::NotFound.note());
  }
  tx.execute("DELETE FROM journal_link WHERE from_id = ?1 OR to_id = ?1", [id])
    .map_err(|err| JournalError::internal("journal links", err))?;
  clear_refs(&tx, id)?;
  tx.commit().map_err(|err| JournalError::internal("journal delete commit", err))?;
  Ok(())
}

/// 列出与手记相关的流转，按创建时间。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `journal_id` - 手记 id
///
/// # Returns
///
/// * `Vec<JournalLink>` - 流转列表
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
pub(super) fn link_list(conn: &Connection, journal_id: &str) -> Result<Vec<JournalLink>, JournalError> {
  let mut stmt = conn
    .prepare(
      "SELECT id, from_id, to_id, kind, created_at FROM journal_link
       WHERE from_id = ?1 OR to_id = ?1 ORDER BY created_at",
    )
    .map_err(|err| JournalError::internal("journal link list", err))?;
  let rows = stmt
    .query_map([journal_id], |row| {
      Ok(JournalLink {
        id: row.get(0)?,
        from_id: row.get(1)?,
        to_id: row.get(2)?,
        kind: row.get(3)?,
        created_at: row.get(4)?,
      })
    })
    .map_err(|err| JournalError::internal("journal link list", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| JournalError::internal("journal link list", err))
}

/// 写入一条流转。同一对端点、同一种流转冲突时返回已存在。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `from_id` - 来源手记
/// * `to_id` - 目标手记
/// * `kind` - 流转种类
///
/// # Returns
///
/// * `JournalLink` - 流转详情
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::LinkTaken` - 流转已存在
pub(super) fn link_create(
  conn: &Connection,
  from_id: &str,
  to_id: &str,
  kind: &str,
) -> Result<JournalLink, JournalError> {
  let id = new_id();
  let now = now_unix_ms();
  conn
    .execute(
      "INSERT INTO journal_link (id, from_id, to_id, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
      params![id, from_id, to_id, kind, now],
    )
    .map_err(|err| {
      if is_constraint(&err) {
        JournalError::LinkTaken.note()
      } else {
        JournalError::internal("journal link create", err)
      }
    })?;
  Ok(JournalLink { id, from_id: from_id.into(), to_id: to_id.into(), kind: kind.into(), created_at: now })
}

/// 硬删一条流转。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 流转 id
///
/// # Returns
///
/// * `()` - 成功
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::LinkNotFound` - 流转不存在
pub(super) fn link_delete(conn: &Connection, id: &str) -> Result<(), JournalError> {
  let n = conn
    .execute("DELETE FROM journal_link WHERE id = ?1", [id])
    .map_err(|err| JournalError::internal("journal link delete", err))?;
  if n == 0 {
    return Err(JournalError::LinkNotFound.note());
  }
  Ok(())
}

/// 按 id、类型、时间范围和高亮查出手记，并填上共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
/// * `kind` - 手记类型
/// * `from` - 开始时间
/// * `to` - 结束时间
/// * `highlight` - 是否高亮
///
/// # Returns
///
/// * `Vec<Journal>` - 手记列表
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
fn query(
  conn: &Connection,
  id: Option<&str>,
  kind: Option<&str>,
  from: Option<i64>,
  to: Option<i64>,
  highlight: Option<bool>,
) -> Result<Vec<Journal>, JournalError> {
  let sql = "SELECT id, kind, occurred_at, title, body, mood, locked, highlight, extra, created_at, updated_at
     FROM journal
     WHERE deleted_at IS NULL
       AND (?1 IS NULL OR id = ?1)
       AND (?2 IS NULL OR kind = ?2)
       AND (?3 IS NULL OR occurred_at >= ?3)
       AND (?4 IS NULL OR occurred_at < ?4)
       AND (?5 IS NULL OR highlight = ?5)
     ORDER BY occurred_at DESC, created_at DESC";
  let highlight = highlight.map(flag);
  let mut stmt = conn.prepare(sql).map_err(|err| JournalError::internal("journal list", err))?;
  let rows = stmt
    .query_map(params![id, kind, from, to, highlight], map_journal)
    .map_err(|err| JournalError::internal("journal list", err))?;
  let mut items = rows.collect::<Result<Vec<_>, _>>().map_err(|err| JournalError::internal("journal list", err))?;
  for item in &mut items {
    fill_related(conn, item)?;
  }
  Ok(items)
}

/// 填上标签、成员、地点和附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `journal` - 手记
///
/// # Returns
///
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
fn fill_related(conn: &Connection, journal: &mut Journal) -> Result<(), JournalError> {
  if let Some(extra) = &journal.extra {
    if !extra.is_object() {
      return Err(JournalError::internal("journal extra", "扩展字段不是 JSON 对象"));
    }
  }
  journal.member_ids = ref_ids(conn, "member_ref", "member_id", &journal.id)?;
  journal.tag_ids = ref_ids(conn, "tag_ref", "tag_id", &journal.id)?;
  journal.place_ids = ref_ids(conn, "place_ref", "place_id", &journal.id)?;
  journal.uploads = uploads_for(conn, &journal.id)?;
  Ok(())
}

/// 按手记 id 查出附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `journal_id` - 手记 id
///
/// # Returns
///
/// * `Vec<JournalUpload>` - 附件列表
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
fn uploads_for(conn: &Connection, journal_id: &str) -> Result<Vec<JournalUpload>, JournalError> {
  let mut stmt = conn
    .prepare("SELECT id, kind, name, mime, size, sort FROM upload WHERE owner = ?1 AND owner_id = ?2 ORDER BY sort")
    .map_err(|err| JournalError::internal("journal uploads", err))?;
  let rows = stmt
    .query_map(params![OWNER, journal_id], |row| {
      Ok(JournalUpload {
        id: row.get(0)?,
        kind: row.get(1)?,
        name: row.get(2)?,
        mime: row.get(3)?,
        size: row.get(4)?,
        sort: row.get(5)?,
      })
    })
    .map_err(|err| JournalError::internal("journal uploads", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| JournalError::internal("journal uploads", err))
}

/// 按引用表和手记 id 查出引用 id 列表。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `table` - 引用表
/// * `column` - 引用列
/// * `owner_id` - 手记 id
///
/// # Returns
///
/// * `Vec<String>` - 引用 id 列表
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
fn ref_ids(conn: &Connection, table: &str, column: &str, owner_id: &str) -> Result<Vec<String>, JournalError> {
  let sql = format!("SELECT {column} FROM {table} WHERE owner = ?1 AND owner_id = ?2");
  let mut stmt = conn.prepare(&sql).map_err(|err| JournalError::internal("journal refs", err))?;
  let rows = stmt
    .query_map(params![OWNER, owner_id], |row| row.get(0))
    .map_err(|err| JournalError::internal("journal refs", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| JournalError::internal("journal refs", err))
}

/// 按传来的 id 列表替换成员、标签、地点引用。没传的种类保持原样。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
/// * `member_ids` - 成员 id 列表
/// * `tag_ids` - 标签 id 列表
/// * `place_ids` - 地点 id 列表
///
/// # Returns
///
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::ReferencedMissing` - 引用不存在
fn replace_refs(
  conn: &Connection,
  id: &str,
  member_ids: Option<&[String]>,
  tag_ids: Option<&[String]>,
  place_ids: Option<&[String]>,
) -> Result<(), JournalError> {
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
/// * `owner_id` - 手记 id
/// * `ids` - 引用 id 列表
///
/// # Returns
///
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
/// * `JournalError::ReferencedMissing` - 引用不存在
fn replace_ref(
  conn: &Connection,
  table: &str,
  column: &str,
  source: &str,
  owner_id: &str,
  ids: &[String],
) -> Result<(), JournalError> {
  let delete_sql = format!("DELETE FROM {table} WHERE owner = ?1 AND owner_id = ?2");
  conn.execute(&delete_sql, params![OWNER, owner_id]).map_err(|err| JournalError::internal("journal refs", err))?;
  let exists_sql = format!("SELECT 1 FROM {source} WHERE id = ?1 AND deleted_at IS NULL");
  let insert_sql = format!("INSERT INTO {table} ({column}, owner, owner_id) VALUES (?1, ?2, ?3)");
  for id in ids {
    let found: Option<i64> = conn
      .query_row(&exists_sql, [id], |row| row.get(0))
      .optional()
      .map_err(|err| JournalError::internal("journal refs", err))?;
    if found.is_none() {
      return Err(JournalError::ReferencedMissing.note());
    }
    conn
      .execute(&insert_sql, params![id, OWNER, owner_id])
      .map_err(|err| JournalError::internal("journal refs", err))?;
  }
  Ok(())
}

/// 清掉手记上的成员、标签、地点引用和附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 手记 id
///
/// # Returns
///
/// * `JournalError` - 读取失败
///
/// # Errors
///
/// * `JournalError::Internal` - 内部错误
fn clear_refs(conn: &Connection, id: &str) -> Result<(), JournalError> {
  conn
    .execute("DELETE FROM member_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| JournalError::internal("journal refs", err))?;
  conn
    .execute("DELETE FROM tag_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| JournalError::internal("journal refs", err))?;
  conn
    .execute("DELETE FROM place_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| JournalError::internal("journal refs", err))?;
  conn
    .execute("DELETE FROM upload WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| JournalError::internal("journal uploads", err))?;
  Ok(())
}
