//! The 320 x 200 picture and drawing of flat pictures (chapter 09 §1).
use crate::game::wad::{rd_i16, rd_i32};

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

#[derive(Clone)]
pub struct Screen {
    pub pixels: Vec<u8>,
}

impl Default for Screen {
    fn default() -> Self {
        Screen { pixels: vec![0; SCREENWIDTH * SCREENHEIGHT] }
    }
}

/// Header of a picture in the format of chapter 03 §4.1.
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

/// Offset of column `c` in the lump.
pub fn patch_column_ofs(p: &[u8], c: i32) -> usize {
    rd_i32(p, 8 + 4 * c as usize) as usize
}

impl Screen {
    /// Draws a picture at x, y with its offsets. Off-screen is a fatal error.
    pub fn draw_patch(&mut self, x: i32, y: i32, p: &[u8]) {
        self.draw_patch_ex(x, y, p, false, true);
    }
    pub fn draw_patch_flipped(&mut self, x: i32, y: i32, p: &[u8]) {
        self.draw_patch_ex(x, y, p, true, true);
    }
    /// Draws without the fatal error check, clipping instead.
    pub fn draw_patch_clipped(&mut self, x: i32, y: i32, p: &[u8]) {
        self.draw_patch_ex(x, y, p, false, false);
    }
    pub fn draw_patch_ex(&mut self, x: i32, y: i32, p: &[u8], flip: bool, strict: bool) {
        let h = patch_header(p);
        let x0 = x - h.leftoffset;
        let y0 = y - h.topoffset;
        if strict && (x0 < 0 || x0 + h.width > SCREENWIDTH as i32 || y0 < 0 || y0 + h.height > SCREENHEIGHT as i32) {
            crate::fatal(&format!("Bad V_DrawPatch (x={} y={} w={} h={})", x0, y0, h.width, h.height));
        }
        for col in 0..h.width {
            let sx = x0 + col;
            if sx < 0 || sx >= SCREENWIDTH as i32 {
                continue;
            }
            let src = if flip { h.width - 1 - col } else { col };
            let mut o = patch_column_ofs(p, src);
            loop {
                if o >= p.len() {
                    break;
                }
                let top = p[o];
                if top == 255 {
                    break;
                }
                let len = p[o + 1] as usize;
                for k in 0..len {
                    let sy = y0 + top as i32 + k as i32;
                    if sy >= 0 && sy < SCREENHEIGHT as i32 {
                        if let Some(&c) = p.get(o + 3 + k) {
                            self.pixels[sy as usize * SCREENWIDTH + sx as usize] = c;
                        }
                    }
                }
                o += len + 4;
            }
        }
    }

    /// Copies a rectangle from another screen (used to restore the status bar and border).
    pub fn copy_rect(&mut self, from: &Screen, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
            for xx in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
                let i = yy as usize * SCREENWIDTH + xx as usize;
                self.pixels[i] = from.pixels[i];
            }
        }
    }

    /// Fills the screen with a 64x64 flat, from the top left corner.
    pub fn tile_flat(&mut self, flat: &[u8], x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
            for xx in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
                let c = flat.get(((yy & 63) * 64 + (xx & 63)) as usize).copied().unwrap_or(0);
                self.pixels[yy as usize * SCREENWIDTH + xx as usize] = c;
            }
        }
    }
}
