//! Flat pictures drawn on the 320 × 200 screen, each pixel shown as 2 × 2 (views §2).
use crate::assets::Patch;
use crate::render::{Frame, SW};
use crate::wad::Wad;

pub struct Gfx<'a> {
    pub fr: &'a mut Frame,
    pub wad: &'a Wad,
}

impl<'a> Gfx<'a> {
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if x < 0 || y < 0 || x >= 320 || y >= 200 {
            return;
        }
        let i = (y as usize * 2) * SW + x as usize * 2;
        self.fr.px[i] = c;
        self.fr.px[i + 1] = c;
        self.fr.px[i + SW] = c;
        self.fr.px[i + SW + 1] = c;
    }

    pub fn lump(&self, name: &str) -> Option<&'a [u8]> {
        self.wad.get(name)
    }

    pub fn patch_size(&self, name: &str) -> (i32, i32) {
        match self.wad.get(name) {
            Some(d) if d.len() >= 8 => {
                let p = Patch::new(d);
                (p.width(), p.height())
            }
            _ => (0, 0),
        }
    }

    /// Draws a patch at (x, y) minus its offsets, with an optional scale factor (1 = normal).
    pub fn patch_scaled(&mut self, name: &str, x: i32, y: i32, scale: i32, flip: bool) {
        let Some(d) = self.wad.get(name) else { return };
        self.patch_data(d, x, y, scale, flip);
    }

    pub fn patch(&mut self, name: &str, x: i32, y: i32) {
        self.patch_scaled(name, x, y, 1, false);
    }

    pub fn patch_data(&mut self, d: &[u8], x: i32, y: i32, scale: i32, flip: bool) {
        if d.len() < 8 {
            return;
        }
        let p = Patch::new(d);
        let w = p.width();
        let x0 = x - p.leftoffset() * scale;
        let y0 = y - p.topoffset() * scale;
        for c in 0..w {
            let sc = if flip { w - 1 - c } else { c };
            for (start, pixels) in p.posts(sc) {
                for (k, &px) in pixels.iter().enumerate() {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            self.put(x0 + c * scale + sx, y0 + (start + k as i32) * scale + sy, px);
                        }
                    }
                }
            }
        }
    }

    /// Fills a rectangle of the 320 × 200 screen with a 64 × 64 flat, tiled from the top left corner.
    pub fn flat_fill(&mut self, flat: &[u8], x0: i32, y0: i32, x1: i32, y1: i32) {
        if flat.len() < 4096 {
            return;
        }
        for y in y0..y1 {
            for x in x0..x1 {
                self.put(x, y, flat[((y & 63) * 64 + (x & 63)) as usize]);
            }
        }
    }

    pub fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.put(x, y, c);
            }
        }
    }

    // ---- font (chapter 10 §0.3) ----
    fn glyph(&self, ch: char) -> Option<&'a [u8]> {
        let c = ch.to_ascii_uppercase() as u32;
        if !(33..=95).contains(&c) {
            return None;
        }
        self.wad.get(&format!("STCFN{:03}", c))
    }

    pub fn text_width(&self, s: &str) -> i32 {
        s.chars()
            .map(|c| match self.glyph(c) {
                Some(d) if d.len() >= 8 => Patch::new(d).width(),
                _ => 4,
            })
            .sum()
    }

    pub fn font_height(&self) -> i32 {
        self.glyph('!').map(|d| Patch::new(d).height()).unwrap_or(7)
    }

    /// Text with line breaks going back to x and `line_step` down.
    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, line_step: i32) {
        let mut cx = x;
        let mut cy = y;
        for ch in s.chars() {
            if ch == '\n' {
                cx = x;
                cy += line_step * scale;
                continue;
            }
            match self.glyph(ch) {
                Some(d) if d.len() >= 8 => {
                    let w = Patch::new(d).width() * scale;
                    if cx + w > 320 {
                        break;
                    }
                    self.patch_data(d, cx, cy, scale, false);
                    cx += w;
                }
                _ => cx += 4 * scale,
            }
        }
    }

    pub fn text_right(&mut self, s: &str, right: i32, y: i32) {
        let w = self.text_width(s);
        self.text(s, right - w, y, 1, 12);
    }

    /// Right-aligned number with the digits `prefix0`..`prefix9`.
    pub fn number_right(&mut self, prefix: &str, n: i32, right: i32, y: i32, scale: i32) {
        let s = n.max(0).to_string();
        let (dw, _) = self.patch_size(&format!("{}0", prefix));
        let mut x = right - dw * scale * s.len() as i32;
        for ch in s.chars() {
            self.patch_scaled(&format!("{}{}", prefix, ch), x, y, scale, false);
            x += dw * scale;
        }
    }
}

pub fn race_time(tics: i32) -> String {
    if tics <= 0 {
        return "0:00.00".into();
    }
    let h = tics as i64 * 100 / 35;
    format!("{}:{:02}.{:02}", h / 6000, (h / 100) % 60, h % 100)
}
