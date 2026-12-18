//! Drawing of single columns and spans into the screen (chapter 09 §5.5, §6.2, §8.3, §12).
use super::data::ColSrc;
use crate::video::SCREENWIDTH;
use crate::wad::fatal;

/// Where the view lies on the screen.
#[derive(Clone, Copy)]
pub struct Geom {
    pub wx: i32,
    pub wy: i32,
    pub detailshift: i32,
    pub centery: i32,
    pub viewheight: i32,
}

/// Shadow pattern (§12.1): true = row below, false = row above.
const FUZZ: [bool; 50] = [
    true, false, true, false, true, true, false, true, true, false,
    true, true, true, false, true, true, true, false, false, false,
    false, true, false, false, true, true, true, true, false, true,
    false, true, true, false, false, true, true, false, false, false,
    false, true, true, true, true, false, true, true, false, true,
];

#[inline]
fn put(screen: &mut [u8], g: &Geom, x: i32, y: i32, c: u8) {
    let sy = g.wy + y;
    if g.detailshift == 0 {
        let sx = g.wx + x;
        if (0..320).contains(&sx) && (0..200).contains(&sy) {
            screen[sy as usize * SCREENWIDTH + sx as usize] = c;
        }
    } else {
        let sx = g.wx + 2 * x;
        if (0..200).contains(&sy) {
            for k in 0..2 {
                if (0..320).contains(&(sx + k)) { screen[sy as usize * SCREENWIDTH + (sx + k) as usize] = c; }
            }
        }
    }
}

fn range_check(x: i32, yl: i32, yh: i32) {
    if yl < 0 || yh >= 200 {
        fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
    }
}

/// R_DrawColumn: rows yl..=yh, texture row (texturemid + (y - centery) * iscale) >> 16, remainder by 128.
pub fn draw_column(screen: &mut [u8], g: &Geom, x: i32, yl: i32, yh: i32, texturemid: i32, iscale: i32, src: ColSrc, cmap: &[u8]) {
    if yh < yl { return; }
    range_check(x, yl, yh);
    let mut frac = texturemid.wrapping_add((yl - g.centery).wrapping_mul(iscale));
    for y in yl..=yh {
        let c = cmap[src.get(((frac >> 16) & 127) as isize) as usize];
        put(screen, g, x, y, c);
        frac = frac.wrapping_add(iscale);
    }
}

/// R_DrawTranslatedColumn: like draw_column, without the remainder by 128.
pub fn draw_translated_column(screen: &mut [u8], g: &Geom, x: i32, yl: i32, yh: i32, texturemid: i32, iscale: i32, src: ColSrc, cmap: &[u8], tr: &[u8]) {
    if yh < yl { return; }
    range_check(x, yl, yh);
    let mut frac = texturemid.wrapping_add((yl - g.centery).wrapping_mul(iscale));
    for y in yl..=yh {
        let c = cmap[tr[src.get((frac >> 16) as isize) as usize] as usize];
        put(screen, g, x, y, c);
        frac = frac.wrapping_add(iscale);
    }
}

/// R_DrawFuzzColumn (§12.1).
pub fn draw_fuzz_column(screen: &mut [u8], g: &Geom, x: i32, mut yl: i32, mut yh: i32, fuzzpos: &mut usize, cmap6: &[u8]) {
    if yl == 0 { yl = 1; }
    if yh == g.viewheight - 1 { yh = g.viewheight - 2; }
    if yh < yl { return; }
    range_check(x, yl, yh);
    let cols: &[i32] = if g.detailshift == 0 { &[0] } else { &[0, 1] };
    for y in yl..=yh {
        let sy = g.wy + y;
        let ny = if FUZZ[*fuzzpos] { sy + 1 } else { sy - 1 };
        for &k in cols {
            let sx = g.wx + (x << g.detailshift) + k;
            if !(0..320).contains(&sx) || !(0..200).contains(&sy) { continue; }
            let src = if (0..200).contains(&ny) { screen[ny as usize * SCREENWIDTH + sx as usize] } else { 0 };
            screen[sy as usize * SCREENWIDTH + sx as usize] = cmap6[src as usize];
        }
        *fuzzpos += 1;
        if *fuzzpos == 50 { *fuzzpos = 0; }
    }
}

/// R_DrawSpan with packed position and step (§6.2).
pub fn draw_span(screen: &mut [u8], g: &Geom, y: i32, x1: i32, x2: i32, xfrac: i32, yfrac: i32, xstep: i32, ystep: i32, flat: &[u8], cmap: &[u8]) {
    let pack = |a: i32, b: i32| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
    let mut pos = pack(xfrac, yfrac);
    let step = pack(xstep, ystep);
    for x in x1..=x2 {
        let spot = (((pos >> 4) & 0x0fc0) | (pos >> 26)) as usize;
        let c = cmap[*flat.get(spot).unwrap_or(&0) as usize];
        put(screen, g, x, y, c);
        pos = pos.wrapping_add(step);
    }
}
