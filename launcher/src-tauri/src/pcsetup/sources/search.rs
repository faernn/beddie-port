//! Beddie: finds saves wherever another port left them, and takes whatever
//! folder or ZIP the player points at. VODKA looked in LarpCity's folders only
//! and took a chosen folder only at three exact levels, so its own saves were
//! not found from here and most choices ended in "No saves found".
//!
//! Every port keeps `<data>/7952987A/saves/<user>/<configuration>/SARC…`. Found
//! whole, that data folder is the source. Slots on their own (a backup, a
//! download, one slot's folder) are copied into a temporary folder of that
//! shape, so there is one way to import. Nothing here writes to a found folder.

use std::{
    collections::{HashMap, VecDeque},
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant, SystemTime},
};

use anyhow::{Context, Result, ensure};

use crate::save_import::{TITLE, copy_slots, has_slots, plain_dir};

/// The layer's only user (`larp_hle::modules::xuser::XUID`).
const USER: &str = "0009000000000001";
/// Below a chosen folder; a picked drive must not be read to the end.
const CHOSEN_DEPTH: usize = 7;
const MOST_LOOSE: usize = 8;

/// What one search may still read.
pub(super) struct Budget {
    until: Instant,
    folders: usize,
}

impl Budget {
    pub(super) fn new(time: Duration) -> Self {
        Self { until: Instant::now() + time, folders: 60_000 }
    }

    fn take(&mut self) -> bool {
        self.folders = self.folders.saturating_sub(1);
        self.folders > 0 && Instant::now() < self.until
    }
}

/// Folders that hold no saves and cost time to read.
fn barren(name: &str) -> bool {
    const NAMES: [&str; 16] = [
        "windows", "$recycle.bin", "system volume information", "programdata", "microsoft", "packages", "temp",
        "google", "mozilla", "nvidia", "nvidia corporation", "node_modules", "cache", "shaders", "steamapps", "windowsapps",
    ];
    name.starts_with('.') || NAMES.iter().any(|n| name.eq_ignore_ascii_case(n))
}

fn named(dir: &Path, name: &str) -> bool {
    dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name))
}

/// The title folders under `root` (itself included) that have saves in them,
/// and the folders that hold slots outside of one. Nearest first.
fn below(root: &Path, depth: usize, budget: &mut Budget, skip: fn(&str) -> bool, loose: bool) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut titles, mut slots) = (Vec::new(), Vec::new());
    let mut pending = VecDeque::from([(root.to_owned(), 0)]);
    while let Some((dir, level)) = pending.pop_front() {
        if !budget.take() {
            break;
        }
        if named(&dir, TITLE) && plain_dir(&dir.join("saves")) {
            titles.push(dir);
            continue;
        }
        if loose && slots.len() < MOST_LOOSE && has_slots(&dir) {
            slots.push(dir);
            continue;
        }
        if level == depth {
            continue;
        }
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let name = entry.file_name();
            // A junction or a cloud folder is not followed (`plain_dir`).
            if entry.file_type().is_ok_and(|t| t.is_dir())
                && !skip(&name.to_string_lossy())
                && plain_dir(&entry.path())
            {
                pending.push_back((entry.path(), level + 1));
            }
        }
    }
    (titles, slots)
}

/// Data folders with saves under the places ports use, with a name for each.
/// `roots`: where to look and how deep, the likeliest first.
pub(super) fn everywhere(roots: &[(PathBuf, usize)], mut budget: Budget) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    for (root, depth) in roots {
        // A launcher may keep its data on another drive and says so itself.
        for entry in fs::read_dir(root).into_iter().flatten().flatten() {
            if let Some(dir) = configured(&entry.path().join("launcher-config.json")) {
                let label = label(&entry.path());
                found.push((dir, label));
            }
        }
        for title in below(root, *depth, &mut budget, barren, false).0 {
            if let Some(data) = title.parent() {
                found.push((data.to_owned(), label(data)));
            }
        }
    }
    found
}

fn configured(file: &Path) -> Option<PathBuf> {
    let text = fs::read(file).ok().filter(|text| text.len() < 1 << 20)?;
    let config: serde_json::Value = serde_json::from_slice(&text).ok()?;
    let dir = PathBuf::from(config.get("paths")?.get("dataDir")?.as_str()?);
    dir.is_absolute().then_some(dir)
}

/// The port a data folder belongs to, by its path; else the folder's name.
fn label(data: &Path) -> String {
    const PORTS: [(&str, &str); 14] = [
        ("beddie", "Beddie"),
        ("tequila", "Tequila"),
        ("vodka-rdna", "VODKA RDNA"),
        ("vodka", "VODKA"),
        ("clancy", "Clancy"),
        ("darner", "Darner"),
        ("vivid", "VIvid"),
        ("revive", "ReVIve"),
        ("victory", "VIctory"),
        ("darlinglucia", "Darling Lucia"),
        ("dropit", "larp-dilih"),
        ("dilih", "larp-dilih"),
        ("pengvin", "PengVIn"),
        ("larp", "LarpCity"),
    ];
    let parts: Vec<_> = data
        .iter()
        .rev()
        .map(|part| part.to_string_lossy().into_owned())
        .filter(|part| !part.eq_ignore_ascii_case("data"))
        .collect();
    // The nearest named folder decides: `Games\vodka\larp\data` is larp's.
    parts
        .iter()
        .find_map(|part| {
            let part = part.to_ascii_lowercase();
            PORTS.iter().find(|(key, _)| part.contains(key)).map(|(_, name)| (*name).to_owned())
        })
        .or_else(|| parts.first().cloned())
        .unwrap_or_else(|| data.display().to_string())
}

/// What the player chose, as data folders; `from` is what to show for it.
pub(super) struct Chosen {
    pub(super) data: PathBuf,
    pub(super) from: PathBuf,
}

pub(super) fn chosen(picked: &Path, current: &Path) -> Vec<Chosen> {
    let root = if picked.is_file() {
        match unpack(picked) {
            Ok(dir) => dir,
            Err(_) => return Vec::new(),
        }
    } else {
        picked.to_owned()
    };
    let shown = |dir: &Path| if picked.is_file() { picked.to_owned() } else { dir.to_owned() };
    // From inside a title folder, up to it.
    let above = root
        .ancestors()
        .take(CHOSEN_DEPTH)
        .find(|dir| named(dir, TITLE) && plain_dir(&dir.join("saves")))
        .and_then(Path::parent);
    if let Some(data) = above {
        return vec![Chosen { from: shown(data), data: data.to_owned() }];
    }
    let (titles, mut loose) = below(&root, CHOSEN_DEPTH, &mut Budget::new(Duration::from_secs(6)), |_| false, true);
    let mut found: Vec<_> = titles
        .iter()
        .filter_map(|title| title.parent())
        .map(|data| Chosen { from: shown(data), data: data.to_owned() })
        .collect();
    if loose.is_empty() && found.is_empty() {
        // One slot's folder, or something in it.
        loose.extend(root.ancestors().skip(1).take(3).find(|dir| has_slots(dir)).map(Path::to_owned));
    }
    for dir in loose {
        if let Ok(data) = shaped(&dir, current) {
            found.push(Chosen { data, from: shown(&dir) });
        }
    }
    found
}

/// Why a choice gave nothing, for the page to say what to do.
pub(super) fn reason(picked: &Path, current: &Path) -> &'static str {
    if picked.is_file() && !picked.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
        return "archive";
    }
    let same = |dir: &Path| same_file::is_same_file(dir.join(TITLE), current.join(TITLE)).unwrap_or(false);
    if chosen(picked, current).iter().any(|found| same(&found.data)) || picked.ancestors().take(CHOSEN_DEPTH).any(same) {
        return "own";
    }
    "none"
}

fn holding() -> Result<PathBuf> {
    static BASE: OnceLock<PathBuf> = OnceLock::new();
    let base = BASE.get_or_init(|| {
        let base = std::env::temp_dir().join(format!("beddie-saves-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        base
    });
    fs::create_dir_all(base)?;
    Ok(base.clone())
}

/// `make` run once for `key`, into a folder of its own.
fn once(key: String, make: impl FnOnce(&Path) -> Result<()>) -> Result<PathBuf> {
    static MADE: Mutex<Option<HashMap<String, PathBuf>>> = Mutex::new(None);
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let made = made.get_or_insert_default();
    if let Some(dir) = made.get(&key).filter(|dir| dir.is_dir()) {
        return Ok(dir.clone());
    }
    let dir = tempfile::Builder::new().prefix("saves-").tempdir_in(holding()?)?.keep();
    if let Err(error) = make(&dir) {
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    made.insert(key, dir.clone());
    Ok(dir)
}

/// The slots in `dir` copied to where a data folder has them.
fn shaped(dir: &Path, current: &Path) -> Result<PathBuf> {
    let name = |path: &Path| path.file_name().map(|n| n.to_string_lossy().into_owned());
    let user = dir.parent().and_then(name).filter(|n| n.len() == 16 && n.bytes().all(|b| b.is_ascii_hexdigit()));
    let (user, configuration) = match (user, name(dir)) {
        (Some(user), Some(configuration)) => (user, configuration),
        // A copy without its folders belongs where this PC's game saves.
        _ => home(current).unwrap_or_else(|| (USER.into(), "default".into())),
    };
    let key = format!("{}|{user}|{configuration}|{:?}", dir.display(), crate::save_import::slots_mark(dir));
    once(key, |data| {
        let to = data.join(TITLE).join("saves").join(user).join(configuration);
        fs::create_dir_all(&to)?;
        ensure!(copy_slots(dir, &to)? > 0, "No story saves in {}", dir.display());
        Ok(())
    })
}

/// The user and configuration folders the game has made in `current`.
fn home(current: &Path) -> Option<(String, String)> {
    let saves = current.join(TITLE).join("saves");
    let folders = |dir: &Path| -> Vec<_> {
        fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| plain_dir(&e.path())).collect()
    };
    folders(&saves)
        .into_iter()
        .flat_map(|user| {
            folders(&user.path()).into_iter().map(move |c| {
                let when = c.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
                (when, user.file_name().to_string_lossy().into_owned(), c.file_name().to_string_lossy().into_owned())
            })
        })
        .max()
        .map(|(_, user, configuration)| (user, configuration))
}

/// The save files of a ZIP, unpacked. Bounded: a save folder is a few MB.
fn unpack(file: &Path) -> Result<PathBuf> {
    const MOST: u64 = 512 << 20;
    let meta = fs::metadata(file)?;
    let key = format!("{}|{}|{:?}", file.display(), meta.len(), meta.modified().ok());
    once(key, |dir| {
        let mut zip = zip::ZipArchive::new(io::BufReader::new(fs::File::open(file)?))?;
        ensure!(zip.len() <= 50_000, "Too many files in {}", file.display());
        let mut left = MOST;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            // `enclosed_name` refuses a path that leaves the folder.
            let Some(name) = entry.enclosed_name() else { continue };
            let saves = name.iter().any(|part| {
                let part = part.to_string_lossy();
                part.eq_ignore_ascii_case(TITLE) || part.starts_with("SARC") || part.starts_with("Player")
            });
            if !entry.is_file() || !saves {
                continue;
            }
            let to = dir.join(name);
            fs::create_dir_all(to.parent().context("Invalid ZIP entry")?)?;
            let mut out = fs::File::create_new(&to)?;
            let written = io::copy(&mut io::Read::take(&mut entry, left + 1), &mut out)?;
            left = left.checked_sub(written).context("The ZIP is too large for a save folder")?;
            if let Some(time) = entry.last_modified().and_then(|t| unix(&t)) {
                out.set_modified(time)?;
            }
        }
        Ok(())
    })
}

/// A ZIP's date carries no time zone: hours off at most, the order kept.
fn unix(t: &zip::DateTime) -> Option<SystemTime> {
    let (y, m, d) = (i64::from(t.year()), i64::from(t.month()), i64::from(t.day()));
    let (y, shifted) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * shifted + 2) / 5 + d - 1 - 719_468;
    let seconds = days * 86_400 + i64::from(t.hour()) * 3_600 + i64::from(t.minute()) * 60 + i64::from(t.second());
    Some(SystemTime::UNIX_EPOCH + Duration::from_secs(u64::try_from(seconds).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(game: &Path, name: &str) {
        let dir = game.join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("save"), b"story").unwrap();
    }

    #[test]
    fn every_level_of_a_data_folder_leads_to_it() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("app.skuza.vodka/data");
        let game = data.join(TITLE).join("saves/0009000000000001/default");
        slot(&game, "SARC0001");
        let current = temp.path().join("current");
        for picked in [
            temp.path().to_owned(),
            temp.path().join("app.skuza.vodka"),
            data.clone(),
            data.join(TITLE),
            data.join(TITLE).join("saves"),
            data.join(TITLE).join("saves/0009000000000001"),
            game.clone(),
            game.join("SARC0001"),
        ] {
            let found = chosen(&picked, &current);
            assert_eq!(found.len(), 1, "{picked:?}");
            assert_eq!(found[0].data, data, "{picked:?}");
        }
    }

    #[test]
    fn slots_without_their_folders_go_where_the_game_saves() {
        let temp = tempfile::tempdir().unwrap();
        let backup = temp.path().join("Downloads/my save");
        slot(&backup, "SARC0002");
        fs::write(backup.join("readme.txt"), b"not a save").unwrap();
        fs::create_dir(backup.join("pictures")).unwrap();
        let current = temp.path().join("current");
        for picked in [temp.path().join("Downloads"), backup.clone(), backup.join("SARC0002")] {
            let found = chosen(&picked, &current);
            assert_eq!(found.len(), 1, "{picked:?}");
            assert_eq!(found[0].from, backup);
            let game = found[0].data.join(TITLE).join("saves").join(USER).join("default");
            assert_eq!(fs::read(game.join("SARC0002/save")).unwrap(), b"story");
            assert_eq!(fs::read_dir(&game).unwrap().count(), 1, "only saves are taken");
        }
        // The game has run here: its own folder names are used.
        fs::create_dir_all(current.join(TITLE).join("saves/0009000000000001/00000000-aa")).unwrap();
        let found = chosen(&backup, &current);
        assert!(found[0].data.join(TITLE).join("saves/0009000000000001/00000000-aa/SARC0002/save").is_file());
        // With its user folder the copy keeps the names it had.
        let whole = temp.path().join("copy/0009000000000007/abc");
        slot(&whole, "SARC0003");
        let found = chosen(&temp.path().join("copy"), &current);
        assert!(found[0].data.join(TITLE).join("saves/0009000000000007/abc/SARC0003/save").is_file());
    }

    #[test]
    fn a_zip_is_looked_into_and_its_dates_kept() {
        use std::io::Write;
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("save.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
        let date = zip::DateTime::from_date_and_time(2026, 12, 1, 10, 30, 0).unwrap();
        let options = zip::write::SimpleFileOptions::default().last_modified_time(date);
        for (name, bytes) in [("backup/SARC0001/save", &b"story"[..]), ("backup/setup.exe", b"MZ"), ("../SARC0009/save", b"out")] {
            zip.start_file(name, options).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        let found = chosen(&file, &temp.path().join("current"));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].from, file);
        let save = found[0].data.join(TITLE).join("saves").join(USER).join("default/SARC0001/save");
        let seconds = fs::metadata(save).unwrap().modified().unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
        assert_eq!(seconds, 1_796_121_000);
        assert!(!temp.path().join("SARC0009").exists());
    }

    #[test]
    fn other_ports_are_found_by_folder_and_by_their_settings() {
        let temp = tempfile::tempdir().unwrap();
        let roaming = temp.path().join("Roaming");
        let game = "saves/0009000000000001/default";
        slot(&roaming.join("app.skuza.vodka/data").join(TITLE).join(game), "SARC0001");
        let far = temp.path().join("D/oyun verisi");
        slot(&far.join(TITLE).join(game), "SARC0001");
        fs::create_dir_all(roaming.join("app.tequila.launcher")).unwrap();
        fs::write(
            roaming.join("app.tequila.launcher/launcher-config.json"),
            serde_json::json!({ "paths": { "dataDir": far } }).to_string(),
        )
        .unwrap();
        // Not entered: a browser's or a game's cache.
        slot(&roaming.join("cache/data").join(TITLE).join(game), "SARC0001");
        let mut found = everywhere(&[(roaming.clone(), 4)], Budget::new(Duration::from_secs(5)));
        found.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(found, [(far, "Tequila".into()), (roaming.join("app.skuza.vodka/data"), "VODKA".into())]);
    }

    #[test]
    fn the_reason_names_beddies_own_folder_and_other_archives() {
        let temp = tempfile::tempdir().unwrap();
        let current = temp.path().join("data");
        slot(&current.join(TITLE).join("saves/0009000000000001/default"), "SARC0001");
        for picked in [temp.path().to_owned(), current.clone(), current.join(TITLE).join("saves")] {
            assert_eq!(reason(&picked, &current), "own", "{picked:?}");
        }
        let rar = temp.path().join("save.rar");
        fs::write(&rar, b"Rar!").unwrap();
        assert_eq!(reason(&rar, &current), "archive");
        let empty = temp.path().join("empty");
        fs::create_dir(&empty).unwrap();
        assert_eq!(reason(&empty, &current), "none");
    }
}
