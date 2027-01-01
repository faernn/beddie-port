use super::*;
use std::ffi::OsString;

pub(super) const RAW_MOUSE_THREAD: &str = "LARP_MOUSE_RAW_THREAD";

/// The ray tracing mode every launch passes as `LARP_RT`, whatever the stored
/// `launch.rt` says (the config loader normalizes it to this too). PC Setup
/// reads it to describe the mode the game actually runs with.
pub(crate) const LAUNCH_RT: &str = "hardware";

// A manual uninstall can leave the backup and INI beside the restored
// loader. Only read contents when the two nonempty files are the same size.
pub(super) fn different_loaders(game_dir: &Path) -> std::io::Result<bool> {
    let original = game_dir.join("amd_fidelityfx_loader_xbox_original.dll");
    let active = game_dir.join("amd_fidelityfx_loader_xbox.dll");
    let (a, b) = (original.metadata()?, active.metadata()?);
    if !a.is_file() || !b.is_file() || a.len() == 0 || b.len() == 0 {
        return Ok(false);
    }
    if a.len() != b.len() {
        return Ok(true);
    }
    let (mut original, mut active) = (File::open(original)?, File::open(active)?);
    let (mut left, mut right) = ([0; 8192], [0; 8192]);
    let mut remaining = a.len();
    while remaining > 0 {
        let n = remaining.min(left.len() as u64) as usize;
        original.read_exact(&mut left[..n])?;
        active.read_exact(&mut right[..n])?;
        if left[..n] != right[..n] {
            return Ok(true);
        }
        remaining -= n as u64;
    }
    Ok(false)
}

/// TrueKeys needs WM_INPUT on the game window (#250). Its INI can survive an
/// uninstall, and the original loader may have been renamed before the replacement
/// was installed. Require all three files before changing the Play child.
pub(super) fn apply_truekeys_compat(
    child: &mut Command,
    kind: Kind,
    game_dir: &Path,
    user_value: Option<&std::ffi::OsStr>,
) -> bool {
    if kind != Kind::Play || user_value.is_some() || game_dir.as_os_str().is_empty() {
        return false;
    }
    if !game_dir.join("truekeys.ini").is_file() || !different_loaders(game_dir).unwrap_or(false) {
        return false;
    }
    child.env(RAW_MOUSE_THREAD, "0");
    true
}

pub(super) fn overlay_theme_env(theme: &config::Theme) -> String {
    let mut parts = Vec::with_capacity(1 + theme.colors.len());
    // Beddie: the panels wear the approved black (siyah) whatever the launcher's own look;
    // the player's colour overrides still ride along.
    parts.push("siyah".to_string());
    for (key, value) in &theme.colors {
        parts.push(format!("{key}={value}"));
    }
    parts.join(";")
}

/// The `LARP_*` variables `prepare_command` sets (or leaves unset on purpose) from the
/// launcher's settings. The settings page's own launch keys (`SETTINGS` entries with an `env`,
/// such as `LARP_RESOLUTION`) are managed too, through [`is_managed_larp_env`].
#[cfg(windows)]
pub(super) const MANAGED_LARP_ENV_KEYS: &[&str] = &[
    "LARP_LOG",
    "LARP_GAME_DIR",
    "LARP_CACHE_DIR",
    "LARP_SHADER_REPLACE",
    "LARP_DATA_DIR",
    "LARP_DLSS_PATH",
    "LARP_FSR_PATH",
    "LARP_XESS_PATH",
    "LARP_STREAMLINE_DIR",
    "LARP_MNK_BINDINGS",
    "LARP_OVERLAY_THEME",
    "LARP_OVERLAY_LANG",
    "LARP_XESS_FG",
    "LARP_MFG_UNLOCKER",
    "LARP_DLSS_PRESET",
    "LARP_RR_PRESET",
    "LARP_DLSS_INT8",
    "LARP_DLSS_INT8_DIR",
    "LARP_DLSS_INT8_FG",
    "LARP_OWNED",
    "LARP_RT",
    "LARP_SUBRENDER_WORKERS",
    "LARP_LAZY_PIPELINES",
    "LARP_HIDE_PIPELINE_BANNER",
    "LARP_GAME_LANGUAGE",
    "LARP_ULTRAWIDE",
    "LARP_MODS_DIR",
    "LARP_NO_LETTERBOX",
    "LARP_NO_TEARING",
    "LARP_VSYNC",
    "LARP_ASYNC_COMPUTE",
    "LARP_WEATHER_FIX",
    "LARP_RAIN_FIX",
    "LARP_DS_TRIGGERS",
    "LARP_DS_HAPTICS",
    "LARP_DS_TRIGGER_STRENGTH",
    "LARP_DS_LIGHTBAR",
    "LARP_MIP_BIAS",
    "LARP_KEPT_MIPS_MB",
    "LARP_DSTORAGE_CACHE_GB",
    "LARP_DISPLAY",
];

/// A `LARP_*` variable (its name in upper case) the launcher owns: cleared before each launch
/// so a value from an earlier run or the launcher's own environment cannot leak into this one.
/// Any other `LARP_*` variable is a user's diagnostic or tuning override and passes through.
#[cfg(windows)]
pub(crate) fn is_managed_larp_env(upper_name: &str) -> bool {
    MANAGED_LARP_ENV_KEYS.contains(&upper_name)
        || SETTINGS
            .iter()
            .filter_map(|def| def.env)
            .any(|key| key.eq_ignore_ascii_case(upper_name))
}

pub(super) const NATIVE_MODS_OVERRIDE: &str = "LARP_NO_MODS";

/// The Mods page's choice: all off, or the extra folder, if there is one.
fn mods_env(config: &Config) -> Option<(&'static str, OsString)> {
    if config.launch.disable_native_mods {
        return Some((NATIVE_MODS_OVERRIDE, "1".into()));
    }
    let dir = crate::mods::extra_dir(config).ok().flatten()?;
    Some(("LARP_MODS_DIR", dir.into()))
}

/// What a start of the native engine gets of the player's choices: the same
/// variables and game arguments as the classic engine's start. That program is
/// made to be started with them (Tequila's launcher always did).
#[derive(Default)]
pub(crate) struct NativeLaunch {
    /// `None`: a leftover of this process' own environment, taken away.
    pub(crate) env: Vec<(OsString, Option<OsString>)>,
    pub(crate) arguments: Vec<String>,
    /// The folder of `vodka.exe`, where `mods`, `ultrawide` and proxies lie.
    pub(crate) root: Option<PathBuf>,
    /// Why only the choice of mods goes along, if the rest cannot be read.
    pub(crate) missed: Option<String>,
}

pub(crate) fn native_launch(mut config: Config) -> NativeLaunch {
    let root = config.paths.larp_exe.parent().filter(|dir| dir.is_absolute()).map(Path::to_owned);
    let command = (|| {
        let ctx = LaunchContext::new(&mut config, Kind::Play)?;
        configure_for_vendor(&mut config, Kind::Play, crate::hardware::detect().vendor_id)?;
        let root = root.as_deref().context("No folder of vodka.exe")?;
        planned(&ctx, &config, root, Kind::Play, false)
    })();
    native_launch_of(&config, root, command)
}

fn native_launch_of(config: &Config, root: Option<PathBuf>, command: Result<Command>) -> NativeLaunch {
    match command {
        Ok(command) => NativeLaunch {
            env: command.get_envs().map(|(key, value)| (key.to_owned(), value.map(ToOwned::to_owned))).collect(),
            arguments: command.get_args().skip_while(|arg| *arg != "--").skip(1).map(|arg| arg.to_string_lossy().into_owned()).collect(),
            root,
            missed: None,
        },
        // The native program does without some of what the classic one needs.
        Err(why) => NativeLaunch {
            env: mods_env(config).map(|(key, value)| (key.into(), Some(value))).into_iter().collect(),
            root,
            missed: Some(format!("{why:#}")),
            ..Default::default()
        },
    }
}

#[cfg(all(windows, test))]
mod native_launch_tests {
    use super::*;

    fn value<'a>(given: &'a NativeLaunch, key: &str) -> Option<&'a std::ffi::OsStr> {
        given.env.iter().find(|(name, _)| name == key)?.1.as_deref()
    }

    #[test]
    fn a_native_start_gets_the_mods_and_the_choices_of_a_classic_one() {
        let temp = tempfile::tempdir().unwrap();
        let at = |name: &str| {
            let dir = temp.path().join(name);
            fs::create_dir_all(&dir).unwrap();
            dir
        };
        let (root, game, extra) = (at("launcher"), at("game"), at("my-mods"));
        fs::create_dir_all(root.join("shader-replace")).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                mods_dir: extra.clone(),
                ..Default::default()
            },
            ..Default::default()
        };
        config.launch.ultrawide = true;
        config.launch.skip_intro = true;
        config.launch.weather_fix = true;
        config.launch.small_card = true;
        let of = |config: &Config| native_launch_of(config, Some(root.clone()), prepare_command(config, &root, Kind::Play));
        let given = of(&config);
        assert_eq!(given.missed, None);
        assert_eq!(value(&given, "LARP_MODS_DIR").map(|dir| Path::new(dir).canonicalize().unwrap()), Some(extra.canonicalize().unwrap()));
        assert_eq!(value(&given, NATIVE_MODS_OVERRIDE), None);
        assert_eq!(value(&given, "LARP_ULTRAWIDE"), Some("1".as_ref()));
        assert_eq!(value(&given, "LARP_WEATHER_FIX"), Some("1".as_ref()));
        assert_eq!(value(&given, "LARP_SMALL_CARD"), Some("1".as_ref()));
        assert_eq!(value(&given, "LARP_BEDDIE_NATIVE"), Some("1".as_ref()));
        assert_eq!(given.arguments, ["-skipToIIS"]);
        assert_eq!(value(&given, "LARP_LARGE_CARD"), None);
        config.launch.small_card = false;
        assert_eq!([value(&of(&config), "LARP_SMALL_CARD"), value(&of(&config), "LARP_BEDDIE_NATIVE")], [None; 2]);
        config.launch.large_card = true;
        let given = of(&config);
        assert_eq!([value(&given, "LARP_LARGE_CARD"), value(&given, "LARP_SMALL_CARD")], [Some("1".as_ref()), None]);
        config.launch.large_card = false;
        assert_eq!(value(&of(&config), "LARP_BEDDIE_CLEAN_PICTURE"), None);
        config.launch.clean_picture = true;
        assert_eq!(value(&of(&config), "LARP_BEDDIE_CLEAN_PICTURE"), Some("1".as_ref()));
        config.launch.clean_picture = false;
        assert_eq!(value(&of(&config), "LARP_BEDDIE_FAST_CPU"), None);
        config.launch.fast_cpu = true;
        assert_eq!(value(&of(&config), "LARP_BEDDIE_FAST_CPU"), Some("1".as_ref()));
        config.launch.fast_cpu = false;

        // Without the rest, the choice of mods still goes along.
        let given = native_launch_of(&config, None, Err(anyhow::anyhow!("no folder")));
        assert!(value(&given, "LARP_MODS_DIR").is_some() && given.arguments.is_empty());
        assert_eq!(given.missed.as_deref(), Some("no folder"));

        config.launch.disable_native_mods = true;
        let given = of(&config);
        assert_eq!(value(&given, NATIVE_MODS_OVERRIDE), Some("1".as_ref()));
        assert_eq!(value(&given, "LARP_MODS_DIR"), None);
    }
}

#[cfg(all(windows, test))]
pub(super) fn prepare_command(config: &Config, root: &Path, kind: Kind) -> Result<Command> {
    prepare_command_for_adapter(config, root, kind, std::env::var_os("LARP_WARP").as_deref())
}
#[cfg(all(windows, test))]
pub(super) fn prepare_command_for_adapter(
    config: &Config,
    root: &Path,
    kind: Kind,
    warp: Option<&std::ffi::OsStr>,
) -> Result<Command> {
    prepare_command_for_gpu(config, root, kind, warp, || Some("ampere".into()))
}

#[cfg(all(windows, test))]
pub(super) fn prepare_command_for_gpu(
    config: &Config,
    root: &Path,
    kind: Kind,
    warp: Option<&std::ffi::OsStr>,
    nvidia_arch: fn() -> Option<String>,
) -> Result<Command> {
    build_for_adapter(
        &LaunchContext,
        config,
        root,
        kind,
        true,
        LaunchAdapter {
            warp,
            display: None,
            nvidia_arch,
        },
    )
}

#[cfg(target_os = "linux")]
pub(crate) fn dry_check(mut config: Config) -> Result<String> {
    config.validate()?;
    let ctx = LaunchContext::new(&mut config, Kind::Play)?;
    configure_for_vendor(&mut config, Kind::Play, crate::hardware::detect().vendor_id)?;
    let root = config.paths.larp_exe.parent().unwrap();
    let child = build(
        &ctx,
        &config,
        root,
        Kind::Play,
        ctx.inherited("LARP_WARP"),
        false,
        None,
    )?;
    ctx.preflight(&child, true)
}

pub(super) fn build(
    ctx: &LaunchContext,
    config: &Config,
    root: &Path,
    kind: Kind,
    warp: Option<&std::ffi::OsStr>,
    write: bool,
    display: Option<(u32, u32)>,
) -> Result<Command> {
    build_for_adapter(
        ctx,
        config,
        root,
        kind,
        write,
        LaunchAdapter {
            warp,
            display,
            nvidia_arch: || {
                let hw = crate::hardware::detect();
                (hw.vendor_id == Some(0x10de)).then_some(hw.arch)
            },
        },
    )
}

struct LaunchAdapter<'a> {
    warp: Option<&'a std::ffi::OsStr>,
    display: Option<(u32, u32)>,
    nvidia_arch: fn() -> Option<String>,
}

// Windows normally inherits unmanaged variables without copying them
// onto Command. A wrapped launch uses a captured environment instead.
// Explicit child settings take precedence on either platform.
/// What is for cards of less than 10 GB, in the classic engine and in the native
/// one. A variable the player set by hand comes first, each part's own as well.
fn small_card(child: &mut Command, inherited: impl Fn(&str) -> bool) {
    for key in ["LARP_BEDDIE_NATIVE", "LARP_SMALL_CARD"] {
        if !inherited(key) {
            child.env(key, "1");
        }
    }
}

/// A package made to find out where the card's time goes (`BEDDIE_TEST_TIMES` while it is built) has the native engine write that into its log. No
/// other package does. (Never for the classic engine: a variable it does not know makes it prepare its shaders anew.)
pub(crate) fn card_times(given: &mut NativeLaunch) {
    card_times_of(given, option_env!("BEDDIE_TEST_TIMES"), |key| std::env::var_os(key).is_some());
}

fn card_times_of(given: &mut NativeLaunch, times: Option<&str>, inherited: impl Fn(&str) -> bool) {
    let Some(times) = times else { return };
    // (So many kinds are named that the small ones are too.)
    for (key, value) in [("LARP_PC_RENDER_TIMES", times), ("LARP_PC_RENDER_TIMES_NAMED", "90")] {
        if !inherited(key) && !given.env.iter().any(|(name, _)| name.eq_ignore_ascii_case(key)) {
            given.env.push((key.into(), Some(value.into())));
        }
    }
}

fn audio_defaults(child: &mut Command, inherited: impl Fn(&str) -> bool) {
    for (key, value) in [("LARP_AUDIO_BUFFER_MS", "150"), ("LARP_AUDIO_MMCSS", "1")] {
        let configured = child.get_envs().any(|(name, _)| name.eq_ignore_ascii_case(key));
        if !configured && !inherited(key) {
            child.env(key, value);
        }
    }
}

#[test]
fn the_small_card_mode_leaves_what_a_player_set_by_hand() {
    use std::ffi::OsStr;
    let mut child = Command::new("fixture");
    small_card(&mut child, |key| key == "LARP_SMALL_CARD");
    assert_eq!(child.get_envs().collect::<Vec<_>>(), vec![(OsStr::new("LARP_BEDDIE_NATIVE"), Some(OsStr::new("1")))]);
}

#[test]
fn only_a_package_made_for_it_measures_the_card() {
    let given = |times, by_hand: bool| {
        let mut all = NativeLaunch::default();
        card_times_of(&mut all, times, |_| by_hand);
        all.env
    };
    assert_eq!([given(None, false), given(Some("1"), true)], [vec![], vec![]]);
    let pair = |key: &str, value: &str| (OsString::from(key), Some(OsString::from(value)));
    assert_eq!(given(Some("1"), false), vec![pair("LARP_PC_RENDER_TIMES", "1"), pair("LARP_PC_RENDER_TIMES_NAMED", "90")]);
}

#[test]
fn audio_defaults_fill_only_unset_fields() {
    use std::ffi::OsStr;
    let mut child = Command::new("fixture");
    child.env("LARP_AUDIO_BUFFER_MS", "200");
    audio_defaults(&mut child, |_| false);
    let fields: std::collections::BTreeMap<_, _> = child.get_envs().collect();
    assert_eq!(fields[OsStr::new("LARP_AUDIO_BUFFER_MS")], Some(OsStr::new("200")));
    assert_eq!(fields[OsStr::new("LARP_AUDIO_MMCSS")], Some(OsStr::new("1")));

    let mut child = Command::new("fixture");
    audio_defaults(&mut child, |key| key == "LARP_AUDIO_MMCSS");
    assert_eq!(
        child.get_envs().collect::<Vec<_>>(),
        vec![(OsStr::new("LARP_AUDIO_BUFFER_MS"), Some(OsStr::new("150")))]
    );
}

fn build_for_adapter(
    ctx: &LaunchContext,
    config: &Config,
    root: &Path,
    kind: Kind,
    write: bool,
    adapter: LaunchAdapter<'_>,
) -> Result<Command> {
    let LaunchAdapter {
        warp,
        display,
        nvidia_arch,
    } = adapter;
    let paths = &config.paths;
    config::validate_runner_target(&paths.larp_exe)?;
    if let Some(reason) = crate::cpu::incompatibility(&paths.larp_exe) {
        anyhow::bail!(reason);
    }
    let mut child = ctx.child(config, root, kind);
    child
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    child.env("LARP_LOG", "info").env("NO_COLOR", "1");
    if kind == Kind::Profile {
        return Ok(child);
    }

    #[cfg(windows)]
    config::validate_path("gameDir", &paths.game_dir)?;
    config::validate_path("cacheDir", &paths.cache_dir)?;
    config::validate_path("shaderReplace", &paths.shader_replace)?;

    // Both run and prepare-shaders open this subdirectory. A valid cache
    // root can still contain a file or an inaccessible folder named shaders.
    let shaders = config::writable_dir(&paths.cache_dir.join("shaders"))?;
    if write {
        fs::create_dir_all(&shaders).with_context(|| {
            format!("Creating the shader cache directory: {}", shaders.display())
        })?;
    }
    child
        .env("LARP_GAME_DIR", &paths.game_dir)
        .env("LARP_CACHE_DIR", &paths.cache_dir);
    let shader_replace = crate::pcsetup::resolve_shader_replace_dir(config, root);
    let Some(dir) = shader_replace else {
        #[cfg(target_os = "linux")]
        anyhow::bail!(
            "Missing shader-replace folder. Extract the complete Linux archive or fix Settings → Advanced → Overrides → Shader replacements folder."
        );
        #[cfg(windows)]
        anyhow::bail!(
            "Missing 'shader-replace' folder next to vodka.exe ({}). Extract the full Beddie-win64.zip archive (including the shader-replace folder) into one folder, not just the .exe files.",
            root.join("shader-replace").display()
        );
    };
    child.env("LARP_SHADER_REPLACE", dir);
    let launch = &config.launch;
    if kind == Kind::Shaders {
        // Match the screen effects selected during play without requiring a writable profile.
        if paths.data_dir.is_absolute() {
            child.env("LARP_DATA_DIR", &paths.data_dir);
        }
        // shader_cache::pipeline_host bypasses the offline hardware host for WARP.
        // Keep software validation independent of gameplay's plugin settings.
        if (!crate::platform::WRAPPED && launch.prepare_mode != "balanced")
            || warp.is_some_and(|v| v == "1")
        {
            return Ok(child);
        }
    } else {
        // A moved game folder can leave a stale, automatically saved path (#311).
        // Only a missing file should fall back. Keep reporting invalid or inaccessible paths.
        let saved_bindings = !paths.bindings.as_os_str().is_empty()
            && paths
                .bindings
                .try_exists()
                .context("Checking the key bindings file (Settings → Launcher → Folders → Key bindings file)")?;
        if saved_bindings {
            config::validate_path("bindings", &paths.bindings)
                .context("Key bindings file (Settings → Launcher → Folders → Key bindings file)")?;
        }
        let data = config::data_dir(&paths.data_dir)?;
        child.env("LARP_DATA_DIR", data);
        let bindings_file = if saved_bindings {
            Some(paths.bindings.clone())
        } else if ctx.inherited("LARP_MNK_BINDINGS").is_some() {
            None
        } else if !write {
            Some(crate::bindings::resolve_path(
                Path::new(""),
                &paths.game_dir,
                &paths.data_dir,
                root,
            ))
        } else {
            // A stale saved path falls back just like an unset one (#311).
            crate::bindings::write_resolved(
                Path::new(""),
                &paths.game_dir,
                &paths.data_dir,
                root,
                None,
                |file| {
                    if !file.is_file()
                        && let Err(err) = crate::bindings::create_defaults(file)
                    {
                        // A simultaneous editor save may have created it first.
                        if !file.is_file() {
                            return Err(err);
                        }
                    }
                    Ok(file.to_owned())
                },
            )
            .ok()
        };
        if let Some(bindings) = bindings_file {
            child.env("LARP_MNK_BINDINGS", bindings);
        }
        child.env("LARP_OVERLAY_THEME", overlay_theme_env(&config.theme));
        // The panels over the game know Turkish besides English.
        let language = match config.language.as_str() {
            "auto" => config::system_language().unwrap_or_default(),
            set => set.to_owned(),
        };
        if language.to_ascii_lowercase().starts_with("tr") {
            child.env("LARP_OVERLAY_LANG", "tr");
        }
    }

    // Balanced looks up Play's warm manifest before checking previously drawn shaders.
    // It hashes these environment values, including explicit defaults like LARP_RT.
    // The offline host skips presentation plugins and the title's mod loader.
    let dlss_dir = resolve_runtime_dir(root, &paths.game_dir, "dlss", "nvngx_dlss.dll")
        .unwrap_or_else(|| root.join("dlss"));
    let fsr_dir = resolve_runtime_dir(
        root,
        &paths.game_dir,
        "fsr",
        "amd_fidelityfx_loader_dx12.dll",
    )
    .unwrap_or_else(|| root.join("fsr"));
    let xess_dir = resolve_runtime_dir(root, &paths.game_dir, "xess", "libxess.dll")
        .or_else(|| resolve_runtime_dir(root, &paths.game_dir, "xess", "libxess_fg.dll"))
        .unwrap_or_else(|| root.join("xess"));
    let streamline_dir =
        resolve_runtime_dir(root, &paths.game_dir, "streamline", "sl.interposer.dll");
    child
        .env(
            "LARP_DLSS_PATH",
            ctx.inherited("LARP_DLSS_PATH")
                .unwrap_or(dlss_dir.as_os_str()),
        )
        .env(
            "LARP_FSR_PATH",
            ctx.inherited("LARP_FSR_PATH")
                .unwrap_or(fsr_dir.as_os_str()),
        )
        .env(
            "LARP_XESS_PATH",
            ctx.inherited("LARP_XESS_PATH")
                .unwrap_or(xess_dir.as_os_str()),
        );
    let streamline_dir = ctx
        .inherited("LARP_STREAMLINE_DIR")
        .or_else(|| streamline_dir.as_deref().map(Path::as_os_str));
    if let Some(dir) = streamline_dir {
        child.env("LARP_STREAMLINE_DIR", dir);
    }
    let saved_settings = if paths.data_dir.is_absolute() {
        settings::load(&paths.data_dir).unwrap_or_default()
    } else {
        Values::new()
    };
    let choice = FrameGenChoice::resolve(|key| ctx.inherited(key), &saved_settings);
    if kind == Kind::Play
        && let Some(rate) = choice.xess
    {
        child.env("LARP_XESS_FG", rate.to_string());
    }
    let runtime = dlss_fg_runtime(launch, streamline_dir.is_some(), choice, nvidia_arch);
    let mfg = match resolve_mfg_unlocker(root, &paths.game_dir, launch, runtime) {
        Ok(path) => path,
        // A stale optional DLL path must not block offline preparation.
        Err(error) if kind == Kind::Play => return Err(error),
        Err(_) => None,
    };
    if let Some(ref path) = mfg {
        child.env("LARP_MFG_UNLOCKER", path);
        if write && kind == Kind::Play {
            mark_mfg_menu_seen(root);
        }
    } else if runtime == DlssFg::Int8 {
        child.env("LARP_DLSS_INT8_FG", "1");
    }
    // Only Auto can delegate the display size and other options to uw-options.ini.
    let ultrawide = launch.ultrawide && launch.resolution == DEFAULT;
    let output = if launch.resolution != DEFAULT {
        Some(launch.resolution.as_str())
    } else if ultrawide {
        // Even outside auto_res's bounds, a fixed size in uw-options.ini can apply.
        None
    } else {
        let size = crate::hardware::default_resolution(&launch.console, display);
        (size != crate::hardware::default_resolution(&launch.console, None)).then_some(size)
    };
    if let Some(output) = output {
        let resolution = SETTINGS.iter().find(|def| def.key == "resolution").unwrap();
        child.env(resolution.env.unwrap(), output);
    }
    // The INT8 proxy and Unlocker both hook NGX. Never load them together,
    // including when the user selected INT8 upscaling with Ada 3x/4x.
    if launch.dlss_int8 != "off" && mfg.is_none() {
        let dir = resolve_runtime_dir(root, &paths.game_dir, "dlss-int8", "dlssg_sm86.dll")
            .unwrap_or_else(|| root.join("dlss-int8"));
        child
            .env("LARP_DLSS_INT8", &launch.dlss_int8)
            .env("LARP_DLSS_INT8_DIR", dir);
    }
    child
        .env("LARP_RT", LAUNCH_RT)
        .env("LARP_ULTRAWIDE", if ultrawide { "1" } else { "0" });
    // Safe start (Bogdy's safemode): after a crash the next start keeps to
    // what rarely fails - frame generation and ray tracing off, streamed
    // textures one band below. It stays until a session ends without a
    // crash, or the player turns it off on the Play page.
    if kind == Kind::Play && launch.safe_start {
        child
            .env("LARP_FRAME_GENERATION", "0")
            .env("LARP_RT", "off")
            .env("LARP_TEXTURE_DETAIL", "1");
    }
    // Optional mods never block shader preparation or Play. A missing
    // custom folder is reported in Mods and can be cleared there.
    if kind == Kind::Play || !crate::platform::WRAPPED {
        if let Some((key, value)) = mods_env(config) {
            child.env(key, value);
        }
    }
    if let Some(bias) = launch.mip_bias {
        child.env("LARP_MIP_BIAS", bias.to_string());
    }
    // GPU crash diagnostics: the engine's device-removed data (DRED) switch,
    // set only when on. Not managed: a `LARP_D3D12_DRED` a user set by hand,
    // whatever its value, is a diagnostic override and reaches the game as is.
    let user_details = ctx
        .inherited(gpu_details::SWITCH)
        .map(ToOwned::to_owned)
        .or_else(|| std::env::var_os(gpu_details::SWITCH));
    gpu_details::apply_full(&mut child, launch, user_details.as_deref());
    // Auto inherits both overrides, including a disabled HID reader. Native
    // wins over SDL in the runtime, so reset that preference when requesting
    // SDL. Auto mode still allows HID fallback if SDL cannot open the pad.
    // `LARP_SDL` (`0` keeps SDL3.dll unloaded, for triage of a pad crash) is
    // set by hand and never set or cleared here, as with `LARP_SDL_PATH`:
    // managing it would clear it before every launch.
    match launch.ds_input {
        PlayStationInput::Auto => {}
        PlayStationInput::Native => {
            child
                .env("LARP_DUALSENSE", "native")
                .env("LARP_DS_SDL", "0");
        }
        PlayStationInput::Sdl => {
            child.env("LARP_DUALSENSE", "auto").env("LARP_DS_SDL", "1");
        }
    }
    if !crate::platform::WRAPPED && kind == Kind::Shaders {
        return Ok(child);
    }

    // Keep both hints for F10 toggles and frames where RR falls back to SR.
    // Auto leaves the runtime's driver-aware choice intact. "default" asks NGX.
    if launch.rr_preset != "auto" {
        child.env("LARP_RR_PRESET", &launch.rr_preset);
    }
    if launch.dlss_preset != DEFAULT {
        child.env("LARP_DLSS_PRESET", &launch.dlss_preset);
    }
    let owned = [
        (launch.ultimate_edition, "9PN4LLBR8RCH"),
        (launch.vice_city_pack, "9PLVSSH8849X"),
    ]
    .into_iter()
    .filter_map(|(owned, id)| owned.then_some(id))
    .collect::<Vec<_>>();
    if !owned.is_empty() {
        child.env("LARP_OWNED", owned.join(","));
    }

    if launch.subrender_workers == 0 {
        child.env_remove("LARP_SUBRENDER_WORKERS");
    } else {
        child.env("LARP_SUBRENDER_WORKERS", launch.subrender_workers.to_string());
    }
    child.env("LARP_LAZY_PIPELINES", if launch.lazy_pipelines { "1" } else { "0" });
    if launch.hide_pipeline_banner {
        child.env("LARP_HIDE_PIPELINE_BANNER", "1");
    }
    if !launch.game_language.is_empty() && launch.game_language != "auto" {
        child.env("LARP_GAME_LANGUAGE", &launch.game_language);
    }
    if launch.no_letterbox {
        child.env("LARP_NO_LETTERBOX", "1");
    }
    if !launch.allow_tearing {
        child.env("LARP_NO_TEARING", "1");
    }
    if launch.vsync {
        child.env("LARP_VSYNC", "1");
    }
    if !launch.async_compute {
        child.env("LARP_ASYNC_COMPUTE", "0");
    }
    if kind == Kind::Play && launch.steadier_sound {
        audio_defaults(&mut child, |key| {
            ctx.inherited(key).is_some() || (cfg!(windows) && std::env::var_os(key).is_some())
        });
    }
    if kind == Kind::Play && launch.small_card {
        small_card(&mut child, |key| {
            ctx.inherited(key).is_some() || (cfg!(windows) && std::env::var_os(key).is_some())
        });
    }
    const CLEAN: &str = "LARP_BEDDIE_CLEAN_PICTURE";
    let by_hand = ctx.inherited(CLEAN).is_some() || (cfg!(windows) && std::env::var_os(CLEAN).is_some());
    if kind == Kind::Play && launch.clean_picture && !by_hand {
        child.env(CLEAN, "1");
    }
    const FAST_CPU: &str = "LARP_BEDDIE_FAST_CPU";
    let by_hand = ctx.inherited(FAST_CPU).is_some() || (cfg!(windows) && std::env::var_os(FAST_CPU).is_some());
    if kind == Kind::Play && launch.fast_cpu && !by_hand {
        child.env(FAST_CPU, "1");
    }
    let by_hand = ctx.inherited("LARP_LARGE_CARD").is_some() || (cfg!(windows) && std::env::var_os("LARP_LARGE_CARD").is_some());
    if kind == Kind::Play && launch.large_card && !by_hand {
        child.env("LARP_LARGE_CARD", "1");
    }
    if launch.weather_fix {
        child.env("LARP_WEATHER_FIX", "1");
    } else {
        // The engine's own default is on (Tequila 0.5.0); say so explicitly.
        child.env("LARP_WEATHER_FIX", "0");
    }
    if kind == Kind::Play {
        child.env("LARP_RAIN_FIX", if launch.rain_fix { "1" } else { "0" });
    } else {
        child.env_remove("LARP_RAIN_FIX");
    }
    // DualSense: left unset when on, so they turn on only while a PlayStation
    // pad is connected (`1` would force the PS5 rumble curve on Xbox pads too).
    if !launch.ds_triggers {
        child.env("LARP_DS_TRIGGERS", "0");
    }
    if !launch.ds_haptics {
        child.env("LARP_DS_HAPTICS", "0");
    }
    if matches!(
        launch.ds_trigger_strength.as_str(),
        "strong" | "medium" | "weak" | "off"
    ) {
        child.env("LARP_DS_TRIGGER_STRENGTH", &launch.ds_trigger_strength);
    }
    if launch.ds_lightbar != "dynamic" && !launch.ds_lightbar.is_empty() {
        child.env("LARP_DS_LIGHTBAR", &launch.ds_lightbar);
    }
    if let Some(mb) = launch.kept_mips_mb {
        child.env("LARP_KEPT_MIPS_MB", mb.to_string());
    }
    if let Some(cap) = launch.dstorage_cache_gb {
        child.env("LARP_DSTORAGE_CACHE_GB", cap.to_string());
    }

    if kind == Kind::Shaders {
        return Ok(child);
    }
    // The Linux launcher cannot list the displays, so it has no such choice.
    if cfg!(windows)
        && let Some(display) = crate::displays::launch_value(&launch.game_display)
    {
        child.env("LARP_DISPLAY", display);
    }
    ctx.play(&mut child, config);
    child.args(["--console", &launch.console]);
    for (flag, value) in [
        ("--stream-budget", launch.stream_budget),
        ("--card-budget", launch.card_budget),
    ] {
        if let Some(value) = value {
            child.arg(flag).arg(value.to_string());
        }
    }
    child.arg("--");
    if launch.skip_intro {
        child.arg("-skipToIIS");
    }
    Ok(child)
}

#[cfg(all(windows, test))]
mod sdl_switch_tests {
    use super::*;

    /// `LARP_SDL=0` rules SDL out of a pad crash from the user's own
    /// environment: no input mode sets or removes it, and the launcher does
    /// not clear it as one of its own.
    #[test]
    fn larp_sdl_triage_switch_passes_through_every_input_mode() {
        const KEY: &str = "LARP_SDL";
        assert!(!is_managed_larp_env(KEY), "{KEY} must reach the game when set by hand");
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        for mode in [PlayStationInput::Auto, PlayStationInput::Native, PlayStationInput::Sdl] {
            config.launch.ds_input = mode;
            for kind in [Kind::Play, Kind::Shaders] {
                let child = prepare_command(&config, &root, kind).unwrap();
                assert!(
                    !child.get_envs().any(|(key, _)| key.eq_ignore_ascii_case(KEY)),
                    "{KEY} named by the launch in {mode:?} for {kind:?}"
                );
            }
        }
    }
}
