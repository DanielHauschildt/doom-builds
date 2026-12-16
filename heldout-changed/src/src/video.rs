//! The picture, flat pictures and the palette (chapters 09 §1, 10 §0.2)
use crate::data::tb;
use crate::fatal;
use crate::game::Game;
use crate::wad::{i16at, i32at};

pub struct Video {
    pub scr: Vec<u8>,
    pub playpal: Vec<u8>,
    /// number of the palette shown
    pub pal: usize,
    pub gamma: usize,
    shots: i32,
}
/// width, height, left offset, top offset
pub fn pdim(p: &[u8]) -> (i32, i32, i32, i32) {
    (i16at(p, 0), i16at(p, 2), i16at(p, 4), i16at(p, 6))
}
pub fn patch(scr: &mut [u8], p: &[u8], x: i32, y: i32, mirror: bool) {
    let (w, h, lo, to) = pdim(p);
    let (x, y) = (x - lo, y - to);
    if x < 0 || x + w > 320 || y < 0 || y + h > 200 {
        fatal("Bad V_DrawPatch");
    }
    for c in 0..w {
        let src = if mirror { w - 1 - c } else { c };
        let mut o = i32at(p, 8 + 4 * src as usize) as usize;
        while o < p.len() && p[o] != 255 {
            let (top, n) = (p[o] as i32, p[o + 1] as usize);
            for i in 0..n {
                let a = (y + top + i as i32) * 320 + x + c;
                if a >= 0 && (a as usize) < scr.len() && o + 3 + i < p.len() {
                    scr[a as usize] = p[o + 3 + i];
                }
            }
            o += n + 4;
        }
    }
}
impl Video {
    pub fn new(playpal: Vec<u8>) -> Video {
        Video { scr: vec![0; 64000], playpal, pal: 0, gamma: 0, shots: 0 }
    }
    /// the 768 bytes as the display shows them
    pub fn palette(&self, gamma: usize) -> Vec<u8> {
        self.playpal[self.pal * 768..][..768].iter().map(|&c| tb().gamma[gamma][c as usize] & 0xfc).collect()
    }
    pub fn rgb(&self, gamma: usize) -> Vec<u8> {
        let p = self.palette(gamma);
        self.scr.iter().flat_map(|&c| p[c as usize * 3..][..3].to_vec()).collect()
    }
    pub fn screenshot(&mut self) {
        loop {
            let n = format!("DOOM{:02}.ppm", self.shots);
            self.shots += 1;
            if std::path::Path::new(&n).exists() && self.shots < 1000 {
                continue;
            }
            let mut b = b"P6\n320 200\n255\n".to_vec();
            b.extend(self.rgb(self.gamma));
            let _ = std::fs::write(n, b);
            return;
        }
    }
}
impl Game {
    pub fn draw(&mut self, name: &str, x: i32, y: i32) {
        let n = self.wad.num(name);
        patch(&mut self.v.scr, self.wad.data(n), x, y, false);
    }
    pub fn pic_dim(&self, name: &str) -> (i32, i32, i32, i32) {
        pdim(self.wad.get(name))
    }
    /// the steps of a character (10 §0.3); None: moves on by 4 without drawing
    pub fn font(&self, c: u8) -> Option<String> {
        let c = c.to_ascii_uppercase();
        (33..=95).contains(&c).then(|| format!("STCFN{c:03}"))
    }
    pub fn font_height(&self) -> i32 {
        self.pic_dim("STCFN033").1
    }
    pub fn text_width(&self, s: &str) -> i32 {
        s.bytes().map(|c| self.font(c).map_or(4, |n| self.pic_dim(&n).0)).sum()
    }
    /// text in menus and the finale; a line break goes `step` pixels down
    pub fn write_text(&mut self, s: &[u8], x0: i32, y0: i32, step: i32) {
        let (mut x, mut y) = (x0, y0);
        for &c in s {
            if c == b'\n' {
                x = x0;
                y += step;
                continue;
            }
            match self.font(c) {
                None => x += 4,
                Some(n) => {
                    let w = self.pic_dim(&n).0;
                    if x + w > 320 {
                        break;
                    }
                    self.draw(&n, x, y);
                    x += w;
                }
            }
        }
    }
}
