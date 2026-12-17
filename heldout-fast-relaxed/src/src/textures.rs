// Texture and flat name lookups (chapter 03 §4.3, §4.4).
use crate::level::TexLookup;
use crate::wad::*;
use std::collections::HashMap;

#[derive(Clone)]
pub struct TexInfo {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<(i32, i32, i32)>, // originx, originy, patch index into pnames
    pub lump: usize,
    pub offset: usize,
}

#[derive(Clone)]
pub struct TexDefs {
    pub textures: Vec<TexInfo>,
    pub tex_by_name: HashMap<[u8; 8], i32>,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub pnames: Vec<Option<usize>>,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
    pub flat_by_name_cache: HashMap<[u8; 8], i32>,
}

fn i32_at(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}
fn i16_at(d: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([d[o], d[o + 1]]) as i32
}

impl TexDefs {
    pub fn load(wad: &Wad) -> TexDefs {
        let pn = wad.lump_data("PNAMES");
        let np = i32_at(pn, 0) as usize;
        let pnames: Vec<Option<usize>> = (0..np).map(|i| wad.check8(&name_from_bytes(&pn[4 + i * 8..12 + i * 8]))).collect();
        let mut textures = Vec::new();
        let mut tex_by_name = HashMap::new();
        for tname in ["TEXTURE1", "TEXTURE2"] {
            let lump = match wad.check(tname) {
                Some(l) => l,
                None => continue,
            };
            let d = wad.data(lump);
            let n = i32_at(d, 0) as usize;
            for i in 0..n {
                let off = i32_at(d, 4 + i * 4) as usize;
                if off > d.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let name = name_from_bytes(&d[off..off + 8]);
                let width = i16_at(d, off + 12);
                let height = i16_at(d, off + 14);
                let pc = i16_at(d, off + 20).max(0) as usize;
                let mut patches = Vec::with_capacity(pc);
                for p in 0..pc {
                    let po = off + 22 + p * 10;
                    patches.push((i16_at(d, po), i16_at(d, po + 2), i16_at(d, po + 4)));
                }
                let idx = textures.len() as i32;
                tex_by_name.entry(name).or_insert(idx);
                textures.push(TexInfo { name, width, height, patches, lump, offset: off });
            }
        }
        let ff = wad.get("F_START") + 1;
        let lf = wad.get("F_END");
        let fs = wad.get("S_START") + 1;
        let ls = wad.get("S_END");
        TexDefs {
            textures,
            tex_by_name,
            firstflat: ff,
            lastflat: lf,
            numflats: lf - ff,
            pnames,
            firstspritelump: fs,
            lastspritelump: ls,
            flat_by_name_cache: HashMap::new(),
        }
    }
    pub fn check_texture(&self, name: &[u8]) -> i32 {
        if name[0] == b'-' {
            return 0;
        }
        let n = name_from_bytes(name);
        *self.tex_by_name.get(&n).unwrap_or(&-1)
    }
}

pub struct Lookup<'a> {
    pub td: &'a TexDefs,
    pub wad: &'a Wad,
}

impl<'a> TexLookup for Lookup<'a> {
    fn texture_num(&self, name: &[u8]) -> i32 {
        let t = self.td.check_texture(name);
        if t == -1 {
            fatal(&format!("R_TextureNumForName: {} not found", name_str(&name_from_bytes(name))));
        }
        t
    }
    fn flat_num(&self, name: &[u8]) -> i32 {
        let n = name_from_bytes(name);
        match self.wad.check8(&n) {
            Some(l) => l as i32 - self.td.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", name_str(&n))),
        }
    }
}
