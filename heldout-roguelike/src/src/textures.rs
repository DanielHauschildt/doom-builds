//! Texture and flat directories (chapter 03 §4.2-4.4). Composition into columns is done by the renderer.
use crate::wad::*;

#[derive(Clone)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    /// lump number of the patch, None if missing
    pub lump: Option<usize>,
}

#[derive(Clone)]
pub struct TextureDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

#[derive(Clone, Default)]
pub struct Textures {
    pub defs: Vec<TextureDef>,
    pub firstflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub numspritelumps: usize,
}

impl Textures {
    pub fn load(wad: &Wad) -> Textures {
        let pnames = wad.lump_by_name("PNAMES").unwrap_or_else(|| crate::fatal("no PNAMES"));
        let np = rd32(pnames, 0) as usize;
        let mut patchlookup = Vec::with_capacity(np);
        for i in 0..np {
            let n = name_from_bytes(&pnames[4 + i * 8..4 + i * 8 + 8]);
            patchlookup.push(wad.check_num(&name_str(&n)));
        }
        let mut defs = Vec::new();
        for tname in ["TEXTURE1", "TEXTURE2"] {
            let Some(t) = wad.lump_by_name(tname) else { continue };
            let n = rd32(t, 0) as usize;
            for i in 0..n {
                let off = rd32(t, 4 + i * 4) as usize;
                if off > t.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let d = &t[off..];
                let name = name_from_bytes(&d[0..8]);
                let width = rd16(d, 12);
                let height = rd16(d, 14);
                let pc = rd16(d, 20).max(0) as usize;
                let mut patches = Vec::with_capacity(pc);
                for p in 0..pc {
                    let o = 22 + p * 10;
                    let pi = rd16(d, o + 4);
                    let lump = if pi >= 0 && (pi as usize) < patchlookup.len() { patchlookup[pi as usize] } else { None };
                    if lump.is_none() {
                        crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push(TexPatch { originx: rd16(d, o), originy: rd16(d, o + 2), lump });
                }
                defs.push(TextureDef { name, width, height, patches });
            }
        }
        let firstflat = wad.get_num("F_START") + 1;
        let lastflat = wad.get_num("F_END");
        let firstspritelump = wad.get_num("S_START") + 1;
        let lastsprite = wad.get_num("S_END");
        Textures {
            defs,
            firstflat,
            numflats: lastflat - firstflat,
            firstspritelump,
            numspritelumps: lastsprite - firstspritelump,
        }
    }

    /// Texture number for a side name (chapter 03 §4.3). None if unknown.
    pub fn check_texture(&self, name: &[u8; 8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        self.defs.iter().position(|d| &d.name == name).map(|i| i as i32)
    }
    pub fn texture_num(&self, name: &[u8; 8]) -> i32 {
        match self.check_texture(name) {
            Some(n) => n,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(name))),
        }
    }
    pub fn flat_num(&self, wad: &Wad, name: &str) -> i32 {
        match wad.check_num(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }
}
