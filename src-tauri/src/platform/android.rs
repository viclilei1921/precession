/// Android 平台的启动挂钩
///
/// 编译到 Android 时被选为 `Platform` 的实现，并挂上文件选择插件。
///
/// # 示例
/// 见 [`Platform`](super::Platform)
pub(crate) struct Android;

#[cfg(target_os = "android")]
impl super::Platform for Android {
  /// 挂上文件选择插件
  ///
  /// 文件选择给档案导入和添加书用。导出和桌面一样走保存对话框。
  ///
  /// # 参数
  /// - `builder`: 待挂插件的 Tauri 构建器
  ///
  /// # 返回值
  /// 挂上 `tauri_plugin_dialog` 后的构建器
  ///
  /// # Panics
  /// 不会主动 panic
  ///
  /// # 示例
  /// ```ignore
  /// let builder = Android::plugins(builder);
  /// ```
  fn plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.plugin(tauri_plugin_dialog::init())
  }
}

#[cfg(not(target_os = "android"))]
impl super::Platform for Android {}
