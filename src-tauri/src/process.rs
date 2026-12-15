//! Is Medieval Dynasty running? Saving while it runs would be overwritten on its next save.

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

fn looks_like_game(name: &str, cmd: &[String]) -> bool {
    let n = name.to_lowercase();
    n.starts_with("medieval_dynasty")
        // Under Proton the process name can be truncated or be the wine loader.
        || cmd.iter().any(|a| a.to_lowercase().contains("medieval_dynasty-win64-shipping.exe") || a.to_lowercase().ends_with("medieval_dynasty.exe"))
}

pub fn game_running() -> bool {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet),
    );
    let me = sysinfo::get_current_pid().ok();
    sys.processes().iter().any(|(pid, p)| {
        if Some(*pid) == me {
            return false;
        }
        let cmd: Vec<String> = p.cmd().iter().map(|a| a.to_string_lossy().into_owned()).collect();
        looks_like_game(&p.name().to_string_lossy(), &cmd)
    })
}

#[cfg(test)]
mod tests {
    use super::looks_like_game;

    #[test]
    fn detects_game_processes() {
        assert!(looks_like_game("Medieval_Dynasty-Win64-Shipping.exe", &[]));
        assert!(looks_like_game("Medieval_Dynasty", &[]));
        assert!(looks_like_game(
            "wine64-preloader",
            &["Z:\\mnt\\b\\SteamLibrary\\steamapps\\common\\Medieval Dynasty\\Medieval_Dynasty\\Binaries\\Win64\\Medieval_Dynasty-Win64-Shipping.exe".into()]
        ));
        assert!(!looks_like_game("reeve", &["reeve".into()]));
        assert!(!looks_like_game("bash", &["/home/u/medieval-dynasty-save-editor/run.sh".into()]));
    }
}
