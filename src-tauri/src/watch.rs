//! Notices when something else (normally the game) rewrites the open save.
//!
//! Detection compares file bytes with the session's `disk_bytes`, so Reeve's own saves never
//! register as outside changes. A clean session is reloaded in place; a session with pending
//! edits is only flagged, because reloading would throw those edits away.

use crate::commands::AppState;
use crate::session::{SaveView, Session};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager, Runtime};

const INTERVAL: Duration = Duration::from_millis(1500);

pub const RELOADED: &str = "save-reloaded";
pub const CONFLICT: &str = "save-conflict";

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum WatchEvent {
    Reloaded { view: Box<SaveView> },
    Conflict { path: String, pending: usize },
}

#[derive(Default)]
pub struct Watch {
    stamp: Option<(PathBuf, u64, Option<SystemTime>)>,
    /// Last outside version seen, so a half-written file is retried on the next tick.
    last_seen: Option<Vec<u8>>,
}

pub fn spawn<R: Runtime>(app: AppHandle<R>) {
    std::thread::spawn(move || {
        let mut watch = Watch::default();
        loop {
            std::thread::sleep(INTERVAL);
            let state = app.state::<Mutex<AppState>>();
            if let Some(ev) = poll(&state, &mut watch) {
                let name = match ev {
                    WatchEvent::Reloaded { .. } => RELOADED,
                    WatchEvent::Conflict { .. } => CONFLICT,
                };
                let _ = app.emit(name, ev);
            }
        }
    });
}

pub fn poll(state: &Mutex<AppState>, watch: &mut Watch) -> Option<WatchEvent> {
    let path = state.lock().ok()?.session.as_ref()?.path.clone();
    let meta = std::fs::metadata(&path).ok()?;
    let stamp = (path.clone(), meta.len(), meta.modified().ok());
    if watch.stamp.as_ref() == Some(&stamp) {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;

    let mut g = state.lock().ok()?;
    let session = g.session.as_mut().filter(|s| s.path == path)?;
    if bytes == session.disk_bytes {
        watch.stamp = Some(stamp);
        watch.last_seen = None;
        return None;
    }
    // The game may still be writing: only act on a version that parses and is unchanged
    // since the previous tick.
    if watch.last_seen.as_ref() != Some(&bytes) {
        watch.last_seen = Some(bytes);
        return None;
    }
    watch.stamp = Some(stamp);
    if session.is_dirty() {
        if session.disk_changed {
            return None;
        }
        session.disk_changed = true;
        return Some(WatchEvent::Conflict {
            path: path.to_string_lossy().into_owned(),
            pending: session.view().changes.len(),
        });
    }
    let reloaded = Session::from_bytes(&path, bytes).ok()?;
    let view = reloaded.view();
    *session = reloaded;
    Some(WatchEvent::Reloaded { view: Box::new(view) })
}
