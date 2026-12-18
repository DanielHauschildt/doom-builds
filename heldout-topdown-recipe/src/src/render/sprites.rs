//! Sprite tables (chapter 03 §4.5) and picture helpers (chapter 03 §4.1).
use crate::game::data::SPRITE_NAMES;
use crate::game::wad::{rd_i16, rd_i32, Wad};

#[derive(Clone, Copy, Debug, Default)]
pub struct Rot {
    pub lump: usize,
    pub flip: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub rots: [Option<Rot>; 8],
}

#[derive(Clone, Debug, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

/// A decoded picture: width, height, offsets and its columns as (row, pixels) strips.
#[derive(Clone, Debug, Default)]
pub struct Pic {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
    /// for each column: list of (top row, pixels)
    pub cols: Vec<Vec<(i32, Vec<u8>)>>,
}

impl Pic {
    pub fn decode(d: &[u8]) -> Pic {
        if d.len() < 8 {
            return Pic::default();
        }
        let width = rd_i16(d, 0) as i32;
        let height = rd_i16(d, 2) as i32;
        let mut p = Pic {
            width,
            height,
            leftoffset: rd_i16(d, 4) as i32,
            topoffset: rd_i16(d, 6) as i32,
            cols: Vec::with_capacity(width.max(0) as usize),
        };
        for c in 0..width.max(0) as usize {
            let mut strips = Vec::new();
            if 8 + c * 4 + 4 <= d.len() {
                let mut o = rd_i32(d, 8 + c * 4) as usize;
                while o < d.len() && d[o] != 255 {
                    let top = d[o] as i32;
                    let n = *d.get(o + 1).unwrap_or(&0) as usize;
                    let s = (o + 3).min(d.len());
                    let e = (o + 3 + n).min(d.len());
                    strips.push((top, d[s..e].to_vec()));
                    o += n + 4;
                }
            }
            p.cols.push(strips);
        }
        p
    }

    /// Pixel lookup table: for each column, a vector of Option<color> of the picture height.
    pub fn to_dense(&self) -> Vec<Vec<i16>> {
        let h = self.height.max(0) as usize;
        let mut out = vec![vec![-1i16; h]; self.width.max(0) as usize];
        for (c, strips) in self.cols.iter().enumerate() {
            for (top, px) in strips {
                for (i, &v) in px.iter().enumerate() {
                    let r = *top as usize + i;
                    if r < h {
                        out[c][r] = v as i16;
                    }
                }
            }
        }
        out
    }
}

pub fn load_sprites(wad: &Wad) -> Result<Vec<SpriteDef>, String> {
    let s = wad.check("S_START").ok_or("S_START not found")?;
    let e = wad.check("S_END").ok_or("S_END not found")?;
    let mut defs = vec![SpriteDef::default(); SPRITE_NAMES.len()];
    let mut byname = std::collections::HashMap::new();
    for (i, n) in SPRITE_NAMES.iter().enumerate() {
        byname.insert(n.to_string(), i);
    }
    let install = |def: &mut SpriteDef, lump: usize, frame: u8, rot: u8, flip: bool, name: &str| -> Result<(), String> {
        if !(b'A'..=b']').contains(&frame) || !(b'0'..=b'8').contains(&rot) {
            return Err(format!("R_InstallSpriteLump: Bad frame characters in lump {}", name));
        }
        let f = (frame - b'A') as usize;
        if def.frames.len() <= f {
            def.frames.resize(f + 1, SpriteFrame::default());
        }
        let fr = &mut def.frames[f];
        let r = (rot - b'0') as usize;
        if r == 0 {
            fr.rotate = false;
            for k in 0..8 {
                fr.rots[k] = Some(Rot { lump, flip });
            }
        } else {
            fr.rotate = true;
            fr.rots[r - 1] = Some(Rot { lump, flip });
        }
        Ok(())
    };
    for l in s + 1..e {
        let name = wad.lumps[l].name_str().to_ascii_uppercase();
        if name.len() < 6 {
            continue;
        }
        let Some(&si) = byname.get(&name[0..4]) else { continue };
        // a PWAD may replace the picture by full name
        let lump = wad.check(&name).unwrap_or(l);
        let b = name.as_bytes();
        install(&mut defs[si], lump, b[4], b[5], false, &name)?;
        if b.len() >= 8 {
            install(&mut defs[si], l, b[6], b[7], true, &name)?;
        }
    }
    Ok(defs)
}
