//! Names and numbers of textures and flats (chapter 03 §4.3, §4.4). The pictures themselves are built by the renderer.
use crate::wad::*;

#[derive(Clone, Default)]
pub struct TextureDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    /// (originx, originy, patch number in PNAMES)
    pub patches: Vec<(i32, i32, i32)>,
}

#[derive(Clone, Default)]
pub struct Assets {
    pub textures: Vec<TextureDef>,
    /// PNAMES, as lump numbers (None if missing)
    pub patch_lumps: Vec<Option<usize>>,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
    pub sky_flat: i32,
    /// names of all lumps, for flat lookups by name
    pub lump_names: Vec<[u8; 8]>,
}

impl Assets {
    pub fn load(wad: &Wad) -> Assets {
        let mut a = Assets::default();
        // PNAMES
        let pn = wad.lump_by_name("PNAMES");
        let n = rd_i32(pn, 0).max(0) as usize;
        for i in 0..n {
            let nm = &pn[4 + i * 8..4 + i * 8 + 8];
            a.patch_lumps.push(wad.check_num(&name_str(nm)));
        }
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let Some(li) = wad.check_num(tl) else { continue };
            let b = wad.lump(li);
            let count = rd_i32(b, 0).max(0) as usize;
            for i in 0..count {
                let off = rd_i32(b, 4 + i * 4) as usize;
                if off > b.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let mut name = [0u8; 8];
                name.copy_from_slice(&b[off..off + 8]);
                let name = name_key(&name);
                let width = rd_i16(b, off + 12) as i32;
                let height = rd_i16(b, off + 14) as i32;
                let np = rd_i16(b, off + 20) as i32;
                let mut patches = Vec::new();
                for p in 0..np.max(0) as usize {
                    let po = off + 22 + p * 10;
                    patches.push((rd_i16(b, po) as i32, rd_i16(b, po + 2) as i32, rd_i16(b, po + 4) as i32));
                }
                a.textures.push(TextureDef { name, width, height, patches });
            }
        }
        a.firstflat = wad.get_num("F_START") + 1;
        a.lastflat = wad.get_num("F_END") - 1;
        a.numflats = a.lastflat + 1 - a.firstflat;
        a.firstspritelump = wad.get_num("S_START") + 1;
        a.lastspritelump = wad.get_num("S_END") - 1;
        a.lump_names = wad.lumps.iter().map(|l| l.name).collect();
        a.sky_flat = a.flat_num_for_name(b"F_SKY1");
        a
    }

    /// Texture number for a name (8 bytes); "-" means 0. Unknown is fatal.
    pub fn texture_num_for_name(&self, name: &[u8]) -> i32 {
        if name[0] == b'-' {
            return 0;
        }
        self.check_texture(name).unwrap_or_else(|| fatal(&format!("R_TextureNumForName: {} not found", name_str(name))))
    }
    pub fn check_texture(&self, name: &[u8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        let k = name_key(name);
        self.textures.iter().position(|t| t.name == k).map(|i| i as i32)
    }

    /// Flat number for a name: last lump with the name, minus firstflat (may be outside the range).
    pub fn flat_num_for_name(&self, name: &[u8]) -> i32 {
        let k = name_key(name);
        match self.lump_names.iter().rposition(|n| *n == k) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", name_str(name))),
        }
    }
    /// lump number of flat n
    pub fn flat_lump(&self, n: i32) -> usize {
        (self.firstflat as i32 + n) as usize
    }
}

