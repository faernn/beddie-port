//! Whether a card of this PC can draw what the native program asks of it, before anything is made for it: the same questions as the program's own
//! (`native/`'s `render/card.rs`), asked in a process of its own (`tequila native-card`), so that the classic start has no device of ours in it and a
//! driver that fails here ends nobody else. From Darner's `native/card.rs` (GPL-3.0-or-later).

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::Interface;

const CAN: &str = "card: ";
const CANNOT: &str = "no card: ";
const IN_PLACE: &str = "Resizable BAR (is it on in the BIOS?)";
const PATIENCE: Duration = Duration::from_secs(30);
const NVIDIA: u32 = 0x10de;

/// The card the native program would take, with its driver's version. `Err`: there is none, and what each lacks. `cvv`:
/// the native program will ask NVIDIA's driver for the memory the processor writes, where Windows has none.
pub(super) fn ask(cvv: bool) -> Result<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut other = Command::new(std::env::current_exe()?);
    other.arg("native-card").env("LARP_CVV", if cvv { "1" } else { "0" }).env_remove("LARP_LOG_FILE").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    let mut other = other.spawn().context("asking the graphics card")?;
    let began = Instant::now();
    let ended = loop {
        if let Some(ended) = other.try_wait()? {
            break ended;
        }
        if began.elapsed() > PATIENCE {
            let _ = other.kill();
            let _ = other.wait();
            bail!("the graphics card did not say what it can do within {} s", PATIENCE.as_secs());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let mut said = String::new();
    other.stdout.take().context("what the card said")?.read_to_string(&mut said)?;
    read(&said).unwrap_or_else(|| bail!("the graphics card could not be asked ({ended})"))
}

/// What the answer ends with: the kind of card its programs are made for (`larp_pack::Card`, in one word).
const KIND: &str = ", programs for ";

/// The kind of card in what [`ask`] says.
pub(super) fn kind(card: &str) -> &str {
    card.rsplit_once(KIND).map_or("", |c| c.1)
}

/// The kind of a card, as `larp_pack::Card` reads and writes it: its maker, the most lanes of a wave it runs, and what else the translator asks of a
/// card (`larp-gpu`'s `host.rs` tells it the same for the classic renderer).
fn kind_of(said: &DXGI_ADAPTER_DESC1, name: &str, device: &ID3D12Device) -> String {
    let mut waves = D3D12_FEATURE_DATA_D3D12_OPTIONS1::default();
    // SAFETY: a structure of the size the query writes. Where the device does not know it, it stays at nought.
    let known = unsafe { device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS1, (&raw mut waves).cast(), size_of_val(&waves) as u32) }.is_ok();
    let mut small = D3D12_FEATURE_DATA_D3D12_OPTIONS4::default();
    // SAFETY: as above.
    let _ = unsafe { device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS4, (&raw mut small).cast(), size_of_val(&small) as u32) };
    let (nvidia, amd) = (said.VendorId == NVIDIA, said.VendorId == 0x1002);
    let maker = if nvidia { "nvidia" } else if amd { "amd" } else { "other" };
    let mut kind = format!("{maker}-{}", if known { waves.WaveLaneCountMax } else { 32 });
    let also = [
        (small.Native16BitShaderOpsSupported.as_bool(), "+half"),
        (is_blackwell_adapter(nvidia, name), "+blackwell"),
        (amd && rdna2_device(said.DeviceId), "+rdna2"),
        (said.VendorId == 0x1002 && matches!(said.DeviceId, 0x7550 | 0x7590), "+rx9000"),
        (on_wine(), "+wine"),
    ];
    also.iter().filter(|(is, _)| *is).for_each(|(_, word)| kind += word);
    kind
}

fn read(said: &str) -> Option<Result<String>> {
    said.lines().find_map(|line| {
        let can = line.strip_prefix(CAN).map(|card| Ok(card.trim().to_owned()));
        can.or_else(|| line.strip_prefix(CANNOT).map(|why| Err(anyhow::anyhow!("{}", why.trim()))))
    })
}

/// The answer, as the line [`ask`] reads.
pub(crate) fn look() -> String {
    match find() {
        Ok(card) => format!("{CAN}{card}"),
        Err(why) => format!("{CANNOT}{why}"),
    }
}

#[derive(Clone, Copy, Default)]
struct Can {
    model: i32,
    binding: i32,
    tiles: i32,
    mesh: i32,
    rays: i32,
    barriers: bool,
    in_place: bool,
}

impl Can {
    /// (`asks`: NVIDIA's driver is asked for the memory the processor writes, as the program does. Beddie: here already, for the program itself ends with
    /// a message where it says no, and the classic version does not take over.)
    fn of(device: &ID3D12Device, asks: bool) -> Can {
        /// Noughts where the device does not know the group.
        ///
        /// # Safety
        /// `T` is the structure for `group`.
        unsafe fn asked<T: Default>(device: &ID3D12Device, group: D3D12_FEATURE, mut said: T) -> T {
            // SAFETY: the caller's: a structure of the size the query writes.
            let known = unsafe { device.CheckFeatureSupport(group, (&raw mut said).cast(), size_of::<T>() as u32) }.is_ok();
            if known { said } else { T::default() }
        }
        // SAFETY: plain queries, each with the structure it is for.
        unsafe {
            let model = D3D12_FEATURE_DATA_SHADER_MODEL { HighestShaderModel: D3D_SHADER_MODEL_6_6 };
            let plain = asked(device, D3D12_FEATURE_D3D12_OPTIONS, D3D12_FEATURE_DATA_D3D12_OPTIONS::default());
            Can {
                model: asked(device, D3D12_FEATURE_SHADER_MODEL, model).HighestShaderModel.0,
                binding: plain.ResourceBindingTier.0,
                tiles: plain.TiledResourcesTier.0,
                mesh: asked(device, D3D12_FEATURE_D3D12_OPTIONS7, D3D12_FEATURE_DATA_D3D12_OPTIONS7::default()).MeshShaderTier.0,
                rays: asked(device, D3D12_FEATURE_D3D12_OPTIONS5, D3D12_FEATURE_DATA_D3D12_OPTIONS5::default()).RaytracingTier.0,
                barriers: asked(device, D3D12_FEATURE_D3D12_OPTIONS12, D3D12_FEATURE_DATA_D3D12_OPTIONS12::default()).EnhancedBarriersSupported.as_bool(),
                in_place: asked(device, D3D12_FEATURE_D3D12_OPTIONS16, D3D12_FEATURE_DATA_D3D12_OPTIONS16::default()).GPUUploadHeapSupported.as_bool()
                    || asks && driver_shows(device),
            }
        }
    }

    fn lacks(self) -> Vec<&'static str> {
        [
            (self.model >= D3D_SHADER_MODEL_6_6.0, "shader model 6.6"),
            (self.binding >= D3D12_RESOURCE_BINDING_TIER_3.0, "resource binding tier 3"),
            (self.tiles >= D3D12_TILED_RESOURCES_TIER_2.0, "tiled resources tier 2"),
            (self.mesh >= D3D12_MESH_SHADER_TIER_1.0, "mesh shaders"),
            (self.rays >= D3D12_RAYTRACING_TIER_1_1.0, "ray tracing 1.1"),
            (self.barriers, "enhanced barriers"),
            (self.in_place, IN_PLACE),
        ]
        .into_iter()
        .filter_map(|(can, what)| (!can).then_some(what))
        .collect()
    }
}

/// Whether NVIDIA's driver makes heaps of the card's memory that the processor writes: the question of the program's own `render/cvv.rs`. An RTX 3080
/// on Windows 10 with Resizable BAR on was told -104, not supported.
fn driver_shows(device: &ID3D12Device) -> bool {
    use std::ffi::c_void;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::core::{s, w};
    const INITIALIZE: u32 = 0x0150_e828;
    const QUERY_CPU_VISIBLE_VIDMEM: u32 = 0x2632_2bc3;
    const WITHOUT_BAR: u64 = 256 << 20;
    // SAFETY: the driver's library from Windows' folder, for good; its one export maps a number to a function or null, and both are called with the
    // types of NVIDIA's header.
    unsafe {
        let Ok(library) = LoadLibraryExW(w!("nvapi64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return false };
        let Some(find) = GetProcAddress(library, s!("nvapi_QueryInterface")) else { return false };
        let find: unsafe extern "C" fn(u32) -> *const c_void = std::mem::transmute(find);
        let (begin, query) = (find(INITIALIZE), find(QUERY_CPU_VISIBLE_VIDMEM));
        if begin.is_null() || query.is_null() {
            return false;
        }
        let begin: unsafe extern "C" fn() -> i32 = std::mem::transmute(begin);
        let query: unsafe extern "C" fn(*mut c_void, *mut u64, *mut u64) -> i32 = std::mem::transmute(query);
        let (mut all, mut free) = (0, 0);
        begin() == 0 && query(device.as_raw(), &mut all, &mut free) == 0 && all > WITHOUT_BAR
    }
}

/// The first Windows that has such memory for every program: 11 24H2.
const HAS_UPLOADS: u32 = 26100;

fn windows_build() -> u32 {
    use windows::Win32::System::SystemInformation::OSVERSIONINFOW;
    let mut version = OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32, ..Default::default() };
    // SAFETY: ntdll fills the structure, which says its size.
    let _ = unsafe { windows::Wdk::System::SystemServices::RtlGetVersion(&mut version) };
    version.dwBuildNumber
}

/// What else could be tried for a card that lacks only what Windows, or NVIDIA's driver, may have.
fn advice(lacks: &[&str], vendor: u32, build: u32) -> &'static str {
    if lacks == [IN_PLACE] && build < HAS_UPLOADS {
        "; if it is on, turn on Developer Mode in Windows' settings (For developers): Windows before 11 24H2 needs it for this"
    } else if lacks == [IN_PLACE] && vendor == NVIDIA { "; if it is on, NVAPI CPU-Visible VRAM (`nvapi_cvv = on` in settings.ini) gets it from NVIDIA's driver" } else { "" }
}

/// Beddie: the folder of the Direct3D the game's program brings (`native\D3D12`, else the classic engine's `D3D12`), for a device of the same kind
/// as the program will make. Windows 10's own knows no shader model 6.6, no enhanced barriers and no upload heaps on the card, whatever the card can
/// do: asked through it, an RTX 3080 lacked all three.
fn runtime_beside(own: &Path) -> Option<PathBuf> {
    let has = |dir: &PathBuf| dir.join("D3D12Core.dll").is_file();
    [own.join("native").join("D3D12"), own.join("D3D12")].into_iter().find(has).map(|dir| plain(&dir))
}

/// The path in letters the Direct3D factory reads (it takes no others): Windows' short one, if it needs that and there is one.
fn plain(dir: &Path) -> PathBuf {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    if dir.to_str().is_some_and(str::is_ascii) {
        return dir.to_owned();
    }
    let long: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut short = [0u16; 1024];
    // SAFETY: a nul-terminated path, and a buffer whose length the call knows.
    let n = unsafe { windows::Win32::Storage::FileSystem::GetShortPathNameW(windows::core::PCWSTR(long.as_ptr()), Some(&mut short)) } as usize;
    if n == 0 || n >= short.len() { dir.to_owned() } else { std::ffi::OsString::from_wide(&short[..n]).into() }
}

/// The first card that can do all of it, in the order the native program looks at them.
fn find() -> Result<String, String> {
    let mut refused = Vec::new();
    let build = windows_build();
    let runtime = std::env::current_exe().ok().and_then(|own| runtime_beside(own.parent()?));
    // SAFETY: plain creations and queries.
    unsafe {
        let factory: IDXGIFactory6 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).map_err(|e| format!("Windows lists no graphics cards: {e}"))?;
        let all = (0..).map_while(|i| factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(i, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE).ok());
        for card in all {
            let Ok(said) = card.GetDesc1() else { continue };
            if said.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let name = String::from_utf16_lossy(&said.Description).trim_end_matches('\0').trim().to_owned();
            let Ok(device) = crate::platform::host_device_with(&card, runtime.as_deref(), build < HAS_UPLOADS) else {
                refused.push(format!("{name} makes no Direct3D 12 device"));
                continue;
            };
            let asks = said.VendorId == NVIDIA && std::env::var("LARP_CVV").is_ok_and(|v| v == "1");
            let lacks = Can::of(&device, asks).lacks();
            if lacks.is_empty() {
                let driver = card.CheckInterfaceSupport(&IDXGIDevice::IID).unwrap_or(0) as u64;
                let version: Vec<_> = (0..4).rev().map(|i| (driver >> (16 * i) & 0xffff).to_string()).collect();
                return Ok(format!("{name}, driver {}{KIND}{}", version.join("."), kind_of(&said, &name, &device)));
            }
            refused.push(format!("{name} lacks {}{}", lacks.join(", "), advice(&lacks, said.VendorId, build)));
        }
    }
    Err(if refused.is_empty() { "this PC has no graphics card".into() } else { refused.join("; ") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_told_all_it_lacks() {
        assert_eq!(Can::default().lacks().len(), 7);
        let enough = Can { model: 0x66, binding: 3, tiles: 2, mesh: 10, rays: 11, barriers: true, in_place: true };
        assert!(enough.lacks().is_empty());
        assert_eq!(Can { rays: 10, ..enough }.lacks(), ["ray tracing 1.1"]);
        assert_eq!(Can { model: 0x65, in_place: false, ..enough }.lacks().len(), 2);
    }

    #[test]
    fn the_card_is_asked_through_the_games_own_direct3d() {
        let at = tempfile::tempdir().unwrap();
        let put = |dir: &str| {
            std::fs::create_dir_all(at.path().join(dir)).unwrap();
            std::fs::write(at.path().join(dir).join("D3D12Core.dll"), b"").unwrap();
        };
        assert_eq!(runtime_beside(at.path()), None);
        put("D3D12");
        assert_eq!(runtime_beside(at.path()), Some(at.path().join("D3D12")));
        put("native/D3D12");
        assert_eq!(runtime_beside(at.path()), Some(at.path().join("native").join("D3D12")));
        // A folder with other letters: still the same one, however it is written.
        put("Oyunlarım/native/D3D12");
        let found = runtime_beside(&at.path().join("Oyunlarım")).unwrap();
        assert!(found.join("D3D12Core.dll").is_file(), "{}", found.display());
    }

    #[test]
    fn only_a_card_of_nvidias_that_lacks_nothing_else_is_told_of_its_driver() {
        assert!(advice(&[IN_PLACE], 0x10de, 26100).contains("nvapi_cvv"));
        let said = [(&[IN_PLACE][..], 0x1002), (&["mesh shaders", IN_PLACE], 0x10de), (&["mesh shaders"], 0x10de)];
        assert_eq!(said.map(|(lacks, vendor)| advice(lacks, vendor, 26100)), [""; 3]);
    }

    #[test]
    fn an_older_windows_is_told_of_developer_mode() {
        for vendor in [0x10de, 0x1002] {
            assert!(advice(&[IN_PLACE], vendor, 19045).contains("Developer Mode"));
        }
        assert_eq!(advice(&["mesh shaders", IN_PLACE], 0x10de, 19045), "");
        assert!(windows_build() > 0);
    }

    #[test]
    fn the_answer_comes_through_among_other_lines() {
        assert_eq!(read("D3D12 runtime: x\ncard: Card 1, driver 32.0\r\n").unwrap().unwrap(), "Card 1, driver 32.0");
        assert_eq!(read("no card: Card 1 lacks mesh shaders\n").unwrap().unwrap_err().to_string(), "Card 1 lacks mesh shaders");
        assert!(read("").is_none());
        assert_eq!((kind("Card 1, driver 32.0, programs for amd-64"), kind("Card 1")), ("amd-64", ""));
        // (Whatever this PC has: an answer, not a crash.)
        assert!(read(&look()).is_some());
        #[cfg(feature = "native-pack")]
        for kind in ["nvidia-32+half", "amd-64+half+rdna2", "other-16"] {
            assert_eq!(kind.parse::<larp_pack::Card>().unwrap().to_string(), kind);
        }
    }
}

/// Beddie: Tequila's `larp_gpu::is_blackwell_adapter` (crates/larp-gpu/src/vendor.rs,
/// GPL-3.0), carried in for the card's kind.
fn is_blackwell_adapter(nvidia: bool, name: &str) -> bool {
    if !nvidia {
        return false;
    }
    let name = name.to_ascii_uppercase();
    let mut words = name.split_ascii_whitespace();
    words.clone().any(|word| word == "BLACKWELL")
        || (!words.clone().any(|word| matches!(word, "ADA" | "QUADRO"))
            && words.any(|word| word == "RTX")
            && words.next().is_some_and(|model| {
                let digits = model.strip_suffix("TI").or_else(|| model.strip_suffix('D')).unwrap_or(model);
                matches!(digits.as_bytes(), [b'5', b'0', b'1'..=b'9', b'0'..=b'9'])
            }))
}

/// Beddie: whether we run under Wine (ntdll exports `wine_get_version`) —
/// our `larp-gpu::host::on_wine` (GPL-3.0), carried in.
fn on_wine() -> bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
    // SAFETY: plain lookups in ntdll, always loaded.
    unsafe {
        let ntdll = GetModuleHandleA(c"ntdll.dll".as_ptr().cast());
        !ntdll.is_null() && GetProcAddress(ntdll, c"wine_get_version".as_ptr().cast()).is_some()
    }
}

/// Beddie: Tequila's `larp_shader::emit::rdna2_device` (GPL-3.0), carried in —
/// the PCI device id of an AMD RDNA 2 card, by the ranges Linux's `amdgpu` lists
/// (Navi 21-24); the RX 7600M XT is an RDNA 3 exception inside Navi 23's range.
fn rdna2_device(device: u32) -> bool {
    device != 0x73F0 && matches!(device, 0x73A0..=0x73FF | 0x7420..=0x743F)
}
