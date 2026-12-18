//! Flat pictures on the screen (09 §1.2).
use crate::game::*;
use crate::render::{SCREENHEIGHT, SCREENWIDTH};

pub struct PatchInfo { pub width: i32, pub height: i32, pub left: i32, pub top: i32 }

impl Game {
    pub fn patch_lump(&self, name: &str) -> Option<usize> { self.wad.check_num(name) }

    pub fn patch_info(&self, lump: usize) -> PatchInfo {
        let p = self.wad.lump(lump);
        if p.len() < 8 { return PatchInfo { width: 0, height: 0, left: 0, top: 0 }; }
        PatchInfo {
            width: i16::from_le_bytes([p[0], p[1]]) as i32,
            height: i16::from_le_bytes([p[2], p[3]]) as i32,
            left: i16::from_le_bytes([p[4], p[5]]) as i32,
            top: i16::from_le_bytes([p[6], p[7]]) as i32,
        }
    }

    pub fn patch_info_name(&self, name: &str) -> PatchInfo {
        match self.patch_lump(name) { Some(l) => self.patch_info(l), None => fatal(&format!("W_GetNumForName: {} not found!", name)) }
    }

    /// Draws a patch onto a 320x200 buffer.
    pub fn draw_patch_buf(buf: &mut [u8], p: &[u8], x: i32, y: i32, flip: bool) {
        if p.len() < 8 { return; }
        let w = i16::from_le_bytes([p[0], p[1]]) as i32;
        let h = i16::from_le_bytes([p[2], p[3]]) as i32;
        let x = x - i16::from_le_bytes([p[4], p[5]]) as i32;
        let y = y - i16::from_le_bytes([p[6], p[7]]) as i32;
        if x < 0 || x + w > SCREENWIDTH as i32 || y < 0 || y + h > SCREENHEIGHT as i32 {
            fatal(&format!("Bad V_DrawPatch (x={} y={} w={} h={})", x, y, w, h));
        }
        for c in 0..w {
            let sc = if flip { w - 1 - c } else { c };
            let co = 8 + 4 * sc as usize;
            if co + 4 > p.len() { break; }
            let mut ofs = u32::from_le_bytes([p[co], p[co + 1], p[co + 2], p[co + 3]]) as usize;
            let mut guard = 0;
            while ofs < p.len() && p[ofs] != 0xff && guard < 256 {
                let top = p[ofs] as i32;
                let len = *p.get(ofs + 1).unwrap_or(&0) as usize;
                for k in 0..len {
                    let yy = y + top + k as i32;
                    if yy >= 0 && (yy as usize) < SCREENHEIGHT {
                        if let Some(&v) = p.get(ofs + 3 + k) { buf[yy as usize * SCREENWIDTH + (x + c) as usize] = v; }
                    }
                }
                ofs += len + 4;
                guard += 1;
            }
        }
    }

    pub fn draw_patch(&mut self, x: i32, y: i32, name: &str) {
        let l = match self.patch_lump(name) { Some(l) => l, None => fatal(&format!("W_GetNumForName: {} not found!", name)) };
        let p = self.wad.lump(l).to_vec();
        Game::draw_patch_buf(&mut self.r.screen, &p, x, y, false);
    }

    pub fn draw_patch_lump(&mut self, x: i32, y: i32, lump: usize, flip: bool) {
        let p = self.wad.lump(lump).to_vec();
        Game::draw_patch_buf(&mut self.r.screen, &p, x, y, flip);
    }

    /// Fills the screen with a flat in 64x64 tiles.
    pub fn tile_flat(buf: &mut [u8], flat: &[u8], rows: usize) {
        for y in 0..rows {
            for x in 0..SCREENWIDTH {
                buf[y * SCREENWIDTH + x] = *flat.get((y & 63) * 64 + (x & 63)).unwrap_or(&0);
            }
        }
    }

    pub fn copy_rect(src: &[u8], dst: &mut [u8], x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
            for xx in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
                let o = yy as usize * SCREENWIDTH + xx as usize;
                dst[o] = src[o];
            }
        }
    }
}
