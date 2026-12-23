//! Graphics resources from the IWAD: palette, light tables, textures, flats, patches and sprites.
use crate::wad::{name8, rd16, rd32, Wad};
use std::collections::HashMap;

/// A picture decoded to column-major pixels with an opacity mask.
#[derive(Clone, Default)]
pub struct Pic {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
    pub pixels: Vec<u8>, // column major: x*height + y
    pub opaque: Vec<bool>,
}

impl Pic {
    pub fn from_patch(d: &[u8]) -> Option<Pic> {
        if d.len() < 8 {
            return None;
        }
        let w = rd16(d, 0) as i32;
        let h = rd16(d, 2) as i32;
        if w <= 0 || h <= 0 || w > 4096 || h > 4096 || d.len() < 8 + 4 * w as usize {
            return None;
        }
        let mut p = Pic {
            width: w,
            height: h,
            leftoffset: rd16(d, 4) as i32,
            topoffset: rd16(d, 6) as i32,
            pixels: vec![0; (w * h) as usize],
            opaque: vec![false; (w * h) as usize],
        };
        for x in 0..w as usize {
            let mut o = rd32(d, 8 + 4 * x) as usize;
            let mut lasttop: i32 = -1;
            loop {
                if o >= d.len() {
                    break;
                }
                let top = d[o];
                if top == 0xff {
                    break;
                }
                // tall patch support (top <= lasttop means relative)
                let mut topi = top as i32;
                if topi <= lasttop {
                    topi += lasttop;
                }
                lasttop = topi;
                if o + 1 >= d.len() {
                    break;
                }
                let len = d[o + 1] as usize;
                for i in 0..len {
                    let y = topi + i as i32;
                    if y >= 0 && y < h && o + 3 + i < d.len() {
                        let idx = x * h as usize + y as usize;
                        p.pixels[idx] = d[o + 3 + i];
                        p.opaque[idx] = true;
                    }
                }
                o += len + 4;
            }
        }
        Some(p)
    }
}

pub struct Texture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub pic: Pic,
    pub masked: bool,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8], // index into sprite_pics, -1 none
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

pub struct Assets {
    pub playpal: Vec<[u8; 768]>,
    pub colormaps: Vec<[u8; 256]>, // 34
    pub textures: Vec<Texture>,
    pub texture_map: HashMap<String, usize>,
    pub flats: Vec<Vec<u8>>, // 4096 each
    pub flat_names: Vec<String>,
    pub flat_map: HashMap<String, usize>,
    pub sprite_pics: Vec<Pic>,
    pub sprites: Vec<SpriteDef>,
    pub patch_cache: std::cell::RefCell<HashMap<String, Option<std::rc::Rc<Pic>>>>,
    pub skyflatnum: usize,
    pub translations: [[u8; 256]; 3],
}

impl Assets {
    pub fn load(wad: &Wad, sprnames: &[&str]) -> Assets {
        let pal = wad.get("PLAYPAL").expect("PLAYPAL missing");
        let playpal = pal.chunks(768).filter(|c| c.len() == 768).map(|c| c.try_into().unwrap()).collect();
        let cm = wad.get("COLORMAP").expect("COLORMAP missing");
        let colormaps = cm.chunks(256).filter(|c| c.len() == 256).map(|c| c.try_into().unwrap()).collect();
        // patches by name
        let pnames = wad.get("PNAMES").unwrap();
        let np = rd32(pnames, 0) as usize;
        let mut patch_lumps: Vec<Option<usize>> = Vec::new();
        let plist = wad.range("P_START", "P_END");
        let mut pmap: HashMap<String, usize> = HashMap::new();
        for &i in &plist {
            pmap.insert(wad.lumps[i].name.clone(), i);
        }
        for i in 0..np {
            let n = name8(&pnames[4 + 8 * i..12 + 8 * i]);
            patch_lumps.push(pmap.get(&n).copied().or_else(|| wad.find(&n)));
        }
        let mut patch_pics: HashMap<usize, Pic> = HashMap::new();
        let mut textures = Vec::new();
        let mut texture_map = HashMap::new();
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let Some(t) = wad.get(tl) else { continue };
            let n = rd32(t, 0) as usize;
            for i in 0..n {
                let o = rd32(t, 4 + 4 * i) as usize;
                let name = name8(&t[o..o + 8]);
                let w = rd16(t, o + 12) as i32;
                let h = rd16(t, o + 14) as i32;
                let pc = rd16(t, o + 20) as usize;
                let mut pic = Pic {
                    width: w,
                    height: h,
                    leftoffset: 0,
                    topoffset: 0,
                    pixels: vec![0; (w * h) as usize],
                    opaque: vec![false; (w * h) as usize],
                };
                for j in 0..pc {
                    let po = o + 22 + 10 * j;
                    let ox = rd16(t, po) as i32;
                    let oy = rd16(t, po + 2) as i32;
                    let pn = rd16(t, po + 4) as usize;
                    let Some(Some(lump)) = patch_lumps.get(pn) else { continue };
                    let p = patch_pics.entry(*lump).or_insert_with(|| Pic::from_patch(wad.lump(*lump)).unwrap_or_default());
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
                            if p.opaque[si] {
                                let di = (tx * h + ty) as usize;
                                pic.pixels[di] = p.pixels[si];
                                pic.opaque[di] = true;
                            }
                        }
                    }
                }
                let masked = pic.opaque.iter().any(|&b| !b);
                texture_map.entry(name.clone()).or_insert(textures.len());
                textures.push(Texture { name, width: w, height: h, pic, masked });
            }
        }
        let mut flats = Vec::new();
        let mut flat_names = Vec::new();
        let mut flat_map = HashMap::new();
        for i in wad.range("F_START", "F_END") {
            let d = wad.lump(i);
            if d.len() < 4096 {
                continue;
            }
            flat_map.insert(wad.lumps[i].name.clone(), flats.len());
            flat_names.push(wad.lumps[i].name.clone());
            flats.push(d[..4096].to_vec());
        }
        // sprites
        let slist = wad.range("S_START", "S_END");
        let mut sprite_pics = Vec::new();
        let mut sprites = vec![SpriteDef::default(); sprnames.len()];
        let mut by_prefix: HashMap<String, Vec<usize>> = HashMap::new();
        for &i in &slist {
            let n = &wad.lumps[i].name;
            if n.len() >= 6 {
                by_prefix.entry(n[..4].to_string()).or_default().push(i);
            }
        }
        for (si, sn) in sprnames.iter().enumerate() {
            let Some(list) = by_prefix.get(*sn) else { continue };
            let mut frames: Vec<SpriteFrame> = Vec::new();
            let mut set = |frames: &mut Vec<SpriteFrame>, frame: usize, rot: usize, pic: i32, flip: bool| {
                if frames.len() <= frame {
                    frames.resize(frame + 1, SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] });
                }
                let f = &mut frames[frame];
                if rot == 0 {
                    f.rotate = false;
                    for r in 0..8 {
                        f.lump[r] = pic;
                        f.flip[r] = flip;
                    }
                } else {
                    f.rotate = true;
                    f.lump[rot - 1] = pic;
                    f.flip[rot - 1] = flip;
                }
            };
            for &l in list {
                let n = wad.lumps[l].name.as_bytes().to_vec();
                let Some(pic) = Pic::from_patch(wad.lump(l)) else { continue };
                let pi = sprite_pics.len() as i32;
                sprite_pics.push(pic);
                let f = (n[4] as i32 - b'A' as i32) as usize;
                let r = (n[5] as i32 - b'0' as i32) as usize;
                if f < 29 && r <= 8 {
                    set(&mut frames, f, r, pi, false);
                }
                if n.len() >= 8 {
                    let f2 = (n[6] as i32 - b'A' as i32) as usize;
                    let r2 = (n[7] as i32 - b'0' as i32) as usize;
                    if f2 < 29 && r2 <= 8 {
                        set(&mut frames, f2, r2, pi, true);
                    }
                }
            }
            sprites[si] = SpriteDef { frames };
        }
        // player color translations: green ramp 0x70..0x7f -> gray, brown, red
        let mut translations = [[0u8; 256]; 3];
        for i in 0..256 {
            for t in 0..3 {
                translations[t][i] = i as u8;
            }
            if (0x70..=0x7f).contains(&i) {
                translations[0][i] = (0x60 + (i & 0xf)) as u8;
                translations[1][i] = (0x40 + (i & 0xf)) as u8;
                translations[2][i] = (0x20 + (i & 0xf)) as u8;
            }
        }
        let skyflatnum = *flat_map.get("F_SKY1").unwrap_or(&0);
        Assets {
            playpal,
            colormaps,
            textures,
            texture_map,
            flats,
            flat_names,
            flat_map,
            sprite_pics,
            sprites,
            patch_cache: Default::default(),
            skyflatnum,
            translations,
        }
    }
    pub fn texture_num(&self, name: &str) -> i32 {
        if name.starts_with('-') || name.is_empty() {
            return 0;
        }
        self.texture_map.get(&name.to_ascii_uppercase()).map(|&i| i as i32).unwrap_or(0)
    }
    pub fn flat_num(&self, name: &str) -> usize {
        self.flat_map.get(&name.to_ascii_uppercase()).copied().unwrap_or(0)
    }
}

/// Graphic patches (menus, fonts, status bar), loaded on demand.
pub fn patch(wad: &Wad, assets: &Assets, name: &str) -> Option<std::rc::Rc<Pic>> {
    let mut c = assets.patch_cache.borrow_mut();
    if let Some(p) = c.get(name) {
        return p.clone();
    }
    let p = wad.get(name).and_then(Pic::from_patch).map(std::rc::Rc::new);
    c.insert(name.to_string(), p.clone());
    p
}
