//! Fixed-point numbers, angles, distance (chapter 02).
use super::tables::*;

pub const FU: i32 = 65536;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;

#[inline(always)]
pub fn fmul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fdiv(a: i32, b: i32) -> i32 {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { MININT } else { MAXINT }
    } else if b == 0 {
        MININT // only for the lowest number by 0, a fatal error in the original
    } else {
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline(always)]
pub fn fine(a: u32) -> usize {
    (a >> 19) as usize
}
#[inline(always)]
pub fn sin(a: u32) -> i32 {
    SINE[fine(a)]
}
#[inline(always)]
pub fn cos(a: u32) -> i32 {
    SINE[fine(a) + 2048]
}

/// Tangent table entry; past its end the sine table follows.
#[inline(always)]
pub fn tan_idx(i: usize) -> i32 {
    if i < 4096 { TANGENT[i] } else { SINE[i - 4096] }
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return 2048;
    }
    ((num << 3) / (den >> 8)).min(2048) as usize
}

/// The angle in which the point (x2, y2) lies, seen from (x1, y1).
pub fn angle_to(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let x = x2.wrapping_sub(x1);
    let y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let t = |a: i32, b: i32| ARCTAN[slope_div(a as u32, b as u32)];
    if x >= 0 {
        if y >= 0 {
            if x > y { t(y, x) } else { (ANG90 - 1).wrapping_sub(t(x, y)) }
        } else {
            let y = y.wrapping_neg();
            if x > y { 0u32.wrapping_sub(t(y, x)) } else { ANG270.wrapping_add(t(x, y)) }
        }
    } else {
        let x = x.wrapping_neg();
        if y >= 0 {
            if x > y { (ANG180 - 1).wrapping_sub(t(y, x)) } else { ANG90.wrapping_add(t(x, y)) }
        } else {
            let y = y.wrapping_neg();
            if x > y { ANG180.wrapping_add(t(y, x)) } else { (ANG270 - 1).wrapping_sub(t(x, y)) }
        }
    }
}

pub fn approx_dist(dx: i32, dy: i32) -> i32 {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx + dy - (dx >> 1) } else { dx + dy - (dy >> 1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_of_chapter_02() {
        assert_eq!(fmul(3 * FU, 5 * FU), 15 * FU);
        assert_eq!(fmul(-1, 1), -1);
        assert_eq!(fmul(MAXINT, MAXINT), -65536);
        assert_eq!(fdiv(FU, 0), MAXINT);
        assert_eq!(fdiv(-1, 0), MININT);
        assert_eq!(fdiv(0, 0), MAXINT);
        assert_eq!(fdiv(FU, 3 * FU), 21845);
        assert_eq!(fdiv(-FU, 3 * FU), -21845);
        assert_eq!(fdiv(MAXINT, 131072), 1073741823);
        assert_eq!(fdiv(MAXINT, 131071), MAXINT);
        assert_eq!(angle_to(0, 0, FU, 0), 0);
        assert_eq!(angle_to(0, 0, 0, FU), 0x3FFFFFFF);
        assert_eq!(angle_to(0, 0, -FU, 0), 0x7FFFFFFF);
        assert_eq!(angle_to(0, 0, 0, -FU), 0xC0000000);
        assert_eq!(angle_to(0, 0, FU, FU), 0x1FFFFFFF);
        assert_eq!(angle_to(0, 0, 100, 0), 0x20000000);
        assert_eq!(approx_dist(3 * FU, 4 * FU), 360448);
        assert_eq!(cos(0), 65535);
    }
}
