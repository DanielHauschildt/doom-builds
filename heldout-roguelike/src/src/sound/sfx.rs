//! Sound lumps (chapter 11 §6.1, chapter 13 decision 14).

pub struct SfxData {
    /// the played samples, signed 16-bit (unsigned byte − 128, × 256). Empty for an invalid lump.
    pub samples: Vec<i16>,
    pub rate: u32,
}

impl SfxData {
    pub fn decode(lump: &[u8]) -> SfxData {
        let invalid = SfxData { samples: Vec::new(), rate: 11025 };
        if lump.len() < 8 {
            return invalid;
        }
        let format = u16::from_le_bytes([lump[0], lump[1]]);
        let rate = u16::from_le_bytes([lump[2], lump[3]]) as u32;
        let c = u32::from_le_bytes([lump[4], lump[5], lump[6], lump[7]]) as usize;
        if format != 3 || c > lump.len() - 8 || c <= 48 {
            return invalid;
        }
        let bytes = &lump[8 + 16..8 + c - 16];
        let samples = bytes.iter().map(|&b| ((b as i32 - 128) << 8) as i16).collect();
        SfxData { samples, rate: if rate == 0 { 11025 } else { rate } }
    }

    /// The samples at another rate: linear interpolation going up, averaging over the covered span going down.
    pub fn resample(&self, out_rate: u32) -> Vec<i16> {
        let src = &self.samples;
        if src.is_empty() {
            return Vec::new();
        }
        if out_rate == self.rate {
            return src.clone();
        }
        let ratio = self.rate as f64 / out_rate as f64;
        let n = ((src.len() as f64) / ratio).floor().max(1.0) as usize;
        let mut out = Vec::with_capacity(n);
        let at = |i: isize| -> f64 { src[i.clamp(0, src.len() as isize - 1) as usize] as f64 };
        for j in 0..n {
            let t = j as f64 * ratio;
            let v = if ratio <= 1.0 {
                let i = t.floor();
                let f = t - i;
                at(i as isize) * (1.0 - f) + at(i as isize + 1) * f
            } else {
                // box filter over [t, t + ratio)
                let a = t.floor() as isize;
                let b = (t + ratio).ceil() as isize;
                let mut sum = 0.0;
                let mut wsum = 0.0;
                for k in a..b {
                    let lo = (k as f64).max(t);
                    let hi = ((k + 1) as f64).min(t + ratio);
                    let wgt = hi - lo;
                    if wgt > 0.0 {
                        sum += at(k) * wgt;
                        wsum += wgt;
                    }
                }
                if wsum > 0.0 { sum / wsum } else { 0.0 }
            };
            out.push(v.round().clamp(-32768.0, 32767.0) as i16);
        }
        out
    }
}
