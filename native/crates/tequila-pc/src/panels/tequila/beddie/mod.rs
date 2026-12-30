//! Beddie's settings (F10) in the native engine. The panel is Beddie's own (`crates/larp-overlay`), and keys, pads and the mouse do in it what they do
//! in the classic engine's F10: a choice counts as soon as it is made, and is kept a moment after the last one.
//!
//! What a choice does goes through [`crate::settings`], and through `tequila_input::mnk` for keys.
mod pages;
#[cfg(test)]
mod tests;
mod view;

use std::time::{Duration, Instant};

use larp_overlay::SettingsView;
use larp_overlay::settings::{Row, Status, Target};
use tequila_input::mnk;
use tequila_overlay::overlay::{self, advisor, beddie};

use super::controls::{self, Control};
use super::menu::{BACK, CONFIRM, DOWN, LEFT, NEXT_PAGE, PREV_PAGE, RIGHT, UP};
use crate::panels::f1;
use crate::settings::{self, Shown};
use pages::Item;

const TOGGLE: u32 = f1::TOGGLE;
const RESET: u32 = f1::RESET;
const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;
const REPEAT_AFTER: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);
/// The game gets no input until what closed the menu is let go, for this long at the most.
const SWALLOW_MAX: Duration = Duration::from_secs(2);
/// A choice is kept this long after the last step: some make the engine's targets anew, which nobody wants for each step on the way.
const KEPT_AFTER: Duration = Duration::from_millis(400);
/// The figures at the top change this often. (Each change is a whole new picture of the panel.)
const FIGURES: Duration = Duration::from_secs(1);
/// What only follows the mouse is painted no oftener.
const FOLLOWS: Duration = Duration::from_millis(33);
/// What a notch of the wheel scrolls.
const NOTCH: f32 = 100.0;

type Pick = Option<usize>;

#[derive(Clone, Copy, Default)]
struct Position {
    item: Option<Item>,
    scroll: f32,
}

/// A choice that is seen, and not kept yet.
struct Pending {
    key: &'static str,
    to: Pick,
    /// What stands in the file.
    was: Pick,
    /// It counts already ([`super::menu::previews`]).
    tried: bool,
    due: Instant,
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    Slider(Item),
    Scroll,
}

#[derive(Default)]
pub(super) struct Menu {
    pub(super) open: bool,
    page: usize,
    positions: [Position; pages::TABS.len()],
    /// What stands in each row of the view.
    items: Vec<Option<Item>>,
    view: Option<SettingsView>,
    painted: Option<Instant>,
    pending: Option<Pending>,
    status: Option<Status>,
    /// "Reset" was pressed once.
    armed: bool,
    rebind: Option<controls::Rebind>,
    drag: Option<Drag>,
    hover: Option<Target>,
    /// Something changed that only follows the mouse, and is not painted yet.
    late: bool,
    /// The selected row is to be in sight.
    reveal: bool,
    held: u32,
    repeat: Option<(u32, Instant)>,
    swallow: Option<(u32, Instant)>,
    figures: Option<Instant>,
    stats: (Option<f32>, Option<larp_overlay::Vram>),
    limiter_seen: u64,
}

impl Menu {
    /// A poll of the input: `held` are the actions, `keys` the keys that are down. Whether the menu has the input, not the game.
    pub(super) fn poll(&mut self, held: u32, keys: &[u8]) -> bool {
        self.poll_at(held, keys, Instant::now())
    }

    fn poll_at(&mut self, held: u32, keys: &[u8], now: Instant) -> bool {
        let pressed = held & !std::mem::replace(&mut self.held, held);
        if pressed & TOGGLE != 0 {
            if self.open {
                self.close(TOGGLE, now);
            } else {
                self.open = true;
                (self.swallow, self.reveal, self.figures) = (None, true, None);
                self.show(now);
            }
            return true;
        }
        if !self.open {
            return match self.swallow {
                Some((by, until)) if held & by != 0 && now < until => true,
                _ => {
                    self.swallow = None;
                    false
                }
            };
        }
        if let Some(rebind) = &mut self.rebind {
            if let Some(said) = rebind.hears(pressed & BACK != 0, held & CONFIRM != 0, keys) {
                (self.rebind, self.repeat) = (None, None);
                self.report(said);
                self.show(now);
            }
            return true;
        }
        let act = self.repeated(held, pressed, now);
        if act != 0 && (self.drag.is_none() || act & BACK != 0) {
            self.hover = None;
            self.act(act, now);
            if self.open {
                self.show(now);
            }
        } else {
            self.look(now);
        }
        true
    }

    /// Time went by: a choice is kept, figures are others.
    fn look(&mut self, now: Instant) {
        let mut again = self.limiter_seen != advisor::generation();
        if self.pending.as_ref().is_some_and(|p| now >= p.due) && self.drag.is_none() {
            self.keep();
            again = true;
        }
        if self.figures.is_none_or(|at| now.saturating_duration_since(at) >= FIGURES) {
            self.figures = Some(now);
            let stats = beddie::stats();
            again |= std::mem::replace(&mut self.stats, stats.clone()) != stats;
        }
        let late = self.late && self.painted.is_none_or(|at| now.saturating_duration_since(at) >= FOLLOWS);
        if again || late {
            self.show(now);
        }
    }

    fn repeated(&mut self, held: u32, pressed: u32, now: Instant) -> u32 {
        let mut act = pressed;
        match self.repeat {
            _ if pressed & DIRECTIONS != 0 => {
                let d = pressed & DIRECTIONS;
                self.repeat = Some((d & d.wrapping_neg(), now + REPEAT_AFTER));
            }
            Some((d, _)) if held & d == 0 => self.repeat = None,
            Some((d, at)) if now >= at => {
                act |= d;
                self.repeat = Some((d, now + REPEAT_EVERY));
            }
            _ => {}
        }
        act
    }

    fn act(&mut self, act: u32, now: Instant) {
        if act & BACK != 0 {
            return self.close(BACK, now);
        }
        if act & (NEXT_PAGE | PREV_PAGE) != 0 {
            let step = if act & PREV_PAGE != 0 { pages::TABS.len() - 1 } else { 1 };
            return self.turn_to((self.page + step) % pages::TABS.len());
        }
        self.reveal = true;
        if act & (UP | DOWN) != 0 {
            let (all, at) = (self.items.len(), self.view.as_ref().map_or(0, |v| v.selected));
            let step = if act & UP != 0 { all.saturating_sub(1) } else { 1 };
            if let Some(item) = (1..=all).find_map(|i| self.items[(at + i * step) % all]) {
                self.select(item);
            }
            return;
        }
        let Some(item) = self.selected() else { return };
        if act & (LEFT | RIGHT) != 0 {
            self.step(item, if act & LEFT != 0 { -1 } else { 1 }, now);
        } else if act & RESET != 0 {
            self.reset(item);
        } else if act & CONFIRM != 0 {
            self.press(item, now);
        }
    }

    fn selected(&self) -> Option<Item> {
        self.positions[self.page].item
    }

    fn select(&mut self, item: Item) {
        if self.selected() != Some(item) {
            self.keep();
            (self.positions[self.page].item, self.status, self.armed) = (Some(item), None, false);
        }
    }

    fn turn_to(&mut self, page: usize) {
        if page < pages::TABS.len() && page != self.page {
            self.keep();
            (self.page, self.status, self.armed, self.hover, self.reveal) = (page, None, false, None, true);
        }
    }

    fn close(&mut self, by: u32, now: Instant) {
        self.keep();
        mnk::set_capturing_rebind(false);
        self.swallow = Some((self.held & by, now + SWALLOW_MAX));
        // (That a choice could not be saved is still to be read when it is opened again.)
        self.status.take_if(|s| !s.problem);
        (self.open, self.armed, self.rebind, self.repeat, self.drag, self.hover, self.view, self.late) = (false, false, None, None, None, None, None, false);
        overlay::hide();
    }

    fn report(&mut self, said: Result<String, String>) {
        let (text, problem) = match said {
            Ok(text) => (text, false),
            Err(text) => (text, true),
        };
        self.status = (!text.is_empty()).then_some(Status { text, problem });
    }

    // ---- Choices --------------------------------------------------------------------------------------------------------------------------

    /// An option as it is seen here: with the choice that is not kept yet.
    fn seen(&self, mut o: Shown) -> Shown {
        if let Some(p) = self.pending.as_ref().filter(|p| p.key == o.def.key) {
            o.pick = p.to;
        }
        o
    }

    fn shown(&self) -> Vec<Shown> {
        settings::shown().into_iter().map(|o| self.seen(o)).collect()
    }

    fn option(&self, key: &str) -> Option<Shown> {
        settings::shown().into_iter().find(|o| o.def.key == key).map(|o| self.seen(o))
    }

    fn step(&mut self, item: Item, by: isize, now: Instant) {
        self.armed = false;
        match item {
            Item::Option(key) => {
                let Some(o) = self.option(key) else { return };
                let steps = view::Steps::of(&o);
                self.choose(&o, &steps, steps.at.saturating_add_signed(by), now);
            }
            Item::Control(control) => {
                let (choices, at) = control.choices();
                if !choices.is_empty() {
                    self.choose_control(control, at.saturating_add_signed(by).min(choices.len() - 1));
                }
            }
        }
    }

    /// The option goes to one of its places, from the left.
    fn choose(&mut self, o: &Shown, steps: &view::Steps, to: usize, now: Instant) {
        if let Some((_, by)) = &o.fixed {
            return self.report(Err(format!("{by} in the environment fixes this value.")));
        }
        let to = to.min(steps.picks.len() - 1);
        if to != steps.at {
            self.want(o, steps.picks[to], now);
        }
    }

    fn want(&mut self, o: &Shown, to: Pick, now: Instant) {
        let key = o.def.key;
        if self.pending.as_ref().is_some_and(|p| p.key != key) {
            self.keep();
        }
        let tries = super::menu::previews(o.def);
        let p = self.pending.get_or_insert(Pending { key, to, was: o.pick, tried: false, due: now });
        (p.to, p.due) = (to, now + KEPT_AFTER);
        self.status = None;
        if tries {
            p.tried = true;
            if let Err(why) = settings::try_pick(key, to) {
                self.report(Err(why));
            }
        }
    }

    /// The choice that was seen counts, and is written into the file. (If that fails it is as it was, and can be tried again.)
    fn keep(&mut self) {
        let Some(Pending { key, to, was, tried, .. }) = self.pending.take() else { return };
        if to == was {
            if tried {
                _ = settings::try_pick(key, was);
            }
            return;
        }
        if let Err(why) = settings::choose(key, to) {
            tracing::warn!("menu: {key}: {why}");
            _ = settings::try_pick(key, was);
            self.report(Err("Could not save settings.ini. Check file access and try again.".into()));
        }
    }

    fn choose_control(&mut self, control: Control, to: usize) {
        if !self.listens(control) {
            return;
        }
        if control.choices().1 != to {
            let said = control.choose(to);
            // (It says so itself, and only in words.)
            self.report(if said.starts_with("Could not") { Err(said) } else { Ok(String::new()) });
        }
    }

    /// Whether keyboard and mouse are used at all; what a pad does is apart from that.
    fn listens(&mut self, control: Control) -> bool {
        let does = mnk::enabled() || matches!(control, Control::Pad(_));
        if !does {
            self.report(Err(view::INACTIVE.into()));
        }
        does
    }

    /// Enter, or a click on what a row has at its right.
    fn press(&mut self, item: Item, now: Instant) {
        let armed = std::mem::take(&mut self.armed);
        match item {
            Item::Option(key) => {
                // (From the last one back to the first, so that one key goes through all of them.)
                let Some(o) = self.option(key) else { return };
                let steps = view::Steps::of(&o);
                self.choose(&o, &steps, (steps.at + 1) % steps.picks.len(), now);
            }
            Item::Control(control) if !self.listens(control) => {}
            Item::Control(Control::Bind(n)) => (self.rebind, self.status) = (Some(controls::Rebind::new(n)), None),
            Item::Control(Control::Reset) if !armed => (self.armed, self.status) = (true, None),
            Item::Control(Control::Reset) => {
                self.report(mnk::reset_defaults().map(|_| "Controls are back to their defaults.".into()).map_err(|e| format!("Could not reset bindings.ini ({e}).")));
            }
            Item::Control(control) => {
                let (choices, at) = control.choices();
                if !choices.is_empty() {
                    self.choose_control(control, (at + 1) % choices.len());
                }
            }
        }
    }

    /// Back to what it is by itself, at once.
    fn reset(&mut self, item: Item) {
        self.armed = false;
        match item {
            Item::Option(key) => {
                let Some(o) = self.option(key).filter(|o| o.fixed.is_none()) else { return };
                if o.pick.is_some() || self.pending.is_some() {
                    self.want(&o, None, Instant::now());
                    self.keep();
                }
            }
            Item::Control(control @ Control::Bind(n)) if self.listens(control) => {
                let of = &mnk::CONTROLS[n];
                let done = mnk::set_binding_text(of.key, of.default_text);
                self.report(done.map(|_| format!("{}: {}", of.label, of.default_text)).map_err(|e| format!("Could not save bindings.ini ({e}).")));
            }
            Item::Control(_) => {}
        }
    }

    // ---- The mouse ------------------------------------------------------------------------------------------------------------------------

    fn target(&self, picture: [u32; 2], at: [f32; 2]) -> Option<(larp_overlay::Point, Option<Target>)> {
        let point = beddie::settings_point((picture[0], picture[1]), at)?;
        Some((point, self.view.as_ref()?.target(point)))
    }

    fn item_at(&self, row: usize) -> Option<Item> {
        self.items.get(row).copied().flatten()
    }

    /// The left button went down at a place of the window (parts of its width and height).
    pub(super) fn click(&mut self, picture: [u32; 2], at: [f32; 2], right: bool) {
        if !self.open || right || self.rebind.is_some() {
            return;
        }
        let now = Instant::now();
        let Some((_, Some(target))) = self.target(picture, at) else { return };
        let row = match target {
            Target::Row(i) | Target::Previous(i) | Target::Next(i) | Target::Switch(i) | Target::Slider(i, _) | Target::Press(i) => self.item_at(i),
            _ => None,
        };
        if let Some(item) = row {
            self.select(item);
        }
        match (target, row) {
            (Target::Close, _) => return self.close(0, now),
            (Target::Tab(i), _) => self.turn_to(i),
            (Target::Previous(_), Some(item)) => self.step(item, -1, now),
            (Target::Next(_), Some(item)) => self.step(item, 1, now),
            (Target::Switch(_) | Target::Press(_), Some(item)) => self.press(item, now),
            (Target::Slider(_, part), Some(item)) => {
                self.drag = Some(Drag::Slider(item));
                self.slide(item, part, now);
            }
            (Target::Reset, _) => {
                if let Some(item) = self.selected() {
                    self.reset(item);
                }
            }
            (Target::Scrollbar(to), _) => {
                self.drag = Some(Drag::Scroll);
                self.positions[self.page].scroll = to;
            }
            _ => {}
        }
        self.show(now);
    }

    fn slide(&mut self, item: Item, part: f32, now: Instant) {
        let place = |count: usize| (part.clamp(0.0, 1.0) * count.saturating_sub(1) as f32).round() as usize;
        match item {
            Item::Option(key) => {
                let Some(o) = self.option(key) else { return };
                let steps = view::Steps::of(&o);
                self.choose(&o, &steps, place(steps.picks.len()), now);
            }
            Item::Control(control) => self.choose_control(control, place(control.choices().0.len())),
        }
    }

    /// The wheel, in notches: up is more.
    pub(super) fn wheel(&mut self, notches: f32) {
        if let Some(view) = self.view.as_ref().filter(|_| self.open && self.drag.is_none()) {
            self.positions[self.page].scroll = (view.scroll - notches * NOTCH).clamp(0.0, view.scroll_most());
            self.late = true;
        }
    }

    /// Where the mouse is, and whether its button is down: what it is on is lit, and what it drags follows it.
    pub(super) fn follow(&mut self, picture: [u32; 2], at: Option<[f32; 2]>, down: bool) {
        self.follow_at(picture, at, down, Instant::now());
    }

    fn follow_at(&mut self, picture: [u32; 2], at: Option<[f32; 2]>, down: bool, now: Instant) {
        if !self.open || self.rebind.is_some() {
            return;
        }
        let there = at.and_then(|at| self.target(picture, at));
        if let Some(drag) = self.drag {
            if let (Some((point, _)), Some(view)) = (there, &self.view) {
                match drag {
                    Drag::Scroll => self.positions[self.page].scroll = view.scroll_at(point),
                    Drag::Slider(item) => {
                        if let Some(row) = self.items.iter().position(|&i| i == Some(item)) {
                            let part = view.slider_fraction(row, point);
                            self.slide(item, part, now);
                        }
                    }
                }
                self.late = true;
            }
            if !down {
                self.drag = None;
            }
            return;
        }
        // (Where on a track or a bar it is changes nothing about what is lit.)
        let hover = there.and_then(|(_, target)| target).map(|target| match target {
            Target::Slider(i, _) => Target::Slider(i, 0.0),
            Target::Scrollbar(_) => Target::Scrollbar(0.0),
            other => other,
        });
        self.late |= std::mem::replace(&mut self.hover, hover) != hover;
    }

    // ---- The panel ------------------------------------------------------------------------------------------------------------------------

    fn show(&mut self, now: Instant) {
        (self.late, self.painted, self.limiter_seen) = (false, Some(now), advisor::generation());
        if self.figures.is_none() {
            (self.figures, self.stats) = (Some(now), beddie::stats());
        }
        let view = self.build();
        if self.view.as_ref() != Some(&view) || !overlay::menu_shown() {
            overlay::show_settings(view.clone());
            self.view = Some(view);
        }
    }

    fn build(&mut self) -> SettingsView {
        let shown = self.shown();
        let (mut rows, mut items) = (Vec::new(), Vec::new());
        for (group, of) in pages::page(self.page, &shown) {
            rows.push(Row::Heading { title: group.title.into(), note: group.note.map(str::to_owned), major: group.major });
            items.push(None);
            for item in of {
                if let Some(setting) = self.row(item, &shown) {
                    rows.push(Row::Setting(setting));
                    items.push(Some(item));
                }
            }
        }
        let position = self.positions[self.page];
        let selected = position.item.and_then(|item| items.iter().position(|&i| i == Some(item)));
        let selected = selected.or_else(|| items.iter().position(Option::is_some)).unwrap_or_default();
        let item = items.get(selected).copied().flatten();
        let mut view = SettingsView {
            version: beddie::version().into(),
            tabs: pages::TABS.map(str::to_owned).into(),
            tab: self.page,
            limiter: beddie::limiter(),
            fps: self.stats.0,
            vram: self.stats.1.clone(),
            rows,
            selected,
            scroll: position.scroll,
            info: item.map(|item| self.info(item, &shown)).unwrap_or_default(),
            status: self.status.clone().or_else(|| item.and_then(|item| self.stands(item, &shown))),
            hints: view::hints(self.rebind.is_some()),
            hover: self.hover,
        };
        view.scroll = view.scroll.clamp(0.0, view.scroll_most());
        if std::mem::take(&mut self.reveal) && item.is_some() {
            view.scroll = view.scroll_to(selected);
        }
        self.items = items;
        self.positions[self.page] = Position { item, scroll: view.scroll };
        view
    }
}
