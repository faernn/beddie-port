//! Beddie: a panel laid out freely, in Exo 2 with smooth edges, for the F9
//! card and the F10 menu. The grid of [`super::Row`]s stays for the startup
//! bar and the alerts. Lengths are before scaling, as the grid's are; the
//! picture is opaque, since a panel reaches the game's picture by a copy.

use std::sync::OnceLock;

use super::{Picture, palette};

/// The typeface (SIL OFL 1.1, `fonts/OFL.txt`), cut to Latin letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Medium = 0,
    Bold = 1,
    /// Extra bold italic: figures and titles.
    Title = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// A colour by its part in the theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ink {
    Back,
    Raised,
    Surface,
    /// Behind what is chosen but not under the cursor.
    Chosen,
    Line,
    #[default]
    Text,
    Muted,
    Faint,
    Accent,
    /// On [`Ink::Accent`].
    OnAccent,
    Good,
    Warn,
    Bad,
    /// The logo's neon, purple through pink and orange to yellow along the
    /// longer side of a fill; the accent in another theme, and in text.
    Neon,
    /// The Beddie card's own ground: the theme's, darker and pulled toward
    /// neutral, for the see-through look of its F9 card.
    Glass,
}

/// The stops of [`Ink::Neon`], as the launcher's `--neon`.
const NEON: [(f32, [u8; 3]); 4] =
    [(0.0, [0xb1, 0x3c, 0xff]), (0.36, [0xff, 0x2d, 0x95]), (0.72, [0xff, 0x8a, 0x3d]), (1.0, [0xff, 0xd2, 0x1a])];

/// The neon's colour `along` (0 to 1) its fill.
fn neon(along: f32) -> [u8; 3] {
    let along = along.clamp(0.0, 1.0);
    let i = NEON.iter().rposition(|&(at, _)| at <= along).unwrap_or(0).min(NEON.len() - 2);
    let ((a, from), (b, to)) = (NEON[i], NEON[i + 1]);
    super::blend(from, to, (along - a) / (b - a))
}

impl Ink {
    fn rgb(self) -> [u8; 3] {
        let p = palette();
        match self {
            Ink::Back => p.bg,
            Ink::Raised => p.bg_elevated,
            Ink::Surface => p.surface,
            Ink::Chosen => p.selected_band(),
            Ink::Line => p.border,
            Ink::Text => p.fg,
            Ink::Muted => p.fg_muted,
            Ink::Faint => p.fg_subtle,
            Ink::Accent => p.accent,
            Ink::OnAccent => p.bg,
            Ink::Good => p.ok,
            Ink::Warn => p.warn,
            Ink::Bad => p.danger,
            Ink::Neon => p.accent,
            // A panel is opaque (super's module comment): the card's ground
            // stands in for the see-through look, near-black with a little
            // of the theme's tint in it.
            Ink::Glass => super::blend([0x0b, 0x0c, 0x12], p.bg, 0.25),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Fill { at: [f32; 4], ink: Ink },
    /// `x` is the side `align` names, `middle` the height of the middle of
    /// the capitals.
    Text { x: f32, middle: f32, size: f32, face: Face, align: Align, ink: Ink, text: String },
    /// A line over `points` (0 the bottom, 1 the top, evenly apart), filled
    /// under.
    Curve { at: [f32; 4], points: Vec<f32>, line: Ink, under: Ink },
}

/// A slider the mouse can hold, and the grid's columns it stands for
/// ([`super::menu_slider_column`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slider {
    pub track: [f32; 4],
    pub columns: [f32; 2],
    pub reset: [f32; 4],
    pub reset_column: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sheet {
    pub width: f32,
    pub height: f32,
    pub items: Vec<Item>,
    pub slider: Option<Slider>,
}

fn font(face: Face) -> &'static fontdue::Font {
    static FONTS: OnceLock<[fontdue::Font; 3]> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        [
            include_bytes!("fonts/Exo2-Medium.ttf").as_slice(),
            include_bytes!("fonts/Exo2-Bold.ttf").as_slice(),
            include_bytes!("fonts/Exo2-ExtraBoldItalic.ttf").as_slice(),
        ]
        .map(|bytes| {
            fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).expect("a font of ours")
        })
    });
    &fonts[face as usize]
}

/// The letter drawn for `c`: what the typeface lacks is a question mark.
fn drawn(face: Face, c: char) -> char {
    if font(face).has_glyph(c) { c } else { '?' }
}

pub fn width(text: &str, size: f32, face: Face) -> f32 {
    text.chars().map(|c| font(face).metrics(drawn(face, c), size).advance_width).sum()
}

/// `text`, cut with an ellipsis where it is wider than `most`.
pub fn fit(text: &str, size: f32, face: Face, most: f32) -> String {
    if width(text, size, face) <= most {
        return text.to_owned();
    }
    let mut cut: Vec<char> = text.chars().collect();
    while cut.pop().is_some() {
        let short: String = cut.iter().collect::<String>().trim_end().to_owned() + "…";
        if width(&short, size, face) <= most {
            return short;
        }
    }
    String::new()
}

/// `text` in lines no wider than `most`, at most `lines`, the last one cut.
pub fn wrap(text: &str, size: f32, face: Face, most: f32, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        if let Some(line) = out.last_mut() {
            let longer = format!("{line} {word}");
            if out.len() == lines || width(&longer, size, face) <= most {
                *out.last_mut().expect("just seen") = longer;
                continue;
            }
        }
        out.push(word.to_owned());
    }
    out.iter().map(|line| fit(line, size, face, most)).collect()
}

impl Sheet {
    pub fn new(width: f32, height: f32) -> Sheet {
        Sheet { width, height, ..Sheet::default() }
    }

    pub fn fill(&mut self, at: [f32; 4], ink: Ink) {
        self.items.push(Item::Fill { at, ink });
    }

    /// Text from `x` on; where it ends.
    pub fn text(&mut self, x: f32, middle: f32, size: f32, face: Face, ink: Ink, text: &str) -> f32 {
        self.items.push(Item::Text { x, middle, size, face, align: Align::Left, ink, text: text.to_owned() });
        x + width(text, size, face)
    }

    /// Text that ends at `x`; where it starts.
    pub fn right(&mut self, x: f32, middle: f32, size: f32, face: Face, ink: Ink, text: &str) -> f32 {
        self.items.push(Item::Text { x, middle, size, face, align: Align::Right, ink, text: text.to_owned() });
        x - width(text, size, face)
    }

    pub fn center(&mut self, x: f32, middle: f32, size: f32, face: Face, ink: Ink, text: &str) {
        self.items.push(Item::Text { x, middle, size, face, align: Align::Center, ink, text: text.to_owned() });
    }

    /// The outline of `at`, `thick` wide, inside it.
    pub fn frame(&mut self, at: [f32; 4], thick: f32, ink: Ink) {
        let [x, y, w, h] = at;
        self.fill([x, y, w, thick], ink);
        self.fill([x, y + h - thick, w, thick], ink);
        self.fill([x, y, thick, h], ink);
        self.fill([x + w - thick, y, thick, h], ink);
    }

    /// The texts on it, in the order they were laid (for tests).
    pub fn words(&self) -> Vec<String> {
        self.items.iter().filter_map(|i| if let Item::Text { text, .. } = i { Some(text.clone()) } else { None }).collect()
    }

    /// The column [`Slider`] names for a point of the sheet. While `dragging`
    /// the point may leave the track.
    pub(super) fn column(&self, [x, y]: [f32; 2], dragging: bool) -> Option<f32> {
        let s = self.slider?;
        let within = |[left, top, w, h]: [f32; 4]| (left..left + w).contains(&x) && (top..top + h).contains(&y);
        if !dragging && within(s.reset) {
            return Some(s.reset_column);
        }
        let [left, top, w, h] = s.track;
        // The track is thin: a little above and below it counts.
        if !dragging && !within([left - 8.0, top - 12.0, w + 16.0, h + 24.0]) {
            return None;
        }
        let along = ((x - left) / w).clamp(0.0, 1.0);
        Some(s.columns[0] + (s.columns[1] - s.columns[0]) * along)
    }
}

pub(super) fn draw(sheet: &Sheet, scale: f32) -> Picture {
    let px = |v: f32| (v * scale).round().max(0.0) as u32;
    let (width, height) = (px(sheet.width).max(1), px(sheet.height).max(1));
    let mut pixels = vec![palette().bg; (width * height) as usize];
    let mut lay = |x: u32, y: u32, colour: [u8; 3], cover: f32| {
        if x < width && y < height && cover > 0.0 {
            let at = &mut pixels[(y * width + x) as usize];
            *at = super::blend(*at, colour, cover.min(1.0));
        }
    };
    for item in &sheet.items {
        match item {
            Item::Fill { at: [x, y, w, h], ink } => {
                let (x0, y0) = (px(*x), px(*y));
                // What has a size at all is at least a pixel of it.
                let x1 = px(x + w).max(x0 + u32::from(*w > 0.0)).min(width);
                let y1 = px(y + h).max(y0 + u32::from(*h > 0.0)).min(height);
                let neon_fill = *ink == Ink::Neon && palette().is_beddie();
                // The gradient runs along the fill's longer side, all of it in
                // every fill: a bar half full shows all the colours, closer.
                let (long, start) = if w >= h { (px(*w).max(1), x0) } else { (px(*h).max(1), y0) };
                for y in y0..y1 {
                    for x in x0..x1 {
                        let colour = if neon_fill {
                            let at = if w >= h { x } else { y };
                            neon((at - start) as f32 / long.saturating_sub(1).max(1) as f32)
                        } else {
                            ink.rgb()
                        };
                        lay(x, y, colour, 1.0);
                    }
                }
            }
            Item::Text { x, middle, size, face, align, ink, text } => {
                let (size, font) = (size * scale, font(*face));
                let wide = self::width(text, size, *face);
                let mut pen = x * scale
                    - match align {
                        Align::Left => 0.0,
                        Align::Center => wide / 2.0,
                        Align::Right => wide,
                    };
                // The capitals of the typeface are 0.69 of its size high.
                let base = (middle * scale + size * 0.345).round() as i32;
                let start = pen;
                let neon_text = *ink == Ink::Neon && palette().is_beddie();
                for c in text.chars() {
                    let (m, cover) = font.rasterize(drawn(*face, c), size);
                    let (left, top) = (pen.round() as i32 + m.xmin, base - m.ymin - m.height as i32);
                    // The neon runs along the text: each glyph takes the
                    // colour of the middle of its advance.
                    let colour = if neon_text {
                        let middle = (pen - start + m.advance_width / 2.0).max(0.0) / wide.max(1.0);
                        self::neon(middle)
                    } else {
                        ink.rgb()
                    };
                    for (i, &a) in cover.iter().enumerate() {
                        let (gx, gy) = (left + (i % m.width) as i32, top + (i / m.width) as i32);
                        if gx >= 0 && gy >= 0 {
                            lay(gx as u32, gy as u32, colour, f32::from(a) / 255.0);
                        }
                    }
                    pen += m.advance_width;
                }
            }
            Item::Curve { at: [x, y, w, h], points, line, under } => {
                if points.len() < 2 {
                    continue;
                }
                let (x0, x1) = (px(*x), px(x + w).min(width));
                let (top, tall) = (y * scale, h * scale);
                let thick = (2.2 * scale).max(1.0);
                let at = |x: u32| {
                    let along = (x - x0) as f32 / (x1 - x0).max(1) as f32 * (points.len() - 1) as f32;
                    let i = (along as usize).min(points.len() - 2);
                    let v = points[i] + (points[i + 1] - points[i]) * (along - i as f32);
                    top + thick / 2.0 + (1.0 - v.clamp(0.0, 1.0)) * (tall - thick)
                };
                let neon_line = *line == Ink::Neon && palette().is_beddie();
                for x in x0..x1 {
                    let (a, b) = (at(x), at(x + 1));
                    let (from, to) = (a.min(b) - thick / 2.0, a.max(b) + thick / 2.0);
                    // The line takes the neon along its run, the fill under
                    // it stays as it is.
                    let line_colour = if neon_line {
                        self::neon((x - x0) as f32 / (x1 - x0).max(1) as f32)
                    } else {
                        line.rgb()
                    };
                    for y in from.max(0.0) as u32..((top + tall) as u32).min(height) {
                        let edge = |v: f32| (y as f32 + 1.0 - v).clamp(0.0, 1.0);
                        lay(x, y, under.rgb(), edge(from));
                        lay(x, y, line_colour, (edge(from) - edge(to)).max(0.0));
                    }
                }
            }
        }
    }
    Picture { width, height, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_neon_runs_from_purple_to_yellow_through_pink() {
        assert_eq!(neon(0.0), [0xb1, 0x3c, 0xff]);
        assert_eq!(neon(0.36), [0xff, 0x2d, 0x95]);
        assert_eq!(neon(1.0), [0xff, 0xd2, 0x1a]);
        assert_eq!(neon(-1.0), neon(0.0));
        assert_eq!(neon(2.0), neon(1.0));
    }

    #[test]
    fn the_fonts_have_every_letter_of_the_panels() {
        for face in [Face::Medium, Face::Bold, Face::Title] {
            for c in ('!'..='~').chain("ğüşıöçĞÜŞİÖÇ…–×‹›•".chars()) {
                assert!(font(face).has_glyph(c), "{face:?} {c}");
            }
            for c in include_str!("tr.txt").chars().filter(|c| !c.is_whitespace()) {
                assert!(font(face).has_glyph(c), "{face:?} {c}");
            }
        }
    }

    #[test]
    fn text_is_cut_and_wrapped_to_its_room() {
        let long = "Ekrana gelen kareyi daha küçük çizip büyütür. Düşük seçenek daha çok FPS verir.";
        for most in [120.0, 260.0, 420.0] {
            let lines = wrap(long, 19.0, Face::Medium, most, 3);
            assert!(lines.len() <= 3);
            assert!(lines.iter().all(|l| width(l, 19.0, Face::Medium) <= most), "{lines:?}");
        }
        assert_eq!(wrap(long, 19.0, Face::Medium, 4000.0, 3), [long]);
        assert!(wrap("", 19.0, Face::Medium, 100.0, 3).is_empty());
        assert!(fit(long, 19.0, Face::Bold, 100.0).ends_with('…'));
        assert_eq!(fit(long, 19.0, Face::Bold, 1.0), "");
    }

    #[test]
    fn everything_stays_inside_the_picture() {
        let mut s = Sheet::new(60.0, 40.0);
        s.fill([-5.0, -5.0, 100.0, 100.0], Ink::Accent);
        s.text(-10.0, 2.0, 60.0, Face::Title, Ink::Text, "Wğ");
        s.right(90.0, 39.0, 60.0, Face::Title, Ink::Text, "Wğ");
        s.items.push(Item::Curve { at: [40.0, 20.0, 50.0, 50.0], points: vec![0.0, 2.0, -1.0], line: Ink::Good, under: Ink::Chosen });
        for scale in [0.5, 0.75, 1.0, 1.33, 2.0] {
            let picture = draw(&s, scale);
            assert_eq!(picture.pixels.len(), (picture.width * picture.height) as usize);
            assert_eq!((picture.width, picture.height), ((60.0 * scale).round() as u32, (40.0 * scale).round() as u32));
        }
    }
}
