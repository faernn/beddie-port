//! Beddie: the language of the panels over the game. Turkish where the
//! launcher asks for it (`LARP_OVERLAY_LANG=tr`), else English as written in
//! the code. `tr.txt` has a line for each text: English, a tab, Turkish. A
//! text with no line stays English.

use std::collections::HashMap;
use std::sync::OnceLock;

const TURKISH: &str = include_str!("tr.txt");

fn turkish() -> bool {
    // Beddie 3.0: the panels draw English. The embedded faces lack several
    // Turkish glyphs (ş, ı, ğ fell back to '?'), so `LARP_OVERLAY_LANG=tr`
    // is read but not applied; the table below stays for a fuller face.
    let _ = TURKISH;
    false
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| {
        TURKISH.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.trim_end_matches('\r').split_once('\t')).collect()
    })
}

/// Whether `tr.txt` has `english` (for the tests of those who write texts).
pub fn known(english: &str) -> bool {
    table().contains_key(english)
}

/// `english` in Turkish whatever the panels' language is (for the same).
pub fn turkish_of(english: &str) -> &str {
    in_language(english, true)
}

fn in_language<'a>(english: &'a str, tr: bool) -> &'a str {
    if tr { table().get(english).copied().unwrap_or(english) } else { english }
}

/// `english` in the panels' language.
pub fn t(english: &str) -> &str {
    in_language(english, turkish())
}

/// [`t`] with `{0}`, `{1}` in place of `parts`.
pub fn say(english: &str, parts: &[&str]) -> String {
    let mut text = t(english).to_owned();
    for (i, part) in parts.iter().enumerate() {
        text = text.replace(&format!("{{{i}}}"), part);
    }
    text
}

/// A figure with `places` decimals, with the language's decimal mark.
pub fn number(value: f64, places: usize) -> String {
    let text = format!("{value:.places$}");
    if turkish() { text.replace('.', ",") } else { text }
}

pub fn percent(value: f32) -> String {
    if turkish() { format!("%{value:.0}") } else { format!("{value:.0}%") }
}

/// A setting's value as the file has it: "default (off)" and the like have
/// their words said one by one, numbers stay.
pub fn value(text: &str) -> String {
    value_in(text, turkish())
}

/// [`value`] as a figure of its own: with a capital.
pub fn title(text: &str) -> String {
    capital(&value(text), turkish())
}

/// [`title`] for a narrow place, where a colour says what is a default: of
/// "default (off)" only "Off".
pub fn brief(text: &str) -> String {
    let inner = ["default (", "title ("].iter().find_map(|p| text.strip_prefix(p)?.strip_suffix(')'));
    title(inner.unwrap_or(text))
}

fn capital(text: &str, tr: bool) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some('i') if tr => format!("İ{}", letters.as_str()),
        Some(c) => c.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

fn value_in(text: &str, tr: bool) -> String {
    // Names are written as their makers do, in every language.
    let named = |text| match text {
        "dlss" => Some("DLSS"),
        "fsr" => Some("FSR"),
        "xess" => Some("XeSS"),
        "rcas" => Some("RCAS"),
        "cas" => Some("CAS"),
        _ => None,
    };
    if let Some(name) = named(text) {
        return name.to_owned();
    }
    if let Some(degrees) = text.strip_suffix(" deg") {
        return format!("{degrees}°");
    }
    if text == "title" && !tr {
        return "game's value".to_owned();
    }
    for (outer, said) in [("default (", "default ({0})"), ("title (", if tr { "title ({0})" } else { "game's value ({0})" })] {
        if let Some(inner) = text.strip_prefix(outer).and_then(|t| t.strip_suffix(')')) {
            return in_language(said, tr).replace("{0}", named(inner).unwrap_or_else(|| in_language(inner, tr)));
        }
    }
    in_language(text, tr).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_a_pair_and_keeps_its_places() {
        let mut seen = std::collections::HashSet::new();
        for line in TURKISH.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (en, tr) = line.split_once('\t').unwrap_or_else(|| panic!("no tab: {line}"));
            assert!(!tr.is_empty() && !tr.contains('\t'), "{line}");
            assert!(seen.insert(en), "twice: {en}");
            for place in ["{0}", "{1}", "{2}"] {
                assert_eq!(en.contains(place), tr.contains(place), "{line}");
            }
        }
    }

    #[test]
    fn values_are_said_word_by_word() {
        assert_eq!(value_in("default (off)", true), "varsayılan (kapalı)");
        assert_eq!(value_in("title (0.8)", true), "oyunun değeri (0.8)");
        assert_eq!(value_in("quality", true), "kalite");
        assert_eq!(value_in("1.25", true), "1.25");
        assert_eq!(value_in("default (off)", false), "default (off)");
        assert_eq!(value_in("default (rcas)", true), "varsayılan (RCAS)");
        assert_eq!(capital("ilk", true), "İlk");
        assert_eq!(capital("off", false), "Off");
        assert_eq!(capital("30", true), "30");
    }
}
