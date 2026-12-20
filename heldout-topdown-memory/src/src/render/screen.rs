//! The screen of 640 x 400 color numbers, and the graphics of the WAD (palette, light tables,
//! pictures, flats). Things of the 320 x 200 screen are drawn with each pixel as 2 x 2.

use crate::wad::{Patch, Wad};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const SCREENW: usize = 640;
pub const SCREENH: usize = 400;
/// rows of the level area (0..LEVELH)
pub const LEVELH: usize = 336;

pub struct Screen {
    pub pixels: Vec<u8>,
}

impl Default for Screen {
    fn default() -> Self {
        Screen { pixels: vec![0; SCREENW * SCREENH] }
    }
}

impl Screen {
    pub fn clear(&mut self, c: u8) {
        self.pixels.fill(c);
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && (x as usize) < SCREENW && (y as usize) < SCREENH {
            self.pixels[y as usize * SCREENW + x as usize] = c;
        }
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x >= 0 && y >= 0 && (x as usize) < SCREENW && (y as usize) < SCREENH {
            self.pixels[y as usize * SCREENW + x as usize]
        } else {
            0
        }
    }
    /// A pixel of the 320 x 200 screen (2 x 2 pixels here).
    #[inline]
    pub fn put_lo(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < 320 && y < 200 {
            let o = (2 * y as usize) * SCREENW + 2 * x as usize;
            self.pixels[o] = c;
            self.pixels[o + 1] = c;
            self.pixels[o + SCREENW] = c;
            self.pixels[o + SCREENW + 1] = c;
        }
    }
    pub fn fill_rect_lo(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put_lo(xx, yy, c);
            }
        }
    }
    /// Draws a picture at (x, y) of the 320 x 200 screen, with its offsets.
    pub fn draw_patch_lo(&mut self, x: i32, y: i32, p: &Patch) {
        self.draw_patch_lo_map(x, y, p, None);
    }
    /// The same, with every color looked up in a table (e.g. a translation or light table).
    pub fn draw_patch_lo_map(&mut self, x: i32, y: i32, p: &Patch, map: Option<&[u8]>) {
        let x0 = x - p.leftoffset;
        let y0 = y - p.topoffset;
        for (cx, col) in p.columns.iter().enumerate() {
            for (top, px) in col {
                for (i, &c) in px.iter().enumerate() {
                    let c = match map {
                        Some(m) => m[c as usize],
                        None => c,
                    };
                    self.put_lo(x0 + cx as i32, y0 + top + i as i32, c);
                }
            }
        }
    }
    /// Fills an area of the 320 x 200 screen with a 64 x 64 flat, tiled.
    pub fn tile_flat_lo(&mut self, x: i32, y: i32, w: i32, h: i32, flat: &[u8]) {
        if flat.len() < 4096 {
            return;
        }
        for yy in y..y + h {
            for xx in x..x + w {
                self.put_lo(xx, yy, flat[((yy & 63) * 64 + (xx & 63)) as usize]);
            }
        }
    }
    /// Copies a full 320 x 200 raw picture (like a title page in raw format) doubled.
    pub fn blit_raw_lo(&mut self, raw: &[u8]) {
        for y in 0..200 {
            for x in 0..320 {
                if let Some(&c) = raw.get(y * 320 + x) {
                    self.put_lo(x as i32, y as i32, c);
                }
            }
        }
    }
}

/// Graphics of the WAD.
pub struct Gfx {
    pub wad: Rc<Wad>,
    /// 14 palettes of 768 bytes
    pub playpal: Vec<u8>,
    /// 34 light tables of 256 bytes (0..31 light, 32 invulnerability, 33 black)
    pub colormaps: Vec<u8>,
    patches: RefCell<HashMap<String, Option<Rc<Patch>>>>,
    /// flats by their number (as in the game's TextureNames), 4096 bytes each
    pub flats: Vec<Vec<u8>>,
}

impl Gfx {
    pub fn new(wad: Rc<Wad>, flat_lumps: &[usize]) -> Gfx {
        let playpal = wad.get("PLAYPAL").map(|d| d.to_vec()).unwrap_or_else(|| vec![0; 768 * 14]);
        let colormaps = wad.get("COLORMAP").map(|d| d.to_vec()).unwrap_or_else(|| vec![0; 256 * 34]);
        let flats = flat_lumps
            .iter()
            .map(|&i| {
                let mut v = wad.lumps[i].data.clone();
                v.resize(4096, 0);
                v
            })
            .collect();
        Gfx { wad, playpal, colormaps, patches: RefCell::new(HashMap::new()), flats }
    }
    /// A picture by its lump name, cached.
    pub fn patch(&self, name: &str) -> Option<Rc<Patch>> {
        let key = name.to_ascii_uppercase();
        if let Some(p) = self.patches.borrow().get(&key) {
            return p.clone();
        }
        let p = self.wad.get(&key).map(|d| Rc::new(Patch::parse(d)));
        self.patches.borrow_mut().insert(key, p.clone());
        p
    }
    /// Light table `n` (0..33).
    #[inline]
    pub fn colormap(&self, n: usize) -> &[u8] {
        let n = n.min(33);
        &self.colormaps[n * 256..n * 256 + 256]
    }
    /// The RGB of a color of palette 0.
    pub fn rgb(&self, c: u8) -> (u8, u8, u8) {
        let o = c as usize * 3;
        (self.playpal[o], self.playpal[o + 1], self.playpal[o + 2])
    }
    /// The color of palette 0 nearest to an RGB value.
    pub fn nearest(&self, r: i32, g: i32, b: i32) -> u8 {
        let mut best = 0;
        let mut bd = i32::MAX;
        for i in 0..256 {
            let (pr, pg, pb) = self.rgb(i as u8);
            let d = (pr as i32 - r).pow(2) + (pg as i32 - g).pow(2) + (pb as i32 - b).pow(2);
            if d < bd {
                bd = d;
                best = i;
            }
        }
        best as u8
    }
}
