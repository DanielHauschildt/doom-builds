//! Fixed-point numbers, angles and the tables of chapter 02.
#![allow(dead_code)]
use crate::data::{FINESINE, FINETANGENT, TANTOANGLE};

pub type Fixed = i32;
pub type Angle = u32;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << 16;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEANGLES: usize = 8192;
pub const FINEMASK: usize = 8191;
pub const SLOPERANGE: i32 = 2048;

#[inline]
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fixed_div(a: i32, b: i32) -> i32 {
    if (a.unsigned_abs() >> 14) as i64 >= b.unsigned_abs() as i64 && !(b == i32::MIN && false) {
        // compare as signed: abs(a)>>14 >= abs(b); abs of MIN stays MIN (negative)
    }
    let aa = iabs(a);
    let bb = iabs(b);
    if (aa >> 14) >= bb {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        if b == 0 {
            // only reachable when a == MIN (abs negative)
            return if a < 0 { i32::MIN } else { i32::MAX };
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

/// Size of a number: abs with MIN staying MIN.
#[inline]
pub fn iabs(a: i32) -> i32 {
    if a < 0 { a.wrapping_neg() } else { a }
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
pub fn sin_a(a: Angle) -> i32 {
    FINESINE[(a >> ANGLETOFINESHIFT) as usize]
}
#[inline]
pub fn cos_a(a: Angle) -> i32 {
    FINESINE[(a >> ANGLETOFINESHIFT) as usize + 2048]
}
/// Tangent table, reading past its end into the sine table as the original did.
#[inline]
pub fn finetangent(i: i32) -> i32 {
    if i >= 0 && (i as usize) < 4096 {
        FINETANGENT[i as usize]
    } else if i >= 4096 && ((i - 4096) as usize) < FINESINE.len() {
        FINESINE[(i - 4096) as usize]
    } else {
        0
    }
}
#[inline]
pub fn tantoangle(i: usize) -> u32 {
    TANTOANGLE[i]
}

pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return SLOPERANGE as usize;
    }
    let ans = (num.wrapping_shl(3)) / (den >> 8);
    if ans <= SLOPERANGE as u32 { ans as usize } else { SLOPERANGE as usize }
}

/// Angle from (x1,y1) to (x2,y2), chapter 02 §5.
pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> Angle {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                tantoangle(slope_div(y as u32, x as u32))
            } else {
                (ANG90 - 1).wrapping_sub(tantoangle(slope_div(x as u32, y as u32)))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(tantoangle(slope_div(y as u32, x as u32)))
            } else {
                ANG270.wrapping_add(tantoangle(slope_div(x as u32, y as u32)))
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                (ANG180 - 1).wrapping_sub(tantoangle(slope_div(y as u32, x as u32)))
            } else {
                ANG90.wrapping_add(tantoangle(slope_div(x as u32, y as u32)))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(tantoangle(slope_div(y as u32, x as u32)))
            } else {
                (ANG270 - 1).wrapping_sub(tantoangle(slope_div(x as u32, y as u32)))
            }
        }
    }
}

/// Approximate distance, chapter 02 §6.
pub fn approx_distance(dx: i32, dy: i32) -> i32 {
    let dx = iabs(dx);
    let dy = iabs(dy);
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

/// The random sequences of chapter 02 §9.
#[derive(Clone, Default)]
pub struct Rng {
    pub prnd: usize,
    pub rnd: usize,
}
impl Rng {
    pub fn p_random(&mut self) -> i32 {
        self.prnd = (self.prnd + 1) & 0xff;
        crate::data::RNDTABLE[self.prnd] as i32
    }
    pub fn m_random(&mut self) -> i32 {
        self.rnd = (self.rnd + 1) & 0xff;
        crate::data::RNDTABLE[self.rnd] as i32
    }
    pub fn clear(&mut self) {
        self.prnd = 0;
        self.rnd = 0;
    }
    /// Spread n: (first - second) << n
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn div() {
        assert_eq!(fixed_div(0, 0), i32::MAX);
        assert_eq!(fixed_div(-5, 0), i32::MIN);
        assert_eq!(fixed_div(FRACUNIT, 2 * FRACUNIT), FRACUNIT / 2);
        assert_eq!(fixed_mul(-1, 1), -1);
        assert_eq!(point_to_angle2(0, 0, 0, 100 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, -(100 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, 0, -(100 << 16)), 0xC0000000);
    }
}
