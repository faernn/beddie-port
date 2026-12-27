use std::{env, fs, path::PathBuf};

include!("../../crates/larp-gpu/src/retired_shaders.rs");

const PACK_EXTENSIONS: &[&str] = &["dxil", "views", "interface", "cbvs", "srvs", "tsrvs", "tuavs"];

fn emit_shipped_shaders() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let shaders_dir = manifest_dir.join("../../shaders/replace");
    println!("cargo:rerun-if-changed=../../crates/larp-gpu/src/retired_shaders.rs");
    println!("cargo:rerun-if-changed={}", shaders_dir.display());

    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(&shaders_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
                continue;
            };
            let shipped = match ext.to_ascii_lowercase().as_str() {
                "hlsl" => path.with_extension("dxil"),
                ext if ext != "dxil" && PACK_EXTENSIONS.contains(&ext) => path,
                _ => continue,
            };
            if let Some(name) = shipped.file_name().and_then(|n| n.to_str()) {
                names.push(name.to_ascii_lowercase());
            }
        }
    }
    // Retired sources may already be gone. Recognize their old files for
    // cleanup without requiring them in the current release pack.
    for stem in RETIRED {
        for ext in PACK_EXTENSIONS {
            names.push(format!("{stem}.{ext}"));
        }
    }
    names.sort();
    names.dedup();

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut code = format!("pub(crate) const PACK_EXTENSIONS: &[&str] = &{PACK_EXTENSIONS:?};\n");
    code.push_str("pub(crate) const SHIPPED_SHADERS: &[&str] = &[\n");
    for name in &names {
        code.push_str(&format!("    {name:?},\n"));
    }
    code.push_str("];\n");
    code.push_str("pub(crate) const RELEASE_SHADERS: &[&str] = &[\n");
    for name in &names {
        if let Some((stem, _)) = name.rsplit_once('.') && !RETIRED.contains(&stem) {
            code.push_str(&format!("    {name:?},\n"));
        }
    }
    code.push_str("];\n");
    fs::write(out_dir.join("shipped_shaders.rs"), code).unwrap();

    let mut shipped: Vec<String> = names
        .into_iter()
        .filter(|name| name.rsplit_once('.').is_some_and(|(stem, _)| !RETIRED.contains(&stem)))
        .collect();
    shipped.push("nvidia-od/191ecaed66eea3b1.compute.dxil".into());
    shipped.sort();
    emit_pack_digest(&shipped);
}

/// The digest `pcsetup::shader_fingerprint` is to find in the bundled pack:
/// of the pack this release ships (`BEDDIE_SHADER_PACK`, its folder), else
/// the published VODKA 0.7.6 pack's.
fn emit_pack_digest(names: &[String]) {
    use sha2::{Digest, Sha256};

    println!("cargo:rerun-if-env-changed=BEDDIE_SHADER_PACK");
    let digest = match env::var_os("BEDDIE_SHADER_PACK").filter(|dir| !dir.is_empty()) {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            let mut pack = Sha256::new();
            for name in names {
                let path = dir.join(name);
                println!("cargo:rerun-if-changed={}", path.display());
                let bytes = fs::read(&path).unwrap_or_else(|e| panic!("shader pack: {}: {e}", path.display()));
                pack.update(name.as_bytes());
                pack.update([0]);
                pack.update(Sha256::digest(&bytes));
            }
            format!("{:x}", pack.finalize())
        }
        None => "0fa6e8f72eff21e413135767c7817a0e5c7a4218c5299b8c17e45dd4eca0fbd5".into(),
    };
    println!("cargo:rustc-env=SHADER_PACK_SHA256={digest}");
}

/// Loads every static import from System32 (`LOAD_LIBRARY_SEARCH_SYSTEM32`),
/// never from the launcher's folder, where game mods may have left their own
/// `winmm.dll` or `dxgi.dll`. Windows applies it before `main`, which limits
/// later loads itself (see src/platform/windows/dll_search.rs).
fn limit_imports_to_system32() {
    let target = |key: &str| env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo:rustc-link-arg-bin=larp-launcher=/DEPENDENTLOADFLAG:0x800");
    }
}

fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");
    // Release identity checked by scripts/build-release.ps1 (see apps/larp/build.rs).
    println!("cargo:rerun-if-env-changed=VODKA_BUILD_ID");
    let id = env::var("VODKA_BUILD_ID").ok().filter(|v| !v.is_empty());
    println!("cargo:rustc-env=VODKA_BUILD_ID={}", id.as_deref().unwrap_or("dev"));
    // Beddie's own version, apart from the engine's (Cargo.toml, VODKA's).
    println!("cargo:rerun-if-changed=beddie-version");
    let version = fs::read_to_string("beddie-version").expect("beddie-version");
    let version = version.trim();
    assert!(
        version.split('.').count() == 3 && version.split('.').all(|n| n.parse::<u16>().is_ok_and(|v| v.to_string() == n)),
        "beddie-version must read like 1.0.1"
    );
    println!("cargo:rustc-env=BEDDIE_VERSION={version}");
    println!("cargo:rerun-if-env-changed=VODKA_SOURCE_COMMIT");
    let commit = env::var("VODKA_SOURCE_COMMIT").unwrap_or_else(|_| "dev".into());
    println!("cargo:rustc-env=VODKA_SOURCE_COMMIT={commit}");
    emit_shipped_shaders();
    limit_imports_to_system32();
    bundle_native();
    tauri_build::build();
}

/// Beddie: Tequila's `bundle_native` (apps/larp/build.rs, GPL-3.0-or-later),
/// written anew. `TEQUILA_NATIVE_DIR=<folder>`: the native workspace's
/// `tequila_native.dll` and `tequila-native.exe` go into the launcher deflated,
/// with their BLAKE3; a native start writes them to `native\` beside it
/// (`src/native/parts.rs`). Without the variable none are carried.
fn bundle_native() {
    println!("cargo:rerun-if-env-changed=TEQUILA_NATIVE_DIR");
    let out = PathBuf::from(env::var("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let named = |v: &str| env::var_os(v).filter(|v| !v.is_empty()).map(PathBuf::from);
    let part = |file: &std::path::Path, name: &str| {
        use std::io::Write;
        println!("cargo:rerun-if-changed={}", file.display());
        let bytes = fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let mut packed = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
        packed.write_all(&bytes).expect("deflate");
        let to = out.join(format!("{name}.z"));
        fs::write(&to, packed.finish().expect("deflate")).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
        format!("Part {{ name: {name:?}, hash: \"{}\", packed: include_bytes!({to:?}) }}", blake3::hash(&bytes))
    };
    let _ = &part; // (used below once the native binaries are built into the release)
    let parts: Vec<String> = named("TEQUILA_NATIVE_DIR")
        .iter()
        .flat_map(|dir| ["tequila_native.dll", "tequila-native.exe"].map(|name| part(&dir.join(name), name)))
        .collect();
    let text = format!("pub(super) static PARTS: &[Part] = &[{}];\npub(super) static GIVEN: Option<Part> = None;\nstatic CORE: Option<Part> = None;\n", parts.join(", "));
    fs::write(out.join("bundled_native.rs"), text).expect("writing bundled_native.rs");
}
