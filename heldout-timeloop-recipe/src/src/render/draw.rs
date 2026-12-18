//! Drawing single columns and rows into the screen (§5.5, §6.2, §8.3, §12).
use super::data::ColSrc;
use super::*;

/// The 50 steps of the shadow pattern (§12.1): +1 = row below, -1 = row above.
const FUZZ: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, //
    1, 1, 1, -1, 1, 1, 1, -1, -1, -1, //
    -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, //
    -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, //
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

pub(crate) enum ColMode<'a> {
    /// row taken with remainder by 128
    Normal,
    /// player colors: no remainder by 128
    Translated(&'a [u8; 256]),
}

#[inline]
fn put(fb: &mut [u8], vs: &ViewSize, x: i32, y: i32, c: u8) {
    let sy = vs.viewwindowy + y;
    if !(0..SCREENHEIGHT).contains(&sy) {
        return;
    }
    let row = (sy * SCREENWIDTH) as usize;
    if vs.detailshift == 0 {
        let sx = vs.viewwindowx + x;
        if (0..SCREENWIDTH).contains(&sx) {
            fb[row + sx as usize] = c;
        }
    } else {
        let sx = vs.viewwindowx + 2 * x;
        if (0..SCREENWIDTH - 1).contains(&sx) {
            fb[row + sx as usize] = c;
            fb[row + sx as usize + 1] = c;
        }
    }
}

fn range_check(x: i32, yl: i32, yh: i32, vs: &ViewSize, what: &str) {
    if x < 0 || x >= vs.viewwidth || yl < 0 || yh >= SCREENHEIGHT {
        crate::fatal(&format!("{}: {} to {} at {}", what, yl, yh, x));
    }
}

/// R_DrawColumn / R_DrawTranslatedColumn.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_column(
    fb: &mut [u8],
    vs: &ViewSize,
    x: i32,
    yl: i32,
    yh: i32,
    src: ColSrc,
    cmap: &[u8],
    texturemid: i32,
    iscale: i32,
    mode: &ColMode,
) {
    if yh < yl {
        return;
    }
    let name = match mode {
        ColMode::Normal => "R_DrawColumn",
        ColMode::Translated(_) => "R_DrawTranslatedColumn",
    };
    range_check(x, yl, yh, vs, name);
    let mut frac = texturemid.wrapping_add((yl - vs.centery).wrapping_mul(iscale));
    for y in yl..=yh {
        let c = match mode {
            ColMode::Normal => cmap[src.get((frac >> 16) & 127) as usize],
            ColMode::Translated(t) => cmap[t[src.get(frac >> 16) as usize] as usize],
        };
        put(fb, vs, x, y, c);
        frac = frac.wrapping_add(iscale);
    }
}

/// R_DrawFuzzColumn (and its low-detail form, §12.1).
pub(crate) fn draw_fuzz_column(fb: &mut [u8], vs: &ViewSize, fuzzpos: &mut usize, x: i32, yl: i32, yh: i32, colormaps: &[u8]) {
    let mut yl = yl;
    let mut yh = yh;
    if yl == 0 {
        yl = 1;
    }
    if yh == vs.viewheight - 1 {
        yh = vs.viewheight - 2;
    }
    if yh < yl {
        return;
    }
    range_check(x, yl, yh, vs, "R_DrawFuzzColumn");
    let ncols = if vs.detailshift == 0 { 1 } else { 2 };
    for y in yl..=yh {
        let sy = vs.viewwindowy + y;
        let ny = sy + FUZZ[*fuzzpos];
        for k in 0..ncols {
            let sx = vs.viewwindowx + (x << vs.detailshift) + k;
            if !(0..SCREENWIDTH).contains(&sx) || !(0..SCREENHEIGHT).contains(&sy) || !(0..SCREENHEIGHT).contains(&ny) {
                continue;
            }
            let src = fb[(ny * SCREENWIDTH + sx) as usize];
            fb[(sy * SCREENWIDTH + sx) as usize] = colormaps[6 * 256 + src as usize];
        }
        *fuzzpos += 1;
        if *fuzzpos == FUZZ.len() {
            *fuzzpos = 0;
        }
    }
}

/// R_DrawSpan: one run of a floor or ceiling (§6.2).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_span(
    fb: &mut [u8],
    vs: &ViewSize,
    y: i32,
    x1: i32,
    x2: i32,
    flat: &[u8; 4096],
    cmap: &[u8],
    xfrac: i32,
    yfrac: i32,
    xstep: i32,
    ystep: i32,
) {
    let mut position: u32 = ((xfrac.wrapping_shl(10) as u32) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0xffff);
    let step: u32 = ((xstep.wrapping_shl(10) as u32) & 0xffff_0000) | (((ystep >> 6) as u32) & 0xffff);
    for x in x1..=x2 {
        let ytemp = (position >> 4) & 0x0fc0;
        let xtemp = position >> 26;
        let spot = (xtemp | ytemp) as usize;
        put(fb, vs, x, y, cmap[flat[spot] as usize]);
        position = position.wrapping_add(step);
    }
}
