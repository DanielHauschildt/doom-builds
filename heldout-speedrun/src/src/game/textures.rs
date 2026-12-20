//! Wall textures and flats as numbers and names (chapter 03 §4.2 to §4.4).
//! The pictures themselves are put together by the drawing side.
use super::wad::{name_str, rd_i16, rd_i32, Wad};

#[derive(Clone, Debug)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    /// lump number of the patch, None if missing
    pub lump: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct TextureDef {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

#[derive(Clone, Default)]
pub struct Textures {
    pub textures: Vec<TextureDef>,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
}

impl Textures {
    pub fn init(wad: &Wad) -> Textures {
        let mut t = Textures::default();
        // patch names
        let pn = wad.by_name("PNAMES");
        let np = rd_i32(pn, 0).max(0) as usize;
        let mut patchlookup = Vec::with_capacity(np);
        for i in 0..np {
            let o = 4 + i * 8;
            if o + 8 > pn.len() {
                break;
            }
            patchlookup.push(wad.check_num(&name_str(&pn[o..o + 8])));
        }
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let d = match wad.opt(tl) {
                Some(d) => d,
                None => continue,
            };
            let n = rd_i32(d, 0).max(0) as usize;
            for i in 0..n {
                let off = rd_i32(d, 4 + i * 4);
                if off < 0 || off as usize > d.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let o = off as usize;
                let name = name_str(&d[o..o + 8]);
                let width = rd_i16(d, o + 12) as i32;
                let height = rd_i16(d, o + 14) as i32;
                let pc = rd_i16(d, o + 20).max(0) as usize;
                let mut patches = Vec::new();
                for p in 0..pc {
                    let po = o + 22 + p * 10;
                    let pnum = rd_i16(d, po + 4);
                    let lump = if pnum >= 0 { patchlookup.get(pnum as usize).copied().flatten() } else { None };
                    patches.push(TexPatch { originx: rd_i16(d, po) as i32, originy: rd_i16(d, po + 2) as i32, lump });
                }
                t.textures.push(TextureDef { name, width, height, patches });
            }
        }
        for tex in &t.textures {
            for p in &tex.patches {
                if p.lump.is_none() {
                    crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", tex.name));
                }
            }
        }
        t.firstflat = wad.get_num("F_START") + 1;
        t.lastflat = wad.get_num("F_END") - 1;
        t.numflats = t.lastflat + 1 - t.firstflat;
        t.firstspritelump = wad.get_num("S_START") + 1;
        t.lastspritelump = wad.get_num("S_END") - 1;
        t
    }

    /// Texture number for a name; "-" is 0. None if unknown.
    pub fn check_texture(&self, name: &str) -> Option<i32> {
        if name.starts_with('-') {
            return Some(0);
        }
        let up = name.to_ascii_uppercase();
        let up: String = up.chars().take(8).collect();
        self.textures.iter().position(|t| t.name.to_ascii_uppercase() == up).map(|i| i as i32)
    }

    pub fn texture_num(&self, name: &str) -> i32 {
        match self.check_texture(name) {
            Some(i) => i,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", name)),
        }
    }

    pub fn flat_num(&self, wad: &Wad, name: &str) -> i32 {
        match wad.check_num(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }

    pub fn height(&self, tex: i32) -> i32 {
        self.textures.get(tex as usize).map(|t| t.height).unwrap_or(0)
    }
}
