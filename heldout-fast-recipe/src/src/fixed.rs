// Fixed-point math, angles, tables (chapter 02).
use crate::data::{ARCTAN, SINE, TANGENT};

pub type Fixed = i32;
pub type Angle = u32;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << 16;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEMASK: usize = 8191;
pub const SLOPERANGE: u32 = 2048;

#[inline(always)]
pub fn fmul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline(always)]
pub fn fdiv(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        if b == 0 {
            crate::fatal("fixed division by zero");
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline(always)]
pub fn finesine(i: usize) -> Fixed { unsafe { *SINE.get_unchecked(i) } }
#[inline(always)]
pub fn finecosine(i: usize) -> Fixed { unsafe { *SINE.get_unchecked(i + 2048) } }
#[inline(always)]
pub fn sin_a(a: Angle) -> Fixed { finesine((a >> ANGLETOFINESHIFT) as usize) }
#[inline(always)]
pub fn cos_a(a: Angle) -> Fixed { finecosine((a >> ANGLETOFINESHIFT) as usize) }
/// Tangent table read with the overflow into the sine table (chapter 02 §4).
#[inline(always)]
pub fn finetangent(i: usize) -> Fixed {
    if i < 4096 { TANGENT[i] } else { SINE[i - 4096] }
}

#[inline(always)]
fn slope_div(num: u32, den: u32) -> u32 {
    if den < 512 {
        return SLOPERANGE;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE { ans } else { SLOPERANGE }
}

#[inline(always)]
fn tantoangle(i: u32) -> u32 { ARCTAN[i as usize] }

/// Angle from (x1,y1) to (x2,y2) (chapter 02 §5).
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let x = x2.wrapping_sub(x1);
    let y = y2.wrapping_sub(y1);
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
            let y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(tantoangle(slope_div(y as u32, x as u32)))
            } else {
                ANG270.wrapping_add(tantoangle(slope_div(x as u32, y as u32)))
            }
        }
    } else {
        let x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(tantoangle(slope_div(y as u32, x as u32)))
            } else {
                ANG90.wrapping_add(tantoangle(slope_div(x as u32, y as u32)))
            }
        } else {
            let y = y.wrapping_neg();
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

pub struct Rng {
    pub prndindex: usize,
    pub rndindex: usize,
}

impl Rng {
    pub const fn new() -> Self { Rng { prndindex: 0, rndindex: 0 } }
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        crate::data::RNDTABLE[self.prndindex] as i32
    }
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        crate::data::RNDTABLE[self.rndindex] as i32
    }
    pub fn clear(&mut self) {
        self.prndindex = 0;
        self.rndindex = 0;
    }
    /// Spread n: (first - second) << n
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }
}
