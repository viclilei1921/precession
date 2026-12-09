use std::path::Path;
#[cfg(target_os = "android")]
use std::path::PathBuf;

#[cfg(target_os = "android")]
use tauri::Manager;
use tauri::{AppHandle, State};

use super::dto::{ArchiveExport, ArchiveInfo};
use super::error::ArchiveError;
use super::service::{archive_info as read_info, export_archive, import_archive};
use crate::db::state::DbState;
use crate::open::OpenDb;
use crate::task::TaskQueue;
use crate::upload::media::MediaState;

/// 返回数据库路径和上传文件用量
///
/// # 参数
/// - `db`: 进程内数据库句柄
///
/// # 返回值
/// 成功时返回路径、文件个数和字节数
///
/// # 错误
/// 数据库未解锁时返回 `Locked`
///
/// # Panics
/// 不会主动 panic
///
/// # 示例
/// ```ignore
/// let info = archive_info(db)?;
/// ```
#[tauri::command]
pub fn archive_info(db: State<'_, DbState>) -> Result<ArchiveInfo, ArchiveError> {
  read_info(&db)
}

/// 把数据库和上传文件写到用户选择的位置
///
/// # 参数
/// - `db`: 进程内数据库句柄
/// - `queue`: 任务队列
/// - `path`: 保存路径
///
/// # 返回值
/// 成功时返回压缩包路径、文件个数和字节数
///
/// # 错误
/// `export_archive` 返回错误时原样传出该 `ArchiveError`
///
/// # Panics
/// 不会主动 panic
///
/// # 示例
/// ```ignore
/// let packed = archive_export(db, queue, path)?;
/// ```
#[tauri::command]
pub fn archive_export(
  app: AppHandle,
  db: State<'_, DbState>,
  open: State<'_, OpenDb>,
  queue: State<'_, TaskQueue>,
  path: String,
  scope: String,
) -> Result<ArchiveExport, ArchiveError> {
  if path.starts_with("content:") {
    return export_content(&app, &db, &open, &queue, &path, &scope);
  }
  export_archive(&db, Some(&open), &queue, Path::new(&path), &scope)
}

#[cfg(target_os = "android")]
fn export_content(
  app: &AppHandle,
  db: &DbState,
  open: &OpenDb,
  queue: &TaskQueue,
  uri: &str,
  scope: &str,
) -> Result<ArchiveExport, ArchiveError> {
  let dest = cache_dest(app, "precession-export.zip")?;
  let packed = export_archive(db, Some(open), queue, &dest, scope)?;
  write_content(uri, &dest)?;
  Ok(ArchiveExport { path: uri.to_string(), file_count: packed.file_count, bytes: packed.bytes })
}

#[cfg(not(target_os = "android"))]
fn export_content(
  _app: &AppHandle,
  _db: &DbState,
  _open: &OpenDb,
  _queue: &TaskQueue,
  _uri: &str,
  _scope: &str,
) -> Result<ArchiveExport, ArchiveError> {
  Err(ArchiveError::PathInvalid)
}

#[cfg(target_os = "android")]
fn write_content(uri: &str, file: &Path) -> Result<(), ArchiveError> {
  use jni::objects::{JObject, JValue};
  use jni::JavaVM;

  let bytes = std::fs::read(file).map_err(|_| ArchiveError::Io)?;
  let ctx = ndk_context::android_context();
  let vm = unsafe { JavaVM::from_raw(ctx.vm_handle().cast()) }.map_err(|_| ArchiveError::Io)?;
  let mut env = vm.attach_current_thread().map_err(|_| ArchiveError::Io)?;
  let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
  let result = (|| {
    let uri_text = env.new_string(uri).map_err(|_| ArchiveError::Io)?;
    let parsed = env
      .call_static_method(
        "android/net/Uri",
        "parse",
        "(Ljava/lang/String;)Landroid/net/Uri;",
        &[JValue::Object(&uri_text)],
      )
      .map_err(|_| ArchiveError::Io)?
      .l()
      .map_err(|_| ArchiveError::Io)?;
    let resolver = env
      .call_method(&activity, "getContentResolver", "()Landroid/content/ContentResolver;", &[])
      .map_err(|_| ArchiveError::Io)?
      .l()
      .map_err(|_| ArchiveError::Io)?;
    let stream = env
      .call_method(&resolver, "openOutputStream", "(Landroid/net/Uri;)Ljava/io/OutputStream;", &[JValue::Object(&parsed)])
      .map_err(|_| ArchiveError::Io)?
      .l()
      .map_err(|_| ArchiveError::Io)?;
    if stream.is_null() {
      return Err(ArchiveError::Io);
    }
    let array = env.byte_array_from_slice(&bytes).map_err(|_| ArchiveError::Io)?;
    env.call_method(&stream, "write", "([B)V", &[JValue::Object(&array)]).map_err(|_| ArchiveError::Io)?;
    env.call_method(&stream, "flush", "()V", &[]).map_err(|_| ArchiveError::Io)?;
    env.call_method(&stream, "close", "()V", &[]).map_err(|_| ArchiveError::Io)?;
    Ok(())
  })();
  std::mem::forget(activity);
  result
}

/// 把压缩包文件名拼到应用缓存目录
///
/// # 参数
/// - `app`: 用来取缓存目录
/// - `name`: 文件名
///
/// # 返回值
/// 缓存目录下的绝对路径
///
/// # 错误
/// 文件名含目录、缓存目录取不到或建不出来时返回 `PathInvalid` 或 `Io`
///
/// # Panics
/// 不会主动 panic
///
/// # 示例
/// ```ignore
/// let dest = cache_dest(&app, "precession.zip")?;
/// ```
#[cfg(target_os = "android")]
fn cache_dest(app: &AppHandle, name: &str) -> Result<PathBuf, ArchiveError> {
  if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
    return Err(ArchiveError::PathInvalid);
  }
  let cache = app.path().app_cache_dir().map_err(|_| ArchiveError::Io)?;
  std::fs::create_dir_all(&cache).map_err(|_| ArchiveError::Io)?;
  Ok(cache.join(name))
}

/// 用压缩包替换当前数据库和上传文件
///
/// 成功后清掉预览留下的文件密钥。会话已经释放，需要用这份档案的密码重新打开。
///
/// # 参数
/// - `db`: 进程内数据库句柄
/// - `queue`: 任务队列
/// - `media`: 播放地址和文件密钥
/// - `path`: 压缩包路径
///
/// # 返回值
/// 成功时不返回数据
///
/// # 错误
/// `import_archive` 返回错误时原样传出该 `ArchiveError`
///
/// # Panics
/// 不会主动 panic
///
/// # 示例
/// ```ignore
/// archive_import(db, queue, media, path)?;
/// ```
#[tauri::command]
pub fn archive_import(
  db: State<'_, DbState>,
  open: State<'_, OpenDb>,
  queue: State<'_, TaskQueue>,
  media: State<'_, MediaState>,
  path: String,
  scope: String,
) -> Result<(), ArchiveError> {
  import_archive(&db, &open, &queue, Path::new(&path), &scope)?;
  media.clear();
  Ok(())
}
