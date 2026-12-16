//! Fixed-point arithmetic, angles and distance (spec chapter 02).
use crate::tables::*;

pub const FRACUNIT: i32 = 65536;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xc000_0000;

#[inline(always)]
pub fn fmul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fdiv(a: i32, b: i32) -> i32 {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        if b == 0 {
            crate::fatal("fixed-point division of the lowest number by 0");
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline(always)]
pub fn fine(a: u32) -> usize {
    (a >> 19) as usize
}
#[inline(always)]
pub fn sin_i(i: usize) -> i32 {
    SINE[i]
}
#[inline(always)]
pub fn cos_i(i: usize) -> i32 {
    SINE[i + 2048]
}
#[inline(always)]
pub fn sin_a(a: u32) -> i32 {
    SINE[fine(a)]
}
#[inline(always)]
pub fn cos_a(a: u32) -> i32 {
    SINE[fine(a) + 2048]
}
/// Tangent table; the sine table follows directly after it.
#[inline(always)]
pub fn tan_i(i: usize) -> i32 {
    if i < 4096 { TANGENT[i] } else { SINE[i - 4096] }
}

#[inline]
fn slope_div(num: i32, den: i32) -> u32 {
    let (num, den) = (num as u32, den as u32);
    let i = if den < 512 { 2048 } else { (num.wrapping_shl(3) / (den >> 8)).min(2048) };
    ARCTAN[i as usize]
}

/// Angle from point 1 to point 2.
pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let x = x2.wrapping_sub(x1);
    let y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let (ax, ay) = (x.wrapping_abs(), y.wrapping_abs());
    if x >= 0 {
        if y >= 0 {
            if ax > ay { slope_div(ay, ax) } else { (ANG90 - 1).wrapping_sub(slope_div(ax, ay)) }
        } else if ax > ay {
            0u32.wrapping_sub(slope_div(ay, ax))
        } else {
            ANG270.wrapping_add(slope_div(ax, ay))
        }
    } else if y >= 0 {
        if ax > ay { (ANG180 - 1).wrapping_sub(slope_div(ay, ax)) } else { ANG90.wrapping_add(slope_div(ax, ay)) }
    } else if ax > ay {
        ANG180.wrapping_add(slope_div(ay, ax))
    } else {
        (ANG270 - 1).wrapping_sub(slope_div(ax, ay))
    }
}

pub fn approx_distance(dx: i32, dy: i32) -> i32 {
    let (dx, dy) = (dx.wrapping_abs(), dy.wrapping_abs());
    let s = dx.wrapping_add(dy);
    if dx < dy { s.wrapping_sub(dx >> 1) } else { s.wrapping_sub(dy >> 1) }
}

/// The more exact distance used only for drawing walls.
pub fn point_to_dist(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    let mut dx = x2.wrapping_sub(x1).wrapping_abs();
    let mut dy = y2.wrapping_sub(y1).wrapping_abs();
    if dy > dx {
        std::mem::swap(&mut dx, &mut dy);
    }
    let frac = if dx != 0 { fdiv(dy, dx) } else { return 0 };
    let i = ((frac >> 5).max(0) as usize).min(2048);
    let angle = ARCTAN[i].wrapping_add(ANG90);
    fdiv(dx, sin_a(angle))
}

/// Angle of a map entry: degrees / 45, cut off, times 45 degrees.
pub fn map_angle(deg: i16) -> u32 {
    ANG45.wrapping_mul((deg as i32 / 45) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chapter02() {
        let u = FRACUNIT;
        assert_eq!(fmul(3 * u, 5 * u), 15 * u);
        assert_eq!(fmul(-1, 1), -1);
        assert_eq!(fmul(i32::MAX, i32::MAX), -65536);
        assert_eq!(fdiv(u, 0), i32::MAX);
        assert_eq!(fdiv(-1, 0), i32::MIN);
        assert_eq!(fdiv(0, 0), i32::MAX);
        assert_eq!(fdiv(u, 3 * u), 21845);
        assert_eq!(fdiv(-u, 3 * u), -21845);
        assert_eq!(fdiv(i32::MAX, 131072), 1073741823);
        assert_eq!(fdiv(i32::MAX, 131071), i32::MAX);
        assert_eq!(fdiv(5, i32::MIN), i32::MIN);
        assert_eq!(fdiv(-5, i32::MIN), i32::MAX);
        assert_eq!(slope_div(0, 100), 0x2000_0000);
        assert_eq!(slope_div(0x2000_0000, 0x4000_0000), 0);
        let a = |x, y| point_to_angle2(0, 0, x, y);
        assert_eq!(a(u, 0), 0);
        assert_eq!(a(0, u), 0x3fff_ffff);
        assert_eq!(a(-u, 0), 0x7fff_ffff);
        assert_eq!(a(0, -u), 0xc000_0000);
        assert_eq!(a(u, u), 0x1fff_ffff);
        assert_eq!(a(100, 0), 0x2000_0000);
        assert_eq!(approx_distance(3 * u, 4 * u), 360448);
        assert_eq!(&RANDOM[..4], &[0, 8, 109, 220]);
        assert_eq!(cos_i(0), 65535);
        assert_eq!(map_angle(-90), ANG270);
    }
}
