//! Fixed point numbers, angles and the trigonometric tables.

pub type Fixed = i32;
pub type Angle = u32;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: Fixed = 1 << FRACBITS;

pub const ANG45: Angle = 0x2000_0000;
pub const ANG90: Angle = 0x4000_0000;
pub const ANG180: Angle = 0x8000_0000;
pub const ANG270: Angle = 0xc000_0000;
pub const ANG1: Angle = ANG45 / 45;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEANGLES: usize = 8192;
pub const FINEMASK: usize = FINEANGLES - 1;
pub const SLOPERANGE: i32 = 2048;

#[inline]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> FRACBITS) as Fixed
}

#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.unsigned_abs() >> 14) >= b.unsigned_abs() {
        if (a ^ b) < 0 {
            i32::MIN
        } else {
            i32::MAX
        }
    } else {
        (((a as i64) << FRACBITS) / b as i64) as Fixed
    }
}

pub struct Tables {
    pub finesine: Vec<Fixed>, // 10240 entries; finecosine = finesine[i + 2048]
    pub finetangent: Vec<Fixed>,
    pub tantoangle: Vec<Angle>,
}

fn build_tables() -> Tables {
    use std::f64::consts::PI;
    let finesine = (0..FINEANGLES * 5 / 4)
        .map(|i| ((i as f64 + 0.5) * 2.0 * PI / FINEANGLES as f64).sin() * 65536.0)
        .map(|v| v as i32)
        .collect();
    let finetangent = (0..FINEANGLES / 2)
        .map(|i| (((i as f64) - 2048.0 + 0.5) * PI / 4096.0).tan() * 65536.0)
        .map(|v| v as i32)
        .collect();
    let tantoangle = (0..=SLOPERANGE as usize)
        .map(|i| ((i as f64 / 2048.0).atan() / (2.0 * PI) * 4294967296.0) as u64 as u32)
        .collect();
    Tables { finesine, finetangent, tantoangle }
}

static TABLES: std::sync::OnceLock<Tables> = std::sync::OnceLock::new();

#[inline]
pub fn tables() -> &'static Tables {
    TABLES.get_or_init(build_tables)
}

#[inline]
pub fn finesine(i: usize) -> Fixed {
    tables().finesine[i]
}
#[inline]
pub fn finecosine(i: usize) -> Fixed {
    tables().finesine[i + FINEANGLES / 4]
}
#[inline]
pub fn finetangent(i: usize) -> Fixed {
    tables().finetangent[i]
}
#[inline]
pub fn fine(a: Angle) -> usize {
    (a >> ANGLETOFINESHIFT) as usize
}

#[inline]
pub fn slope_div(num: u32, den: u32) -> u32 {
    if den < 512 {
        return SLOPERANGE as u32;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE as u32 {
        ans
    } else {
        SLOPERANGE as u32
    }
}

/// R_PointToAngle2: the angle of the vector from (x1,y1) to (x2,y2).
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let t = &tables().tantoangle;
    if x >= 0 {
        if y >= 0 {
            if x > y {
                t[slope_div(y as u32, x as u32) as usize]
            } else {
                (ANG90 - 1).wrapping_sub(t[slope_div(x as u32, y as u32) as usize])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                t[slope_div(y as u32, x as u32) as usize].wrapping_neg()
            } else {
                ANG270.wrapping_add(t[slope_div(x as u32, y as u32) as usize])
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                (ANG180 - 1).wrapping_sub(t[slope_div(y as u32, x as u32) as usize])
            } else {
                ANG90.wrapping_add(t[slope_div(x as u32, y as u32) as usize])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(t[slope_div(y as u32, x as u32) as usize])
            } else {
                (ANG270 - 1).wrapping_sub(t[slope_div(x as u32, y as u32) as usize])
            }
        }
    }
}

/// P_AproxDistance
#[inline]
pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}
