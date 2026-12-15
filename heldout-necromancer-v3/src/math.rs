//! Fixed point, angles, RNG tables (spec 02).
use crate::tables::*;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 65536;
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const TOFINE: u32 = 19;
pub const FINEMASK: i32 = 8191;

#[inline]
pub fn fmul(a: i32, b: i32) -> i32 { ((a as i64 * b as i64) >> 16) as i32 }
#[inline]
pub fn abs32(a: i32) -> i32 { a.wrapping_abs() }
pub fn fdiv(a: i32, b: i32) -> i32 {
    if (abs32(a) >> 14) >= abs32(b) {
        return if (a ^ b) < 0 { MININT } else { MAXINT };
    }
    if b == 0 { panic!("FixedDiv: divide by zero"); }
    let mut r = (a as i64) * 65536;
    let mut d = b as i64;
    if d < 0 { r = -r; d = -d; }
    if r >= (d << 31) || r < -(d << 31) { panic!("FixedDiv: divide by zero"); }
    (r / d) as i32
}
#[inline]
pub fn fsin(a: u32) -> i32 { FINESINE[(a >> TOFINE) as usize] }
#[inline]
pub fn fcos(a: u32) -> i32 { FINESINE[(a >> TOFINE) as usize + 2048] }

pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 { return 2048; }
    let ans = (num << 3) / (den >> 8);
    ans.min(2048) as usize
}
pub fn point_to_angle(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 { return 0; }
    let t = |n: i32, d: i32| TANTOANGLE[slope_div(n as u32, d as u32)];
    if x >= 0 {
        if y >= 0 {
            if x > y { t(y, x) } else { (ANG90 - 1).wrapping_sub(t(x, y)) }
        } else {
            y = y.wrapping_neg();
            if x > y { 0u32.wrapping_sub(t(y, x)) } else { ANG270.wrapping_add(t(x, y)) }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y { (ANG180 - 1).wrapping_sub(t(y, x)) } else { ANG90.wrapping_add(t(x, y)) }
        } else {
            y = y.wrapping_neg();
            if x > y { ANG180.wrapping_add(t(y, x)) } else { (ANG270 - 1).wrapping_sub(t(x, y)) }
        }
    }
}
pub fn aprox_distance(dx: i32, dy: i32) -> i32 {
    let dx = abs32(dx);
    let dy = abs32(dy);
    if dx < dy { dx + dy - (dx >> 1) } else { dx + dy - (dy >> 1) }
}
pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;
pub fn clear_box(b: &mut [i32; 4]) { *b = [MININT, MAXINT, MAXINT, MININT]; }
pub fn add_to_box(b: &mut [i32; 4], x: i32, y: i32) {
    if x < b[BOXLEFT] { b[BOXLEFT] = x } else if x > b[BOXRIGHT] { b[BOXRIGHT] = x }
    if y < b[BOXBOTTOM] { b[BOXBOTTOM] = y } else if y > b[BOXTOP] { b[BOXTOP] = y }
}
/// `ANG45 * (angle / 45)` with C semantics.
pub fn mapangle(a: i16) -> u32 { ANG45.wrapping_mul((a as i32 / 45) as u32) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec02() {
        assert_eq!(fmul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fmul(-1, 1), -1);
        assert_eq!(fmul(MAXINT, MAXINT), -65536);
        assert_eq!(fdiv(1 << 16, 0), MAXINT);
        assert_eq!(fdiv(-1, 0), MININT);
        assert_eq!(fdiv(0, 0), MAXINT);
        assert_eq!(fdiv(1 << 16, 3 << 16), 21845);
        assert_eq!(fdiv(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fdiv(MAXINT, 0x20000), 1073741823);
        assert_eq!(fdiv(MAXINT, 0x1FFFF), MAXINT);
        assert_eq!(slope_div(0, 100), 2048);
        assert_eq!(slope_div(0x20000000, 0x40000000), 0);
        assert_eq!(point_to_angle(0, 0, 1 << 16, 0), 0);
        assert_eq!(point_to_angle(0, 0, 0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle(0, 0, -(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle(0, 0, 0, -(1 << 16)), 0xC0000000);
        assert_eq!(point_to_angle(0, 0, 100, 0), 0x20000000);
        assert_eq!(aprox_distance(3 << 16, 4 << 16), 360448);
        let mut b = [0; 4];
        clear_box(&mut b);
        add_to_box(&mut b, 5, 5);
        assert_eq!(b, [MININT, 5, 5, MININT]);
    }
}
