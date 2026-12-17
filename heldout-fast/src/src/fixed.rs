use crate::tables::{FINESINE, FINETANGENT, TANTOANGLE};

pub type Fixed = i32;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << 16;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEMASK: usize = 8191;

#[inline(always)]
pub fn fmul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline(always)]
pub fn fdiv(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        (((a as i64) << 16) / b as i64) as i32
    }
}

#[inline(always)]
pub fn finesine(i: usize) -> Fixed { FINESINE[i] }
#[inline(always)]
pub fn finecosine(i: usize) -> Fixed { FINESINE[i + 2048] }
/// tangent table index with the original's read-past-end behaviour (sine follows tangent)
#[inline(always)]
pub fn finetangent(i: usize) -> Fixed {
    if i < 4096 { FINETANGENT[i] } else { FINESINE[i - 4096] }
}

#[inline(always)]
fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 { return 2048; }
    let ans = (num << 3) / (den >> 8);
    if ans <= 2048 { ans as usize } else { 2048 }
}

pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> u32 {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 { return 0; }
    if x >= 0 {
        if y >= 0 {
            if x > y { TANTOANGLE[slope_div(y as u32, x as u32)] }
            else { ANG90.wrapping_sub(1).wrapping_sub(TANTOANGLE[slope_div(x as u32, y as u32)]) }
        } else {
            y = y.wrapping_neg();
            if x > y { TANTOANGLE[slope_div(y as u32, x as u32)].wrapping_neg() }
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

#[inline(always)]
pub fn approx_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx.wrapping_add(dy).wrapping_sub(dx >> 1) } else { dx.wrapping_add(dy).wrapping_sub(dy >> 1) }
}

// bounding box indices
pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;
