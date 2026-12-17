// Fixed-point math, angles and tables (chapter 02).
use crate::tables::*;

pub type Fixed = i32;
pub type Angle = u32;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << 16;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEMASK: u32 = 8191;
pub const SLOPERANGE: i32 = 2048;

#[inline(always)]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline(always)]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        // b != 0 here unless a.abs()>>14 < 0, which happens only for a == MIN
        if b == 0 {
            panic!("fixed_div: lowest number divided by 0");
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline(always)]
pub fn finesine(i: usize) -> Fixed {
    FINESINE[i]
}
#[inline(always)]
pub fn finecosine(i: usize) -> Fixed {
    FINESINE[i + 2048]
}
#[inline(always)]
pub fn sin_a(a: Angle) -> Fixed {
    FINESINE[(a >> ANGLETOFINESHIFT) as usize]
}
#[inline(always)]
pub fn cos_a(a: Angle) -> Fixed {
    FINESINE[((a >> ANGLETOFINESHIFT) + 2048) as usize]
}
/// tangent table, reading on into the sine table past its end
#[inline(always)]
pub fn finetangent(i: usize) -> Fixed {
    if i < 4096 { FINETANGENT[i] } else { FINESINE[i - 4096] }
}

#[inline(always)]
pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return SLOPERANGE as usize;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE as u32 { ans as usize } else { SLOPERANGE as usize }
}

/// Angle from (x1,y1) to (x2,y2) (chapter 02 §5).
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let x = x2.wrapping_sub(x1);
    let y = y2.wrapping_sub(y1);
    point_to_angle(x, y)
}

pub fn point_to_angle(mut x: Fixed, mut y: Fixed) -> Angle {
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                TANTOANGLE[slope_div(y as u32, x as u32)]
            } else {
                ANG90.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32)])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                TANTOANGLE[slope_div(y as u32, x as u32)].wrapping_neg()
            } else {
                ANG270.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32)])
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32)])
            } else {
                ANG90.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32)])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(TANTOANGLE[slope_div(y as u32, x as u32)])
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32)])
            }
        }
    }
}

/// Approximate distance (chapter 02 §6).
#[inline]
pub fn approx_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks() {
        assert_eq!(fixed_mul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fixed_mul(-1, 1), -1);
        assert_eq!(fixed_mul(i32::MAX, i32::MAX), -65536);
        assert_eq!(fixed_div(1 << 16, 0), i32::MAX);
        assert_eq!(fixed_div(-1, 0), i32::MIN);
        assert_eq!(fixed_div(0, 0), i32::MAX);
        assert_eq!(fixed_div(1 << 16, 3 << 16), 21845);
        assert_eq!(fixed_div(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fixed_div(i32::MAX, 131072), 1073741823);
        assert_eq!(fixed_div(i32::MAX, 131071), i32::MAX);
        assert_eq!(TANTOANGLE[slope_div(0, 100)], ANG45);
        assert_eq!(TANTOANGLE[slope_div(0x20000000, 0x40000000)], 0);
        assert_eq!(point_to_angle2(0, 0, 1 << 16, 0), 0);
        assert_eq!(point_to_angle2(0, 0, 0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, -(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, 0, -(1 << 16)), 0xC0000000);
        assert_eq!(point_to_angle2(0, 0, 1 << 16, 1 << 16), 0x1FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, 100, 0), 0x20000000);
        assert_eq!(approx_distance(3 << 16, 4 << 16), 360448);
        assert_eq!(finecosine(0), 65535);
    }
}
