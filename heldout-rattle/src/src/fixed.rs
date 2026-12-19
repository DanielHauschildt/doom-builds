// Fixed-point math, angles, distance, random numbers (chapter 02).
use crate::tables::*;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 65536;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEMASK: usize = 8191;
pub const SLOPERANGE: u32 = 2048;
pub const MAXINT: i32 = 0x7fff_ffff;
pub const MININT: i32 = -0x8000_0000;

#[inline]
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

pub fn fixed_div(a: i32, b: i32) -> i32 {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        return if (a ^ b) < 0 { MININT } else { MAXINT };
    }
    if b == 0 {
        crate::fatal("fixed_div: division by zero");
    }
    (((a as i64) << 16) / (b as i64)) as i32
}

#[inline]
pub fn finesine(i: usize) -> i32 {
    FINESINE[i]
}
#[inline]
pub fn finecosine(i: usize) -> i32 {
    FINESINE[i + 2048]
}
/// Tangent table, read past its end into the sine table (chapter 02 §4).
#[inline]
pub fn finetangent(i: i64) -> i32 {
    if i < 0 {
        0
    } else if i < 4096 {
        FINETANGENT[i as usize]
    } else if i < 4096 + 10240 {
        FINESINE[(i - 4096) as usize]
    } else {
        0
    }
}
#[inline]
pub fn fine_of(a: u32) -> usize {
    (a >> ANGLETOFINESHIFT) as usize
}

pub fn slope_div(num: u32, den: u32) -> u32 {
    if den < 512 {
        return SLOPERANGE;
    }
    let ans = num.wrapping_shl(3) / (den >> 8);
    if ans <= SLOPERANGE { ans } else { SLOPERANGE }
}

pub fn point_to_angle(x: i32, y: i32) -> u32 {
    let mut x = x;
    let mut y = y;
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                TANTOANGLE[slope_div(y as u32, x as u32) as usize]
            } else {
                ANG90.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32) as usize])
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
                ANG180.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32) as usize])
            } else {
                ANG90.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32) as usize])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(TANTOANGLE[slope_div(y as u32, x as u32) as usize])
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32) as usize])
            }
        }
    }
}

pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    point_to_angle(x2.wrapping_sub(x1), y2.wrapping_sub(y1))
}

pub fn approx_distance(dx: i32, dy: i32) -> i32 {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

pub struct Rng {
    pub prnd: usize,
    pub rnd: usize,
}

impl Rng {
    pub fn new() -> Rng {
        Rng { prnd: 0, rnd: 0 }
    }
    /// Game sequence.
    pub fn p(&mut self) -> i32 {
        self.prnd = (self.prnd + 1) & 0xff;
        RNDTABLE[self.prnd] as i32
    }
    /// Display sequence.
    pub fn m(&mut self) -> i32 {
        self.rnd = (self.rnd + 1) & 0xff;
        RNDTABLE[self.rnd] as i32
    }
    pub fn clear(&mut self) {
        self.prnd = 0;
        self.rnd = 0;
    }
    /// Spread: (first - second) << n
    pub fn sub_random(&mut self) -> i32 {
        let a = self.p();
        let b = self.p();
        a - b
    }
}
