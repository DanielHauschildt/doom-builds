//! Chapter 02: fixed-point numbers, angles, distance.
use crate::tables::*;

pub const FRAC: i32 = 65536;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;

#[inline]
pub fn fmul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}
pub fn fdiv(a: i32, b: i32) -> i32 {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        return if (a ^ b) < 0 { i32::MIN } else { i32::MAX };
    }
    if b == 0 {
        crate::fatal("division of the lowest number by 0");
    }
    (((a as i64) << 16) / b as i64) as i32
}
/// Whole-number division that never traps.
#[inline]
pub fn idiv(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a.wrapping_div(b) }
}
#[inline]
pub fn sine(a: u32) -> i32 {
    SINE[(a >> 19) as usize]
}
#[inline]
pub fn cosine(a: u32) -> i32 {
    SINE[(a >> 19) as usize + 2048]
}
/// Tangent entry, reading on into the sine table as the original does.
pub fn tangent_entry(i: usize) -> i32 {
    if i < 4096 { TANGENT[i] } else { SINE[(i - 4096).min(10239)] }
}
fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return 2048;
    }
    (num.wrapping_shl(3) / (den >> 8)).min(2048) as usize
}
pub fn point_to_angle(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let x = x2.wrapping_sub(x1);
    let y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let (ax, ay) = (x.wrapping_abs(), y.wrapping_abs());
    let part = |s: i32, l: i32| ARCTAN[slope_div(s as u32, l as u32)];
    match (x >= 0, y >= 0, ax > ay) {
        (true, true, true) => part(ay, ax),
        (true, true, false) => ANG90.wrapping_sub(1).wrapping_sub(part(ax, ay)),
        (false, true, false) => ANG90.wrapping_add(part(ax, ay)),
        (false, true, true) => ANG180.wrapping_sub(1).wrapping_sub(part(ay, ax)),
        (false, false, true) => ANG180.wrapping_add(part(ay, ax)),
        (false, false, false) => ANG270.wrapping_sub(1).wrapping_sub(part(ax, ay)),
        (true, false, false) => ANG270.wrapping_add(part(ax, ay)),
        (true, false, true) => 0u32.wrapping_sub(part(ay, ax)),
    }
}
pub fn approx_dist(dx: i32, dy: i32) -> i32 {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    let s = dx.min(dy);
    dx.wrapping_add(dy).wrapping_sub(s >> 1)
}
/// The more exact distance used for walls (§7).
pub fn point_to_dist(dx: i32, dy: i32) -> i32 {
    let mut a = dx.wrapping_abs();
    let mut b = dy.wrapping_abs();
    if b > a {
        std::mem::swap(&mut a, &mut b);
    }
    if a == 0 {
        return 0;
    }
    let i = (fdiv(b, a) >> 5).clamp(0, 2048) as usize;
    fdiv(a, sine(ARCTAN[i].wrapping_add(ANG90)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chapter02() {
        let u = FRAC;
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
        assert_eq!(point_to_angle(0, 0, u, 0), 0);
        assert_eq!(point_to_angle(0, 0, 0, u), 0x3FFFFFFF);
        assert_eq!(point_to_angle(0, 0, -u, 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle(0, 0, 0, -u), 0xC0000000);
        assert_eq!(point_to_angle(0, 0, u, u), 0x1FFFFFFF);
        assert_eq!(point_to_angle(0, 0, 100, 0), 0x20000000);
        assert_eq!(approx_dist(3 * u, -4 * u), 360448);
        assert_eq!(cosine(0), 65535);
        assert_eq!(&RANDOM[..4], &[0, 8, 109, 220]);
    }
}
