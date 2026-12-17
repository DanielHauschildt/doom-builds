// Texture and flat directories (spec 03 §4)
use crate::wad::{Wad, name_from_bytes, rd16, rd32};

#[derive(Clone)]
pub struct TexPatch { pub originx: i32, pub originy: i32, pub patch: i32 }

#[derive(Clone)]
pub struct Texture { pub name: [u8; 8], pub width: i32, pub height: i32, pub patches: Vec<TexPatch> }

pub struct TexData {
    pub textures: Vec<Texture>,
    pub patchlumps: Vec<i32>,
    pub firstflat: i32,
    pub lastflat: i32,
    pub numflats: i32,
    pub firstspritelump: i32,
    pub lastspritelump: i32,
}

impl TexData {
    pub fn load(w: &Wad) -> TexData {
        let pn = w.lump_by_name("PNAMES");
        let n = rd32(pn, 0).max(0) as usize;
        let mut patchlumps = Vec::with_capacity(n);
        for i in 0..n {
            let name = name_from_bytes(&pn[4 + i * 8..4 + i * 8 + 8]);
            let s = crate::wad::name_str(&name);
            patchlumps.push(w.check_num(&s));
        }
        let mut textures = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let li = w.check_num(lname);
            if li < 0 { if lname == "TEXTURE1" { crate::fatal("TEXTURE1 missing"); } continue; }
            let d = w.lump(li as usize);
            let cnt = rd32(d, 0).max(0) as usize;
            for i in 0..cnt {
                let off = rd32(d, 4 + i * 4);
                if off < 0 || off as usize > d.len() { crate::fatal("R_InitTextures: bad texture directory"); }
                let o = off as usize;
                let name = name_from_bytes(&d[o..o + 8]);
                let width = rd16(d, o + 12);
                let height = rd16(d, o + 14);
                let np = rd16(d, o + 20).max(0) as usize;
                let mut patches = Vec::with_capacity(np);
                for p in 0..np {
                    let po = o + 22 + p * 10;
                    patches.push(TexPatch { originx: rd16(d, po), originy: rd16(d, po + 2), patch: rd16(d, po + 4) });
                }
                textures.push(Texture { name, width, height, patches });
            }
        }
        let firstflat = w.get_num("F_START") as i32 + 1;
        let lastflat = w.get_num("F_END") as i32 - 1;
        let firstspritelump = w.get_num("S_START") as i32 + 1;
        let lastspritelump = w.get_num("S_END") as i32 - 1;
        TexData { textures, patchlumps, firstflat, lastflat, numflats: lastflat - firstflat + 1, firstspritelump, lastspritelump }
    }

    /// R_CheckTextureNumForName: -1 if missing, 0 for "-"
    pub fn check_texture(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') { return 0; }
        let n = name_from_bytes(name);
        for (i, t) in self.textures.iter().enumerate() {
            if t.name == n { return i as i32; }
        }
        -1
    }
    pub fn texture_num(&self, name: &[u8]) -> i32 {
        let i = self.check_texture(name);
        if i < 0 { crate::fatal(&format!("R_TextureNumForName: {} not found", String::from_utf8_lossy(name).trim_end_matches('\0'))); }
        i
    }
    pub fn flat_num(&self, w: &Wad, name: &[u8]) -> i32 {
        let n = name_from_bytes(name);
        let s = crate::wad::name_str(&n);
        let i = w.check_num(&s);
        if i < 0 { crate::fatal(&format!("R_FlatNumForName: {} not found", s)); }
        i - self.firstflat
    }
    pub fn texture_height(&self, i: usize) -> i32 { self.textures[i].height << 16 }
}
