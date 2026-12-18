//! Texture definitions, flat and sprite lump ranges (chapter 03 §4).
use crate::wad::*;

#[derive(Clone, Debug)]
pub struct TexPatch { pub originx: i32, pub originy: i32, pub patch: Option<usize> /* lump number */ }

#[derive(Clone, Debug)]
pub struct TextureDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

#[derive(Default)]
pub struct TexData {
    pub textures: Vec<TextureDef>,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
}

impl TexData {
    pub fn empty() -> TexData { TexData::default() }
    pub fn load(wad: &Wad) -> TexData {
        let pn = wad.lump_name("PNAMES");
        let nummappatches = rd32(&pn, 0).max(0) as usize;
        let mut patchlookup = Vec::new();
        for i in 0..nummappatches {
            let o = 4 + i * 8;
            if o + 8 > pn.len() { patchlookup.push(None); continue; }
            patchlookup.push(wad.check_num8(&pn[o..o + 8]));
        }
        let mut textures = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let Some(ln) = wad.check_num(lname) else { continue };
            let d = wad.lump(ln);
            let num = rd32(&d, 0).max(0) as usize;
            for i in 0..num {
                let off = rd32(&d, 4 + i * 4);
                if off < 0 || off as usize > d.len() { fatal("R_InitTextures: bad texture directory"); }
                let o = off as usize;
                let mut name = [0u8; 8];
                for k in 0..8 { name[k] = d.get(o + k).copied().unwrap_or(0).to_ascii_uppercase(); if name[k] == 0 { for j in k..8 { name[j] = 0; } break; } }
                let width = rd16(&d, o + 12) as i32;
                let height = rd16(&d, o + 14) as i32;
                let pc = rd16(&d, o + 20).max(0) as usize;
                let mut patches = Vec::new();
                for p in 0..pc {
                    let po = o + 22 + p * 10;
                    let idx = rd16(&d, po + 4) as i32;
                    let patch = if idx >= 0 && (idx as usize) < patchlookup.len() { patchlookup[idx as usize] } else { None };
                    if patch.is_none() {
                        fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push(TexPatch { originx: rd16(&d, po) as i32, originy: rd16(&d, po + 2) as i32, patch });
                }
                textures.push(TextureDef { name, width, height, patches });
            }
        }
        let firstflat = wad.get_num("F_START") + 1;
        let lastflat = wad.get_num("F_END") - 1;
        let numflats = lastflat + 1 - firstflat;
        let firstspritelump = wad.get_num("S_START") + 1;
        let lastspritelump = wad.get_num("S_END") - 1;
        TexData { textures, firstflat, lastflat, numflats, firstspritelump, lastspritelump }
    }

    pub fn check_texture(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') { return 0; }
        let mut n = [0u8; 8];
        for i in 0..8.min(name.len()) { if name[i] == 0 { break; } n[i] = name[i].to_ascii_uppercase(); }
        for (i, t) in self.textures.iter().enumerate() { if t.name == n { return i as i32; } }
        -1
    }
}

pub struct TexLook<'a> { pub td: &'a TexData, pub wad: &'a Wad }
impl<'a> crate::level::TexLookup for TexLook<'a> {
    fn texture_num(&self, name: &[u8]) -> i32 {
        let i = self.td.check_texture(name);
        if i == -1 {
            let s: String = name.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
            fatal(&format!("R_TextureNumForName: {} not found", s));
        }
        i
    }
    fn flat_num(&self, name: &[u8]) -> i32 {
        match self.wad.check_num8(name) {
            Some(n) => n as i32 - self.td.firstflat as i32,
            None => {
                let s: String = name.iter().take(8).take_while(|&&c| c != 0).map(|&c| c as char).collect();
                fatal(&format!("R_FlatNumForName: {} not found", s))
            }
        }
    }
}
