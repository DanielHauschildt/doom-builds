//! Fixed point math, binary angles, trig tables and the game random number generator.

use std::sync::OnceLock;

pub type Fixed = i32;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << FRACBITS;

pub type Angle = u32;
pub const ANG45: Angle = 0x2000_0000;
pub const ANG90: Angle = 0x4000_0000;
pub const ANG180: Angle = 0x8000_0000;
pub const ANG270: Angle = 0xc000_0000;
pub const ANG1: Angle = ANG45 / 45;

pub const FINEANGLES: usize = 8192;
#[allow(dead_code)]
pub const FINEMASK: usize = FINEANGLES - 1;
pub const ANGLETOFINESHIFT: u32 = 19;
const SLOPERANGE: i32 = 2048;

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
    pub finesine: Vec<Fixed>, // 5*FINEANGLES/4
    pub tantoangle: Vec<Angle>,
}

static TABLES: OnceLock<Tables> = OnceLock::new();

pub fn tables() -> &'static Tables {
    TABLES.get_or_init(|| {
        let n = 5 * FINEANGLES / 4;
        let mut finesine = Vec::with_capacity(n);
        for i in 0..n {
            let a = (i as f64 + 0.5) * std::f64::consts::PI * 2.0 / FINEANGLES as f64;
            finesine.push((a.sin() * 65536.0) as Fixed);
        }
        let mut tantoangle = Vec::with_capacity(SLOPERANGE as usize + 1);
        for i in 0..=SLOPERANGE {
            let f = (i as f64 / SLOPERANGE as f64).atan() / (std::f64::consts::PI * 2.0);
            tantoangle.push((f * 4294967296.0) as u32);
        }
        Tables { finesine, tantoangle }
    })
}

#[inline]
pub fn fine_sine(a: Angle) -> Fixed {
    tables().finesine[(a >> ANGLETOFINESHIFT) as usize]
}
#[inline]
pub fn fine_cosine(a: Angle) -> Fixed {
    tables().finesine[(a >> ANGLETOFINESHIFT) as usize + FINEANGLES / 4]
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        return SLOPERANGE as usize;
    }
    let ans = ((num as u64) << 3) / ((den >> 8) as u64);
    (ans.min(SLOPERANGE as u64)) as usize
}

/// Angle of the vector (dx,dy), like R_PointToAngle2.
pub fn point_to_angle(dx: Fixed, dy: Fixed) -> Angle {
    let t = &tables().tantoangle;
    let (mut x, mut y) = (dx, dy);
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                t[slope_div(y as u32, x as u32)]
            } else {
                ANG90.wrapping_sub(1).wrapping_sub(t[slope_div(x as u32, y as u32)])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                t[slope_div(y as u32, x as u32)].wrapping_neg()
            } else {
                ANG270.wrapping_add(t[slope_div(x as u32, y as u32)])
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(t[slope_div(y as u32, x as u32)])
            } else {
                ANG90.wrapping_add(t[slope_div(x as u32, y as u32)])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(t[slope_div(y as u32, x as u32)])
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(t[slope_div(x as u32, y as u32)])
            }
        }
    }
}

/// Approximate distance, like P_AproxDistance.
pub fn approx_dist(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx + dy - (dx >> 1)
    } else {
        dx + dy - (dy >> 1)
    }
}

/// Exact-ish integer distance (used by the kart rules).
pub fn dist(dx: Fixed, dy: Fixed) -> Fixed {
    let d = ((dx as f64).powi(2) + (dy as f64).powi(2)).sqrt();
    d as Fixed
}

/// Signed angle difference b - a in the range -ANG180..ANG180 as i32.
#[inline]
pub fn angle_diff(a: Angle, b: Angle) -> i32 {
    b.wrapping_sub(a) as i32
}

/// The deterministic game random number table (256 entries).
#[derive(Clone, Debug)]
pub struct Rng {
    pub prnd: usize,
    pub mrnd: usize,
}

static RNDTABLE: OnceLock<[u8; 256]> = OnceLock::new();

fn rndtable() -> &'static [u8; 256] {
    RNDTABLE.get_or_init(|| {
        // A fixed shuffle of 0..255 (deterministic, generated once).
        let mut t = [0u8; 256];
        for (i, v) in t.iter_mut().enumerate() {
            *v = i as u8;
        }
        let mut s: u32 = 0x1d872b41;
        for i in (1..256).rev() {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let j = (s % (i as u32 + 1)) as usize;
            t.swap(i, j);
        }
        t
    })
}

impl Rng {
    pub fn new() -> Rng {
        Rng { prnd: 0, mrnd: 0 }
    }
    /// Game-logic random number 0..255.
    pub fn p(&mut self) -> i32 {
        self.prnd = (self.prnd + 1) & 0xff;
        rndtable()[self.prnd] as i32
    }
    /// Signed spread (P_Random() - P_Random()).
    pub fn sub(&mut self) -> i32 {
        let a = self.p();
        let b = self.p();
        a - b
    }
}

/// Non-game random (menus, effects outside the simulation).
#[allow(dead_code)]
pub fn m_random(state: &mut u32) -> i32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*state >> 16) & 0xff) as i32
}
