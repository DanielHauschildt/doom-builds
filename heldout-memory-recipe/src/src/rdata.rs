#![allow(dead_code)]
use crate::wad::*;
use crate::defs::*;
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct Texture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub composite: Vec<u8>,   // column-major, width*height, plus 128 bytes padding
    pub opaque: Vec<bool>,    // same layout
}

#[derive(Default, Clone, Copy)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Default, Clone)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

#[derive(Default)]
pub struct RenderData {
    pub textures: Vec<Texture>,
    pub texmap: HashMap<String, usize>,
    pub texturetranslation: Vec<usize>,
    pub firstflat: usize,
    pub numflats: usize,
    pub flattranslation: Vec<usize>,
    pub firstspritelump: usize,
    pub numspritelumps: usize,
    pub spritewidth: Vec<Fixed>,
    pub spriteoffset: Vec<Fixed>,
    pub spritetopoffset: Vec<Fixed>,
    pub sprites: Vec<SpriteDef>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
}

/// Patch helpers operating on raw lump data
pub fn patch_width(p: &[u8]) -> i32 { rd_i16(p, 0) as i32 }
pub fn patch_height(p: &[u8]) -> i32 { rd_i16(p, 2) as i32 }
pub fn patch_left(p: &[u8]) -> i32 { rd_i16(p, 4) as i32 }
pub fn patch_top(p: &[u8]) -> i32 { rd_i16(p, 6) as i32 }
pub fn patch_colofs(p: &[u8], col: i32) -> usize { rd_i32(p, 8 + 4 * col as usize) as usize }

/// iterate posts of a patch column: callback(topdelta, pixels)
pub fn for_each_post(p: &[u8], col: i32, mut f: impl FnMut(i32, &[u8])) {
    let mut ofs = patch_colofs(p, col);
    while ofs < p.len() && p[ofs] != 0xff {
        let top = p[ofs] as i32;
        let len = p[ofs + 1] as usize;
        let start = ofs + 3;
        let end = (start + len).min(p.len());
        f(top, &p[start..end]);
        ofs += len + 4;
    }
}

impl RenderData {
    pub fn init(wad: &Wad, sprnames: &[String]) -> RenderData {
        let mut rd = RenderData::default();
        rd.playpal = wad.lump_by_name("PLAYPAL").to_vec();
        rd.colormaps = wad.lump_by_name("COLORMAP").to_vec();
        rd.init_textures(wad);
        rd.firstflat = wad.get_num("F_START") + 1;
        let lastflat = wad.get_num("F_END") - 1;
        rd.numflats = lastflat - rd.firstflat + 1;
        rd.flattranslation = (0..rd.numflats + 1).collect();
        rd.firstspritelump = wad.get_num("S_START") + 1;
        let lastspritelump = wad.get_num("S_END") - 1;
        rd.numspritelumps = lastspritelump - rd.firstspritelump + 1;
        for i in 0..rd.numspritelumps {
            let p = wad.lump(rd.firstspritelump + i);
            rd.spritewidth.push(patch_width(p) << FRACBITS);
            rd.spriteoffset.push(patch_left(p) << FRACBITS);
            rd.spritetopoffset.push(patch_top(p) << FRACBITS);
        }
        rd.init_sprites(wad, sprnames);
        rd
    }

    fn init_textures(&mut self, wad: &Wad) {
        let pnames = wad.lump_by_name("PNAMES");
        let nummappatches = rd_i32(pnames, 0) as usize;
        let mut patchlookup: Vec<Option<usize>> = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            let n = name8(&pnames[4 + i * 8..12 + i * 8]);
            patchlookup.push(wad.check_num(&n));
        }
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let Some(data) = wad.try_lump(tl) else { continue };
            let num = rd_i32(data, 0) as usize;
            for i in 0..num {
                let ofs = rd_i32(data, 4 + 4 * i) as usize;
                let mt = &data[ofs..];
                let name = name8(&mt[0..8]);
                let width = rd_i16(mt, 12) as i32;
                let height = rd_i16(mt, 14) as i32;
                let patchcount = rd_i16(mt, 20) as usize;
                let mut j = 1;
                while j * 2 <= width { j <<= 1; }
                let mut tex = Texture {
                    name: name.clone(),
                    width,
                    height,
                    widthmask: j - 1,
                    composite: vec![0u8; (width * height) as usize + 256],
                    opaque: vec![false; (width * height) as usize + 256],
                };
                for pi in 0..patchcount {
                    let po = 22 + pi * 10;
                    let originx = rd_i16(mt, po) as i32;
                    let originy = rd_i16(mt, po + 2) as i32;
                    let pnum = rd_i16(mt, po + 4) as usize;
                    let Some(Some(lump)) = patchlookup.get(pnum) else { continue };
                    let p = wad.lump(*lump);
                    let pw = patch_width(p);
                    let x1 = originx.max(0);
                    let x2 = (originx + pw).min(width);
                    for x in x1..x2 {
                        let base = (x * height) as usize;
                        for_each_post(p, x - originx, |top, px| {
                            let mut position = originy + top;
                            let mut count = px.len() as i32;
                            let mut src = 0i32;
                            if position < 0 {
                                count += position;
                                src -= position;
                                position = 0;
                            }
                            if position + count > height {
                                count = height - position;
                            }
                            for k in 0..count.max(0) {
                                tex.composite[base + (position + k) as usize] = px[(src + k) as usize];
                                tex.opaque[base + (position + k) as usize] = true;
                            }
                        });
                    }
                }
                self.texmap.entry(name).or_insert(self.textures.len());
                self.textures.push(tex);
            }
        }
        self.texturetranslation = (0..self.textures.len() + 1).collect();
    }

    pub fn check_texture_num(&self, name: &str) -> Option<usize> {
        if name.starts_with('-') {
            return Some(0);
        }
        self.texmap.get(&name.to_ascii_uppercase()).copied()
    }
    pub fn texture_num(&self, name: &str) -> usize {
        match self.check_texture_num(name) {
            Some(n) => n,
            None => {
                eprintln!("R_TextureNumForName: {} not found", name);
                0
            }
        }
    }
    pub fn flat_num(&self, wad: &Wad, name: &str) -> usize {
        match wad.check_num(name) {
            Some(l) if l >= self.firstflat => l - self.firstflat,
            _ => {
                eprintln!("R_FlatNumForName: {} not found", name);
                0
            }
        }
    }
    pub fn check_flat_num(&self, wad: &Wad, name: &str) -> Option<usize> {
        match wad.check_num(name) {
            Some(l) if l >= self.firstflat => Some(l - self.firstflat),
            _ => None,
        }
    }

    fn init_sprites(&mut self, wad: &Wad, sprnames: &[String]) {
        let start = self.firstspritelump - 1;
        let end = self.firstspritelump + self.numspritelumps;
        for name in sprnames {
            let mut temp: Vec<SpriteFrame> = vec![SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut rotset: Vec<i32> = vec![-1; 29];
            let mut maxframe: i32 = -1;
            let nb = name.as_bytes();
            for l in start + 1..end {
                let ln = wad.lumps[l].name.as_bytes();
                if ln.len() < 6 || &ln[0..4] != nb { continue; }
                let mut install = |frame: i32, rot: i32, flipped: bool, temp: &mut Vec<SpriteFrame>, rotset: &mut Vec<i32>| {
                    if frame < 0 || frame >= 29 || rot < 0 || rot > 8 { return; }
                    let f = frame as usize;
                    if frame > maxframe { maxframe = frame; }
                    let lump = (l - self.firstspritelump) as i32;
                    if rot == 0 {
                        temp[f].rotate = false;
                        rotset[f] = 0;
                        for r in 0..8 { temp[f].lump[r] = lump; temp[f].flip[r] = flipped; }
                        return;
                    }
                    temp[f].rotate = true;
                    rotset[f] = 1;
                    let r = (rot - 1) as usize;
                    temp[f].lump[r] = lump;
                    temp[f].flip[r] = flipped;
                };
                install(ln[4] as i32 - b'A' as i32, ln[5] as i32 - b'0' as i32, false, &mut temp, &mut rotset);
                if ln.len() >= 8 {
                    install(ln[6] as i32 - b'A' as i32, ln[7] as i32 - b'0' as i32, true, &mut temp, &mut rotset);
                }
            }
            let n = (maxframe + 1) as usize;
            temp.truncate(n);
            self.sprites.push(SpriteDef { frames: temp });
        }
    }

    pub fn colormap(&self, n: usize) -> &[u8] { &self.colormaps[n * 256..n * 256 + 256] }
}
