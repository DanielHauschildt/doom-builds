//! Fixed-point math, angles, distance and random numbers (chapter 02).
#![allow(dead_code)]
use crate::data::{ARCTANGENT, SINE, TANGENT, RANDOM};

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

#[inline]
pub fn fmul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fdiv(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        return if (a ^ b) < 0 { i32::MIN } else { i32::MAX };
    }
    if b == 0 {
        crate::fatal("fixed-point division of the lowest number by 0");
    }
    (((a as i64) << 16) / b as i64) as i32
}

#[inline]
pub fn finesine(i: usize) -> i32 { SINE[i] }
#[inline]
pub fn finecosine(i: usize) -> i32 { SINE[i + 2048] }
/// sine of an angle (table index of the angle)
#[inline]
pub fn sin_a(a: Angle) -> i32 { SINE[(a >> 19) as usize] }
#[inline]
pub fn cos_a(a: Angle) -> i32 { SINE[(a >> 19) as usize + 2048] }
/// tangent table read with the original's overreach into the sine table
pub fn finetangent(i: i64) -> i32 {
    if i >= 0 && i < 4096 { TANGENT[i as usize] }
    else if i >= 4096 && i < 4096 + 10240 { SINE[(i - 4096) as usize] }
    else if i < 0 && i >= -10240 { 0 } else { 0 }
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        2048
    } else {
        let ans = (num.wrapping_mul(8)) / (den >> 8);
        if ans <= 2048 { ans as usize } else { 2048 }
    }
}

/// Angle from point 1 to point 2 (chapter 02 §5).
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let x = x2.wrapping_sub(x1);
    let y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                ARCTANGENT[slope_div(y as u32, x as u32)]
            } else {
                ANG90.wrapping_sub(1).wrapping_sub(ARCTANGENT[slope_div(x as u32, y as u32)])
            }
        } else {
            let y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(ARCTANGENT[slope_div(y as u32, x as u32)])
            } else {
                ANG270.wrapping_add(ARCTANGENT[slope_div(x as u32, y as u32)])
            }
        }
    } else {
        let x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(ARCTANGENT[slope_div(y as u32, x as u32)])
            } else {
                ANG90.wrapping_add(ARCTANGENT[slope_div(x as u32, y as u32)])
            }
        } else {
            let y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(ARCTANGENT[slope_div(y as u32, x as u32)])
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(ARCTANGENT[slope_div(x as u32, y as u32)])
            }
        }
    }
}

/// Approximate distance (chapter 02 §6).
pub fn approx_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Rng {
    pub prnd: usize,
    pub rnd: usize,
}

impl Rng {
    /// game sequence
    pub fn p(&mut self) -> i32 {
        self.prnd = (self.prnd + 1) & 0xff;
        RANDOM[self.prnd] as i32
    }
    /// display sequence
    pub fn m(&mut self) -> i32 {
        self.rnd = (self.rnd + 1) & 0xff;
        RANDOM[self.rnd] as i32
    }
    pub fn clear(&mut self) {
        self.prnd = 0;
        self.rnd = 0;
    }
    /// spread: (first - second) << n
    pub fn spread(&mut self, n: u32) -> i32 {
        let a = self.p();
        let b = self.p();
        (a - b) << n
    }
}
