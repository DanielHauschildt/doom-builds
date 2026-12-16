//! The picture of 320 × 200 that everything besides the level is drawn on (chapter 10 §0.2, §0.3).
use crate::draw::gfx::{Gfx, Pic};

pub struct Canvas {
    pub px: Vec<u8>,
    /// what was drawn since `clear`: in views 1 to 3 only this covers the level
    pub on: Vec<bool>,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas { px: vec![0; 64000], on: vec![false; 64000] }
    }
}

impl Canvas {
    pub fn clear(&mut self) {
        self.on.fill(false);
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if (0..320).contains(&x) && (0..200).contains(&y) {
            let i = (y * 320 + x) as usize;
            self.px[i] = c;
            self.on[i] = true;
        }
    }
    pub fn pic(&mut self, p: &Pic, x: i32, y: i32) {
        self.pic_flip(p, x, y, false);
    }
    pub fn pic_flip(&mut self, p: &Pic, x: i32, y: i32, flip: bool) {
        let (x, y) = (x - p.left, y - p.top);
        for r in 0..p.h {
            for c in 0..p.w {
                let i = (r * p.w + if flip { p.w - 1 - c } else { c }) as usize;
                if p.on[i] {
                    self.put(x + c, y + r, p.px[i]);
                }
            }
        }
    }
    pub fn named(&mut self, g: &Gfx, name: &str, x: i32, y: i32) {
        self.pic(&g.need(name), x, y);
    }
    /// A flat, repeated from the top left corner, in a part of the picture.
    pub fn tiles(&mut self, f: &[u8], x: i32, y: i32, w: i32, h: i32) {
        for r in y..y + h {
            for c in x..x + w {
                self.put(c, r, f[((r & 63) * 64 + (c & 63)) as usize]);
            }
        }
    }
    /// One line. Returns where it ends.
    pub fn text(&mut self, g: &Gfx, mut x: i32, y: i32, s: &str) -> i32 {
        for c in s.chars() {
            match glyph(g, c) {
                Some(p) => {
                    if x + p.w > 320 {
                        break;
                    }
                    self.pic(&p, x, y);
                    x += p.w;
                }
                None => {
                    x += 4;
                    if x >= 320 {
                        break;
                    }
                }
            }
        }
        x
    }
    /// One line with a dark edge, which stays readable on paint.
    pub fn text_edged(&mut self, g: &Gfx, x: i32, y: i32, s: &str) {
        let mut x1 = x;
        for c in s.chars() {
            let Some(p) = glyph(g, c) else {
                x1 += 4;
                continue;
            };
            for i in (0..p.w * p.h).filter(|i| p.on[*i as usize]) {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1)] {
                    self.put(x1 + i % p.w + dx, y + i / p.w + dy, 0);
                }
            }
            x1 += p.w;
        }
        self.text(g, x, y, s);
    }
    /// Several lines, `step` pixels apart.
    pub fn lines(&mut self, g: &Gfx, x: i32, y: i32, step: i32, s: &str) {
        for (i, l) in s.split('\n').enumerate() {
            if self.text(g, x, y + i as i32 * step, l) > 320 {
                break;
            }
        }
    }
}

pub fn glyph(g: &Gfx, c: char) -> Option<std::sync::Arc<Pic>> {
    let c = c.to_ascii_uppercase() as u32;
    if !(33..=95).contains(&c) {
        return None;
    }
    g.pic(&format!("STCFN{c:03}"))
}
pub fn width(g: &Gfx, s: &str) -> i32 {
    s.chars().map(|c| glyph(g, c).map_or(4, |p| p.w)).sum()
}
pub fn font_height(g: &Gfx) -> i32 {
    g.pic("STCFN033").map_or(7, |p| p.h)
}
