//! Drawing: the 640 × 400 picture of views 1 to 3, made of color numbers. No SDL here.
pub mod camera;
pub mod png;
pub mod seen;
pub mod view;

pub const SW: usize = 640;
pub const SH: usize = 400;
pub const VIEW_H: usize = 336;

pub struct Frame {
    pub px: Vec<u8>,
}

impl Frame {
    pub fn new() -> Frame {
        Frame { px: vec![0; SW * SH] }
    }
    pub fn clear(&mut self) {
        self.px.fill(0);
    }
    /// RGB of the whole picture with palette and gamma (chapter 09 §1.3).
    pub fn to_rgb(&self, playpal: &[u8], palette: usize, gamma: usize) -> Vec<u8> {
        let pal = &playpal[(palette * 768).min(playpal.len().saturating_sub(768))..];
        let curve = &crate::data::GAMMA[gamma.min(4)];
        let mut lut = [[0u8; 3]; 256];
        for c in 0..256 {
            for k in 0..3 {
                lut[c][k] = curve[pal[c * 3 + k] as usize] & 0xfc;
            }
        }
        let mut out = Vec::with_capacity(SW * SH * 3);
        for &p in &self.px {
            out.extend_from_slice(&lut[p as usize]);
        }
        out
    }
}
