//! Name tables for textures and flats (03 §4.3, §4.4) that the game needs; the renderer builds the pictures.
use crate::game::level::NameResolver;
use crate::wad::{rd_i16, rd_i32, Wad};

pub struct TextureDef { pub name: [u8; 8], pub width: i32, pub height: i32, pub patches: Vec<(i32, i32, i32)> /* originx, originy, pnames index */ }

pub struct Assets {
    pub textures: Vec<TextureDef>,
    pub firstflat: usize,
    pub lastflat: usize, // exclusive
    pub firstspritelump: usize,
    pub lastspritelump: usize, // exclusive
    pub pnames: Vec<[u8; 8]>,
    pub skyflatnum: i32,
}

fn up8(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(raw.len()) { if raw[i] == 0 { break; } n[i] = raw[i].to_ascii_uppercase(); }
    n
}

impl Assets {
    pub fn load(wad: &Wad) -> Assets {
        let pn = wad.lump("PNAMES");
        let np = rd_i32(pn, 0).max(0) as usize;
        let pnames: Vec<[u8; 8]> = (0..np).map(|i| up8(&pn[4 + i * 8..12 + i * 8])).collect();
        let mut textures = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let Some(li) = wad.check(lname) else { continue };
            let d = wad.data(li);
            let n = rd_i32(d, 0).max(0) as usize;
            for i in 0..n {
                let off = rd_i32(d, 4 + i * 4) as usize;
                if off > d.len() { crate::fatal("R_InitTextures: bad texture directory"); }
                let t = &d[off..];
                let pc = rd_i16(t, 20).max(0) as usize;
                let patches = (0..pc).map(|p| { let o = 22 + p * 10; (rd_i16(t, o) as i32, rd_i16(t, o + 2) as i32, rd_i16(t, o + 4) as i32) }).collect();
                textures.push(TextureDef { name: up8(&t[0..8]), width: rd_i16(t, 12) as i32, height: rd_i16(t, 14) as i32, patches });
            }
        }
        let firstflat = wad.get_num("F_START") + 1;
        let lastflat = wad.get_num("F_END");
        let firstspritelump = wad.get_num("S_START") + 1;
        let lastspritelump = wad.get_num("S_END");
        let mut a = Assets { textures, firstflat, lastflat, firstspritelump, lastspritelump, pnames, skyflatnum: 0 };
        a.skyflatnum = a.flat_num_w(wad, b"F_SKY1");
        a
    }
    pub fn flat_num_w(&self, wad: &Wad, name: &[u8]) -> i32 {
        match wad.check8(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", crate::wad::name_str(name))),
        }
    }
    pub fn check_texture(&self, name: &[u8]) -> Option<i32> {
        if name.first() == Some(&b'-') { return Some(0); }
        let n = up8(name);
        self.textures.iter().position(|t| t.name == n).map(|i| i as i32)
    }
    pub fn numflats(&self) -> usize { self.lastflat - self.firstflat }
}

pub struct Resolver<'a> { pub assets: &'a Assets, pub wad: &'a Wad }
impl<'a> NameResolver for Resolver<'a> {
    fn texture_num(&self, name: &[u8]) -> i32 {
        self.assets.check_texture(name).unwrap_or_else(|| crate::fatal(&format!("R_TextureNumForName: {} not found", crate::wad::name_str(name))))
    }
    fn flat_num(&self, name: &[u8]) -> i32 { self.assets.flat_num_w(self.wad, name) }
}
