//! Fixed-point math, angles and bounding boxes (spec/02).
use crate::tables::*;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << 16;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const FINEMASK: usize = 8191;
pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

#[inline]
pub fn iabs(x: i32) -> i32 {
    x.wrapping_abs()
}

#[inline]
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fixed_div(a: i32, b: i32) -> i32 {
    if (iabs(a) >> 14) >= iabs(b) {
        return if (a ^ b) < 0 { i32::MIN } else { i32::MAX };
    }
    if b == 0 {
        panic!("FixedDiv: divide by zero");
    }
    let mut r = a as i64 * 65536;
    let mut d = b as i64;
    if d < 0 {
        r = -r;
        d = -d;
    }
    if r >= (d << 31) || r < -(d << 31) {
        panic!("FixedDiv: divide by zero");
    }
    (r / d) as i32
}

#[inline]
pub fn finesine(a: usize) -> i32 {
    FINESINE[a]
}
#[inline]
pub fn finecosine(a: usize) -> i32 {
    FINESINE[a + 2048]
}

pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return 2048;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= 2048 {
        ans as usize
    } else {
        2048
    }
}

pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let t = |n: i32, d: i32| TANTOANGLE[slope_div(n as u32, d as u32)];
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
    let dx = iabs(dx);
    let dy = iabs(dy);
    if dx < dy {
        dx + dy - (dx >> 1)
    } else {
        dx + dy - (dy >> 1)
    }
}

pub fn clear_box() -> [i32; 4] {
    [i32::MIN, i32::MAX, i32::MAX, i32::MIN]
}

/// M_AddToBox with the original's `else if` quirk.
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

#[derive(Clone, Copy, Default, Debug)]
pub struct Divline {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

pub fn point_on_divline_side(x: i32, y: i32, l: &Divline) -> i32 {
    if l.dx == 0 {
        return if x <= l.x { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.y { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let dx = x - l.x;
    let dy = y - l.y;
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        return ((l.dy ^ dx) < 0) as i32;
    }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    (right >= left) as i32
}

/// R_PointOnSide
pub fn point_on_node_side(x: i32, y: i32, l: &Divline) -> i32 {
    if l.dx == 0 {
        return if x <= l.x { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.y { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let dx = x - l.x;
    let dy = y - l.y;
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        return ((l.dy ^ dx) < 0) as i32;
    }
    let left = fixed_mul(l.dy >> 16, dx);
    let right = fixed_mul(dy, l.dx >> 16);
    (right >= left) as i32
}

/// P_DivlineSide (sight code): 0 front, 1 back, 2 on
pub fn divline_side(x: i32, y: i32, n: &Divline) -> i32 {
    if n.dx == 0 {
        if x == n.x {
            return 2;
        }
        return if x <= n.x { (n.dy > 0) as i32 } else { (n.dy < 0) as i32 };
    }
    if n.dy == 0 {
        if x == n.y {
            return 2; // original bug: compares x with y
        }
        return if y <= n.y { (n.dx < 0) as i32 } else { (n.dx > 0) as i32 };
    }
    let dx = x - n.x;
    let dy = y - n.y;
    let left = (n.dy >> 16).wrapping_mul(dx >> 16);
    let right = (dy >> 16).wrapping_mul(n.dx >> 16);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

pub fn intercept_vector(v2: &Divline, v1: &Divline) -> i32 {
    let den = fixed_mul(v1.dy >> 8, v2.dx) - fixed_mul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x - v2.x) >> 8, v1.dy) + fixed_mul((v2.y - v1.y) >> 8, v1.dx);
    fixed_div(num, den)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec02() {
        assert_eq!(fixed_mul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fixed_mul(-1, 1), -1);
        assert_eq!(fixed_mul(i32::MAX, i32::MAX), -65536);
        assert_eq!(fixed_div(1 << 16, 0), i32::MAX);
        assert_eq!(fixed_div(-1, 0), i32::MIN);
        assert_eq!(fixed_div(0, 0), i32::MAX);
        assert_eq!(fixed_div(0, -5), 0);
        assert_eq!(fixed_div(1 << 16, 3 << 16), 21845);
        assert_eq!(fixed_div(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fixed_div(i32::MAX, 0x20000), 1073741823);
        assert_eq!(fixed_div(i32::MAX, 0x1FFFF), i32::MAX);
        assert_eq!(slope_div(0, 100), 2048);
        assert_eq!(slope_div(0x20000000, 0x40000000), 0);
        assert_eq!(point_to_angle2(0, 0, 1 << 16, 0), 0);
        assert_eq!(point_to_angle2(0, 0, 0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, -(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, 0, -(1 << 16)), 0xC0000000);
        assert_eq!(point_to_angle2(0, 0, 100, 0), 0x20000000);
        assert_eq!(aprox_distance(3 << 16, 4 << 16), 360448);
        let mut b = clear_box();
        add_to_box(&mut b, 5, 5);
        assert_eq!(b, [i32::MIN, 5, 5, i32::MIN]);
        assert_eq!(finecosine(0), finesine(2048));
        assert_eq!(&RNDTABLE[..4], &[0, 8, 109, 220]);
    }
}
