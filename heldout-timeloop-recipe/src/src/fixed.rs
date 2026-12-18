//! Fixed-point arithmetic, angles and the angle tables (chapter 02).
use crate::tables::{FINESINE, FINETANGENT, TANTOANGLE};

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
pub const SLOPERANGE: u32 = 2048;

#[inline]
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fixed_div(a: i32, b: i32) -> i32 {
    // spec: size of a (abs, lowest stays lowest) >> 14 compared as signed with size of b (signed)
    let sa = a.wrapping_abs();
    let sb = b.wrapping_abs();
    if (sa >> 14) >= sb {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        if b == 0 {
            // only possible when a is the lowest number: (sa>>14) negative < 0
            panic!("fixed_div: lowest number divided by 0");
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline]
pub fn finesine(i: usize) -> i32 { FINESINE[i] }
#[inline]
pub fn finecosine(i: usize) -> i32 { FINESINE[i + 2048] }
#[inline]
pub fn sin_a(a: Angle) -> i32 { FINESINE[(a >> ANGLETOFINESHIFT) as usize] }
#[inline]
pub fn cos_a(a: Angle) -> i32 { FINESINE[(a >> ANGLETOFINESHIFT) as usize + 2048] }

/// Tangent table entry, reading past the end into the sine table (chapter 02 §4).
#[inline]
pub fn finetangent(i: i64) -> i32 {
    if i < 0 {
        // before the start: undefined region; clamp
        FINETANGENT[0]
    } else if (i as usize) < 4096 {
        FINETANGENT[i as usize]
    } else {
        let k = i as usize - 4096;
        if k < FINESINE.len() { FINESINE[k] } else { 0 }
    }
}

#[inline]
pub fn tantoangle(i: usize) -> u32 { TANTOANGLE[i] }

#[inline]
pub fn slope_div(num: u32, den: u32) -> u32 {
    if den < 512 {
        return SLOPERANGE;
    }
    let ans = (num.wrapping_shl(3)) / (den >> 8);
    if ans <= SLOPERANGE { ans } else { SLOPERANGE }
}

/// Angle from (x1,y1) to (x2,y2) (chapter 02 §5).
pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> Angle {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                TANTOANGLE[slope_div(y as u32, x as u32) as usize]
            } else {
                (ANG90 - 1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32) as usize])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32) as usize])
            } else {
                ANG270.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32) as usize])
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                (ANG180 - 1).wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32) as usize])
            } else {
                ANG90.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32) as usize])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(TANTOANGLE[slope_div(y as u32, x as u32) as usize])
            } else {
                (ANG270 - 1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32) as usize])
            }
        }
    }
}

/// Approximate distance (chapter 02 §6).
#[inline]
pub fn approx_distance(dx: i32, dy: i32) -> i32 {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Random {
    pub rndindex: usize,
    pub prndindex: usize,
}

impl Random {
    pub fn new() -> Self { Random { rndindex: 0, prndindex: 0 } }
    /// Game sequence draw.
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        crate::tables::RNDTABLE[self.prndindex] as i32
    }
    /// Display sequence draw.
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        crate::tables::RNDTABLE[self.rndindex] as i32
    }
    pub fn clear(&mut self) { self.rndindex = 0; self.prndindex = 0; }
}
