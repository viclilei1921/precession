//! 书库的业务判断。参数整理在 commands，读写在 repository。

use serde_json::Value;

use super::constants::{NOTE_KINDS, STATUS_WANT, STATUSES};
use super::dto::{Book, BookInput, BookNote, BookNoteInput, BookNotePatch, BookPatch, BookQuery};
use super::error::LibraryError;
use super::repository;
use crate::db_open::OpenState;
use crate::db_vault::DbState;
use crate::utils::now_unix_ms;
use rusqlite::Connection;

/// 列出未删除的书籍。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `query` - 筛选条件
///
/// # Errors
///
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn list_books(open: &OpenState, query: &BookQuery) -> Result<Vec<Book>, LibraryError> {
  open.with_conn(|conn| list_books_on(conn, query))
}

/// 列出加密库中未删除的书籍。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `query` - 筛选条件
///
/// # Errors
///
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_list_books(db: &DbState, query: &BookQuery) -> Result<Vec<Book>, LibraryError> {
  db.with_conn(|conn| list_books_on(conn, query))
}

/// 读取一条书籍，带附件。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `id` - 书籍 id
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn get_book(open: &OpenState, id: &str) -> Result<Book, LibraryError> {
  open.with_conn(|conn| repository::get_book(conn, id))
}

/// 读取加密库中的一条书籍，带附件。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `id` - 书籍 id
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_get_book(db: &DbState, id: &str) -> Result<Book, LibraryError> {
  db.with_conn(|conn| repository::get_book(conn, id))
}

/// 新建书籍。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `input` - 已整理过的书籍内容
///
/// # Errors
///
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn create_book(open: &OpenState, input: BookInput) -> Result<Book, LibraryError> {
  open.with_conn(|conn| repository::create_book(conn, &input))
}

/// 在加密库新建书籍。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `input` - 已整理过的书籍内容
///
/// # Errors
///
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_create_book(db: &DbState, input: BookInput) -> Result<Book, LibraryError> {
  db.with_conn(|conn| repository::create_book(conn, &input))
}

/// 更新书籍。空补丁直接返回当前行。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `id` - 书籍 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn update_book(open: &OpenState, id: &str, patch: BookPatch) -> Result<Book, LibraryError> {
  open.with_conn(|conn| update_book_on(conn, id, &patch))
}

/// 更新加密库中的书籍。空补丁直接返回当前行。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `id` - 书籍 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_update_book(db: &DbState, id: &str, patch: BookPatch) -> Result<Book, LibraryError> {
  db.with_conn(|conn| update_book_on(conn, id, &patch))
}

/// 软删书籍，并清掉书摘和附件元数据。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `id` - 书籍 id
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn delete_book(open: &OpenState, id: &str) -> Result<(), LibraryError> {
  open.with_conn(|conn| repository::delete_book(conn, id))
}

/// 软删加密库中的书籍，并清掉书摘和附件元数据。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `id` - 书籍 id
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_delete_book(db: &DbState, id: &str) -> Result<(), LibraryError> {
  db.with_conn(|conn| repository::delete_book(conn, id))
}

/// 列出一本书上未删除的书摘和笔记。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `book_id` - 书籍 id
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn list_notes(open: &OpenState, book_id: &str) -> Result<Vec<BookNote>, LibraryError> {
  open.with_conn(|conn| list_notes_on(conn, book_id))
}

/// 列出加密库中一本书上未删除的书摘和笔记。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `book_id` - 书籍 id
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_list_notes(db: &DbState, book_id: &str) -> Result<Vec<BookNote>, LibraryError> {
  db.with_conn(|conn| list_notes_on(conn, book_id))
}

/// 读取一条书摘或笔记。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `id` - 笔记 id
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn get_note(open: &OpenState, id: &str) -> Result<BookNote, LibraryError> {
  open.with_conn(|conn| repository::get_note(conn, id))
}

/// 读取加密库中的一条书摘或笔记。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `id` - 笔记 id
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_get_note(db: &DbState, id: &str) -> Result<BookNote, LibraryError> {
  db.with_conn(|conn| repository::get_note(conn, id))
}

/// 新建书摘或笔记。所属书籍必须仍存在。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `input` - 已整理过的笔记内容
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn create_note(open: &OpenState, input: BookNoteInput) -> Result<BookNote, LibraryError> {
  open.with_conn(|conn| create_note_on(conn, &input))
}

/// 在加密库新建书摘或笔记。所属书籍必须仍存在。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `input` - 已整理过的笔记内容
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_create_note(db: &DbState, input: BookNoteInput) -> Result<BookNote, LibraryError> {
  db.with_conn(|conn| create_note_on(conn, &input))
}

/// 更新书摘或笔记。空补丁直接返回当前行。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `id` - 笔记 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn update_note(open: &OpenState, id: &str, patch: BookNotePatch) -> Result<BookNote, LibraryError> {
  open.with_conn(|conn| update_note_on(conn, id, &patch))
}

/// 更新加密库中的书摘或笔记。空补丁直接返回当前行。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `id` - 笔记 id
/// * `patch` - 已整理过的更新内容
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_update_note(db: &DbState, id: &str, patch: BookNotePatch) -> Result<BookNote, LibraryError> {
  db.with_conn(|conn| update_note_on(conn, id, &patch))
}

/// 软删书摘或笔记，并清掉附件元数据。
///
/// # Arguments
///
/// * `open` - 明文库句柄
/// * `id` - 笔记 id
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn delete_note(open: &OpenState, id: &str) -> Result<(), LibraryError> {
  open.with_conn(|conn| repository::delete_note(conn, id))
}

/// 软删加密库中的书摘或笔记，并清掉附件元数据。
///
/// # Arguments
///
/// * `db` - 加密库句柄
/// * `id` - 笔记 id
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
pub(super) fn vault_delete_note(db: &DbState, id: &str) -> Result<(), LibraryError> {
  db.with_conn(|conn| repository::delete_note(conn, id))
}

/// 在给定连接上列出未删除书籍。
fn list_books_on(conn: &Connection, query: &BookQuery) -> Result<Vec<Book>, LibraryError> {
  if let Some(status) = &query.status
    && !STATUSES.contains(&status.as_str())
  {
    return Err(LibraryError::StatusInvalid.note());
  }
  repository::list_books(conn, query)
}

/// 在给定连接上更新书籍。空补丁直接返回当前行。
fn update_book_on(conn: &Connection, id: &str, patch: &BookPatch) -> Result<Book, LibraryError> {
  if patch.is_empty() {
    return repository::get_book(conn, id);
  }
  repository::update_book(conn, id, patch)
}

/// 在给定连接上列出一本书的书摘。书籍必须仍存在。
fn list_notes_on(conn: &Connection, book_id: &str) -> Result<Vec<BookNote>, LibraryError> {
  if !repository::book_exists(conn, book_id)? {
    return Err(LibraryError::NotFound.note());
  }
  repository::list_notes(conn, book_id)
}

/// 在给定连接上新建书摘。所属书籍必须仍存在。
fn create_note_on(conn: &Connection, input: &BookNoteInput) -> Result<BookNote, LibraryError> {
  if !repository::book_exists(conn, &input.book_id)? {
    return Err(LibraryError::NotFound.note());
  }
  repository::create_note(conn, input)
}

/// 在给定连接上更新书摘。空补丁直接返回当前行。
fn update_note_on(conn: &Connection, id: &str, patch: &BookNotePatch) -> Result<BookNote, LibraryError> {
  if patch.is_empty() {
    return repository::get_note(conn, id);
  }
  repository::update_note(conn, id, patch)
}

/// 整理新建书籍参数：去掉空白，并检查标题、状态、进度、页码、评分和扩展。
///
/// # Arguments
///
/// * `input` - 前端传来的新建内容
///
/// # Errors
///
/// * [`LibraryError::TitleEmpty`] - 标题为空
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::ProgressInvalid`] - 进度不正确
/// * [`LibraryError::FieldInvalid`] - 页码或评分不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
pub(super) fn prepare_book_input(mut input: BookInput) -> Result<BookInput, LibraryError> {
  input.title = input.title.trim().to_string();
  input.subtitle = input.subtitle.trim().to_string();
  input.author = input.author.trim().to_string();
  input.publisher = input.publisher.trim().to_string();
  input.isbn = input.isbn.trim().to_string();
  if input.title.is_empty() {
    return Err(LibraryError::TitleEmpty.note());
  }
  let status = input.status.as_deref().unwrap_or(STATUS_WANT).trim().to_string();
  if !STATUSES.contains(&status.as_str()) {
    return Err(LibraryError::StatusInvalid.note());
  }
  input.status = Some(status);
  let progress = input.progress.unwrap_or(0.0);
  check_progress(progress)?;
  input.progress = Some(progress);
  check_page(input.current_page)?;
  check_page(input.total_pages)?;
  check_rating(input.rating)?;
  check_extra(&input.extra)?;
  Ok(input)
}

/// 整理更新书籍参数。只检查这次传来的字段。
///
/// # Arguments
///
/// * `patch` - 前端传来的更新内容
///
/// # Errors
///
/// * [`LibraryError::TitleEmpty`] - 标题为空
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::ProgressInvalid`] - 进度不正确
/// * [`LibraryError::FieldInvalid`] - 页码或评分不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
pub(super) fn prepare_book_patch(mut patch: BookPatch) -> Result<BookPatch, LibraryError> {
  if let Some(title) = &patch.title {
    let title = title.trim().to_string();
    if title.is_empty() {
      return Err(LibraryError::TitleEmpty.note());
    }
    patch.title = Some(title);
  }
  if let Some(subtitle) = &patch.subtitle {
    patch.subtitle = Some(subtitle.trim().to_string());
  }
  if let Some(author) = &patch.author {
    patch.author = Some(author.trim().to_string());
  }
  if let Some(publisher) = &patch.publisher {
    patch.publisher = Some(publisher.trim().to_string());
  }
  if let Some(isbn) = &patch.isbn {
    patch.isbn = Some(isbn.trim().to_string());
  }
  if let Some(status) = &patch.status {
    let status = status.trim().to_string();
    if !STATUSES.contains(&status.as_str()) {
      return Err(LibraryError::StatusInvalid.note());
    }
    patch.status = Some(status);
  }
  if let Some(progress) = patch.progress {
    check_progress(progress)?;
  }
  if !patch.clear_current_page {
    check_page(patch.current_page)?;
  }
  if !patch.clear_total_pages {
    check_page(patch.total_pages)?;
  }
  if !patch.clear_rating {
    check_rating(patch.rating)?;
  }
  if patch.extra.is_some() {
    check_extra(&patch.extra)?;
  }
  Ok(patch)
}

/// 整理列表条件。传来的状态去掉空白后必须合法。
///
/// # Arguments
///
/// * `query` - 前端传来的筛选条件
///
/// # Errors
///
/// * [`LibraryError::StatusInvalid`] - 状态不正确
pub(super) fn prepare_book_query(mut query: BookQuery) -> Result<BookQuery, LibraryError> {
  if let Some(status) = &query.status {
    let status = status.trim().to_string();
    if status.is_empty() {
      query.status = None;
    } else if !STATUSES.contains(&status.as_str()) {
      return Err(LibraryError::StatusInvalid.note());
    } else {
      query.status = Some(status);
    }
  }
  Ok(query)
}

/// 整理新建笔记参数。发生时间省略时用当前时间。
///
/// # Arguments
///
/// * `input` - 前端传来的新建内容
///
/// # Errors
///
/// * [`LibraryError::KindInvalid`] - 类型不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
pub(super) fn prepare_note_input(mut input: BookNoteInput) -> Result<BookNoteInput, LibraryError> {
  input.book_id = input.book_id.trim().to_string();
  input.kind = input.kind.trim().to_string();
  input.title = input.title.trim().to_string();
  input.chapter = input.chapter.trim().to_string();
  input.location = input.location.trim().to_string();
  if input.book_id.is_empty() {
    return Err(LibraryError::NotFound.note());
  }
  if !NOTE_KINDS.contains(&input.kind.as_str()) {
    return Err(LibraryError::KindInvalid.note());
  }
  check_extra(&input.extra)?;
  if input.occurred_at.is_none() {
    input.occurred_at = Some(now_unix_ms());
  }
  Ok(input)
}

/// 整理更新笔记参数。只检查这次传来的字段。
///
/// # Arguments
///
/// * `patch` - 前端传来的更新内容
///
/// # Errors
///
/// * [`LibraryError::KindInvalid`] - 类型不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
pub(super) fn prepare_note_patch(mut patch: BookNotePatch) -> Result<BookNotePatch, LibraryError> {
  if let Some(kind) = &patch.kind {
    let kind = kind.trim().to_string();
    if !NOTE_KINDS.contains(&kind.as_str()) {
      return Err(LibraryError::KindInvalid.note());
    }
    patch.kind = Some(kind);
  }
  if let Some(title) = &patch.title {
    patch.title = Some(title.trim().to_string());
  }
  if let Some(chapter) = &patch.chapter {
    patch.chapter = Some(chapter.trim().to_string());
  }
  if let Some(location) = &patch.location {
    patch.location = Some(location.trim().to_string());
  }
  if patch.extra.is_some() {
    check_extra(&patch.extra)?;
  }
  Ok(patch)
}

/// 进度必须落在 0 到 1。
fn check_progress(progress: f64) -> Result<(), LibraryError> {
  if !(0.0..=1.0).contains(&progress) {
    return Err(LibraryError::ProgressInvalid.note());
  }
  Ok(())
}

/// 页码省略时通过；有值时不能为负。
fn check_page(page: Option<i64>) -> Result<(), LibraryError> {
  if page.is_some_and(|value| value < 0) {
    return Err(LibraryError::FieldInvalid.note());
  }
  Ok(())
}

/// 评分省略时通过；有值时必须是 1 到 5。
fn check_rating(rating: Option<i64>) -> Result<(), LibraryError> {
  if rating.is_some_and(|value| !(1..=5).contains(&value)) {
    return Err(LibraryError::FieldInvalid.note());
  }
  Ok(())
}

/// 扩展字段省略或为空时通过；有值时必须是 JSON 对象。
fn check_extra(extra: &Option<Value>) -> Result<(), LibraryError> {
  match extra {
    None | Some(Value::Null) => Ok(()),
    Some(Value::Object(_)) => Ok(()),
    Some(_) => Err(LibraryError::ExtraInvalid.note()),
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db_open::OpenState;
  use crate::library::constants::{KIND_EXCERPT, KIND_NOTE, STATUS_READING, STATUS_WANT};
  use crate::library::dto::{BookNotePatch, BookPatch, BookQuery};

  fn setup() -> (tempfile::TempDir, OpenState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let open = OpenState::open(dir.path().to_path_buf()).expect("open");
    (dir, open)
  }

  fn sample_book(title: &str) -> BookInput {
    BookInput {
      title: title.into(),
      author: "作者".into(),
      extra: Some(serde_json::json!({ "source": "test" })),
      ..BookInput::default()
    }
  }

  #[test]
  fn create_list_update_and_delete_book() {
    let (_dir, open) = setup();
    assert!(matches!(prepare_book_input(sample_book("  ")), Err(LibraryError::TitleEmpty)));
    let mut bad_status = sample_book("百年孤独");
    bad_status.status = Some("done".into());
    assert!(matches!(prepare_book_input(bad_status), Err(LibraryError::StatusInvalid)));
    let mut bad_progress = sample_book("百年孤独");
    bad_progress.progress = Some(1.2);
    assert!(matches!(prepare_book_input(bad_progress), Err(LibraryError::ProgressInvalid)));
    let mut bad_rating = sample_book("百年孤独");
    bad_rating.rating = Some(9);
    assert!(matches!(prepare_book_input(bad_rating), Err(LibraryError::FieldInvalid)));
    let mut bad_extra = sample_book("百年孤独");
    bad_extra.extra = Some(serde_json::json!(["nope"]));
    assert!(matches!(prepare_book_input(bad_extra), Err(LibraryError::ExtraInvalid)));

    let book = create_book(&open, prepare_book_input(sample_book(" 百年孤独 ")).expect("input")).expect("create");
    assert_eq!(book.title, "百年孤独");
    assert_eq!(book.status, STATUS_WANT);
    assert_eq!(book.progress, 0.0);
    assert_eq!(book.extra, Some(serde_json::json!({ "source": "test" })));

    let listed = list_books(
      &open,
      &prepare_book_query(BookQuery { status: Some(STATUS_WANT.into()) }).expect("query"),
    )
    .expect("list");
    assert_eq!(listed.len(), 1);

    let mut patch = BookPatch::default();
    patch.status = Some(STATUS_READING.into());
    patch.progress = Some(0.25);
    patch.rating = Some(5);
    let updated = update_book(&open, &book.id, prepare_book_patch(patch).expect("patch")).expect("update");
    assert_eq!(updated.status, STATUS_READING);
    assert_eq!(updated.progress, 0.25);
    assert_eq!(updated.rating, Some(5));

    delete_book(&open, &book.id).expect("delete");
    assert!(matches!(get_book(&open, &book.id), Err(LibraryError::NotFound)));
  }

  #[test]
  fn notes_and_cleanup() {
    let (_dir, open) = setup();
    let book = create_book(&open, prepare_book_input(sample_book("活着")).expect("input")).expect("create");

    assert!(matches!(
      prepare_note_input(BookNoteInput { book_id: book.id.clone(), kind: "quote".into(), ..BookNoteInput::default() }),
      Err(LibraryError::KindInvalid)
    ));
    assert!(matches!(
      create_note(
        &open,
        prepare_note_input(BookNoteInput {
          book_id: "missing".into(),
          kind: KIND_EXCERPT.into(),
          body: "摘录".into(),
          ..BookNoteInput::default()
        })
        .expect("note input")
      ),
      Err(LibraryError::NotFound)
    ));

    let note = create_note(
      &open,
      prepare_note_input(BookNoteInput {
        book_id: book.id.clone(),
        kind: KIND_EXCERPT.into(),
        title: " 雨 ".into(),
        body: "要下雨了".into(),
        chapter: "第一章".into(),
        ..BookNoteInput::default()
      })
      .expect("note"),
    )
    .expect("create note");
    assert_eq!(note.title, "雨");
    assert_eq!(note.kind, KIND_EXCERPT);

    let listed = list_notes(&open, &book.id).expect("notes");
    assert_eq!(listed.len(), 1);

    let mut patch = BookNotePatch::default();
    patch.kind = Some(KIND_NOTE.into());
    patch.highlight = Some(true);
    let updated = update_note(&open, &note.id, prepare_note_patch(patch).expect("patch")).expect("update");
    assert_eq!(updated.kind, KIND_NOTE);
    assert!(updated.highlight);

    open
      .with_conn(|conn| {
        conn
          .execute(
            "INSERT INTO upload (id, owner, owner_id, kind, rel_path, mime, name, size, sort, created_at)
             VALUES ('u1', 'book', ?1, 'cover', 'library/x/cover.jpg', 'image/jpeg', 'cover.jpg', 12, 0, 1)",
            [&book.id],
          )
          .map_err(|err| LibraryError::internal("insert cover", err))?;
        conn
          .execute(
            "INSERT INTO upload (id, owner, owner_id, kind, rel_path, mime, name, size, sort, created_at)
             VALUES ('u2', 'book_note', ?1, 'image', 'library/x/note.jpg', 'image/jpeg', 'note.jpg', 8, 0, 1)",
            [&note.id],
          )
          .map_err(|err| LibraryError::internal("insert note upload", err))?;
        Ok::<(), LibraryError>(())
      })
      .expect("uploads");

    delete_book(&open, &book.id).expect("delete book");
    assert!(matches!(get_note(&open, &note.id), Err(LibraryError::NoteNotFound)));
    assert!(matches!(list_notes(&open, &book.id), Err(LibraryError::NotFound)));
    open
      .with_conn(|conn| {
        let leftover: i64 = conn
          .query_row("SELECT COUNT(*) FROM upload", [], |row| row.get(0))
          .map_err(|err| LibraryError::internal("count uploads", err))?;
        assert_eq!(leftover, 0);
        Ok::<(), LibraryError>(())
      })
      .expect("uploads cleared");
  }

  fn vault_setup() -> (tempfile::TempDir, crate::db_vault::DbState) {
    let dir = tempfile::tempdir().expect("tempdir");
    let db = crate::db_vault::DbState::new(dir.path().to_path_buf());
    db.create("test-password-123", "test-password-123").expect("create db");
    (dir, db)
  }

  #[test]
  fn vault_create_list_update_delete_and_lock() {
    let (_dir, db) = vault_setup();
    let book = vault_create_book(&db, prepare_book_input(sample_book(" 私密笔记 ")).expect("input")).expect("create");
    assert_eq!(book.title, "私密笔记");

    let listed = vault_list_books(
      &db,
      &prepare_book_query(BookQuery { status: Some(STATUS_WANT.into()) }).expect("query"),
    )
    .expect("list");
    assert_eq!(listed.len(), 1);

    let mut patch = BookPatch::default();
    patch.status = Some(STATUS_READING.into());
    patch.progress = Some(0.4);
    let updated = vault_update_book(&db, &book.id, prepare_book_patch(patch).expect("patch")).expect("update");
    assert_eq!(updated.status, STATUS_READING);
    assert_eq!(updated.progress, 0.4);

    let note = vault_create_note(
      &db,
      prepare_note_input(BookNoteInput {
        book_id: book.id.clone(),
        kind: KIND_EXCERPT.into(),
        body: "加密摘录".into(),
        ..BookNoteInput::default()
      })
      .expect("note"),
    )
    .expect("create note");
    assert_eq!(vault_list_notes(&db, &book.id).expect("notes").len(), 1);
    assert_eq!(vault_get_note(&db, &note.id).expect("get note").body, "加密摘录");

    db.with_conn(|conn| {
      conn
        .execute(
          "INSERT INTO upload (id, owner, owner_id, kind, rel_path, mime, name, size, sort, created_at)
           VALUES ('vu1', 'book', ?1, 'cover', 'vault-library/x/cover.jpg', 'image/jpeg', 'cover.jpg', 12, 0, 1)",
          [&book.id],
        )
        .map_err(|err| LibraryError::internal("insert vault cover", err))?;
      conn
        .execute(
          "INSERT INTO upload (id, owner, owner_id, kind, rel_path, mime, name, size, sort, created_at)
           VALUES ('vu2', 'book_note', ?1, 'image', 'vault-library/x/note.jpg', 'image/jpeg', 'note.jpg', 8, 0, 1)",
          [&note.id],
        )
        .map_err(|err| LibraryError::internal("insert vault note upload", err))?;
      Ok::<(), LibraryError>(())
    })
    .expect("uploads");

    vault_delete_book(&db, &book.id).expect("delete");
    assert!(matches!(vault_get_book(&db, &book.id), Err(LibraryError::NotFound)));
    assert!(matches!(vault_get_note(&db, &note.id), Err(LibraryError::NoteNotFound)));
    db.with_conn(|conn| {
      let leftover: i64 = conn
        .query_row("SELECT COUNT(*) FROM upload WHERE owner IN ('book', 'book_note')", [], |row| {
          row.get(0)
        })
        .map_err(|err| LibraryError::internal("count vault uploads", err))?;
      assert_eq!(leftover, 0);
      Ok::<(), LibraryError>(())
    })
    .expect("uploads cleared");

    db.lock().expect("lock");
    assert!(matches!(
      vault_list_books(&db, &BookQuery::default()),
      Err(LibraryError::Locked)
    ));
    assert!(matches!(vault_get_book(&db, "missing"), Err(LibraryError::Locked)));
    assert!(matches!(
      vault_create_book(&db, prepare_book_input(sample_book("锁定后")).expect("input")),
      Err(LibraryError::Locked)
    ));
  }
}
