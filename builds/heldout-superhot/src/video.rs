//! Chapter 09 §2: the 2D layer. Screens are 320 wide arrays of palette indices.
use crate::wad::{i16at, i32at};
pub const W: usize = 320;
pub const H: usize = 200;
pub fn patch_w(p: &[u8]) -> i32 { i16at(p, 0) }
pub fn patch_h(p: &[u8]) -> i32 { i16at(p, 2) }
pub fn patch_left(p: &[u8]) -> i32 { i16at(p, 4) }
pub fn patch_top(p: &[u8]) -> i32 { i16at(p, 6) }
/// Calls `f(row, pixels)` for every post of a column.
pub fn posts(p: &[u8], col: i32, mut f: impl FnMut(usize, &[u8])) {
    let mut o = i32at(p, 8 + col as usize * 4) as usize;
    while o + 1 < p.len() && p[o] != 0xFF {
        let n = p[o + 1] as usize;
        if o + 3 + n > p.len() { return; }
        f(p[o] as usize, &p[o + 3..o + 3 + n]);
        o += n + 4;
    }
}
/// V_DrawPatch / V_DrawPatchFlipped. A patch not entirely on the screen is not drawn.
pub fn draw_patch(scr: &mut [u8], x: i32, y: i32, p: &[u8], flip: bool) {
    let (x, y, w, h) = (x - patch_left(p), y - patch_top(p), patch_w(p), patch_h(p));
    if x < 0 || x + w > W as i32 || y < 0 || (y + h) as usize > scr.len() / W { return; }
    for c in 0..w {
        posts(p, if flip { w - 1 - c } else { c }, |top, px| {
            let mut d = (y as usize + top) * W + (x + c) as usize;
            for &b in px { if d < scr.len() { scr[d] = b; } d += W; }
        });
    }
}
