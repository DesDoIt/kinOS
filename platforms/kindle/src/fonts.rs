//! The fonts this build draws with: DejaVu for the interface, a choice of book typefaces for
//! reading (Literata, DejaVu Sans, Atkinson Hyperlegible), all embedded from
//! `platforms/kindle/fonts/`, and the non-Latin fonts the Alpine image installs, for scripts these
//! lack. Faces are read on demand, so each costs about its file size in memory.

use crate::canvas::Fonts;

static SANS: &[u8] = include_bytes!("../fonts/DejaVuSans.ttf");
static BOLD: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");
static ITALIC: &[u8] = include_bytes!("../fonts/DejaVuSans-Oblique.ttf");
static MONO: &[u8] = include_bytes!("../fonts/DejaVuSansMono.ttf");
static LITERATA: [&[u8]; 3] = [include_bytes!("../fonts/Literata-Regular.ttf"), include_bytes!("../fonts/Literata-Bold.ttf"),
                               include_bytes!("../fonts/Literata-Italic.ttf")];
static ATKINSON: [&[u8]; 3] = [include_bytes!("../fonts/AtkinsonHyperlegible-Regular.ttf"),
                               include_bytes!("../fonts/AtkinsonHyperlegible-Bold.ttf"),
                               include_bytes!("../fonts/AtkinsonHyperlegible-Italic.ttf")];

/// Book typefaces: (config value, name shown).
pub const TYPEFACES: [(&str, &str); 3] = [("literata", "Literata"), ("dejavu", "DejaVu Sans"), ("atkinson", "Atkinson Hyperlegible")];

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

/// The fonts for book text in the chosen typeface (see `TYPEFACES`; anything else is Literata).
pub fn reading(typeface: &str) -> Fonts {
    let [r, b, i] = match typeface {
        "dejavu" => [SANS, BOLD, ITALIC],
        "atkinson" => ATKINSON,
        _ => LITERATA,
    };
    Fonts::new(r, b, i, MONO, FALLBACK_FONTS.iter().map(|p| p.to_string()).collect()).expect("embedded book fonts")
}

pub fn load() -> Fonts {
    Fonts::new(SANS, BOLD, ITALIC, MONO, FALLBACK_FONTS.iter().map(|p| p.to_string()).collect())
        .expect("embedded DejaVu fonts")
}
