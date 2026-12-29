//! 手记的业务判断。参数整理在 commands，读写在 repository。

use rusqlite::Connection;
use serde_json::Value;

use super::constants::{
  KIND_DIARY, KIND_SPARK, KIND_WRITING, KINDS, LINK_KINDS, LINK_SPARK_TO_WRITING, LINK_WRITING_TO_DIARY,
};
use super::dto::{Journal, JournalInput, JournalLink, JournalPatch, JournalQuery};
use super::error::JournalError;
use super::repository;
use crate::db_vault::DbState;
use crate::utils::now_unix_ms;

/// 列出未删除的手记。列表不带流转。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `query` - 筛选条件
///
/// # Errors
///
/// * [`JournalError::KindInvalid`] - 类型不正确
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn list_journals(db: &DbState, query: &JournalQuery) -> Result<Vec<Journal>, JournalError> {
  if let Some(kind) = &query.kind {
    if !KINDS.contains(&kind.as_str()) {
      return Err(JournalError::KindInvalid.note());
    }
  }
  db.with_conn(|conn| repository::list_journals(conn, query))
}

/// 读取一条手记，带流转。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 手记 id
///
/// # Errors
///
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn get_journal(db: &DbState, id: &str) -> Result<Journal, JournalError> {
  db.with_conn(|conn| repository::get_journal(conn, id))
}

/// 新建手记。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `input` - 已整理过的手记内容
///
/// # Errors
///
/// * [`JournalError::ReferencedMissing`] - 引用不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn create(db: &DbState, input: JournalInput) -> Result<Journal, JournalError> {
  db.with_conn(|conn| repository::create(conn, &input))
}

/// 更新手记。空补丁直接返回当前行。改类型时，已有流转必须仍符合新类型。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 手记 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::LinkInvalid`] - 已有流转与新类型对不上
/// * [`JournalError::ReferencedMissing`] - 引用不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn update(db: &DbState, id: &str, patch: JournalPatch) -> Result<Journal, JournalError> {
  db.with_conn(|conn| {
    if patch.is_empty() {
      return repository::get_journal(conn, id);
    }
    if let Some(kind) = &patch.kind {
      ensure_kind_keeps_links(conn, id, kind)?;
    }
    repository::update(conn, id, &patch)
  })
}

/// 软删手记，并清掉关联数据。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 手记 id
///
/// # Errors
///
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn delete(db: &DbState, id: &str) -> Result<(), JournalError> {
  db.with_conn(|conn| repository::delete(conn, id))
}

/// 列出与手记相关的流转。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `journal_id` - 手记 id
///
/// # Errors
///
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn link_list(db: &DbState, journal_id: &str) -> Result<Vec<JournalLink>, JournalError> {
  db.with_conn(|conn| {
    if !repository::exists(conn, journal_id)? {
      return Err(JournalError::NotFound.note());
    }
    repository::link_list(conn, journal_id)
  })
}

/// 创建流转。两端手记必须仍存在，类型必须和流转种类对得上。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `from_id` - 来源手记
/// * `to_id` - 目标手记
/// * `kind` - 已整理过的流转种类
///
/// # Errors
///
/// * [`JournalError::KindInvalid`] - 流转种类不正确
/// * [`JournalError::LinkInvalid`] - 两端类型对不上，或两端是同一条手记
/// * [`JournalError::NotFound`] - 手记不存在
/// * [`JournalError::LinkTaken`] - 流转已存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn link_create(db: &DbState, from_id: &str, to_id: &str, kind: &str) -> Result<JournalLink, JournalError> {
  db.with_conn(|conn| {
    if from_id == to_id {
      return Err(JournalError::LinkInvalid.note());
    }
    let from_kind = repository::kind_of(conn, from_id)?.ok_or_else(|| JournalError::NotFound.note())?;
    let to_kind = repository::kind_of(conn, to_id)?.ok_or_else(|| JournalError::NotFound.note())?;
    if !link_matches(kind, &from_kind, &to_kind) {
      return Err(JournalError::LinkInvalid.note());
    }
    repository::link_create(conn, from_id, to_id, kind)
  })
}

/// 删一条流转。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 流转 id
///
/// # Errors
///
/// * [`JournalError::LinkNotFound`] - 流转不存在
/// * [`JournalError::Locked`] - 数据库未解锁
/// * [`JournalError::Internal`] - 内部错误
pub(super) fn link_delete(db: &DbState, id: &str) -> Result<(), JournalError> {
  db.with_conn(|conn| repository::link_delete(conn, id))
}

/// 整理新建参数：去掉空白，并检查标题、类型和扩展。发生时间省略时用当前时间。
///
/// # Arguments
///
/// * `input` - 前端传来的新建内容
///
/// # Errors
///
/// * [`JournalError::TitleEmpty`] - 标题为空
/// * [`JournalError::KindInvalid`] - 类型不正确
/// * [`JournalError::ExtraInvalid`] - 扩展字段不是 JSON 对象
pub(super) fn prepare_input(mut input: JournalInput) -> Result<JournalInput, JournalError> {
  input.kind = input.kind.trim().to_string();
  input.title = input.title.trim().to_string();
  input.mood = input.mood.trim().to_string();
  if input.title.is_empty() {
    return Err(JournalError::TitleEmpty.note());
  }
  if !KINDS.contains(&input.kind.as_str()) {
    return Err(JournalError::KindInvalid.note());
  }
  check_extra(&input.extra)?;
  if input.occurred_at.is_none() {
    input.occurred_at = Some(now_unix_ms());
  }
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
/// * [`JournalError::TitleEmpty`] - 标题为空
/// * [`JournalError::KindInvalid`] - 类型不正确
/// * [`JournalError::ExtraInvalid`] - 扩展字段不是 JSON 对象
pub(super) fn prepare_patch(mut patch: JournalPatch) -> Result<JournalPatch, JournalError> {
  if let Some(kind) = &patch.kind {
    let kind = kind.trim().to_string();
    if !KINDS.contains(&kind.as_str()) {
      return Err(JournalError::KindInvalid.note());
    }
    patch.kind = Some(kind);
  }
  if let Some(title) = &patch.title {
    let title = title.trim().to_string();
    if title.is_empty() {
      return Err(JournalError::TitleEmpty.note());
    }
    patch.title = Some(title);
  }
  if let Some(mood) = &patch.mood {
    patch.mood = Some(mood.trim().to_string());
  }
  if patch.extra.is_some() {
    check_extra(&patch.extra)?;
  }
  Ok(patch)
}

/// 整理列表条件。传来的类型去掉空白后必须合法。
///
/// # Arguments
///
/// * `query` - 前端传来的筛选条件
///
/// # Errors
///
/// * [`JournalError::KindInvalid`] - 类型不正确
pub(super) fn prepare_query(mut query: JournalQuery) -> Result<JournalQuery, JournalError> {
  if let Some(kind) = &query.kind {
    let kind = kind.trim().to_string();
    if kind.is_empty() {
      query.kind = None;
    } else if !KINDS.contains(&kind.as_str()) {
      return Err(JournalError::KindInvalid.note());
    } else {
      query.kind = Some(kind);
    }
  }
  Ok(query)
}

/// 整理流转种类。去掉空白后必须是允许的两种之一。
///
/// # Arguments
///
/// * `kind` - 前端传来的流转种类
///
/// # Errors
///
/// * [`JournalError::KindInvalid`] - 流转种类不正确
pub(super) fn prepare_link_kind(kind: &str) -> Result<String, JournalError> {
  let kind = kind.trim().to_string();
  if !LINK_KINDS.contains(&kind.as_str()) {
    return Err(JournalError::KindInvalid.note());
  }
  Ok(kind)
}

/// 扩展字段省略或为空时通过；有值时必须是 JSON 对象。
fn check_extra(extra: &Option<Value>) -> Result<(), JournalError> {
  match extra {
    None | Some(Value::Null) => Ok(()),
    Some(Value::Object(_)) => Ok(()),
    Some(_) => Err(JournalError::ExtraInvalid.note()),
  }
}

/// 流转种类和两端手记类型是否对得上。
fn link_matches(kind: &str, from_kind: &str, to_kind: &str) -> bool {
  match kind {
    LINK_SPARK_TO_WRITING => from_kind == KIND_SPARK && to_kind == KIND_WRITING,
    LINK_WRITING_TO_DIARY => from_kind == KIND_WRITING && to_kind == KIND_DIARY,
    _ => false,
  }
}

/// 改类型后，已有流转仍须符合两端类型。
fn ensure_kind_keeps_links(conn: &Connection, id: &str, kind: &str) -> Result<(), JournalError> {
  if !repository::exists(conn, id)? {
    return Err(JournalError::NotFound.note());
  }
  for link in repository::link_list(conn, id)? {
    let from_kind = if link.from_id == id {
      kind.to_string()
    } else {
      repository::kind_of(conn, &link.from_id)?.ok_or_else(|| JournalError::NotFound.note())?
    };
    let to_kind = if link.to_id == id {
      kind.to_string()
    } else {
      repository::kind_of(conn, &link.to_id)?.ok_or_else(|| JournalError::NotFound.note())?
    };
    if !link_matches(&link.kind, &from_kind, &to_kind) {
      return Err(JournalError::LinkInvalid.note());
    }
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::journal::constants::{KIND_DIARY, KIND_SPARK, KIND_WRITING, LINK_SPARK_TO_WRITING, LINK_WRITING_TO_DIARY};
  use crate::journal::dto::{JournalPatch, JournalQuery};

  fn setup() -> (tempfile::TempDir, DbState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let db = DbState::new(dir.path().to_path_buf());
    db.create("test-password-123", "test-password-123").expect("create db");
    (dir, db)
  }

  fn sample(kind: &str, title: &str, occurred_at: i64) -> JournalInput {
    JournalInput {
      kind: kind.into(),
      occurred_at: Some(occurred_at),
      title: title.into(),
      extra: Some(serde_json::json!({ "source": "test" })),
      ..JournalInput::default()
    }
  }

  #[test]
  fn create_list_update_and_lock() {
    let (_dir, db) = setup();
    assert!(matches!(
      prepare_input(sample(KIND_DIARY, "  ", 20)),
      Err(JournalError::TitleEmpty)
    ));
    assert!(matches!(
      prepare_input(sample("note", "公园", 20)),
      Err(JournalError::KindInvalid)
    ));
    let mut bad_extra = sample(KIND_DIARY, "公园", 20);
    bad_extra.extra = Some(serde_json::json!(["nope"]));
    assert!(matches!(prepare_input(bad_extra), Err(JournalError::ExtraInvalid)));

    let diary = create(&db, prepare_input(sample(KIND_DIARY, "公园", 20)).expect("input")).expect("create");
    assert_eq!(diary.kind, KIND_DIARY);
    assert_eq!(diary.extra, Some(serde_json::json!({ "source": "test" })));
    assert!(diary.links.is_empty());

    let spark = create(&db, prepare_input(sample(KIND_SPARK, "点子", 30)).expect("spark")).expect("spark");
    let listed = list_journals(
      &db,
      &prepare_query(JournalQuery { kind: Some(KIND_DIARY.into()), from: Some(20), to: Some(21), highlight: None })
        .expect("query"),
    )
    .expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, diary.id);
    assert!(listed[0].links.is_empty());

    let mut patch = JournalPatch::default();
    patch.title = Some("公园日记".into());
    patch.mood = Some("  晴  ".into());
    patch.highlight = Some(true);
    let updated = update(&db, &diary.id, prepare_patch(patch).expect("patch")).expect("update");
    assert_eq!(updated.title, "公园日记");
    assert_eq!(updated.mood, "晴");
    assert!(updated.highlight);

    let detail = get_journal(&db, &spark.id).expect("detail");
    assert_eq!(detail.title, "点子");

    delete(&db, &diary.id).expect("delete");
    assert!(matches!(get_journal(&db, &diary.id), Err(JournalError::NotFound)));

    db.lock().expect("lock");
    assert!(matches!(
      list_journals(&db, &JournalQuery::default()),
      Err(JournalError::Locked)
    ));
  }

  #[test]
  fn links_and_cleanup() {
    let (_dir, db) = setup();
    let spark = create(&db, prepare_input(sample(KIND_SPARK, "点子", 10)).expect("spark")).expect("spark");
    let writing = create(&db, prepare_input(sample(KIND_WRITING, "草稿", 20)).expect("writing")).expect("writing");
    let diary = create(&db, prepare_input(sample(KIND_DIARY, "日记", 30)).expect("diary")).expect("diary");

    assert!(matches!(
      link_create(&db, &spark.id, &diary.id, LINK_SPARK_TO_WRITING),
      Err(JournalError::LinkInvalid)
    ));
    assert!(matches!(
      link_create(&db, &spark.id, &spark.id, LINK_SPARK_TO_WRITING),
      Err(JournalError::LinkInvalid)
    ));

    let link = link_create(&db, &spark.id, &writing.id, LINK_SPARK_TO_WRITING).expect("link");
    assert_eq!(link.from_id, spark.id);
    assert!(matches!(
      link_create(&db, &spark.id, &writing.id, LINK_SPARK_TO_WRITING),
      Err(JournalError::LinkTaken)
    ));

    let listed = list_journals(&db, &JournalQuery::default()).expect("list");
    let listed_spark = listed.iter().find(|item| item.id == spark.id).expect("listed");
    assert!(listed_spark.links.is_empty());
    let detail = get_journal(&db, &spark.id).expect("detail");
    assert_eq!(detail.links.len(), 1);

    let follow = link_create(&db, &writing.id, &diary.id, LINK_WRITING_TO_DIARY).expect("follow");
    assert_eq!(link_list(&db, &writing.id).expect("links").len(), 2);

    let mut change = JournalPatch::default();
    change.kind = Some(KIND_DIARY.into());
    assert!(matches!(
      update(&db, &spark.id, prepare_patch(change).expect("kind")),
      Err(JournalError::LinkInvalid)
    ));

    delete(&db, &spark.id).expect("delete spark");
    assert!(matches!(get_journal(&db, &spark.id), Err(JournalError::NotFound)));
    assert!(link_list(&db, &writing.id).expect("after delete").iter().all(|item| item.id != link.id));
    assert_eq!(get_journal(&db, &writing.id).expect("writing remains").links.len(), 1);

    link_delete(&db, &follow.id).expect("delete link");
    assert!(matches!(link_delete(&db, &follow.id), Err(JournalError::LinkNotFound)));
  }
}
