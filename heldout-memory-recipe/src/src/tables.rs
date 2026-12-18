#![allow(dead_code)]
use crate::defs::*;
use std::sync::OnceLock;

pub struct Tables {
    pub finesine: Vec<Fixed>,     // 10240 entries; finecosine = finesine[2048..]
    pub finetangent: Vec<Fixed>,  // 4096
    pub tantoangle: Vec<Angle>,   // 2049
}

static TABLES: OnceLock<Tables> = OnceLock::new();

pub fn tables() -> &'static Tables {
    TABLES.get_or_init(|| {
        // Reproduces id's original generator (r_main.c R_InitTables /
        // R_InitPointToAngle, "#if 0"'d in the GPL release): PI = 3.141592657,
        // `float a, fv, f`, `int t`.  This yields the exact vanilla tables
        // (e.g. finetangent[0] = -170910304, tantoangle[2048] = 536870912).
        const PI: f64 = 3.141592657;
        let mut finesine = Vec::with_capacity(10240);
        for i in 0..10240 {
            let a = ((i as f64 + 0.5) * PI * 2.0 / 8192.0) as f32;
            finesine.push((65536.0 * (a as f64).sin()) as i32);
        }
        let mut finetangent = Vec::with_capacity(4096);
        for i in 0..4096 {
            let a = ((i as f64 - 2048.0 + 0.5) * PI * 2.0 / 8192.0) as f32;
            let fv = (65536.0 * (a as f64).tan()) as f32;
            finetangent.push(fv as i32);
        }
        let mut tantoangle = Vec::with_capacity(2049);
        for i in 0..=2048 {
            let f = (((i as f32 / 2048.0f32) as f64).atan() / (PI * 2.0)) as f32;
            let t = (4294967296.0f32 * f) as i32;
            tantoangle.push(t as u32);
        }
        Tables { finesine, finetangent, tantoangle }
    })
}

#[inline]
pub fn finesine(i: usize) -> Fixed { tables().finesine[i] }
#[inline]
pub fn finecosine(i: usize) -> Fixed { tables().finesine[i + 2048] }
#[inline]
pub fn finetangent(i: usize) -> Fixed { tables().finetangent[i] }
#[inline]
pub fn tantoangle(i: usize) -> Angle { tables().tantoangle[i] }

#[inline]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> FRACBITS) as Fixed
}

#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        (((a as i64) << 16) / b as i64) as Fixed
    }
}

pub const SLOPERANGE: u32 = 2048;
pub fn slope_div(num: u32, den: u32) -> u32 {
    if den < 512 {
        return SLOPERANGE;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE { ans } else { SLOPERANGE }
}

/// R_PointToAngle relative to an origin
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                tantoangle(slope_div(y as u32, x as u32) as usize)
            } else {
                ANG90.wrapping_sub(1).wrapping_sub(tantoangle(slope_div(x as u32, y as u32) as usize))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(tantoangle(slope_div(y as u32, x as u32) as usize))
            } else {
                ANG270.wrapping_add(tantoangle(slope_div(x as u32, y as u32) as usize))
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(tantoangle(slope_div(y as u32, x as u32) as usize))
            } else {
                ANG90.wrapping_add(tantoangle(slope_div(x as u32, y as u32) as usize))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(tantoangle(slope_div(y as u32, x as u32) as usize))
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(tantoangle(slope_div(x as u32, y as u32) as usize))
            }
        }
    }
}

pub static RNDTABLE: [u8; 256] = [
    0, 8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66,
    74, 21, 211, 47, 80, 242, 154, 27, 205, 128, 161, 89, 77, 36,
    95, 110, 85, 48, 212, 140, 211, 249, 22, 79, 200, 50, 28, 188,
    52, 140, 202, 120, 68, 145, 62, 70, 184, 190, 91, 197, 152, 224,
    149, 104, 25, 178, 252, 182, 202, 182, 141, 197, 4, 81, 181, 242,
    145, 42, 39, 227, 156, 198, 225, 193, 219, 93, 122, 175, 249, 0,
    175, 143, 70, 239, 46, 246, 163, 53, 163, 109, 168, 135, 2, 235,
    25, 92, 20, 145, 138, 77, 69, 166, 78, 176, 173, 212, 166, 113,
    94, 161, 41, 50, 239, 49, 111, 164, 70, 60, 2, 37, 171, 75,
    136, 156, 11, 56, 42, 146, 138, 229, 73, 146, 77, 61, 98, 196,
    135, 106, 63, 197, 195, 86, 96, 203, 113, 101, 170, 247, 181, 113,
    80, 250, 108, 7, 255, 237, 129, 226, 79, 107, 112, 166, 103, 241,
    24, 223, 239, 120, 198, 58, 60, 82, 128, 3, 184, 66, 143, 224,
    145, 224, 81, 206, 163, 45, 63, 90, 168, 114, 59, 33, 159, 95,
    28, 139, 123, 98, 125, 196, 15, 70, 194, 253, 54, 14, 109, 226,
    71, 17, 161, 93, 186, 87, 244, 138, 20, 52, 123, 251, 26, 36,
    17, 46, 52, 231, 232, 76, 31, 221, 84, 37, 216, 165, 212, 106,
    197, 242, 98, 43, 39, 175, 254, 145, 190, 84, 118, 222, 187, 136,
    120, 163, 236, 249,
];
