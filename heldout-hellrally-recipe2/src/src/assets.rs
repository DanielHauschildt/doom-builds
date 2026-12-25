//! Pictures of the game file: patches, textures, flats, sprites, colors (chapter 03 §4).
#![allow(dead_code)]
use crate::wad::{name_from_bytes, name_str, rd_i16, rd_i32, Wad};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// A decoded picture: columns of posts.
pub struct Patch {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
    /// For each column: list of (row, pixels).
    pub columns: Vec<Vec<(i32, Vec<u8>)>>,
}

impl Patch {
    pub fn parse(b: &[u8]) -> Patch {
        if b.len() < 8 {
            return Patch { width: 0, height: 0, leftoffset: 0, topoffset: 0, columns: vec![] };
        }
        let width = rd_i16(b, 0) as i32;
        let height = rd_i16(b, 2) as i32;
        let leftoffset = rd_i16(b, 4) as i32;
        let topoffset = rd_i16(b, 6) as i32;
        let mut columns = Vec::with_capacity(width.max(0) as usize);
        for c in 0..width.max(0) as usize {
            let mut posts = Vec::new();
            if 8 + c * 4 + 4 > b.len() {
                columns.push(posts);
                continue;
            }
            let mut o = rd_i32(b, 8 + c * 4) as usize;
            let mut guard = 0;
            while o < b.len() && b[o] != 0xff && guard < 256 {
                guard += 1;
                if o + 2 >= b.len() {
                    break;
                }
                let top = b[o] as i32;
                let n = b[o + 1] as usize;
                let s = o + 3;
                let e = (s + n).min(b.len());
                posts.push((top, b[s.min(e)..e].to_vec()));
                o = s + n + 1;
            }
            columns.push(posts);
        }
        Patch { width, height, leftoffset, topoffset, columns }
    }
}

/// A composed wall texture, column-major pixels with an opacity mask.
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub pixels: Vec<u8>,
    pub opaque: Vec<bool>,
    pub masked: bool,
}

pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

pub struct Assets {
    pub palettes: Vec<[u8; 768]>,
    pub colormaps: Vec<u8>,
    pub textures: Vec<Texture>,
    tex_by_name: HashMap<[u8; 8], usize>,
    pub firstflat: i32,
    pub numflats: i32,
    pub sprites: Vec<SpriteDef>,
    patch_cache: RefCell<HashMap<usize, Rc<Patch>>>,
    pub skyflatnum: i32,
    /// Current picture of each texture / flat (animations).
    pub texturetranslation: Vec<usize>,
    pub flattranslation: Vec<i32>,
}

impl Assets {
    pub fn load(wad: &Wad) -> Assets {
        let pal = wad.lump_by_name("PLAYPAL");
        let mut palettes = Vec::new();
        for p in 0..14 {
            let mut a = [0u8; 768];
            if pal.len() >= (p + 1) * 768 {
                a.copy_from_slice(&pal[p * 768..(p + 1) * 768]);
            }
            palettes.push(a);
        }
        let mut colormaps = wad.lump_by_name("COLORMAP").to_vec();
        colormaps.resize(34 * 256, 0);
        let mut a = Assets {
            palettes,
            colormaps,
            textures: Vec::new(),
            tex_by_name: HashMap::new(),
            firstflat: 0,
            numflats: 0,
            sprites: Vec::new(),
            patch_cache: RefCell::new(HashMap::new()),
            skyflatnum: 0,
            texturetranslation: vec![],
            flattranslation: vec![],
        };
        a.load_textures(wad);
        let fs = wad.num_for_name("F_START");
        let fe = wad.num_for_name("F_END");
        a.firstflat = fs as i32 + 1;
        a.numflats = fe as i32 - a.firstflat;
        a.skyflatnum = a.flat_num(wad, "F_SKY1");
        a.load_sprites(wad);
        a.texturetranslation = (0..a.textures.len()).collect();
        a.flattranslation = (0..a.numflats.max(0)).collect();
        a
    }

    pub fn patch(&self, wad: &Wad, lump: usize) -> Rc<Patch> {
        if let Some(p) = self.patch_cache.borrow().get(&lump) {
            return p.clone();
        }
        let p = Rc::new(Patch::parse(wad.lump(lump)));
        self.patch_cache.borrow_mut().insert(lump, p.clone());
        p
    }

    pub fn patch_by_name(&self, wad: &Wad, name: &str) -> Option<Rc<Patch>> {
        wad.check_num(name).map(|l| self.patch(wad, l))
    }

    fn load_textures(&mut self, wad: &Wad) {
        let pn = wad.lump_by_name("PNAMES");
        let nump = rd_i32(pn, 0).max(0) as usize;
        let mut patchlumps: Vec<Option<usize>> = Vec::new();
        for i in 0..nump {
            if 4 + i * 8 + 8 > pn.len() {
                break;
            }
            let n = name_from_bytes(&pn[4 + i * 8..4 + i * 8 + 8]);
            patchlumps.push(wad.check_num(&name_str(&n)));
        }
        let mut tl: Vec<&[u8]> = vec![wad.lump_by_name("TEXTURE1")];
        if let Some(t2) = wad.try_lump("TEXTURE2") {
            tl.push(t2);
        }
        for t in tl {
            let num = rd_i32(t, 0).max(0) as usize;
            for i in 0..num {
                let ofs = rd_i32(t, 4 + i * 4) as usize;
                if ofs > t.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let name = name_from_bytes(&t[ofs..ofs + 8]);
                let width = rd_i16(t, ofs + 12) as i32;
                let height = rd_i16(t, ofs + 14) as i32;
                let npatch = rd_i16(t, ofs + 20).max(0) as usize;
                let w = width.max(1) as usize;
                let h = height.max(1) as usize;
                let mut pixels = vec![0u8; w * h];
                let mut opaque = vec![false; w * h];
                let mut count = vec![0u32; w];
                for p in 0..npatch {
                    let po = ofs + 22 + p * 10;
                    if po + 6 > t.len() {
                        break;
                    }
                    let ox = rd_i16(t, po) as i32;
                    let oy = rd_i16(t, po + 2) as i32;
                    let pi = rd_i16(t, po + 4) as usize;
                    let lump = match patchlumps.get(pi).copied().flatten() {
                        Some(l) => l,
                        None => crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name))),
                    };
                    let pat = Patch::parse(wad.lump(lump));
                    for (c, posts) in pat.columns.iter().enumerate() {
                        let x = ox + c as i32;
                        if x < 0 || x >= w as i32 {
                            continue;
                        }
                        count[x as usize] += 1;
                        for (top, px) in posts {
                            for (k, &v) in px.iter().enumerate() {
                                let y = oy + top + k as i32;
                                if y >= 0 && y < h as i32 {
                                    pixels[x as usize * h + y as usize] = v;
                                    opaque[x as usize * h + y as usize] = true;
                                }
                            }
                        }
                    }
                }
                let masked = opaque.iter().any(|&o| !o);
                let mut wm = 1;
                while wm * 2 <= width.max(1) {
                    wm *= 2;
                }
                let idx = self.textures.len();
                self.tex_by_name.entry(name).or_insert(idx);
                self.textures.push(Texture { name, width: w as i32, height: h as i32, widthmask: wm - 1, pixels, opaque, masked });
            }
        }
    }

    /// Texture number for a side's name (chapter 03 §4.3).
    pub fn texture_num(&self, name: &[u8; 8]) -> usize {
        if name[0] == b'-' {
            return 0;
        }
        match self.tex_by_name.get(name) {
            Some(&i) => i,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(name))),
        }
    }

    pub fn check_texture(&self, name: &str) -> Option<usize> {
        self.tex_by_name.get(&crate::wad::name8(name)).copied()
    }

    pub fn flat_num(&self, wad: &Wad, name: &str) -> i32 {
        match wad.check_num(name) {
            Some(l) => l as i32 - self.firstflat,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }

    /// The 4096 pixels of a flat number (after animation), if it exists.
    pub fn flat_pixels<'a>(&self, wad: &'a Wad, num: i32) -> Option<&'a [u8]> {
        let n = if num >= 0 && (num as usize) < self.flattranslation.len() { self.flattranslation[num as usize] } else { num };
        let l = self.firstflat + n;
        if l < 0 || l as usize >= wad.lumps.len() {
            return None;
        }
        let d = wad.lump(l as usize);
        if d.len() < 4096 {
            return None;
        }
        Some(&d[..4096])
    }

    pub fn flat_name(&self, wad: &Wad, num: i32) -> String {
        let l = self.firstflat + num;
        if l < 0 || l as usize >= wad.lumps.len() {
            return String::new();
        }
        wad.name(l as usize)
    }

    fn load_sprites(&mut self, wad: &Wad) {
        let ss = wad.num_for_name("S_START") + 1;
        let se = wad.num_for_name("S_END");
        for sn in crate::data::SPRNAMES.iter() {
            let key = sn.as_bytes();
            let mut frames: Vec<Option<SpriteFrame>> = Vec::new();
            let mut maxframe: i32 = -1;
            let mut install = |frames: &mut Vec<Option<SpriteFrame>>, lump: i32, frame: usize, rot: usize, flip: bool, maxframe: &mut i32| {
                if frame >= 29 || rot > 8 {
                    crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
                }
                if frames.len() <= frame {
                    frames.resize_with(frame + 1, || None);
                }
                if frame as i32 > *maxframe {
                    *maxframe = frame as i32;
                }
                let f = frames[frame].get_or_insert(SpriteFrame { rotate: rot != 0, lump: [-1; 8], flip: [false; 8] });
                if rot == 0 {
                    for r in 0..8 {
                        f.lump[r] = lump;
                        f.flip[r] = flip;
                    }
                    f.rotate = false;
                } else {
                    f.rotate = true;
                    f.lump[rot - 1] = lump;
                    f.flip[rot - 1] = flip;
                }
            };
            for l in ss..se {
                let n = &wad.lumps[l].name;
                if &n[0..4] != key {
                    continue;
                }
                let lump = l as i32;
                let fr = n[4] as i32 - b'A' as i32;
                let rot = n[5] as i32 - b'0' as i32;
                if fr < 0 || rot < 0 {
                    continue;
                }
                install(&mut frames, lump, fr as usize, rot as usize, false, &mut maxframe);
                if n[6] != 0 {
                    let fr2 = n[6] as i32 - b'A' as i32;
                    let rot2 = n[7] as i32 - b'0' as i32;
                    if fr2 >= 0 && rot2 >= 0 {
                        install(&mut frames, lump, fr2 as usize, rot2 as usize, true, &mut maxframe);
                    }
                }
            }
            let frames: Vec<SpriteFrame> = frames
                .into_iter()
                .map(|f| f.unwrap_or(SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] }))
                .collect();
            self.sprites.push(SpriteDef { frames });
        }
    }

    pub fn colormap(&self, n: usize) -> &[u8] {
        &self.colormaps[n * 256..n * 256 + 256]
    }
}
