//! Pictures from the game file: textures, flats, sprites, palettes (chapter 03 §4).
use crate::wad::*;

pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    /// largest power of two not above the width, minus 1
    pub widthmask: i32,
    /// column-major pixels, width*height
    pub pixels: Vec<u8>,
    /// 1 where a patch covers the pixel
    pub mask: Vec<u8>,
    pub masked: bool,
}

#[derive(Clone, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

pub struct Assets {
    pub textures: Vec<Texture>,
    pub firstflat: usize,
    pub numflats: usize,
    pub firstsprite: usize,
    pub sprites: Vec<SpriteDef>,
    pub playpal: Vec<u8>,
    pub colormaps: Vec<u8>,
    pub skyflatnum: i32,
    /// translation of texture numbers and flat numbers for animations (chapter 08 §11.1)
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
}

/// A picture in the patch format.
pub struct Patch<'a> {
    pub data: &'a [u8],
}

impl<'a> Patch<'a> {
    pub fn new(data: &'a [u8]) -> Patch<'a> {
        Patch { data }
    }
    pub fn width(&self) -> i32 {
        rd_i16(self.data, 0) as i32
    }
    pub fn height(&self) -> i32 {
        rd_i16(self.data, 2) as i32
    }
    pub fn leftoffset(&self) -> i32 {
        rd_i16(self.data, 4) as i32
    }
    pub fn topoffset(&self) -> i32 {
        rd_i16(self.data, 6) as i32
    }
    /// Iterate over the posts of a column: (top row, pixel slice)
    pub fn posts(&self, col: i32) -> Vec<(i32, &'a [u8])> {
        let mut v = Vec::new();
        if col < 0 || col >= self.width() {
            return v;
        }
        let mut o = rd_i32(self.data, 8 + 4 * col as usize) as usize;
        let mut guard = 0;
        while o < self.data.len() && self.data[o] != 0xff && guard < 256 {
            let top = self.data[o] as i32;
            let n = *self.data.get(o + 1).unwrap_or(&0) as usize;
            let s = (o + 3).min(self.data.len());
            let e = (o + 3 + n).min(self.data.len());
            v.push((top, &self.data[s..e]));
            o += n + 4;
            guard += 1;
        }
        v
    }
}

impl Assets {
    pub fn load(wad: &Wad) -> Assets {
        let playpal = wad.get("PLAYPAL").map(|b| b.to_vec()).unwrap_or_else(|| vec![0; 768 * 14]);
        let colormaps = wad.get("COLORMAP").map(|b| b.to_vec()).unwrap_or_else(|| vec![0; 256 * 34]);
        let textures = load_textures(wad);
        let f_start = wad.check_num("F_START").unwrap_or(0);
        let f_end = wad.check_num("F_END").unwrap_or(f_start);
        let firstflat = f_start + 1;
        let numflats = f_end.saturating_sub(firstflat);
        let s_start = wad.check_num("S_START").unwrap_or(0);
        let s_end = wad.check_num("S_END").unwrap_or(s_start);
        let sprites = load_sprites(wad, s_start + 1, s_end);
        let ntex = textures.len();
        let mut a = Assets {
            textures,
            firstflat,
            numflats,
            firstsprite: s_start + 1,
            sprites,
            playpal,
            colormaps,
            skyflatnum: 0,
            texturetranslation: (0..ntex as i32 + 1).collect(),
            flattranslation: (0..numflats as i32 + 1).collect(),
        };
        a.skyflatnum = a.flat_num(wad, "F_SKY1");
        a
    }

    pub fn texture_num(&self, name: &[u8; 8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        self.textures.iter().position(|t| &t.name == name).map(|i| i as i32)
    }

    pub fn texture_num_str(&self, name: &str) -> Option<i32> {
        self.texture_num(&upper_name(name))
    }

    /// The number of a flat: lump number minus the first flat (chapter 03 §4.4).
    pub fn flat_num(&self, wad: &Wad, name: &str) -> i32 {
        match wad.check_num(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }

    pub fn flat_data<'a>(&self, wad: &'a Wad, flat: i32) -> &'a [u8] {
        let l = self.firstflat as i64 + flat as i64;
        if l < 0 || l as usize >= wad.lumps.len() {
            return &[];
        }
        wad.lump(l as usize)
    }

    pub fn texture_height(&self, t: i32) -> i32 {
        self.textures.get(t as usize).map(|t| t.height).unwrap_or(0)
    }
}

fn load_textures(wad: &Wad) -> Vec<Texture> {
    let mut out = Vec::new();
    let pnames = match wad.get("PNAMES") {
        Some(p) => p,
        None => return out,
    };
    let np = rd_i32(pnames, 0).max(0) as usize;
    let mut patchlumps: Vec<Option<usize>> = Vec::with_capacity(np);
    for i in 0..np {
        let n = name8(pnames, 4 + i * 8);
        patchlumps.push(wad.check_num(&name_to_string(&n)));
    }
    for tl in ["TEXTURE1", "TEXTURE2"] {
        let t = match wad.get(tl) {
            Some(t) => t,
            None => continue,
        };
        let n = rd_i32(t, 0).max(0) as usize;
        for i in 0..n {
            let off = rd_i32(t, 4 + 4 * i) as usize;
            if off > t.len() {
                crate::fatal("R_InitTextures: bad texture directory");
            }
            let name = name8(t, off);
            let width = rd_i16(t, off + 12) as i32;
            let height = rd_i16(t, off + 14) as i32;
            let pc = rd_i16(t, off + 20).max(0) as usize;
            let w = width.max(1) as usize;
            let h = height.max(1) as usize;
            let mut pixels = vec![0u8; w * h];
            let mut mask = vec![0u8; w * h];
            for p in 0..pc {
                let po = off + 22 + p * 10;
                let ox = rd_i16(t, po) as i32;
                let oy = rd_i16(t, po + 2) as i32;
                let pn = rd_i16(t, po + 4) as i32;
                let lump = if pn >= 0 { patchlumps.get(pn as usize).copied().flatten() } else { None };
                let lump = match lump {
                    Some(l) => l,
                    None => crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_to_string(&name))),
                };
                let patch = Patch::new(wad.lump(lump));
                let pw = patch.width();
                for c in 0..pw {
                    let x = ox + c;
                    if x < 0 || x >= width {
                        continue;
                    }
                    for (top, px) in patch.posts(c) {
                        for (k, &v) in px.iter().enumerate() {
                            let y = oy + top + k as i32;
                            if y < 0 || y >= height {
                                continue;
                            }
                            let idx = x as usize * h + y as usize;
                            pixels[idx] = v;
                            mask[idx] = 1;
                        }
                    }
                }
            }
            let mut j = 1;
            while j * 2 <= width {
                j *= 2;
            }
            let masked = mask.iter().any(|&m| m == 0);
            out.push(Texture { name, width, height, widthmask: j - 1, pixels, mask, masked });
        }
    }
    out
}

fn load_sprites(wad: &Wad, first: usize, end: usize) -> Vec<SpriteDef> {
    let names = crate::data::SPRITE_NAMES;
    let mut defs = Vec::with_capacity(names.len());
    for sn in names.iter() {
        let sb = sn.as_bytes();
        let mut frames: Vec<SpriteFrame> = Vec::new();
        let mut set: Vec<[bool; 9]> = Vec::new();
        let mut install = |frames: &mut Vec<SpriteFrame>, set: &mut Vec<[bool; 9]>, frame: usize, rot: usize, lump: usize, flip: bool| {
            while frames.len() <= frame {
                frames.push(SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] });
                set.push([false; 9]);
            }
            let f = &mut frames[frame];
            if rot == 0 {
                f.rotate = false;
                for r in 0..8 {
                    f.lump[r] = (lump - first) as i32;
                    f.flip[r] = flip;
                }
                set[frame][0] = true;
            } else {
                f.rotate = true;
                f.lump[rot - 1] = (lump - first) as i32;
                f.flip[rot - 1] = flip;
                set[frame][rot] = true;
            }
        };
        for l in first..end {
            let name = wad.lumps[l].name;
            if &name[0..4] != sb {
                continue;
            }
            let fr = name[4].wrapping_sub(b'A') as usize;
            let rot = name[5].wrapping_sub(b'0') as usize;
            if fr > 28 || rot > 8 {
                continue;
            }
            install(&mut frames, &mut set, fr, rot, l, false);
            if name[6] != 0 {
                let fr2 = name[6].wrapping_sub(b'A') as usize;
                let rot2 = name[7].wrapping_sub(b'0') as usize;
                if fr2 <= 28 && rot2 <= 8 {
                    install(&mut frames, &mut set, fr2, rot2, l, true);
                }
            }
        }
        defs.push(SpriteDef { frames });
    }
    defs
}
