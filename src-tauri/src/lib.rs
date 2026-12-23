mod db_spike;
pub mod widget_refresh;
mod https_spike;
mod sync_spike;
mod gcal_spike;

use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let pool = tauri::async_runtime::block_on(db_spike::init(app.handle()))?;
            app.manage(pool);
            app.manage(sync_spike::SyncState::new().map_err(std::io::Error::other)?);
            #[cfg(desktop)]
            app.manage(gcal_spike::GcalState::new().map_err(std::io::Error::other)?);
            // Lanzar spike HTTPS una sola vez al iniciar
            tauri::async_runtime::spawn(https_spike::run());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            sync_spike::sync_spike_save_config,
            sync_spike::sync_spike_login,
            sync_spike::sync_spike_push,
            sync_spike::sync_spike_pull,
            gcal_spike::gcal_save_config,
            gcal_spike::gcal_login,
            gcal_spike::gcal_list_full,
            gcal_spike::gcal_create_event,
            gcal_spike::gcal_sync_incremental
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
