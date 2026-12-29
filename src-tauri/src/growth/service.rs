//! 成长的业务判断。参数整理在 commands，读写在 repository。

use serde_json::Value;

use super::constants::KINDS;
use super::dto::{
  Growth, GrowthInput, GrowthMeasure, GrowthMeasureInput, GrowthMeasurePatch, GrowthPatch, GrowthQuery,
};
use super::error::GrowthError;
use super::repository;
use crate::db_vault::DbState;
use crate::utils::now_unix_ms;

/// 列出未删除的成长记录。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `query` - 筛选条件
///
/// # Errors
///
/// * [`GrowthError::KindInvalid`] - 类型不正确
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn list_growths(db: &DbState, query: &GrowthQuery) -> Result<Vec<Growth>, GrowthError> {
  if let Some(kind) = &query.kind
    && !KINDS.contains(&kind.as_str())
  {
    return Err(GrowthError::KindInvalid.note());
  }
  db.with_conn(|conn| repository::list_growths(conn, query))
}

/// 读取一条成长记录。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 成长记录 id
///
/// # Errors
///
/// * [`GrowthError::NotFound`] - 成长记录不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn get_growth(db: &DbState, id: &str) -> Result<Growth, GrowthError> {
  db.with_conn(|conn| repository::get_growth(conn, id))
}

/// 新建成长记录。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `input` - 已整理过的成长记录内容
///
/// # Errors
///
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn create(db: &DbState, input: GrowthInput) -> Result<Growth, GrowthError> {
  db.with_conn(|conn| repository::create(conn, &input))
}

/// 更新成长记录。空补丁直接返回当前行。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 成长记录 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`GrowthError::NotFound`] - 成长记录不存在
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn update(db: &DbState, id: &str, patch: GrowthPatch) -> Result<Growth, GrowthError> {
  db.with_conn(|conn| {
    if patch.is_empty() {
      return repository::get_growth(conn, id);
    }
    repository::update(conn, id, &patch)
  })
}

/// 软删成长记录，并清掉关联数据。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 成长记录 id
///
/// # Errors
///
/// * [`GrowthError::NotFound`] - 成长记录不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn delete(db: &DbState, id: &str) -> Result<(), GrowthError> {
  db.with_conn(|conn| repository::delete(conn, id))
}

/// 按成员列出未删除的测量。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `member_id` - 成员 id
///
/// # Errors
///
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn list_measures(db: &DbState, member_id: &str) -> Result<Vec<GrowthMeasure>, GrowthError> {
  db.with_conn(|conn| repository::list_measures(conn, member_id))
}

/// 读取一条测量。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 测量 id
///
/// # Errors
///
/// * [`GrowthError::MeasureNotFound`] - 测量不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn get_measure(db: &DbState, id: &str) -> Result<GrowthMeasure, GrowthError> {
  db.with_conn(|conn| repository::get_measure(conn, id))
}

/// 新建一次身高体重。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `input` - 已整理过的测量内容
///
/// # Errors
///
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn create_measure(db: &DbState, input: GrowthMeasureInput) -> Result<GrowthMeasure, GrowthError> {
  db.with_conn(|conn| repository::create_measure(conn, &input))
}

/// 更新一次身高体重。空补丁直接返回当前行。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 测量 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`GrowthError::MeasureNotFound`] - 测量不存在
/// * [`GrowthError::ReferencedMissing`] - 引用不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn update_measure(db: &DbState, id: &str, patch: GrowthMeasurePatch) -> Result<GrowthMeasure, GrowthError> {
  db.with_conn(|conn| {
    if patch.is_empty() {
      return repository::get_measure(conn, id);
    }
    repository::update_measure(conn, id, &patch)
  })
}

/// 软删一次身高体重。
///
/// # Arguments
///
/// * `db` - 数据库句柄
/// * `id` - 测量 id
///
/// # Errors
///
/// * [`GrowthError::MeasureNotFound`] - 测量不存在
/// * [`GrowthError::Locked`] - 数据库未解锁
/// * [`GrowthError::Internal`] - 内部错误
pub(super) fn delete_measure(db: &DbState, id: &str) -> Result<(), GrowthError> {
  db.with_conn(|conn| repository::delete_measure(conn, id))
}

/// 整理新建参数：去掉空白，并检查标题、类型、成员和扩展。发生时间省略时用当前时间。
///
/// # Arguments
///
/// * `input` - 前端传来的新建内容
///
/// # Errors
///
/// * [`GrowthError::TitleEmpty`] - 标题为空
/// * [`GrowthError::KindInvalid`] - 类型不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::ReferencedMissing`] - 主体成员为空
pub(super) fn prepare_input(mut input: GrowthInput) -> Result<GrowthInput, GrowthError> {
  input.kind = input.kind.trim().to_string();
  input.member_id = input.member_id.trim().to_string();
  input.title = input.title.trim().to_string();
  input.mood = input.mood.trim().to_string();
  if input.title.is_empty() {
    return Err(GrowthError::TitleEmpty.note());
  }
  if !KINDS.contains(&input.kind.as_str()) {
    return Err(GrowthError::KindInvalid.note());
  }
  if input.member_id.is_empty() {
    return Err(GrowthError::ReferencedMissing.note());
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
/// * [`GrowthError::TitleEmpty`] - 标题为空
/// * [`GrowthError::KindInvalid`] - 类型不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::ReferencedMissing`] - 主体成员为空
pub(super) fn prepare_patch(mut patch: GrowthPatch) -> Result<GrowthPatch, GrowthError> {
  if let Some(kind) = &patch.kind {
    let kind = kind.trim().to_string();
    if !KINDS.contains(&kind.as_str()) {
      return Err(GrowthError::KindInvalid.note());
    }
    patch.kind = Some(kind);
  }
  if let Some(member_id) = &patch.member_id {
    let member_id = member_id.trim().to_string();
    if member_id.is_empty() {
      return Err(GrowthError::ReferencedMissing.note());
    }
    patch.member_id = Some(member_id);
  }
  if let Some(title) = &patch.title {
    let title = title.trim().to_string();
    if title.is_empty() {
      return Err(GrowthError::TitleEmpty.note());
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

/// 整理列表条件。传来的类型和成员去掉空白后必须合法。
///
/// # Arguments
///
/// * `query` - 前端传来的筛选条件
///
/// # Errors
///
/// * [`GrowthError::KindInvalid`] - 类型不正确
pub(super) fn prepare_query(mut query: GrowthQuery) -> Result<GrowthQuery, GrowthError> {
  if let Some(kind) = &query.kind {
    let kind = kind.trim().to_string();
    if kind.is_empty() {
      query.kind = None;
    } else if !KINDS.contains(&kind.as_str()) {
      return Err(GrowthError::KindInvalid.note());
    } else {
      query.kind = Some(kind);
    }
  }
  if let Some(member_id) = &query.member_id {
    let member_id = member_id.trim().to_string();
    if member_id.is_empty() {
      query.member_id = None;
    } else {
      query.member_id = Some(member_id);
    }
  }
  Ok(query)
}

/// 整理测量新建参数。身高、体重必须大于 0；头围有值时也必须大于 0。
///
/// # Arguments
///
/// * `input` - 前端传来的测量内容
///
/// # Errors
///
/// * [`GrowthError::MeasureInvalid`] - 测量数值不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::ReferencedMissing`] - 主体成员为空
pub(super) fn prepare_measure_input(mut input: GrowthMeasureInput) -> Result<GrowthMeasureInput, GrowthError> {
  input.member_id = input.member_id.trim().to_string();
  input.note = input.note.trim().to_string();
  if input.member_id.is_empty() {
    return Err(GrowthError::ReferencedMissing.note());
  }
  check_measure_values(input.height_mm, input.weight_g, input.head_mm)?;
  check_extra(&input.extra)?;
  if input.occurred_at.is_none() {
    input.occurred_at = Some(now_unix_ms());
  }
  Ok(input)
}

/// 整理测量更新参数。只检查这次传来的字段。
///
/// # Arguments
///
/// * `patch` - 前端传来的更新内容
///
/// # Errors
///
/// * [`GrowthError::MeasureInvalid`] - 测量数值不正确
/// * [`GrowthError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`GrowthError::ReferencedMissing`] - 主体成员为空
pub(super) fn prepare_measure_patch(mut patch: GrowthMeasurePatch) -> Result<GrowthMeasurePatch, GrowthError> {
  if let Some(member_id) = &patch.member_id {
    let member_id = member_id.trim().to_string();
    if member_id.is_empty() {
      return Err(GrowthError::ReferencedMissing.note());
    }
    patch.member_id = Some(member_id);
  }
  if let Some(height_mm) = patch.height_mm
    && height_mm <= 0
  {
    return Err(GrowthError::MeasureInvalid.note());
  }
  if let Some(weight_g) = patch.weight_g
    && weight_g <= 0
  {
    return Err(GrowthError::MeasureInvalid.note());
  }
  if patch.clear_head_mm {
    patch.head_mm = None;
  } else if let Some(head_mm) = patch.head_mm
    && head_mm <= 0
  {
    return Err(GrowthError::MeasureInvalid.note());
  }
  if let Some(note) = &patch.note {
    patch.note = Some(note.trim().to_string());
  }
  if patch.extra.is_some() {
    check_extra(&patch.extra)?;
  }
  Ok(patch)
}

/// 整理测量列表用的成员 id。去掉空白后不能为空。
///
/// # Arguments
///
/// * `member_id` - 前端传来的成员 id
///
/// # Errors
///
/// * [`GrowthError::ReferencedMissing`] - 主体成员为空
pub(super) fn prepare_member_id(member_id: &str) -> Result<String, GrowthError> {
  let member_id = member_id.trim().to_string();
  if member_id.is_empty() {
    return Err(GrowthError::ReferencedMissing.note());
  }
  Ok(member_id)
}

/// 扩展字段省略或为空时通过；有值时必须是 JSON 对象。
fn check_extra(extra: &Option<Value>) -> Result<(), GrowthError> {
  match extra {
    None | Some(Value::Null) => Ok(()),
    Some(Value::Object(_)) => Ok(()),
    Some(_) => Err(GrowthError::ExtraInvalid.note()),
  }
}

/// 身高、体重必须大于 0。头围省略时通过，有值时必须大于 0。
fn check_measure_values(height_mm: i64, weight_g: i64, head_mm: Option<i64>) -> Result<(), GrowthError> {
  if height_mm <= 0 || weight_g <= 0 {
    return Err(GrowthError::MeasureInvalid.note());
  }
  if let Some(head_mm) = head_mm
    && head_mm <= 0
  {
    return Err(GrowthError::MeasureInvalid.note());
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::growth::constants::{KIND_MILESTONE, KIND_MOMENT};
  use crate::growth::dto::{GrowthMeasurePatch, GrowthPatch, GrowthQuery};
  use crate::utils::now_unix_ms;

  fn setup() -> (tempfile::TempDir, DbState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let db = DbState::new(dir.path().to_path_buf());
    db.create("test-password-123", "test-password-123").expect("create db");
    (dir, db)
  }

  fn insert_member(db: &DbState, id: &str, name: &str) {
    let now = now_unix_ms();
    db.with_conn(|conn| {
      conn
        .execute(
          "INSERT INTO member (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
          rusqlite::params![id, name, now],
        )
        .map_err(|_| crate::db_vault::DbError::Internal)
    })
    .expect("insert member");
  }

  fn sample(kind: &str, member_id: &str, title: &str, occurred_at: i64) -> GrowthInput {
    GrowthInput {
      kind: kind.into(),
      member_id: member_id.into(),
      occurred_at: Some(occurred_at),
      title: title.into(),
      extra: Some(serde_json::json!({ "source": "test" })),
      ..GrowthInput::default()
    }
  }

  fn measure_sample(member_id: &str, occurred_at: i64) -> GrowthMeasureInput {
    GrowthMeasureInput {
      member_id: member_id.into(),
      occurred_at: Some(occurred_at),
      height_mm: 720,
      weight_g: 8500,
      head_mm: Some(430),
      note: "体检".into(),
      extra: Some(serde_json::json!({ "source": "test" })),
    }
  }

  #[test]
  fn create_list_update_and_lock() {
    let (_dir, db) = setup();
    insert_member(&db, "m1", "小孩");
    insert_member(&db, "m2", "家人");

    assert!(matches!(
      prepare_input(sample(KIND_MILESTONE, "m1", "  ", 20)),
      Err(GrowthError::TitleEmpty)
    ));
    assert!(matches!(
      prepare_input(sample("note", "m1", "走路", 20)),
      Err(GrowthError::KindInvalid)
    ));
    assert!(matches!(
      prepare_input(sample(KIND_MILESTONE, "  ", "走路", 20)),
      Err(GrowthError::ReferencedMissing)
    ));
    let mut bad_extra = sample(KIND_MILESTONE, "m1", "走路", 20);
    bad_extra.extra = Some(serde_json::json!(["nope"]));
    assert!(matches!(prepare_input(bad_extra), Err(GrowthError::ExtraInvalid)));
    assert!(matches!(
      create(
        &db,
        prepare_input(sample(KIND_MILESTONE, "missing", "走路", 20)).expect("input")
      ),
      Err(GrowthError::ReferencedMissing)
    ));

    let mut input = sample(KIND_MILESTONE, "m1", "第一次走路", 20);
    input.member_ids = vec!["m2".into()];
    let item = create(&db, prepare_input(input).expect("input")).expect("create");
    assert_eq!(item.kind, KIND_MILESTONE);
    assert_eq!(item.member_id, "m1");
    assert_eq!(item.member_ids, vec!["m2".to_string()]);
    assert_eq!(item.extra, Some(serde_json::json!({ "source": "test" })));

    create(&db, prepare_input(sample(KIND_MOMENT, "m1", "公园", 30)).expect("moment")).expect("moment");
    let listed = list_growths(
      &db,
      &prepare_query(GrowthQuery {
        member_id: Some("m1".into()),
        kind: Some(KIND_MILESTONE.into()),
        from: Some(20),
        to: Some(21),
        highlight: None,
      })
      .expect("query"),
    )
    .expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, item.id);

    let patch = GrowthPatch {
      title: Some("走路".into()),
      mood: Some("  开心  ".into()),
      highlight: Some(true),
      ..GrowthPatch::default()
    };
    let updated = update(&db, &item.id, prepare_patch(patch).expect("patch")).expect("update");
    assert_eq!(updated.title, "走路");
    assert_eq!(updated.mood, "开心");
    assert!(updated.highlight);

    delete(&db, &item.id).expect("delete");
    assert!(matches!(get_growth(&db, &item.id), Err(GrowthError::NotFound)));
    let leftover: i64 = db
      .with_conn(|conn| {
        conn
          .query_row(
            "SELECT COUNT(*) FROM member_ref WHERE owner = 'growth' AND owner_id = ?1",
            [&item.id],
            |row| row.get(0),
          )
          .map_err(|_| crate::db_vault::DbError::Internal)
      })
      .expect("refs");
    assert_eq!(leftover, 0);

    db.lock().expect("lock");
    assert!(matches!(list_growths(&db, &GrowthQuery::default()), Err(GrowthError::Locked)));
  }

  #[test]
  fn measures_and_cleanup() {
    let (_dir, db) = setup();
    insert_member(&db, "m1", "小孩");

    let mut bad = measure_sample("m1", 10);
    bad.height_mm = 0;
    assert!(matches!(prepare_measure_input(bad), Err(GrowthError::MeasureInvalid)));
    let mut bad_head = measure_sample("m1", 10);
    bad_head.head_mm = Some(0);
    assert!(matches!(prepare_measure_input(bad_head), Err(GrowthError::MeasureInvalid)));
    assert!(matches!(
      create_measure(&db, prepare_measure_input(measure_sample("missing", 10)).expect("input")),
      Err(GrowthError::ReferencedMissing)
    ));

    let first = create_measure(&db, prepare_measure_input(measure_sample("m1", 10)).expect("input")).expect("create");
    assert_eq!(first.height_mm, 720);
    assert_eq!(first.head_mm, Some(430));
    create_measure(&db, prepare_measure_input(measure_sample("m1", 20)).expect("second")).expect("second");

    let listed = list_measures(&db, "m1").expect("list");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].occurred_at, 20);

    let patch = GrowthMeasurePatch {
      weight_g: Some(9000),
      note: Some("  复查  ".into()),
      clear_head_mm: true,
      ..GrowthMeasurePatch::default()
    };
    let updated = update_measure(&db, &first.id, prepare_measure_patch(patch).expect("patch")).expect("update");
    assert_eq!(updated.weight_g, 9000);
    assert_eq!(updated.note, "复查");
    assert_eq!(updated.head_mm, None);

    delete_measure(&db, &first.id).expect("delete");
    assert!(matches!(get_measure(&db, &first.id), Err(GrowthError::MeasureNotFound)));
    assert_eq!(list_measures(&db, "m1").expect("after delete").len(), 1);
  }
}
