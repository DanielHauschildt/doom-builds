//! Texture and flat numbers (chapter 03 §4.2–4.4).
use super::wad::{name_to_string, rd_i16, rd_i32, Wad};
use super::Game;

#[derive(Clone, Debug)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    /// lump of the patch, None if missing
    pub lump: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct TexDef {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

#[derive(Clone, Debug, Default)]
pub struct TextureDefs {
    pub textures: Vec<TexDef>,
}

impl TextureDefs {
    pub fn load(wad: &Wad) -> Result<TextureDefs, String> {
        let pnames = wad.get("PNAMES").ok_or("W_GetNumForName: PNAMES not found!")?;
        let np = rd_i32(pnames, 0).max(0) as usize;
        let mut patchlookup = Vec::with_capacity(np);
        for i in 0..np {
            let o = 4 + i * 8;
            if o + 8 > pnames.len() {
                break;
            }
            patchlookup.push(wad.check_raw(&pnames[o..o + 8]));
        }
        let mut textures = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let Some(d) = wad.get(lname) else {
                if lname == "TEXTURE1" {
                    return Err("W_GetNumForName: TEXTURE1 not found!".into());
                }
                continue;
            };
            let n = rd_i32(d, 0).max(0) as usize;
            for i in 0..n {
                let off = rd_i32(d, 4 + i * 4);
                if off < 0 || off as usize > d.len() {
                    return Err("R_InitTextures: bad texture directory".into());
                }
                let o = off as usize;
                let name = name_to_string(&d[o..(o + 8).min(d.len())]);
                let width = rd_i16(d, o + 12) as i32;
                let height = rd_i16(d, o + 14) as i32;
                let pc = rd_i16(d, o + 20).max(0) as usize;
                let mut patches = Vec::with_capacity(pc);
                for p in 0..pc {
                    let po = o + 22 + p * 10;
                    if po + 6 > d.len() {
                        break;
                    }
                    let px = rd_i16(d, po) as i32;
                    let py = rd_i16(d, po + 2) as i32;
                    let pn = rd_i16(d, po + 4) as i32;
                    let lump = if pn >= 0 && (pn as usize) < patchlookup.len() { patchlookup[pn as usize] } else { None };
                    if lump.is_none() {
                        return Err(format!("R_InitTextures: Missing patch in texture {}", name));
                    }
                    patches.push(TexPatch { originx: px, originy: py, lump });
                }
                textures.push(TexDef { name, width, height, patches });
            }
        }
        Ok(TextureDefs { textures })
    }

    pub fn check_num(&self, name: &str) -> i32 {
        if name.starts_with('-') {
            return 0;
        }
        let up: String = name.chars().take(8).collect::<String>().to_ascii_uppercase();
        for (i, t) in self.textures.iter().enumerate() {
            if t.name.to_ascii_uppercase() == up {
                return i as i32;
            }
        }
        -1
    }
}

impl Game {
    pub fn check_texture_num_for_name(&self, name: &str) -> i32 {
        self.tex.check_num(name)
    }

    pub fn texture_num_for_name(&self, name: &str) -> i32 {
        let i = self.tex.check_num(name);
        if i < 0 {
            super::mobj::fatal_error(format!("R_TextureNumForName: {} not found", name));
        }
        i
    }

    pub fn flat_num_for_name(&self, name: &str) -> i32 {
        match self.wad.check(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => super::mobj::fatal_error(format!("R_FlatNumForName: {} not found", name)),
        }
    }

    /// Height of a texture in fixed point.
    pub fn texture_height(&self, t: i32) -> i32 {
        match self.tex.textures.get(t as usize) {
            Some(d) => d.height << 16,
            None => 0,
        }
    }
}
