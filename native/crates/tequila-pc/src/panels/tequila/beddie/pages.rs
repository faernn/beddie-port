//! What stands where in Beddie's F10, and what it is called there. The names and the order are those of Beddie's F10 in the classic engine wherever
//! both have a setting. What a setting does is said by its own definition ([`larp_game::settings`]), since the two engines differ.
use larp_game::settings::{Choice, Setting};
use tequila_input::mnk;

use super::super::controls::{self, Control};
use crate::settings::Shown;

pub(super) const TABS: [&str; 6] = ["Graphics", "Display", "Controls", "Key bindings", "Controller", "Advanced"];
pub(super) const ADVANCED: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Item {
    Option(&'static str),
    Control(Control),
}

type Names = &'static [(&'static str, &'static str)];

pub(super) struct Group {
    pub(super) title: &'static str,
    pub(super) note: Option<&'static str>,
    /// Begins a part of the page.
    pub(super) major: bool,
    names: Names,
}

const fn group(title: &'static str, names: Names) -> Group {
    Group { title, note: None, major: false, names }
}

const GRAPHICS: &[Group] = &[
    group("Image quality", &[
        ("upscaler", "Upscaling"),
        ("upscaler_mode", "Upscaling mode"),
        ("dlss_preset", "DLSS model"),
        ("fsr4_int8", "FSR 4 INT8 model"),
        ("upscaler_sharpening", "Sharpness"),
        ("upscaler_sharpener", "Sharpening filter"),
        ("ray_reconstruction", "Ray Reconstruction"),
        ("rr_preset", "Ray Reconstruction model"),
        ("beer_rr", "Raw reflections"),
        ("supersampling", "Supersampling"),
    ]),
    group("Smoothness and response", &[
        ("frame_generation", "Frame generation"),
        ("frame_generator", "Frame generation type"),
        ("reflex", "NVIDIA Reflex"),
        ("frame_warp", "Reflex Frame Warp"),
        ("pace", "Smooth frame pacing"),
    ]),
    group("Detail", &[
        ("texture_detail", "Texture quality"),
        ("mip_bias", "Texture sharpness"),
        ("ray_tracing", "Ray tracing"),
        ("draw_scale", "Draw distance"),
        ("crowd_density", "Pedestrian density"),
        ("traffic_density", "Traffic density"),
    ]),
    group("Effects", &[
        ("motion_blur", "Motion blur"),
        ("depth_of_field", "Depth of field"),
        ("vignette", "Vignette"),
        ("aim_vignette", "Aim and speed vignette"),
        ("dark_edges", "Dark screen edges"),
        ("darkening_strength", "Screen darkening"),
        ("screen_overlay", "Screen overlay"),
        ("lens_flare", "Lens flare"),
        ("heat_haze", "Heat haze"),
        ("rain_fix", "Rain fix"),
        ("weather", "Weather"),
    ]),
    group("Experimental", &[("neural_rendering", "Neural Rendering"), ("neural_rendering_scale", "Neural Rendering resolution")]),
];

const DISPLAY: &[Group] = &[
    group("Screen", &[
        ("display_mode", "Display mode"),
        ("aspect_ratio", "Aspect ratio"),
        ("stretch", "Stretch"),
        ("frame_rate", "Frame rate limit"),
        ("pause_bars", "Black bars beside the pause menu"),
        ("cutscene_bars", "Black bars in cutscenes"),
    ]),
    group("Brightness and HDR", &[
        ("gamma", "Gamma"),
        ("exposure", "Exposure"),
        ("hdr", "HDR"),
        ("hdr_peak_brightness", "Peak brightness"),
        ("hdr_peak_nits", "Peak brightness, exact"),
        ("hdr_brightness", "Picture brightness"),
        ("hdr_brightness_multiplier", "Brightness multiplier"),
        ("hdr_black_level", "Black level"),
        ("hdr_paper_white", "HUD brightness"),
    ]),
    group("Camera", &[("first_person", "First-person view"), ("first_person_fov", "First-person field of view")]),
    group("Overlays", &[
        ("panel_scale", "Performance overlay size"),
        ("panel_opacity", "Overlay opacity"),
        ("perf_alerts", "Performance alerts"),
        ("hud_placement", "HUD placement"),
        ("hud_scale", "HUD size"),
    ]),
    group("Sound", &[("dsp_gain", "World speaker volume")]),
    group("Window and PC", &[
        ("dark_title", "Dark title bar"),
        ("keep_awake", "Keep the screen on"),
        ("pause_idle", "Idle power saver"),
        ("skip_intro", "Skip intro videos"),
        ("skip_start", "Skip start screen"),
        ("screenshot_folder", "Screenshot folder"),
    ]),
];

const UNTESTED: &str = "Console settings that were never tested on PC. Some do nothing, and some can break the picture.";

const DETAILS: &[Group] = &[
    group("Rendering", &[
        ("scaling_mode", "Render scale"),
        ("taa", "Temporal anti-aliasing"),
        ("motion_blur_limit", "Motion blur limit"),
        ("motion_blur_scale", "Motion blur strength"),
        ("frame_warp_reach", "Frame Warp reach"),
        ("sync_interval", "Sync interval"),
    ]),
    group("Native engine", &[
        ("adapter", "Graphics card"),
        ("nvapi_cvv", "CPU-visible VRAM"),
        ("preload_workers", "Shader workers"),
        ("record_side", "Render thread priority"),
        ("distant_rt_shadows", "Distant ray-traced shadows"),
        ("water_light", "Water light"),
        ("leave_out", "Heap defrag and heat haze"),
        ("shadow_lift", "Shadow lift"),
        ("light_estimate", "Light estimate"),
        ("neutral_probe", "Neutral probe light"),
        ("reflection_estimate", "Reflection estimate"),
        ("fog_cap", "Fog brightness cap"),
        ("mirror_light", "Mirror light"),
    ]),
    Group { title: "Engine overrides", note: Some(UNTESTED), major: true, names: &[] },
    group("Shadows and ray tracing", &[
        ("directional_shadow_quality", "Sun shadows"),
        ("local_shadow_quality", "Local light shadows"),
        ("rt_directional_shadows", "Ray-traced sun shadows"),
        ("rt_local_shadows", "Ray-traced local shadows"),
        ("rt_lod_light_shadows", "Ray-traced distant lights"),
        ("rt_dynamic_shadows", "Ray-traced moving shadows"),
        ("bvh_quality", "Ray-tracing detail"),
        ("directional_screen_space_shadow_quality", "On-screen sun shadows"),
        ("world_height_shadow_quality", "Terrain shadows"),
        ("shadow_alpha_shadow_quality", "See-through shadows"),
        ("shadow_alpha_tinted_shadows", "Tinted shadows"),
        ("shadow_grass_shadows", "Grass shadows"),
        ("shadow_long_shadows", "Long shadows"),
        ("shadow_particle_shadows", "Particle shadows"),
        ("shadow_soft_shadows", "Soft shadows"),
    ]),
    group("Lighting and fog", &[
        ("global_illumination_quality", "Global illumination"),
        ("volumetrics_quality", "Fog and light shafts"),
        ("lighting_quality", "Lighting"),
        ("volumetrics_lighting_quality", "Fog lighting"),
        ("volumetrics_raymarch_resolution_unclamped", "Uncapped fog resolution"),
        ("alpha_transmission", "Light through thin surfaces"),
        ("subsurface_scatter_quality", "Light under the skin"),
        ("lens_flares_screen_res_div_exponent", "Lens flare resolution"),
        ("timecycle_quality", "Time of day"),
    ]),
    group("Water and reflections", &[
        ("water_quality", "Water"),
        ("reflection_quality", "Reflections"),
        ("mirror_quality", "Mirrors"),
        ("water_lighting_quality", "Water lighting"),
        ("water_reflection_res_x", "Water reflection width"),
        ("water_reflection_res_y", "Water reflection height"),
        ("water_reflection_ssr", "On-screen reflections on water"),
        ("water_simulation_quality", "Water movement"),
        ("water_surface_wave_sim_quality", "Surface waves"),
        ("water_tessellation_quality", "Water surface detail"),
        ("ssro_sample_count", "Reflection and shading samples"),
    ]),
    group("Textures and distance", &[
        ("grass_lod", "Grass distance"),
        ("lod_scale", "Object distance"),
        ("tex_lod_scale_global", "Texture distance"),
        ("tex_lod_scale_mat_high", "High-detail material distance"),
        ("tex_lod_scale_mat_med", "Medium-detail material distance"),
        ("tex_lod_scale_mat_low", "Low-detail material distance"),
        ("tex_lod_scale_buildings", "Building texture distance"),
        ("tex_lod_scale_objects", "Object texture distance"),
        ("tex_lod_scale_hd", "Detailed model texture distance"),
        ("tex_lod_scale_orphan_hd", "Standalone model distance"),
        ("tex_lod_scale_lod", "Distant model textures"),
        ("tex_lod_scale_slod1", "Far model textures, level 1"),
        ("tex_lod_scale_slod2", "Far model textures, level 2"),
        ("tex_lod_scale_slod3", "Far model textures, level 3"),
        ("tex_lod_scale_slod4", "Far model textures, level 4"),
        ("texture_quality", "Engine texture quality"),
        ("texture_streaming_quality", "Texture streaming"),
        ("max_tex_upgrades_per_frame", "Texture upgrades per frame"),
        ("manual_mip_bias", "Texture detail bias"),
        ("decoration_resolution_shift", "Decoration texture resolution"),
        ("small_cull_threshold", "Small object cutoff"),
        ("imposter_quality", "Distant stand-ins"),
        ("sharpen_intensity", "Engine sharpening"),
    ]),
    group("World, vehicles and people", &[
        ("particle_quality", "Particles"),
        ("tree_quality", "Trees"),
        ("vehicle_hd_count", "High-detail vehicles"),
        ("vehicle_lod_bias", "Vehicle detail bias"),
        ("vehicle_max_texture_quality", "Vehicle texture limit"),
        ("damage_models_enabled", "Damage models"),
        ("ped_max_texture_quality", "Character texture limit"),
        ("ped_prop_max_texture_quality", "Accessory texture limit"),
        ("weapon_max_texture_quality", "Weapon texture limit"),
        ("hair_gpu_memory_budget", "Hair memory budget"),
        ("hair_simulation_quality", "Hair movement"),
        ("fur_display_quality", "Fur"),
        ("tree_tessellation_enabled", "Extra tree geometry"),
        ("tessellation", "Surface detail"),
        ("pom_quality", "Surface depth"),
        ("decal_quality", "Decals"),
        ("deepsurface_quality", "Snow, mud and sand"),
        ("map_msaa", "Smooth map edges"),
        ("vrs_enabled", "Variable-rate shading"),
        ("async_compute_enabled", "Asynchronous compute"),
        ("transfer_queues_enabled", "Transfer queues"),
        ("desired_fps", "Desired frame rate"),
        ("graphics_quality_preset", "Engine graphics preset"),
    ]),
];

const OF_OPTIONS: [(usize, &[Group]); 3] = [(0, GRAPHICS), (1, DISPLAY), (ADVANCED, DETAILS)];

fn named(key: &str) -> Option<&'static str> {
    OF_OPTIONS.iter().flat_map(|(_, groups)| groups.iter()).flat_map(|g| g.names).find(|(k, _)| *k == key).map(|(_, name)| *name)
}

pub(super) fn label(def: &Setting) -> &'static str {
    named(def.key).unwrap_or(def.label)
}

/// A page's groups, with what of them there is. `shown`: the settings that do something here.
pub(super) fn page(tab: usize, shown: &[Shown]) -> Vec<(Group, Vec<Item>)> {
    let there = |key: &str| shown.iter().find(|o| o.def.key == key).filter(|_| relevant(key, shown)).map(|o| Item::Option(o.def.key));
    if let Some((_, groups)) = OF_OPTIONS.iter().find(|(of, _)| *of == tab) {
        let mut all: Vec<_> = groups.iter().map(|g| (Group { ..*g }, g.names.iter().filter_map(|(key, _)| there(key)).collect::<Vec<_>>())).collect();
        if tab == ADVANCED {
            // (A setting this list does not know yet is not lost.)
            let rest = shown.iter().filter(|o| !o.def.at_launch() && named(o.def.key).is_none()).map(|o| Item::Option(o.def.key));
            all.push((group("Other", &[]), rest.collect()));
        }
        all.retain(|(g, items)| g.major || !items.is_empty());
        return all;
    }
    let mut all: Vec<(Group, Vec<Item>)> = Vec::new();
    for control in controls::all() {
        let Some(title) = section(tab, control) else { continue };
        match all.iter_mut().find(|(g, _)| g.title == title) {
            Some((_, items)) => items.push(Item::Control(control)),
            None => all.push((group(title, &[]), vec![Item::Control(control)])),
        }
    }
    all
}

/// The group of a page that a control is in, if it is on that page.
fn section(tab: usize, control: Control) -> Option<&'static str> {
    use Control::*;
    let (on, title) = match control {
        Aim | Stick | InvertY | Wheel => (2, "Mouse"),
        Sprint | Actions | Layout | Prompts => (2, "Keyboard"),
        Driving | Center => (2, "Driving"),
        Bind(i) => (3, bound(mnk::CONTROLS[i].key)),
        Reset => (3, "Defaults"),
        Pad(_) => (4, "Lights, triggers and sound"),
    };
    (on == tab).then_some(title)
}

fn bound(key: &str) -> &'static str {
    match key {
        "RT" | "LT" | "B" | "LB" | "RB" | "QuickThrow" | "SwitchShoulder" | "Focus" => "Combat",
        "Y" | "Handbrake" | "Horn" | "Headlights" | "VehicleAim" => "Vehicles",
        _ if key.starts_with("Aircraft") => "Aircraft",
        "DpadRight" | "DpadUp" | "View" | "Menu" | "DpadDown" | "DpadLeft" => "Phone and menus",
        "RightStickMouse" | "LookUp" | "LookDown" | "LookLeft" | "LookRight" => "Minigames",
        _ => "On foot",
    }
}

/// Whether an option's default, in words, is this one of its choices.
pub(super) fn same(choice: &str, usual: &str) -> bool {
    let number = |text: &str| text.trim_end_matches(" EV").parse::<f64>().ok();
    choice.eq_ignore_ascii_case(usual) || number(choice).zip(number(usual)).is_some_and(|(a, b)| a == b)
}

/// Which choice an option is at: the player's, or the one it has by itself. None: that is not one of its choices, or not known.
pub(super) fn stands(o: &Shown) -> Option<&'static Choice> {
    let by_name = |name: &str| o.def.choices.iter().find(|c| same(c.text, name));
    match (&o.fixed, o.pick) {
        (Some((value, _)), _) => by_name(value),
        (None, Some(n)) => o.def.choices.get(n),
        (None, None) => by_name(&o.usual),
    }
}

/// Whether an option can do anything as the others stand. (Where that is not known it is shown.)
fn relevant(key: &str, shown: &[Shown]) -> bool {
    let at = |key: &str| shown.iter().find(|o| o.def.key == key).and_then(stands).map(|c| c.value);
    let on = |key: &str| at(key).is_none_or(|v| v > 0.0);
    match key {
        "upscaler_mode" | "upscaler_sharpening" => on("upscaler"),
        "upscaler_sharpener" => on("upscaler") && on("upscaler_sharpening"),
        "dlss_preset" => at("upscaler").is_none_or(|v| v == 1.0),
        "fsr4_int8" => at("upscaler").is_none_or(|v| v == 2.0),
        "beer_rr" | "rr_preset" => at("upscaler").is_none_or(|v| v == 1.0) && on("ray_reconstruction"),
        "frame_generator" => on("frame_generation"),
        "neural_rendering_scale" => on("neural_rendering"),
        "gamma" => at("hdr").is_none_or(|v| v == 0.0),
        "hdr_peak_brightness" | "hdr_peak_nits" | "hdr_brightness" | "hdr_brightness_multiplier" | "hdr_black_level" | "hdr_paper_white" => on("hdr"),
        "first_person_fov" => on("first_person"),
        "scaling_mode" => at("upscaler").is_none_or(|v| v == 0.0),
        "motion_blur_limit" | "motion_blur_scale" => on("motion_blur"),
        "frame_warp_reach" => on("frame_warp"),
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Switch,
    Slider,
    Stepper,
}

fn numbers(choices: &[Choice]) -> bool {
    let of = |c: &&Choice| c.text.trim_end_matches('%').parse::<f64>().is_ok();
    let numbers = choices.iter().filter(of).count();
    numbers >= 5 && numbers + 1 >= choices.len()
}

/// `steps`: how many places it has, with one for what it is by itself if that is none of its choices.
pub(super) fn kind(def: &Setting, steps: usize) -> Kind {
    match def.choices {
        [a, b] if steps == 2 && a.value + b.value == 1.0 && [a.text, b.text].iter().all(|t| ["off", "on"].contains(t)) => Kind::Switch,
        choices if numbers(choices) && def.key != "frame_rate" => Kind::Slider,
        _ => Kind::Stepper,
    }
}

/// The choices from the left to the right: by their number, and so that more is on the right.
pub(super) fn order(def: &Setting) -> Vec<usize> {
    let mut all: Vec<_> = (0..def.choices.len()).collect();
    if matches!(def.key, "dlss_preset" | "rr_preset" | "screenshot_folder" | "aspect_ratio" | "adapter") {
        return all;
    }
    all.sort_by(|&a, &b| def.choices[a].value.total_cmp(&def.choices[b].value));
    let fewer_is_more = [
        "texture_detail", "mip_bias", "lens_flares_screen_res_div_exponent", "manual_mip_bias", "decoration_resolution_shift", "small_cull_threshold",
    ];
    if fewer_is_more.contains(&def.key) {
        all.reverse();
    }
    // (The engine writes full size as nought, before all its parts.)
    if def.key == "scaling_mode" && def.choices[all[0]].value == 0.0 {
        all.rotate_left(1);
    }
    all
}

/// A choice in words.
pub(super) fn said(key: &str, text: &str) -> String {
    match (key, text) {
        ("upscaler", "off") => "TAAU".into(),
        ("texture_detail", "1 level down") => "Medium".into(),
        ("texture_detail", "2 levels down") => "Low".into(),
        ("first_person_fov", _) if text.parse::<f64>().is_ok() => format!("{text}°"),
        // (The folder beside the saves; its name in the file is older than this menu.)
        ("screenshot_folder", "tequila") => "Beside the saves".into(),
        ("exposure", _) if text.parse::<f64>().is_ok() => format!("{text} EV"),
        ("dlss_preset" | "rr_preset", _) if text.len() == 1 => text.to_uppercase(),
        _ if text.strip_suffix('x').is_some_and(|n| n.parse::<f64>().is_ok()) => text.replace('x', "×"),
        _ => larp_overlay::words::title(text),
    }
}
