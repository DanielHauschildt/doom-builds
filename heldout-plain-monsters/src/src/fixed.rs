//! Fixed-point math, angles, bounding boxes (spec/02). Wrapping arithmetic comes from
//! `overflow-checks = false` in Cargo.toml.
use crate::tables::*;

pub const FRACUNIT: i32 = 1 << 16;
pub const FINEMASK: i32 = 8191;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;

#[inline(always)]
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}
#[inline(always)]
pub fn abs32(a: i32) -> i32 {
    a.wrapping_abs()
}
#[inline]
pub fn fixed_div(a: i32, b: i32) -> i32 {
    if (abs32(a) >> 14) >= abs32(b) {
        return if (a ^ b) < 0 { MININT } else { MAXINT };
    }
    if b == 0 {
        fatal("FixedDiv: divide by zero");
    }
    let mut r = (a as i64) << 16;
    let mut d = b as i64;
    if d < 0 {
        r = -r;
        d = -d;
    }
    if r >= d << 31 || r < -(d << 31) {
        fatal("FixedDiv: divide by zero");
    }
    (r / d) as i32
}
#[inline(always)]
pub fn finesine(fine: usize) -> i32 {
    FINESINE[fine]
}
#[inline(always)]
pub fn finecosine(fine: usize) -> i32 {
    FINESINE[fine + 2048]
}
#[inline(always)]
pub fn fine(angle: u32) -> usize {
    (angle >> 19) as usize
}
/// cosine / sine of a binary angle
#[inline(always)]
pub fn cos(angle: u32) -> i32 {
    finecosine(fine(angle))
}
#[inline(always)]
pub fn sin(angle: u32) -> i32 {
    finesine(fine(angle))
}
fn slope_div(num: i32, den: i32) -> usize {
    let (num, den) = (num as u32, den as u32);
    if den < 512 {
        return 2048;
    }
    (((num << 3) / (den >> 8)) as usize).min(2048)
}
pub fn point_to_angle(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let t = |n, d| TANTOANGLE[slope_div(n, d)];
    if x >= 0 {
        if y >= 0 {
            if x > y {
                t(y, x)
            } else {
                (ANG90 - 1).wrapping_sub(t(x, y))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(t(y, x))
            } else {
                ANG270.wrapping_add(t(x, y))
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                (ANG180 - 1).wrapping_sub(t(y, x))
            } else {
                ANG90.wrapping_add(t(x, y))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(t(y, x))
            } else {
                (ANG270 - 1).wrapping_sub(t(x, y))
            }
        }
    }
}
pub fn aprox_distance(dx: i32, dy: i32) -> i32 {
    let (dx, dy) = (abs32(dx), abs32(dy));
    if dx < dy {
        dx + dy - (dx >> 1)
    } else {
        dx + dy - (dy >> 1)
    }
}
/// `ANG45 * (degrees / 45)` with C division and wrap.
pub fn snap_angle(deg: i16) -> u32 {
    ANG45.wrapping_mul((deg as i32 / 45) as u32)
}

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;
pub fn clear_box() -> [i32; 4] {
    [MININT, MAXINT, MAXINT, MININT]
}
pub fn add_to_box(b: &mut [i32; 4], x: i32, y: i32) {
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

/// I_Error: print and terminate.
pub fn fatal(msg: &str) -> ! {
    #[cfg(test)]
    panic!("{msg}");
    #[cfg(not(test))]
    {
        eprintln!("Error: {msg}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec02_verification() {
        assert_eq!(fixed_mul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fixed_mul(-1, 1), -1);
        assert_eq!(fixed_mul(MAXINT, MAXINT), -65536);
        assert_eq!(fixed_div(1 << 16, 0), MAXINT);
        assert_eq!(fixed_div(-1, 0), MININT);
        assert_eq!(fixed_div(0, 0), MAXINT);
        assert_eq!(fixed_div(1 << 16, 3 << 16), 21845);
        assert_eq!(fixed_div(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fixed_div(MAXINT, 0x20000), 1073741823);
        assert_eq!(fixed_div(MAXINT, 0x1FFFF), MAXINT);
        assert_eq!(fixed_div(0, -5), 0);
        assert_eq!(slope_div(0, 100), 2048);
        assert_eq!(slope_div(0x20000000, 0x40000000), 0);
        assert_eq!(point_to_angle(0, 0, 1 << 16, 0), 0);
        assert_eq!(point_to_angle(0, 0, 0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle(0, 0, -(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle(0, 0, 0, -(1 << 16)), 0xC0000000);
        assert_eq!(point_to_angle(0, 0, 100, 0), 0x20000000);
        assert_eq!(aprox_distance(3 << 16, 4 << 16), 360448);
        assert_eq!(FINESINE[0], 25);
        let mut b = clear_box();
        add_to_box(&mut b, 5, 5);
        assert_eq!(b, [MININT, 5, 5, MININT]);
        assert_eq!(snap_angle(-90), 0xC0000000);
    }
}
