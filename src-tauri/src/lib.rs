mod db;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_store::Builder::default().build())
    .setup(|app| {
      let dir = app.path().app_data_dir()?;
      app.manage(db::app_state(dir));
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      db::commands::db_status,
      db::commands::db_create,
      db::commands::db_unlock,
      db::commands::db_lock
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
