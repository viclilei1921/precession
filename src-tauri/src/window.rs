use tauri::{App, WebviewUrl, WebviewWindowBuilder};

/// 浅色页面底，对应 `--background` / `#F6F9FC`。启动时先铺上，主题读出后再由界面改。
const LIGHT_BACKGROUND: (f64, f64, f64) = (246.0 / 255.0, 249.0 / 255.0, 252.0 / 255.0);

/// 创建主窗口。配置文件里不再声明窗口，避免和这里建出两个。
pub fn create_main(app: &App) -> tauri::Result<()> {
  let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
    .title("precession")
    .inner_size(1200.0, 800.0)
    .min_inner_size(1100.0, 700.0);

  #[cfg(target_os = "macos")]
  let builder = builder
    .decorations(true)
    .title_bar_style(tauri::TitleBarStyle::Overlay)
    .hidden_title(true)
    .traffic_light_position(tauri::LogicalPosition::new(16.0, 18.0));

  #[cfg(target_os = "windows")]
  let builder = builder.decorations(false).shadow(true);

  let window = builder.build()?;

  #[cfg(target_os = "macos")]
  {
    set_macos_background(&window)?;
    // 窗口类已经注册后再改 zoom 动画，页面才能跟上尺寸变化。
    crate::zoom::install();
  }

  #[cfg(not(target_os = "macos"))]
  let _ = window;

  Ok(())
}

/// 把 NSWindow 底色设成浅色页面底。红绿灯一带是透明的，露出来的就是这块颜色。
#[cfg(target_os = "macos")]
fn set_macos_background(window: &tauri::WebviewWindow) -> tauri::Result<()> {
  use objc2_app_kit::{NSColor, NSWindow};

  let ns_window_ptr = window.ns_window()? as *mut NSWindow;
  let ns_window = unsafe { &*ns_window_ptr };
  let (red, green, blue) = LIGHT_BACKGROUND;
  let bg_color = NSColor::colorWithRed_green_blue_alpha(red, green, blue, 1.0);
  ns_window.setBackgroundColor(Some(&bg_color));
  Ok(())
}
