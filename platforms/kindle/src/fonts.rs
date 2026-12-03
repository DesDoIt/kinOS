//! The fonts this build draws with: DejaVu for the interface, a choice of book typefaces for
//! reading (Charis SIL, DejaVu Sans, Andika: all with very wide character coverage), all embedded from
//! `platforms/kindle/fonts/`, and the non-Latin fonts the Alpine image installs, for scripts these
//! lack. Faces are read on demand, so each costs about its file size in memory.

use crate::canvas::Fonts;

static SANS: &[u8] = include_bytes!("../fonts/DejaVuSans.ttf");
static BOLD: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");
static ITALIC: &[u8] = include_bytes!("../fonts/DejaVuSans-Oblique.ttf");
static MONO: &[u8] = include_bytes!("../fonts/DejaVuSansMono.ttf");
/// "Book": Charis SIL, a classic face made for long reading
static CHARIS: [&[u8]; 3] = [include_bytes!("../fonts/CharisSIL-Regular.ttf"), include_bytes!("../fonts/CharisSIL-Bold.ttf"),
                             include_bytes!("../fonts/CharisSIL-Italic.ttf")];
/// "Extra clear": Andika, made for beginning and struggling readers
static ANDIKA: [&[u8]; 3] = [include_bytes!("../fonts/Andika-Regular.ttf"), include_bytes!("../fonts/Andika-Bold.ttf"),
                             include_bytes!("../fonts/Andika-Italic.ttf")];


/// Fallback fonts, in priority order (Alpine: font-droid-nonlatin; Debian, for the simulator:
/// fonts-droid-fallback).
const FALLBACK_FONTS: &[&str] = &[
    "/usr/share/fonts/droid-nonlatin/DroidSansFallbackFull.ttf",
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
    "/usr/share/fonts/droid-nonlatin/DroidSansDevanagari-Regular.ttf",
    "/usr/share/fonts/droid-nonlatin/DroidNaskh-Regular.ttf",
    "/usr/share/fonts/droid-nonlatin/DroidSansHebrew-Regular.ttf",
    "/usr/share/fonts/droid-nonlatin/DroidSansThai.ttf",
    "/usr/share/fonts/droid-nonlatin/DroidSansArmenian.ttf",
    "/usr/share/fonts/droid-nonlatin/DroidSansGeorgian.ttf",
    "/usr/share/fonts/droid-nonlatin/DroidSansEthiopic-Regular.ttf",
];

/// The fonts for book text in the chosen typeface: "book" (the default), "modern" or "clear".
/// (Older settings said "literata", "dejavu" and "atkinson".)
pub fn reading(typeface: &str) -> Fonts {
    let [r, b, i] = match typeface {
        "modern" | "dejavu" => [SANS, BOLD, ITALIC],
        "clear" | "atkinson" => ANDIKA,
        _ => CHARIS,
    };
    // DejaVu Sans supplies characters the face lacks (₹, Greek, arrows...), so no boxes
    Fonts::new(r, b, i, MONO, FALLBACK_FONTS.iter().map(|p| p.to_string()).collect()).expect("embedded book fonts")
        .with_symbols(SANS)
}

pub fn load() -> Fonts {
    Fonts::new(SANS, BOLD, ITALIC, MONO, FALLBACK_FONTS.iter().map(|p| p.to_string()).collect())
        .expect("embedded DejaVu fonts")
}
