// Fixed-point math, angles and the angle tables (chapter 02).
use crate::tables::{TANTOANGLE, TANTOSINE};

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

#[inline(always)]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline(always)]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline(always)]
pub fn finesine(i: usize) -> Fixed {
    unsafe { *TANTOSINE.get_unchecked(4096 + i) }
}
#[inline(always)]
pub fn finecosine(i: usize) -> Fixed {
    unsafe { *TANTOSINE.get_unchecked(4096 + 2048 + i) }
}
/// tangent entry i; i may run past 4095 into the sine table.
#[inline(always)]
pub fn finetangent(i: usize) -> Fixed {
    TANTOSINE[i]
}
#[inline(always)]
pub fn tantoangle(i: usize) -> Angle {
    TANTOANGLE[i]
}

#[inline(always)]
pub fn fine(a: Angle) -> usize {
    (a >> ANGLETOFINESHIFT) as usize
}

pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return SLOPERANGE as usize;
    }
    let ans = (num.wrapping_shl(3)) / (den >> 8);
    if ans <= SLOPERANGE as u32 { ans as usize } else { SLOPERANGE as usize }
}

/// Angle from (x1,y1) to (x2,y2) (chapter 02 §5).
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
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
                ANG90.wrapping_sub(1).wrapping_sub(tantoangle(slope_div(x as u32, y as u32)))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                tantoangle(slope_div(y as u32, x as u32)).wrapping_neg()
            } else {
                ANG270.wrapping_add(tantoangle(slope_div(x as u32, y as u32)))
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(tantoangle(slope_div(y as u32, x as u32)))
            } else {
                ANG90.wrapping_add(tantoangle(slope_div(x as u32, y as u32)))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(tantoangle(slope_div(y as u32, x as u32)))
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(tantoangle(slope_div(x as u32, y as u32)))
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

#[derive(Clone)]
pub struct Rng {
    pub game: u8,
    pub display: u8,
}
