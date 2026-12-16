//! Fixed-point math, angles and the table-based trigonometry (spec ch02).
//! The crate is compiled with overflow-checks = false: plain `+ - *` on i32/u32 wrap.
use crate::tables::{FT, TANTOANGLE};

pub const FRACUNIT: i32 = 65536;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const FINEMASK: usize = 8191;

#[inline]
pub fn fmul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn iabs(a: i32) -> i32 {
    a.wrapping_abs()
}

#[inline]
pub fn fdiv(a: i32, b: i32) -> i32 {
    if (iabs(a) >> 14) >= iabs(b) {
        return if (a ^ b) < 0 { i32::MIN } else { i32::MAX };
    }
    let q = ((a as i64) << 16) / b as i64;
    if q > i32::MAX as i64 || q < i32::MIN as i64 {
        panic!("FixedDiv: divide by zero");
    }
    q as i32
}

/// finesine[i], i in 0..10240
#[inline]
pub fn sin(i: usize) -> i32 {
    FT[4096 + i]
}

#[inline]
pub fn cos(i: usize) -> i32 {
    FT[4096 + 2048 + i]
}

/// Fine index of an angle (logical shift).
#[inline]
pub fn fine(a: u32) -> usize {
    (a >> 19) as usize
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return 2048;
    }
    let ans = (num << 3) / (den >> 8);
    ans.min(2048) as usize
}

pub fn point_to_angle(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let mut x = x2 - x1;
    let mut y = y2 - y1;
    if x == 0 && y == 0 {
        return 0;
    }
    let t = |n: i32, d: i32| TANTOANGLE[slope_div(n as u32, d as u32)];
    if x >= 0 {
        if y >= 0 {
            if x > y {
                t(y, x)
            } else {
                ANG90 - 1 - t(x, y)
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(t(y, x))
            } else {
                ANG270 + t(x, y)
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180 - 1 - t(y, x)
            } else {
                ANG90 + t(x, y)
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180 + t(y, x)
            } else {
                ANG270 - 1 - t(x, y)
            }
        }
    }
}

pub fn approx_distance(dx: i32, dy: i32) -> i32 {
    let dx = iabs(dx);
    let dy = iabs(dy);
    if dx < dy {
        dx + dy - (dx >> 1)
    } else {
        dx + dy - (dy >> 1)
    }
}

/// `ANG45 * (deg / 45)` with C semantics.
pub fn deg_to_angle(deg: i16) -> u32 {
    ANG45.wrapping_mul((deg as i32 / 45) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tables::*;

    #[test]
    fn fixed() {
        assert_eq!(fmul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fmul(-1, 1), -1);
        assert_eq!(fmul(0x7FFFFFFF, 0x7FFFFFFF), -65536);
        assert_eq!(fdiv(1 << 16, 0), i32::MAX);
        assert_eq!(fdiv(-1, 0), i32::MIN);
        assert_eq!(fdiv(0, 0), i32::MAX);
        assert_eq!(fdiv(1 << 16, 3 << 16), 21845);
        assert_eq!(fdiv(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fdiv(0x7FFFFFFF, 0x20000), 1073741823);
        assert_eq!(fdiv(0x7FFFFFFF, 0x1FFFF), i32::MAX);
    }

    #[test]
    fn angles() {
        assert_eq!(slope_div(0, 100), 2048);
        assert_eq!(slope_div(0x20000000, 0x40000000), 0);
        assert_eq!(point_to_angle(0, 0, 1 << 16, 0), 0);
        assert_eq!(point_to_angle(0, 0, 0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle(0, 0, -(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle(0, 0, 0, -(1 << 16)), 0xC0000000);
        assert_eq!(point_to_angle(0, 0, 100, 0), 0x20000000);
        assert_eq!(approx_distance(3 << 16, 4 << 16), 360448);
        assert_eq!(deg_to_angle(-90), 0xC0000000);
    }

    #[test]
    fn tables() {
        assert_eq!(cos(0), sin(2048));
        assert_eq!(&RNDTABLE[0..4], &[0, 8, 109, 220]);
        assert_eq!(sin(0), 25);
        assert_eq!(FT[0], -170910304);
        assert_eq!(FT[3072], 65586);
        assert_eq!(TANTOANGLE[2048], 0x20000000);
    }
}
