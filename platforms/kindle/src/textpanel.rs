//! "Text & page": how book pages look, kept calm and plain. Up front: a text size slider and the
//! fonts, each shown in its own letters. Everything else waits behind "More options". Choices are
//! saved at once; the reader lays the book out again when you go back to it.

use crate::canvas::*;
use engine::layout::{Layout, MARGINS, SPACINGS};
use crate::reader::FONT_SIZES;
use crate::sys::Sys;
use crate::ui::*;

/// Fonts, with everyday names: (config value, name shown).
const FACES: [(&str, &str); 3] = [("book", "Book"), ("modern", "Modern"), ("clear", "Extra clear")];
const WEIGHTS: [&str; 3] = ["Normal", "Bold", "Bolder"];
const SPACING_NAMES: [&str; 3] = ["Tight", "Normal", "Airy"];

const ID_SIZE: u32 = 100;
const ID_FACE: u32 = 200;
const ID_WEIGHT: u32 = 300;
const ID_EDGE: u32 = 400;
const ID_MARGIN: u32 = 500;
const ID_SPACING: u32 = 600;
const ID_HYPHEN: u32 = 700;
const ID_MORE: u32 = 800;

pub struct TextPanel {
    /// one set of fonts per face, for the previews (read on demand, so cheap)
    previews: Vec<Fonts>,
    /// "More options" opened
    more: bool,
    /// the size slider's track, for turning a tap into a size
    track: Rect,
}

impl TextPanel {
    pub fn new() -> TextPanel {
        TextPanel { previews: FACES.iter().map(|f| crate::fonts::reading(f.0)).collect(), more: false, track: Rect::new(0, 0, 1, 1) }
    }
}

fn face_index(sys: &Sys) -> usize {
    match sys.config.get("reader_typeface") {
        "modern" | "dejavu" => 1,
        "clear" | "atkinson" => 2,
        _ => 0,
    }
}

/// A choice box: framed, thick-framed and shaded when chosen.
fn frame(cx: &mut Ctx, r: Rect, on: bool) {
    cx.c.round_rect(r, 10, if on { LIGHT } else { WHITE }, if on { 4 } else { 1 }, BLACK);
}

/// A row of plain words, one chosen (shown inverted): for the options under "More".
fn words(cx: &mut Ctx, x0: i32, x1: i32, y: i32, names: &[&str], chosen: usize, id: u32, what: &str) {
    let n = names.len() as i32;
    let w = (x1 - x0) / n;
    for (i, name) in names.iter().enumerate() {
        let r = Rect::new(x0 + i as i32 * w, y, x0 + (i as i32 + 1) * w - 6, y + 46);
        cx.button(r, name, None, Btn { size: 17, inverted: i == chosen, radius: 8, ..Default::default() });
        let label = if what.is_empty() { name.to_string() } else { format!("{name} {what}") };
        cx.hit(r, Hit::App(id + i as u32), None, &label);
    }
}

impl App for TextPanel {
    fn title(&self) -> String {
        "Text & page".into()
    }

    fn render(&mut self, cx: &mut Ctx, a: Rect, sys: &mut Sys) {
        let fs: u16 = sys.config.get("reader_font").parse().unwrap_or(20);
        let face = face_index(sys);
        let weight: u8 = sys.config.get("reader_weight").parse().unwrap_or(0);
        let lay: Layout = crate::reader::layout_from_config(sys);
        let (x0, x1) = (a.x0 + 20, a.x1 - 20);
        let mut y = a.y0 + 16;

        // text size: a slider from a small A to a big A; tap anywhere along it
        cx.bold(x0, y, "Text size", 18, BLACK, Anchor::LT);
        y += 40;
        cx.c.text(cx.f, x0 + 8, y + 22, "A", Face::Sans, 18, BLACK, Anchor::MM);
        cx.c.text(cx.f, x1 - 12, y + 22, "A", Face::Sans, 34, BLACK, Anchor::MM);
        let track = Rect::new(x0 + 36, y + 20, x1 - 44, y + 24);
        self.track = track;
        cx.c.fill(track, BLACK);
        let n = FONT_SIZES.len() as i32;
        let k = FONT_SIZES.iter().position(|s| *s == fs).unwrap_or(2) as i32;
        for i in 0..n {
            let x = track.x0 + i * track.w() / (n - 1);
            cx.c.fill(Rect::new(x - 2, y + 14, x + 2, y + 30), BLACK);
        }
        let kx = track.x0 + k * track.w() / (n - 1);
        cx.c.round_rect(Rect::new(kx - 14, y + 8, kx + 14, y + 36), 14, BLACK, 0, BLACK);
        cx.hit(Rect::new(track.x0 - 20, y - 6, track.x1 + 20, y + 50), Hit::App(ID_SIZE), None, "Text size");
        y += 70;

        // font: each in its own letters
        cx.bold(x0, y, "Font", 18, BLACK, Anchor::LT);
        y += 36;
        let gap = 10;
        let w = (x1 - x0 - gap * 2) / 3;
        for i in 0..FACES.len() {
            let r = Rect::new(x0 + i as i32 * (w + gap), y, x0 + i as i32 * (w + gap) + w, y + 100);
            frame(cx, r, i == face);
            let f = &mut self.previews[i];
            f.set_weight(weight);
            cx.c.text(f, r.cx(), r.y0 + 40, "Aa", Face::Sans, 36, BLACK, Anchor::MM);
            cx.text(r.cx(), r.y1 - 20, FACES[i].1, 17, BLACK, Anchor::MM);
            cx.hit(r, Hit::App(ID_FACE + i as u32), None, FACES[i].1);
        }
        y += 100 + 26;

        // the rest, only when asked for
        let mr = Rect::new(x0, y, x1, y + 50);
        cx.c.hline(x0, x1, y, 1, LIGHT);
        cx.text(x0, mr.cy(), "More options", 18, BLACK, Anchor::LM);
        cx.text(x1, mr.cy(), if self.more { "▲" } else { "▼" }, 16, BLACK, Anchor::RM);
        cx.hit(mr, Hit::App(ID_MORE), None, "More options");
        y += 60;
        if !self.more {
            return;
        }
        let row = |cx: &mut Ctx, y: &mut i32, title: &str| {
            cx.text(x0, *y, title, 16, DARK, Anchor::LT);
            *y += 26;
        };
        row(cx, &mut y, "Boldness");
        words(cx, x0, x1, y, &WEIGHTS, weight as usize, ID_WEIGHT, "");
        y += 62;
        row(cx, &mut y, "Line spacing");
        let sp = SPACINGS.iter().position(|s| s.1 == lay.spacing).unwrap_or(1);
        words(cx, x0, x1, y, &SPACING_NAMES, sp, ID_SPACING, "spacing");
        y += 62;
        row(cx, &mut y, "Margins");
        let m = MARGINS.iter().position(|s| s.1 == lay.margin).unwrap_or(1);
        words(cx, x0, x1, y, &MARGINS.map(|m| m.0), m, ID_MARGIN, "margins");
        y += 62;
        row(cx, &mut y, "Line edges");
        words(cx, x0, x1, y, &["Straight", "Natural"], if lay.justify { 0 } else { 1 }, ID_EDGE, "edges");
        y += 62;
        // breaking long words, in plain words
        let r = Rect::new(x0, y, x1, y + 50);
        let bx = Rect::new(x1 - 36, r.cy() - 16, x1, r.cy() + 16);
        cx.c.round_rect(bx, 6, if lay.hyphenate { BLACK } else { WHITE }, 2, BLACK);
        if lay.hyphenate {
            cx.text(bx.cx(), bx.cy(), "✓", 22, WHITE, Anchor::MM);
        }
        cx.text(x0, r.cy(), "Break long words at line ends", 17, BLACK, Anchor::LM);
        cx.hit(r, Hit::App(ID_HYPHEN), None, "Break long words at line ends");
    }

    fn action(&mut self, id: u32, _long: bool, sys: &mut Sys) -> Cmd {
        if id == ID_MORE {
            self.more = !self.more;
            return Cmd::Redraw;
        }
        if id == ID_SIZE {
            // the nearest stop to where the slider was tapped
            let (tx, _) = sys.last_touch;
            let n = FONT_SIZES.len() as i32;
            let t = self.track;
            let k = (((tx - t.x0) * (n - 1) + t.w() / 2) / t.w().max(1)).clamp(0, n - 1) as usize;
            sys.config.set("reader_font", &FONT_SIZES[k].to_string());
            return Cmd::Fast;
        }
        let c = &mut sys.config;
        let i = (id % 100) as usize;
        match id - id % 100 {
            ID_FACE if i < FACES.len() => c.set("reader_typeface", FACES[i].0),
            ID_WEIGHT if i < WEIGHTS.len() => c.set("reader_weight", &i.to_string()),
            ID_EDGE => c.set("reader_justify", if i == 0 { "yes" } else { "no" }),
            ID_MARGIN if i < MARGINS.len() => c.set("reader_margin", &MARGINS[i].1.to_string()),
            ID_SPACING if i < SPACINGS.len() => c.set("reader_spacing", &SPACINGS[i].1.to_string()),
            ID_HYPHEN => {
                let on = c.get("reader_hyphenate") != "no";
                c.set("reader_hyphenate", if on { "no" } else { "yes" });
            }
            _ => return Cmd::None,
        }
        Cmd::Redraw
    }

    fn gesture(&mut self, g: &crate::input::Gesture, sys: &mut Sys) -> Cmd {
        // swiping along the slider moves it too
        use crate::input::Kind;
        let t = self.track;
        if matches!(g.kind, Kind::SwipeLeft | Kind::SwipeRight) && (g.y - t.cy()).abs() < 50 {
            sys.last_touch = (g.x2, g.y2);
            return self.action(ID_SIZE, false, sys);
        }
        Cmd::None
    }
}
