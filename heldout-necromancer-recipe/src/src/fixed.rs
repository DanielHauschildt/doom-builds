//! Fixed-point math, angles, distance and the random sequences (chapter 02).
pub use crate::data::tables::*;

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

#[inline]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        if b == 0 {
            // only reachable when a is the lowest number (abs stays negative)
            eprintln!("fixed_div: division of the lowest number by zero");
            std::process::exit(1);
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline]
pub fn finesine(i: usize) -> Fixed { FINESINE[i] }
#[inline]
pub fn finecosine(i: usize) -> Fixed { FINESINE[i + 2048] }
#[inline]
pub fn fineidx(a: Angle) -> usize { (a >> ANGLETOFINESHIFT) as usize }

/// Sine table that reads past its ends into the tangent table (chapter 02 §4).
pub fn sine_ext(i: i64) -> Fixed {
    if i >= 0 { if (i as usize) < FINESINE.len() { FINESINE[i as usize] } else { 0 } }
    else { let k = 4096 + i; if k >= 0 { FINETANGENT[k as usize] } else { 0 } }
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 { return 2048; }
    let ans = num.wrapping_shl(3) / (den >> 8);
    if ans <= 2048 { ans as usize } else { 2048 }
}

/// Angle from (x1,y1) to (x2,y2) (chapter 02 §5).
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 { return 0; }
    if x >= 0 {
        if y >= 0 {
            if x > y { TANTOANGLE[slope_div(y as u32, x as u32)] }
            else { ANG90.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32)]) }
        } else {
            y = y.wrapping_neg();
            if x > y { 0u32.wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32)]) }
            else { ANG270.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32)]) }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y { ANG180.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(y as u32, x as u32)]) }
            else { ANG90.wrapping_add(TANTOANGLE[slope_div(x as u32, y as u32)]) }
        } else {
            y = y.wrapping_neg();
            if x > y { ANG180.wrapping_add(TANTOANGLE[slope_div(y as u32, x as u32)]) }
            else { ANG270.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32)]) }
        }
    }
}

/// Approximate distance (chapter 02 §6).
pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx.wrapping_add(dy).wrapping_sub(dx >> 1) } else { dx.wrapping_add(dy).wrapping_sub(dy >> 1) }
}

#[derive(Clone, Default)]
pub struct Rng {
    pub prndindex: usize,
    pub rndindex: usize,
}
impl Rng {
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }
    pub fn clear(&mut self) { self.prndindex = 0; self.rndindex = 0; }
    /// spread: (first - second) shifted
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }
}
