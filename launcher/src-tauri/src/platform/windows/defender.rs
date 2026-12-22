//! Beddie 2.0: the game kept out of Windows Defender's scans while it plays.
//!
//! Defender's real-time scan reads the files the game opens (the game's own
//! files, the shader caches, the saves) on the processor the game needs; in
//! one tester's logs Defender took most of the 14% of the processor that the
//! game did not. One button (one UAC prompt) adds the game folder, Beddie's
//! data and cache folders and `vodka.exe` to Defender's exclusions; another
//! takes exactly those out again. Real-time protection stays on, everything
//! else is still scanned, and nothing is added without the click.
//!
//! What was added is written to `defender-exclusions.json` beside the
//! launcher, so the undo removes only Beddie's own entries. Folders that are
//! a drive's root, Windows' own or a user folder itself are never added.
//! The idea follows ZeroHook's Defender Exclusions tab (GS-ZeroHook,
//! GPL-3.0); none of its code is used.

use crate::config::Config;
use crate::pcsetup::{Check, Status};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const RECORD: &str = "defender-exclusions.json";

#[derive(Debug, Default, Deserialize, Serialize, PartialEq)]
pub(crate) struct Added {
    pub paths: Vec<String>,
    pub processes: Vec<String>,
}

fn record_path(root: &Path) -> PathBuf {
    root.join(RECORD)
}

fn read(root: &Path) -> Option<Added> {
    let text = std::fs::read_to_string(record_path(root)).ok()?;
    serde_json::from_str::<Added>(&text).ok().filter(|a| !a.paths.is_empty() || !a.processes.is_empty())
}

/// A folder that may be excluded: absolute, existing, deeper than a drive's
/// root, and not Windows' folder, Program Files or a user folder itself.
pub(crate) fn safe_folder(path: &Path, windows: Option<&Path>, profile: Option<&Path>) -> bool {
    if !path.is_absolute() || path.parent().is_none_or(|p| p.parent().is_none()) {
        return false;
    }
    let lower = |p: &Path| p.to_string_lossy().trim_end_matches(['\\', '/']).to_ascii_lowercase();
    let me = lower(path);
    if windows.is_some_and(|w| me == lower(w) || me.starts_with(&(lower(w) + "\\"))) {
        return false;
    }
    if profile.is_some_and(|p| me == lower(p)) {
        return false;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    !matches!(name.as_str(), "program files" | "program files (x86)" | "users" | "downloads" | "desktop" | "documents")
}

/// What one click excludes for this configuration.
pub(crate) fn targets(config: &Config, windows: Option<&Path>, profile: Option<&Path>) -> Added {
    let mut added = Added::default();
    for dir in [&config.paths.game_dir, &config.paths.data_dir, &config.paths.cache_dir] {
        if !dir.as_os_str().is_empty() && dir.is_dir() && safe_folder(dir, windows, profile) {
            let text = dir.to_string_lossy().into_owned();
            if !added.paths.contains(&text) {
                added.paths.push(text);
            }
        }
    }
    let exe = &config.paths.larp_exe;
    if exe.is_absolute() && exe.is_file() {
        added.processes.push(exe.to_string_lossy().into_owned());
    }
    added
}

/// The PowerShell that adds (`Add`) or removes (`Remove`) these entries.
pub(crate) fn script(verb: &str, added: &Added) -> String {
    let list = |items: &[String]| items.iter().map(|i| super::profile::ps_single_quote(i)).collect::<Vec<_>>().join(",");
    let mut parts = vec![format!("{verb}-MpPreference")];
    if !added.paths.is_empty() {
        parts.push(format!("-ExclusionPath {}", list(&added.paths)));
    }
    if !added.processes.is_empty() {
        parts.push(format!("-ExclusionProcess {}", list(&added.processes)));
    }
    parts.push(if verb == "Add" { "-ErrorAction Stop".into() } else { "-ErrorAction SilentlyContinue".into() });
    parts.join(" ")
}

pub(crate) fn check(root: &Path) -> Check {
    if read(root).is_some() {
        Check::new(
            "defender-undo",
            "Windows Defender",
            // Info, not Ok: the undo stays in sight, not folded among the passed checks.
            Status::Info,
            "The game, Beddie's folders and vodka.exe are left out of Defender's scans. Undo puts the scans back.",
        )
        .fix("Undo", true, false)
    } else {
        Check::new(
            "defender",
            "Windows Defender",
            Status::Info,
            "Defender scans the files the game reads while you play, on the processor the game needs. You can leave the game, Beddie's folders and vodka.exe out of its scans; files there are then not checked for viruses.",
        )
        .fix("Leave the game out of scans", true, false)
    }
}

pub(crate) fn exclude(config: &Config, root: &Path) -> Result<String> {
    let windows = std::env::var_os("SystemRoot").map(PathBuf::from);
    let profile = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let added = targets(config, windows.as_deref(), profile.as_deref());
    if added.paths.is_empty() && added.processes.is_empty() {
        bail!("Choose the game folder and vodka.exe first.");
    }
    super::checks::elevated_powershell(&script("Add", &added))
        .context("Defender did not take the exclusions (another antivirus, or approval canceled).")?;
    let text = serde_json::to_string_pretty(&added)?;
    std::fs::write(record_path(root), text).context("Writing defender-exclusions.json")?;
    Ok("The game is left out of Defender's scans.".into())
}

pub(crate) fn undo(root: &Path) -> Result<String> {
    let Some(added) = read(root) else {
        return Ok("Defender scans the game again.".into());
    };
    super::checks::elevated_powershell(&script("Remove", &added))?;
    let _ = std::fs::remove_file(record_path(root));
    Ok("Defender scans the game again.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_deep_folders_outside_windows_and_user_roots_are_excluded() {
        let win = Path::new(r"C:\Windows");
        let me = Path::new(r"C:\Users\guler");
        assert!(safe_folder(Path::new(r"D:\Games\Title"), Some(win), Some(me)));
        assert!(safe_folder(Path::new(r"C:\Users\guler\AppData\Roaming\app.beddie.launcher\data"), Some(win), Some(me)));
        assert!(!safe_folder(Path::new(r"D:\"), Some(win), Some(me)));
        assert!(!safe_folder(Path::new(r"C:\Windows\System32"), Some(win), Some(me)));
        assert!(!safe_folder(Path::new(r"C:\windows"), Some(win), Some(me)));
        assert!(!safe_folder(Path::new(r"C:\Users\guler"), Some(win), Some(me)));
        assert!(!safe_folder(Path::new(r"C:\Users\guler\Downloads"), Some(win), Some(me)));
        assert!(!safe_folder(Path::new(r"C:\Program Files"), Some(win), Some(me)));
        assert!(!safe_folder(Path::new(r"relative\dir"), Some(win), Some(me)));
    }

    #[test]
    fn scripts_quote_every_path_and_undo_names_the_same_entries() {
        let added = Added { paths: vec![r"D:\Oyun".into(), r"D:\It's".into()], processes: vec![r"D:\Beddie\vodka.exe".into()] };
        let add = script("Add", &added);
        assert_eq!(add, r"Add-MpPreference -ExclusionPath 'D:\Oyun','D:\It''s' -ExclusionProcess 'D:\Beddie\vodka.exe' -ErrorAction Stop");
        let remove = script("Remove", &added);
        assert!(remove.starts_with("Remove-MpPreference -ExclusionPath 'D:\\Oyun','D:\\It''s'"));
        assert!(remove.ends_with("-ErrorAction SilentlyContinue"));
        let only_exe = Added { paths: vec![], processes: vec![r"C:\a\vodka.exe".into()] };
        assert_eq!(script("Add", &only_exe), r"Add-MpPreference -ExclusionProcess 'C:\a\vodka.exe' -ErrorAction Stop");
    }

    #[test]
    fn the_record_decides_which_button_is_shown() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(check(dir.path()).id, "defender");
        let added = Added { paths: vec![r"D:\Oyun".into()], processes: vec![] };
        std::fs::write(dir.path().join(RECORD), serde_json::to_string(&added).unwrap()).unwrap();
        assert_eq!(check(dir.path()).id, "defender-undo");
        std::fs::write(dir.path().join(RECORD), "{\"paths\":[],\"processes\":[]}").unwrap();
        assert_eq!(check(dir.path()).id, "defender");
    }
}
