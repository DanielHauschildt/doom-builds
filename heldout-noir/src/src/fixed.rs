//! Fixed-point math, angles and table helpers (spec 02).
use crate::tables::*;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 65536;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const FINEMASK: i32 = 8191;

#[inline(always)]
pub fn fmul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline(always)]
pub fn iabs(a: i32) -> i32 {
    a.wrapping_abs()
}

pub fn fdiv(a: i32, b: i32) -> i32 {
    if (iabs(a) >> 14) >= iabs(b) {
        return if (a ^ b) < 0 { i32::MIN } else { i32::MAX };
    }
    fdiv2(a, b)
}

fn fdiv2(a: i32, b: i32) -> i32 {
    if b == 0 {
        crate::fatal("FixedDiv: divide by zero");
    }
    let mut r = a as i64 * 65536;
    let mut b = b as i64;
    if b < 0 {
        r = -r;
        b = -b;
    }
    if r >= (b << 31) || r < -(b << 31) {
        crate::fatal("FixedDiv: divide by zero");
    }
    (r / b) as i32
}

#[inline(always)]
pub fn finesine(i: u32) -> i32 {
    FINESINE[i as usize]
}
#[inline(always)]
pub fn finecosine(i: u32) -> i32 {
    FINESINE[i as usize + 2048]
}

pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return 2048;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= 2048 { ans as usize } else { 2048 }
}

/// R_PointToAngle2 as a pure function.
pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let mut x = x2 - x1;
    let mut y = y2 - y1;
    if x == 0 && y == 0 {
        return 0;
    }
    let t = |n: i32, d: i32| TANTOANGLE[slope_div(n as u32, d as u32)];
    if x >= 0 {
        if y >= 0 {
            if x > y { t(y, x) } else { ANG90 - 1 - t(x, y) }
        } else {
            y = y.wrapping_neg();
            if x > y { 0u32 - t(y, x) } else { ANG270 + t(x, y) }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y { ANG180 - 1 - t(y, x) } else { ANG90 + t(x, y) }
        } else {
            y = y.wrapping_neg();
            if x > y { ANG180 + t(y, x) } else { ANG270 - 1 - t(x, y) }
        }
    }
}

pub fn aprox_distance(dx: i32, dy: i32) -> i32 {
    let dx = iabs(dx);
    let dy = iabs(dy);
    if dx < dy { dx + dy - (dx >> 1) } else { dx + dy - (dy >> 1) }
}

/// ANG45 * (angle / 45) with C truncation and 32-bit wrap.
pub fn thing_angle(a: i16) -> u32 {
    ANG45 * ((a as i32 / 45) as u32)
}

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;
pub type BBox = [i32; 4];
pub const CLEARBOX: BBox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];

pub fn add_to_box(b: &mut BBox, x: i32, y: i32) {
    if x < b[BOXLEFT] {
        b[BOXLEFT] = x
    } else if x > b[BOXRIGHT] {
        b[BOXRIGHT] = x
    }
    if y < b[BOXBOTTOM] {
        b[BOXBOTTOM] = y
    } else if y > b[BOXTOP] {
        b[BOXTOP] = y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec02_verification() {
        assert_eq!(fmul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fmul(-1, 1), -1);
        assert_eq!(fmul(0x7FFFFFFF, 0x7FFFFFFF), -65536);
        assert_eq!(fdiv(1 << 16, 0), i32::MAX);
        assert_eq!(fdiv(-1, 0), i32::MIN);
        assert_eq!(fdiv(0, 0), i32::MAX);
        assert_eq!(fdiv(0, -5), 0);
        assert_eq!(fdiv(1 << 16, 3 << 16), 21845);
        assert_eq!(fdiv(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fdiv(0x7FFFFFFF, 0x20000), 1073741823);
        assert_eq!(fdiv(0x7FFFFFFF, 0x1FFFF), i32::MAX);
        assert_eq!(slope_div(0, 100), 2048);
        assert_eq!(slope_div(0x20000000, 0x40000000), 0);
        let p = |x, y| point_to_angle2(0, 0, x, y);
        assert_eq!(p(1 << 16, 0), 0);
        assert_eq!(p(0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(p(-(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(p(0, -(1 << 16)), 0xC0000000);
        assert_eq!(p(100, 0), 0x20000000);
        assert_eq!(aprox_distance(3 << 16, 4 << 16), 360448);
        assert_eq!(finecosine(0), FINESINE[2048]);
        assert_eq!(&RNDTABLE[0..4], &[0, 8, 109, 220]);
        let mut b = CLEARBOX;
        add_to_box(&mut b, 5, 5);
        assert_eq!(b, [i32::MIN, 5, 5, i32::MIN]);
        assert_eq!(thing_angle(-90), 0xC0000000);
    }
}
