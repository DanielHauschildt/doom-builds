//! Drawing pictures and text on the 640 x 400 screen, in 320 x 200 coordinates doubled.
use super::{SCREENH, SCREENW};
use crate::assets::{patch, Assets, Pic};
use crate::wad::Wad;

pub struct Screen<'a> {
    pub fb: &'a mut [u8],
    pub wad: &'a Wad,
    pub assets: &'a Assets,
}

impl<'a> Screen<'a> {
    pub fn pic(&self, name: &str) -> Option<std::rc::Rc<Pic>> {
        patch(self.wad, self.assets, name)
    }
    /// Draw a patch at 320x200 coordinates, each pixel 2x2 (times `mag`).
    pub fn draw_pic_scaled(&mut self, p: &Pic, x: i32, y: i32, mag: i32, cmap: Option<&[u8; 256]>) {
        let x0 = (x - p.leftoffset * mag) * 2;
        let y0 = (y - p.topoffset * mag) * 2;
        let s = 2 * mag;
        for px in 0..p.width {
            for py in 0..p.height {
                let i = (px * p.height + py) as usize;
                if !p.opaque[i] {
                    continue;
                }
                let mut c = p.pixels[i];
                if let Some(m) = cmap {
                    c = m[c as usize];
                }
                for dx in 0..s {
                    let sx = x0 + px * s + dx;
                    if sx < 0 || sx >= SCREENW as i32 {
                        continue;
                    }
                    for dy in 0..s {
                        let sy = y0 + py * s + dy;
                        if sy < 0 || sy >= SCREENH as i32 {
                            continue;
                        }
                        self.fb[sy as usize * SCREENW + sx as usize] = c;
                    }
                }
            }
        }
    }
    pub fn draw(&mut self, name: &str, x: i32, y: i32) {
        if let Some(p) = self.pic(name) {
            self.draw_pic_scaled(&p, x, y, 1, None);
        }
    }
    pub fn draw_mag(&mut self, name: &str, x: i32, y: i32, mag: i32) {
        if let Some(p) = self.pic(name) {
            self.draw_pic_scaled(&p, x, y, mag, None);
        }
    }
    /// Fill a 320x200 rectangle with a flat pattern.
    pub fn fill_flat(&mut self, flat: &str, x: i32, y: i32, w: i32, h: i32) {
        let Some(&fi) = self.assets.flat_map.get(flat) else { return };
        let f = &self.assets.flats[fi];
        for yy in y * 2..(y + h) * 2 {
            for xx in x * 2..(x + w) * 2 {
                if xx < 0 || yy < 0 || xx >= SCREENW as i32 || yy >= SCREENH as i32 {
                    continue;
                }
                let (u, v) = (((xx / 2) & 63) as usize, ((yy / 2) & 63) as usize);
                self.fb[yy as usize * SCREENW + xx as usize] = f[v * 64 + u];
            }
        }
    }
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in (y * 2).max(0)..((y + h) * 2).min(SCREENH as i32) {
            for xx in (x * 2).max(0)..((x + w) * 2).min(SCREENW as i32) {
                self.fb[yy as usize * SCREENW + xx as usize] = c;
            }
        }
    }
    /// A pixel at 640x400.
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < SCREENW as i32 && y < SCREENH as i32 {
            self.fb[y as usize * SCREENW + x as usize] = c;
        }
    }

    // ---------- the font of chapter 10 (STCFN) ----------
    fn font_char(&self, c: char) -> Option<std::rc::Rc<Pic>> {
        let c = c.to_ascii_uppercase();
        let n = c as u32;
        if !(33..=95).contains(&n) && n != 121 {
            return None;
        }
        self.pic(&format!("STCFN{:03}", n))
    }
    pub fn text_width(&self, s: &str) -> i32 {
        self.text_width_mag(s, 1)
    }
    pub fn text_width_mag(&self, s: &str, mag: i32) -> i32 {
        let mut w = 0;
        for c in s.chars() {
            match self.font_char(c) {
                Some(p) => w += p.width * mag,
                None => w += 4 * mag,
            }
        }
        w
    }
    pub fn text(&mut self, s: &str, x: i32, y: i32) {
        self.text_mag(s, x, y, 1);
    }
    pub fn text_mag(&mut self, s: &str, x: i32, y: i32, mag: i32) {
        let mut cx = x;
        let mut cy = y;
        for c in s.chars() {
            if c == '\n' {
                cx = x;
                cy += 12 * mag;
                continue;
            }
            match self.font_char(c) {
                Some(p) => {
                    // patches drawn without their offsets
                    let q = Pic { leftoffset: 0, topoffset: 0, ..(*p).clone() };
                    self.draw_pic_scaled(&q, cx, cy, mag, None);
                    cx += p.width * mag;
                }
                None => cx += 4 * mag,
            }
        }
    }
    pub fn text_centered(&mut self, s: &str, y: i32, mag: i32) {
        let w = self.text_width_mag(s, mag);
        self.text_mag(s, 160 - w / 2, y, mag);
    }
    /// Numbers in a digit font (STTNUM0.. or WINUM0..), right edge at x.
    pub fn number_right(&mut self, prefix: &str, n: i32, xr: i32, y: i32, mag: i32) -> i32 {
        let s = n.to_string();
        let mut x = xr;
        for ch in s.chars().rev() {
            if let Some(p) = self.pic(&format!("{}{}", prefix, ch)) {
                x -= p.width * mag;
                let q = Pic { leftoffset: 0, topoffset: 0, ..(*p).clone() };
                self.draw_pic_scaled(&q, x, y, mag, None);
            }
        }
        x
    }
    pub fn number_width(&self, prefix: &str, n: i32, mag: i32) -> i32 {
        n.to_string().chars().map(|c| self.pic(&format!("{}{}", prefix, c)).map(|p| p.width * mag).unwrap_or(0)).sum()
    }
}
