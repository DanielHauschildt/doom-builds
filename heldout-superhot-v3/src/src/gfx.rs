//! Graphics resources: textures, flats, sprites, palettes (spec/03 section 5).
use crate::tables::*;
use crate::types::Anim;
use crate::wad::*;

pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub mask: i32,
    /// (originx, originy, patch lump)
    patches: Vec<(i32, i32, usize)>,
    /// lump per column, -1 for composite columns
    pub collump: Vec<i32>,
    pub colofs: Vec<i32>,
    pub compsize: usize,
    pub composite: Option<Vec<u8>>,
}

#[derive(Clone, Copy)]
pub struct SpriteFrame {
    pub rotate: i32,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

pub struct Gfx {
    pub textures: Vec<Texture>,
    pub firstflat: usize,
    pub numflats: usize,
    pub firstsprite: usize,
    /// (width, leftoffset, topoffset) in map units
    pub spriteinfo: Vec<(i32, i32, i32)>,
    pub sprites: Vec<Vec<SpriteFrame>>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    pub translation: [[u8; 256]; 3],
}

/// Iterates over the posts of a patch column: (topdelta, pixels)
pub struct Posts<'a> {
    d: &'a [u8],
    o: usize,
}
impl<'a> Iterator for Posts<'a> {
    type Item = (i32, &'a [u8]);
    fn next(&mut self) -> Option<Self::Item> {
        let top = *self.d.get(self.o)?;
        if top == 0xFF {
            return None;
        }
        let len = *self.d.get(self.o + 1)? as usize;
        let px = self.d.get(self.o + 3..self.o + 3 + len)?;
        self.o += len + 4;
        Some((top as i32, px))
    }
}
pub fn column_ofs(patch: &[u8], x: usize) -> usize {
    i32le(patch, 8 + 4 * x) as usize
}
pub fn posts(patch: &[u8], x: usize) -> Posts<'_> {
    Posts { d: patch, o: column_ofs(patch, x) }
}

impl Gfx {
    pub fn load(wad: &Wad, modified: bool) -> Gfx {
        let textures = load_textures(wad);
        let firstflat = wad.num("F_START") + 1;
        let numflats = wad.num("F_END") - firstflat;
        let firstsprite = wad.num("S_START") + 1;
        let numsprites = wad.num("S_END") - firstsprite;
        let spriteinfo = (firstsprite..firstsprite + numsprites)
            .map(|l| {
                let d = wad.data(l);
                if d.len() < 8 {
                    (0, 0, 0)
                } else {
                    (i16le(d, 0), i16le(d, 4), i16le(d, 6))
                }
            })
            .collect();
        let mut translation = [[0u8; 256]; 3];
        for (t, base) in translation.iter_mut().zip([0x60u8, 0x40, 0x20]) {
            for i in 0..256 {
                t[i] = if (0x70..=0x7F).contains(&i) { base + (i as u8 & 0xF) } else { i as u8 };
            }
        }
        Gfx {
            textures,
            firstflat,
            numflats,
            firstsprite,
            spriteinfo,
            sprites: load_sprites(wad, firstsprite, numsprites, modified),
            colormaps: wad.get("COLORMAP").to_vec(),
            playpal: wad.get("PLAYPAL").to_vec(),
            translation,
        }
    }

    pub fn check_texture(&self, name: &[u8; 8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        self.textures.iter().position(|t| t.name.eq_ignore_ascii_case(name)).map(|i| i as i32)
    }
    pub fn texture(&self, name: &[u8; 8]) -> i32 {
        self.check_texture(name)
            .unwrap_or_else(|| panic!("R_TextureNumForName: {} not found", String::from_utf8_lossy(name)))
    }
    pub fn flat(&self, wad: &Wad, name: &[u8; 8]) -> i32 {
        match wad.check8(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => panic!("R_FlatNumForName: {} not found", String::from_utf8_lossy(name)),
        }
    }

    pub fn switch_list(&self, cutoff: i32) -> Vec<i32> {
        let mut v = Vec::new();
        for (a, b, ep) in SWITCHES.iter() {
            if *ep <= cutoff {
                v.push(self.texture(&name8(a.as_bytes())));
                v.push(self.texture(&name8(b.as_bytes())));
            }
        }
        v
    }

    pub fn anims(&self, wad: &Wad) -> Vec<Anim> {
        let mut v = Vec::new();
        for &(istexture, end, start, speed) in ANIMDEFS.iter() {
            let (e, s) = (name8(end.as_bytes()), name8(start.as_bytes()));
            let (picnum, basepic) = if istexture {
                let Some(b) = self.check_texture(&s) else { continue };
                (self.texture(&e), b)
            } else {
                if wad.check8(&s).is_none() {
                    continue;
                }
                (self.flat(wad, &e), self.flat(wad, &s))
            };
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                panic!("P_InitPicAnims: bad cycle from {start} to {end}");
            }
            v.push(Anim { istexture, picnum, basepic, numpics, speed });
        }
        v
    }

    /// R_GenerateComposite
    pub fn ensure_composite(&mut self, wad: &Wad, t: usize) {
        let tx = &mut self.textures[t];
        if tx.composite.is_some() || tx.compsize == 0 {
            return;
        }
        let mut block = vec![0u8; tx.compsize];
        for &(ox, oy, lump) in &tx.patches {
            let p = wad.data(lump);
            let w = i16le(p, 0);
            for x in ox.max(0)..(ox + w).min(tx.width) {
                if tx.collump[x as usize] >= 0 {
                    continue;
                }
                let base = tx.colofs[x as usize] as usize;
                for (top, px) in posts(p, (x - ox) as usize) {
                    let mut count = px.len() as i32;
                    let mut pos = oy + top;
                    if pos < 0 {
                        count += pos;
                        pos = 0;
                    }
                    count = count.min(tx.height - pos);
                    if count > 0 {
                        let d = base + pos as usize;
                        block[d..d + count as usize].copy_from_slice(&px[..count as usize]);
                    }
                }
            }
        }
        // model of the zone heap behind the block (spec/09 3.1): padding, then the
        // next block's header
        let size = (tx.compsize + 7) & !7;
        block.resize(size + 40, 0);
        block[size..size + 4].copy_from_slice(&(size as i32 + 40).to_le_bytes());
        block[size + 16..size + 20].copy_from_slice(&1i32.to_le_bytes());
        block[size + 20..size + 24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
        tx.composite = Some(block);
    }
}

fn load_textures(wad: &Wad) -> Vec<Texture> {
    let pn = wad.get("PNAMES");
    let lookup: Vec<Option<usize>> =
        (0..i32le(pn, 0) as usize).map(|i| wad.check8(&name8(&pn[4 + 8 * i..12 + 8 * i]))).collect();
    let mut out = Vec::new();
    for lump in ["TEXTURE1", "TEXTURE2"] {
        let Some(l) = wad.check(lump) else {
            if lump == "TEXTURE1" {
                panic!("W_GetNumForName: TEXTURE1 not found!");
            }
            continue;
        };
        let d = wad.data(l);
        for i in 0..i32le(d, 0) as usize {
            let o = i32le(d, 4 + 4 * i) as usize;
            if o > d.len() {
                panic!("R_InitTextures: bad texture directory");
            }
            let name = name8(&d[o..o + 8]);
            let (width, height) = (i16le(d, o + 12), i16le(d, o + 14));
            let patches: Vec<(i32, i32, usize)> = (0..i16le(d, o + 20) as usize)
                .map(|k| {
                    let p = o + 22 + 10 * k;
                    let lump = lookup[i16le(d, p + 4) as usize].unwrap_or_else(|| {
                        panic!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&name))
                    });
                    (i16le(d, p), i16le(d, p + 2), lump)
                })
                .collect();
            let mut j = 1;
            while j * 2 <= width {
                j <<= 1;
            }
            let mut t = Texture {
                name,
                width,
                height,
                mask: j - 1,
                patches,
                collump: vec![0; width as usize],
                colofs: vec![0; width as usize],
                compsize: 0,
                composite: None,
            };
            generate_lookup(wad, &mut t);
            out.push(t);
        }
    }
    out
}

fn generate_lookup(wad: &Wad, t: &mut Texture) {
    let mut count = vec![0; t.width as usize];
    for &(ox, _, lump) in &t.patches {
        let p = wad.data(lump);
        for x in ox.max(0)..(ox + i16le(p, 0)).min(t.width) {
            let xi = x as usize;
            count[xi] += 1;
            t.collump[xi] = lump as i32;
            t.colofs[xi] = i32le(p, 8 + 4 * (x - ox) as usize) + 3;
        }
    }
    for x in 0..t.width as usize {
        if count[x] == 0 {
            return; // quirk: stops processing
        }
        if count[x] > 1 {
            t.collump[x] = -1;
            t.colofs[x] = t.compsize as i32;
            if t.compsize > 0x10000 - t.height as usize {
                panic!("R_GenerateLookup: texture {} is >64k", String::from_utf8_lossy(&t.name));
            }
            t.compsize += t.height as usize;
        }
    }
}

fn load_sprites(wad: &Wad, first: usize, num: usize, modified: bool) -> Vec<Vec<SpriteFrame>> {
    let none = SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] };
    let mut out = Vec::new();
    for name in SPRNAMES.iter() {
        let mut temp = [none; 29];
        let mut max = -1i32;
        let mut install = |lump: usize, fr: u8, rot: u8, flip: bool| {
            let (frame, rot) = (fr.wrapping_sub(b'A') as usize, rot.wrapping_sub(b'0') as usize);
            if frame >= 29 || rot > 8 {
                panic!("R_InstallSpriteLump: Bad frame characters in lump {lump}");
            }
            max = max.max(frame as i32);
            let f = &mut temp[frame];
            let l = lump as i32 - first as i32;
            if rot == 0 {
                if f.rotate != -1 {
                    panic!("R_InitSprites: Sprite {name} frame {} has a conflicting rot=0 lump", fr as char);
                }
                *f = SpriteFrame { rotate: 0, lump: [l; 8], flip: [flip; 8] };
            } else {
                if f.rotate == 0 {
                    panic!("R_InitSprites: Sprite {name} frame {} has rotations and a rot=0 lump", fr as char);
                }
                f.rotate = 1;
                if f.lump[rot - 1] != -1 {
                    panic!("R_InitSprites: Sprite {name} : {} : {rot} has two lumps mapped to it", fr as char);
                }
                f.lump[rot - 1] = l;
                f.flip[rot - 1] = flip;
            }
        };
        for l in first..first + num {
            let n = &wad.lumps[l].name;
            if &n[..4] == name.as_bytes() {
                let patched = if modified { wad.check8(n).unwrap_or(l) } else { l };
                install(patched, n[4], n[5], false);
                if n[6] != 0 {
                    install(l, n[6], n[7], true);
                }
            }
        }
        let frames = &temp[..(max + 1) as usize];
        for (i, f) in frames.iter().enumerate() {
            if f.rotate == -1 {
                panic!("R_InitSprites: No patches found for {name} frame {}", (b'A' + i as u8) as char);
            }
            if f.lump.contains(&-1) {
                panic!("R_InitSprites: Sprite {name} frame {} is missing rotations", (b'A' + i as u8) as char);
            }
        }
        out.push(frames.to_vec());
    }
    out
}
