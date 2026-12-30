//! A row of the settings, and what is said of the one that is selected.
use larp_game::settings::When;
use larp_overlay::KeyHint;
use larp_overlay::settings::{Control as Shape, Info, Setting, Status, Tag};
use tequila_input::mnk;

use super::pages::{self, Item, Kind};
use super::{Menu, Pick};
use crate::panels::tequila::controls::Control;
use crate::panels::tequila::menu;
use crate::settings::{self, Shown};

pub(super) const INACTIVE: &str = "Mouse and keyboard are inactive. Check Enabled=1 in bindings.ini.";

/// An option's places from the left to the right, and the one it is at.
pub(super) struct Steps {
    pub(super) picks: Vec<Pick>,
    pub(super) at: usize,
}

impl Steps {
    pub(super) fn of(o: &Shown) -> Self {
        let order = pages::order(o.def);
        // (What it is by itself has a place of its own where it is none of the choices, or nobody knows it.)
        let apart = !o.def.choices.iter().any(|c| pages::same(c.text, &o.usual));
        let picks: Vec<Pick> = apart.then_some(None).into_iter().chain(order.into_iter().map(Some)).collect();
        let is = pages::stands(o).map(|c| c.text);
        let at = picks.iter().position(|p| p.map(|n| o.def.choices[n].text) == is).unwrap_or(0);
        Self { picks, at }
    }
}

/// A default that takes a sentence to say.
fn told(o: &Shown) -> bool {
    o.usual.chars().count() > 16
}

fn usual(o: &Shown) -> String {
    match o.usual.as_str() {
        "" => "Game".into(),
        _ if told(o) => "Automatic".into(),
        text => pages::said(o.def.key, text),
    }
}

fn value(o: &Shown, pick: Pick) -> String {
    pick.map_or_else(|| usual(o), |n| pages::said(o.def.key, o.def.choices[n].text))
}

fn waits(o: &Shown) -> bool {
    matches!(settings::when_of(o.def), When::Start(_)) && o.pick != o.running
}

pub(super) fn hints(listening: bool) -> Vec<KeyHint> {
    let hint = |keys: &[&str], action: &str| KeyHint { keys: keys.iter().map(|k| (*k).into()).collect(), action: action.into() };
    if listening {
        return vec![hint(&["Esc"], "Cancel"), hint(&["Delete"], "Clear"), hint(&["F10"], "Hide")];
    }
    vec![hint(&["↑", "↓"], "Move"), hint(&["←", "→"], "Change"), hint(&["Tab"], "Next tab"), hint(&["F10"], "Hide")]
}

fn is_key_default(n: usize) -> bool {
    let plain = |keys: &str| keys.to_ascii_lowercase().split(',').map(|k| k.trim().to_owned()).collect::<Vec<_>>();
    plain(&mnk::format_binding(mnk::CONTROLS[n].key)) == plain(mnk::CONTROLS[n].default_text)
}

impl Menu {
    pub(super) fn row(&self, item: Item, shown: &[Shown]) -> Option<Setting> {
        Some(match item {
            Item::Option(key) => {
                let o = shown.iter().find(|o| o.def.key == key)?;
                let label = pages::label(o.def).into();
                if let Some((fixed, _)) = &o.fixed {
                    return Some(Setting { label, control: Shape::Fixed(pages::said(key, fixed)), changed: false, tag: Some("Environment".into()) });
                }
                let steps = Steps::of(o);
                let (index, count, value) = (steps.at, steps.picks.len(), value(o, o.pick));
                let control = match pages::kind(o.def, count) {
                    Kind::Switch => Shape::Switch(pages::stands(o).is_some_and(|c| c.value > 0.0)),
                    Kind::Slider => Shape::Slider { value, fraction: index as f32 / (count - 1).max(1) as f32 },
                    Kind::Stepper => Shape::Stepper { value, index, count },
                };
                let changed = o.pick.is_some_and(|n| !pages::same(o.def.choices[n].text, &o.usual));
                Setting { label, control, changed, tag: waits(o).then(|| Tag::from("Next start")) }
            }
            Item::Control(control) => {
                let (label, value, when, _) = control.view();
                let shape = match control {
                    Control::Bind(n) => Shape::Key { text: value, listening: self.rebind.as_ref().is_some_and(|r| r.control() == n) },
                    Control::Reset => Shape::Button(if self.armed { "Press again to reset" } else { "Reset" }.into()),
                    _ => {
                        let (choices, index) = control.choices();
                        match choices.as_slice() {
                            [a, b] if a == "off" && b == "on" => Shape::Switch(index == 1),
                            _ if matches!(control, Control::Aim | Control::Stick) => {
                                Shape::Slider { value, fraction: index as f32 / (choices.len() - 1).max(1) as f32 }
                            }
                            _ => Shape::Stepper { value: larp_overlay::words::title(&value), index, count: choices.len() },
                        }
                    }
                };
                let changed = matches!(control, Control::Bind(n) if !is_key_default(n));
                Setting { label: label.into(), control: shape, changed, tag: (when == "next start").then(|| Tag::from("Next start")) }
            }
        })
    }

    pub(super) fn info(&self, item: Item, shown: &[Shown]) -> Info {
        let fact = |name: &str, value: String| (name.to_owned(), value);
        match item {
            Item::Option(key) => {
                let Some(o) = shown.iter().find(|o| o.def.key == key) else { return Info::default() };
                let title = pages::label(o.def).into();
                let about = if told(o) { format!("{} Automatic: {}.", o.def.about, o.usual) } else { o.def.about.into() };
                if let Some((_, by)) = &o.fixed {
                    let notice = Some(format!("The environment variable {by} fixes this value."));
                    return Info { title, notice, about, ..Info::default() };
                }
                let applies = match settings::when_of(o.def) {
                    When::Now => "Now",
                    When::Reset => "Now, the picture resets once",
                    When::Start(_) => "Next start",
                };
                let facts = vec![fact("Applies", applies.into()), fact("Default", usual(o))];
                Info { title, notice: None, about, facts, reset: o.pick.is_some() }
            }
            Item::Control(control) => {
                let (title, _, when, about) = control.view();
                let mut facts = Vec::new();
                if control != Control::Reset {
                    facts.push(fact("Applies", if when == "next start" { "Next start" } else { "Now" }.into()));
                }
                let mut reset = false;
                if let Control::Bind(n) = control {
                    facts.push(fact("Default", mnk::CONTROLS[n].default_text.into()));
                    reset = !is_key_default(n);
                }
                if matches!(control, Control::Pad(_)) {
                    facts.push(fact("Kept", "Until the game closes".into()));
                }
                Info { title: title.into(), notice: None, about: about.into(), facts, reset }
            }
        }
    }

    /// How it stands, where somebody can say.
    pub(super) fn stands(&self, item: Item, shown: &[Shown]) -> Option<Status> {
        let said = |text: String, problem| (!text.is_empty()).then_some(Status { text, problem });
        match item {
            Item::Control(_) if self.rebind.is_some() => said("Press a key or Mouse1 to Mouse5.".into(), false),
            Item::Control(Control::Pad(_)) => None,
            Item::Control(_) => if mnk::enabled() { None } else { said(INACTIVE.into(), true) },
            Item::Option(key) => {
                let o = shown.iter().find(|o| o.def.key == key)?;
                if waits(o) { said(format!("This run: {}", value(o, o.running)), false) } else { said(menu::status(o), false) }
            }
        }
    }
}
