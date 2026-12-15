//! 320x200 frame buffers and patch drawing (spec/10 10.0).
use crate::game::Game;
use crate::gfx::posts;
use crate::wad::*;

pub const W: i32 = 320;
pub const H: i32 = 200;

pub struct Video {
    /// screen 0
    pub screen: Vec<u8>,
    /// screen 4: status bar background, rows 168..200
    pub bar: Vec<u8>,
    pub palette: usize,
    pub gamma: usize,
}

impl Video {
    pub fn new() -> Video {
        Video { screen: vec![0; (W * H) as usize], bar: vec![0; (W * 32) as usize], palette: 0, gamma: 0 }
    }
}

pub struct PatchInfo {
    pub w: i32,
    pub h: i32,
    pub left: i32,
    pub top: i32,
}
pub fn info(p: &[u8]) -> PatchInfo {
    PatchInfo { w: i16le(p, 0), h: i16le(p, 2), left: i16le(p, 4), top: i16le(p, 6) }
}

/// V_DrawPatch: draws nothing unless the whole patch is inside the buffer.
pub fn draw_patch(dst: &mut [u8], p: &[u8], x: i32, y: i32, flip: bool) {
    let i = info(p);
    let (x, y) = (x - i.left, y - i.top);
    let rows = dst.len() as i32 / W;
    if x < 0 || x + i.w > W || y < 0 || y + i.h > rows {
        return;
    }
    for c in 0..i.w {
        let src = if flip { i.w - 1 - c } else { c };
        for (top, px) in posts(p, src as usize) {
            for (k, &v) in px.iter().enumerate() {
                let o = (y + top + k as i32) * W + x + c;
                if let Some(d) = dst.get_mut(o as usize) {
                    *d = v;
                }
            }
        }
    }
}

impl Game {
    pub fn patch(&mut self, x: i32, y: i32, name: &str) {
        let n = self.wad.num(name);
        draw_patch(&mut self.v.screen, self.wad.data(n), x, y, false);
    }
    pub fn pinfo(&self, name: &str) -> PatchInfo {
        info(self.wad.get(name))
    }
    /// Restores a rectangle of the status bar from its background.
    pub fn bar_erase(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for r in y.max(168)..(y + h).min(H) {
            let (a, b) = (x.max(0) as usize, (x + w).min(W) as usize);
            let (s, d) = (((r - 168) * W) as usize, (r * W) as usize);
            self.v.screen[d + a..d + b].copy_from_slice(&self.v.bar[s + a..s + b]);
        }
    }

    pub fn font_width(&self, c: u8) -> Option<i32> {
        let c = c.to_ascii_uppercase();
        (b'!'..=b'_').contains(&c).then(|| self.pinfo(&format!("STCFN{c:03}")).w)
    }
    /// HUlib_drawTextLine
    pub fn draw_text_line(&mut self, x: i32, y: i32, text: &str, cursor: bool) {
        let mut x = x;
        for c in text.bytes() {
            if let Some(w) = self.font_width(c) {
                if x + w > W {
                    break;
                }
                self.patch(x, y, &format!("STCFN{:03}", c.to_ascii_uppercase()));
                x += w;
            } else {
                x += 4;
                if x >= W {
                    break;
                }
            }
        }
        if cursor && x + self.font_width(b'_').unwrap_or(8) <= W {
            self.patch(x, y, "STCFN095");
        }
    }

    /// The palette in effect as the VGA received it (6 bits per channel).
    pub fn rgb_palette(&self, gamma: usize) -> Vec<u8> {
        let p = &self.gfx.playpal[self.v.palette * 768..self.v.palette * 768 + 768];
        p.iter().map(|&c| crate::tables::GAMMATABLE[gamma][c as usize] as u8 & 0xFC).collect()
    }
}
