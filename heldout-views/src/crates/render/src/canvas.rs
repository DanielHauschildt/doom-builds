//! The screen as everything but the 3D view sees it: 320 × 200 pixels, each shown as 1 or 2 × 2 real ones.
use crate::tex::{at, strips, Pic};
use doom_core::wad::Wad;
use doom_core::{fatal, Game};

pub struct Canvas {
    pub px: Vec<u8>,
    /// 1 in view 0, 2 in the others
    pub s: usize,
}
impl Canvas {
    pub fn new(s: usize) -> Canvas { Canvas { px: vec![0; 64000 * s * s], s } }
    pub fn width(&self) -> usize { 320 * self.s }
    pub fn height(&self) -> usize { 200 * self.s }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        let i = y as usize * 320 + x as usize;
        if self.s == 1 {
            self.px[i] = c;
        } else {
            let i = y as usize * 1280 + x as usize * 2;
            self.px[i] = c;
            self.px[i + 1] = c;
            self.px[i + 640] = c;
            self.px[i + 641] = c;
        }
    }
    /// Chapter 09 §1.2
    pub fn pic(&mut self, wad: &Wad, name: &str, x: i32, y: i32) { self.lump(wad, wad.get(name), name, x, y, false) }
    pub fn pic_if(&mut self, wad: &Wad, name: &str, x: i32, y: i32) {
        if let Some(l) = wad.find(name) {
            self.lump(wad, l, name, x, y, false);
        }
    }
    pub fn lump(&mut self, wad: &Wad, l: usize, name: &str, x: i32, y: i32, flip: bool) {
        let d = wad.data(l);
        let p = Pic::new(d);
        let (x, y) = (x - p.left, y - p.top);
        if x < 0 || y < 0 || x + p.w > 320 || y + p.h > 200 {
            fatal(format!("picture {name} doesn't fit on the screen at {x}, {y}"));
        }
        for cx in 0..p.w {
            let sx = x + if flip { p.w - 1 - cx } else { cx };
            strips(d, p.col(cx), |row, src, n| {
                for k in 0..n as i32 {
                    if y + row + k < 200 {
                        self.put(sx, y + row + k, at(d, src as i64 + k as i64));
                    }
                }
            });
        }
    }
    /// Chapter 10 §0.3 and §2.1: returns the x after the text.
    pub fn line(&mut self, wad: &Wad, text: &str, mut x: i32, y: i32) -> i32 {
        for c in text.chars() {
            let c = c.to_ascii_uppercase() as u32;
            if (33..=95).contains(&c) {
                let n = format!("STCFN{c:03}");
                let w = pic_w(wad, &n);
                if x + w > 320 {
                    break;
                }
                self.pic(wad, &n, x, y);
                x += w;
            } else {
                x += 4;
                if x >= 320 {
                    break;
                }
            }
        }
        x
    }
    /// Text with line breaks, `step` pixels apart; at most `max` characters.
    pub fn text(&mut self, wad: &Wad, text: &str, x: i32, y: i32, step: i32, max: usize) {
        let (mut cx, mut cy) = (x, y);
        for c in text.chars().take(max) {
            if c == '\n' {
                cx = x;
                cy += step;
                continue;
            }
            let c = c.to_ascii_uppercase() as u32;
            if !(33..=95).contains(&c) {
                cx += 4;
                continue;
            }
            let n = format!("STCFN{c:03}");
            let w = pic_w(wad, &n);
            if cx + w > 320 {
                break;
            }
            self.pic(wad, &n, cx, cy);
            cx += w;
        }
    }
    /// A 64 × 64 flat over the whole picture.
    pub fn tiles(&mut self, f: &[u8], h: i32) {
        for y in 0..h {
            for x in 0..320 {
                self.put(x, y, f[(y as usize & 63) * 64 + (x as usize & 63)]);
            }
        }
    }
}
pub fn pic_w(wad: &Wad, name: &str) -> i32 { Pic::new(wad.lump(name)).w }
pub fn pic_h(wad: &Wad, name: &str) -> i32 { Pic::new(wad.lump(name)).h }
pub fn font_height(g: &Game) -> i32 { pic_h(&g.wad, "STCFN033") }
