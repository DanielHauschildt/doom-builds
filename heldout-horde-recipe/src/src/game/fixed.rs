//! Fixed-point math, angles, tables, random numbers (chapter 02).
use super::json::Json;
use std::sync::OnceLock;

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
pub fn fmul(a: Fixed, b: Fixed) -> Fixed {
    (((a as i64) * (b as i64)) >> 16) as i32
}

#[inline]
pub fn fdiv(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        // note: abs of i32::MIN stays MIN (negative) -> >>14 negative
        if (a ^ b) < 0 {
            i32::MIN
        } else {
            i32::MAX
        }
    } else {
        if b == 0 {
            // only reachable when a == i32::MIN (abs negative): fatal in the original
            return i32::MIN;
        }
        (((a as i64) << 16) / (b as i64)) as i32
    }
}

pub struct Tables {
    pub sine: Vec<i32>,    // 10240
    pub tangent: Vec<i32>, // 4096
    pub atan: Vec<u32>,    // 2049
    pub rnd: Vec<u8>,      // 256
    pub gamma: Vec<Vec<u8>>,
}

static TABLES: OnceLock<Tables> = OnceLock::new();

pub fn tables() -> &'static Tables {
    TABLES.get_or_init(|| {
        let load = |s: &str| -> Vec<i64> { Json::parse(s).get("data").arr().iter().map(|v| v.i()).collect() };
        let sine: Vec<i32> = load(include_str!("../../data/sine.json")).into_iter().map(|v| v as i32).collect();
        let tangent: Vec<i32> = load(include_str!("../../data/tangent.json")).into_iter().map(|v| v as i32).collect();
        let atan: Vec<u32> = load(include_str!("../../data/arctangent.json")).into_iter().map(|v| v as u32).collect();
        let rnd: Vec<u8> = load(include_str!("../../data/random.json")).into_iter().map(|v| v as u8).collect();
        let g = Json::parse(include_str!("../../data/gamma.json"));
        let gamma = g.get("data").arr().iter().map(|r| r.arr().iter().map(|v| v.i() as u8).collect()).collect();
        assert_eq!(sine.len(), 10240);
        assert_eq!(tangent.len(), 4096);
        assert_eq!(atan.len(), 2049);
        Tables { sine, tangent, atan, rnd, gamma }
    })
}

#[inline]
pub fn finesine(i: usize) -> Fixed {
    tables().sine[i]
}
#[inline]
pub fn finecosine(i: usize) -> Fixed {
    tables().sine[i + 2048]
}
/// sine entry that may be negative index (reads into tangent table) or past the end
pub fn finesine_any(i: i64) -> Fixed {
    let t = tables();
    if i < 0 {
        t.tangent[(4096 + i) as usize]
    } else if (i as usize) < t.sine.len() {
        t.sine[i as usize]
    } else {
        0
    }
}
/// tangent entry with overflow into the sine table
pub fn finetangent(i: i64) -> Fixed {
    let t = tables();
    if i < 4096 {
        if i < 0 {
            0
        } else {
            t.tangent[i as usize]
        }
    } else {
        t.sine[(i - 4096) as usize]
    }
}

#[inline]
pub fn fine(a: Angle) -> usize {
    (a >> ANGLETOFINESHIFT) as usize
}

/// Approximate distance (chapter 02 §6)
pub fn approx_dist(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        2048
    } else {
        let ans = (num.wrapping_shl(3)) / (den >> 8);
        if ans <= 2048 {
            ans as usize
        } else {
            2048
        }
    }
}

/// Angle from (x1,y1) to (x2,y2) (chapter 02 §5)
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    let at = &tables().atan;
    if x >= 0 {
        if y >= 0 {
            if x > y {
                at[slope_div(y as u32, x as u32)]
            } else {
                ANG90.wrapping_sub(1).wrapping_sub(at[slope_div(x as u32, y as u32)])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                0u32.wrapping_sub(at[slope_div(y as u32, x as u32)])
            } else {
                ANG270.wrapping_add(at[slope_div(x as u32, y as u32)])
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                ANG180.wrapping_sub(1).wrapping_sub(at[slope_div(y as u32, x as u32)])
            } else {
                ANG90.wrapping_add(at[slope_div(x as u32, y as u32)])
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(at[slope_div(y as u32, x as u32)])
            } else {
                ANG270.wrapping_sub(1).wrapping_sub(at[slope_div(x as u32, y as u32)])
            }
        }
    }
}

/// Random number sequences (chapter 02 §9)
#[derive(Clone, Default)]
pub struct Rng {
    pub prnd: usize,
    pub rnd: usize,
}

impl Rng {
    #[inline]
    pub fn p(&mut self) -> i32 {
        self.prnd = (self.prnd + 1) & 0xff;
        tables().rnd[self.prnd] as i32
    }
    #[inline]
    pub fn m(&mut self) -> i32 {
        self.rnd = (self.rnd + 1) & 0xff;
        tables().rnd[self.rnd] as i32
    }
    pub fn clear(&mut self) {
        self.prnd = 0;
        self.rnd = 0;
    }
    /// spread: (first - second)
    #[inline]
    pub fn sub(&mut self) -> i32 {
        let a = self.p();
        let b = self.p();
        a - b
    }
}
