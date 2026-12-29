use tauri::State;
use tauri::async_runtime::spawn_blocking;

use super::dto::{Book, BookInput, BookNote, BookNoteInput, BookNotePatch, BookPatch, BookQuery};
use super::error::LibraryError;
use super::service;
use crate::db_open::OpenState;
use crate::db_vault::DbState;

/// 列出未删除的书籍。列表带附件。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `query` - 筛选条件。空则列出全部
///
/// # Returns
///
/// * `Ok(Vec<Book>)` - 书籍列表
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_list(state: State<'_, OpenState>, query: Option<BookQuery>) -> Result<Vec<Book>, LibraryError> {
  let open = state.inner().clone();
  let query = query.unwrap_or_default();
  spawn_blocking(move || {
    let query = service::prepare_book_query(query)?;
    service::list_books(&open, &query)
  })
  .await
  .map_err(|err| LibraryError::internal("book list task", err))?
}

/// 读取一条书籍，带附件。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `id` - 书籍 id
///
/// # Returns
///
/// * `Ok(Book)` - 书籍详情
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_get(state: State<'_, OpenState>, id: String) -> Result<Book, LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || service::get_book(&open, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("book get task", err))?
}

/// 新建书籍。书名去掉首尾空白后不能为空。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `input` - 书籍内容
///
/// # Returns
///
/// * `Ok(Book)` - 新建后的书籍
/// * `Err(LibraryError)` - 创建失败
///
/// # Errors
///
/// * [`LibraryError::TitleEmpty`] - 标题为空
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::ProgressInvalid`] - 进度不正确
/// * [`LibraryError::FieldInvalid`] - 页码或评分不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_create(state: State<'_, OpenState>, input: BookInput) -> Result<Book, LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_book_input(input)?;
    service::create_book(&open, input)
  })
  .await
  .map_err(|err| LibraryError::internal("book create task", err))?
}

/// 更新书籍。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `id` - 书籍 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(Book)` - 更新后的书籍
/// * `Err(LibraryError)` - 更新失败
///
/// # Errors
///
/// * [`LibraryError::TitleEmpty`] - 标题为空
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::ProgressInvalid`] - 进度不正确
/// * [`LibraryError::FieldInvalid`] - 页码或评分不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_update(state: State<'_, OpenState>, id: String, patch: BookPatch) -> Result<Book, LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_book_patch(patch)?;
    service::update_book(&open, id.as_str(), patch)
  })
  .await
  .map_err(|err| LibraryError::internal("book update task", err))?
}

/// 软删书籍，并清掉该书的书摘和附件元数据。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `id` - 书籍 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(LibraryError)` - 删除失败
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_delete(state: State<'_, OpenState>, id: String) -> Result<(), LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || service::delete_book(&open, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("book delete task", err))?
}

/// 列出一本书上未删除的书摘和笔记。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `book_id` - 书籍 id
///
/// # Returns
///
/// * `Ok(Vec<BookNote>)` - 笔记列表
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_note_list(state: State<'_, OpenState>, book_id: String) -> Result<Vec<BookNote>, LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || service::list_notes(&open, book_id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("book note list task", err))?
}

/// 读取一条书摘或笔记。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `id` - 笔记 id
///
/// # Returns
///
/// * `Ok(BookNote)` - 笔记详情
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_note_get(state: State<'_, OpenState>, id: String) -> Result<BookNote, LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || service::get_note(&open, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("book note get task", err))?
}

/// 新建书摘或笔记。所属书籍必须仍存在。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `input` - 笔记内容
///
/// # Returns
///
/// * `Ok(BookNote)` - 新建后的笔记
/// * `Err(LibraryError)` - 创建失败
///
/// # Errors
///
/// * [`LibraryError::KindInvalid`] - 类型不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_note_create(state: State<'_, OpenState>, input: BookNoteInput) -> Result<BookNote, LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_note_input(input)?;
    service::create_note(&open, input)
  })
  .await
  .map_err(|err| LibraryError::internal("book note create task", err))?
}

/// 更新书摘或笔记。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `id` - 笔记 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(BookNote)` - 更新后的笔记
/// * `Err(LibraryError)` - 更新失败
///
/// # Errors
///
/// * [`LibraryError::KindInvalid`] - 类型不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_note_update(
  state: State<'_, OpenState>,
  id: String,
  patch: BookNotePatch,
) -> Result<BookNote, LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_note_patch(patch)?;
    service::update_note(&open, id.as_str(), patch)
  })
  .await
  .map_err(|err| LibraryError::internal("book note update task", err))?
}

/// 软删书摘或笔记，并清掉附件元数据。
///
/// # Arguments
///
/// * `state` - 明文库句柄
/// * `id` - 笔记 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(LibraryError)` - 删除失败
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn book_note_delete(state: State<'_, OpenState>, id: String) -> Result<(), LibraryError> {
  let open = state.inner().clone();
  spawn_blocking(move || service::delete_note(&open, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("book note delete task", err))?
}

/// 列出加密库中未删除的书籍。列表带附件。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `query` - 筛选条件。空则列出全部
///
/// # Returns
///
/// * `Ok(Vec<Book>)` - 书籍列表
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_list(state: State<'_, DbState>, query: Option<BookQuery>) -> Result<Vec<Book>, LibraryError> {
  let db = state.inner().clone();
  let query = query.unwrap_or_default();
  spawn_blocking(move || {
    let query = service::prepare_book_query(query)?;
    service::vault_list_books(&db, &query)
  })
  .await
  .map_err(|err| LibraryError::internal("vault book list task", err))?
}

/// 读取加密库中的一条书籍，带附件。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `id` - 书籍 id
///
/// # Returns
///
/// * `Ok(Book)` - 书籍详情
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_get(state: State<'_, DbState>, id: String) -> Result<Book, LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::vault_get_book(&db, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("vault book get task", err))?
}

/// 在加密库新建书籍。书名去掉首尾空白后不能为空。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `input` - 书籍内容
///
/// # Returns
///
/// * `Ok(Book)` - 新建后的书籍
/// * `Err(LibraryError)` - 创建失败
///
/// # Errors
///
/// * [`LibraryError::TitleEmpty`] - 标题为空
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::ProgressInvalid`] - 进度不正确
/// * [`LibraryError::FieldInvalid`] - 页码或评分不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_create(state: State<'_, DbState>, input: BookInput) -> Result<Book, LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_book_input(input)?;
    service::vault_create_book(&db, input)
  })
  .await
  .map_err(|err| LibraryError::internal("vault book create task", err))?
}

/// 更新加密库中的书籍。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `id` - 书籍 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(Book)` - 更新后的书籍
/// * `Err(LibraryError)` - 更新失败
///
/// # Errors
///
/// * [`LibraryError::TitleEmpty`] - 标题为空
/// * [`LibraryError::StatusInvalid`] - 状态不正确
/// * [`LibraryError::ProgressInvalid`] - 进度不正确
/// * [`LibraryError::FieldInvalid`] - 页码或评分不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_update(state: State<'_, DbState>, id: String, patch: BookPatch) -> Result<Book, LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_book_patch(patch)?;
    service::vault_update_book(&db, id.as_str(), patch)
  })
  .await
  .map_err(|err| LibraryError::internal("vault book update task", err))?
}

/// 软删加密库中的书籍，并清掉该书的书摘和附件元数据。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `id` - 书籍 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(LibraryError)` - 删除失败
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_delete(state: State<'_, DbState>, id: String) -> Result<(), LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::vault_delete_book(&db, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("vault book delete task", err))?
}

/// 列出加密库中一本书上未删除的书摘和笔记。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `book_id` - 书籍 id
///
/// # Returns
///
/// * `Ok(Vec<BookNote>)` - 笔记列表
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_note_list(state: State<'_, DbState>, book_id: String) -> Result<Vec<BookNote>, LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::vault_list_notes(&db, book_id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("vault book note list task", err))?
}

/// 读取加密库中的一条书摘或笔记。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `id` - 笔记 id
///
/// # Returns
///
/// * `Ok(BookNote)` - 笔记详情
/// * `Err(LibraryError)` - 读取失败
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_note_get(state: State<'_, DbState>, id: String) -> Result<BookNote, LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::vault_get_note(&db, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("vault book note get task", err))?
}

/// 在加密库新建书摘或笔记。所属书籍必须仍存在。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `input` - 笔记内容
///
/// # Returns
///
/// * `Ok(BookNote)` - 新建后的笔记
/// * `Err(LibraryError)` - 创建失败
///
/// # Errors
///
/// * [`LibraryError::KindInvalid`] - 类型不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::NotFound`] - 书籍不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_note_create(state: State<'_, DbState>, input: BookNoteInput) -> Result<BookNote, LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let input = service::prepare_note_input(input)?;
    service::vault_create_note(&db, input)
  })
  .await
  .map_err(|err| LibraryError::internal("vault book note create task", err))?
}

/// 更新加密库中的书摘或笔记。没传的字段保持原值。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `id` - 笔记 id
/// * `patch` - 要改的字段
///
/// # Returns
///
/// * `Ok(BookNote)` - 更新后的笔记
/// * `Err(LibraryError)` - 更新失败
///
/// # Errors
///
/// * [`LibraryError::KindInvalid`] - 类型不正确
/// * [`LibraryError::ExtraInvalid`] - 扩展字段不是 JSON 对象
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_note_update(
  state: State<'_, DbState>,
  id: String,
  patch: BookNotePatch,
) -> Result<BookNote, LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || {
    let patch = service::prepare_note_patch(patch)?;
    service::vault_update_note(&db, id.as_str(), patch)
  })
  .await
  .map_err(|err| LibraryError::internal("vault book note update task", err))?
}

/// 软删加密库中的书摘或笔记，并清掉附件元数据。
///
/// # Arguments
///
/// * `state` - 加密库句柄
/// * `id` - 笔记 id
///
/// # Returns
///
/// * `Ok(())` - 删除成功
/// * `Err(LibraryError)` - 删除失败
///
/// # Errors
///
/// * [`LibraryError::NoteNotFound`] - 笔记不存在
/// * [`LibraryError::Locked`] - 数据库未解锁
/// * [`LibraryError::Internal`] - 内部错误
#[tauri::command]
pub async fn vault_book_note_delete(state: State<'_, DbState>, id: String) -> Result<(), LibraryError> {
  let db = state.inner().clone();
  spawn_blocking(move || service::vault_delete_note(&db, id.as_str()))
    .await
    .map_err(|err| LibraryError::internal("vault book note delete task", err))?
}
