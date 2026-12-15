// 2D patch drawing (spec ch. 09 §2)
#![allow(dead_code)]

#[inline]
fn rd16(d: &[u8], o: usize) -> i32 { if o + 1 < d.len() { i16::from_le_bytes([d[o], d[o + 1]]) as i32 } else { 0 } }
#[inline]
fn rd32(d: &[u8], o: usize) -> usize { if o + 3 < d.len() { u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize } else { 0 } }

pub fn patch_w(p: &[u8]) -> i32 { rd16(p, 0) }
pub fn patch_h(p: &[u8]) -> i32 { rd16(p, 2) }
pub fn patch_left(p: &[u8]) -> i32 { rd16(p, 4) }
pub fn patch_top(p: &[u8]) -> i32 { rd16(p, 6) }

/// V_DrawPatch into a buffer of width 320 and the given height.
pub fn draw_patch_h(scr: &mut [u8], height: i32, x: i32, y: i32, p: &[u8], flipped: bool) {
    if p.len() < 8 { return; }
    let w = patch_w(p);
    let h = patch_h(p);
    let y = y - patch_top(p);
    let x = x - patch_left(p);
    if x < 0 || x + w > 320 || y < 0 || y + h > height {
        if flipped { crate::fatal("Bad V_DrawPatch in V_DrawPatchFlipped"); }
        return;
    }
    for col in 0..w {
        let sc = if flipped { w - 1 - col } else { col };
        let mut ofs = rd32(p, 8 + 4 * sc as usize);
        while ofs < p.len() && p[ofs] != 0xFF {
            let topdelta = p[ofs] as i32;
            let length = p.get(ofs + 1).copied().unwrap_or(0) as i32;
            for k in 0..length {
                let yy = y + topdelta + k;
                if yy >= height { break; }
                let b = p.get(ofs + 3 + k as usize).copied().unwrap_or(0);
                scr[(yy * 320 + x + col) as usize] = b;
            }
            ofs += length as usize + 4;
        }
    }
}

pub fn draw_patch(scr: &mut [u8], x: i32, y: i32, p: &[u8]) {
    let h = (scr.len() / 320) as i32;
    draw_patch_h(scr, h, x, y, p, false);
}

pub fn draw_patch_flipped(scr: &mut [u8], x: i32, y: i32, p: &[u8]) {
    let h = (scr.len() / 320) as i32;
    draw_patch_h(scr, h, x, y, p, true);
}

/// V_CopyRect between two 320-wide buffers.
pub fn copy_rect(src: &[u8], sx: i32, sy: i32, w: i32, h: i32, dst: &mut [u8], dx: i32, dy: i32) {
    if w <= 0 || h <= 0 { return; }
    for r in 0..h {
        let so = ((sy + r) * 320 + sx) as usize;
        let d = ((dy + r) * 320 + dx) as usize;
        if so + w as usize > src.len() || d + w as usize > dst.len() { return; }
        dst[d..d + w as usize].copy_from_slice(&src[so..so + w as usize]);
    }
}
