//! Fixed-point math, angles, tables and the two random sequences (chapter 02).
use crate::data::{RNDTABLE, TANTOANGLE, TAN_SINE};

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
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;

#[inline(always)]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline(always)]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    // size of a: abs that keeps MININT as MININT
    let aa = a.wrapping_abs();
    let ab = b.wrapping_abs();
    if (aa >> 14) >= ab {
        if (a ^ b) < 0 {
            MININT
        } else {
            MAXINT
        }
    } else {
        if b == 0 {
            // only possible when a is MININT (aa>>14 negative) – fatal in spec
            panic!("fixed_div: MININT / 0");
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

/// sine table entry (index may go negative into the tangent table, or 0..10239)
#[inline(always)]
pub fn finesine(i: usize) -> Fixed {
    TAN_SINE[4096 + i]
}
#[inline(always)]
pub fn finecosine(i: usize) -> Fixed {
    TAN_SINE[4096 + 2048 + i]
}
/// tangent entry i (0..4095), reading past the end goes into the sine table
#[inline(always)]
pub fn finetangent(i: usize) -> Fixed {
    TAN_SINE[i]
}
/// raw access to the combined tangent+sine table at tangent index (can be large)
#[inline(always)]
pub fn tan_raw(i: i64) -> Fixed {
    if i < 0 || i as usize >= TAN_SINE.len() {
        0
    } else {
        TAN_SINE[i as usize]
    }
}
#[inline(always)]
pub fn sin_a(a: Angle) -> Fixed {
    finesine((a >> ANGLETOFINESHIFT) as usize)
}
#[inline(always)]
pub fn cos_a(a: Angle) -> Fixed {
    finecosine((a >> ANGLETOFINESHIFT) as usize)
}

#[inline(always)]
pub fn tantoangle(i: usize) -> Angle {
    TANTOANGLE[i]
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return SLOPERANGE as usize;
    }
    let ans = (num.wrapping_shl(3)) / (den >> 8);
    if ans <= SLOPERANGE as u32 {
        ans as usize
    } else {
        SLOPERANGE as usize
    }
}

/// R_PointToAngle2 (chapter 02 §5)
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
                0u32.wrapping_sub(tantoangle(slope_div(y as u32, x as u32)))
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

/// P_AproxDistance (chapter 02 §6)
pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

/// Distance for drawing walls (chapter 02 §7)
pub fn point_to_dist(vx: Fixed, vy: Fixed, x: Fixed, y: Fixed) -> Fixed {
    let mut dx = x.wrapping_sub(vx).wrapping_abs();
    let mut dy = y.wrapping_sub(vy).wrapping_abs();
    if dx == 0 && dy == 0 {
        return 0;
    }
    if dy > dx {
        std::mem::swap(&mut dx, &mut dy);
    }
    let frac = fixed_div(dy, dx);
    let idx = (frac >> 5) as u32 as usize;
    let angle = tantoangle(idx.min(2048)).wrapping_add(ANG90);
    fixed_div(dx, sin_a(angle))
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Random {
    pub prndindex: u8,
    pub rndindex: u8,
}

impl Random {
    /// game sequence draw
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = self.prndindex.wrapping_add(1);
        RNDTABLE[self.prndindex as usize] as i32
    }
    /// display sequence draw
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = self.rndindex.wrapping_add(1);
        RNDTABLE[self.rndindex as usize] as i32
    }
    pub fn clear(&mut self) {
        self.prndindex = 0;
        self.rndindex = 0;
    }
}
