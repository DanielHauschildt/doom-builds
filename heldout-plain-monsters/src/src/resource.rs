//! Textures, flats, sprites, colormaps (spec/03 §5, spec/09 §3-4).
use crate::fixed::*;
use crate::tables::*;
use crate::wad::*;

struct TexPatch {
    x: i32,
    y: i32,
    lump: i32,
}
struct Texture {
    name: [u8; 8],
    width: i32,
    height: i32,
    patches: Vec<TexPatch>,
    /// per column: lump (or -1 = composite) and byte offset
    collump: Vec<i32>,
    colofs: Vec<u32>,
    compositesize: usize,
    composite: Vec<u8>,
}
#[derive(Clone, Copy)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}
#[derive(Default)]
pub struct Resources {
    textures: Vec<Texture>,
    pub textureheight: Vec<i32>,
    pub widthmask: Vec<i32>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub firstflat: i32,
    pub skyflatnum: i32,
    pub firstsprite: usize,
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,
    pub sprites: Vec<Vec<SpriteFrame>>,
    pub colormaps: Vec<u8>,
    pub translation: [Vec<u8>; 3],
}

/// Calls `f(topdelta, post data)` for every post of a patch column.
pub fn posts(lump: &[u8], ofs: usize, mut f: impl FnMut(usize, &[u8])) {
    let mut p = ofs;
    while p + 1 < lump.len() && lump[p] != 0xff {
        let len = lump[p + 1] as usize;
        let end = (p + 3 + len).min(lump.len());
        f(lump[p] as usize, &lump[(p + 3).min(end)..end]);
        p += len + 4;
    }
}
pub fn column_ofs(lump: &[u8], col: i32) -> usize {
    i32at(lump, 8 + 4 * col as usize) as usize
}

impl Resources {
    pub fn load(&mut self, wad: &Wad, modified: bool) {
        self.load_textures(wad);
        self.firstflat = wad.get("F_START") as i32 + 1;
        let numflats = wad.get("F_END") as i32 - self.firstflat;
        self.flattranslation = (0..=numflats).collect();
        self.skyflatnum = self.flat_num(wad, b"F_SKY1");
        self.load_sprites(wad, modified);
        self.colormaps = wad.lump("COLORMAP").to_vec();
        for (t, base) in [0x60u8, 0x40, 0x20].into_iter().enumerate() {
            self.translation[t] = (0..=255u8).map(|i| if (0x70..=0x7f).contains(&i) { base + (i & 15) } else { i }).collect();
        }
    }
    fn load_textures(&mut self, wad: &Wad) {
        let pn = wad.lump("PNAMES");
        let lookup: Vec<i32> = (0..i32at(pn, 0) as usize).map(|i| wad.check8(&pn[4 + 8 * i..12 + 8 * i])).collect();
        for l in ["TEXTURE1", "TEXTURE2"] {
            if wad.check(l) < 0 && l == "TEXTURE2" {
                continue;
            }
            let d = wad.lump(l);
            for i in 0..i32at(d, 0) as usize {
                let o = i32at(d, 4 + 4 * i) as usize;
                if o > d.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let t = &d[o..];
                let patches = (0..i16at(t, 20) as usize)
                    .map(|p| {
                        let m = &t[22 + 10 * p..];
                        let lump = lookup.get(i16at(m, 4) as usize).copied().unwrap_or(-1);
                        if lump < 0 {
                            fatal(&format!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&t[..8])));
                        }
                        TexPatch { x: i16at(m, 0) as i32, y: i16at(m, 2) as i32, lump }
                    })
                    .collect();
                let mut t = Texture {
                    name: name8(&t[..8]),
                    width: i16at(t, 12) as i32,
                    height: i16at(t, 14) as i32,
                    patches,
                    collump: vec![],
                    colofs: vec![],
                    compositesize: 0,
                    composite: vec![],
                };
                t.lookup(wad);
                let mut j = 1;
                while j * 2 <= t.width {
                    j <<= 1;
                }
                self.widthmask.push(j - 1);
                self.textureheight.push(t.height << 16);
                self.textures.push(t);
            }
        }
        self.texturetranslation = (0..=self.textures.len() as i32).collect();
    }
    /// Builds the composite blocks (only needed for drawing).
    pub fn build_composites(&mut self, wad: &Wad) {
        self.textures.iter_mut().for_each(|t| t.generate(wad));
    }
    pub fn check_texture(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') {
            return 0;
        }
        let n = name8(name);
        self.textures.iter().position(|t| t.name.eq_ignore_ascii_case(&n)).map_or(-1, |i| i as i32)
    }
    pub fn texture_num8(&self, name: &[u8]) -> i32 {
        match self.check_texture(name) {
            -1 => fatal(&format!("R_TextureNumForName: {} not found", String::from_utf8_lossy(name))),
            n => n,
        }
    }
    pub fn texture_num(&self, name: &str) -> i32 {
        self.texture_num8(name.as_bytes())
    }
    pub fn flat_num(&self, wad: &Wad, name: &[u8]) -> i32 {
        match wad.check8(name) {
            -1 => fatal(&format!("R_FlatNumForName: {} not found", String::from_utf8_lossy(name))),
            n => n - self.firstflat,
        }
    }
    /// R_GetColumn: buffer, byte position, and whether it is a composite.
    pub fn column<'a>(&'a self, wad: &'a Wad, tex: i32, col: i32) -> (&'a [u8], usize, bool) {
        let t = &self.textures[tex as usize];
        let c = (col & self.widthmask[tex as usize]) as usize;
        let ofs = t.colofs[c] as usize;
        if t.collump[c] > 0 {
            (wad.data(t.collump[c] as usize), ofs, false)
        } else {
            (&t.composite, ofs, true)
        }
    }

    fn load_sprites(&mut self, wad: &Wad, modified: bool) {
        let first = wad.get("S_START") + 1;
        let end = wad.get("S_END");
        self.firstsprite = first;
        for l in first..end {
            let d = wad.data(l);
            let f = |o| if d.len() >= 8 { (i16at(d, o) as i32) << 16 } else { 0 };
            self.spritewidth.push(f(0));
            self.spriteoffset.push(f(4));
            self.spritetopoffset.push(f(6));
        }
        for name in SPRNAMES {
            let mut tmp = [(-1i32, [-1i32; 8], [false; 8]); 29];
            let mut maxframe = -1i32;
            let mut install = |lump: usize, frame: u8, rot: u8, flip: bool| {
                let (f, r) = (frame.wrapping_sub(b'A') as usize, rot.wrapping_sub(b'0') as usize);
                if f >= 29 || r > 8 {
                    fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {lump}"));
                }
                maxframe = maxframe.max(f as i32);
                let rel = lump as i32 - first as i32;
                let t = &mut tmp[f];
                if r == 0 {
                    if t.0 != -1 {
                        fatal(&format!("R_InitSprites: Sprite {name} frame {} has conflicting rot=0 lump", frame as char));
                    }
                    *t = (0, [rel; 8], [flip; 8]);
                    return;
                }
                if t.0 == 0 || t.1[r - 1] != -1 {
                    fatal(&format!("R_InitSprites: Sprite {name} frame {} has conflicting rotations", frame as char));
                }
                t.0 = 1;
                t.1[r - 1] = rel;
                t.2[r - 1] = flip;
            };
            for l in first..end {
                let n = wad.lumps[l].name;
                if n[..4] != *name.as_bytes() {
                    continue;
                }
                let patched = if modified { wad.check8(&n) as usize } else { l };
                install(patched, n[4], n[5], false);
                if n[6] != 0 {
                    install(l, n[6], n[7], true);
                }
            }
            let frames = tmp[..(maxframe + 1) as usize]
                .iter()
                .enumerate()
                .map(|(f, t)| {
                    if t.0 == -1 || t.1.contains(&-1) {
                        fatal(&format!("R_InitSprites: Sprite {name} frame {} is missing rotations", (b'A' + f as u8) as char));
                    }
                    SpriteFrame { rotate: t.0 == 1, lump: t.1, flip: t.2 }
                })
                .collect();
            self.sprites.push(frames);
        }
    }
}

impl Texture {
    fn covered(&self, p: &TexPatch, lump: &[u8]) -> std::ops::Range<i32> {
        p.x.max(0)..(p.x + i16at(lump, 0) as i32).min(self.width)
    }
    /// R_GenerateLookup
    fn lookup(&mut self, wad: &Wad) {
        let w = self.width as usize;
        let mut count = vec![0; w];
        self.collump = vec![0; w];
        self.colofs = vec![0; w];
        for p in &self.patches {
            let d = wad.data(p.lump as usize);
            for x in self.covered(p, d) {
                count[x as usize] += 1;
                self.collump[x as usize] = p.lump;
                self.colofs[x as usize] = column_ofs(d, x - p.x) as u32 + 3;
            }
        }
        for x in 0..w {
            if count[x] == 0 {
                return;
            }
            if count[x] > 1 {
                self.collump[x] = -1;
                self.colofs[x] = self.compositesize as u32;
                if self.compositesize > 0x10000 - self.height as usize {
                    fatal("R_GenerateLookup: texture is >64k");
                }
                self.compositesize += self.height as usize;
            }
        }
    }
    /// R_GenerateComposite
    fn generate(&mut self, wad: &Wad) {
        let size = (self.compositesize + 7) & !7;
        let mut block = vec![0u8; size + 40];
        for p in &self.patches {
            let d = wad.data(p.lump as usize);
            for x in self.covered(p, d) {
                if self.collump[x as usize] >= 0 {
                    continue;
                }
                let base = self.colofs[x as usize] as usize;
                posts(d, column_ofs(d, x - p.x), |top, px| {
                    let mut pos = p.y + top as i32;
                    let mut n = px.len() as i32;
                    if pos < 0 {
                        n += pos;
                        pos = 0;
                    }
                    n = n.min(self.height - pos);
                    if n > 0 {
                        let at = base + pos as usize;
                        block[at..at + n as usize].copy_from_slice(&px[..n as usize]);
                    }
                });
            }
        }
        // What follows the block in the original's heap (spec/09 §3.1).
        block[size..size + 4].copy_from_slice(&(size as i32 + 40).to_le_bytes());
        block[size + 16] = 1;
        block[size + 20..size + 24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
        self.composite = block;
    }
}
