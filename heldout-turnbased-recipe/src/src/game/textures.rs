//! Texture and flat names and numbers (chapter 03 §4), shared by the game and the renderer.

use super::fatal;
use super::wad::*;

#[derive(Clone)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub patch: Option<usize>, // lump
}

#[derive(Clone)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

pub struct TextureSet {
    pub textures: Vec<Texture>,
    pub firstflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub numspritelumps: usize,
}

impl TextureSet {
    pub fn load(wad: &Wad) -> TextureSet {
        let pnames = wad.lump_by_name("PNAMES");
        let nummappatches = rd32(pnames, 0).max(0) as usize;
        let mut patchlookup = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            let n = name_from_bytes(&pnames[4 + i * 8..4 + i * 8 + 8]);
            patchlookup.push(wad.check_num8(&n));
        }
        let mut textures = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let l = match wad.check_num(lname) {
                Some(l) => wad.lump(l),
                None => continue,
            };
            let num = rd32(l, 0).max(0) as usize;
            for i in 0..num {
                let off = rd32(l, 4 + i * 4);
                if off < 0 || off as usize > l.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let o = off as usize;
                let name = name_from_bytes(&l[o..o + 8]);
                let width = rd16(l, o + 12);
                let height = rd16(l, o + 14);
                let pc = rd16(l, o + 20).max(0) as usize;
                let mut patches = Vec::with_capacity(pc);
                for p in 0..pc {
                    let po = o + 22 + p * 10;
                    let pn = rd16(l, po + 4);
                    let lump = if pn >= 0 && (pn as usize) < patchlookup.len() { patchlookup[pn as usize] } else { None };
                    if lump.is_none() {
                        fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push(TexPatch { originx: rd16(l, po), originy: rd16(l, po + 2), patch: lump });
                }
                textures.push(Texture { name, width, height, patches });
            }
        }
        let fs = wad.get_num("F_START");
        let fe = wad.get_num("F_END");
        let firstflat = fs + 1;
        let numflats = fe.saturating_sub(firstflat);
        let ss = wad.get_num("S_START");
        let se = wad.get_num("S_END");
        TextureSet { textures, firstflat, numflats, firstspritelump: ss + 1, numspritelumps: se.saturating_sub(ss + 1) }
    }

    /// Texture number for a side; "-" means 0. Unknown is fatal.
    pub fn texture_num(&self, name: &[u8; 8]) -> i32 {
        if name[0] == b'-' {
            return 0;
        }
        match self.check_texture(name) {
            Some(i) => i as i32,
            None => fatal(&format!("R_TextureNumForName: {} not found", name_str(name))),
        }
    }

    pub fn check_texture(&self, name: &[u8; 8]) -> Option<usize> {
        if name[0] == b'-' {
            return Some(0);
        }
        self.textures.iter().position(|t| &t.name == name)
    }

    pub fn check_texture_str(&self, name: &str) -> Option<usize> {
        self.check_texture(&name8(name))
    }

    pub fn flat_num(&self, wad: &Wad, name: &[u8; 8]) -> i32 {
        match wad.check_num8(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", name_str(name))),
        }
    }
}
