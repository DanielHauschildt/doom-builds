//! Fixed-point arithmetic, angles, tables, random numbers (chapter 02).
use crate::data::tables::{ARCTAN, RANDOM, SINE, TANGENT};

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
    // chapter 02 §3
    let aa = (a.wrapping_abs()) >> 14;
    let bb = b.wrapping_abs();
    if aa >= bb {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline]
pub fn finesine(i: usize) -> Fixed { SINE[i] }
#[inline]
pub fn finecosine(i: usize) -> Fixed { SINE[i + 2048] }
#[inline]
pub fn fine(a: Angle) -> usize { (a >> ANGLETOFINESHIFT) as usize }
/// Tangent table with the sine table following it (reads past the end).
#[inline]
pub fn finetangent(i: i32) -> Fixed {
    if i < 0 { 0 } else if (i as usize) < 4096 { TANGENT[i as usize] } else { SINE[(i - 4096) as usize] }
}

pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 { return 2048; }
    let ans = (num << 3) / (den >> 8);
    if ans <= 2048 { ans as usize } else { 2048 }
}

/// chapter 02 §5 (relative form).
pub fn point_to_angle(mut x: Fixed, mut y: Fixed) -> Angle {
    if x == 0 && y == 0 { return 0; }
    if x >= 0 {
        if y >= 0 {
            if x > y { ARCTAN[slope_div(y as u32, x as u32)] }
            else { ANG90.wrapping_sub(1).wrapping_sub(ARCTAN[slope_div(x as u32, y as u32)]) }
        } else {
            y = y.wrapping_neg();
            if x > y { 0u32.wrapping_sub(ARCTAN[slope_div(y as u32, x as u32)]) }
            else { ANG270.wrapping_add(ARCTAN[slope_div(x as u32, y as u32)]) }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y { ANG180.wrapping_sub(1).wrapping_sub(ARCTAN[slope_div(y as u32, x as u32)]) }
            else { ANG90.wrapping_add(ARCTAN[slope_div(x as u32, y as u32)]) }
        } else {
            y = y.wrapping_neg();
            if x > y { ANG180.wrapping_add(ARCTAN[slope_div(y as u32, x as u32)]) }
            else { ANG270.wrapping_sub(1).wrapping_sub(ARCTAN[slope_div(x as u32, y as u32)]) }
        }
    }
}

pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    point_to_angle(x2.wrapping_sub(x1), y2.wrapping_sub(y1))
}

/// chapter 02 §6
pub fn approx_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx.wrapping_add(dy).wrapping_sub(dx >> 1) } else { dx.wrapping_add(dy).wrapping_sub(dy >> 1) }
}

#[derive(Clone, Default)]
pub struct Rng { pub prnd: usize, pub rnd: usize }
impl Rng {
    /// game draw
    pub fn p(&mut self) -> i32 { self.prnd = (self.prnd + 1) & 255; RANDOM[self.prnd] as i32 }
    /// display draw
    pub fn m(&mut self) -> i32 { self.rnd = (self.rnd + 1) & 255; RANDOM[self.rnd] as i32 }
    pub fn clear(&mut self) { self.prnd = 0; self.rnd = 0; }
    /// spread n: (first - second) << n
    pub fn spread(&mut self, n: u32) -> i32 { let a = self.p(); let b = self.p(); (a - b) << n }
}
