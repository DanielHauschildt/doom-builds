//! Fixed point arithmetic, trigonometry lookups and the random number table.
pub use crate::trig::{FINESINE, FINETANGENT, TANTOANGLE};

pub const FU: i32 = 1 << 16;
pub const FRACBITS: i32 = 16;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xc000_0000;
pub const ANGSHIFT: u32 = 19;
pub const FINEMASK: usize = 8191;

#[inline(always)]
pub fn fmul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline(always)]
pub fn fdiv(a: i32, b: i32) -> i32 {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        (((a as i64) << 16) / b as i64) as i32
    }
}

/// Sine / cosine of a fine angle (0..8191).
#[inline(always)]
pub fn fsin(a: usize) -> i32 {
    FINESINE[a]
}
#[inline(always)]
pub fn fcos(a: usize) -> i32 {
    FINESINE[a + 2048]
}
/// Index for `fsin`/`fcos` from a binary angle.
#[inline(always)]
pub fn fa(a: u32) -> usize {
    (a >> ANGSHIFT) as usize
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return 2048;
    }
    (((num << 3) / (den >> 8)) as usize).min(2048)
}

pub fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let t = |a: i32, b: i32| TANTOANGLE[slope_div(a as u32, b as u32)];
    if x >= 0 {
        if y >= 0 {
            if x > y { t(y, x) } else { (ANG90 - 1).wrapping_sub(t(x, y)) }
        } else {
            y = y.wrapping_neg();
            if x > y { 0u32.wrapping_sub(t(y, x)) } else { ANG270.wrapping_add(t(x, y)) }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y { (ANG180 - 1).wrapping_sub(t(y, x)) } else { ANG90.wrapping_add(t(x, y)) }
        } else {
            y = y.wrapping_neg();
            if x > y { ANG180.wrapping_add(t(y, x)) } else { (ANG270 - 1).wrapping_sub(t(x, y)) }
        }
    }
}

pub fn aprox_distance(dx: i32, dy: i32) -> i32 {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx + dy - (dx >> 1) } else { dx + dy - (dy >> 1) }
}

pub static RNDTABLE: [u8; 256] = [
    0, 8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66, 74, 21, 211, 47, 80, 242, 154, 27, 205, 128, 161,
    89, 77, 36, 95, 110, 85, 48, 212, 140, 211, 249, 22, 79, 200, 50, 28, 188, 52, 140, 202, 120, 68, 145, 62, 70, 184,
    190, 91, 197, 152, 224, 149, 104, 25, 178, 252, 182, 202, 182, 141, 197, 4, 81, 181, 242, 145, 42, 39, 227, 156,
    198, 225, 193, 219, 93, 122, 175, 249, 0, 175, 143, 70, 239, 46, 246, 163, 53, 163, 109, 168, 135, 2, 235, 25, 92,
    20, 145, 138, 77, 69, 166, 78, 176, 173, 212, 166, 113, 94, 161, 41, 50, 239, 49, 111, 164, 70, 60, 2, 37, 171, 75,
    136, 156, 11, 56, 42, 146, 138, 229, 73, 146, 77, 61, 98, 196, 135, 106, 63, 197, 195, 86, 96, 203, 113, 101, 170,
    247, 181, 113, 80, 250, 108, 7, 255, 237, 129, 226, 79, 107, 112, 166, 103, 241, 24, 223, 239, 120, 198, 58, 60,
    82, 128, 3, 184, 66, 143, 224, 145, 224, 81, 206, 163, 45, 63, 90, 168, 114, 59, 33, 159, 95, 28, 139, 123, 98,
    125, 196, 15, 70, 194, 253, 54, 14, 109, 226, 71, 17, 161, 93, 186, 87, 244, 138, 20, 52, 123, 251, 26, 36, 17, 46,
    52, 231, 232, 76, 31, 221, 84, 37, 216, 165, 212, 106, 197, 242, 98, 43, 39, 175, 254, 145, 190, 84, 118, 222, 187,
    136, 120, 163, 236, 249,
];
