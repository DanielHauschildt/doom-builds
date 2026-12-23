//! Graphics resources from the WAD: palettes, colormaps, patches, textures, flats, sprites.

use crate::info::Info;
use crate::wad::{name8, rd_i16, rd_i32, rd_u16, Wad};
use std::collections::HashMap;

/// A decoded picture (patch). Pixels are column-major; `mask` is 1 where opaque.
#[derive(Clone, Default)]
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
    pub pixels: Vec<u8>,
    pub mask: Vec<u8>,
}

impl Picture {
    pub fn decode(d: &[u8]) -> Option<Picture> {
        if d.len() < 8 {
            return None;
        }
        let w = rd_i16(d, 0) as i32;
        let h = rd_i16(d, 2) as i32;
        if w <= 0 || h <= 0 || w > 4096 || h > 4096 || d.len() < 8 + 4 * w as usize {
            return None;
        }
        let mut p = Picture {
            width: w,
            height: h,
            leftoffset: rd_i16(d, 4) as i32,
            topoffset: rd_i16(d, 6) as i32,
            pixels: vec![0; (w * h) as usize],
            mask: vec![0; (w * h) as usize],
        };
        for x in 0..w as usize {
            let mut off = rd_i32(d, 8 + 4 * x) as usize;
            let mut top: i32 = -1;
            loop {
                if off >= d.len() {
                    break;
                }
                let topdelta = d[off] as i32;
                if topdelta == 0xff {
                    break;
                }
                // tall patch support
                top = if topdelta <= top { top + topdelta } else { topdelta };
                if off + 1 >= d.len() {
                    break;
                }
                let len = d[off + 1] as usize;
                for i in 0..len {
                    let y = top + i as i32;
                    if y >= 0 && y < h && off + 3 + i < d.len() {
                        let idx = x * h as usize + y as usize;
                        p.pixels[idx] = d[off + 3 + i];
                        p.mask[idx] = 1;
                    }
                }
                off += len + 4;
            }
        }
        Some(p)
    }
    pub fn new_blank(w: i32, h: i32) -> Picture {
        Picture { width: w, height: h, leftoffset: 0, topoffset: 0, pixels: vec![0; (w * h) as usize], mask: vec![0; (w * h) as usize] }
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            let i = (x * self.height + y) as usize;
            self.pixels[i] = c;
            self.mask[i] = 1;
        }
    }
}

pub struct Texture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub pic: Picture,
    /// true if any pixel is transparent (for masked mid textures)
    pub masked: bool,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteRot {
    pub pic: usize, // index into Assets::sprite_pics
    pub flip: bool,
}

#[derive(Clone, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub rots: [SpriteRot; 8],
    pub present: bool,
}

pub struct Assets {
    pub palettes: Vec<[u8; 768]>,
    pub colormaps: Vec<[u8; 256]>,
    pub textures: Vec<Texture>,
    pub texture_index: HashMap<String, usize>,
    pub flats: Vec<Vec<u8>>,
    pub flat_names: Vec<String>,
    pub flat_index: HashMap<String, usize>,
    pub sprite_pics: Vec<Picture>,
    pub sprites: Vec<Vec<SpriteFrame>>, // per sprite number, per frame
    pub sky_flat: usize,
    patch_cache: HashMap<String, Picture>,
}

impl Assets {
    pub fn load(wad: &Wad, info: &Info) -> Assets {
        let mut palettes = Vec::new();
        if let Some(p) = wad.get("PLAYPAL") {
            for i in 0..p.len() / 768 {
                let mut a = [0u8; 768];
                a.copy_from_slice(&p[i * 768..i * 768 + 768]);
                palettes.push(a);
            }
        }
        let mut colormaps = Vec::new();
        if let Some(c) = wad.get("COLORMAP") {
            for i in 0..c.len() / 256 {
                let mut a = [0u8; 256];
                a.copy_from_slice(&c[i * 256..i * 256 + 256]);
                colormaps.push(a);
            }
        }
        // Patch names
        let mut pnames = Vec::new();
        if let Some(d) = wad.get("PNAMES") {
            let n = rd_i32(d, 0) as usize;
            for i in 0..n {
                pnames.push(name8(d, 4 + i * 8));
            }
        }
        let mut patch_cache: HashMap<String, Picture> = HashMap::new();
        let mut textures = Vec::new();
        let mut texture_index = HashMap::new();
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let d = match wad.get(tl) {
                Some(d) => d,
                None => continue,
            };
            let n = rd_i32(d, 0) as usize;
            for i in 0..n {
                let off = rd_i32(d, 4 + i * 4) as usize;
                let name = name8(d, off);
                let w = rd_i16(d, off + 12) as i32;
                let h = rd_i16(d, off + 14) as i32;
                let np = rd_i16(d, off + 20) as usize;
                let mut pic = Picture::new_blank(w, h);
                for j in 0..np {
                    let po = off + 22 + j * 10;
                    let ox = rd_i16(d, po) as i32;
                    let oy = rd_i16(d, po + 2) as i32;
                    let pn = rd_u16(d, po + 4) as usize;
                    let pname = match pnames.get(pn) {
                        Some(n) => n.clone(),
                        None => continue,
                    };
                    if !patch_cache.contains_key(&pname) {
                        if let Some(pd) = wad.get(&pname) {
                            if let Some(p) = Picture::decode(pd) {
                                patch_cache.insert(pname.clone(), p);
                            }
                        }
                    }
                    if let Some(p) = patch_cache.get(&pname) {
                        for x in 0..p.width {
                            let tx = ox + x;
                            if tx < 0 || tx >= w {
                                continue;
                            }
                            for y in 0..p.height {
                                let ty = oy + y;
                                if ty < 0 || ty >= h {
                                    continue;
                                }
                                let si = (x * p.height + y) as usize;
                                if p.mask[si] != 0 {
                                    pic.put(tx, ty, p.pixels[si]);
                                }
                            }
                        }
                    }
                }
                let masked = pic.mask.iter().any(|&m| m == 0);
                texture_index.insert(name.clone(), textures.len());
                textures.push(Texture { name, width: w, height: h, pic, masked });
            }
        }
        // Flats
        let mut flats = Vec::new();
        let mut flat_names = Vec::new();
        let mut flat_index = HashMap::new();
        for i in wad.range(&["F_START", "FF_START"], &["F_END", "FF_END"]) {
            let l = &wad.lumps[i];
            if l.data.len() >= 4096 {
                flat_index.insert(l.name.clone(), flats.len());
                flat_names.push(l.name.clone());
                flats.push(l.data[..4096].to_vec());
            }
        }
        let sky_flat = *flat_index.get("F_SKY1").unwrap_or(&usize::MAX);
        // Sprites
        let mut sprite_pics = Vec::new();
        let mut sprites: Vec<Vec<SpriteFrame>> = vec![Vec::new(); info.sprites.len()];
        let spr_lumps = wad.range(&["S_START", "SS_START"], &["S_END", "SS_END"]);
        let mut by_prefix: HashMap<String, Vec<usize>> = HashMap::new();
        for &i in &spr_lumps {
            let n = &wad.lumps[i].name;
            if n.len() >= 6 {
                by_prefix.entry(n[..4].to_string()).or_default().push(i);
            }
        }
        for (si, sname) in info.sprites.iter().enumerate() {
            let list = match by_prefix.get(sname) {
                Some(l) => l,
                None => continue,
            };
            let mut frames: Vec<SpriteFrame> = Vec::new();
            for &li in list {
                let l = &wad.lumps[li];
                let pic = match Picture::decode(&l.data) {
                    Some(p) => p,
                    None => continue,
                };
                let pidx = sprite_pics.len();
                sprite_pics.push(pic);
                let nb = l.name.as_bytes();
                let mut install = |frame: u8, rot: u8, flip: bool| {
                    let f = (frame as i32 - b'A' as i32) as usize;
                    if f > 28 {
                        return;
                    }
                    if frames.len() <= f {
                        frames.resize(f + 1, SpriteFrame::default());
                    }
                    let fr = &mut frames[f];
                    fr.present = true;
                    if rot == b'0' {
                        fr.rotate = false;
                        for r in 0..8 {
                            fr.rots[r] = SpriteRot { pic: pidx, flip };
                        }
                    } else {
                        fr.rotate = true;
                        let r = (rot - b'1') as usize;
                        if r < 8 {
                            fr.rots[r] = SpriteRot { pic: pidx, flip };
                        }
                    }
                };
                install(nb[4], nb[5], false);
                if nb.len() >= 8 {
                    install(nb[6], nb[7], true);
                }
            }
            sprites[si] = frames;
        }
        Assets { palettes, colormaps, textures, texture_index, flats, flat_names, flat_index, sprite_pics, sprites, sky_flat, patch_cache }
    }

    pub fn texture_num(&self, name: &str) -> usize {
        // 0 means "no texture" ("-"), like the original.
        if name.starts_with('-') || name.is_empty() {
            return 0;
        }
        *self.texture_index.get(&name.to_ascii_uppercase()).unwrap_or(&0)
    }
    pub fn flat_num(&self, name: &str) -> usize {
        *self.flat_index.get(&name.to_ascii_uppercase()).unwrap_or(&0)
    }
    /// Load a named patch (menu graphics, status bar, ...).
    pub fn patch(&mut self, wad: &Wad, name: &str) -> Option<&Picture> {
        if !self.patch_cache.contains_key(name) {
            let p = Picture::decode(wad.get(name)?)?;
            self.patch_cache.insert(name.to_string(), p);
        }
        self.patch_cache.get(name)
    }
    pub fn add_sprite_pic(&mut self, p: Picture) -> usize {
        self.sprite_pics.push(p);
        self.sprite_pics.len() - 1
    }
}
