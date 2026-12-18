//! Resources taken from the game files: textures, flats, sprites, palette.
#![allow(dead_code)]
use crate::data::*;
use crate::wad::*;
use std::collections::HashMap;

#[derive(Clone, Default)]
pub struct Texture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    /// composed pixels, column-major: px[x*height + y], -1 transparent
    pub px: Vec<i16>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

pub struct Res {
    pub wad: Wad,
    pub textures: Vec<Texture>,
    tex_by_name: HashMap<String, usize>,
    pub firstflat: usize,
    pub numflats: usize,
    pub flats: Vec<Vec<u8>>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub anims: Vec<(bool, i32, i32, i32)>, // istexture, basepic, numpics, speed
    pub switchlist: Vec<i32>,
    pub skyflatnum: i32,
    pub sprites: Vec<Vec<SpriteFrame>>,
    pub sprite_cache: std::cell::RefCell<HashMap<usize, std::rc::Rc<Pic>>>,
    pub playpal: Vec<u8>,
    pub colormap: Vec<u8>,
    pub sound_len: Vec<i32>, // in samples at 11025-equivalent (for channel ending), -1 invalid
    pub sound_data: Vec<Option<(u32, Vec<u8>)>>,
}

impl Res {
    pub fn new(wad: Wad, mode_doom2: bool, shareware: bool) -> Res {
        let mut r = Res {
            wad,
            textures: vec![],
            tex_by_name: HashMap::new(),
            firstflat: 0,
            numflats: 0,
            flats: vec![],
            texturetranslation: vec![],
            flattranslation: vec![],
            anims: vec![],
            switchlist: vec![],
            skyflatnum: 0,
            sprites: vec![],
            sprite_cache: Default::default(),
            playpal: vec![],
            colormap: vec![],
            sound_len: vec![],
            sound_data: vec![],
        };
        r.load_textures();
        let (a, b) = r.wad.range("F_START", "F_END");
        r.firstflat = a;
        r.numflats = b - a;
        r.flats = (a..b).map(|i| { let mut d = r.wad.lump(i).to_vec(); d.resize(4096, 0); d }).collect();
        r.texturetranslation = (0..r.textures.len() as i32 + 1).collect();
        r.flattranslation = (0..r.numflats as i32 + 1).collect();
        r.skyflatnum = r.flat_num("F_SKY1");
        r.init_anims();
        r.init_switches(mode_doom2, shareware);
        r.init_sprites();
        r.playpal = r.wad.must("PLAYPAL").to_vec();
        r.colormap = r.wad.must("COLORMAP").to_vec();
        r.colormap.resize(34 * 256, 0);
        r.load_sounds();
        r
    }

    fn load_textures(&mut self) {
        let pn = self.wad.must("PNAMES").to_vec();
        let np = rd32(&pn, 0).max(0) as usize;
        let mut patches: Vec<Option<std::rc::Rc<Pic>>> = Vec::with_capacity(np);
        let mut patchlump: Vec<Option<usize>> = vec![];
        for i in 0..np {
            let name = upper8(&pn[4 + i * 8..(4 + i * 8 + 8).min(pn.len())]);
            patchlump.push(self.wad.find(&name));
            patches.push(None);
        }
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let d = match self.wad.get(tl) { Some(d) => d.to_vec(), None => continue };
            let n = rd32(&d, 0).max(0) as usize;
            for i in 0..n {
                let off = rd32(&d, 4 + 4 * i) as usize;
                if off > d.len() { crate::fatal("R_InitTextures: bad texture directory"); }
                let name = upper8(&d[off..(off + 8).min(d.len())]);
                let w = rd16(&d, off + 12);
                let h = rd16(&d, off + 14);
                let pc = rd16(&d, off + 20).max(0) as usize;
                let mut px = vec![-1i16; (w.max(0) * h.max(0)) as usize];
                for p in 0..pc {
                    let po = off + 22 + p * 10;
                    let ox = rd16(&d, po);
                    let oy = rd16(&d, po + 2);
                    let pi = rd16(&d, po + 4);
                    if pi < 0 || pi as usize >= np { continue; }
                    let pi = pi as usize;
                    if patches[pi].is_none() {
                        match patchlump[pi] {
                            Some(l) => patches[pi] = Some(std::rc::Rc::new(Pic::parse(self.wad.lump(l)))),
                            None => crate::fatal(&format!("R_InitTextures: Missing patch in texture {name}")),
                        }
                    }
                    let pic = patches[pi].as_ref().unwrap();
                    for x in 0..pic.w {
                        let tx = ox + x;
                        if tx < 0 || tx >= w { continue; }
                        for y in 0..pic.h {
                            let ty = oy + y;
                            if ty < 0 || ty >= h { continue; }
                            let c = pic.at(x, y);
                            if c >= 0 { px[(tx * h + ty) as usize] = c; }
                        }
                    }
                }
                self.tex_by_name.entry(name.clone()).or_insert(self.textures.len());
                self.textures.push(Texture { name, width: w, height: h, px });
            }
        }
    }

    /// texture number for a side's name; "-" = 0. Unknown names are fatal.
    pub fn texture_num(&self, name: &str) -> i32 {
        if name.starts_with('-') { return 0; }
        match self.tex_by_name.get(&name.to_ascii_uppercase()) {
            Some(&i) => i as i32,
            None => crate::fatal(&format!("R_TextureNumForName: {name} not found")),
        }
    }
    pub fn check_texture(&self, name: &str) -> Option<i32> {
        if name.starts_with('-') { return Some(0); }
        self.tex_by_name.get(&name.to_ascii_uppercase()).map(|&i| i as i32)
    }
    pub fn flat_num(&self, name: &str) -> i32 {
        match self.wad.find(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {name} not found")),
        }
    }
    pub fn flat_pixels(&self, num: i32) -> Option<&[u8]> {
        let n = *self.flattranslation.get(num.max(0) as usize).unwrap_or(&num);
        if n >= 0 && (n as usize) < self.flats.len() { Some(&self.flats[n as usize]) } else { None }
    }
    pub fn tex_height(&self, t: i32) -> i32 { self.textures.get(t.max(0) as usize).map(|t| t.height).unwrap_or(0) }

    fn init_anims(&mut self) {
        for &(istex, first, last, speed) in ANIMATIONS {
            if istex {
                let (Some(b), Some(_)) = (self.check_texture(first), Some(0)) else { continue };
                if self.check_texture(first).is_none() { continue; }
                let e = self.texture_num(last);
                let n = e - b + 1;
                if n < 2 { crate::fatal(&format!("P_InitPicAnims: bad cycle from {first} to {last}")); }
                self.anims.push((true, b, n, speed));
            } else {
                if self.wad.find(first).is_none() { continue; }
                let b = self.flat_num(first);
                let e = self.flat_num(last);
                let n = e - b + 1;
                if n < 2 { crate::fatal(&format!("P_InitPicAnims: bad cycle from {first} to {last}")); }
                self.anims.push((false, b, n, speed));
            }
        }
    }

    fn init_switches(&mut self, doom2: bool, shareware: bool) {
        let episode = if doom2 { 3 } else if shareware { 1 } else { 2 };
        for &(off, on, game) in SWITCHES {
            if game <= episode {
                let a = self.texture_num(off);
                let b = self.texture_num(on);
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    fn init_sprites(&mut self) {
        let (a, b) = self.wad.range("S_START", "S_END");
        for name in SPRITE_NAMES.iter() {
            let mut frames: Vec<Option<SpriteFrame>> = vec![None; 29];
            let mut maxframe: i32 = -1;
            for l in a..b {
                let ln = &self.wad.names[l];
                if ln.len() < 6 || &ln[0..4] != *name { continue; }
                let bytes = ln.as_bytes();
                let mut install = |fr: u8, rot: u8, flip: bool| {
                    let f = fr as i32 - b'A' as i32;
                    let r = rot as i32 - b'0' as i32;
                    if !(0..29).contains(&f) || !(0..=8).contains(&r) {
                        crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {ln}"));
                    }
                    maxframe = maxframe.max(f);
                    let e = frames[f as usize].get_or_insert(SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] });
                    if r == 0 {
                        e.rotate = false;
                        e.lump = [l as i32; 8];
                        e.flip = [flip; 8];
                    } else {
                        e.rotate = true;
                        e.lump[(r - 1) as usize] = l as i32;
                        e.flip[(r - 1) as usize] = flip;
                    }
                };
                install(bytes[4], bytes[5], false);
                if bytes.len() >= 8 { install(bytes[6], bytes[7], true); }
            }
            let mut out = vec![];
            for f in 0..=(maxframe.max(-1)) {
                match frames[f as usize] {
                    Some(fr) => {
                        if fr.rotate && fr.lump.iter().any(|&x| x < 0) {
                            crate::fatal(&format!("R_InitSprites: Sprite {name} frame {} is missing rotations", (b'A' + f as u8) as char));
                        }
                        out.push(fr)
                    }
                    None => crate::fatal(&format!("R_InitSprites: No patches found for {name} frame {}", (b'A' + f as u8) as char)),
                }
            }
            self.sprites.push(out);
        }
    }

    pub fn sprite_pic(&self, lump: usize) -> std::rc::Rc<Pic> {
        let mut c = self.sprite_cache.borrow_mut();
        c.entry(lump).or_insert_with(|| std::rc::Rc::new(Pic::parse(self.wad.lump(lump)))).clone()
    }

    pub fn pic(&self, name: &str) -> Option<std::rc::Rc<Pic>> {
        self.wad.find(name).map(|l| self.sprite_pic(l))
    }

    fn load_sounds(&mut self) {
        for s in SOUNDS.iter() {
            let src = if s.link >= 0 { SOUNDS[s.link as usize].name } else { s.name };
            let d = self.wad.get(&format!("DS{}", src));
            match d {
                Some(d) if d.len() >= 8 && rdu16(d, 0) == 3 => {
                    let rate = rdu16(d, 2) as u32;
                    let c = rd32(d, 4);
                    if c <= 48 || c as i64 > d.len() as i64 - 8 {
                        self.sound_len.push(-1);
                        self.sound_data.push(None);
                    } else {
                        let samples = d[8 + 16..8 + c as usize - 16].to_vec();
                        self.sound_len.push((samples.len() as i64 * 11025 / rate.max(1) as i64) as i32);
                        self.sound_data.push(Some((rate, samples)));
                    }
                }
                Some(_) => {
                    self.sound_len.push(-1);
                    self.sound_data.push(None);
                }
                None => {
                    // missing lump: fatal when the sound is first started (chapter 11 §6.1)
                    self.sound_len.push(-2);
                    self.sound_data.push(None);
                }
            }
        }
    }
}
