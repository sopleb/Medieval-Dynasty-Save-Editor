//! Saving safely and managing backups.
//!
//! Order of operations: refuse if the file changed on disk, build the output and prove it reparses
//! to the same tree, back up the original into the app data folder, write a temp file next to the
//! save, fsync, rename over, then read back and compare.
//!
//! Saving while the game runs is allowed: Medieval Dynasty only writes the file when it saves, so an
//! edited save can be loaded from the game's menu. If the game saves over it first, the watcher sees
//! that and the changed-on-disk check blocks the next write.

use crate::discovery::mtime_ms;
use crate::gvas::{self, Value};
use crate::model;
use crate::session::{self, Session};
use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, String>;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    pub path: String,
    pub backup_path: String,
    pub bytes: usize,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub path: String,
    pub label: String,
    pub modified: u64,
    pub size: u64,
    pub players: Vec<String>,
    pub reputation: Option<i32>,
}

pub fn backups_root(app_data: &Path) -> PathBuf {
    app_data.join("backups")
}

pub fn backup_folder(app_data: &Path, save: &Path) -> PathBuf {
    let stem = save
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "save".into());
    backups_root(app_data).join(stem)
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Copies the original bytes to `<app_data>/backups/<stem>/<file>.<YYYYMMDD-HHMMSS>.sav`.
pub fn write_backup(app_data: &Path, save: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let dir = backup_folder(app_data, save);
    if let (Ok(a), Some(Ok(b))) = (crate::discovery::canon(app_data), save.parent().map(crate::discovery::canon))
        && a.starts_with(&b)
    {
        return Err("Refusing to put backups inside the game's save folder.".into());
    }
    fs::create_dir_all(&dir).map_err(|e| format!("Couldn't create the backup folder {}: {e}.", dir.display()))?;
    let ts = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let file = file_name(save);
    let mut path = dir.join(format!("{file}.{ts}.sav"));
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{file}.{ts}-{n}.sav"));
        n += 1;
    }
    fs::write(&path, bytes).map_err(|e| format!("Couldn't write the backup: {e}."))?;
    match fs::read(&path) {
        Ok(b) if b == bytes => Ok(path),
        _ => Err("The backup didn't verify, so the save was not changed.".into()),
    }
}

fn write_atomic(target: &Path, bytes: &[u8]) -> Result<()> {
    let dir = target.parent().ok_or("The save path has no folder.")?;
    let tmp = dir.join(format!(".{}.reeve.tmp", file_name(target)));
    let res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, target)?;
        #[cfg(unix)]
        if let Ok(d) = fs::File::open(dir) {
            let _ = d.sync_all();
        }
        Ok(())
    })();
    if let Err(e) = res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Couldn't write the save: {e}. The original file is unchanged."));
    }
    Ok(())
}

pub fn save(session: &mut Session, app_data: &Path) -> Result<SaveResult> {
    let path = session.path.clone();
    let on_disk = fs::read(&path).map_err(|e| format!("Couldn't read {}: {e}.", path.display()))?;
    if on_disk != session.disk_bytes {
        return Err("The save file changed on disk since it was opened (probably the game saved). Reload it to pick up the new version; saving now would throw that away.".into());
    }
    let out = session.build();
    let check = session::load(&out).map_err(|e| format!("Self-check failed: {e} Nothing was written."))?;
    if check.props != session.gvas.props {
        return Err("Self-check failed: the rebuilt save doesn't read back the same. Nothing was written.".into());
    }
    let backup = write_backup(app_data, &path, &session.disk_bytes)?;
    write_atomic(&path, &out)?;
    match fs::read(&path) {
        Ok(b) if b == out => {}
        _ => {
            return Err(format!(
                "The written save didn't read back correctly. Your original is backed up at {}.",
                backup.display()
            ));
        }
    }
    let bytes = out.len();
    session.rebase(out);
    Ok(SaveResult {
        path: path.to_string_lossy().into_owned(),
        backup_path: backup.to_string_lossy().into_owned(),
        bytes,
    })
}

/// "Save000.sav.20261215-123005.sav" -> "2026-12-15 12:30:05".
fn timestamp_label(name: &str, file: &str) -> String {
    let rest = name
        .strip_prefix(file)
        .and_then(|r| r.strip_prefix('.'))
        .and_then(|r| r.strip_suffix(".sav"));
    if let Some(r) = rest {
        let ts = r.get(..15).unwrap_or(r);
        if let Ok(t) = chrono::NaiveDateTime::parse_from_str(ts, "%Y%m%d-%H%M%S") {
            return t.format("%Y-%m-%d %H:%M:%S").to_string();
        }
    }
    name.to_string()
}

fn entry(path: &Path, label: String) -> BackupEntry {
    let g = fs::read(path).ok().and_then(|b| gvas::parse(&b).ok());
    BackupEntry {
        path: path.to_string_lossy().into_owned(),
        label,
        modified: mtime_ms(path),
        size: fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        players: g
            .as_ref()
            .map(|g| model::players(g).into_iter().map(|p| p.name).collect())
            .unwrap_or_default(),
        reputation: g
            .as_ref()
            .and_then(|g| match gvas::find_short(&g.props, "DynastyReputation").map(|p| &p.value) {
                Some(Value::Int(r)) => Some(*r),
                _ => None,
            }),
    }
}

pub fn list_backups(app_data: &Path, save: &Path) -> Vec<BackupEntry> {
    let file = file_name(save);
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(backup_folder(app_data, save)) {
        for e in rd.filter_map(|e| e.ok()) {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with(&format!("{file}.")) && n.ends_with(".sav") {
                out.push(entry(&e.path(), timestamp_label(&n, &file)));
            }
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.label.cmp(&b.label)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(
            timestamp_label("Save000.sav.20261215-123005.sav", "Save000.sav"),
            "2026-12-15 12:30:05"
        );
        assert_eq!(
            timestamp_label("Save000.sav.20261215-123005-1.sav", "Save000.sav"),
            "2026-12-15 12:30:05"
        );
        assert_eq!(timestamp_label("weird.sav", "Save000.sav"), "weird.sav");
    }

    #[test]
    fn save_writes_backup_and_verifies() {
        let Some(dir) = std::env::var_os("MD_SAVES") else { return };
        let src = PathBuf::from(dir).join("Autosave1_Ox.sav");
        let Ok(bytes) = fs::read(&src) else { return };
        let saves = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let target = saves.path().join("Autosave1_Ox.sav");
        fs::write(&target, &bytes).unwrap();
        let mut s = Session::open(&target).unwrap();
        s.set_reputation(31337).unwrap();
        let r = save(&mut s, data.path()).unwrap();
        assert_eq!(fs::read(&r.backup_path).unwrap(), bytes);
        let reread = Session::open(&target).unwrap();
        assert_eq!(reread.view().village.reputation, Some(31337));
        assert!(!s.is_dirty());
        assert_eq!(list_backups(data.path(), &target).len(), 1);
        // Refuses when the file changed underneath (the game saved in between).
        s.set_reputation(1).unwrap();
        fs::write(&target, &bytes).unwrap();
        assert!(save(&mut s, data.path()).is_err());
    }
}
