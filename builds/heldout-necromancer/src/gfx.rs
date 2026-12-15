//! Texture, flat, sprite and colormap data (spec ch03 §5, ch09 §3).
use crate::tables::SPRNAMES;
use crate::wad::{name8, rd16, rd32, Wad};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct TexPatch {
    pub x: i32,
    pub y: i32,
    pub lump: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
    pub widthmask: i32,
    /// per column: patch lump (or -1 = composite) and byte offset
    pub collump: Vec<i32>,
    pub colofs: Vec<u32>,
    pub compositesize: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct SpriteFrame {
    pub rotate: i32,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Default)]
pub struct Gfx {
    pub textures: Vec<Texture>,
    texindex: HashMap<[u8; 8], usize>,
    pub firstflat: usize,
    pub numflats: usize,
    pub skyflatnum: i32,
    pub textrans: Vec<usize>,
    pub flattrans: Vec<usize>,
    pub firstspritelump: usize,
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,
    pub sprites: Vec<Vec<SpriteFrame>>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    pub translations: Vec<u8>,
}

impl Gfx {
    pub fn load(wad: &Wad, modified: bool) -> Gfx {
        let mut g = Gfx::default();
        g.load_textures(wad);
        let ff = wad.get("F_START") + 1;
        let lf = wad.get("F_END");
        g.firstflat = ff;
        g.numflats = lf - ff;
        g.skyflatnum = g.flat_num(wad, b"F_SKY1");
        g.textrans = (0..=g.textures.len()).collect();
        g.flattrans = (0..=g.numflats).collect();
        g.load_sprites(wad, modified);
        g.colormaps = wad.by_name("COLORMAP").to_vec();
        g.playpal = wad.by_name("PLAYPAL").to_vec();
        for base in [0x60u8, 0x40, 0x20] {
            g.translations
                .extend((0..=255u8).map(|i| if (0x70..=0x7F).contains(&i) { base + (i & 15) } else { i }));
        }
        g
    }

    pub fn check_texture(&self, name: &[u8]) -> Option<usize> {
        if name.first() == Some(&b'-') {
            return Some(0);
        }
        self.texindex.get(&name8(name, true)).copied()
    }
    pub fn texture_num(&self, name: &[u8]) -> usize {
        self.check_texture(name)
            .unwrap_or_else(|| panic!("R_TextureNumForName: {} not found", String::from_utf8_lossy(name)))
    }
    pub fn texture_height(&self, t: usize) -> i32 {
        self.textures[t].height << 16
    }
    pub fn flat_num(&self, wad: &Wad, name: &[u8]) -> i32 {
        match wad.check8(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => panic!("R_FlatNumForName: {} not found", String::from_utf8_lossy(name)),
        }
    }

    fn load_textures(&mut self, wad: &Wad) {
        let pn = wad.by_name("PNAMES");
        let n = rd32(pn, 0) as usize;
        let lookup: Vec<Option<usize>> = (0..n).map(|i| wad.check8(&pn[4 + i * 8..12 + i * 8])).collect();
        for lump in ["TEXTURE1", "TEXTURE2"] {
            let Some(l) = wad.check(lump) else {
                if lump == "TEXTURE1" {
                    panic!("W_GetNumForName: TEXTURE1 not found!");
                }
                continue;
            };
            let d = wad.data(l);
            for i in 0..rd32(d, 0) as usize {
                let o = rd32(d, 4 + i * 4) as usize;
                if o > d.len() {
                    panic!("R_InitTextures: bad texture directory");
                }
                let mut t = Texture {
                    name: name8(&d[o..o + 8], true),
                    width: rd16(d, o + 12) as i32,
                    height: rd16(d, o + 14) as i32,
                    ..Texture::default()
                };
                for p in 0..rd16(d, o + 20) as usize {
                    let q = o + 22 + p * 10;
                    let Some(Some(lump)) = lookup.get(rd16(d, q + 4) as usize) else {
                        panic!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&t.name));
                    };
                    t.patches.push(TexPatch { x: rd16(d, q) as i32, y: rd16(d, q + 2) as i32, lump: *lump });
                }
                let mut j = 1;
                while j * 2 <= t.width {
                    j <<= 1;
                }
                t.widthmask = j - 1;
                generate_lookup(wad, &mut t);
                self.texindex.entry(t.name).or_insert(self.textures.len());
                self.textures.push(t);
            }
        }
    }

    fn load_sprites(&mut self, wad: &Wad, modified: bool) {
        let first = wad.get("S_START") + 1;
        let end = wad.get("S_END");
        self.firstspritelump = first;
        for l in first..end {
            let d = wad.data(l);
            let f = |o| if d.len() >= 8 { (rd16(d, o) as i32) << 16 } else { 0 };
            self.spritewidth.push(f(0));
            self.spriteoffset.push(f(4));
            self.spritetopoffset.push(f(6));
        }
        for name in SPRNAMES {
            let mut tmp = [SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut max: i32 = -1;
            let mut install = |l: usize, frame: u8, rot: u8, flip: bool| {
                let frame = frame.wrapping_sub(b'A') as usize;
                let rot = rot.wrapping_sub(b'0') as usize;
                if frame >= 29 || rot > 8 {
                    panic!("R_InstallSpriteLump: Bad frame characters in lump {l}");
                }
                max = max.max(frame as i32);
                let rel = l as i32 - first as i32;
                let f = &mut tmp[frame];
                if rot == 0 {
                    if f.rotate != -1 {
                        panic!("R_InitSprites: Sprite {name} frame {frame} has a conflicting rot=0 lump");
                    }
                    *f = SpriteFrame { rotate: 0, lump: [rel; 8], flip: [flip; 8] };
                } else {
                    if f.rotate == 0 || f.lump[rot - 1] != -1 {
                        panic!("R_InitSprites: Sprite {name} frame {frame} rot {rot} has two lumps mapped to it");
                    }
                    f.rotate = 1;
                    f.lump[rot - 1] = rel;
                    f.flip[rot - 1] = flip;
                }
            };
            for l in first..end {
                let n = &wad.lumps[l].name;
                if &n[0..4] != name.as_bytes() {
                    continue;
                }
                let patched = if modified { wad.check8(n).unwrap_or(l) } else { l };
                install(patched, n[4], n[5], false);
                if n[6] != 0 {
                    install(l, n[6], n[7], true);
                }
            }
            let frames: Vec<SpriteFrame> = tmp[..(max + 1) as usize].to_vec();
            for (i, f) in frames.iter().enumerate() {
                if f.rotate == -1 {
                    panic!("R_InitSprites: No patches found for {name} frame {i}");
                }
                if f.lump.contains(&-1) {
                    panic!("R_InitSprites: Sprite {name} frame {i} is missing rotations");
                }
            }
            self.sprites.push(frames);
        }
    }
}

/// R_GenerateLookup
fn generate_lookup(wad: &Wad, t: &mut Texture) {
    let w = t.width.max(0) as usize;
    let mut count = vec![0u8; w];
    t.collump = vec![0; w];
    t.colofs = vec![0; w];
    for p in &t.patches {
        let d = wad.data(p.lump);
        let x2 = (p.x + rd16(d, 0) as i32).min(t.width);
        for x in p.x.max(0)..x2 {
            count[x as usize] = count[x as usize].saturating_add(1);
            t.collump[x as usize] = p.lump as i32;
            t.colofs[x as usize] = (rd32(d, 8 + 4 * (x - p.x) as usize) + 3) as u32;
        }
    }
    for x in 0..w {
        if count[x] == 0 {
            return; // "column without a patch": stops processing
        }
        if count[x] > 1 {
            t.collump[x] = -1;
            t.colofs[x] = t.compositesize as u32;
            t.compositesize += t.height as usize;
        }
    }
}
