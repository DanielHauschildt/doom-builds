//! The 320x200 screen of color numbers and drawing of flat pictures (chapter 09 §1, chapter 10 §0).
use crate::wad::{rd16, rd32, Wad};

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

pub struct Screen { pub pixels: Vec<u8> }

impl Default for Screen { fn default() -> Self { Screen { pixels: vec![0; SCREENWIDTH * SCREENHEIGHT] } } }

/// Header of a picture lump (chapter 03 §4.1).
pub fn patch_size(p: &[u8]) -> (i32, i32, i32, i32) {
    (rd16(p, 0) as i32, rd16(p, 2) as i32, rd16(p, 4) as i32, rd16(p, 6) as i32)
}

impl Screen {
    /// Draws a picture at x, y (offsets applied); fatal if it doesn't fit.
    pub fn draw_patch(&mut self, x: i32, y: i32, p: &[u8]) { self.draw_patch_ex(x, y, p, false, None) }
    pub fn draw_patch_flipped(&mut self, x: i32, y: i32, p: &[u8]) { self.draw_patch_ex(x, y, p, true, None) }
    /// With a translation table for each pixel (used by e.g. player colors or menus).
    pub fn draw_patch_ex(&mut self, x: i32, y: i32, p: &[u8], flip: bool, trans: Option<&[u8]>) {
        let (w, h, lo, to) = patch_size(p);
        let x0 = x - lo;
        let y0 = y - to;
        if x0 < 0 || y0 < 0 || x0 + w > SCREENWIDTH as i32 || y0 + h > SCREENHEIGHT as i32 {
            crate::fatal(&format!("Bad V_DrawPatch (x={} y={} w={} h={})", x0, y0, w, h));
        }
        for col in 0..w {
            let src = if flip { w - 1 - col } else { col };
            let mut ofs = rd32(p, 8 + 4 * src as usize) as usize;
            loop {
                let Some(&top) = p.get(ofs) else { break };
                if top == 0xff { break; }
                let len = p[ofs + 1] as usize;
                for i in 0..len {
                    let yy = y0 + top as i32 + i as i32;
                    if yy >= SCREENHEIGHT as i32 { break; }
                    let mut c = p[ofs + 3 + i];
                    if let Some(t) = trans { c = t[c as usize]; }
                    self.pixels[yy as usize * SCREENWIDTH + (x0 + col) as usize] = c;
                }
                ofs += len + 4;
            }
        }
    }
    pub fn draw_patch_name(&mut self, wad: &Wad, x: i32, y: i32, name: &str) {
        let l = wad.get(name);
        self.draw_patch(x, y, wad.data(l));
    }
    /// Copies a rectangle from another buffer of the same size.
    pub fn copy_rect(&mut self, src: &[u8], x: usize, y: usize, w: usize, h: usize) {
        for r in y..(y + h).min(SCREENHEIGHT) {
            let a = r * SCREENWIDTH + x;
            let b = a + w.min(SCREENWIDTH - x);
            self.pixels[a..b].copy_from_slice(&src[a..b]);
        }
    }
    pub fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, c: u8) {
        for r in y..(y + h).min(SCREENHEIGHT) {
            for cc in x..(x + w).min(SCREENWIDTH) { self.pixels[r * SCREENWIDTH + cc] = c; }
        }
    }
}
