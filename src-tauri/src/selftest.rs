//! `reeve --self-test <report-file>`: exercises discovery, parsing and saving on this machine without
//! the window, and writes a plain-text report. Real saves are only read; every write goes to a copy
//! in the system temp folder. Used by `test-windows.ps1`.

use crate::discovery;
use crate::persist;
use crate::process;
use crate::relations;
use crate::session::{self, Session};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

struct Report {
    text: String,
    failed: usize,
    passed: usize,
}

impl Report {
    fn line(&mut self, s: impl AsRef<str>) {
        let _ = writeln!(self.text, "{}", s.as_ref());
    }
    fn check(&mut self, name: &str, r: Result<String, String>) -> bool {
        match r {
            Ok(detail) => {
                self.passed += 1;
                self.line(format!(
                    "PASS  {name}{}",
                    if detail.is_empty() { String::new() } else { format!(": {detail}") }
                ));
                true
            }
            Err(e) => {
                self.failed += 1;
                self.line(format!("FAIL  {name}: {e}"));
                false
            }
        }
    }
}

/// Runs every check and writes the report. Returns true when nothing failed.
pub fn run(out: &Path) -> bool {
    let mut r = Report {
        text: String::new(),
        failed: 0,
        passed: 0,
    };
    r.line(format!("Reeve {} self-test", env!("CARGO_PKG_VERSION")));
    r.line(format!("os: {} {}", std::env::consts::OS, std::env::consts::ARCH));
    r.line(format!("time: {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")));
    r.line("");

    r.check("item table loads", {
        let n = crate::data::catalog().items.len();
        if n > 500 {
            Ok(format!("{n} items"))
        } else {
            Err(format!("only {n} items"))
        }
    });

    r.check("game process check runs", Ok(format!("game running: {}", process::game_running())));

    let accounts = discovery::local_steam_accounts();
    r.check(
        "Steam accounts on this machine",
        if accounts.is_empty() {
            Err("none found (Steam not installed where expected, or never logged in)".into())
        } else {
            Ok(accounts.iter().map(|(id, n)| format!("{n} ({id})")).collect::<Vec<_>>().join(", "))
        },
    );

    let dirs = discovery::save_dirs();
    for (_, d) in &dirs {
        let s = d.to_string_lossy();
        r.check(
            &format!("save folder {s}"),
            if s.starts_with(r"\\?\") {
                Err("verbatim \\\\?\\ path".into())
            } else {
                Ok(String::new())
            },
        );
    }
    if dirs.is_empty() {
        r.check("save folders found", Err("no Medieval Dynasty save folder found".into()));
    }

    let t = Instant::now();
    let saves = discovery::list_saves();
    r.check(
        "list saves",
        if saves.is_empty() {
            Err("no world saves found".into())
        } else {
            Ok(format!("{} in {} ms", saves.len(), t.elapsed().as_millis()))
        },
    );

    r.line("");
    for s in &saves {
        let name = match &s.save_name {
            Some(n) => format!("{} ({n})", s.file),
            None => s.file.clone(),
        };
        if let Some(e) = &s.error {
            r.check(&format!("read {name}"), Err(e.clone()));
            continue;
        }
        let path = PathBuf::from(&s.path);
        let t = Instant::now();
        let res = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| {
            let g = session::load(&b)?;
            let players = crate::model::players(&g);
            let rel = relations::relations(&g, &accounts);
            let named = rel.players.iter().filter(|p| !p.label.starts_with("Player …")).count();
            Ok(format!(
                "byte-exact rebuild, {} players ({}), {} NPCs, {}/{} players named from Steam, {} ms",
                players.len(),
                players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "),
                rel.npcs.len(),
                named,
                rel.players.len(),
                t.elapsed().as_millis()
            ))
        });
        r.check(&format!("parse {name}"), res);
    }

    r.line("");
    match saves.iter().find(|s| s.error.is_none()) {
        None => {
            r.check("save round trip on a temp copy", Err("no readable save to copy".into()));
        }
        Some(s) => {
            let res = write_test(Path::new(&s.path));
            r.check(&format!("save round trip on a temp copy of {}", s.file), res);
        }
    }

    r.line("");
    r.line(format!("RESULT: {} passed, {} failed", r.passed, r.failed));
    let ok = r.failed == 0;
    if let Err(e) = std::fs::write(out, &r.text) {
        eprintln!("couldn't write {}: {e}", out.display());
        return false;
    }
    ok
}

/// Copies a save to a temp folder, edits it through the normal session, saves it with a backup
/// into a temp app data folder, and checks everything reads back. The original is only read.
fn write_test(original: &Path) -> Result<String, String> {
    // A fresh, randomly named, owner-only folder (never a predictable path in the shared temp dir).
    let dir = tempfile::Builder::new()
        .prefix("reeve-selftest-")
        .tempdir()
        .map_err(|e| format!("temp folder: {e}"))?;
    let root = dir.path();
    let saves = root.join("SaveGames");
    let app_data = root.join("appdata");
    std::fs::create_dir(&saves).map_err(|e| format!("temp folder: {e}"))?;
    let result = (|| {
        let file = original.file_name().ok_or("save has no file name")?;
        let copy = saves.join(file);
        std::fs::copy(original, &copy).map_err(|e| format!("copy: {e}"))?;
        let before = std::fs::read(&copy).map_err(|e| e.to_string())?;

        let mut s = Session::open(&copy)?;
        let rep = s.view().village.reputation.unwrap_or(0);
        s.set_reputation(rep as i64 + 1)?;
        if let Some(p) = s.view().players.first() {
            s.set_coins(p.index, p.coins + 1.0)?;
        }
        let res = persist::save(&mut s, &app_data)?;

        let backup = std::fs::read(&res.backup_path).map_err(|e| format!("backup missing: {e}"))?;
        if backup != before {
            return Err("backup doesn't match the original".into());
        }
        let reread = Session::open(&copy)?;
        if reread.view().village.reputation != Some(rep + 1) {
            return Err("edit didn't survive the write".into());
        }
        if res.backup_path.starts_with(r"\\?\") || res.path.starts_with(r"\\?\") {
            return Err("paths use the verbatim \\\\?\\ form".into());
        }
        // Undo back to the original bytes and save again: the file must match the original exactly.
        let mut s = reread;
        s.set_reputation(rep as i64)?;
        if let Some(p) = s.view().players.first() {
            s.set_coins(p.index, p.coins - 1.0)?;
        }
        persist::save(&mut s, &app_data)?;
        let after = std::fs::read(&copy).map_err(|e| e.to_string())?;
        if after != before {
            return Err("reverting the edits didn't give back the original bytes".into());
        }
        Ok(format!(
            "edited, saved with backup, re-read, reverted byte-exact; {} backups written",
            persist::list_backups(&app_data, &copy).len()
        ))
    })();
    drop(dir); // removes the folder
    result
}
