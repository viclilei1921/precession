use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

/// 日志插件。
///
/// 文件始终写在系统日志目录。调试构建再输出到 stderr，并送到界面控制台。
/// 其它库保持 `Warn`。本 crate 和界面（目标 `webview`）在调试时是 `Debug`，发布时是 `Info`。
pub(super) fn plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
  // 应用日志级别。调试时是 `Debug`，发布时是 `Info`。
  let app_level = if cfg!(debug_assertions) { log::LevelFilter::Debug } else { log::LevelFilter::Info };

  let mut builder = tauri_plugin_log::Builder::new()
    .clear_targets()
    .target(Target::new(TargetKind::LogDir { file_name: None }))
    .level(log::LevelFilter::Warn)
    .level_for("precession_lib", app_level)
    .level_for("webview", app_level)
    .timezone_strategy(TimezoneStrategy::UseLocal)
    .max_file_size(10_485_760)
    .rotation_strategy(RotationStrategy::KeepSome(5));

  // 调试构建再写到跑它的终端，并送到界面开发者工具。
  // 发布包不编译这两路，只留上面的日志文件。界面要 `attachConsole()` 才会显示。
  #[cfg(debug_assertions)]
  {
    builder = builder.target(Target::new(TargetKind::Stderr)).target(Target::new(TargetKind::Webview));
  }

  builder.build()
}

/// 把 panic 记进日志，再交给原来的 hook。
///
/// 要在日志插件装上之后调用。发布配置是 `panic = "abort"`，这里不另抓回溯。
pub(super) fn install_panic_hook() {
  // 先拿走默认处理并留着。不留的话，换上新 hook 之后终端里的 panic 输出就没了。
  let default_hook = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |info| {
    // 只记位置和消息。发布构建 panic 后进程直接中止，这里不抓调用栈。
    log::error!("{info}");
    default_hook(info);
  }));
}

/// 记一行启动日志。要在日志插件装上之后调用。
pub(super) fn record_start() {
  log::info!("precession {} 启动", env!("CARGO_PKG_VERSION"));
}
