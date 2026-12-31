//! Beddie: records the test PortWatch asks for, with the official VIrage 1.1.1
//! and by its launcher contract (VIrage's docs/launcher.md and docs/portwatch.md).
//! The core starts with a data folder and a mods folder of its own, so the
//! player's settings, saves and mods are neither used nor changed. PortWatch
//! takes the second pass alone, so the game is closed once the third starts.

use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use crate::{
    config::{Config, LaunchOptions},
    settings::{self, Values},
};

const PACKAGE: &str = "virage-v1.1.1-headless-win-x64";
const PACKAGE_URL: &str =
    "https://github.com/VIrage-bench/VIrage/releases/download/v1.1.1/virage-v1.1.1-headless-win-x64.zip";
// From the release's own SHA256SUMS. PortWatch refuses any other DLL.
const PACKAGE_SHA256: &str = "f40fad8390513efa2aa9063183c0e9fbace63ae14910a0535cf532b4d47d33f8";
const DLL_SHA256: &str = "f40a2ab1c1df9d802b08ce820a8ff5a18c9a59cacd24ef802b3eea61f700b4b8";
const DOWNLOAD_LIMIT: u64 = 64 * 1024 * 1024;
/// Making every shader on a cold start can take long.
const LIMIT: Duration = Duration::from_secs(90 * 60);

const CLOSED: &str = "The game closed before the recording was done. Details are in the recording's folder.";
/// A second instance of this program started so plays the native engine's part.
#[cfg(windows)]
const NATIVE_ARG: &str = "portwatch-native";
/// In the recording's folder: why the native engine did not start.
#[cfg(windows)]
const NATIVE_WHY: &str = "native-not-started.txt";
/// What [`environment`] says of the mods goes before the player's choice.
const OURS: [&str; 6] = ["LARP_MODS_DIR", "LARP_MODS_DIR_ONLY", "LARP_NO_MODS", "LARP_XESS_FG", "LARP_PERF_OVERLAY", NOTE];

/// The file whose line the figures' panel in the game shows (`larp_overlay::recording`).
const NOTE: &str = "LARP_RECORDING_NOTE";
/// What one flight takes with the wait before it. Not measured: a flight is 60 s, and the wait depends on the PC.
const FLIGHT: u64 = 75;

const NOT_LOADED: &str = "VIrage did not load in the game.";

/// What the page shows of a running recording.
#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    active: bool,
    /// "", "download", "start", "pass1" or "pass2".
    stage: &'static str,
    /// There is an earlier recording to open.
    last: bool,
}

#[derive(Default)]
pub struct Control {
    active: AtomicBool,
    stage: Mutex<&'static str>,
    cancel: Mutex<CancellationToken>,
}

/// Ends the recording however `record` returns.
pub struct Active<'a>(&'a Control);

impl Drop for Active<'_> {
    fn drop(&mut self) {
        self.0.set("");
        self.0.active.store(false, Ordering::Release);
    }
}

impl Control {
    pub fn begin(&self) -> (Active<'_>, CancellationToken) {
        let token = CancellationToken::new();
        *self.cancel.lock().unwrap_or_else(|e| e.into_inner()) = token.clone();
        self.active.store(true, Ordering::Release);
        (Active(self), token)
    }

    pub fn stop(&self) {
        self.cancel.lock().unwrap_or_else(|e| e.into_inner()).cancel();
    }

    fn set(&self, stage: &'static str) {
        *self.stage.lock().unwrap_or_else(|e| e.into_inner()) = stage;
    }

    pub fn status(&self, base: &Path) -> Status {
        Status {
            active: self.active.load(Ordering::Acquire),
            stage: *self.stage.lock().unwrap_or_else(|e| e.into_inner()),
            last: last(base, true).is_some(),
        }
    }
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recording {
    average: f64,
    low: f64,
}

fn home(base: &Path) -> PathBuf {
    base.join("portwatch")
}

/// The folder of the newest recording: of a finished one, or of any.
pub fn last(base: &Path, finished: bool) -> Option<PathBuf> {
    fs::read_dir(home(base).join("recordings"))
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|dir| !finished && dir.is_dir() || dir.join(ZIP).is_file())
        .max()
}

const ZIP: &str = "Beddie-PortWatch.zip";

fn sha256(path: &Path) -> Option<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut File::open(path).ok()?, &mut hash).ok()?;
    Some(format!("{:x}", hash.finalize()))
}

/// The official DLL with what it reads beside it.
fn complete(mods: &Path) -> bool {
    mods.join("VIrage.ini").is_file()
        && mods.join("tracks/virage-reference.toml").is_file()
        && mods.join("tracks/zones/vice-city-downtown-1.toml").is_file()
        && sha256(&mods.join("VIrage.asi")).as_deref() == Some(DLL_SHA256)
}

fn package_redirect(from: &[reqwest::Url], to: &reqwest::Url) -> bool {
    matches!(from, [first] if first.as_str() == PACKAGE_URL)
        && to.scheme() == "https"
        && to.host_str() == Some("release-assets.githubusercontent.com")
}

/// The package's mods folder, downloaded and checked the first time. None if
/// it was cancelled.
fn install(base: &Path, cancel: &CancellationToken) -> Result<Option<PathBuf>> {
    let home = home(base);
    let installed = home.join(PACKAGE);
    if complete(&installed.join("mods")) {
        return Ok(Some(installed.join("mods")));
    }
    fs::create_dir_all(&home)?;
    let client = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if package_redirect(attempt.previous(), attempt.url()) {
                attempt.follow()
            } else {
                attempt.error("Unexpected VIrage package redirect")
            }
        }))
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(30))
        .user_agent(format!("Beddie-Launcher/{}", crate::updater::CURRENT_VERSION))
        .build()?;
    let transfer = async {
        let mut response = client.get(PACKAGE_URL).send().await?.error_for_status()?;
        let mut archive = tempfile::tempfile_in(&home)?;
        let (mut hash, mut bytes) = (Sha256::new(), 0u64);
        while let Some(chunk) = response.chunk().await? {
            bytes += chunk.len() as u64;
            ensure!(bytes <= DOWNLOAD_LIMIT, "The VIrage archive is too large");
            hash.update(&chunk);
            archive.write_all(&chunk)?;
        }
        let actual = format!("{:x}", hash.finalize());
        ensure!(actual == PACKAGE_SHA256, "SHA-256 mismatch for {PACKAGE}. Expected {PACKAGE_SHA256}, received {actual}");
        archive.seek(SeekFrom::Start(0))?;
        Ok::<_, anyhow::Error>(archive)
    };
    let Some(archive) = tauri::async_runtime::block_on(cancel.run_until_cancelled(transfer)) else {
        return Ok(None);
    };
    unpack(archive.context("Downloading VIrage")?, &home)?;
    Ok(Some(installed.join("mods")))
}

fn unpack(archive: File, home: &Path) -> Result<()> {
    let staging = tempfile::tempdir_in(home)?;
    zip::ZipArchive::new(archive)?.extract(staging.path())?;
    let unpacked = staging.path().join(PACKAGE);
    ensure!(complete(&unpacked.join("mods")), "The VIrage archive is incomplete");
    let installed = home.join(PACKAGE);
    // Only this launcher writes there: a damaged copy goes out whole.
    if installed.exists() {
        fs::remove_dir_all(&installed).with_context(|| format!("Removing {}", installed.display()))?;
    }
    fs::rename(unpacked, &installed)?;
    Ok(())
}

/// PortWatch's Series S test: 1280x720 drawn, 1920x1080 shown, ray tracing on,
/// no generated frame and the highest frame rate limit there is. Of the player's own choices only
/// the upscaler stays, and what belongs to this PC: the result is Beddie's, not
/// one tuned set of options.
fn plan(config: &Config, data: &Path) -> Result<(Config, Values)> {
    let own = settings::load(&config.paths.data_dir).unwrap_or_default();
    let upscaler = own.get("upscaler").map(String::as_str).filter(|u| ["dlss", "fsr", "xess"].contains(u));
    let mut values: Values = [
        ("frame_generation", "off"),
        ("frame_warp", "off"),
        ("frame_rate", "120"),
        ("frame_pacing", "off"),
        ("motion_blur", "off"),
        ("rt_directional_shadows", "low"),
        ("rt_local_shadows", "low"),
        ("hdr", "off"),
        // PortWatch wants the numbers to be seen in VIrage's pictures.
        ("perf_overlay", "full"),
        ("upscaler", upscaler.unwrap_or("off")),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect();
    if upscaler.is_some() {
        values.insert("upscaler_mode".into(), "quality".into());
    }
    let mut config = config.clone();
    config.launch = LaunchOptions {
        console: "series-s".into(),
        resolution: "1920x1080".into(),
        vsync: false,
        ultrawide: false,
        safe_start: false,
        ..LaunchOptions::default().with_local_from(&config.launch)
    };
    config.paths.data_dir = data.to_owned();
    config.paths.mods_dir = PathBuf::new();
    config.validate()?;
    settings::save(data, &values)?;
    Ok((config, values))
}

/// What VIrage and the core read from the game's environment.
fn environment(game: &mut Command, mods: &Path, session: &Path, manifest: &Path, note: &Path) {
    // A shell's own VIrage or upscaler variables would change the test.
    for (name, _) in std::env::vars_os() {
        let upper = name.to_string_lossy().to_ascii_uppercase();
        if ["VIRAGE_", "BENCHFLIGHT_", "BENCHMARK_"].iter().any(|prefix| upper.starts_with(prefix)) {
            game.env_remove(name);
        }
    }
    game.env("LARP_MODS_DIR", mods)
        .env("LARP_MODS_DIR_ONLY", "1")
        .env_remove("LARP_NO_MODS")
        .env("LARP_XESS_FG", "0")
        .env("VIRAGE_AUTO", "1")
        .env("VIRAGE_EXIT", "1")
        .env("VIRAGE_PRESET", "portwatch-series-s")
        .env("VIRAGE_ROUTE", "tracks/virage-reference.toml")
        .env("VIRAGE_RUNS", "1")
        .env("VIRAGE_WARMUP_RUNS", "1")
        .env("VIRAGE_SERIES_DIR", session)
        .env("BENCHMARK_RUN_DIR", session)
        .env("BENCHMARK_PORT_MANIFEST", manifest)
        // (PortWatch wants the frame rate on its pictures, and the native engine does not know "full".)
        .env("LARP_PERF_OVERLAY", "1")
        .env(NOTE, note);
}

/// The folder of pass `number`, once VIrage has made it.
fn pass(session: &Path, number: u8) -> Option<PathBuf> {
    let prefix = format!("pass_{number:02}");
    fs::read_dir(session)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.is_dir() && path.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&prefix)))
}

/// The second pass is whole and VIrage has gone on to the third.
fn enough(session: &Path) -> bool {
    pass(session, 3).is_some() && pass(session, 2).is_some_and(|dir| dir.join("series_summary.json").is_file())
}

/// How many of the four flights are over: a prewarm and a measured one at each of the two places. None: the game still loads.
fn flights(session: &Path) -> Option<u8> {
    let warm = |dir: &Path| u8::from(dir.join("prewarm.json").is_file());
    match (pass(session, 1), pass(session, 2)) {
        (_, Some(second)) => Some(2 + warm(&second)),
        (Some(first), None) => Some(warm(&first)),
        (None, None) => None,
    }
}

/// The line in the game: the place, and about how long it still takes. It changes every ten seconds only, so that
/// hardly anything is drawn anew for it. `since`: seconds since the flight began.
fn note(flight: u8, since: u64) -> String {
    let left = u64::from(3 - flight.min(3)) * FLIGHT + FLIGHT.saturating_sub(since).max(10);
    let left = left.div_ceil(10) * 10;
    format!("PortWatch {}/2  ~{}:{:02}", flight / 2 + 1, left / 60, left % 60)
}

/// The numbers of the measured run, or why PortWatch would refuse it.
fn check(dir: &Path) -> Result<Recording> {
    let run: Value = serde_json::from_slice(&fs::read(dir.join("run_01.json"))?)?;
    ensure!(dir.join("run_01.csv").is_file(), "{CLOSED}");
    let text = |at: &str| run.pointer(at).and_then(Value::as_str).unwrap_or("?").to_owned();
    ensure!(run["valid"] == true, "The recording can't be used: {}", text("/invalid_reason"));
    ensure!(
        run.pointer("/settings/compliance/rated") == Some(&Value::Bool(true)),
        "The recording can't be used: {}",
        text("/settings/seal")
    );
    let number = |at: &str| run.get(at).and_then(Value::as_f64).context("The VIrage report has no frame rate");
    Ok(Recording { average: number("avg_fps")?, low: number("low_1pct_avg_fps")? })
}

/// The pass's numbers and pictures, as PortWatch's form takes them.
fn pack(dir: &Path, to: &Path) -> Result<()> {
    let name = dir.file_name().context("Invalid pass folder")?.to_string_lossy().into_owned();
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        let wanted = path.extension().is_some_and(|e| ["json", "csv", "png"].iter().any(|w| e.eq_ignore_ascii_case(w)));
        if wanted && path.is_file() {
            files.insert(entry.file_name().to_string_lossy().into_owned(), path);
        }
    }
    let parent = to.parent().context("Invalid recording folder")?;
    let mut writer = zip::ZipWriter::new(tempfile::NamedTempFile::new_in(parent)?);
    for (file, path) in files {
        writer.start_file(format!("{name}/{file}"), zip::write::SimpleFileOptions::default())?;
        let mut data = Vec::new();
        File::open(path)?.read_to_end(&mut data)?;
        writer.write_all(&data)?;
    }
    writer.finish()?.persist(to)?;
    Ok(())
}

fn manifest(values: &Values, native: bool) -> Value {
    let mut settings: BTreeMap<&str, &str> = values.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    settings.insert("console", "series-s");
    settings.insert("resolution", "1920x1080");
    json!({
        "schema_version": 1,
        "port": "beddie-port",
        "version": crate::updater::CURRENT_VERSION,
        "settings": settings,
        "info": { "engine": if native { "native".to_owned() } else { format!("classic {}", crate::updater::ENGINE_VERSION) } },
    })
}

/// The native engine's start stays in the process that asks for it until the
/// game is over, so a recording has one of its own: `supervise` can end it
/// with all it started. `plan` holds the recording's own configuration.
#[cfg(windows)]
fn native_command(config: &Config, plan: &Path, folder: &Path) -> Result<Command> {
    settings::atomic_write(plan, &serde_json::to_vec(config)?)?;
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg(NATIVE_ARG)
        .args([plan, folder])
        .env(crate::native::ENGINE, "native")
        // Its log is `game-native.log` beside this one.
        .env("LARP_LOG_FILE", folder.join("game.log"));
    Ok(command)
}

fn keep_ours(env: &mut Vec<(std::ffi::OsString, Option<std::ffi::OsString>)>) {
    env.retain(|(name, _)| !OURS.iter().any(|ours| name.eq_ignore_ascii_case(ours)));
}

/// The other side of [`native_command`]. Some(code): this start was one.
#[cfg(windows)]
pub fn subcommand() -> Option<i32> {
    use crate::native;
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [name, plan, folder] = arguments.as_slice() else { return None };
    if name.as_os_str() != NATIVE_ARG {
        return None;
    }
    let play = || -> Result<i32> {
        let config: Config = serde_json::from_slice(&fs::read(plan)?)?;
        let game = config.paths.game_dir.join("game_scarlett_master.exe");
        let (data, cache) = (config.paths.data_dir.clone(), config.paths.cache_dir.clone());
        let launch = config.launch.clone();
        let mut given = crate::process::native_launch(config);
        keep_ours(&mut given.env);
        Ok(match native::start(&native::Run::from_launcher(&game, &launch, &given), &data, &cache, folder) {
            native::Start::Over(code) => code,
            // No recording of the other engine under this one's name.
            native::Start::Classic => match native::last_why() {
                Some(why) => anyhow::bail!(why),
                None => 0,
            },
        })
    };
    Some(play().unwrap_or_else(|why| {
        let _ = fs::write(folder.join(NATIVE_WHY), format!("{why:#}"));
        1
    }))
}

/// Records and packs one test. None if the player stopped it.
#[cfg(windows)]
pub fn record(base: &Path, config: &Config, native: bool, control: &Control, cancel: &CancellationToken) -> Result<Option<Recording>> {
    config.validate()?;
    control.set("download");
    // Ordinary Win32 paths: the DLL wants a local drive's.
    let base = std::path::absolute(base)?;
    let Some(mods) = install(&base, cancel)? else { return Ok(None) };
    control.set("start");
    let started = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let folder = home(&base).join("recordings").join(started.to_string());
    let session = folder.join("session");
    fs::create_dir_all(&session)?;
    let data = tempfile::tempdir_in(home(&base))?;
    // How this PC's card gives its memory: the recording's own settings do not say it.
    let cvv = native && crate::native::cvv(&config.paths.data_dir);
    let (config, values) = plan(config, data.path())?;
    let port = folder.join("port.json");
    settings::atomic_write(&port, &serde_json::to_vec_pretty(&manifest(&values, native))?)?;
    let mut game = if native {
        native_command(&config, &data.path().join("portwatch-plan.json"), &folder)?
    } else {
        crate::process::benchmark_command(config)?
    };
    if cvv {
        game.env("LARP_CVV", "1");
    }
    let line = data.path().join("portwatch-note.txt");
    environment(&mut game, &mods, &session, &port, &line);
    game.stdin(std::process::Stdio::null())
        .stdout(File::create(folder.join(if native { "start.log" } else { "game.log" }))?)
        .stderr(File::create(folder.join("game-errors.log"))?);
    let begun = std::time::Instant::now();
    let mut late = false;
    let (mut flight, mut said) = ((None, begun), String::new());
    let ended = crate::benchmark::supervise(game, cancel, || {
        control.set(if pass(&session, 2).is_some() {
            "pass2"
        } else if pass(&session, 1).is_some() {
            "pass1"
        } else {
            "start"
        });
        let now = flights(&session);
        if now != flight.0 {
            flight = (now, std::time::Instant::now());
        }
        let text = now.map(|n| note(n, flight.1.elapsed().as_secs())).unwrap_or_default();
        // (Without it the recording is as good.)
        if text != said && settings::atomic_write(&line, text.as_bytes()).is_ok() {
            said = text;
        }
        late = begun.elapsed() > LIMIT;
        late || enough(&session)
    });
    if cancel.is_cancelled() {
        return Ok(None);
    }
    let done = pass(&session, 2).filter(|dir| dir.join("series_summary.json").is_file());
    let Some(dir) = done else {
        if let Ok(why) = fs::read_to_string(folder.join(NATIVE_WHY)) {
            anyhow::bail!("The native engine could not start: {why}");
        }
        // The player left the native engine's own preparation window.
        if native && !folder.join("game-native.log").is_file() && ended.is_ok() {
            return Ok(None);
        }
        ensure!(session.join("virage-loaded.txt").is_file(), "{NOT_LOADED}");
        ensure!(!late, "The recording took too long.");
        return Err(anyhow::anyhow!(match ended {
            Ok(()) => CLOSED.to_owned(),
            Err(error) => format!("{CLOSED} ({error:#})"),
        }));
    };
    let recording = check(&dir)?;
    pack(&dir, &folder.join(ZIP))?;
    Ok(Some(recording))
}

#[cfg(not(windows))]
pub fn record(_: &Path, _: &Config, _: bool, _: &Control, _: &CancellationToken) -> Result<Option<Recording>> {
    anyhow::bail!("VIrage requires Windows");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, file: &str, text: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(file), text).unwrap();
    }

    #[test]
    fn only_githubs_own_download_host_is_followed() {
        let first = [reqwest::Url::parse(PACKAGE_URL).unwrap()];
        let to = |url: &str| reqwest::Url::parse(url).unwrap();
        assert!(package_redirect(&first, &to("https://release-assets.githubusercontent.com/x/1?sig=2")));
        assert!(!package_redirect(&first, &to("http://release-assets.githubusercontent.com/x/1")));
        assert!(!package_redirect(&first, &to("https://release-assets.githubusercontent.com.example.org/x")));
        assert!(!package_redirect(&[to("https://example.org/")], &to("https://release-assets.githubusercontent.com/x")));
    }

    #[test]
    fn the_test_uses_portwatchs_settings_and_leaves_the_players_alone() {
        let root = tempfile::tempdir().unwrap();
        let player = root.path().join("player");
        let text = "upscaler = fsr\nupscaler_mode = performance\nframe_generation = 2x\ntexture_detail = 2 levels down\n";
        settings::atomic_write(&settings::path(&player), text.as_bytes()).unwrap();
        let mut config = Config::default();
        config.paths.data_dir = player.clone();
        config.paths.mods_dir = root.path().join("mods");
        config.launch.console = "series-x".into();
        config.launch.safe_start = true;
        config.launch.disable_native_mods = true;
        let data = root.path().join("data");
        let (planned, _) = plan(&config, &data).unwrap();
        assert_eq!(fs::read_to_string(settings::path(&player)).unwrap(), text);
        let saved = settings::load(&data).unwrap();
        for (key, value) in [
            ("upscaler", "fsr"),
            ("upscaler_mode", "quality"),
            ("frame_generation", "off"),
            ("motion_blur", "off"),
            ("rt_directional_shadows", "low"),
            ("rt_local_shadows", "low"),
            ("frame_rate", "120"),
        ] {
            assert_eq!(saved.get(key).map(String::as_str), Some(value), "{key}");
        }
        assert!(!saved.contains_key("texture_detail"));
        assert_eq!((planned.launch.console.as_str(), planned.launch.resolution.as_str()), ("series-s", "1920x1080"));
        assert!(!planned.launch.safe_start);
        assert_eq!(planned.paths.data_dir, data);
        // Without an upscaler of the player's, the game's own: 67% at 1080p.
        config.paths.data_dir = root.path().join("new");
        let (_, values) = plan(&config, &root.path().join("data2")).unwrap();
        assert_eq!(values["upscaler"], "off");
        assert!(!values.contains_key("upscaler_mode"));
    }

    #[test]
    fn the_game_gets_the_preset_and_virages_mod_alone() {
        let mut game = Command::new("vodka.exe");
        game.env("LARP_NO_MODS", "1").env("LARP_MODS_DIR", "player");
        environment(&mut game, Path::new("mods"), Path::new("session"), Path::new("port.json"), Path::new("note.txt"));
        let of = |name: &str| game.get_envs().find(|(k, _)| *k == name).and_then(|(_, v)| v).and_then(|v| v.to_str());
        assert_eq!(of("VIRAGE_PRESET"), Some("portwatch-series-s"));
        assert_eq!((of("VIRAGE_AUTO"), of("VIRAGE_EXIT")), (Some("1"), Some("1")));
        assert_eq!((of("LARP_MODS_DIR"), of("LARP_MODS_DIR_ONLY")), (Some("mods"), Some("1")));
        assert_eq!((of("LARP_NO_MODS"), of("LARP_XESS_FG")), (None, Some("0")));
        assert_eq!((of("LARP_PERF_OVERLAY"), of(NOTE)), (Some("1"), Some("note.txt")));
    }

    #[test]
    fn the_line_in_the_game_counts_down_over_both_places() {
        let root = tempfile::tempdir().unwrap();
        let (first, second) = (root.path().join("pass_01_a"), root.path().join("pass_02_b"));
        assert_eq!(flights(root.path()), None);
        fs::create_dir(&first).unwrap();
        assert_eq!(flights(root.path()), Some(0));
        write(&first, "prewarm.json", "{}");
        assert_eq!(flights(root.path()), Some(1));
        fs::create_dir(&second).unwrap();
        assert_eq!(flights(root.path()), Some(2));
        write(&second, "prewarm.json", "{}");
        assert_eq!(flights(root.path()), Some(3));

        assert_eq!(note(0, 0), "PortWatch 1/2  ~5:00");
        assert_eq!(note(1, 0), "PortWatch 1/2  ~3:50");
        assert_eq!(note(2, 30), "PortWatch 2/2  ~2:00");
        // A slow PC: it waits, and never says that it is over.
        assert_eq!(note(3, 900), "PortWatch 2/2  ~0:10");
        // What the game takes of it (`larp_overlay::recording`).
        assert!((0..4).all(|n| (0..200).all(|s| note(n, s).len() <= 32)));
        let lines: std::collections::BTreeSet<_> = (0..60).map(|s| note(3, s)).collect();
        assert!(lines.len() <= 7, "{lines:?}");
    }

    #[test]
    fn the_players_mods_do_not_come_back_with_the_native_engine() {
        let pair = |name: &str| (name.into(), Some("1".into()));
        let mut env = vec![pair("LARP_MODS_DIR"), pair("LARP_NO_MODS"), pair("larp_xess_fg"), pair("LARP_CONSOLE")];
        keep_ours(&mut env);
        assert_eq!(env, [pair("LARP_CONSOLE")]);
        let values = Values::new();
        assert_eq!(manifest(&values, true)["info"]["engine"], "native");
        assert!(manifest(&values, false)["info"]["engine"].as_str().unwrap().starts_with("classic "));
    }

    #[cfg(windows)]
    #[test]
    fn the_native_part_gets_the_plan_whole_and_its_own_log() {
        let root = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        config.launch.console = "series-s".into();
        let plan = root.path().join("plan.json");
        let command = native_command(&config, &plan, root.path()).unwrap();
        assert_eq!(command.get_args().collect::<Vec<_>>(), [NATIVE_ARG.as_ref(), plan.as_os_str(), root.path().as_os_str()]);
        assert_eq!(serde_json::from_slice::<Config>(&fs::read(&plan).unwrap()).unwrap(), config);
        let log = command.get_envs().find(|(name, _)| *name == "LARP_LOG_FILE").unwrap().1.unwrap();
        assert_eq!(Path::new(log), root.path().join("game.log"));
    }

    #[test]
    fn the_game_closes_only_when_the_third_pass_starts_after_a_whole_second() {
        let root = tempfile::tempdir().unwrap();
        let session = root.path();
        fs::create_dir(session.join("pass_02_zones-vice-city-downtown-1")).unwrap();
        assert!(!enough(session));
        fs::create_dir(session.join("pass_03_x")).unwrap();
        assert!(!enough(session));
        write(&session.join("pass_02_zones-vice-city-downtown-1"), "series_summary.json", "{}");
        assert!(enough(session));
        fs::remove_dir(session.join("pass_03_x")).unwrap();
        assert!(!enough(session));
    }

    #[test]
    fn a_run_portwatch_would_refuse_says_why_and_a_good_one_is_packed() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("pass_02_x");
        write(&dir, "run_01.csv", "a,b\n");
        write(&dir, "run_01.json", r#"{"valid":true,"settings":{"seal":"CUSTOM (NON-COMPLIANT: motion blur on)","compliance":{"rated":false}}}"#);
        assert!(check(&dir).unwrap_err().to_string().contains("motion blur on"));
        write(&dir, "run_01.json", r#"{"valid":false,"invalid_reason":"streaming stall"}"#);
        assert!(check(&dir).unwrap_err().to_string().contains("streaming stall"));
        write(&dir, "run_01.json", r#"{"valid":true,"avg_fps":31.5,"low_1pct_avg_fps":22.0,"settings":{"compliance":{"rated":true}}}"#);
        assert_eq!(check(&dir).unwrap(), Recording { average: 31.5, low: 22.0 });
        write(&dir, "series_summary.json", "{}");
        write(&dir, "run_01_snap_01.png", "png");
        write(&dir, "notes.log", "private");
        let recording = home(root.path()).join("recordings/7");
        fs::create_dir_all(&recording).unwrap();
        assert_eq!((last(root.path(), true), last(root.path(), false)), (None, Some(recording.clone())));
        pack(&dir, &recording.join(ZIP)).unwrap();
        assert_eq!(last(root.path(), true), Some(recording.clone()));
        let archive = zip::ZipArchive::new(File::open(recording.join(ZIP)).unwrap()).unwrap();
        let mut names: Vec<_> = archive.file_names().map(str::to_owned).collect();
        names.sort();
        assert_eq!(names, ["pass_02_x/run_01.csv", "pass_02_x/run_01.json", "pass_02_x/run_01_snap_01.png", "pass_02_x/series_summary.json"]);
    }

    /// With the official archive at hand (BEDDIE_VIRAGE_ZIP): its hash, its DLL
    /// and the way it is unpacked, over a damaged copy too.
    #[test]
    fn the_official_archive_unpacks_whole() {
        let Some(zip) = std::env::var_os("BEDDIE_VIRAGE_ZIP") else { return };
        assert_eq!(sha256(Path::new(&zip)).as_deref(), Some(PACKAGE_SHA256));
        let root = tempfile::tempdir().unwrap();
        let mods = root.path().join(PACKAGE).join("mods");
        write(&mods, "VIrage.asi", "damaged");
        assert!(!complete(&mods));
        unpack(File::open(zip).unwrap(), root.path()).unwrap();
        assert!(complete(&mods));
    }
}
