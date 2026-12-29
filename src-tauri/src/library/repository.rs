//! 书库相关表的读写。
//!
//! 约定：`id` 为 UUID 文本；时间字段为 Unix 毫秒；布尔值用 INTEGER 存 `0` / `1`；
//! `deleted_at` 为空表示仍有效，有值表示已软删。书籍、书摘走软删。
//! 附件在书籍或书摘软删时由这里清掉。
//!
//! 书库域：
//! - `book`：书籍
//! - `book_note`：书摘和笔记
//! - `upload`：附件元数据。这里只读、只删，不写入。

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use super::constants::{OWNER_BOOK, OWNER_NOTE};
use super::dto::{Book, BookInput, BookNote, BookNoteInput, BookNotePatch, BookPatch, BookQuery, BookUpload};
use super::error::LibraryError;
use crate::utils::{new_id, now_unix_ms};

/// 把布尔值收成 SQLite 用的 0/1。
fn flag(value: bool) -> i64 {
  i64::from(value)
}

/// 把扩展字段收成库里的 JSON 文本。空值存空。
fn extra_text(extra: &Option<Value>) -> Result<Option<String>, LibraryError> {
  match extra {
    None => Ok(None),
    Some(Value::Null) => Ok(None),
    Some(value @ Value::Object(_)) => {
      serde_json::to_string(value).map(Some).map_err(|_| LibraryError::ExtraInvalid.note())
    }
    Some(_) => Err(LibraryError::ExtraInvalid.note()),
  }
}

/// 把 SQLite 查出的一行转成书籍。附件随后再填。
fn map_book(row: &rusqlite::Row<'_>) -> rusqlite::Result<Book> {
  let extra_raw: Option<String> = row.get(14)?;
  Ok(Book {
    id: row.get(0)?,
    title: row.get(1)?,
    subtitle: row.get(2)?,
    author: row.get(3)?,
    publisher: row.get(4)?,
    isbn: row.get(5)?,
    status: row.get(6)?,
    progress: row.get(7)?,
    current_page: row.get(8)?,
    total_pages: row.get(9)?,
    rating: row.get(10)?,
    started_at: row.get(11)?,
    finished_at: row.get(12)?,
    sort: row.get(13)?,
    extra: extra_raw.and_then(|text| serde_json::from_str(&text).ok()),
    uploads: Vec::new(),
    created_at: row.get(15)?,
    updated_at: row.get(16)?,
  })
}

/// 把 SQLite 查出的一行转成书摘。附件随后再填。
fn map_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<BookNote> {
  let extra_raw: Option<String> = row.get(9)?;
  Ok(BookNote {
    id: row.get(0)?,
    book_id: row.get(1)?,
    kind: row.get(2)?,
    occurred_at: row.get(3)?,
    title: row.get(4)?,
    body: row.get(5)?,
    chapter: row.get(6)?,
    location: row.get(7)?,
    highlight: row.get::<_, i64>(8)? != 0,
    extra: extra_raw.and_then(|text| serde_json::from_str(&text).ok()),
    uploads: Vec::new(),
    created_at: row.get(10)?,
    updated_at: row.get(11)?,
  })
}

const BOOK_COLUMNS: &str = "id, title, subtitle, author, publisher, isbn, status, progress, current_page, total_pages, rating, started_at, finished_at, sort, extra, created_at, updated_at";
const NOTE_COLUMNS: &str =
  "id, book_id, kind, occurred_at, title, body, chapter, location, highlight, extra, created_at, updated_at";

/// 未删除的书籍是否存在。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 书籍 id
///
/// # Errors
///
/// * `LibraryError::Internal` - 内部错误
pub(super) fn book_exists(conn: &Connection, id: &str) -> Result<bool, LibraryError> {
  let found: Option<i64> = conn
    .query_row("SELECT 1 FROM book WHERE id = ?1 AND deleted_at IS NULL", [id], |row| {
      row.get(0)
    })
    .optional()
    .map_err(|err| LibraryError::internal("book exists", err))?;
  Ok(found.is_some())
}

/// 列出未删除的书籍。列表带附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `query` - 筛选条件
///
/// # Errors
///
/// * `LibraryError::Internal` - 内部错误
pub(super) fn list_books(conn: &Connection, query: &BookQuery) -> Result<Vec<Book>, LibraryError> {
  let sql = format!(
    "SELECT {BOOK_COLUMNS} FROM book
     WHERE deleted_at IS NULL
       AND (?1 IS NULL OR status = ?1)
     ORDER BY sort, updated_at DESC, created_at DESC"
  );
  let mut stmt = conn.prepare(&sql).map_err(|err| LibraryError::internal("book list", err))?;
  let rows = stmt
    .query_map(params![query.status.as_deref()], map_book)
    .map_err(|err| LibraryError::internal("book list", err))?;
  let mut items = rows.collect::<Result<Vec<_>, _>>().map_err(|err| LibraryError::internal("book list", err))?;
  for item in &mut items {
    item.uploads = list_uploads(conn, OWNER_BOOK, &item.id)?;
  }
  Ok(items)
}

/// 读取一条未删除的书籍，带附件。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 书籍 id
///
/// # Errors
///
/// * `LibraryError::NotFound` - 书籍不存在
/// * `LibraryError::Internal` - 内部错误
pub(super) fn get_book(conn: &Connection, id: &str) -> Result<Book, LibraryError> {
  let sql = format!("SELECT {BOOK_COLUMNS} FROM book WHERE id = ?1 AND deleted_at IS NULL");
  let mut book = conn
    .query_row(&sql, [id], map_book)
    .optional()
    .map_err(|err| LibraryError::internal("book get", err))?
    .ok_or_else(|| LibraryError::NotFound.note())?;
  book.uploads = list_uploads(conn, OWNER_BOOK, id)?;
  Ok(book)
}

/// 新建书籍。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `input` - 已整理过的书籍内容
///
/// # Errors
///
/// * `LibraryError::ExtraInvalid` - 扩展字段不正确
/// * `LibraryError::Internal` - 内部错误
pub(super) fn create_book(conn: &Connection, input: &BookInput) -> Result<Book, LibraryError> {
  let id = new_id();
  let now = now_unix_ms();
  let extra = extra_text(&input.extra)?;
  let status = input.status.as_deref().unwrap_or("want");
  let progress = input.progress.unwrap_or(0.0);
  let sort = input.sort.unwrap_or(0);
  conn
    .execute(
      "INSERT INTO book
         (id, title, subtitle, author, publisher, isbn, status, progress, current_page, total_pages,
          rating, started_at, finished_at, sort, extra, created_at, updated_at)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?16)",
      params![
        id,
        input.title,
        input.subtitle,
        input.author,
        input.publisher,
        input.isbn,
        status,
        progress,
        input.current_page,
        input.total_pages,
        input.rating,
        input.started_at,
        input.finished_at,
        sort,
        extra,
        now
      ],
    )
    .map_err(|err| LibraryError::internal("book create", err))?;
  get_book(conn, &id)
}

/// 按补丁更新书籍。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 书籍 id
/// * `patch` - 书籍补丁
///
/// # Errors
///
/// * `LibraryError::NotFound` - 书籍不存在
/// * `LibraryError::ExtraInvalid` - 扩展字段不正确
/// * `LibraryError::Internal` - 内部错误
pub(super) fn update_book(conn: &Connection, id: &str, patch: &BookPatch) -> Result<Book, LibraryError> {
  let current = get_book(conn, id)?;
  let now = now_unix_ms();
  let title = patch.title.clone().unwrap_or(current.title);
  let subtitle = patch.subtitle.clone().unwrap_or(current.subtitle);
  let author = patch.author.clone().unwrap_or(current.author);
  let publisher = patch.publisher.clone().unwrap_or(current.publisher);
  let isbn = patch.isbn.clone().unwrap_or(current.isbn);
  let status = patch.status.clone().unwrap_or(current.status);
  let progress = patch.progress.unwrap_or(current.progress);
  let current_page = if patch.clear_current_page { None } else { patch.current_page.or(current.current_page) };
  let total_pages = if patch.clear_total_pages { None } else { patch.total_pages.or(current.total_pages) };
  let rating = if patch.clear_rating { None } else { patch.rating.or(current.rating) };
  let started_at = if patch.clear_started_at { None } else { patch.started_at.or(current.started_at) };
  let finished_at = if patch.clear_finished_at { None } else { patch.finished_at.or(current.finished_at) };
  let sort = patch.sort.unwrap_or(current.sort);
  let extra = if patch.clear_extra {
    None
  } else if patch.extra.is_some() {
    extra_text(&patch.extra)?
  } else {
    extra_text(&current.extra)?
  };

  let n = conn
    .execute(
      "UPDATE book SET title = ?1, subtitle = ?2, author = ?3, publisher = ?4, isbn = ?5, status = ?6,
         progress = ?7, current_page = ?8, total_pages = ?9, rating = ?10, started_at = ?11,
         finished_at = ?12, sort = ?13, extra = ?14, updated_at = ?15
       WHERE id = ?16 AND deleted_at IS NULL",
      params![
        title,
        subtitle,
        author,
        publisher,
        isbn,
        status,
        progress,
        current_page,
        total_pages,
        rating,
        started_at,
        finished_at,
        sort,
        extra,
        now,
        id
      ],
    )
    .map_err(|err| LibraryError::internal("book update", err))?;
  if n == 0 {
    return Err(LibraryError::NotFound.note());
  }
  get_book(conn, id)
}

/// 软删书籍，并清掉该书的书摘和附件元数据。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 书籍 id
///
/// # Errors
///
/// * `LibraryError::NotFound` - 书籍不存在
/// * `LibraryError::Internal` - 内部错误
pub(super) fn delete_book(conn: &Connection, id: &str) -> Result<(), LibraryError> {
  let now = now_unix_ms();
  let tx = conn.unchecked_transaction().map_err(|err| LibraryError::internal("book delete tx", err))?;
  let n = tx
    .execute(
      "UPDATE book SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
      params![now, id],
    )
    .map_err(|err| LibraryError::internal("book delete", err))?;
  if n == 0 {
    return Err(LibraryError::NotFound.note());
  }

  let note_ids = note_ids_for_book(&tx, id)?;
  tx.execute(
    "UPDATE book_note SET deleted_at = ?1, updated_at = ?1 WHERE book_id = ?2 AND deleted_at IS NULL",
    params![now, id],
  )
  .map_err(|err| LibraryError::internal("book notes delete", err))?;
  delete_uploads(&tx, OWNER_BOOK, id)?;
  for note_id in note_ids {
    delete_uploads(&tx, OWNER_NOTE, &note_id)?;
  }
  tx.commit().map_err(|err| LibraryError::internal("book delete commit", err))?;
  Ok(())
}

/// 列出一本书上未删除的书摘和笔记。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `book_id` - 书籍 id
///
/// # Errors
///
/// * `LibraryError::Internal` - 内部错误
pub(super) fn list_notes(conn: &Connection, book_id: &str) -> Result<Vec<BookNote>, LibraryError> {
  let sql = format!(
    "SELECT {NOTE_COLUMNS} FROM book_note
     WHERE book_id = ?1 AND deleted_at IS NULL
     ORDER BY occurred_at DESC, created_at DESC"
  );
  let mut stmt = conn.prepare(&sql).map_err(|err| LibraryError::internal("book note list", err))?;
  let rows = stmt.query_map([book_id], map_note).map_err(|err| LibraryError::internal("book note list", err))?;
  let mut items = rows.collect::<Result<Vec<_>, _>>().map_err(|err| LibraryError::internal("book note list", err))?;
  for item in &mut items {
    item.uploads = list_uploads(conn, OWNER_NOTE, &item.id)?;
  }
  Ok(items)
}

/// 读取一条未删除的书摘或笔记。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 笔记 id
///
/// # Errors
///
/// * `LibraryError::NoteNotFound` - 笔记不存在
/// * `LibraryError::Internal` - 内部错误
pub(super) fn get_note(conn: &Connection, id: &str) -> Result<BookNote, LibraryError> {
  let sql = format!("SELECT {NOTE_COLUMNS} FROM book_note WHERE id = ?1 AND deleted_at IS NULL");
  let mut note = conn
    .query_row(&sql, [id], map_note)
    .optional()
    .map_err(|err| LibraryError::internal("book note get", err))?
    .ok_or_else(|| LibraryError::NoteNotFound.note())?;
  note.uploads = list_uploads(conn, OWNER_NOTE, id)?;
  Ok(note)
}

/// 新建书摘或笔记。调用前须确认书籍仍存在。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `input` - 已整理过的笔记内容
///
/// # Errors
///
/// * `LibraryError::ExtraInvalid` - 扩展字段不正确
/// * `LibraryError::Internal` - 内部错误
pub(super) fn create_note(conn: &Connection, input: &BookNoteInput) -> Result<BookNote, LibraryError> {
  let id = new_id();
  let now = now_unix_ms();
  let occurred_at = input.occurred_at.unwrap_or(now);
  let extra = extra_text(&input.extra)?;
  conn
    .execute(
      "INSERT INTO book_note
         (id, book_id, kind, occurred_at, title, body, chapter, location, highlight, extra, created_at, updated_at)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
      params![
        id,
        input.book_id,
        input.kind,
        occurred_at,
        input.title,
        input.body,
        input.chapter,
        input.location,
        flag(input.highlight),
        extra,
        now
      ],
    )
    .map_err(|err| LibraryError::internal("book note create", err))?;
  get_note(conn, &id)
}

/// 按补丁更新书摘或笔记。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 笔记 id
/// * `patch` - 笔记补丁
///
/// # Errors
///
/// * `LibraryError::NoteNotFound` - 笔记不存在
/// * `LibraryError::ExtraInvalid` - 扩展字段不正确
/// * `LibraryError::Internal` - 内部错误
pub(super) fn update_note(conn: &Connection, id: &str, patch: &BookNotePatch) -> Result<BookNote, LibraryError> {
  let current = get_note(conn, id)?;
  let now = now_unix_ms();
  let kind = patch.kind.clone().unwrap_or(current.kind);
  let occurred_at = patch.occurred_at.unwrap_or(current.occurred_at);
  let title = patch.title.clone().unwrap_or(current.title);
  let body = patch.body.clone().unwrap_or(current.body);
  let chapter = patch.chapter.clone().unwrap_or(current.chapter);
  let location = patch.location.clone().unwrap_or(current.location);
  let highlight = patch.highlight.unwrap_or(current.highlight);
  let extra = if patch.clear_extra {
    None
  } else if patch.extra.is_some() {
    extra_text(&patch.extra)?
  } else {
    extra_text(&current.extra)?
  };

  let n = conn
    .execute(
      "UPDATE book_note SET kind = ?1, occurred_at = ?2, title = ?3, body = ?4, chapter = ?5,
         location = ?6, highlight = ?7, extra = ?8, updated_at = ?9
       WHERE id = ?10 AND deleted_at IS NULL",
      params![kind, occurred_at, title, body, chapter, location, flag(highlight), extra, now, id],
    )
    .map_err(|err| LibraryError::internal("book note update", err))?;
  if n == 0 {
    return Err(LibraryError::NoteNotFound.note());
  }
  get_note(conn, id)
}

/// 软删书摘或笔记，并清掉附件元数据。
///
/// # Arguments
///
/// * `conn` - 数据库连接
/// * `id` - 笔记 id
///
/// # Errors
///
/// * `LibraryError::NoteNotFound` - 笔记不存在
/// * `LibraryError::Internal` - 内部错误
pub(super) fn delete_note(conn: &Connection, id: &str) -> Result<(), LibraryError> {
  let now = now_unix_ms();
  let tx = conn.unchecked_transaction().map_err(|err| LibraryError::internal("book note delete tx", err))?;
  let n = tx
    .execute(
      "UPDATE book_note SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
      params![now, id],
    )
    .map_err(|err| LibraryError::internal("book note delete", err))?;
  if n == 0 {
    return Err(LibraryError::NoteNotFound.note());
  }
  delete_uploads(&tx, OWNER_NOTE, id)?;
  tx.commit().map_err(|err| LibraryError::internal("book note delete commit", err))?;
  Ok(())
}

/// 列出挂在某条记录上的附件。
fn list_uploads(conn: &Connection, owner: &str, owner_id: &str) -> Result<Vec<BookUpload>, LibraryError> {
  let mut stmt = conn
    .prepare(
      "SELECT id, kind, name, mime, size, sort FROM upload
       WHERE owner = ?1 AND owner_id = ?2
       ORDER BY sort, created_at",
    )
    .map_err(|err| LibraryError::internal("book upload list", err))?;
  let rows = stmt
    .query_map(params![owner, owner_id], |row| {
      Ok(BookUpload {
        id: row.get(0)?,
        kind: row.get(1)?,
        name: row.get(2)?,
        mime: row.get(3)?,
        size: row.get(4)?,
        sort: row.get(5)?,
      })
    })
    .map_err(|err| LibraryError::internal("book upload list", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| LibraryError::internal("book upload list", err))
}

/// 删掉挂在某条记录上的附件元数据。
fn delete_uploads(conn: &Connection, owner: &str, owner_id: &str) -> Result<(), LibraryError> {
  conn
    .execute(
      "DELETE FROM upload WHERE owner = ?1 AND owner_id = ?2",
      params![owner, owner_id],
    )
    .map_err(|err| LibraryError::internal("book upload delete", err))?;
  Ok(())
}

/// 列出一本书上尚未软删的笔记 id，供删除书籍时清附件。
fn note_ids_for_book(conn: &Connection, book_id: &str) -> Result<Vec<String>, LibraryError> {
  let mut stmt = conn
    .prepare("SELECT id FROM book_note WHERE book_id = ?1 AND deleted_at IS NULL")
    .map_err(|err| LibraryError::internal("book note ids", err))?;
  let rows = stmt.query_map([book_id], |row| row.get(0)).map_err(|err| LibraryError::internal("book note ids", err))?;
  rows.collect::<Result<Vec<_>, _>>().map_err(|err| LibraryError::internal("book note ids", err))
}
