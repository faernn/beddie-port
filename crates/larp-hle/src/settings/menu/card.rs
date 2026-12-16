//! Beddie: how the F10 menu looks. The options at the left, the one under
//! the cursor at the right with what it does and what it can be. Only drawn
//! here; what the keys do is the menu's ([`super`]).

use larp_game::settings::{Target, When};
use larp_gpu::overlay::advisor;
use larp_gpu::overlay::sheet::{Align, Face, Ink, Item, Sheet, Slider, fit, wrap};
use larp_gpu::overlay::words::{brief, say, t, title};

use super::{
    CONTROLS_PAGE, ControlRow, PAGE_NAMES, State, VISIBLE, control_choice_count, control_choice_text,
    control_current_idx, control_row_view, control_rows, fov, hidden, index, mnk, on_page, pick,
};

const WIDE: f32 = 1160.0;
const HIGH: f32 = 690.0;
/// The list's side, and the text of the other.
const SIDE: f32 = 510.0;
const LEFT: f32 = SIDE + 36.0;
const RIGHT: f32 = WIDE - 34.0;
const LIST_TOP: f32 = 66.0;
const ROW: f32 = 41.0;
/// From here down: when a change counts, notes, the limiter and the keys.
const FOOT: f32 = 556.0;

/// An option of the list.
struct Line {
    label: String,
    value: String,
    /// Not left at its default.
    set: bool,
}

/// What the right side says.
#[derive(Default)]
struct Detail {
    title: String,
    about: String,
    /// What can be chosen, its place in the menu's count, and the one the
    /// cursor is on and the one that holds.
    choices: Vec<(usize, String)>,
    cursor: usize,
    holds: usize,
    /// In place of choices: a key to press, or the one that is bound.
    key: Option<(String, bool)>,
    /// The slider's filled part.
    slider: Option<f32>,
    effect: (String, Ink),
    note: String,
}

fn when_ink(when: When) -> Ink {
    if matches!(when, When::Now | When::Reset) { Ink::Good } else { Ink::Warn }
}

fn option_line(s: &State, o: usize) -> Line {
    let opt = &s.opts[o];
    let set = opt.env.is_some() || opt.wanted.is_some();
    let text = opt.env.as_ref().map_or_else(|| opt.text(opt.wanted), |(text, _)| text.clone());
    Line { label: t(opt.def.label).into(), value: brief(&text), set }
}

fn option_detail(s: &State, o: usize) -> Detail {
    let opt = &s.opts[o];
    let when = opt.when(s.live);
    let holds = index(opt.wanted);
    let cursor = s.menu.edit.unwrap_or(holds);
    let mut d = Detail {
        title: t(opt.def.label).into(),
        about: t(opt.def.about).into(),
        cursor,
        holds,
        effect: (
            match when {
                When::Now => t("Takes effect at once.").into(),
                When::Reset => t("Takes effect at once, with a short pause.").into(),
                When::Start(_) => t("Takes effect the next time the game starts.").into(),
            },
            when_ink(when),
        ),
        ..Detail::default()
    };
    let in_run = if opt.wanted != opt.running && matches!(when, When::Start(_)) {
        say("This run: {0}.", &[&title(&opt.text(opt.running))])
    } else {
        t(&super::super::ours_status(opt.def)).to_owned()
    };
    d.note = in_run;
    if let (Some((text, _)), Some(var)) = (&opt.env, opt.def.env) {
        d.effect = (say("Fixed from outside by {0}, so not changed here.", &[&format!("{var}={text}")]), Ink::Warn);
    } else if s.manager.is_none() && opt.def.target.in_block() {
        d.note = t("No hooks for this build: the title's settings are not changed.").into();
    }
    let n = opt.def.choices.len();
    if opt.def.target == Target::FirstPersonFov {
        d.key = Some((title(&opt.text(pick(cursor))), s.menu.edit.is_some()));
        d.slider = Some(cursor as f32 / n as f32);
    } else if opt.env.is_none() {
        d.choices = (0..=n).filter(|&i| !hidden(opt.def, i)).map(|i| (i, title(&opt.text(pick(i))))).collect();
    }
    d
}

fn control_line(item: ControlRow) -> Line {
    let (label, text, _, _) = control_row_view(item);
    Line { label: t(label).into(), value: brief(&text), set: matches!(item, ControlRow::Bind(_)) }
}

fn control_detail(s: &State, item: ControlRow) -> Detail {
    let (label, text, when, about) = control_row_view(item);
    let listening = s.menu.rebind.is_some();
    let holds = control_current_idx(item);
    let mut d = Detail {
        title: t(label).into(),
        about: t(about).into(),
        cursor: s.menu.edit.unwrap_or(holds),
        holds,
        choices: (0..control_choice_count(item)).map(|i| (i, title(&control_choice_text(item, i)))).collect(),
        ..Detail::default()
    };
    d.effect = match item {
        _ if listening => (t("Esc cancels, Delete leaves it without a key.").into(), Ink::Warn),
        ControlRow::Bind(i) => {
            (say("Default: {0}. A new key counts at once.", &[&title(mnk::CONTROLS[i].default_text)]), Ink::Good)
        }
        _ if when == "next start" => (t("Takes effect the next time the game starts.").into(), Ink::Warn),
        _ => (t("Takes effect at once.").into(), Ink::Good),
    };
    if d.choices.is_empty() {
        d.key = Some(if listening {
            (t("Press a key or a mouse button...").into(), true)
        } else {
            (title(&text), false)
        });
    }
    if mnk::bindings_path().is_none() {
        d.note = t("Mouse and keyboard are off (LARP_MNK=0, Enabled=0 or an invalid bindings.ini).").into();
    }
    d
}

/// A thin bar at `x` from `top` that says which `shown` of `all` from `first`
/// on are seen; none where all are.
fn scroll(s: &mut Sheet, x: f32, top: f32, tall: f32, first: usize, shown: usize, all: usize) {
    if shown >= all {
        return;
    }
    let of = |n: usize| tall * n as f32 / all as f32;
    s.fill([x, top, 4.0, tall], Ink::Surface);
    s.fill([x, top + of(first), 4.0, of(shown)], Ink::Faint);
}

fn draw_list(s: &mut Sheet, page: usize, lines: &[Line], at: usize, top: usize, editing: bool) {
    s.fill([0.0, 0.0, SIDE, HIGH], Ink::Raised);
    let mut x = 26.0;
    for (i, name) in PAGE_NAMES.iter().enumerate() {
        let on = i == page;
        let face = if on { Face::Title } else { Face::Medium };
        let end = s.text(x, 34.0, 20.0, face, if on { Ink::Accent } else { Ink::Muted }, t(name));
        if on {
            s.fill([x, 50.0, end - x, 3.0], Ink::Accent);
        }
        x = end + 26.0;
    }
    for (n, line) in lines.iter().enumerate().skip(top).take(VISIBLE) {
        let y = LIST_TOP + (n - top) as f32 * ROW;
        let on = n == at;
        if on {
            s.fill([0.0, y, SIDE - 12.0, ROW], if editing { Ink::Chosen } else { Ink::Accent });
        }
        let middle = y + ROW / 2.0;
        let (label, figure) = match (on, editing) {
            (true, false) => (Ink::OnAccent, Ink::OnAccent),
            _ => (Ink::Text, if line.set { Ink::Accent } else { Ink::Muted }),
        };
        let face = if on { Face::Bold } else { Face::Medium };
        let value = fit(&line.value, 19.0, face, 190.0);
        let start = s.right(SIDE - 26.0, middle, 19.0, face, figure, &value);
        s.text(26.0, middle, 20.0, face, label, &fit(&line.label, 20.0, face, start - 26.0 - 18.0));
    }
    scroll(s, SIDE - 8.0, LIST_TOP, ROW * VISIBLE as f32, top, VISIBLE, lines.len());
    s.text(26.0, HIGH - 25.0, 17.0, Face::Medium, Ink::Faint, &format!("{} / {}", at + 1, lines.len()));
}

fn draw_detail(s: &mut Sheet, d: &Detail, editing: bool) {
    let room = RIGHT - LEFT;
    s.text(LEFT, 48.0, 34.0, Face::Title, Ink::Text, &fit(&d.title, 34.0, Face::Title, room));
    let mut y = 92.0;
    for line in wrap(&d.about, 20.0, Face::Medium, room, 5) {
        s.text(LEFT, y, 20.0, Face::Medium, Ink::Muted, &line);
        y += 27.0;
    }
    y += 4.0;
    if let Some((text, hot)) = &d.key {
        s.fill([LEFT, y, room, 64.0], if *hot { Ink::Chosen } else { Ink::Surface });
        if *hot {
            s.frame([LEFT, y, room, 64.0], 2.0, Ink::Accent);
        }
        s.items.push(Item::Text {
            x: LEFT + room / 2.0,
            middle: y + 32.0,
            size: 26.0,
            face: Face::Title,
            align: Align::Center,
            ink: Ink::Text,
            text: fit(text, 26.0, Face::Title, room - 40.0),
        });
        y += 64.0 + 34.0;
    }
    if let Some(filled) = d.slider {
        let wide = room - 150.0;
        s.fill([LEFT, y - 4.0, wide, 8.0], Ink::Surface);
        s.fill([LEFT, y - 4.0, wide * filled, 8.0], Ink::Accent);
        s.fill([LEFT + wide * filled - 5.0, y - 14.0, 10.0, 28.0], Ink::Text);
        let reset = [RIGHT - 120.0, y - 20.0, 120.0, 40.0];
        s.fill(reset, Ink::Surface);
        s.center(RIGHT - 60.0, y, 19.0, Face::Bold, Ink::Text, t("Reset"));
        s.slider = Some(Slider {
            track: [LEFT, y - 4.0, wide, 8.0],
            columns: [f32::from(fov::START), f32::from(fov::END)],
            reset,
            reset_column: f32::from(fov::RESET.start) + 1.0,
        });
    }
    // The choices, as many as there is room for, about the cursor.
    const CHOICE: f32 = 47.0;
    let most = (((FOOT - 14.0 - y) / CHOICE) as usize).max(1);
    let on = d.choices.iter().position(|c| c.0 == d.cursor).unwrap_or(0);
    let first = on.saturating_sub(most / 2).min(d.choices.len().saturating_sub(most));
    let wide = if d.choices.len() > most { room - 16.0 } else { room };
    for (n, (i, text)) in d.choices.iter().enumerate().skip(first).take(most) {
        let at = [LEFT, y + (n - first) as f32 * CHOICE, wide, CHOICE - 6.0];
        let middle = at[1] + at[3] / 2.0;
        let hot = *i == d.cursor;
        let (back, ink) = match (hot, editing) {
            (true, true) => (Ink::Accent, Ink::OnAccent),
            (true, false) => (Ink::Chosen, Ink::Text),
            _ => (Ink::Surface, Ink::Text),
        };
        s.fill(at, back);
        if hot && !editing {
            s.frame(at, 2.0, Ink::Accent);
        }
        let mut end = LEFT + wide - 18.0;
        if *i == d.holds {
            let ink = if hot && editing { Ink::OnAccent } else { Ink::Muted };
            end = s.right(end, middle, 17.0, Face::Medium, ink, t("now in use")) - 14.0;
        }
        s.text(LEFT + 18.0, middle, 20.0, Face::Bold, ink, &fit(text, 20.0, Face::Bold, end - LEFT - 18.0));
    }
    scroll(s, RIGHT - 4.0, y, most as f32 * CHOICE - 6.0, first, most, d.choices.len());

    s.fill([LEFT, FOOT + 9.0, 10.0, 10.0], d.effect.1);
    s.text(LEFT + 20.0, FOOT + 14.0, 18.0, Face::Bold, d.effect.1, &fit(&d.effect.0, 18.0, Face::Bold, room - 20.0));
    for (n, line) in wrap(&d.note, 17.0, Face::Medium, room, 1).iter().enumerate() {
        s.text(LEFT, FOOT + 42.0 + n as f32 * 22.0, 17.0, Face::Medium, Ink::Muted, line);
    }
}

/// The menu as it stands.
pub(super) fn sheet(s: &State) -> Sheet {
    let page = s.menu.page;
    let editing = s.menu.edit.is_some() || s.menu.rebind.is_some();
    let (lines, at, detail) = if page == CONTROLS_PAGE {
        let rows = control_rows();
        let at = s.menu.cursor[page].min(rows.len().saturating_sub(1));
        (rows.iter().map(|&r| control_line(r)).collect::<Vec<_>>(), at, rows.get(at).map(|&r| control_detail(s, r)))
    } else {
        let list = on_page(s, page);
        let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
        (list.iter().map(|&o| option_line(s, o)).collect(), at, list.get(at).map(|&o| option_detail(s, o)))
    };
    let mut out = Sheet::new(WIDE, HIGH);
    draw_list(&mut out, page, &lines, at, s.menu.top[page], editing);
    let mut detail = detail.unwrap_or_default();
    let fov = detail.slider.is_some();
    if let Some(note) = &s.menu.note {
        detail.note = t(note).into();
    }
    draw_detail(&mut out, &detail, editing);

    // What limits the frame rate, so opening F10 says what to change.
    out.fill([LEFT, HIGH - 74.0, RIGHT - LEFT, 1.0], Ink::Line);
    let end = out.text(LEFT, HIGH - 53.0, 17.0, Face::Medium, Ink::Muted, t("Held back by:")) + 8.0;
    let (text, tip, ink) = match advisor::latest() {
        Some(d) => (d.said(), d.tip().map_or("", t), if d.is_memory() { Ink::Bad } else { Ink::Text }),
        None => (t("measuring...").to_owned(), "", Ink::Muted),
    };
    let end = out.text(end, HIGH - 53.0, 17.0, Face::Bold, ink, &text) + 12.0;
    out.text(end, HIGH - 53.0, 17.0, Face::Medium, Ink::Muted, &fit(tip, 17.0, Face::Medium, RIGHT - end));
    let keys = if s.menu.rebind.is_some() {
        "Esc: cancel   Delete: no key"
    } else if fov && editing {
        "Left/Right: adjust   Down: reset   Enter or A: save   Esc or B: cancel"
    } else if editing {
        "Arrows: choose   Enter or A: save   Esc or B: cancel"
    } else {
        "Up/Down: move   Left/Right: page   Enter or A: change   F10: close"
    };
    out.text(LEFT, HIGH - 25.0, 17.0, Face::Medium, Ink::Faint, &fit(t(keys), 17.0, Face::Medium, RIGHT - LEFT));
    // The theme's line around it, and its colour along the top.
    out.frame([0.0, 0.0, WIDE, HIGH], 1.0, Ink::Line);
    out.fill([0.0, 0.0, WIDE, 3.0], Ink::Accent);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::menu::{HDR_FX_PAGE, PICTURE_PAGE, UNTESTED_PAGE, tests::menu_with_options};
    use larp_gpu::overlay::{sheet, words};

    /// Where an item's text runs.
    fn span(item: &Item) -> Option<(f32, f32, f32, &str)> {
        let Item::Text { x, middle, size, face, align, text, .. } = item else { return None };
        let w = sheet::width(text, *size, *face);
        let from = match align {
            Align::Left => *x,
            Align::Center => x - w / 2.0,
            Align::Right => x - w,
        };
        Some((from, from + w, *middle, text))
    }

    #[test]
    fn every_option_and_its_choices_are_drawn_apart_and_inside() {
        let mut s = menu_with_options();
        for page in [PICTURE_PAGE, HDR_FX_PAGE, UNTESTED_PAGE, CONTROLS_PAGE] {
            s.menu.page = page;
            let n = if page == CONTROLS_PAGE { control_rows().len() } else { on_page(&s, page).len() };
            for at in 0..n {
                s.menu.cursor[page] = at;
                s.menu.top[page] = at.saturating_sub(VISIBLE - 1);
                for edit in [None, Some(0), Some(1)] {
                    s.menu.edit = edit;
                    let made = sheet(&s);
                    let spans: Vec<_> = made.items.iter().filter_map(span).filter(|s| !s.3.is_empty()).collect();
                    for (i, a) in spans.iter().enumerate() {
                        assert!(a.0 >= 20.0 && a.1 <= WIDE - 20.0 && a.2 < HIGH - 10.0, "{page} {at}: {a:?}");
                        for b in &spans[i + 1..] {
                            let apart = a.1 <= b.0 || b.1 <= a.0 || (a.2 - b.2).abs() > 13.0;
                            assert!(apart, "{page} {at} {edit:?}: {a:?} on {b:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_help_of_every_option_is_shown_whole() {
        for def in larp_game::settings::SETTINGS {
            for about in [def.about, words::turkish_of(def.about)] {
                let lines = wrap(about, 20.0, Face::Medium, RIGHT - LEFT, 5);
                assert!(lines.iter().all(|l| !l.ends_with('…')), "{}: {about}", def.key);
            }
        }
    }

    #[test]
    fn everything_the_menu_writes_has_a_turkish_line() {
        let mut missing = std::collections::BTreeSet::new();
        let mut need = |text: &str| {
            let plain = !text.chars().any(char::is_alphabetic);
            if !plain && !words::known(text) {
                missing.insert(text.to_owned());
            }
        };
        for def in larp_game::settings::SETTINGS {
            need(def.label);
            need(def.about);
            for c in def.choices.iter().filter(|_| def.target != Target::FirstPersonFov) {
                // Sizes and 2x read the same; names are in `words::title`.
                let figure = c.text.starts_with(|c: char| c.is_ascii_digit()) && !c.text.contains(' ');
                if !figure && !["dlss", "fsr", "xess", "rcas", "cas"].contains(&c.text) {
                    need(c.text);
                }
            }
        }
        for item in control_rows() {
            let (label, _, _, about) = control_row_view(item);
            need(label);
            need(about);
            for i in 0..control_choice_count(item) {
                need(&control_choice_text(item, i));
            }
        }
        PAGE_NAMES.iter().for_each(|name| need(name));
        assert!(missing.is_empty(), "{missing:#?}");
    }
}
