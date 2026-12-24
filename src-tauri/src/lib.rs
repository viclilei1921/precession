mod db;
mod log;
mod plan;
mod sys;
mod utils;
mod window;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(log::plugin())
    .plugin(tauri_plugin_store::Builder::default().build())
    .setup(|app| {
      log::install_panic_hook();
      log::record_start();

      let dir = app.path().app_data_dir()?;
      app.manage(db::app_state(dir));
      window::create_main(app)?;
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      db::commands::db_status,
      db::commands::db_create,
      db::commands::db_unlock,
      db::commands::db_lock,
      sys::commands::sys_platform,
      sys::commands::sys_os,
      sys::commands::sys_cpu,
      sys::commands::sys_memory,
      sys::commands::sys_disks,
      sys::commands::sys_networks,
      sys::commands::sys_gpus,
      sys::commands::sys_temperatures,
      sys::commands::sys_product,
      plan::commands::plan_list,
      plan::commands::plan_get,
      plan::commands::plan_create,
      plan::commands::plan_update,
      plan::commands::plan_complete,
      plan::commands::plan_delete,
      plan::commands::plan_group_list,
      plan::commands::plan_group_create,
      plan::commands::plan_group_update,
      plan::commands::plan_group_delete,
      plan::commands::plan_comment_create,
      plan::commands::plan_comment_update,
      plan::commands::plan_comment_delete
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
