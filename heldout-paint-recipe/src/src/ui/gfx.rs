//! A 320x200 drawing surface with transparency, patches (chapter 03 §4.1), flats and the small font.
use crate::game::wad::{rd_i16, rd_i32};
use crate::game::*;

pub const SW: i32 = 320;
pub const SH: i32 = 200;
/// marks a pixel that nothing was drawn on (overlay for the 640x400 screen)
pub const CLEAR: u16 = 0x100;

pub struct Canvas {
    pub px: Vec<u16>,
}

pub fn lump<'a>(g: &'a Game, name: &str) -> Option<&'a [u8]> {
    let i = g.wad.check_num(name)?;
    let b = g.wad.lump(i);
    if b.len() < 8 {
        return None;
    }
    Some(b)
}

pub fn patch_w(p: &[u8]) -> i32 {
    rd_i16(p, 0) as i32
}
pub fn patch_h(p: &[u8]) -> i32 {
    rd_i16(p, 2) as i32
}
pub fn patch_lo(p: &[u8]) -> i32 {
    rd_i16(p, 4) as i32
}
pub fn patch_to(p: &[u8]) -> i32 {
    rd_i16(p, 6) as i32
}

impl Canvas {
    pub fn new() -> Canvas {
        Canvas { px: vec![CLEAR; (SW * SH) as usize] }
    }
    pub fn fill(&mut self, c: u16) {
        self.px.fill(c);
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < SW && y < SH {
            self.px[(y * SW + x) as usize] = c as u16;
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c);
            }
        }
    }
    /// Draws one column of a patch with its top at screen row y0 (no offsets).
    fn column(&mut self, p: &[u8], col: i32, sx: i32, y0: i32, flip_w: Option<i32>) {
        let w = patch_w(p);
        let c = match flip_w {
            Some(_) => w - 1 - col,
            None => col,
        };
        if c < 0 || c >= w {
            return;
        }
        let mut o = rd_i32(p, 8 + 4 * c as usize) as usize;
        while o < p.len() && p[o] != 255 {
            let top = p[o] as i32;
            let n = *p.get(o + 1).unwrap_or(&0) as usize;
            for k in 0..n {
                if let Some(&v) = p.get(o + 3 + k) {
                    self.put(sx, y0 + top + k as i32, v);
                }
            }
            o += n + 4;
        }
    }
    /// Draws a patch at (x, y), moved by its offsets. Pixels outside are clipped.
    pub fn patch(&mut self, x: i32, y: i32, p: &[u8]) {
        let x0 = x - patch_lo(p);
        let y0 = y - patch_to(p);
        for c in 0..patch_w(p) {
            self.column(p, c, x0 + c, y0, None);
        }
    }
    pub fn patch_flipped(&mut self, x: i32, y: i32, p: &[u8]) {
        let x0 = x - patch_lo(p);
        let y0 = y - patch_to(p);
        let w = patch_w(p);
        for c in 0..w {
            self.column(p, c, x0 + c, y0, Some(w));
        }
    }
    /// Patch without offsets, only one column, at screen column sx (bunny scroll).
    pub fn patch_col(&mut self, sx: i32, p: &[u8], col: i32) {
        self.column(p, col, sx, 0, None);
    }
    pub fn named(&mut self, g: &Game, x: i32, y: i32, name: &str) {
        if let Some(p) = lump(g, name) {
            self.patch(x, y, p);
        }
    }
    /// A flat tiled over the rectangle, from the top left corner of the screen.
    pub fn flat_tile(&mut self, flat: &[u8], x: i32, y: i32, w: i32, h: i32) {
        if flat.len() < 4096 {
            return;
        }
        for yy in y.max(0)..(y + h).min(SH) {
            for xx in x.max(0)..(x + w).min(SW) {
                self.px[(yy * SW + xx) as usize] = flat[((yy & 63) * 64 + (xx & 63)) as usize] as u16;
            }
        }
    }
}

/// The small font (chapter 10 §0.3).
pub struct Font {
    pub glyphs: Vec<Option<usize>>,
    pub height: i32,
}

impl Font {
    pub fn load(g: &Game) -> Font {
        let mut glyphs = Vec::new();
        for c in 33..=95 {
            glyphs.push(g.wad.check_num(&format!("STCFN{:03}", c)));
        }
        let height = glyphs[0].map(|i| patch_h(g.wad.lump(i))).unwrap_or(7);
        Font { glyphs, height }
    }
    pub fn glyph<'a>(&self, g: &'a Game, ch: u8) -> Option<&'a [u8]> {
        let c = ch.to_ascii_uppercase();
        if !(33..=95).contains(&c) {
            return None;
        }
        self.glyphs[(c - 33) as usize].map(|i| g.wad.lump(i))
    }
    pub fn char_w(&self, g: &Game, ch: u8) -> i32 {
        match self.glyph(g, ch) {
            Some(p) => patch_w(p),
            None => 4,
        }
    }
    pub fn width(&self, g: &Game, s: &str) -> i32 {
        s.bytes().map(|c| self.char_w(g, c)).sum()
    }
    /// Message line drawing (§2.1): at most 80 characters, stops at the right edge.
    pub fn line(&self, g: &Game, cv: &mut Canvas, x: i32, y: i32, s: &str) -> i32 {
        let mut cx = x;
        for &c in s.as_bytes().iter().take(80) {
            match self.glyph(g, c) {
                Some(p) => {
                    let w = patch_w(p);
                    if cx + w > SW {
                        break;
                    }
                    cv.patch(cx, y, p);
                    cx += w;
                }
                None => {
                    cx += 4;
                    if cx >= SW {
                        break;
                    }
                }
            }
        }
        cx
    }
    /// Menu text (§4.1): line breaks go back to x and 12 down (or `step` down).
    pub fn text(&self, g: &Game, cv: &mut Canvas, x: i32, y: i32, s: &str, step: i32) {
        let mut cx = x;
        let mut cy = y;
        for &c in s.as_bytes() {
            if c == b'\n' {
                cx = x;
                cy += step;
                continue;
            }
            match self.glyph(g, c) {
                Some(p) => {
                    let w = patch_w(p);
                    if cx + w > SW {
                        break;
                    }
                    cv.patch(cx, cy, p);
                    cx += w;
                }
                None => cx += 4,
            }
        }
    }
}
