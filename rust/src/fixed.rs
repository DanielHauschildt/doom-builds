//! Fixed-point math, angles, tables (spec chapter 02).
use crate::tables::{FINESINE, FINETANGENT, TANTOANGLE};

pub type Fixed = i32;
pub type Angle = u32;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 65536;
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = 8191;
pub const SLOPERANGE: i32 = 2048;
pub const DBITS: i32 = 5;

#[inline]
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fixed_div(a: i32, b: i32) -> i32 {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        return if (a ^ b) < 0 { MININT } else { MAXINT };
    }
    fixed_div2(a, b)
}

pub fn fixed_div2(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("FixedDiv: divide by zero");
    }
    let mut r = (a as i64) * 65536;
    let mut bb = b as i64;
    if bb < 0 {
        r = -r;
        bb = -bb;
    }
    if r >= (1i64 << 31) * bb || r < -(1i64 << 31) * bb {
        panic!("FixedDiv: divide by zero");
    }
    (r / bb) as i32
}

#[inline]
pub fn finesine(i: usize) -> i32 {
    FINESINE[i]
}
#[inline]
pub fn finecosine(i: usize) -> i32 {
    FINESINE[i + 2048]
}
#[inline]
pub fn finetangent(i: usize) -> i32 {
    FINETANGENT[i]
}

pub fn slope_div(num: u32, den: u32) -> i32 {
    if den < 512 {
        return SLOPERANGE;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE as u32 {
        ans as i32
    } else {
        SLOPERANGE
    }
}

/// R_PointToAngle relative to (vx, vy).
pub fn point_to_angle2(vx: i32, vy: i32, px: i32, py: i32) -> u32 {
    let mut x = px.wrapping_sub(vx);
    let mut y = py.wrapping_sub(vy);
    if x == 0 && y == 0 {
        return 0;
    }
    let t = |i: i32| TANTOANGLE[i as usize];
    if x >= 0 {
        if y >= 0 {
            if x > y {
                t(slope_div(y as u32, x as u32))
            } else {
                ANG90.wrapping_sub(1).wrapping_sub(t(slope_div(x as u32, y as u32)))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(t(slope_div(y as u32, x as u32)))
            } else {
                ANG270.wrapping_add(t(slope_div(x as u32, y as u32)))
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(t(slope_div(y as u32, x as u32)))
            } else {
                ANG90.wrapping_add(t(slope_div(x as u32, y as u32)))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(t(slope_div(y as u32, x as u32)))
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(t(slope_div(x as u32, y as u32)))
            }
        }
    }
}

pub fn aprox_distance(dx: i32, dy: i32) -> i32 {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub fn clear_box(b: &mut [i32; 4]) {
    b[BOXTOP] = MININT;
    b[BOXRIGHT] = MININT;
    b[BOXBOTTOM] = MAXINT;
    b[BOXLEFT] = MAXINT;
}
pub fn add_to_box(b: &mut [i32; 4], x: i32, y: i32) {
    if x < b[BOXLEFT] {
        b[BOXLEFT] = x;
    } else if x > b[BOXRIGHT] {
        b[BOXRIGHT] = x;
    }
    if y < b[BOXBOTTOM] {
        b[BOXBOTTOM] = y;
    } else if y > b[BOXTOP] {
        b[BOXTOP] = y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify() {
        assert_eq!(fixed_mul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fixed_mul(-1, 1), -1);
        assert_eq!(fixed_mul(0x7FFFFFFF, 0x7FFFFFFF), -65536);
        assert_eq!(fixed_div(1 << 16, 0), MAXINT);
        assert_eq!(fixed_div(-1, 0), MININT);
        assert_eq!(fixed_div(0, 0), MAXINT);
        assert_eq!(fixed_div(1 << 16, 3 << 16), 21845);
        assert_eq!(fixed_div(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fixed_div(0x7FFFFFFF, 0x20000), 1073741823);
        assert_eq!(fixed_div(0x7FFFFFFF, 0x1FFFF), MAXINT);
        assert_eq!(slope_div(0, 100), 2048);
        assert_eq!(slope_div(0x20000000, 0x40000000), 0);
        assert_eq!(point_to_angle2(0, 0, 1 << 16, 0), 0);
        assert_eq!(point_to_angle2(0, 0, 0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, -(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, 0, -(1 << 16)), 0xC0000000);
        assert_eq!(point_to_angle2(0, 0, 100, 0), 0x20000000);
        assert_eq!(aprox_distance(3 << 16, 4 << 16), 360448);
        assert_eq!(finecosine(0), FINESINE[2048]);
    }
}
