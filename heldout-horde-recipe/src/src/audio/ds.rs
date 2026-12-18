//! Sound lumps `DS…` (chapter 11 §6.1, decision 14).

/// A decoded sound: unsigned 8-bit mono samples (128 = silence), already trimmed.
#[derive(Debug, Clone)]
pub struct SfxData {
    pub rate: u32,
    pub samples: Vec<u8>,
}

/// Header check of §6.1. Returns (rate, count) for a valid lump.
pub fn check(lump: &[u8]) -> Option<(u32, usize)> {
    if lump.len() < 8 {
        return None;
    }
    let fmt = u16::from_le_bytes([lump[0], lump[1]]);
    let rate = u16::from_le_bytes([lump[2], lump[3]]) as u32;
    let c = u32::from_le_bytes([lump[4], lump[5], lump[6], lump[7]]) as usize;
    if fmt != 3 || c > lump.len() - 8 || c <= 48 {
        return None;
    }
    Some((rate, c))
}

pub fn is_valid(lump: &[u8]) -> bool {
    check(lump).is_some()
}

/// Decode a lump; the first and last 16 sample bytes are not played. None = invalid (silent).
pub fn decode(lump: &[u8]) -> Option<SfxData> {
    let (rate, c) = check(lump)?;
    let s = &lump[8..8 + c];
    Some(SfxData { rate: rate.max(1), samples: s[16..c - 16].to_vec() })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lump(fmt: u16, rate: u16, c: u32, n: usize) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&fmt.to_le_bytes());
        v.extend_from_slice(&rate.to_le_bytes());
        v.extend_from_slice(&c.to_le_bytes());
        v.extend((0..n).map(|i| i as u8));
        v
    }
    #[test]
    fn validity() {
        assert!(decode(&lump(3, 11025, 49, 49)).is_some());
        assert!(decode(&lump(3, 11025, 48, 48)).is_none());
        assert!(decode(&lump(3, 11025, 60, 59)).is_none());
        assert!(decode(&lump(2, 11025, 60, 60)).is_none());
        assert!(decode(&[3, 0, 0]).is_none());
        let d = decode(&lump(3, 22050, 100, 120)).unwrap();
        assert_eq!(d.samples.len(), 68);
        assert_eq!(d.samples[0], 16);
        assert_eq!(d.rate, 22050);
    }
}
