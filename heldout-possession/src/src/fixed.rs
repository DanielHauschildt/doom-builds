//! Fixed-point math, angle tables and random numbers (chapter 02).
use crate::json;
use std::sync::OnceLock;

pub type Fixed = i32;
pub type Angle = u32;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: Fixed = 1 << 16;
pub const ANG45: Angle = 0x2000_0000;
pub const ANG90: Angle = 0x4000_0000;
pub const ANG180: Angle = 0x8000_0000;
pub const ANG270: Angle = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEANGLES: usize = 8192;
pub const FINEMASK: usize = FINEANGLES - 1;
pub const SLOPERANGE: i32 = 2048;

/// Fixed-point multiplication: a*b/65536 rounded down, low 32 bits.
#[inline]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

/// Fixed-point division with the overflow rule of chapter 02 §3.
#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        // b != 0 here unless a == i32::MIN && b == 0 (fatal in original)
        if b == 0 {
            eprintln!("fixed_div: division by zero");
            std::process::exit(1);
        }
        (((a as i64) << 16) / b as i64) as i32
    }
}

pub struct Tables {
    /// sine (10240) entries; finecosine(i) = finesine[i + 2048]
    pub finesine: Vec<Fixed>,
    pub finetangent: Vec<Fixed>,
    pub tantoangle: Vec<Angle>,
    pub rndtable: Vec<u8>,
    pub gammatable: Vec<Vec<u8>>,
}

static TABLES: OnceLock<Tables> = OnceLock::new();

pub fn tables() -> &'static Tables {
    TABLES.get_or_init(|| {
        let ld = |s: &str| -> Vec<i64> {
            json::parse(s).get("data").arr().iter().map(|v| v.i()).collect()
        };
        let finesine: Vec<Fixed> = ld(include_str!("../data/sine.json")).iter().map(|&v| v as i32).collect();
        let finetangent: Vec<Fixed> = ld(include_str!("../data/tangent.json")).iter().map(|&v| v as i32).collect();
        let tantoangle: Vec<Angle> = ld(include_str!("../data/arctangent.json")).iter().map(|&v| v as u32).collect();
        let rndtable: Vec<u8> = ld(include_str!("../data/random.json")).iter().map(|&v| v as u8).collect();
        let g = json::parse(include_str!("../data/gamma.json"));
        let gammatable = g.get("data").arr().iter().map(|row| row.arr().iter().map(|v| v.i() as u8).collect()).collect();
        assert_eq!(finesine.len(), 10240);
        assert_eq!(finetangent.len(), 4096);
        assert_eq!(tantoangle.len(), 2049);
        Tables { finesine, finetangent, tantoangle, rndtable, gammatable }
    })
}

#[inline]
pub fn finesine(i: usize) -> Fixed {
    tables().finesine[i]
}
#[inline]
pub fn finecosine(i: usize) -> Fixed {
    tables().finesine[i + 2048]
}
/// Tangent entry with the original's overrun into the sine table (ch02 §4).
#[inline]
pub fn finetangent(i: i32) -> Fixed {
    let t = tables();
    if i < 0 {
        // before the start: unspecified; clamp
        t.finetangent[0]
    } else if (i as usize) < 4096 {
        t.finetangent[i as usize]
    } else {
        t.finesine[i as usize - 4096]
    }
}
#[inline]
pub fn tantoangle(i: usize) -> Angle {
    tables().tantoangle[i]
}
#[inline]
pub fn fine(a: Angle) -> usize {
    (a >> ANGLETOFINESHIFT) as usize
}

/// Slope-to-angle helper (ch02 §5 partial angle).
#[inline]
pub fn slope_div(num: u32, den: u32) -> usize {
    if den < 512 {
        SLOPERANGE as usize
    } else {
        let ans = (num.wrapping_shl(3)) / (den >> 8);
        if ans <= SLOPERANGE as u32 { ans as usize } else { SLOPERANGE as usize }
    }
}

/// Angle from (x1,y1) to (x2,y2) (ch02 §5).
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

/// Approximate distance (ch02 §6).
pub fn approx_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}

/// The two random sequences (ch02 §9).
#[derive(Clone, Copy, Debug, Default)]
pub struct Rng {
    pub prndindex: usize,
    pub rndindex: usize,
}

impl Rng {
    /// A draw from the game sequence.
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        tables().rndtable[self.prndindex] as i32
    }
    /// A display draw.
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        tables().rndtable[self.rndindex] as i32
    }
    /// Spread n: (first - second) << n
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }
    pub fn clear(&mut self) {
        self.prndindex = 0;
        self.rndindex = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angles() {
        assert_eq!(point_to_angle2(0, 0, 0, 100 << 16), 0x3FFF_FFFF);
        assert_eq!(point_to_angle2(0, 0, -(100 << 16), 0), 0x7FFF_FFFF);
        assert_eq!(point_to_angle2(0, 0, 100 << 16, 0), 0);
        assert_eq!(point_to_angle2(0, 0, 0, -(100 << 16)), 0xC000_0000);
        assert_eq!(fixed_mul(-1, 1), -1);
        let mut r = Rng::default();
        assert_eq!(r.p_random(), 8);
    }
}
