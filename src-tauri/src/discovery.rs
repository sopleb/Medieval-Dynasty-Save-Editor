//! Finding Medieval Dynasty world saves: the Windows local app data folder, and Proton prefixes
//! in every Steam library on Linux. Read-only.

use crate::gvas::{self, Value};
use crate::model;
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const APP_ID: &str = "1129580";
const SAVE_SUBDIR: &str = "Medieval_Dynasty/Saved/SaveGames";

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SaveSource {
    Local,
    Proton,
    Manual,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SaveSlot {
    pub path: String,
    pub file: String,
    pub source: SaveSource,
    pub folder: String,
    pub save_name: Option<String>,
    pub multiplayer: bool,
    pub players: Vec<String>,
    pub year: Option<i32>,
    pub day: Option<i32>,
    pub reputation: Option<i32>,
    pub game_version: Option<String>,
    pub modified: u64,
    pub size: u64,
    pub error: Option<String>,
}

pub fn mtime_ms(p: &Path) -> u64 {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// World saves are `<name>.sav`; `<name>_Label.sav` is the load menu's summary of it.
pub fn is_world_save(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    l.ends_with(".sav") && !l.ends_with("_label.sav")
}

/// `base` joined with a `/`-separated relative path, using the platform's separator.
pub fn join(base: &Path, rel: &str) -> PathBuf {
    rel.split('/').filter(|s| !s.is_empty()).fold(base.to_path_buf(), |p, s| p.join(s))
}

/// `fs::canonicalize` without Windows' `\\?\` verbatim prefix, which other programs (and people)
/// don't expect to see.
pub fn canon(p: &Path) -> std::io::Result<PathBuf> {
    let c = fs::canonicalize(p)?;
    #[cfg(windows)]
    {
        let s = c.to_string_lossy();
        if let Some(rest) = s.strip_prefix(r"\\?\")
            && rest.as_bytes().get(1) == Some(&b':')
        {
            return Ok(PathBuf::from(rest));
        }
    }
    Ok(c)
}

fn steam_roots() -> Vec<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam")
            && let Ok(p) = k.get_value::<String, _>("SteamPath")
        {
            c.push(PathBuf::from(p));
        }
        if let Ok(k) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\WOW6432Node\Valve\Steam")
            && let Ok(p) = k.get_value::<String, _>("InstallPath")
        {
            c.push(PathBuf::from(p));
        }
        c.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    }
    #[cfg(not(windows))]
    if let Some(home) = dirs::home_dir() {
        c.push(join(&home, ".steam/steam"));
        c.push(join(&home, ".steam/root"));
        c.push(join(&home, ".local/share/Steam"));
        c.push(join(&home, ".var/app/com.valvesoftware.Steam/.local/share/Steam"));
    }
    let mut seen = HashSet::new();
    c.into_iter()
        .filter_map(|p| canon(&p).ok())
        .filter(|p| p.is_dir() && seen.insert(p.clone()))
        .collect()
}

/// Steam accounts in `loginusers.vdf`: Steam ID → persona name.
pub fn steam_accounts_in(vdf: &str) -> Vec<(String, String)> {
    let Ok(re) = regex::Regex::new(r#""(7656\d{13})"\s*\{[^}]*?"PersonaName"\s+"([^"]*)""#) else {
        return Vec::new();
    };
    re.captures_iter(vdf).map(|c| (c[1].to_string(), c[2].to_string())).collect()
}

/// Steam accounts that have logged in on this machine, for naming players in a multiplayer save.
pub fn local_steam_accounts() -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    for root in steam_roots() {
        if let Ok(vdf) = fs::read_to_string(join(&root, "config/loginusers.vdf")) {
            out.extend(steam_accounts_in(&vdf));
        }
    }
    out
}

/// Library paths listed in `libraryfolders.vdf`.
pub fn library_paths(vdf: &str) -> Vec<PathBuf> {
    let Ok(re) = regex::Regex::new(r#""path"\s+"([^"]*)""#) else {
        return Vec::new();
    };
    re.captures_iter(vdf)
        .filter_map(|c| c.get(1))
        .map(|m| PathBuf::from(m.as_str().replace("\\\\", "\\")))
        .collect()
}

/// Save folders that exist, with where they came from.
pub fn save_dirs() -> Vec<(SaveSource, PathBuf)> {
    let mut out = Vec::new();
    // Windows: %LOCALAPPDATA%\Medieval_Dynasty\Saved\SaveGames.
    if cfg!(windows)
        && let Some(local) = dirs::data_local_dir()
    {
        out.push((SaveSource::Local, join(&local, SAVE_SUBDIR)));
    }
    // Linux: the Proton prefix in every Steam library.
    if cfg!(windows) {
        return out.into_iter().filter(|(_, d)| d.is_dir()).collect();
    }
    let mut libs: Vec<PathBuf> = Vec::new();
    for root in steam_roots() {
        libs.push(root.clone());
        if let Ok(vdf) = fs::read_to_string(join(&root, "steamapps/libraryfolders.vdf")) {
            libs.extend(library_paths(&vdf));
        }
    }
    let mut seen = HashSet::new();
    for lib in libs {
        let dir = join(
            &join(&join(&lib, "steamapps/compatdata"), APP_ID),
            &format!("pfx/drive_c/users/steamuser/AppData/Local/{SAVE_SUBDIR}"),
        );
        if let Ok(c) = canon(&dir)
            && seen.insert(c.clone())
        {
            out.push((SaveSource::Proton, c));
        }
    }
    out.into_iter().filter(|(_, d)| d.is_dir()).collect()
}

/// Reads what the Saves list shows. Errors are reported on the slot, never fatal.
pub fn describe(path: &Path, source: SaveSource) -> SaveSlot {
    let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let folder = path.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let mut slot = SaveSlot {
        path: path.to_string_lossy().into_owned(),
        file,
        source,
        folder,
        save_name: None,
        multiplayer: false,
        players: Vec::new(),
        year: None,
        day: None,
        reputation: None,
        game_version: None,
        modified: mtime_ms(path),
        size: fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        error: None,
    };
    let g = match fs::read(path).map_err(|e| e.to_string()).and_then(|b| gvas::parse(&b)) {
        Ok(g) => g,
        Err(e) => {
            slot.error = Some(format!("Unreadable: {e}"));
            return slot;
        }
    };
    if !g.class_name.contains("SAVE_Game") {
        slot.error = Some("Not a world save".into());
        return slot;
    }
    let str_of = |k: &str| match gvas::find_short(&g.props, k).map(|p| &p.value) {
        Some(Value::Str(s)) if !s.s.is_empty() => Some(s.s.clone()),
        _ => None,
    };
    slot.save_name = str_of("UserSaveName");
    slot.game_version = str_of("Version");
    slot.multiplayer = matches!(gvas::find_short(&g.props, "IsMultiSave").map(|p| &p.value), Some(Value::Bool(true)));
    slot.players = model::players(&g).into_iter().map(|p| p.name).collect();
    let v = model::village(&g);
    slot.reputation = v.reputation;
    slot.year = v.time.as_ref().map(|t| t.year);
    slot.day = v.time.as_ref().map(|t| t.day);
    slot
}

pub fn list_saves() -> Vec<SaveSlot> {
    let mut out = Vec::new();
    for (source, dir) in save_dirs() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_file() && is_world_save(&e.file_name().to_string_lossy()) {
                out.push(describe(&p, source));
            }
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.file.cmp(&b.file)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_save_names() {
        assert!(is_world_save("Save000.sav"));
        assert!(is_world_save("Autosave1_Ox.sav"));
        assert!(!is_world_save("Autosave1_Ox_Label.sav"));
        assert!(!is_world_save("steam_autocloud.vdf"));
    }

    #[test]
    fn joins_with_platform_separators() {
        let p = join(Path::new("base"), "a/b//c");
        assert_eq!(p, Path::new("base").join("a").join("b").join("c"));
    }

    #[test]
    fn parses_steam_accounts() {
        let vdf = "\"users\"\n{\n\t\"76561198000000001\"\n\t{\n\t\t\"AccountName\"\t\"a\"\n\t\t\"PersonaName\"\t\"Ana\"\n\t}\n}";
        assert_eq!(steam_accounts_in(vdf), vec![("76561198000000001".to_string(), "Ana".to_string())]);
    }

    #[test]
    fn parses_library_paths() {
        let vdf = r#""libraryfolders" { "0" { "path" "/home/u/.local/share/Steam" } "1" { "path" "/mnt/b/SteamLibrary" } }"#;
        assert_eq!(
            library_paths(vdf),
            vec![PathBuf::from("/home/u/.local/share/Steam"), PathBuf::from("/mnt/b/SteamLibrary")]
        );
    }
}
