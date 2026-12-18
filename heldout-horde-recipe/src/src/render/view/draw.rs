//! Column and span drawers (ch09 §5.5, §6.2, §8.3, §12), high and low detail.
use super::res::Res;
use crate::render::video::{Screen, SCREENHEIGHT, SCREENWIDTH};

#[derive(Clone, Copy)]
pub(super) struct Geo {
    pub wx: i32,
    pub wy: i32,
    pub low: bool,
    pub centery: i32,
    /// view height
    pub h: i32,
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Normal(usize),
    /// light table, player color table 0..=2
    Trans(usize, usize),
    Fuzz,
}

const FUZZ: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, //
    1, 1, 1, -1, 1, 1, 1, -1, -1, -1, //
    -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, //
    -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, //
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

#[inline]
fn src_at(src: &[u8], i: isize) -> u8 {
    if i >= 0 {
        src.get(i as usize).copied().unwrap_or(0)
    } else {
        0
    }
}

#[inline]
fn check(x: i32, yl: i32, yh: i32) {
    if x as u32 >= SCREENWIDTH as u32 || yl < 0 || yh >= SCREENHEIGHT as i32 {
        panic!("FATAL: R_DrawColumn: {} to {} at {}", yl, yh, x);
    }
}

/// Draws rows yl..=yh of view column x. Source pixel for row y is ⌊(mid + (y − m)·iscale) ÷ 65536⌋ (& 127 if `mask`).
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_column(
    scr: &mut Screen,
    geo: Geo,
    x: i32,
    yl: i32,
    yh: i32,
    cmap: &[u8],
    src: &[u8],
    base: isize,
    texturemid: i32,
    iscale: i32,
    mask: bool,
    trans: Option<&[u8; 256]>,
) {
    if yh < yl {
        return;
    }
    check(x, yl, yh);
    let sx = (geo.wx + (x << geo.low as i32)) as usize;
    let mut frac = texturemid.wrapping_add((yl - geo.centery).wrapping_mul(iscale));
    let px = &mut scr.pixels;
    for y in yl..=yh {
        let mut i = (frac >> 16) as isize;
        if mask {
            i &= 127;
        }
        let mut c = src_at(src, base + i);
        if let Some(t) = trans {
            c = t[c as usize];
        }
        let c = cmap[c as usize];
        let o = (geo.wy + y) as usize * SCREENWIDTH + sx;
        if o < px.len() {
            px[o] = c;
            if geo.low && o + 1 < px.len() {
                px[o + 1] = c;
            }
        }
        frac = frac.wrapping_add(iscale);
    }
}

/// Shadow column (§12.1).
pub(super) fn draw_fuzz(scr: &mut Screen, geo: Geo, x: i32, mut yl: i32, mut yh: i32, cmap6: &[u8], fuzzpos: &mut usize) {
    if yl == 0 {
        yl = 1;
    }
    if yh == geo.h - 1 {
        yh = geo.h - 2;
    }
    if yh < yl {
        return;
    }
    check(x, yl, yh);
    let sx = (geo.wx + (x << geo.low as i32)) as usize;
    let px = &mut scr.pixels;
    let n = if geo.low { 2 } else { 1 };
    for y in yl..=yh {
        let off = FUZZ[*fuzzpos] as isize * SCREENWIDTH as isize;
        for k in 0..n {
            let o = (geo.wy + y) as usize * SCREENWIDTH + sx + k;
            let so = o as isize + off;
            if o < px.len() && so >= 0 && (so as usize) < px.len() {
                px[o] = cmap6[px[so as usize] as usize];
            }
        }
        *fuzzpos += 1;
        if *fuzzpos == FUZZ.len() {
            *fuzzpos = 0;
        }
    }
}

/// Draws the strips of a column that starts (with its first strip head) at `p` in `buf` (§8.3).
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_masked_column(
    scr: &mut Screen,
    geo: Geo,
    res: &Res,
    fuzzpos: &mut usize,
    kind: Kind,
    x: i32,
    buf: &[u8],
    mut p: usize,
    limit: Option<usize>,
    sprtopscreen: i32,
    spryscale: i32,
    basetexturemid: i32,
    iscale: i32,
    cliptop: i32,
    clipbot: i32,
) {
    let mut guard = 0;
    loop {
        if let Some(l) = limit {
            if p >= l {
                break;
            }
        }
        if p >= buf.len() {
            break;
        }
        let top = buf[p];
        if top == 0xff {
            break;
        }
        let len = buf.get(p + 1).copied().unwrap_or(0) as i32;
        let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(top as i32));
        let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(len));
        let mut yl = topscreen.wrapping_add(65535) >> 16;
        let mut yh = bottomscreen.wrapping_sub(1) >> 16;
        if yh >= clipbot {
            yh = clipbot - 1;
        }
        if yl <= cliptop {
            yl = cliptop + 1;
        }
        if yl <= yh {
            let mid = basetexturemid.wrapping_sub((top as i32) << 16);
            let base = (p + 3) as isize;
            match kind {
                Kind::Normal(c) => {
                    let cm = &res.colormaps[c * 256..c * 256 + 256];
                    draw_column(scr, geo, x, yl, yh, cm, buf, base, mid, iscale, true, None);
                }
                Kind::Trans(c, t) => {
                    let cm = &res.colormaps[c * 256..c * 256 + 256];
                    draw_column(scr, geo, x, yl, yh, cm, buf, base, mid, iscale, false, Some(&res.trans[t]));
                }
                Kind::Fuzz => {
                    let cm = &res.colormaps[6 * 256..7 * 256];
                    draw_fuzz(scr, geo, x, yl, yh, cm, fuzzpos);
                }
            }
        }
        p += len as usize + 4;
        guard += 1;
        if guard > 4096 {
            break;
        }
    }
}

/// One run of a floor or ceiling (§6.2), with the packed 32-bit position.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_span(
    scr: &mut Screen,
    geo: Geo,
    y: i32,
    x1: i32,
    x2: i32,
    flat: &[u8],
    cmap: &[u8],
    xfrac: i32,
    yfrac: i32,
    xstep: i32,
    ystep: i32,
) {
    if x2 < x1 {
        return;
    }
    let pack = |a: i32, b: i32| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
    let mut pos = pack(xfrac, yfrac);
    let step = pack(xstep, ystep);
    let row = (geo.wy + y) as usize * SCREENWIDTH;
    let px = &mut scr.pixels;
    let full = flat.len() >= 4096;
    for x in x1..=x2 {
        let spot = (((pos >> 10) & 63) * 64 + (pos >> 26)) as usize;
        let c = if full { flat[spot] } else { flat.get(spot).copied().unwrap_or(0) };
        let c = cmap[c as usize];
        let o = row + (geo.wx + (x << geo.low as i32)) as usize;
        if o < px.len() {
            px[o] = c;
            if geo.low && o + 1 < px.len() {
                px[o + 1] = c;
            }
        }
        pos = pos.wrapping_add(step);
    }
}
