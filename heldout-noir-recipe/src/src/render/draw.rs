// Drawing of single columns, strips and floor runs (chapter 09 §5.5, §6.2, §8.3, §12).
use super::*;

/// The shadow pattern (§12.1): true = the row below, false = the row above.
const FUZZ: [bool; 50] = [
    true, false, true, false, true, true, false, true, true, false, //
    true, true, true, false, true, true, true, false, false, false, //
    false, true, false, false, true, true, true, true, false, true, //
    false, true, true, false, false, true, true, false, false, false, //
    false, true, true, true, true, false, true, true, false, true,
];

/// How a column's pixels are colored. Light tables are numbers 0..33 of COLORMAP.
#[derive(Clone, Copy)]
pub enum ColMode {
    /// light table, remainder by 128 of the pixel number
    Normal(u8),
    /// player colors 1..3 and light table, no remainder by 128
    Translated(u8, u8),
    /// shadow
    Fuzz,
}

/// The view geometry the drawers need.
#[derive(Clone, Copy)]
pub struct Geo {
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub detailshift: i32,
    pub centery: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
}

/// Everything a column drawer reads besides the column itself.
pub struct Dc<'a> {
    pub geo: Geo,
    pub colormaps: &'a [u8],
    pub translation: &'a [u8],
}

/// Draws rows yl..=yh of view column x. `src[start + n]` is pixel n of the column (n may be negative or
/// beyond the data; missing bytes read as 0). Row y shows pixel (texturemid + (y - m) * iscale) >> 16.
#[allow(clippy::too_many_arguments)]
pub fn draw_column(
    dc: &Dc, fuzzpos: &mut usize, screen: &mut [u8], x: i32, yl: i32, yh: i32, src: &[u8], start: isize, mode: ColMode,
    texturemid: i32, iscale: i32,
) {
    if let ColMode::Fuzz = mode {
        draw_fuzz_column(dc, fuzzpos, screen, x, yl, yh);
        return;
    }
    let count = yh - yl;
    if count < 0 {
        return;
    }
    if (x as u32) >= SCREENWIDTH as u32 || yl < 0 || yh >= SCREENHEIGHT {
        crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
    }
    let g = &dc.geo;
    let d = g.detailshift;
    let sx = (g.viewwindowx + (x << d)) as usize;
    let mut frac = texturemid.wrapping_add((yl - g.centery).wrapping_mul(iscale));
    let (cm, tr, mask) = match mode {
        ColMode::Normal(c) => (&dc.colormaps[c as usize * 256..c as usize * 256 + 256], None, true),
        ColMode::Translated(t, c) => (
            &dc.colormaps[c as usize * 256..c as usize * 256 + 256],
            Some(&dc.translation[(t as usize - 1) * 256..(t as usize) * 256]),
            false,
        ),
        ColMode::Fuzz => unreachable!(),
    };
    for y in yl..=yh {
        let sy = g.viewwindowy + y;
        let n = frac >> FRACBITS;
        frac = frac.wrapping_add(iscale);
        let i = if mask { start + (n & 127) as isize } else { start + n as isize };
        let mut p = if i >= 0 { src.get(i as usize).copied().unwrap_or(0) } else { 0 };
        if let Some(tr) = tr {
            p = tr[p as usize];
        }
        let c = cm[p as usize];
        if sy >= SCREENHEIGHT {
            continue;
        }
        let o = sy as usize * SCREENWIDTH as usize + sx;
        screen[o] = c;
        if d == 1 && sx + 1 < SCREENWIDTH as usize {
            screen[o + 1] = c;
        }
    }
}

/// Shadow (§12.1): each pixel takes the color of the row below or above, through light table 6.
fn draw_fuzz_column(dc: &Dc, fuzzpos: &mut usize, screen: &mut [u8], x: i32, mut yl: i32, mut yh: i32) {
    let g = &dc.geo;
    if yl == 0 {
        yl = 1;
    }
    if yh == g.viewheight - 1 {
        yh = g.viewheight - 2;
    }
    if yh - yl < 0 {
        return;
    }
    if (x as u32) >= SCREENWIDTH as u32 || yl < 0 || yh >= SCREENHEIGHT {
        crate::fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, x));
    }
    let d = g.detailshift;
    let sx = (g.viewwindowx + (x << d)) as usize;
    let cm6 = &dc.colormaps[6 * 256..7 * 256];
    let n = screen.len() as isize;
    for y in yl..=yh {
        let sy = g.viewwindowy + y;
        let off: isize = if FUZZ[*fuzzpos] { SCREENWIDTH as isize } else { -(SCREENWIDTH as isize) };
        *fuzzpos += 1;
        if *fuzzpos == FUZZ.len() {
            *fuzzpos = 0;
        }
        if sy >= SCREENHEIGHT {
            continue;
        }
        for k in 0..=(d as usize) {
            let o = sy as isize * SCREENWIDTH as isize + (sx + k) as isize;
            let s = o + off;
            let c = if s >= 0 && s < n { screen[s as usize] } else { 0 };
            screen[o as usize] = cm6[c as usize];
        }
    }
}

/// Draws a column made of strips (§8.3) between the limits cliptop and clipbot (both excluded).
/// `head` is the offset of the first strip head in `src`; strip heads are not read at or beyond `limit`.
#[allow(clippy::too_many_arguments)]
pub fn draw_masked_column(
    dc: &Dc, fuzzpos: &mut usize, screen: &mut [u8], x: i32, src: &[u8], mut head: usize, limit: usize, mode: ColMode,
    sprtopscreen: i32, spryscale: i32, texturemid: i32, iscale: i32, cliptop: i32, clipbot: i32,
) {
    loop {
        if head >= limit || head >= src.len() {
            break;
        }
        let topdelta = src[head];
        if topdelta == 0xff {
            break;
        }
        let length = src.get(head + 1).copied().unwrap_or(0) as i32;
        let topdelta = topdelta as i32;
        let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta));
        let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
        let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
        let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
        if yh >= clipbot {
            yh = clipbot - 1;
        }
        if yl <= cliptop {
            yl = cliptop + 1;
        }
        if yl <= yh {
            draw_column(
                dc, fuzzpos, screen, x, yl, yh, src, (head + 3) as isize, mode, texturemid.wrapping_sub(topdelta << FRACBITS),
                iscale,
            );
        }
        head += length as usize + 4;
    }
}

/// One run of a floor or ceiling (§6.2) in view row y, columns x1..=x2, with light table `cm` (256 bytes).
#[allow(clippy::too_many_arguments)]
pub fn draw_span(
    g: &Geo, screen: &mut [u8], y: i32, x1: i32, x2: i32, flat: &[u8], cm: &[u8], xfrac: i32, yfrac: i32, xstep: i32,
    ystep: i32,
) {
    if x2 < x1 || x1 < 0 || x2 >= g.viewwidth || y < 0 || y >= g.viewheight {
        return;
    }
    let sy = g.viewwindowy + y;
    if sy >= SCREENHEIGHT {
        return;
    }
    let mut position = (((xfrac as u32) << 10) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0xffff);
    let step = (((xstep as u32) << 10) & 0xffff_0000) | (((ystep >> 6) as u32) & 0xffff);
    let d = g.detailshift;
    let row = sy as usize * SCREENWIDTH as usize + g.viewwindowx as usize;
    for x in x1..=x2 {
        let spot = ((position >> 4) & 0x0fc0) | (position >> 26);
        let c = cm[flat[spot as usize] as usize];
        if d == 0 {
            screen[row + x as usize] = c;
        } else {
            let o = row + (x as usize) * 2;
            screen[o] = c;
            screen[o + 1] = c;
        }
        position = position.wrapping_add(step);
    }
}

impl RenderState {
    pub(super) fn geo(&self) -> Geo {
        Geo {
            viewwindowx: self.viewwindowx,
            viewwindowy: self.viewwindowy,
            detailshift: self.detailshift,
            centery: self.centery,
            viewwidth: self.viewwidth,
            viewheight: self.viewheight,
        }
    }
}
