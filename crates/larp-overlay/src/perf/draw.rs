use super::layout::{Block, COLUMN_GAP, LABEL, Layout, PAD, POOL_GAP, POOL_LABEL_X, ROW, TITLE, VALUE, gb, pool_rows};
use super::{FrameGeneration, Lows, Vram, graph};
use crate::text::{Face, TextStyle, baseline, fit, measure};
use crate::{Canvas, Picture, Point, Rect, Rgb, Theme, widgets};

impl Layout<'_> {
    pub fn draw(self, t: &Theme, scale: f32, opacity: u32) -> Picture {
        let mut canvas = Canvas::panel(self.size, scale, t.bg, opacity);
        for (r, block) in self.blocks {
            let y = r.center().y;
            match block {
                Block::Header(note) => {
                    // Beddie 2.3's approved look: the header is the panel's own
                    // black — no band — with the name in white over a 2 px
                    // underline in the logo's gradient, and a hair under the
                    // header (the preview's B).
                    let brand = TextStyle::new(Face::ItalicBlack, 15.0);
                    let name = "Beddie";
                    left(&mut canvas, r.x + 8.0, y - 2.5, name, brand, Rgb([0xff, 0xff, 0xff]));
                    let width = measure(name, brand);
                    let underline = Rect::new(r.x + 8.0, y + 9.0, width, 2.0);
                    canvas.gradient_stops(underline, &[crate::SUNSET_PURPLE, crate::SUNSET_PINK, crate::SUNSET_ORANGE]);
                    if !note.is_empty() {
                        let room = r.width - 8.0 - width - 12.0;
                        right(&mut canvas, r.right(), y - 2.5, &fit(note, VALUE, room), VALUE, crate::SUNSET_ORANGE);
                    }
                    let hair = Rect::new(1.0, 1.0 + r.height * 1.35 + 1.0, self.size.width - 2.0, 1.0);
                    canvas.fill(hair, t.line);
                }
                Block::Rate { displayed, real } => rate(&mut canvas, t, r, displayed, real),
                Block::Resolution(render, fg) => resolution(&mut canvas, t, r, render, fg),
                Block::Graph(view) => graph::draw(&mut canvas, t, r, view),
                Block::Lows(lows) => trio(&mut canvas, t, r, lows),
                Block::Limiter { heading, tip, urgent: _ } => {
                    canvas.surface(r, 0.0, t.surface);
                    let mut middle = r.y + 9.0 + ROW / 2.0;
                    for line in heading {
                        let tone = crate::SUNSET_PINK;
                        left(&mut canvas, PAD, middle, &line, TITLE, tone);
                        middle += ROW;
                    }
                    for line in tip {
                        left(&mut canvas, PAD, middle, &line, LABEL, t.muted);
                        middle += ROW;
                    }
                }
                Block::Meter { label, value, fraction, warn: _ } => {
                    let bar = Rect::new(r.x + 106.0, y - 2.5, r.width - 106.0 - 72.0, 5.0);
                    if let Some(f) = fraction.filter(|f| f.is_finite()) {
                        widgets::meter(&mut canvas, t, bar, f.clamp(0.0, 1.0), false);
                    }
                    left(&mut canvas, r.x, y, label, LABEL, t.muted);
                    let colour = t.fg;
                    right(&mut canvas, r.right(), y, &fit(&value, VALUE, 62.0), VALUE, colour);
                }
                Block::Line { label, value, warn: _ } => {
                    let end = left(&mut canvas, r.x, y, label, LABEL, t.muted);
                    let width = if label.is_empty() { r.width } else { r.right() - end - 10.0 };
                    let colour = t.fg;
                    right(&mut canvas, r.right(), y, &fit(&value, VALUE, width), VALUE, colour);
                }
                Block::Memory(vram) => memory(&mut canvas, t, r, vram),
                Block::Divider => canvas.fill(r, t.line),
            }
        }
        // Beddie 2.0's card: a crisp strong border and the deeper corner.
        canvas.outline(Rect::new(0.0, 0.0, self.size.width, self.size.height), 14.0, 1.0, t.line_strong);
        canvas.finish(14.0)
    }
}

pub(super) fn left(c: &mut Canvas, x: f32, y: f32, text: &str, style: TextStyle, colour: Rgb) -> f32 {
    x + c.text(Point::new(x, baseline(y, style)), text, style, colour)
}

pub(super) fn right(c: &mut Canvas, x: f32, y: f32, text: &str, style: TextStyle, colour: Rgb) -> f32 {
    let start = x - measure(text, style);
    left(c, start, y, text, style, colour);
    start
}

fn rate(c: &mut Canvas, t: &Theme, r: Rect, displayed: f32, real: Option<f32>) {
    let units = TextStyle::new(Face::ItalicBold, 16.0);
    let number = TextStyle::new(Face::Bold, 22.0);
    let label = TextStyle::new(Face::Bold, 13.5);
    let digits = |fps: f32| format!("{:.0}", fps.clamp(0.0, 9999.0));
    let real = real.map(digits);
    // Beddie: "real FPS" says itself in the panels' language.
    let real_label = crate::words::t("real FPS");
    let side = real.as_ref().map_or(0.0, |value| {
        measure(value, number) + 5.0 + measure(real_label, label)
    });
    let available = r.width - 8.0 - side.max(measure("FPS", units));
    let displayed = digits(displayed);
    let mut style = TextStyle::new(Face::ItalicBlack, 50.0);
    style.size *= (available / measure(&displayed, style)).min(1.0);
    let x = left(c, r.x, r.center().y - 0.5, &displayed, style, t.fg) + 8.0;
    if let Some(value) = real {
        left(c, x, r.y + 8.5, "FPS", units, t.muted);
        // Both runs share the baseline of the lower line in the mock.
        let base = r.bottom() - 6.0;
        let advance = c.text(Point::new(x, base), &value, number, t.fg);
        c.text(Point::new(x + advance + 5.0, base), real_label, label, t.muted);
    } else {
        left(c, x, r.bottom() - 10.0, "FPS", units, t.muted);
    }
}

pub(super) fn low(ms: f32) -> String {
    if ms.is_finite() && ms > 0.0 {
        format!("{:.0}", (1000.0 / ms).min(9999.0))
    } else {
        "-".to_owned()
    }
}

fn badge(fg: &FrameGeneration) -> String {
    // Beddie: the empty backend's name says itself in the panels' language.
    let backend = if fg.backend.is_empty() { crate::words::t("Frame gen") } else { &fg.backend };
    let ratio = fg.ratio;
    let nearest = ratio.round();
    if (nearest - 0.15..=nearest + 0.15).contains(&ratio) {
        format!("{backend} {nearest:.0}x")
    } else {
        format!("{backend} {ratio:.1}x")
    }
}

fn resolution(c: &mut Canvas, t: &Theme, r: Rect, render: Option<([u32; 2], [u32; 2])>, fg: Option<&FrameGeneration>) {
    let y = r.center().y;
    let mut end = r.right();
    if let Some(fg) = fg {
        let width = if render.is_some() { r.width * 0.4 } else { r.width };
        end = right(c, end, y, &fit(&badge(fg), VALUE, width), VALUE, t.fg) - 10.0;
    }
    if let Some(([w, h], [ow, oh])) = render {
        let from = fit(&format!("{w}×{h}"), VALUE, (end - r.x) * 0.5);
        let x = left(c, r.x, y, &from, VALUE, t.fg);
        left(c, x, y, &fit(&format!(" to {ow}×{oh}"), LABEL, end - x), LABEL, t.muted);
    }
}

fn trio(c: &mut Canvas, t: &Theme, r: Rect, lows: Lows) {
    // Beddie: the lows say themselves in the panels' language.
    let labels = [
        crate::words::t("1% low"),
        crate::words::t("0.1% low"),
        crate::words::t("Longest, last minute"),
    ];
    let figures = [low(lows.one_percent_ms), low(lows.tenth_percent_ms), format!("{:.1} ms", lows.longest_ms)];
    let widths = labels.map(|s| measure(s, LABEL));
    let gap = (r.width - widths.iter().sum::<f32>()) / 2.0;
    let style = TextStyle::new(Face::Bold, 16.0);
    let mut x = r.x;
    for ((label, value), width) in labels.into_iter().zip(figures).zip(widths) {
        left(c, x, r.y + ROW / 2.0, label, LABEL, t.muted);
        let value = fit(&value, style, (r.right() - x).min(width + gap - 4.0));
        left(c, x, r.bottom() - ROW / 2.0, &value, style, t.fg);
        x += width + gap;
    }
}

fn memory(c: &mut Canvas, t: &Theme, r: Rect, vram: &Vram) {
    let y = r.y + ROW / 2.0;
    left(c, r.x, y, "VRAM", LABEL, t.muted);
    let target = vram.target.filter(|&n| n > 0).unwrap_or(vram.budget);
    // Beddie: "of" says itself in the panels' language.
    let of = if target > 0 { format!(" {} {:.1} GB", crate::words::t("of"), gb(target)) } else { " GB".into() };
    let end = right(c, r.right(), y, &of, LABEL, t.muted);
    let colour = t.fg;
    right(c, end, y, &format!("{:.1}", gb(vram.used)), VALUE, colour);

    let bar = Rect::new(r.x, r.y + ROW + 6.0, r.width, 8.0);
    widgets::vram_bar(c, t, bar, vram);
    let mut index = 0;
    let mut y = bar.bottom() + 8.0 + ROW / 2.0;
    for row in pool_rows(&vram.pools, r.width) {
        let column = if row.len() == 1 { r.width } else { (r.width - COLUMN_GAP) / 2.0 };
        let mut x = r.x;
        for pool in row {
            let colour = widgets::segment_colour(t, index, vram.pools.len());
            c.rounded(Rect::new(x, y - 4.0, 8.0, 8.0), 2.0, colour);
            let amount = fit(&format!("{:.1}", gb(pool.bytes)), VALUE, column * 0.5);
            let end = right(c, x + column, y, &amount, VALUE, t.fg);
            let label = fit(&pool.name, LABEL, end - x - POOL_LABEL_X - POOL_GAP);
            left(c, x + POOL_LABEL_X, y, &label, LABEL, t.muted);
            index += 1;
            x += column + COLUMN_GAP;
        }
        y += ROW + 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_digit_rate_keeps_the_side_column_inside_the_padding() {
        let theme = Theme::EMBER;
        let mut canvas = Canvas::new(crate::Size::new(280.0, 40.0), 1.0, theme.bg);
        rate(&mut canvas, &theme, Rect::new(PAD, 0.0, 280.0 - 2.0 * PAD, 40.0), 1248.0, Some(312.0));
        let picture = canvas.finish(0.0);
        let rows = picture.pixels.chunks_exact(280);
        for row in rows {
            assert!(row[264..].iter().all(|pixel| *pixel == theme.bg.0));
        }
        // The real rate and its label both occupy the bottom line.
        let ink = |x| picture.pixels.chunks_exact(280).skip(18).any(|row| row[x] != theme.bg.0);
        assert!((250..264).any(ink));
    }

    #[test]
    fn generation_badge_snaps_near_whole_multipliers() {
        let badge_for = |backend: &str, ratio| badge(&FrameGeneration { backend: backend.into(), ratio, fps: 124.0 });
        for ratio in [1.85, 2.0, 2.15] {
            assert_eq!(badge_for("DLSS", ratio), "DLSS 2x");
        }
        assert_eq!(badge_for("FSR", 3.0), "FSR 3x");
        assert_eq!(badge_for("DLSS", 3.99), "DLSS 4x");
        assert_eq!(badge_for("XeSS", 1.6), "XeSS 1.6x");
        assert_eq!(badge_for("", 2.0), "Frame gen 2x");
    }
}
