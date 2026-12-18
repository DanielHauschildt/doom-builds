//! Texture and flat directories (chapter 03 §4). Column composition lives in the renderer.
use crate::wad::*;

#[derive(Clone)]
pub struct TexPatch { pub originx: i32, pub originy: i32, pub patch: i32 }

#[derive(Clone)]
pub struct TextureDef { pub name: [u8; 8], pub width: i32, pub height: i32, pub patches: Vec<TexPatch> }

#[derive(Default)]
pub struct TextureNames {
    pub textures: Vec<TextureDef>,
    /// lump numbers of PNAMES entries (None if missing)
    pub patch_lumps: Vec<Option<usize>>,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
}

impl TextureNames {
    pub fn load(wad: &Wad) -> TextureNames {
        let mut t = TextureNames::default();
        let pn = wad.lump("PNAMES");
        let n = rd32(pn, 0).max(0) as usize;
        for i in 0..n {
            let name = &pn[4 + i * 8..12 + i * 8];
            t.patch_lumps.push(wad.check_bytes(name));
        }
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let Some(li) = wad.check(tl) else { continue };
            let d = wad.data(li);
            let num = rd32(d, 0).max(0) as usize;
            for i in 0..num {
                let off = rd32(d, 4 + i * 4) as usize;
                if off > d.len() { crate::fatal("R_InitTextures: bad texture directory"); }
                let mut name = [0u8; 8];
                name.copy_from_slice(&d[off..off + 8]);
                let width = rd16(d, off + 12) as i32;
                let height = rd16(d, off + 14) as i32;
                let pc = rd16(d, off + 20) as i32;
                let mut patches = Vec::new();
                for p in 0..pc.max(0) as usize {
                    let po = off + 22 + p * 10;
                    patches.push(TexPatch { originx: rd16(d, po) as i32, originy: rd16(d, po + 2) as i32, patch: rd16(d, po + 4) as i32 });
                }
                t.textures.push(TextureDef { name, width, height, patches });
            }
        }
        t.firstflat = wad.get("F_START") + 1;
        t.lastflat = wad.get("F_END") - 1;
        t.numflats = t.lastflat + 1 - t.firstflat;
        t.firstspritelump = wad.get("S_START") + 1;
        t.lastspritelump = wad.get("S_END") - 1;
        t
    }
    /// Texture number for a side's name; '-' means 0. Unknown is fatal.
    pub fn texture_num(&self, name: &[u8]) -> i32 {
        if name[0] == b'-' { return 0; }
        match self.check_texture(name) { Some(i) => i as i32, None => crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(name))) }
    }
    pub fn check_texture(&self, name: &[u8]) -> Option<usize> {
        if name[0] == b'-' { return Some(0); }
        self.textures.iter().position(|t| names_eq(&t.name, name))
    }
    pub fn flat_num(&self, wad: &Wad, name: &[u8]) -> i32 {
        match wad.check_bytes(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name_str(name))),
        }
    }
}
