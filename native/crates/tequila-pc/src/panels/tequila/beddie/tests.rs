use std::collections::HashSet;

use super::super::tests::{folder, pick, seen, with};
use super::super::{Tequila, more_figures};
use super::*;
use larp_overlay::settings::Control as Shape;
use larp_overlay::{Point, Size};
use tequila_overlay::Now;

const OUTPUT: [u32; 2] = [1920, 1080];
const GB: u64 = 1 << 30;

fn stands(used: u64) {
    tequila_overlay::tell(Now {
        drawn_for: Some([1280, 720, 1920, 1080]),
        output: Some((OUTPUT[0], OUTPUT[1])),
        upscaler: tequila_overlay::DLSS,
        generated_each: 1,
        generator: Some("DLSS"),
        memory: Some([[5 * GB, used], [8 * GB, GB]]),
        pools: [2 * GB, GB, GB / 2, GB / 4],
        memory_target: Some(9 * GB / 2),
        card_memory: 6 * GB,
        card: "A card with 6 GB".into(),
        pipelines: [4200, 2, 12],
        world_for: Some(Duration::from_secs(90)),
        ..Now::default()
    });
}

fn press(own: &mut Menu, what: u32) {
    own.poll(what, &[]);
    own.poll(0, &[]);
}

fn go(own: &mut Menu, page: usize, item: Item) {
    own.turn_to(page);
    own.select(item);
    own.reveal = true;
    own.show(Instant::now());
}

/// A place on the panel that is this.
fn find(own: &Menu, want: impl Fn(Target) -> bool) -> [f32; 2] {
    let Size { width, height } = larp_overlay::settings::SIZE;
    let view = own.view.as_ref().expect("a view");
    let step = |to: f32| (0..(to / 3.0) as u32).map(|n| n as f32 * 3.0 + 1.5);
    let at = step(height).flat_map(|y| step(width).map(move |x| Point::new(x, y))).find(|&p| view.target(p).is_some_and(&want)).expect("it is there");
    beddie::settings_cursor((OUTPUT[0], OUTPUT[1]), at).unwrap()
}

#[test]
fn every_setting_stands_on_one_page_once() {
    let _one = with(true);
    let folder = folder("beddie-pages");
    settings::load(folder.join("settings.ini"));
    let mut shown = settings::shown();
    // (With all that something else hides.)
    let set = |shown: &mut Vec<Shown>, key: &str, text: &str| {
        let o = shown.iter_mut().find(|o| o.def.key == key).unwrap_or_else(|| panic!("{key}"));
        o.pick = Some(o.def.choices.iter().position(|c| c.text == text).unwrap());
    };
    for (key, text) in [("upscaler", "dlss"), ("upscaler_sharpening", "0.1"), ("ray_reconstruction", "on"), ("frame_generation", "2x"), ("neural_rendering", "on")] {
        set(&mut shown, key, text);
    }
    for (key, text) in [("hdr", "on"), ("first_person", "on"), ("motion_blur", "on"), ("frame_warp", "on")] {
        if shown.iter().any(|o| o.def.key == key) {
            set(&mut shown, key, text);
        }
    }
    let hidden = ["gamma", "scaling_mode", "fsr4_int8"];
    let mut seen = HashSet::new();
    let mut controls = Vec::new();
    for page in 0..pages::TABS.len() {
        let mut names = HashSet::new();
        for (group, items) in pages::page(page, &shown) {
            assert_ne!(group.title, "Other", "{items:?} has no place of its own");
            for item in items {
                match item {
                    Item::Option(key) => {
                        assert!(seen.insert(key), "{key} twice");
                        let name = pages::label(shown.iter().find(|o| o.def.key == key).unwrap().def);
                        assert!(names.insert(name) && name.len() <= 34, "{name}");
                    }
                    Item::Control(c) => controls.push(c),
                }
            }
        }
    }
    for o in shown.iter().filter(|o| !o.def.at_launch()) {
        assert_eq!(seen.contains(o.def.key), !hidden.contains(&o.def.key), "{}", o.def.key);
    }
    let all = controls::all();
    assert!(controls.len() == all.len() && all.iter().all(|c| controls.contains(c)));
    std::fs::remove_dir_all(folder).ok();
}

#[test]
fn f10_is_beddies_and_keeps_what_is_chosen() {
    let _one = with(true);
    let folder = folder("beddie-menu");
    let file = folder.join("settings.ini");
    std::fs::write(&file, "[picture]\nsomebodys_own = 7\n").unwrap();
    settings::load(file.clone());
    stands(4 * GB);
    let text = || std::fs::read_to_string(&file).unwrap();
    let mut all = Tequila { size: OUTPUT, ..Tequila::default() };
    assert!(!all.input(0, &[]) && !overlay::menu_shown());
    assert!(all.input(f1::TOGGLE, &[]) && overlay::menu_shown());
    all.input(0, &[]);
    let own = &mut all.own;
    for page in 0..pages::TABS.len() {
        assert_eq!(own.page, page);
        seen(&format!("beddie-f10-{page}"), OUTPUT);
        // Every row can be selected and painted, and says something of itself.
        for item in own.items.clone().into_iter().flatten() {
            go(own, page, item);
            let view = own.view.as_ref().unwrap();
            assert!(!view.info.title.is_empty() && !view.info.about.is_empty(), "{item:?}");
            assert!(matches!(&view.rows[view.selected], Row::Setting(_)));
        }
        seen(&format!("beddie-f10-{page}-end"), OUTPUT);
        press(own, NEXT_PAGE);
    }
    assert_eq!(own.page, 0);

    // A choice is seen at once, kept a little later, and the rest of the file is as it was.
    let mode = Item::Option("upscaler");
    go(own, 0, mode);
    let now = Instant::now();
    own.poll_at(RIGHT, &[], now);
    own.poll_at(0, &[], now);
    let to = own.pending.as_ref().expect("not yet").to;
    assert!(to.is_some() && pick("upscaler").is_none() && !text().contains("upscaler ="));
    own.poll_at(0, &[], now + KEPT_AFTER);
    assert_eq!(pick("upscaler"), to);
    assert!(text().contains("somebodys_own = 7") && text().contains("upscaler = "), "{}", text());
    assert!(own.view.as_ref().unwrap().info.reset);
    press(own, RESET);
    assert_eq!(pick("upscaler"), None);
    assert!(text().contains("upscaler = default"), "{}", text());

    // A switch: Enter turns it over, and closing keeps it at once.
    let haze = Item::Option("heat_haze");
    go(own, 0, haze);
    let is = |own: &Menu| match &own.view.as_ref().unwrap().rows[own.view.as_ref().unwrap().selected] {
        Row::Setting(s) => s.control.clone(),
        _ => panic!("a heading"),
    };
    let was = is(own);
    assert!(matches!(was, Shape::Switch(_)), "{was:?}");
    press(own, CONFIRM);
    assert_ne!(is(own), was);
    own.poll(BACK, &[]);
    assert!(!own.open && !overlay::menu_shown() && own.poll(BACK, &[]), "what closed it is not the game's");
    assert!(!own.poll(0, &[]));
    assert!(pick("heat_haze").is_some() && text().contains("heat_haze = "));
    std::fs::remove_dir_all(folder).ok();
}

#[test]
fn a_file_that_cannot_be_written_leaves_it_as_it_was_and_says_so() {
    let _one = with(true);
    let folder = folder("beddie-fails");
    settings::load(folder.join("settings.ini"));
    let mut own = Menu::default();
    press(&mut own, f1::TOGGLE);
    go(&mut own, 0, Item::Option("vignette"));
    let was = pick("vignette");
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::write(&folder, "in the way").unwrap();
    press(&mut own, CONFIRM);
    press(&mut own, BACK);
    assert_eq!(pick("vignette"), was);
    press(&mut own, f1::TOGGLE);
    assert!(own.view.as_ref().unwrap().status.as_ref().is_some_and(|s| s.problem && s.text.contains("settings.ini")));
    press(&mut own, BACK);
    std::fs::remove_file(folder).ok();
}

#[test]
fn the_mouse_does_what_it_does_in_the_classic_engine() {
    let _one = with(true);
    let folder = folder("beddie-mouse");
    settings::load(folder.join("settings.ini"));
    let mut own = Menu::default();
    press(&mut own, f1::TOGGLE);
    own.click(OUTPUT, find(&own, |t| t == Target::Tab(1)), false);
    assert_eq!(own.page, 1);
    // A track follows the mouse, also beside it, and is kept once it is let go.
    let size = Item::Option("panel_opacity");
    go(&mut own, 1, size);
    let row = own.view.as_ref().unwrap().selected;
    let left = find(&own, |t| matches!(t, Target::Slider(i, part) if i == row && part < 0.05));
    let right = find(&own, |t| matches!(t, Target::Slider(i, part) if i == row && part > 0.95));
    own.click(OUTPUT, left, false);
    assert_eq!((own.selected(), own.pending.as_ref().map(|p| p.to)), (Some(size), Some(Some(0))));
    own.follow(OUTPUT, Some([right[0], 0.99]), true);
    let last = settings::shown().iter().find(|o| o.def.key == "panel_opacity").unwrap().def.choices.len() - 1;
    own.look(Instant::now() + Duration::from_secs(1));
    assert_eq!(pick("panel_opacity"), None, "it is still held");
    own.follow(OUTPUT, Some([right[0], 0.99]), false);
    own.look(Instant::now() + Duration::from_secs(1));
    assert_eq!(pick("panel_opacity"), Some(last));
    let back = find(&own, |t| t == Target::Reset);
    own.click(OUTPUT, back, false);
    assert_eq!(pick("panel_opacity"), None);
    // What it is on is lit; the wheel scrolls; a click beside everything does nothing.
    own.follow(OUTPUT, Some(find(&own, |t| t == Target::Close)), false);
    own.look(Instant::now() + Duration::from_secs(2));
    assert_eq!(own.view.as_ref().unwrap().hover, Some(Target::Close));
    own.click(OUTPUT, find(&own, |t| t == Target::Tab(3)), false);
    own.wheel(-2.0);
    own.look(Instant::now() + Duration::from_secs(3));
    assert_eq!(own.view.as_ref().unwrap().scroll, 2.0 * NOTCH);
    own.click(OUTPUT, [0.001, 0.999], false);
    assert!(own.open);
    own.click(OUTPUT, find(&own, |t| t == Target::Close), false);
    assert!(!own.open && !overlay::menu_shown());
    std::fs::remove_dir_all(folder).ok();
}

#[test]
fn f9_and_the_notices_are_beddies() {
    let _one = with(true);
    stands(4 * GB);
    let run = |millis: u64| {
        for n in 0..millis / 16 {
            tequila_overlay::generated_frame();
            tequila_overlay::frame(n * 5000);
            if n % 60 == 59 {
                tequila_overlay::second(Some(97.0));
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    };
    let off = overlay::lay(OUTPUT).len();
    let mut widths = Vec::new();
    for name in ["beddie-f9-small", "beddie-f9-full"] {
        more_figures();
        run(700);
        overlay::lay(OUTPUT);
        run(3000);
        let laid = seen(name, OUTPUT);
        assert_eq!(laid.len(), off + 1, "{name}");
        // (Eleven units of 720 from the corner, as the classic engine has it.)
        assert_eq!(laid[0].at, [17, 17]);
        widths.push(laid[0].image.size);
    }
    // 280 and 316 units wide at 0.96.
    assert_eq!([widths[0][0], widths[1][0]], [269, 303]);
    assert!(widths[1][1] > widths[0][1]);
    // The start's bar, and an alert under it, both beside the figures.
    overlay::show_notice_at_top(beddie::progress(1200, 4200));
    stands(6 * GB);
    run(9000);
    let laid = seen("beddie-notices", OUTPUT);
    assert_eq!(laid.len(), off + 3);
    let right = |n: usize| laid[n].at[0] + laid[n].image.size[0];
    assert!(laid[1].at[0] > right(0) && laid[2].at[0] > right(0));
    assert!(laid[2].at[1] >= laid[1].at[1] + laid[1].image.size[1]);
    overlay::hide_top();
    // The settings over all of it, with the figures of the game at their top, and no alert.
    let folder = folder("beddie-live");
    settings::load(folder.join("settings.ini"));
    let mut own = Menu::default();
    press(&mut own, f1::TOGGLE);
    stands(3 * GB);
    run(6000);
    own.look(Instant::now());
    let view = own.view.as_ref().unwrap();
    assert!(view.fps.is_some_and(|fps| fps > 20.0) && view.limiter.is_some());
    assert_eq!(view.vram.as_ref().map(|v| (v.used, v.budget)), Some((3 * GB, 5 * GB)));
    let laid = seen("beddie-f10-live", OUTPUT);
    assert_eq!(laid.len(), off + 2);
    assert_eq!(laid.last().unwrap().image.size, [1272, 756], "the settings are over the figures");
    press(&mut own, BACK);
    std::fs::remove_dir_all(folder).ok();
    more_figures();
    run(200);
    assert_eq!(overlay::lay(OUTPUT).len(), off);
}
