//! 成长相关表的读写。
//!
//! 约定：`id` 为 UUID 文本；时间字段为 Unix 毫秒；布尔值用 INTEGER 存 `0` / `1`；
//! `deleted_at` 为空表示仍有效，有值表示已软删。成长记录、测量走软删。
//! 共用引用在成长记录软删时由这里清掉。
//!
//! 成长域：
//! - `growth`：成长记录
//! - `growth_measure`：身高体重
//!
//! 共用表。成长这边 `owner` 为 `growth`：
//! - `member` / `member_ref`：成员。写入引用前会确认成员仍存在且未删除。
//! - `tag` / `tag_ref`：标签。写入引用前会确认标签仍存在且未删除。
//! - `place` / `place_ref`：地点。写入引用前会确认地点仍存在且未删除。
//! - `upload`：附件元数据。这里只读、只删，不写入。

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use super::constants::OWNER;
use super::dto::{
  Growth, GrowthInput, GrowthMeasure, GrowthMeasureInput, GrowthMeasurePatch, GrowthPatch, GrowthQuery, GrowthUpload,
};
use super::error::GrowthError;
use crate::utils::{new_id, now_unix_ms};

/// 把布尔值收成 SQLite 用的 0/1。
fn flag(value: bool) -> i64 {
  i64::from(value)
}

/// 把扩展字段收成库里的 JSON 文本。空值存空。
fn extra_text(extra: &Option<Value>) -> Result<Option<String>, GrowthError> {
  match extra {
    None => Ok(None),
    Some(Value::Null) => Ok(None),
    Some(value @ Value::Object(_)) => {
      serde_json::to_string(value).map(Some).map_err(|_| GrowthError::ExtraInvalid.note())
    }
    Some(_) => Err(GrowthError::ExtraInvalid.note()),
  }
}

/// 把 SQLite 查出的一行，转成 Rust 里的 Growth 结构体
///
/// # Arguments
///
/// * `row` - 数据库行
///
/// # Returns
///
/// * `Growth` - 成长记录详情
/// * `rusqlite::Error` - 读取失败
///
/// # Errors
///
/// * `rusqlite::Error::FromSqlConversionFailure` - 转换失败
fn map_growth(row: &rusqlite::Row<'_>) -> rusqlite::Result<Growth> {
  let extra_raw: Option<String> = row.get(9)?;
  Ok(Growth {
    id: row.get(0)?,
    kind: row.get(1)?,
    member_id: row.get(2)?,
    occurred_at: row.get(3)?,
    title: row.get(4)?,
    body: row.get(5)?,
    mood: row.get(6)?,
    locked: row.get::<_, i64>(7)? != 0,
    highlight: row.get::<_, i64>(8)? != 0,
    extra: extra_raw.and_then(|text| serde_json::from_str(&text).ok()),
    member_ids: Vec::new(),
    tag_ids: Vec::new(),
    place_ids: Vec::new(),
    uploads: Vec::new(),
    created_at: row.get(10)?,
    updated_at: row.get(11)?,
  })
}

/// 把 SQLite 查出的一行，转成 Rust 里的 GrowthMeasure 结构体
///
/// # Arguments
///
/// * `row` - 数据库行
///
/// # Returns
///
/// * `GrowthMeasure` - 测量详情
/// * `rusqlite::Error` - 读取失败
///
/// # Errors
///
/// * `rusqlite::Error::FromSqlConversionFailure` - 转换失败
fn map_measure(row: &rusqlite::Row<'_>) -> rusqlite::Result<GrowthMeasure> {
  let extra_raw: Option<String> = row.get(7)?;
  Ok(GrowthMeasure {
    id: row.get(0)?,
    member_id: row.get(1)?,
    occurred_at: row.get(2)?,
    height_mm: row.get(3)?,
    weight_g: row.get(4)?,
    head_mm: row.get(5)?,
    note: row.get(6)?,
    extra: extra_raw.and_then(|text| serde_json::from_str(&text).ok()),
    created_at: row.get(8)?,
    updated_at: row.get(9)?,
  })
}

/// 未删除的成员是否存在。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成员 id
///
/// # Returns
///
/// * `bool` - 是否存在
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
pub(super) fn member_alive(conn: &Connection, id: &str) -> Result<bool, GrowthError> {
  let found: Option<i64> = conn
    .query_row("SELECT 1 FROM member WHERE id = ?1 AND deleted_at IS NULL", [id], |row| {
      row.get(0)
    })
    .optional()
    .map_err(|err| GrowthError::internal("growth member", err))?;
  Ok(found.is_some())
}

/// 确认成员仍存在且未删除。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成员 id
///
/// # Returns
///
/// * `()` - 成员有效
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::ReferencedMissing` - 引用不存在
pub(super) fn require_member(conn: &Connection, id: &str) -> Result<(), GrowthError> {
  if member_alive(conn, id)? { Ok(()) } else { Err(GrowthError::ReferencedMissing.note()) }
}

/// 列出未删除的成长记录。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `filter` - 筛选条件
///
/// # Returns
///
/// * `Vec<Growth>` - 成长记录列表
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
pub(super) fn list_growths(conn: &Connection, filter: &GrowthQuery) -> Result<Vec<Growth>, GrowthError> {
  query(
    conn,
    None,
    filter.member_id.as_deref(),
    filter.kind.as_deref(),
    filter.from,
    filter.to,
    filter.highlight,
  )
}

/// 读取一条未删除的成长记录。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成长记录 id
///
/// # Returns
///
/// * `Growth` - 成长记录详情
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::NotFound` - 成长记录不存在
pub(super) fn get_growth(conn: &Connection, id: &str) -> Result<Growth, GrowthError> {
  let mut items = query(conn, Some(id), None, None, None, None, None)?;
  items.pop().ok_or_else(|| GrowthError::NotFound.note())
}

/// 写入成长记录，并整份写入共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `input` - 成长记录输入
///
/// # Returns
///
/// * `Growth` - 成长记录详情
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::NotFound` - 成长记录不存在
/// * `GrowthError::ExtraInvalid` - 扩展字段不正确
/// * `GrowthError::ReferencedMissing` - 引用不存在
pub(super) fn create(conn: &Connection, input: &GrowthInput) -> Result<Growth, GrowthError> {
  require_member(conn, &input.member_id)?;
  let id = new_id();
  let now = now_unix_ms();
  let occurred_at = input.occurred_at.unwrap_or(now);
  let extra = extra_text(&input.extra)?;
  let tx = conn.unchecked_transaction().map_err(|err| GrowthError::internal("growth create tx", err))?;
  tx.execute(
    "INSERT INTO growth
       (id, kind, member_id, occurred_at, title, body, mood, locked, highlight, extra, created_at, updated_at)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
    params![
      id,
      input.kind,
      input.member_id,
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
  .map_err(|err| GrowthError::internal("growth create", err))?;
  replace_refs(&tx, &id, Some(&input.member_ids), Some(&input.tag_ids), Some(&input.place_ids))?;
  tx.commit().map_err(|err| GrowthError::internal("growth create commit", err))?;
  get_growth(conn, &id)
}

/// 按补丁更新成长记录。传来的引用会整份替换。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成长记录 id
/// * `patch` - 成长记录补丁
///
/// # Returns
///
/// * `Growth` - 成长记录详情
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::NotFound` - 成长记录不存在
/// * `GrowthError::ExtraInvalid` - 扩展字段不正确
/// * `GrowthError::ReferencedMissing` - 引用不存在
pub(super) fn update(conn: &Connection, id: &str, patch: &GrowthPatch) -> Result<Growth, GrowthError> {
  let current = get_growth(conn, id)?;
  let now = now_unix_ms();
  let kind = patch.kind.clone().unwrap_or(current.kind);
  let member_id = patch.member_id.clone().unwrap_or(current.member_id);
  require_member(conn, &member_id)?;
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

  let tx = conn.unchecked_transaction().map_err(|err| GrowthError::internal("growth update tx", err))?;
  let n = tx
    .execute(
      "UPDATE growth SET kind = ?1, member_id = ?2, occurred_at = ?3, title = ?4, body = ?5, mood = ?6,
         locked = ?7, highlight = ?8, extra = ?9, updated_at = ?10
       WHERE id = ?11 AND deleted_at IS NULL",
      params![kind, member_id, occurred_at, title, body, mood, flag(locked), flag(highlight), extra, now, id],
    )
    .map_err(|err| GrowthError::internal("growth update", err))?;
  if n == 0 {
    return Err(GrowthError::NotFound.note());
  }
  replace_refs(
    &tx,
    id,
    patch.member_ids.as_deref(),
    patch.tag_ids.as_deref(),
    patch.place_ids.as_deref(),
  )?;
  tx.commit().map_err(|err| GrowthError::internal("growth update commit", err))?;
  get_growth(conn, id)
}

/// 软删成长记录，清共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成长记录 id
///
/// # Returns
///
/// * `()` - 成功
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::NotFound` - 成长记录不存在
pub(super) fn delete(conn: &Connection, id: &str) -> Result<(), GrowthError> {
  let now = now_unix_ms();
  let tx = conn.unchecked_transaction().map_err(|err| GrowthError::internal("growth delete tx", err))?;
  let n = tx
    .execute(
      "UPDATE growth SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
      params![now, id],
    )
    .map_err(|err| GrowthError::internal("growth delete", err))?;
  if n == 0 {
    return Err(GrowthError::NotFound.note());
  }
  clear_refs(&tx, id)?;
  tx.commit().map_err(|err| GrowthError::internal("growth delete commit", err))?;
  Ok(())
}

/// 按成员列出未删除的测量，发生时间晚的在前。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `member_id` - 成员 id
///
/// # Returns
///
/// * `Vec<GrowthMeasure>` - 测量列表
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::ReferencedMissing` - 引用不存在
pub(super) fn list_measures(conn: &Connection, member_id: &str) -> Result<Vec<GrowthMeasure>, GrowthError> {
  require_member(conn, member_id)?;
  let mut stmt = conn
    .prepare(
      "SELECT id, member_id, occurred_at, height_mm, weight_g, head_mm, note, extra, created_at, updated_at
       FROM growth_measure
       WHERE deleted_at IS NULL AND member_id = ?1
       ORDER BY occurred_at DESC, created_at DESC",
    )
    .map_err(|err| GrowthError::internal("growth measure list", err))?;
  let rows =
    stmt.query_map([member_id], map_measure).map_err(|err| GrowthError::internal("growth measure list", err))?;
  let items = rows.collect::<Result<Vec<_>, _>>().map_err(|err| GrowthError::internal("growth measure list", err))?;
  for item in &items {
    check_measure_extra(item)?;
  }
  Ok(items)
}

/// 读取一条未删除的测量。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 测量 id
///
/// # Returns
///
/// * `GrowthMeasure` - 测量详情
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::MeasureNotFound` - 测量不存在
pub(super) fn get_measure(conn: &Connection, id: &str) -> Result<GrowthMeasure, GrowthError> {
  let item = conn
    .query_row(
      "SELECT id, member_id, occurred_at, height_mm, weight_g, head_mm, note, extra, created_at, updated_at
       FROM growth_measure
       WHERE id = ?1 AND deleted_at IS NULL",
      [id],
      map_measure,
    )
    .optional()
    .map_err(|err| GrowthError::internal("growth measure get", err))?
    .ok_or_else(|| GrowthError::MeasureNotFound.note())?;
  check_measure_extra(&item)?;
  Ok(item)
}

/// 写入一次身高体重。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `input` - 测量输入
///
/// # Returns
///
/// * `GrowthMeasure` - 测量详情
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::MeasureNotFound` - 测量不存在
/// * `GrowthError::ExtraInvalid` - 扩展字段不正确
/// * `GrowthError::ReferencedMissing` - 引用不存在
pub(super) fn create_measure(conn: &Connection, input: &GrowthMeasureInput) -> Result<GrowthMeasure, GrowthError> {
  require_member(conn, &input.member_id)?;
  let id = new_id();
  let now = now_unix_ms();
  let occurred_at = input.occurred_at.unwrap_or(now);
  let extra = extra_text(&input.extra)?;
  conn
    .execute(
      "INSERT INTO growth_measure
         (id, member_id, occurred_at, height_mm, weight_g, head_mm, note, extra, created_at, updated_at)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
      params![id, input.member_id, occurred_at, input.height_mm, input.weight_g, input.head_mm, input.note, extra, now],
    )
    .map_err(|err| GrowthError::internal("growth measure create", err))?;
  get_measure(conn, &id)
}

/// 按补丁更新一次身高体重。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 测量 id
/// * `patch` - 测量补丁
///
/// # Returns
///
/// * `GrowthMeasure` - 测量详情
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::MeasureNotFound` - 测量不存在
/// * `GrowthError::ExtraInvalid` - 扩展字段不正确
/// * `GrowthError::ReferencedMissing` - 引用不存在
pub(super) fn update_measure(
  conn: &Connection,
  id: &str,
  patch: &GrowthMeasurePatch,
) -> Result<GrowthMeasure, GrowthError> {
  let current = get_measure(conn, id)?;
  let now = now_unix_ms();
  let member_id = patch.member_id.clone().unwrap_or(current.member_id);
  require_member(conn, &member_id)?;
  let occurred_at = patch.occurred_at.unwrap_or(current.occurred_at);
  let height_mm = patch.height_mm.unwrap_or(current.height_mm);
  let weight_g = patch.weight_g.unwrap_or(current.weight_g);
  let head_mm = if patch.clear_head_mm {
    None
  } else if patch.head_mm.is_some() {
    patch.head_mm
  } else {
    current.head_mm
  };
  let note = patch.note.clone().unwrap_or(current.note);
  let extra = if patch.clear_extra {
    None
  } else if patch.extra.is_some() {
    extra_text(&patch.extra)?
  } else {
    extra_text(&current.extra)?
  };

  let n = conn
    .execute(
      "UPDATE growth_measure
       SET member_id = ?1, occurred_at = ?2, height_mm = ?3, weight_g = ?4, head_mm = ?5,
           note = ?6, extra = ?7, updated_at = ?8
       WHERE id = ?9 AND deleted_at IS NULL",
      params![member_id, occurred_at, height_mm, weight_g, head_mm, note, extra, now, id],
    )
    .map_err(|err| GrowthError::internal("growth measure update", err))?;
  if n == 0 {
    return Err(GrowthError::MeasureNotFound.note());
  }
  get_measure(conn, id)
}

/// 软删一次身高体重。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 测量 id
///
/// # Returns
///
/// * `()` - 成功
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::MeasureNotFound` - 测量不存在
pub(super) fn delete_measure(conn: &Connection, id: &str) -> Result<(), GrowthError> {
  let now = now_unix_ms();
  let n = conn
    .execute(
      "UPDATE growth_measure SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
      params![now, id],
    )
    .map_err(|err| GrowthError::internal("growth measure delete", err))?;
  if n == 0 { Err(GrowthError::MeasureNotFound.note()) } else { Ok(()) }
}

/// 按 id、成员、类型、时间范围和高亮查出成长记录，并填上共用引用。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成长记录 id
/// * `member_id` - 主体成员 id
/// * `kind` - 成长记录类型
/// * `from` - 开始时间
/// * `to` - 结束时间
/// * `highlight` - 是否高亮
///
/// # Returns
///
/// * `Vec<Growth>` - 成长记录列表
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
fn query(
  conn: &Connection,
  id: Option<&str>,
  member_id: Option<&str>,
  kind: Option<&str>,
  from: Option<i64>,
  to: Option<i64>,
  highlight: Option<bool>,
) -> Result<Vec<Growth>, GrowthError> {
  let sql =
    "SELECT id, kind, member_id, occurred_at, title, body, mood, locked, highlight, extra, created_at, updated_at
     FROM growth
     WHERE deleted_at IS NULL
       AND (?1 IS NULL OR id = ?1)
       AND (?2 IS NULL OR member_id = ?2)
       AND (?3 IS NULL OR kind = ?3)
       AND (?4 IS NULL OR occurred_at >= ?4)
       AND (?5 IS NULL OR occurred_at < ?5)
       AND (?6 IS NULL OR highlight = ?6)
     ORDER BY occurred_at DESC, created_at DESC";
  let highlight = highlight.map(flag);
  let mut stmt = conn.prepare(sql).map_err(|err| GrowthError::internal("growth list", err))?;
  let rows = stmt
    .query_map(params![id, member_id, kind, from, to, highlight], map_growth)
    .map_err(|err| GrowthError::internal("growth list", err))?;
  let mut items = rows.collect::<Result<Vec<_>, _>>().map_err(|err| GrowthError::internal("growth list", err))?;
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
/// * `growth` - 成长记录
///
/// # Returns
///
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
fn fill_related(conn: &Connection, growth: &mut Growth) -> Result<(), GrowthError> {
  if let Some(extra) = &growth.extra
    && !extra.is_object()
  {
    return Err(GrowthError::internal("growth extra", "扩展字段不是 JSON 对象"));
  }
  growth.member_ids = ref_ids(conn, "member_ref", "member_id", &growth.id)?;
  growth.tag_ids = ref_ids(conn, "tag_ref", "tag_id", &growth.id)?;
  growth.place_ids = ref_ids(conn, "place_ref", "place_id", &growth.id)?;
  growth.uploads = uploads_for(conn, &growth.id)?;
  Ok(())
}

/// 测量上的扩展字段必须是 JSON 对象。
fn check_measure_extra(measure: &GrowthMeasure) -> Result<(), GrowthError> {
  if let Some(extra) = &measure.extra
    && !extra.is_object()
  {
    return Err(GrowthError::internal("growth measure extra", "扩展字段不是 JSON 对象"));
  }
  Ok(())
}

/// 按成长记录 id 查出附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `growth_id` - 成长记录 id
///
/// # Returns
///
/// * `Vec<GrowthUpload>` - 附件列表
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
fn uploads_for(conn: &Connection, growth_id: &str) -> Result<Vec<GrowthUpload>, GrowthError> {
  let mut stmt = conn
    .prepare("SELECT id, kind, name, mime, size, sort FROM upload WHERE owner = ?1 AND owner_id = ?2 ORDER BY sort")
    .map_err(|err| GrowthError::internal("growth uploads", err))?;
  let rows = stmt
    .query_map(params![OWNER, growth_id], |row| {
      Ok(GrowthUpload {
        id: row.get(0)?,
        kind: row.get(1)?,
        name: row.get(2)?,
        mime: row.get(3)?,
        size: row.get(4)?,
        sort: row.get(5)?,
      })
    })
    .map_err(|err| GrowthError::internal("growth uploads", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| GrowthError::internal("growth uploads", err))
}

/// 按引用表和成长记录 id 查出引用 id 列表。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `table` - 引用表
/// * `column` - 引用列
/// * `owner_id` - 成长记录 id
///
/// # Returns
///
/// * `Vec<String>` - 引用 id 列表
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
fn ref_ids(conn: &Connection, table: &str, column: &str, owner_id: &str) -> Result<Vec<String>, GrowthError> {
  let sql = format!("SELECT {column} FROM {table} WHERE owner = ?1 AND owner_id = ?2");
  let mut stmt = conn.prepare(&sql).map_err(|err| GrowthError::internal("growth refs", err))?;
  let rows = stmt
    .query_map(params![OWNER, owner_id], |row| row.get(0))
    .map_err(|err| GrowthError::internal("growth refs", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| GrowthError::internal("growth refs", err))
}

/// 按传来的 id 列表替换成员、标签、地点引用。没传的种类保持原样。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成长记录 id
/// * `member_ids` - 成员 id 列表
/// * `tag_ids` - 标签 id 列表
/// * `place_ids` - 地点 id 列表
///
/// # Returns
///
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::ReferencedMissing` - 引用不存在
fn replace_refs(
  conn: &Connection,
  id: &str,
  member_ids: Option<&[String]>,
  tag_ids: Option<&[String]>,
  place_ids: Option<&[String]>,
) -> Result<(), GrowthError> {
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
/// * `owner_id` - 成长记录 id
/// * `ids` - 引用 id 列表
///
/// # Returns
///
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
/// * `GrowthError::ReferencedMissing` - 引用不存在
fn replace_ref(
  conn: &Connection,
  table: &str,
  column: &str,
  source: &str,
  owner_id: &str,
  ids: &[String],
) -> Result<(), GrowthError> {
  let delete_sql = format!("DELETE FROM {table} WHERE owner = ?1 AND owner_id = ?2");
  conn.execute(&delete_sql, params![OWNER, owner_id]).map_err(|err| GrowthError::internal("growth refs", err))?;
  let exists_sql = format!("SELECT 1 FROM {source} WHERE id = ?1 AND deleted_at IS NULL");
  let insert_sql = format!("INSERT INTO {table} ({column}, owner, owner_id) VALUES (?1, ?2, ?3)");
  for id in ids {
    let found: Option<i64> = conn
      .query_row(&exists_sql, [id], |row| row.get(0))
      .optional()
      .map_err(|err| GrowthError::internal("growth refs", err))?;
    if found.is_none() {
      return Err(GrowthError::ReferencedMissing.note());
    }
    conn.execute(&insert_sql, params![id, OWNER, owner_id]).map_err(|err| GrowthError::internal("growth refs", err))?;
  }
  Ok(())
}

/// 清掉成长记录上的成员、标签、地点引用和附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 成长记录 id
///
/// # Returns
///
/// * `GrowthError` - 读取失败
///
/// # Errors
///
/// * `GrowthError::Internal` - 内部错误
fn clear_refs(conn: &Connection, id: &str) -> Result<(), GrowthError> {
  conn
    .execute("DELETE FROM member_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| GrowthError::internal("growth refs", err))?;
  conn
    .execute("DELETE FROM tag_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| GrowthError::internal("growth refs", err))?;
  conn
    .execute("DELETE FROM place_ref WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| GrowthError::internal("growth refs", err))?;
  conn
    .execute("DELETE FROM upload WHERE owner = ?1 AND owner_id = ?2", params![OWNER, id])
    .map_err(|err| GrowthError::internal("growth uploads", err))?;
  Ok(())
}
