//! A reading session: one open book laid out for one screen. This is the whole reading API a
//! frontend needs: it opens a book, turns pages (across chapter boundaries), renders the page
//! before, at or after the current one as pixels, follows links and footnotes, finds words under
//! a finger, searches, and reports a position the frontend saves and later restores.
//!
//! The session never touches the network or decides where files live: the platform stores
//! positions and bookmarks and passes paths in.

use crate::canvas::*;
use crate::epub::{BlockKind, Book};
use crate::layout::*;
use std::collections::HashMap;
use std::sync::Arc as Rc;

/// Where a reader is in a book: a chapter (spine item) and a character offset into it.
/// Stable across font, margin and screen-size changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub chapter: usize,
    pub offset: usize,
}

/// How pages look. Sizes are in pixels of the target screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub font_size: u16,
    pub layout: Layout,
    /// bolder text: 0 as designed, 1-2 thicker strokes
    pub weight: u8,
}

impl Default for Style {
    fn default() -> Self {
        Style { font_size: 20, layout: Layout::default(), weight: 0 }
    }
}

/// Paper and ink colours (RGB) for rendering a page in colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub paper: [u8; 3],
    pub ink: [u8; 3],
    /// draw pictures as they are, not recoloured (keeps photos natural on a dark theme)
    pub natural_images: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Theme { paper: [255, 255, 255], ink: [0, 0, 0], natural_images: true }
    }
}

pub struct Place {
    pub chapter_title: String,
    /// pages of this chapter after the current one
    pub pages_left: usize,
    /// the following chapter's title ("" when there is none)
    pub next_title: String,
    pub at_end: bool,
}

pub struct TocEntry {
    pub title: String,
    pub position: Position,
}

pub struct SearchHit {
    /// the match with some text around it
    pub snippet: String,
    pub chapter_title: String,
    pub position: Position,
    /// how many characters of the book the match covers (from `position`)
    pub len: usize,
}

/// What a tap on the page means.
#[derive(Debug, PartialEq)]
pub enum Tap {
    /// nothing tappable there
    None,
    /// an internal link: go there
    Jump(Position),
    /// a short link target (a footnote): show its text, offer to go there
    Note { text: String, target: Position },
    /// a link that leaves the book (http, mailto)
    External(String),
}

/// A word on the current page, as found under a finger.
#[derive(Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub position: Position,
    pub rect: Rect,
}

struct Laid {
    pages: Vec<Page>,
    links: Vec<String>,
}

/// A rendered page: 8-bit grayscale (0 = ink, 255 = paper) plus where pictures landed.
pub struct Rendered {
    pub canvas: Canvas,
    geom: PageGeom,
}

pub struct Session {
    book: Book,
    fonts: Fonts,
    w: i32,
    h: i32,
    style: Style,
    chapter: usize,
    page: usize,
    /// set when the current chapter must be (re)laid out; holds the offset to land on
    want: Option<usize>,
    /// a few laid-out chapters (current and neighbours), most recent last
    cache: Vec<(usize, Laid)>,
    /// hit areas of the current page, from its last render
    geom: Option<PageGeom>,
    weights: Option<Vec<f32>>,
    /// a search match to mark on its page: (start, characters)
    highlight: Option<(Position, usize)>,
    /// the reader's saved highlights, shaded lightly: (start, characters)
    marks: Vec<(Position, usize)>,
}

const CACHE_CHAPTERS: usize = 3;

impl Session {
    /// Open a book file: EPUB, MOBI/AZW3/AZW/PRC, FB2/FB2.ZIP, RTF, DOCX, HTML or TXT.
    pub fn open(path: &str, fonts: Fonts) -> Result<Session, String> {
        Ok(Session::with_book(Book::open(path)?, fonts))
    }

    pub fn with_book(book: Book, fonts: Fonts) -> Session {
        Session { book, fonts, w: 600, h: 800, style: Style::default(), chapter: 0, page: 0, want: Some(0),
                  cache: vec![], geom: None, weights: None, highlight: None, marks: vec![] }
    }

    pub fn title(&self) -> &str {
        &self.book.title
    }

    pub fn author(&self) -> &str {
        &self.book.author
    }

    pub fn cover_image(&mut self) -> Option<Vec<u8>> {
        self.book.cover_image()
    }

    pub fn chapter_count(&self) -> usize {
        self.book.spine.len()
    }

    /// The contents, each entry with where its chapter actually starts (several chapters can
    /// share one file).
    pub fn toc(&mut self) -> Vec<TocEntry> {
        let pos = self.book.toc_positions();
        self.book.toc.iter().zip(pos).map(|(c, (chapter, offset))| TocEntry { title: c.title.clone(), position: Position { chapter, offset } })
            .collect()
    }

    /// Title of the table-of-contents entry covering the current page.
    pub fn chapter_title(&mut self) -> String {
        let p = self.position();
        self.book.title_at(p.chapter, p.offset)
    }

    /// Where the reader is, for a footer: the chapter, how many pages of it are left after this
    /// one, the next chapter's title, and whether this is the book's last page.
    pub fn place(&mut self) -> Place {
        self.settle();
        let (ch, pg) = (self.chapter, self.page);
        let (start, next_start, n) = {
            let laid = self.laid(ch);
            (laid.pages[pg].start, laid.pages.get(pg + 1).map_or(usize::MAX, |p| p.start), laid.pages.len())
        };
        let toc = self.book.toc_positions();
        // the next chapter that starts after this page
        let next = toc.iter().enumerate().filter(|(_, p)| p.0 > ch || (p.0 == ch && p.1 >= next_start))
            .min_by_key(|(_, p)| **p).map(|(k, p)| (k, *p));
        let pages_left = match next {
            Some((_, (c, off))) if c == ch => {
                let at = self.laid(ch).pages.iter().rposition(|p| p.start <= off).unwrap_or(n - 1);
                at.saturating_sub(pg + 1)
            }
            _ => n - 1 - pg,
        };
        let at_end = pg + 1 >= n && ch + 1 >= self.book.spine.len();
        Place {
            chapter_title: self.book.title_at(ch, start),
            pages_left,
            next_title: next.map(|(k, _)| self.book.toc[k].title.clone()).unwrap_or_default(),
            at_end,
        }
    }

    /// Change the page size (pixels). Keeps the reading position.
    pub fn set_viewport(&mut self, w: i32, h: i32) {
        if (w, h) != (self.w, self.h) && w > 0 && h > 0 {
            let pos = self.position();
            self.w = w;
            self.h = h;
            self.relayout(pos);
        }
    }

    /// Change font size, margins, spacing or hyphenation. Keeps the reading position.
    pub fn set_style(&mut self, style: Style) {
        if style != self.style {
            let pos = self.position();
            self.fonts.set_weight(style.weight);
            self.style = style;
            self.relayout(pos);
        }
    }

    /// Change the text faces (e.g. serif to sans). Keeps the reading position.
    pub fn set_fonts(&mut self, fonts: Fonts) {
        let pos = self.position();
        self.fonts = fonts;
        self.fonts.set_weight(self.style.weight);
        self.relayout(pos);
    }

    fn relayout(&mut self, pos: Position) {
        self.cache.clear();
        self.geom = None;
        self.goto(pos);
    }

    /// The start of the current page.
    pub fn position(&mut self) -> Position {
        if let Some(offset) = self.want {
            return Position { chapter: self.chapter, offset };
        }
        let (ch, pg) = (self.chapter, self.page);
        let start = self.laid(ch).pages.get(pg).map_or(0, |p| p.start);
        Position { chapter: self.chapter, offset: start }
    }

    /// Go to the page containing this position.
    pub fn goto(&mut self, pos: Position) {
        self.chapter = pos.chapter.min(self.book.spine.len().saturating_sub(1));
        self.want = Some(pos.offset);
        self.page = 0;
        self.geom = None;
    }

    /// Lay out a chapter (or take it from the cache).
    fn laid(&mut self, chapter: usize) -> &Laid {
        if let Some(i) = self.cache.iter().position(|(c, _)| *c == chapter) {
            let entry = self.cache.remove(i);
            self.cache.push(entry);
        } else {
            let laid = self.layout_chapter(chapter);
            if self.cache.len() >= CACHE_CHAPTERS {
                self.cache.remove(0);
            }
            self.cache.push((chapter, laid));
        }
        &self.cache.last().unwrap().1
    }

    fn layout_chapter(&mut self, chapter: usize) -> Laid {
        let doc = self.book.chapter_doc(chapter);
        let lay = self.style.layout;
        let area = Rect::new(0, 0, self.w, self.h);
        let (max_w, max_h) = (area.w() - 2 * lay.margin, area.h() - lay.top - lay.bottom - 10);
        let mut images: Images = HashMap::new();
        for b in doc.blocks.iter().filter(|b| b.kind == BlockKind::Image) {
            let p = &b.runs[0].text;
            if images.contains_key(p) {
                continue;
            }
            if let Some(g) = self.book.file(p).and_then(|bytes| crate::image::decode(&bytes).ok()) {
                if g.w >= 24 && g.h >= 24 && max_w > 0 && max_h > 0 {
                    // never upscale small images more than 2x; always fit the page
                    let s = (max_w as f32 / g.w as f32).min(max_h as f32 / g.h as f32).min(2.0);
                    let fitted = crate::image::resize(&g, (g.w as f32 * s) as i32, (g.h as f32 * s) as i32);
                    images.insert(p.clone(), Rc::new(fitted));
                }
            }
        }
        // chapters that begin inside this file start on a fresh page
        let breaks: Vec<usize> = self.book.toc_positions().into_iter().filter(|p| p.0 == chapter && p.1 > 0).map(|p| p.1).collect();
        let pages = paginate_with_breaks(&doc.blocks, &mut self.fonts, self.style.font_size, area, lay, &images, &breaks);
        Laid { pages, links: doc.links }
    }

    /// Settle the current page index once the current chapter is laid out.
    fn settle(&mut self) {
        let want = self.want.take();
        let ch = self.chapter;
        let n = self.laid(ch).pages.len();
        self.page = match want {
            Some(usize::MAX) => n - 1,
            Some(off) => self.laid(ch).pages.iter().rposition(|p| p.start <= off).unwrap_or(0),
            None => self.page.min(n - 1),
        };
    }

    /// (page index within the chapter, pages in the chapter)
    pub fn page_in_chapter(&mut self) -> (usize, usize) {
        self.settle();
        let ch = self.chapter;
        (self.page, self.laid(ch).pages.len())
    }

    /// The (chapter, page) `delta` pages away from the current one, if the book has it.
    fn step(&mut self, delta: i32) -> Option<(usize, usize)> {
        self.settle();
        let (mut ch, mut pg) = (self.chapter, self.page as i64 + delta as i64);
        loop {
            let n = self.laid(ch).pages.len() as i64;
            if pg < 0 {
                if ch == 0 {
                    return None;
                }
                ch -= 1;
                pg += self.laid(ch).pages.len() as i64;
            } else if pg >= n {
                if ch + 1 >= self.book.spine.len() {
                    return None;
                }
                pg -= n;
                ch += 1;
            } else {
                return Some((ch, pg as usize));
            }
        }
    }

    /// Turn forward or back `delta` pages; false at either end of the book.
    pub fn turn(&mut self, delta: i32) -> bool {
        match self.step(delta) {
            Some((ch, pg)) => {
                self.chapter = ch;
                self.page = pg;
                self.geom = None;
                true
            }
            None => false,
        }
    }

    /// Draw the page `delta` pages from the current one (0 = current), as grayscale.
    pub fn render(&mut self, delta: i32) -> Option<Rendered> {
        let (ch, pg) = self.step(delta)?;
        let (w, h) = (self.w, self.h);
        let mut canvas = Canvas::new(w, h);
        self.laid(ch);
        let laid = &self.cache.last().unwrap().1;
        let geom = draw_page(&mut canvas, &mut self.fonts, &laid.pages[pg]);
        // shade the paper behind highlights (light) and a search match (darker); text stays as dark
        let shades = self.marks.iter().map(|m| (*m, 228u8)).chain(self.highlight.map(|m| (m, 200u8)));
        for ((p, len), shade) in shades.filter(|((p, _), _)| p.chapter == ch) {
            for r in marked_bands(&geom.words, p.offset, len) {
                for y in r.y0.max(0)..r.y1.min(h) {
                    for x in r.x0.max(0)..r.x1.min(w) {
                        let i = (y * w + x) as usize;
                        canvas.buf[i] = canvas.buf[i].min(shade);
                    }
                }
            }
        }
        if delta == 0 {
            self.geom = Some(geom.clone());
        }
        Some(Rendered { canvas, geom })
    }

    /// Draw a page as RGBA (4 bytes a pixel, rows top to bottom) in the theme's colours.
    pub fn render_rgba(&mut self, delta: i32, theme: Theme) -> Option<Vec<u8>> {
        let r = self.render(delta)?;
        Some(to_rgba(&r, theme))
    }

    /// Where the current page sits in the whole book, 0.0 to 1.0, weighted by chapter length.
    pub fn progress(&mut self) -> f32 {
        let (page, pages) = self.page_in_chapter();
        if page + 1 >= pages && self.chapter + 1 >= self.book.spine.len() {
            return 1.0; // the last page reads 100%, not 97%
        }
        if self.weights.is_none() {
            self.weights = Some(self.book.chapter_weights());
        }
        let w = self.weights.as_ref().unwrap();
        let total: f32 = w.iter().sum();
        if total <= 0.0 {
            return 0.0;
        }
        let before: f32 = w[..self.chapter.min(w.len())].iter().sum();
        let within = if pages > 1 { page as f32 / pages as f32 } else { 0.0 };
        ((before + within * w.get(self.chapter).copied().unwrap_or(0.0)) / total).clamp(0.0, 1.0)
    }

    /// Go to a fraction (0.0-1.0) of the way through the book, as a progress slider would.
    pub fn goto_progress(&mut self, f: f32) {
        if self.weights.is_none() {
            self.weights = Some(self.book.chapter_weights());
        }
        let w = self.weights.clone().unwrap();
        let total: f32 = w.iter().sum();
        let mut target = f.clamp(0.0, 1.0) * total;
        for (ch, cw) in w.iter().enumerate() {
            if target <= *cw || ch + 1 == w.len() {
                let frac = if *cw > 0.0 { (target / cw).clamp(0.0, 1.0) } else { 0.0 };
                self.goto(Position { chapter: ch, offset: 0 });
                let n = self.laid(ch).pages.len();
                let pg = ((frac * n as f32) as usize).min(n - 1);
                let offset = self.laid(ch).pages[pg].start;
                self.goto(Position { chapter: ch, offset });
                return;
            }
            target -= cw;
        }
    }

    fn current_geom(&mut self) -> PageGeom {
        if self.geom.is_none() {
            self.render(0);
        }
        self.geom.clone().unwrap_or_default()
    }

    /// What a tap at (x, y) on the current page hits.
    pub fn tap(&mut self, x: i32, y: i32) -> Tap {
        let geom = self.current_geom();
        let Some(&(_, idx)) = geom.links.iter().find(|(r, _)| r.contains(x, y)) else { return Tap::None };
        let ch = self.chapter;
        let Some(href) = self.laid(ch).links.get(idx as usize).cloned() else { return Tap::None };
        let Some((target, frag)) = self.book.resolve_link(ch, &href) else { return Tap::External(href) };
        let doc = self.book.chapter_doc(target);
        let offset = match frag.as_ref().map(|f| doc.anchors.get(f).copied()) {
            Some(Some(o)) => o,
            Some(None) if target == ch => return Tap::None, // a part this copy doesn't have
            _ => 0,
        };
        let position = Position { chapter: target, offset };
        let block = doc.blocks.iter().filter(|b| b.kind != BlockKind::Image).find(|b| b.start + b.chars() > offset);
        let text: String = block.map(|b| b.runs.iter().map(|r| r.text.as_str()).collect()).unwrap_or_default();
        if frag.is_some() && !text.is_empty() && text.chars().count() < 700 {
            return Tap::Note { text, target: position };
        }
        Tap::Jump(position)
    }

    /// The word under (x, y) on the current page.
    pub fn word_at(&mut self, x: i32, y: i32) -> Option<Word> {
        let geom = self.current_geom();
        let (rect, offset, text) = geom.words.iter().find(|(r, _, _)| r.contains(x, y))?.clone();
        let text = text.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
        (!text.is_empty()).then(|| Word { text, position: Position { chapter: self.chapter, offset }, rect })
    }

    /// The first words of the current page (a label for a bookmark).
    pub fn page_snippet(&mut self, words: usize) -> String {
        let geom = self.current_geom();
        geom.words.iter().take(words).map(|w| w.2.as_str()).collect::<Vec<_>>().join(" ")
    }

    /// Whether `pos` falls on the current page (to show a bookmark ribbon).
    pub fn on_current_page(&mut self, pos: Position) -> bool {
        self.settle();
        if pos.chapter != self.chapter {
            return false;
        }
        let (ch, pg) = (self.chapter, self.page);
        let laid = self.laid(ch);
        let start = laid.pages[pg].start;
        let end = laid.pages.get(pg + 1).map_or(usize::MAX, |p| p.start);
        pos.offset >= start && pos.offset < end
    }

    /// Mark a search match (from `search`) on its page, or clear the mark.
    pub fn set_highlight(&mut self, hit: Option<(Position, usize)>) {
        self.highlight = hit;
        self.geom = None;
    }

    /// The reader's highlights, to shade wherever they appear: (start, characters).
    pub fn set_marks(&mut self, marks: Vec<(Position, usize)>) {
        self.marks = marks;
        self.geom = None;
    }

    /// The picture at (x, y) on the current page, as the book's original image file.
    pub fn image_at(&mut self, x: i32, y: i32) -> Option<Vec<u8>> {
        let geom = self.current_geom();
        let src = geom.images.iter().find(|(r, _)| r.contains(x, y)).map(|(_, s)| s.clone())?;
        self.book.file(&src)
    }

    /// The sentence around a place in the book: where it starts, its length and its text.
    pub fn sentence_at(&mut self, pos: Position) -> Option<(Position, usize, String)> {
        sentence_at(&mut self.book, pos)
    }

    /// Search the whole book (see `search_book`).
    pub fn search(&mut self, query: &str, limit: usize) -> Vec<SearchHit> {
        search_book(&mut self.book, query, limit)
    }
}

/// The boxes to shade for the text [offset, offset + len): one band per line, from its first
/// marked word to its last (so the spaces between words are shaded too).
pub fn marked_bands(words: &[(Rect, usize, String)], offset: usize, len: usize) -> Vec<Rect> {
    let mut bands: Vec<Rect> = vec![];
    for (r, off, text) in words {
        let end = off + text.chars().count();
        if *off < offset + len && end > offset {
            match bands.last_mut() {
                Some(b) if b.y0 == r.y0 => b.x1 = b.x1.max(r.x1),
                _ => bands.push(*r),
            }
        }
    }
    bands
}

/// The sentence around `pos` (within its paragraph): start, length in characters, and text.
pub fn sentence_at(book: &mut Book, pos: Position) -> Option<(Position, usize, String)> {
    let blocks = book.chapter_blocks(pos.chapter);
    let b = blocks.iter().rev().find(|b| b.start <= pos.offset && b.kind != BlockKind::Image)?;
    let chars: Vec<char> = b.runs.iter().flat_map(|r| r.text.chars()).collect();
    if chars.is_empty() {
        return None;
    }
    let i = (pos.offset - b.start).min(chars.len() - 1);
    let is_end = |c: char| matches!(c, '.' | '!' | '?' | '。' | '！' | '？' | '…');
    let mut s = i;
    while s > 0 && !is_end(chars[s - 1]) {
        s -= 1;
    }
    let mut e = i;
    while e < chars.len() && !is_end(chars[e]) {
        e += 1;
    }
    // keep closing quotes and brackets with the sentence
    let mut e = (e + 1).min(chars.len());
    while e < chars.len() && matches!(chars[e], '"' | '”' | '’' | '\'' | ')' | ']') {
        e += 1;
    }
    while s < e && chars[s].is_whitespace() {
        s += 1;
    }
    let text: String = chars[s..e].iter().collect();
    Some((Position { chapter: pos.chapter, offset: b.start + s }, e - s, text.trim_end().to_string()))
}

/// Search text, folded so small differences don't stop a match: case, punctuation and quote
/// styles are ignored ("Alice's" finds "Alice’s"), hyphens and dashes count as spaces, and runs of
/// spaces are one. Returns the folded characters and, for each, its index in the original.
fn fold(text: &str) -> (Vec<char>, Vec<usize>) {
    let mut out = Vec::with_capacity(text.len());
    let mut idx = Vec::with_capacity(text.len());
    let mut space = true; // drop leading spaces
    for (i, c) in text.chars().enumerate() {
        if c.is_alphanumeric() {
            for l in c.to_lowercase() {
                out.push(l);
                idx.push(i);
            }
            space = false;
        } else if matches!(c, '\'' | '’' | '‘' | 'ʼ' | '`' | '\u{ad}') {
            // apostrophes join a word ("don't") whichever style; soft hyphens are invisible
        } else if !space {
            out.push(' ');
            idx.push(i);
            space = true;
        }
    }
    (out, idx)
}

/// Search every chapter of a book (see `fold` for what counts as a match). A match can run
/// across paragraphs, so a chapter heading followed by its first words is found too.
pub fn search_book(book: &mut Book, q: &str, limit: usize) -> Vec<SearchHit> {
    let mut out = vec![];
    let (mut qc, _) = fold(q);
    while qc.last() == Some(&' ') {
        qc.pop();
    }
    let qn = qc.len();
    if qn == 0 {
        return out;
    }
    for ch in 0..book.spine.len() {
        // the chapter as one string whose character positions are the reading offsets
        let blocks = book.chapter_blocks(ch);
        let mut text: Vec<char> = vec![];
        for b in &blocks {
            text.resize(b.start, ' ');
            if b.kind == BlockKind::Image {
                text.extend(std::iter::repeat(' ').take(b.chars()));
            } else {
                text.extend(b.runs.iter().flat_map(|r| r.text.chars()));
                text.push('\n');
            }
        }
        let joined: String = text.iter().collect();
        let (folded, idx) = fold(&joined);
        let mut i = 0;
        while i + qn <= folded.len() {
            if folded[i..i + qn] == qc[..] {
                let (a, z) = (idx[i], idx[i + qn - 1] + 1);
                let s = a.saturating_sub(30);
                let e = (z + 40).min(text.len());
                let snip: String = text[s..e].iter().map(|c| if *c == '\n' { ' ' } else { *c }).collect();
                let snippet = format!("{}{}{}", if s > 0 { "…" } else { "" }, snip.split_whitespace().collect::<Vec<_>>().join(" "),
                                      if e < text.len() { "…" } else { "" });
                out.push(SearchHit { snippet, chapter_title: book.title_at(ch, a), position: Position { chapter: ch, offset: a }, len: z - a });
                if out.len() >= limit {
                    return out;
                }
                i += qn;
            } else {
                i += 1;
            }
        }
    }
    out
}

/// Colour a grayscale page: text and lines between ink and paper; pictures kept natural if asked.
pub fn to_rgba(r: &Rendered, theme: Theme) -> Vec<u8> {
    let c = &r.canvas;
    let mut lut = [[0u8; 4]; 256];
    for (v, e) in lut.iter_mut().enumerate() {
        for k in 0..3 {
            let (ink, paper) = (theme.ink[k] as i32, theme.paper[k] as i32);
            e[k] = (ink + (paper - ink) * v as i32 / 255) as u8;
        }
        e[3] = 255;
    }
    let mut out = Vec::with_capacity((c.w * c.h * 4) as usize);
    for v in &c.buf {
        out.extend_from_slice(&lut[*v as usize]);
    }
    if theme.natural_images {
        for (im, _) in &r.geom.images {
            for y in im.y0.max(0)..im.y1.min(c.h) {
                for x in im.x0.max(0)..im.x1.min(c.w) {
                    let i = (y * c.w + x) as usize;
                    let v = c.buf[i];
                    out[i * 4..i * 4 + 3].copy_from_slice(&[v, v, v]);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Session {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/sample.epub");
        let mut s = Session::open(path, crate::test_fonts()).expect("open sample");
        s.set_viewport(600, 800);
        s
    }

    /// A minimal EPUB (stored zip) for tests.
    fn epub(path: &str, files: &[(&str, &str)]) {
        fn crc32(d: &[u8]) -> u32 {
            let mut c = !0u32;
            for &b in d {
                c ^= b as u32;
                for _ in 0..8 {
                    c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
                }
            }
            !c
        }
        let (mut out, mut central) = (vec![], vec![]);
        for (name, body) in files {
            let (n, b) = (name.as_bytes(), body.as_bytes());
            let off = out.len() as u32;
            let head = |sig: u32, central: bool| {
                let mut h = vec![];
                h.extend(sig.to_le_bytes());
                if central { h.extend(20u16.to_le_bytes()); }
                h.extend([20u16, 0, 0, 0, 0].iter().flat_map(|x| x.to_le_bytes()));
                h.extend(crc32(b).to_le_bytes());
                h.extend((b.len() as u32).to_le_bytes());
                h.extend((b.len() as u32).to_le_bytes());
                h.extend((n.len() as u16).to_le_bytes());
                h.extend(0u16.to_le_bytes());
                if central {
                    h.extend([0u16, 0, 0].iter().flat_map(|x| x.to_le_bytes()));
                    h.extend(0u32.to_le_bytes());
                    h.extend(off.to_le_bytes());
                }
                h.extend(n);
                h
            };
            out.extend(head(0x0403_4b50, false));
            out.extend(b);
            central.extend(head(0x0201_4b50, true));
        }
        let (cd_off, cd_len, count) = (out.len() as u32, central.len() as u32, files.len() as u16);
        out.extend(central);
        out.extend(0x0605_4b50u32.to_le_bytes());
        out.extend([0u16, 0, count, count].iter().flat_map(|x| x.to_le_bytes()));
        out.extend(cd_len.to_le_bytes());
        out.extend(cd_off.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        std::fs::write(path, out).unwrap();
    }

    /// Three chapters in one file, as many Gutenberg books are made, with a contents that points
    /// at each by #id.
    fn shared_file_book() -> Session {
        let para = "<p>Words to fill the page and push the next chapter further down the file, so it starts on a later page.</p>".repeat(30);
        let body = format!(r#"<html><body><h2 id="c1">I. The First</h2>{para}<h2 id="c2">II. The Second</h2><p>Second begins here.</p>{para}
            <h2 id="c3">III. The Third</h2><p>Third begins here, the end.</p></body></html>"#);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!("kinos-shared-{}-{}.epub", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        let path = path.to_str().unwrap();
        epub(path, &[
            ("mimetype", "application/epub+zip"),
            ("META-INF/container.xml", r#"<container><rootfiles><rootfile full-path="OPS/content.opf"/></rootfiles></container>"#),
            ("OPS/content.opf", r#"<package><metadata><dc:title>Shared</dc:title></metadata><manifest>
                <item id="t" href="text.xhtml" media-type="application/xhtml+xml"/>
                <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/></manifest>
                <spine toc="ncx"><itemref idref="t"/></spine></package>"#),
            ("OPS/toc.ncx", r#"<ncx><navMap>
                <navPoint><navLabel><text>I. The First</text></navLabel><content src="text.xhtml#c1"/></navPoint>
                <navPoint><navLabel><text>II. The Second</text></navLabel><content src="text.xhtml#c2"/></navPoint>
                <navPoint><navLabel><text>III. The Third</text></navLabel><content src="text.xhtml#c3"/></navPoint></navMap></ncx>"#),
            ("OPS/text.xhtml", &body),
        ]);
        let mut s = Session::open(path, crate::test_fonts()).unwrap();
        let _ = std::fs::remove_file(path);
        s.set_viewport(600, 800);
        s
    }

    #[test]
    fn contents_lists_every_chapter_and_lands_on_its_heading() {
        let mut s = shared_file_book();
        let toc = s.toc();
        assert_eq!(toc.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["I. The First", "II. The Second", "III. The Third"]);
        for t in &toc {
            s.goto(t.position);
            assert!(s.page_snippet(8).starts_with(&t.title), "{} opens at {:?}", t.title, s.page_snippet(8));
            assert_eq!(s.chapter_title(), t.title);
        }
        s.goto(toc[1].position);
        let place = s.place();
        assert_eq!(place.chapter_title, "II. The Second");
        assert_eq!(place.next_title, "III. The Third");
        assert!(!place.at_end);
        // the last page: the end of the book, 100%
        s.goto_progress(1.0);
        assert!(s.place().at_end);
        assert_eq!(s.progress(), 1.0);
    }

    #[test]
    fn search_ignores_quote_styles_punctuation_and_case() {
        let mut s = shared_file_book();
        // the book has "II. The Second" then "Second begins here." in the next paragraph
        let hits = s.search("the second second begins", 5);
        assert_eq!(hits.len(), 1, "matches across the heading and its first paragraph");
        assert_eq!(hits[0].chapter_title, "II. The Second");
        assert!(!s.search("THIRD BEGINS HERE THE END", 5).is_empty(), "commas and case don't matter");
        assert!(!s.search("push the next-chapter", 5).is_empty(), "a hyphen matches a space");
        s.goto(hits[0].position);
        assert!(s.page_snippet(40).contains("Second begins"));
    }

    #[test]
    fn search_finds_curly_apostrophes() {
        let mut b = crate::epub::Book::from_blocks("t", "", vec![("One".into(), crate::epub::html_to_doc("<p>Alice’s “Evidence” — at last.</p>", false).0)]);
        let hits = search_book(&mut b, "alice's evidence at last", 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].len, "Alice’s “Evidence” — at last".chars().count());
    }

    #[test]
    fn turns_pages_across_chapters_and_back() {
        let mut s = sample();
        assert!(s.chapter_count() > 1);
        assert!(!s.turn(-1), "no page before the first");
        let mut seen = vec![s.position()];
        while s.turn(1) {
            let p = s.position();
            assert!(p > *seen.last().unwrap(), "{p:?} after {seen:?}");
            seen.push(p);
        }
        assert_eq!(seen.last().unwrap().chapter, s.chapter_count() - 1);
        for p in seen.iter().rev().skip(1) {
            assert!(s.turn(-1));
            assert_eq!(s.position(), *p);
        }
        assert!(!s.turn(-1));
    }

    #[test]
    fn position_survives_relayout() {
        let mut s = sample();
        for _ in 0..3 {
            s.turn(1);
        }
        let before = s.position();
        s.set_style(Style { font_size: 28, ..Style::default() });
        let p = s.position();
        assert_eq!(p.chapter, before.chapter);
        assert!(p.offset <= before.offset, "the page shown still contains the old page's start");
        s.set_style(Style::default());
        s.set_viewport(1080, 1920);
        assert!(s.position().offset <= before.offset);
    }

    #[test]
    fn neighbours_render_without_moving() {
        let mut s = sample();
        s.turn(1);
        let here = s.position();
        assert!(s.render(-1).is_some());
        assert!(s.render(1).is_some());
        assert_eq!(s.position(), here);
        let rgba = s.render_rgba(0, Theme { paper: [20, 20, 20], ink: [230, 230, 230], natural_images: true }).unwrap();
        assert_eq!(rgba.len(), 600 * 800 * 4);
        assert_eq!(&rgba[..4], &[20, 20, 20, 255], "corner is paper");
        assert!(s.render(-100).is_none());
    }

    #[test]
    fn progress_grows_and_slider_lands_near() {
        let mut s = sample();
        let mut last = s.progress();
        assert_eq!(last, 0.0);
        while s.turn(1) {
            let p = s.progress();
            assert!(p >= last, "{p} < {last}");
            last = p;
        }
        assert!(last > 0.5);
        s.goto_progress(0.5);
        let p = s.progress();
        assert!((0.25..=0.75).contains(&p), "{p}");
    }

    #[test]
    fn search_is_case_insensitive() {
        let mut s = sample();
        let word = s.page_snippet(1);
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        assert!(!word.is_empty());
        let hits = s.search(&word.to_uppercase(), 10);
        assert!(!hits.is_empty(), "no hits for {word}");
        s.goto(hits[0].position);
        assert!(s.on_current_page(hits[0].position));
    }
}
