//! The 320×200 screen and flat pictures (chapter 09 §1, chapter 10 §0.2). No SDL here.
use crate::wad::{fatal, rd_i16, rd_i32};

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

/// Screens: 0 is the visible picture; others are free for backgrounds (border, status bar, melt).
pub struct Video {
    pub screens: Vec<Vec<u8>>,
    /// palette in effect (index into PLAYPAL, 0..13)
    pub palette: usize,
    /// PLAYPAL: 14 × 768 bytes
    pub playpal: Vec<u8>,
    /// COLORMAP: 34 × 256 bytes
    pub colormap: Vec<u8>,
}

/// Header of a picture lump (ch03 §4.1).
#[derive(Clone, Copy, Debug)]
pub struct PatchHeader {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
}

pub fn patch_header(p: &[u8]) -> PatchHeader {
    PatchHeader { width: rd_i16(p, 0) as i32, height: rd_i16(p, 2) as i32, leftoffset: rd_i16(p, 4) as i32, topoffset: rd_i16(p, 6) as i32 }
}

/// Call `f(row, pixels)` for each strip of column `col` of a picture.
#[inline]
pub fn for_each_post(p: &[u8], col: i32, mut f: impl FnMut(i32, &[u8])) {
    let mut o = rd_i32(p, 8 + col as usize * 4) as usize;
    loop {
        let top = p[o];
        if top == 255 {
            break;
        }
        let len = p[o + 1] as usize;
        f(top as i32, &p[o + 3..o + 3 + len]);
        o += len + 4;
    }
}

impl Video {
    pub fn new(playpal: Vec<u8>, colormap: Vec<u8>) -> Video {
        Video { screens: vec![vec![0u8; SCREENWIDTH * SCREENHEIGHT]; 5], palette: 0, playpal, colormap }
    }

    /// Draw a picture at (x,y) with its offsets (ch09 §1.2). Off-screen is a fatal error.
    pub fn draw_patch(&mut self, scr: usize, x: i32, y: i32, p: &[u8]) {
        self.draw_patch_ex(scr, x, y, p, false)
    }
    pub fn draw_patch_flipped(&mut self, scr: usize, x: i32, y: i32, p: &[u8]) {
        self.draw_patch_ex(scr, x, y, p, true)
    }
    fn draw_patch_ex(&mut self, scr: usize, x: i32, y: i32, p: &[u8], flip: bool) {
        let h = patch_header(p);
        let x0 = x - h.leftoffset;
        let y0 = y - h.topoffset;
        if x0 < 0 || x0 + h.width > SCREENWIDTH as i32 || y0 < 0 || y0 + h.height > SCREENHEIGHT as i32 {
            fatal(&format!("Bad V_DrawPatch (x={x0}, y={y0}, w={}, h={})", h.width, h.height));
        }
        let s = &mut self.screens[scr];
        for c in 0..h.width {
            let src_col = if flip { h.width - 1 - c } else { c };
            let sx = (x0 + c) as usize;
            for_each_post(p, src_col, |top, px| {
                for (i, &v) in px.iter().enumerate() {
                    let yy = y0 + top + i as i32;
                    s[yy as usize * SCREENWIDTH + sx] = v;
                }
            });
        }
    }

    /// Copy a rectangle from one screen to another.
    pub fn copy_rect(&mut self, src: usize, dst: usize, x: usize, y: usize, w: usize, h: usize) {
        for r in y..y + h {
            let o = r * SCREENWIDTH + x;
            let (a, b) = if src < dst {
                let (l, r2) = self.screens.split_at_mut(dst);
                (&l[src], &mut r2[0])
            } else {
                let (l, r2) = self.screens.split_at_mut(src);
                (&r2[0], &mut l[dst])
            };
            b[o..o + w].copy_from_slice(&a[o..o + w]);
        }
    }

    /// RGB of screen 0 through the palette in effect and gamma curve `gamma`, low two bits cleared (ch09 §1.3).
    pub fn palette_rgb(&self, gamma: usize) -> [u8; 768] {
        let g = &crate::fixed::tables().gammatable[gamma];
        let mut out = [0u8; 768];
        let pal = &self.playpal[self.palette * 768..self.palette * 768 + 768];
        for i in 0..768 {
            out[i] = g[pal[i] as usize] & !3;
        }
        out
    }
}
