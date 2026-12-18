//! Textures, flats and sprites as named in the game files (chapter 03 §4).
use crate::wad::*;
use std::collections::HashMap;

#[derive(Clone)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub lump: Option<usize>,
}

#[derive(Clone)]
pub struct TextureDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    /// lump numbers (into the wad) per view 0..7
    pub lump: [usize; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

#[derive(Default)]
pub struct Resources {
    pub textures: Vec<TextureDef>,
    tex_by_name: HashMap<[u8; 8], usize>,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
    pub sprites: Vec<SpriteDef>,
}

impl Resources {
    pub fn load(wad: &Wad) -> Resources {
        // patches
        let pn = wad.lump_by_name("PNAMES");
        let nummappatches = rd_i32(pn, 0).max(0) as usize;
        let mut patchlookup = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            let n = name8_from(&pn[4 + i * 8..12 + i * 8]);
            patchlookup.push(wad.check_num8(&n));
        }
        let mut textures = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let Some(l) = wad.check_num(lname) else { continue };
            let d = wad.lump(l);
            let num = rd_i32(d, 0).max(0) as usize;
            for i in 0..num {
                let off = rd_i32(d, 4 + i * 4);
                if off < 0 || off as usize > d.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let o = off as usize;
                let name = name8_from(&d[o..o + 8]);
                let width = rd_i16(d, o + 12) as i32;
                let height = rd_i16(d, o + 14) as i32;
                let pc = rd_i16(d, o + 20).max(0) as usize;
                let mut patches = Vec::new();
                for p in 0..pc {
                    let po = o + 22 + p * 10;
                    let ox = rd_i16(d, po) as i32;
                    let oy = rd_i16(d, po + 2) as i32;
                    let pi = rd_i16(d, po + 4) as i32;
                    let lump = if pi >= 0 && (pi as usize) < patchlookup.len() { patchlookup[pi as usize] } else { None };
                    if lump.is_none() {
                        crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push(TexPatch { originx: ox, originy: oy, lump });
                }
                textures.push(TextureDef { name, width, height, patches });
            }
        }
        let mut tex_by_name = HashMap::new();
        for (i, t) in textures.iter().enumerate() {
            tex_by_name.entry(t.name).or_insert(i);
        }
        let firstflat = wad.get_num("F_START") + 1;
        let lastflat = wad.get_num("F_END") - 1;
        let numflats = lastflat + 1 - firstflat;
        let firstspritelump = wad.get_num("S_START") + 1;
        let lastspritelump = wad.get_num("S_END") - 1;
        let mut r = Resources {
            textures,
            tex_by_name,
            firstflat,
            lastflat,
            numflats,
            firstspritelump,
            lastspritelump,
            sprites: Vec::new(),
        };
        r.init_sprites(wad);
        r
    }

    pub fn texture_num_for_name(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') {
            return 0;
        }
        let n = name8_from(name);
        match self.tex_by_name.get(&n) {
            Some(&i) => i as i32,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(&n))),
        }
    }
    pub fn check_texture_num_for_name(&self, name: &str) -> i32 {
        if name.starts_with('-') {
            return 0;
        }
        match self.tex_by_name.get(&name8(name)) {
            Some(&i) => i as i32,
            None => -1,
        }
    }
    pub fn flat_num_for_name(&self, wad: &Wad, name: &[u8]) -> i32 {
        let n = name8_from(name);
        match wad.check_num8(&n) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name_str(&n))),
        }
    }

    fn init_sprites(&mut self, wad: &Wad) {
        let names = crate::tables::SPRITE_NAMES;
        for (si, sname) in names.iter().enumerate() {
            let sn = sname.as_bytes();
            let mut frames: Vec<Option<(bool, [Option<(usize, bool)>; 8])>> = vec![None; 29];
            let mut maxframe: i32 = -1;
            for l in self.firstspritelump..=self.lastspritelump {
                let name = wad.lumps[l].name;
                if &name[0..4] != sn {
                    continue;
                }
                let mut install = |frame: u8, rot: u8, lump: usize, flip: bool, frames: &mut Vec<Option<(bool, [Option<(usize, bool)>; 8])>>| {
                    let f = frame as i32 - b'A' as i32;
                    let r = rot as i32 - b'0' as i32;
                    if !(0..29).contains(&f) || !(0..=8).contains(&r) {
                        crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", l));
                    }
                    if f > maxframe {
                        maxframe = f;
                    }
                    let fr = &mut frames[f as usize];
                    if r == 0 {
                        if let Some((rotate, _)) = fr {
                            let _ = rotate;
                            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multiple rot=0 lump", sname, (frame) as char));
                        }
                        *fr = Some((false, [Some((lump, flip)); 8]));
                        return;
                    }
                    match fr {
                        Some((false, _)) => crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, frame as char)),
                        None => *fr = Some((true, [None; 8])),
                        _ => {}
                    }
                    let fr = fr.as_mut().unwrap();
                    let ri = (r - 1) as usize;
                    if fr.1[ri].is_some() {
                        crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sname, frame as char, rot as char));
                    }
                    fr.1[ri] = Some((lump, flip));
                };
                // the first picture uses the last lump with the same full name
                let full = wad.check_num8(&name).unwrap_or(l);
                install(name[4], name[5], full, false, &mut frames);
                if name[6] != 0 {
                    install(name[6], name[7], l, true, &mut frames);
                }
            }
            let mut def = SpriteDef::default();
            if maxframe >= 0 {
                for f in 0..=maxframe as usize {
                    match &frames[f] {
                        None => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", sname, (f as u8 + b'A') as char)),
                        Some((rotate, views)) => {
                            let mut sf = SpriteFrame { rotate: *rotate, ..Default::default() };
                            for v in 0..8 {
                                match views[v] {
                                    Some((lump, flip)) => {
                                        sf.lump[v] = lump;
                                        sf.flip[v] = flip;
                                    }
                                    None => crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", sname, (f as u8 + b'A') as char)),
                                }
                            }
                            def.frames.push(sf);
                        }
                    }
                }
            }
            let _ = si;
            self.sprites.push(def);
        }
    }
}
