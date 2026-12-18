//! 320x200 paletted screens and picture drawing (03 §4.1, 09 §1).
pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

/// Screen buffers: 0 is the visible picture, 1-3 work buffers (wipe), 4 the status bar background.
pub struct Video { pub screens: [Vec<u8>; 5] }

impl Video {
    pub fn new() -> Video { Video { screens: std::array::from_fn(|_| vec![0u8; SCREENWIDTH * SCREENHEIGHT]) } }
}

/// Header of a picture lump.
pub struct PatchHeader { pub width: i32, pub height: i32, pub leftoffset: i32, pub topoffset: i32 }
pub fn patch_header(p: &[u8]) -> PatchHeader {
    use crate::wad::rd_i16;
    PatchHeader { width: rd_i16(p, 0) as i32, height: rd_i16(p, 2) as i32, leftoffset: rd_i16(p, 4) as i32, topoffset: rd_i16(p, 6) as i32 }
}

/// Draw a picture with its offsets at (x, y), clipped to the screen (pixels outside are skipped).
pub fn draw_patch(screen: &mut [u8], x: i32, y: i32, patch: &[u8]) { draw_patch_tr(screen, x, y, patch, None, false) }
pub fn draw_patch_flipped(screen: &mut [u8], x: i32, y: i32, patch: &[u8]) { draw_patch_tr(screen, x, y, patch, None, true) }

/// Draw a picture, optionally through a color translation, optionally mirrored.
pub fn draw_patch_tr(screen: &mut [u8], x: i32, y: i32, patch: &[u8], tr: Option<&[u8]>, flip: bool) {
    use crate::wad::rd_i32;
    if patch.len() < 8 { return; }
    let h = patch_header(patch);
    let x0 = x - h.leftoffset;
    let y0 = y - h.topoffset;
    for col in 0..h.width {
        let sx = x0 + col;
        if sx < 0 || sx >= SCREENWIDTH as i32 { continue; }
        let src_col = if flip { h.width - 1 - col } else { col };
        let co = 8 + src_col as usize * 4;
        if co + 4 > patch.len() { break; }
        let mut p = rd_i32(patch, co) as usize;
        while p < patch.len() && patch[p] != 0xff {
            let top = patch[p] as i32;
            let len = patch.get(p + 1).copied().unwrap_or(0) as usize;
            for i in 0..len {
                let sy = y0 + top + i as i32;
                if sy < 0 || sy >= SCREENHEIGHT as i32 { continue; }
                let Some(&c) = patch.get(p + 3 + i) else { break };
                let c = match tr { Some(t) => t[c as usize], None => c };
                screen[sy as usize * SCREENWIDTH + sx as usize] = c;
            }
            p += len + 4;
        }
    }
}

/// Copy a rectangle from one screen to another at the same place.
pub fn copy_rect(src: &[u8], dst: &mut [u8], x: usize, y: usize, w: usize, h: usize) {
    for r in y..(y + h).min(SCREENHEIGHT) {
        let a = r * SCREENWIDTH + x; let b = a + w.min(SCREENWIDTH - x);
        dst[a..b].copy_from_slice(&src[a..b]);
    }
}
