//! 把加密库里残留的书籍、书摘和书籍文件搬进明文库。搬完从加密库删掉。

use std::fs;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use super::OpenDb;
use crate::db::error::DbError;
use crate::db::state::DbState;

struct BookRow {
  id: String,
  title: String,
  author: String,
  cover_path: String,
  status: String,
  progress: f64,
  rating: Option<i64>,
  started_at: Option<i64>,
  finished_at: Option<i64>,
  created_at: i64,
  updated_at: i64,
  deleted_at: Option<i64>,
}

struct NoteRow {
  id: String,
  book_id: String,
  kind: String,
  occurred_at: i64,
  title: String,
  body: String,
  chapter: String,
  location: String,
  locked: i64,
  highlight: i64,
  created_at: i64,
  updated_at: i64,
  deleted_at: Option<i64>,
}

struct FileRow {
  id: String,
  owner: String,
  owner_id: String,
  kind: String,
  rel_path: String,
  mime: String,
  name: String,
  size: i64,
  sort: i64,
  locked: i64,
  encrypted: i64,
  created_at: i64,
}

impl OpenDb {
  /// 加密库刚解锁时调用。没有书籍表或已经搬空时直接返回。
  pub fn absorb_library(&self, vault: &DbState) -> Result<(), DbError> {
    let marker = vault.dir.join("library.import");
    let mode = fs::read_to_string(&marker).ok().map(|text| text.trim().to_string());
    if mode.as_deref() == Some("drop") {
      vault.with_conn(delete_library)?;
      let _ = fs::remove_file(&marker);
      return Ok(());
    }
    if mode.as_deref() == Some("replace") {
      self.clear_plain()?;
    }
    let dumped = vault.with_conn(|conn| dump(conn))?;
    let Some((books, notes, files)) = dumped else {
      let _ = fs::remove_file(&marker);
      return Ok(());
    };
    if books.is_empty() && notes.is_empty() && files.is_empty() {
      let _ = fs::remove_file(&marker);
      return Ok(());
    }
    let vault_root = vault.dir.parent().map(Path::to_path_buf).unwrap_or_else(|| vault.dir.clone());
    let mut moved_files = Vec::new();
    for file in &files {
      let next = library_rel(&file.rel_path);
      let from = vault_root.join(&file.rel_path);
      let to = self.root.join(&next);
      if from.is_file() {
        if let Some(parent) = to.parent() {
          fs::create_dir_all(parent).map_err(|_| DbError::Io)?;
        }
        fs::copy(&from, &to).map_err(|_| DbError::Io)?;
      }
      moved_files.push((file, next));
    }
    self.with_conn(|conn| insert_all(conn, &books, &notes, &moved_files))?;
    vault.with_conn(|conn| delete_library(conn))?;
    for file in &files {
      let from = vault_root.join(&file.rel_path);
      if from.is_file() {
        let _ = fs::remove_file(from);
      }
    }
    tauri_plugin_log::log::info!("library moved into open db: {} books", books.len());
    let _ = fs::remove_file(&marker);
    Ok(())
  }

  fn clear_plain(&self) -> Result<(), DbError> {
    self.with_conn(|conn| {
      delete_library(conn)?;
      Ok::<(), DbError>(())
    })?;
    let library = self.root.join("library");
    if library.exists() {
      fs::remove_dir_all(&library).map_err(|_| DbError::Io)?;
    }
    fs::create_dir_all(&library).map_err(|_| DbError::Io)?;
    Ok(())
  }
}

fn library_rel(rel: &str) -> String {
  let rest = rel.strip_prefix("upload/").unwrap_or(rel);
  if rest.starts_with("library/") {
    rest.to_string()
  } else {
    format!("library/{rest}")
  }
}

fn table_exists(conn: &Connection, name: &str) -> Result<bool, DbError> {
  let found: Option<String> = conn
    .query_row(
      "SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?1",
      [name],
      |row| row.get(0),
    )
    .optional()
    .map_err(|_| DbError::Internal)?;
  Ok(found.is_some())
}

fn dump(conn: &Connection) -> Result<Option<(Vec<BookRow>, Vec<NoteRow>, Vec<FileRow>)>, DbError> {
  if !table_exists(conn, "book")? {
    return Ok(None);
  }
  let mut books = Vec::new();
  let mut stmt = conn
    .prepare(
      "SELECT id, title, author, cover_path, status, progress, rating, started_at, finished_at, created_at, updated_at, deleted_at FROM book",
    )
    .map_err(|_| DbError::Internal)?;
  let rows = stmt
    .query_map([], |row| {
      Ok(BookRow {
        id: row.get(0)?,
        title: row.get(1)?,
        author: row.get(2)?,
        cover_path: row.get(3)?,
        status: row.get(4)?,
        progress: row.get(5)?,
        rating: row.get(6)?,
        started_at: row.get(7)?,
        finished_at: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
        deleted_at: row.get(11)?,
      })
    })
    .map_err(|_| DbError::Internal)?;
  for row in rows {
    books.push(row.map_err(|_| DbError::Internal)?);
  }

  let mut notes = Vec::new();
  if table_exists(conn, "book_note")? {
    let mut stmt = conn
      .prepare(
        "SELECT id, book_id, kind, occurred_at, title, body, chapter, location, locked, highlight, created_at, updated_at, deleted_at FROM book_note",
      )
      .map_err(|_| DbError::Internal)?;
    let rows = stmt
      .query_map([], |row| {
        Ok(NoteRow {
          id: row.get(0)?,
          book_id: row.get(1)?,
          kind: row.get(2)?,
          occurred_at: row.get(3)?,
          title: row.get(4)?,
          body: row.get(5)?,
          chapter: row.get(6)?,
          location: row.get(7)?,
          locked: row.get(8)?,
          highlight: row.get(9)?,
          created_at: row.get(10)?,
          updated_at: row.get(11)?,
          deleted_at: row.get(12)?,
        })
      })
      .map_err(|_| DbError::Internal)?;
    for row in rows {
      notes.push(row.map_err(|_| DbError::Internal)?);
    }
  }

  let mut files = Vec::new();
  if table_exists(conn, "upload")? {
    let mut stmt = conn
      .prepare(
        "SELECT id, owner, owner_id, kind, rel_path, mime, name, size, sort, locked, encrypted, created_at
         FROM upload WHERE owner IN ('book', 'book_note')",
      )
      .map_err(|_| DbError::Internal)?;
    let rows = stmt
      .query_map([], |row| {
        Ok(FileRow {
          id: row.get(0)?,
          owner: row.get(1)?,
          owner_id: row.get(2)?,
          kind: row.get(3)?,
          rel_path: row.get(4)?,
          mime: row.get(5)?,
          name: row.get(6)?,
          size: row.get(7)?,
          sort: row.get(8)?,
          locked: row.get(9)?,
          encrypted: row.get(10)?,
          created_at: row.get(11)?,
        })
      })
      .map_err(|_| DbError::Internal)?;
    for row in rows {
      files.push(row.map_err(|_| DbError::Internal)?);
    }
  }
  Ok(Some((books, notes, files)))
}

fn insert_all(
  conn: &Connection,
  books: &[BookRow],
  notes: &[NoteRow],
  files: &[(&FileRow, String)],
) -> Result<(), DbError> {
  for book in books {
    conn
      .execute(
        "INSERT OR REPLACE INTO book (
           id, title, author, cover_path, status, progress, rating, started_at, finished_at, created_at, updated_at, deleted_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
          book.id,
          book.title,
          book.author,
          book.cover_path,
          book.status,
          book.progress,
          book.rating,
          book.started_at,
          book.finished_at,
          book.created_at,
          book.updated_at,
          book.deleted_at
        ],
      )
      .map_err(|_| DbError::Internal)?;
  }
  for note in notes {
    conn
      .execute(
        "INSERT OR REPLACE INTO book_note (
           id, book_id, kind, occurred_at, title, body, chapter, location, locked, highlight, created_at, updated_at, deleted_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
          note.id,
          note.book_id,
          note.kind,
          note.occurred_at,
          note.title,
          note.body,
          note.chapter,
          note.location,
          note.locked,
          note.highlight,
          note.created_at,
          note.updated_at,
          note.deleted_at
        ],
      )
      .map_err(|_| DbError::Internal)?;
  }
  for (file, rel) in files {
    conn
      .execute(
        "INSERT OR REPLACE INTO upload (
           id, owner, owner_id, kind, rel_path, mime, name, size, sort, locked, encrypted, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
          file.id,
          file.owner,
          file.owner_id,
          file.kind,
          rel,
          file.mime,
          file.name,
          file.size,
          file.sort,
          file.locked,
          file.encrypted,
          file.created_at
        ],
      )
      .map_err(|_| DbError::Internal)?;
  }
  Ok(())
}

fn delete_library(conn: &Connection) -> Result<(), DbError> {
  if table_exists(conn, "upload")? {
    conn
      .execute("DELETE FROM upload WHERE owner IN ('book', 'book_note')", [])
      .map_err(|_| DbError::Internal)?;
  }
  if table_exists(conn, "book_note")? {
    conn.execute("DELETE FROM book_note", []).map_err(|_| DbError::Internal)?;
  }
  if table_exists(conn, "book")? {
    conn.execute("DELETE FROM book", []).map_err(|_| DbError::Internal)?;
  }
  Ok(())
}
