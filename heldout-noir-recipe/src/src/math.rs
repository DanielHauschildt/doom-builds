// Fixed-point math, angles, distance, random numbers (spec chapter 02).
use crate::tables::{FINESINE, FINETANGENT, TANTOANGLE, RNDTABLE};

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
pub const FINEMASK: usize = FINEANGLES - 1;

#[inline]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    (((a as i64) * (b as i64)) >> 16) as i32
}

#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        if b == 0 {
            crate::fatal("fixed_div: division by zero");
        }
        ((((a as i64) << 16) / (b as i64)) as i64) as i32
    }
}

#[inline]
pub fn finesine(i: usize) -> Fixed { FINESINE[i] }
#[inline]
pub fn finecosine(i: usize) -> Fixed { FINESINE[i + 2048] }
#[inline]
pub fn finetangent(i: usize) -> Fixed { FINETANGENT[i] }
/// Read sine table with the tangent table directly before it (chapter 02 §4).
#[inline]
pub fn sine_ext(i: i64) -> Fixed {
    if i < 0 { FINETANGENT[(4096 + i) as usize] } else { FINESINE[i as usize] }
}
#[inline]
pub fn tangent_ext(i: i64) -> Fixed {
    if i >= 4096 { FINESINE[(i - 4096) as usize] } else { FINETANGENT[i as usize] }
}
#[inline]
pub fn fine(a: Angle) -> usize { (a >> ANGLETOFINESHIFT) as usize }

pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return 2048;
    }
    let ans = (num.wrapping_shl(3)) / (den >> 8);
    if ans <= 2048 { ans as usize } else { 2048 }
}

pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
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
                0u32.wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32)])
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

pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

#[derive(Clone, Default)]
pub struct Rng {
    pub prnd: usize,
    pub rnd: usize,
}
impl Rng {
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prnd = (self.prnd + 1) & 0xff;
        RNDTABLE[self.prnd] as i32
    }
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rnd = (self.rnd + 1) & 0xff;
        RNDTABLE[self.rnd] as i32
    }
    pub fn clear(&mut self) {
        self.prnd = 0;
        self.rnd = 0;
    }
    /// Spread: (first - second) shifted
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }
}

impl Rng {
    pub fn rndindex(&self) -> usize {
        self.rnd
    }
}
