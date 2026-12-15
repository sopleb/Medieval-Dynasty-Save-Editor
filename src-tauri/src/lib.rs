pub mod commands;
pub mod data;
pub mod discovery;
pub mod gvas;
pub mod model;
pub mod persist;
pub mod process;
pub mod relations;
pub mod selftest;
pub mod session;
pub mod tree;
pub mod watch;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Builder, Manager, Runtime};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    app_builder(Builder::default(), None)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// The app minus its runtime context. `app_data` overrides where backups go (tests use a temp dir).
pub fn app_builder<R: Runtime>(builder: Builder<R>, app_data: Option<PathBuf>) -> Builder<R> {
    let resolve_default = app_data.is_none();
    builder
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(commands::AppState {
            session: None,
            app_data: app_data.unwrap_or_default(),
        }))
        .setup(move |app| {
            if resolve_default {
                let dir = app.path().app_data_dir()?;
                let state = app.state::<Mutex<commands::AppState>>();
                state.lock().map_err(|_| "app state poisoned")?.app_data = dir;
            }
            watch::spawn(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_status,
            commands::item_catalog,
            commands::list_saves,
            commands::describe_save,
            commands::open_save,
            commands::get_view,
            commands::close_save,
            commands::reload_save,
            commands::set_player_name,
            commands::set_stat,
            commands::set_skill,
            commands::set_talent,
            commands::set_coins,
            commands::edit_item,
            commands::add_item,
            commands::repair_all,
            commands::clear_stolen,
            commands::remove_item,
            commands::relations,
            commands::set_affection,
            commands::set_mood,
            commands::set_reputation,
            commands::set_technology,
            commands::set_time,
            commands::set_setting,
            commands::tree_children,
            commands::tree_search,
            commands::set_value,
            commands::undo,
            commands::redo,
            commands::discard,
            commands::save,
            commands::list_backups,
            commands::restore_backup,
            commands::reveal_path,
        ])
}
