//! Column and span drawing (ch09 §5.5, §6.2, §8.3, §12).
use crate::video::{SCREENHEIGHT, SCREENWIDTH};

/// Fuzz pattern (ch09 §12.1): +1 = row below, -1 = row above.
pub const FUZZTABLE: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, //
    1, 1, 1, -1, 1, 1, 1, -1, -1, -1, //
    -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, //
    -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, //
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// Geometry of the view window on the screen.
#[derive(Clone, Copy, Default)]
pub struct ViewGeom {
    pub viewwidth: i32,
    pub viewheight: i32,
    pub scaledviewwidth: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub detailshift: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: i32,
    pub centeryfrac: i32,
}

#[derive(Clone, Copy)]
pub enum ColMode {
    /// colormap offset into the colormaps
    Normal(usize),
    /// colormap offset, translation table offset (no mask by 128)
    Trans(usize, usize),
    Fuzz,
}

impl ViewGeom {
    #[inline]
    fn check(&self, x: i32, yl: i32, yh: i32) {
        if yl < 0 || yh >= SCREENHEIGHT as i32 || x < 0 || x >= self.viewwidth {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
    }

    /// Screen offset of view row y, screen column of view column x (sub = 0 or 1 in low detail).
    #[inline]
    fn ofs(&self, x: i32, y: i32, sub: i32) -> usize {
        ((self.viewwindowy + y) as usize) * SCREENWIDTH + (self.viewwindowx + (x << self.detailshift) + sub) as usize
    }

    /// Number of rows from yl to yh that are inside the screen buffer.
    #[inline]
    fn clip_yh(&self, yh: i32) -> i32 {
        yh.min(SCREENHEIGHT as i32 - 1 - self.viewwindowy)
    }

    /// R_DrawColumn / R_DrawColumnLow. `src` is the absolute pool offset of pixel 0.
    #[inline]
    pub fn draw_column(
        &self,
        screen: &mut [u8],
        pool: &[u8],
        src: usize,
        cmap: &[u8],
        x: i32,
        yl: i32,
        yh: i32,
        iscale: i32,
        texturemid: i32,
    ) {
        if yh < yl {
            return;
        }
        self.check(x, yl, yh);
        let yh = self.clip_yh(yh);
        if yh < yl {
            return;
        }
        let src: &[u8] = if src + 128 <= pool.len() { &pool[src..src + 128] } else { &ZERO128 };
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let mut d = self.ofs(x, yl, 0);
        let count = (yh - yl + 1) as usize;
        if self.detailshift == 0 {
            for _ in 0..count {
                screen[d] = cmap[src[((frac >> 16) & 127) as usize] as usize];
                d += SCREENWIDTH;
                frac = frac.wrapping_add(iscale);
            }
        } else {
            for _ in 0..count {
                let c = cmap[src[((frac >> 16) & 127) as usize] as usize];
                screen[d] = c;
                screen[d + 1] = c;
                d += SCREENWIDTH;
                frac = frac.wrapping_add(iscale);
            }
        }
    }

    /// R_DrawTranslatedColumn: no remainder by 128.
    pub fn draw_trans_column(
        &self,
        screen: &mut [u8],
        pool: &[u8],
        src: usize,
        cmap: &[u8],
        trans: &[u8],
        x: i32,
        yl: i32,
        yh: i32,
        iscale: i32,
        texturemid: i32,
    ) {
        if yh < yl {
            return;
        }
        self.check(x, yl, yh);
        let yh = self.clip_yh(yh);
        if yh < yl {
            return;
        }
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let mut d = self.ofs(x, yl, 0);
        for _ in yl..=yh {
            let i = src as i64 + (frac >> 16) as i64;
            let p = if i >= 0 && (i as usize) < pool.len() { pool[i as usize] } else { 0 };
            let c = cmap[trans[p as usize] as usize];
            screen[d] = c;
            if self.detailshift != 0 {
                screen[d + 1] = c;
            }
            d += SCREENWIDTH;
            frac = frac.wrapping_add(iscale);
        }
    }

    /// R_DrawFuzzColumn(Low).
    pub fn draw_fuzz_column(&self, screen: &mut [u8], cmap6: &[u8], fuzzpos: &mut usize, x: i32, yl: i32, yh: i32) {
        let yl = if yl == 0 { 1 } else { yl };
        let yh = if yh == self.viewheight - 1 { self.viewheight - 2 } else { yh };
        if yh < yl {
            return;
        }
        self.check(x, yl, yh);
        let yh = self.clip_yh(yh);
        if yh < yl {
            return;
        }
        let mut d = self.ofs(x, yl, 0);
        let sw = SCREENWIDTH as isize;
        for _ in yl..=yh {
            let off = FUZZTABLE[*fuzzpos] as isize * sw;
            let s = (d as isize + off) as usize;
            screen[d] = cmap6[screen[s.min(screen.len() - 1)] as usize];
            if self.detailshift != 0 {
                let s2 = (d as isize + 1 + off) as usize;
                screen[d + 1] = cmap6[screen[s2.min(screen.len() - 1)] as usize];
            }
            *fuzzpos += 1;
            if *fuzzpos == FUZZTABLE.len() {
                *fuzzpos = 0;
            }
            d += SCREENWIDTH;
        }
    }

    /// R_DrawSpan(Low).
    #[inline]
    pub fn draw_span(&self, screen: &mut [u8], flat: &[u8], cmap: &[u8], y: i32, x1: i32, x2: i32, xfrac: i32, yfrac: i32, xstep: i32, ystep: i32) {
        if x2 < x1 || x1 < 0 || x2 >= self.viewwidth || y < 0 || y >= self.viewheight {
            if x2 >= x1 {
                crate::fatal(&format!("R_DrawSpan: {} to {} at {}", x1, x2, y));
            }
            return;
        }
        let mut position: u32 = (((xfrac << 10) as u32) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0x0000_ffff);
        let step: u32 = (((xstep << 10) as u32) & 0xffff_0000) | (((ystep >> 6) as u32) & 0x0000_ffff);
        let mut d = self.ofs(x1, y, 0);
        let count = (x2 - x1 + 1) as usize;
        if self.detailshift == 0 {
            for _ in 0..count {
                let ytemp = (position >> 4) & 0x0fc0;
                let xtemp = position >> 26;
                let spot = (xtemp | ytemp) as usize;
                screen[d] = cmap[flat[spot] as usize];
                d += 1;
                position = position.wrapping_add(step);
            }
        } else {
            for _ in 0..count {
                let ytemp = (position >> 4) & 0x0fc0;
                let xtemp = position >> 26;
                let spot = (xtemp | ytemp) as usize;
                let c = cmap[flat[spot] as usize];
                screen[d] = c;
                screen[d + 1] = c;
                d += 2;
                position = position.wrapping_add(step);
            }
        }
    }
}

static ZERO128: [u8; 128] = [0; 128];
