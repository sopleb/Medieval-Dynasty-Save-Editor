//! Tauri commands. Names, arguments and result shapes follow src/lib/api/types.ts.

use crate::discovery::{self, SaveSlot, SaveSource};
use crate::gvas::Seg;
use crate::model::ListKey;
use crate::persist::{self, BackupEntry, SaveResult};
use crate::process;
use crate::session::{SaveView, Session};
use crate::tree::{self, Hit, Node};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_opener::OpenerExt;

pub type Result<T> = std::result::Result<T, String>;

pub struct AppState {
    pub session: Option<Session>,
    pub app_data: PathBuf,
}

type St<'a> = State<'a, Mutex<AppState>>;

fn lock<'a>(st: &'a St<'_>) -> Result<MutexGuard<'a, AppState>> {
    st.lock()
        .map_err(|_| "Internal error: the editor state is unavailable. Restart Reeve.".to_string())
}

fn session(g: &mut AppState) -> Result<&mut Session> {
    g.session.as_mut().ok_or_else(|| "No save is open.".to_string())
}

/// Runs an edit on the open session and returns the fresh view.
fn edit(st: &St<'_>, f: impl FnOnce(&mut Session) -> Result<()>) -> Result<SaveView> {
    let mut g = lock(st)?;
    let s = session(&mut g)?;
    if s.disk_changed {
        return Err("The game saved this file while you had unsaved changes. Reload it before editing further.".into());
    }
    f(s)?;
    Ok(s.view())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub version: String,
    pub game_running: bool,
    pub backup_dir: String,
    pub save_dirs: Vec<String>,
}

#[tauri::command]
pub async fn app_status(state: St<'_>) -> Result<AppStatus> {
    let backup_dir = persist::backups_root(&lock(&state)?.app_data);
    Ok(AppStatus {
        version: env!("CARGO_PKG_VERSION").to_string(),
        game_running: process::game_running(),
        backup_dir: backup_dir.to_string_lossy().into_owned(),
        save_dirs: discovery::save_dirs()
            .into_iter()
            .map(|(_, d)| d.to_string_lossy().into_owned())
            .collect(),
    })
}

/// Every item the game defines, from the bundled item table.
#[tauri::command]
pub fn item_catalog() -> &'static [crate::data::CatalogItem] {
    &crate::data::catalog().items
}

#[tauri::command]
pub async fn list_saves() -> Result<Vec<SaveSlot>> {
    Ok(discovery::list_saves())
}

#[tauri::command]
pub async fn open_save(state: St<'_>, path: String) -> Result<SaveView> {
    let p = PathBuf::from(path.trim());
    if !p.is_file() {
        return Err(format!("{} is not a file.", p.display()));
    }
    let s = Session::open(&p)?;
    let v = s.view();
    lock(&state)?.session = Some(s);
    Ok(v)
}

#[tauri::command]
pub async fn get_view(state: St<'_>) -> Result<Option<SaveView>> {
    Ok(lock(&state)?.session.as_ref().map(Session::view))
}

#[tauri::command]
pub async fn close_save(state: St<'_>) -> Result<()> {
    lock(&state)?.session = None;
    Ok(())
}

#[tauri::command]
pub async fn reload_save(state: St<'_>) -> Result<SaveView> {
    let mut g = lock(&state)?;
    let path = session(&mut g)?.path.clone();
    let s = Session::open(&path)?;
    let v = s.view();
    g.session = Some(s);
    Ok(v)
}

#[tauri::command]
pub async fn set_player_name(state: St<'_>, player: usize, name: String) -> Result<SaveView> {
    edit(&state, |s| s.set_player_name(player, &name))
}

#[tauri::command]
pub async fn set_stat(state: St<'_>, player: usize, key: String, value: f64) -> Result<SaveView> {
    edit(&state, |s| s.set_stat(player, &key, value))
}

#[tauri::command]
pub async fn set_skill(state: St<'_>, player: usize, code: String, field: String, value: f64) -> Result<SaveView> {
    edit(&state, |s| s.set_skill(player, &code, &field, value))
}

#[tauri::command]
pub async fn set_talent(state: St<'_>, player: usize, code: String, slot: usize, value: i32) -> Result<SaveView> {
    edit(&state, |s| s.set_talent(player, &code, slot, value))
}

#[tauri::command]
pub async fn set_coins(state: St<'_>, player: usize, coins: f64) -> Result<SaveView> {
    edit(&state, |s| s.set_coins(player, coins))
}

#[tauri::command]
pub async fn edit_item(
    state: St<'_>,
    list: ListKey,
    index: usize,
    count: Option<i64>,
    condition: Option<i64>,
    line: Option<String>,
) -> Result<SaveView> {
    edit(&state, |s| s.edit_item(list, index, count, condition, line))
}

#[tauri::command]
pub async fn repair_all(state: St<'_>, list: ListKey) -> Result<SaveView> {
    edit(&state, |s| {
        if s.repair_all(list)? == 0 {
            return Err("Everything with a known new condition is already at it.".into());
        }
        Ok(())
    })
}

#[tauri::command]
pub async fn clear_stolen(state: St<'_>, list: ListKey) -> Result<SaveView> {
    edit(&state, |s| {
        if s.clear_stolen(list)? == 0 {
            return Err("Nothing here is marked stolen.".into());
        }
        Ok(())
    })
}

#[tauri::command]
pub async fn add_item(state: St<'_>, list: ListKey, id: String, count: i64) -> Result<SaveView> {
    edit(&state, |s| s.add_item(list, &id, count))
}

#[tauri::command]
pub async fn remove_item(state: St<'_>, list: ListKey, index: usize) -> Result<SaveView> {
    edit(&state, |s| s.remove_item(list, index))
}

#[tauri::command]
pub async fn relations(state: St<'_>) -> Result<crate::relations::Relations> {
    let accounts = discovery::local_steam_accounts();
    let mut g = lock(&state)?;
    Ok(crate::relations::relations(&session(&mut g)?.gvas, &accounts))
}

#[tauri::command]
pub async fn set_affection(state: St<'_>, npc: usize, net_id: Option<String>, value: i32) -> Result<SaveView> {
    edit(&state, |s| s.set_affection(npc, net_id.as_deref(), value))
}

#[tauri::command]
pub async fn set_mood(state: St<'_>, npc: usize, value: f32) -> Result<SaveView> {
    edit(&state, |s| s.set_mood(npc, value))
}

#[tauri::command]
pub async fn set_reputation(state: St<'_>, value: i64) -> Result<SaveView> {
    edit(&state, |s| s.set_reputation(value))
}

#[tauri::command]
pub async fn set_technology(state: St<'_>, slot: usize, value: i64) -> Result<SaveView> {
    edit(&state, |s| s.set_technology(slot, value))
}

#[tauri::command]
pub async fn set_time(state: St<'_>, field: String, value: i64) -> Result<SaveView> {
    edit(&state, |s| s.set_time(&field, value))
}

#[tauri::command]
pub async fn set_setting(state: St<'_>, key: String, value: f64) -> Result<SaveView> {
    edit(&state, |s| s.set_setting(&key, value))
}

#[tauri::command]
pub async fn tree_children(state: St<'_>, path: Vec<Seg>) -> Result<Vec<Node>> {
    let mut g = lock(&state)?;
    tree::children(&session(&mut g)?.gvas, &path)
}

#[tauri::command]
pub async fn tree_search(state: St<'_>, query: String) -> Result<Vec<Hit>> {
    let mut g = lock(&state)?;
    Ok(tree::search(&session(&mut g)?.gvas, &query))
}

#[tauri::command]
pub async fn set_value(state: St<'_>, path: Vec<Seg>, text: String) -> Result<SaveView> {
    edit(&state, |s| s.set_value(path, &text))
}

#[tauri::command]
pub async fn undo(state: St<'_>) -> Result<SaveView> {
    edit(&state, Session::undo)
}

#[tauri::command]
pub async fn redo(state: St<'_>) -> Result<SaveView> {
    edit(&state, Session::redo)
}

#[tauri::command]
pub async fn discard(state: St<'_>) -> Result<SaveView> {
    let mut g = lock(&state)?;
    let s = session(&mut g)?;
    s.discard()?;
    Ok(s.view())
}

#[tauri::command]
pub async fn save(state: St<'_>) -> Result<SaveResult> {
    let mut g = lock(&state)?;
    let app_data = g.app_data.clone();
    persist::save(session(&mut g)?, &app_data)
}

#[tauri::command]
pub async fn list_backups(state: St<'_>, path: String) -> Result<Vec<BackupEntry>> {
    let app_data = lock(&state)?.app_data.clone();
    Ok(persist::list_backups(&app_data, Path::new(&path)))
}

#[tauri::command]
pub async fn restore_backup(state: St<'_>, backup_path: String) -> Result<SaveView> {
    let app_data = lock(&state)?.app_data.clone();
    let p = PathBuf::from(&backup_path);
    let root = crate::discovery::canon(&persist::backups_root(&app_data)).map_err(|_| "There are no backups yet.".to_string())?;
    let canon = crate::discovery::canon(&p).map_err(|e| format!("Couldn't open the backup: {e}."))?;
    if !canon.starts_with(&root) {
        return Err("That file isn't one of Reeve's backups.".into());
    }
    let bytes = std::fs::read(&canon).map_err(|e| format!("Couldn't read the backup: {e}."))?;
    let label = persist::list_backups(
        &app_data,
        &lock(&state)?.session.as_ref().map(|s| s.path.clone()).unwrap_or_default(),
    )
    .into_iter()
    .find(|b| Path::new(&b.path) == p)
    .map(|b| b.label)
    .unwrap_or_else(|| p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default());
    edit(&state, |s| s.restore(&bytes, &label))
}

#[tauri::command]
pub async fn reveal_path<R: Runtime>(app: AppHandle<R>, path: String) -> Result<()> {
    let p = PathBuf::from(&path);
    let res = if p.is_dir() {
        if !p.exists() {
            std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
        }
        app.opener().open_path(path, None::<&str>)
    } else {
        app.opener().reveal_item_in_dir(&p)
    };
    res.map_err(|e| format!("Couldn't open the folder: {e}."))
}

/// For the Saves page's "Browse…": describe a typed path before opening it.
#[tauri::command]
pub async fn describe_save(path: String) -> Result<SaveSlot> {
    let p = PathBuf::from(path.trim());
    if !p.is_file() {
        return Err(format!("{} is not a file.", p.display()));
    }
    Ok(discovery::describe(&p, SaveSource::Manual))
}
