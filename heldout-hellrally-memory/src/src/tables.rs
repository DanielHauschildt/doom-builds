//! Fixed point math, trigonometric tables and the random table.
pub type Fixed = i32;
pub type Angle = u32;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << 16;
pub const FINEANGLES: usize = 8192;
pub const FINEMASK: usize = FINEANGLES - 1;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xc000_0000;
pub const SLOPERANGE: i32 = 2048;
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;

#[inline]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}
#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.unsigned_abs() >> 14) >= b.unsigned_abs() {
        if (a ^ b) < 0 { MININT } else { MAXINT }
    } else {
        (((a as i64) << 16) / b as i64) as i32
    }
}

pub struct Tables {
    pub finesine: Vec<Fixed>, // 10240
    pub finetangent: Vec<Fixed>,
    pub tantoangle: Vec<Angle>,
}

impl Tables {
    pub fn new() -> Tables {
        use std::f64::consts::PI;
        let mut finesine = Vec::with_capacity(10240);
        for i in 0..10240 {
            let a = (i as f64 + 0.5) * 2.0 * PI / 8192.0;
            finesine.push((a.sin() * 65536.0) as i32);
        }
        let mut finetangent = Vec::with_capacity(4096);
        for i in 0..4096 {
            let a = (i as f64 - 2048.0 + 0.5) * PI / 4096.0;
            let t = a.tan() * 65536.0;
            finetangent.push(t as i32);
        }
        let mut tantoangle = Vec::with_capacity(2049);
        for i in 0..=2048 {
            let a = (i as f64 / 2048.0).atan();
            tantoangle.push((a / (2.0 * PI) * 4294967296.0) as u32);
        }
        Tables { finesine, finetangent, tantoangle }
    }
    #[inline]
    pub fn sin(&self, fine: usize) -> Fixed {
        self.finesine[fine & FINEMASK]
    }
    #[inline]
    pub fn cos(&self, fine: usize) -> Fixed {
        self.finesine[(fine & FINEMASK) + 2048]
    }
    #[inline]
    pub fn sin_a(&self, a: Angle) -> Fixed {
        self.finesine[(a >> ANGLETOFINESHIFT) as usize]
    }
    #[inline]
    pub fn cos_a(&self, a: Angle) -> Fixed {
        self.finesine[(a >> ANGLETOFINESHIFT) as usize + 2048]
    }
    fn slope_div(num: u32, den: u32) -> usize {
        if den < 512 {
            return SLOPERANGE as usize;
        }
        let ans = (num << 3) / (den >> 8);
        if ans <= SLOPERANGE as u32 { ans as usize } else { SLOPERANGE as usize }
    }
    /// R_PointToAngle2 from (x1,y1) to (x2,y2)
    pub fn point_to_angle(&self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
        let mut x = x2.wrapping_sub(x1);
        let mut y = y2.wrapping_sub(y1);
        if x == 0 && y == 0 {
            return 0;
        }
        let ta = &self.tantoangle;
        if x >= 0 {
            if y >= 0 {
                if x > y {
                    ta[Self::slope_div(y as u32, x as u32)]
                } else {
                    ANG90.wrapping_sub(1).wrapping_sub(ta[Self::slope_div(x as u32, y as u32)])
                }
            } else {
                y = y.wrapping_neg();
                if x > y {
                    0u32.wrapping_sub(ta[Self::slope_div(y as u32, x as u32)])
                } else {
                    ANG270.wrapping_add(ta[Self::slope_div(x as u32, y as u32)])
                }
            }
        } else {
            x = x.wrapping_neg();
            if y >= 0 {
                if x > y {
                    ANG180.wrapping_sub(1).wrapping_sub(ta[Self::slope_div(y as u32, x as u32)])
                } else {
                    ANG90.wrapping_add(ta[Self::slope_div(x as u32, y as u32)])
                }
            } else {
                y = y.wrapping_neg();
                if x > y {
                    ANG180.wrapping_add(ta[Self::slope_div(y as u32, x as u32)])
                } else {
                    ANG270.wrapping_sub(1).wrapping_sub(ta[Self::slope_div(x as u32, y as u32)])
                }
            }
        }
    }
}

/// P_AproxDistance
pub fn approx_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx.wrapping_add(dy).wrapping_sub(dx >> 1) } else { dx.wrapping_add(dy).wrapping_sub(dy >> 1) }
}

pub const RNDTABLE: [u8; 256] = [
    0, 8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66, 74, 21, 211, 47, 80, 242, 154, 27, 205, 128, 161, 89, 77, 36,
    95, 110, 85, 48, 212, 140, 211, 249, 22, 79, 200, 50, 28, 188, 52, 140, 202, 120, 68, 145, 62, 70, 184, 190, 91, 197, 152,
    224, 149, 104, 25, 178, 252, 182, 202, 182, 141, 197, 4, 81, 181, 242, 145, 42, 39, 227, 156, 198, 225, 193, 219, 93, 122,
    175, 249, 0, 175, 143, 70, 239, 46, 246, 163, 53, 163, 109, 168, 135, 2, 235, 25, 92, 20, 145, 138, 77, 69, 166, 78, 176,
    173, 212, 166, 113, 94, 161, 41, 50, 239, 49, 111, 164, 70, 60, 2, 37, 171, 75, 136, 156, 11, 56, 42, 146, 138, 229, 73,
    146, 77, 61, 98, 196, 135, 106, 63, 197, 195, 86, 96, 203, 113, 101, 170, 247, 181, 113, 80, 250, 108, 7, 255, 237, 129,
    226, 79, 107, 112, 166, 103, 241, 24, 223, 239, 120, 198, 58, 60, 82, 128, 3, 184, 66, 143, 224, 145, 224, 81, 206, 163,
    45, 63, 90, 168, 114, 59, 33, 159, 95, 28, 139, 123, 98, 125, 196, 15, 70, 194, 253, 54, 14, 109, 226, 71, 17, 161, 93,
    186, 87, 244, 138, 20, 52, 123, 251, 26, 36, 17, 46, 52, 231, 232, 76, 31, 221, 84, 37, 216, 165, 212, 106, 197, 242, 98,
    43, 39, 175, 254, 145, 190, 84, 118, 222, 187, 136, 120, 163, 236, 249,
];

#[derive(Clone, Default)]
pub struct Rng {
    pub prndindex: usize,
    pub rndindex: usize,
}
impl Rng {
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }
    pub fn clear(&mut self) {
        self.prndindex = 0;
        self.rndindex = 0;
    }
}
