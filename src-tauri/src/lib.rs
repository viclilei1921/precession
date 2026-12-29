mod db_open;
mod db_vault;
mod growth;
mod journal;
mod library;
mod log;
mod plan;
mod setting;
mod sys;
mod utils;
mod window;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(log::plugin())
    .setup(|app| {
      log::install_panic_hook();
      log::record_start();

      let dir = app.path().app_data_dir()?;
      app.manage(db_open::app_state(dir.clone())?);
      app.manage(db_vault::app_state(dir));
      window::create_main(app)?;
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      db_vault::commands::db_status,
      db_vault::commands::db_create,
      db_vault::commands::db_unlock,
      db_vault::commands::db_lock,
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
      plan::commands::plan_comment_delete,
      journal::commands::journal_list,
      journal::commands::journal_get,
      journal::commands::journal_create,
      journal::commands::journal_update,
      journal::commands::journal_delete,
      journal::commands::journal_link_list,
      journal::commands::journal_link_create,
      journal::commands::journal_link_delete,
      growth::commands::growth_list,
      growth::commands::growth_get,
      growth::commands::growth_create,
      growth::commands::growth_update,
      growth::commands::growth_delete,
      growth::commands::growth_measure_list,
      growth::commands::growth_measure_get,
      growth::commands::growth_measure_create,
      growth::commands::growth_measure_update,
      growth::commands::growth_measure_delete,
      setting::commands::setting_load,
      setting::commands::setting_save,
      library::commands::book_list,
      library::commands::book_get,
      library::commands::book_create,
      library::commands::book_update,
      library::commands::book_delete,
      library::commands::book_note_list,
      library::commands::book_note_get,
      library::commands::book_note_create,
      library::commands::book_note_update,
      library::commands::book_note_delete,
      library::commands::vault_book_list,
      library::commands::vault_book_get,
      library::commands::vault_book_create,
      library::commands::vault_book_update,
      library::commands::vault_book_delete,
      library::commands::vault_book_note_list,
      library::commands::vault_book_note_get,
      library::commands::vault_book_note_create,
      library::commands::vault_book_note_update,
      library::commands::vault_book_note_delete
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
