// Textures, flats, sprites, colors (chapter 03 §4).
#![allow(dead_code)]
use crate::wad::*;

#[derive(Clone)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub patch: Option<usize>, // lump number
}

#[derive(Clone)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
    pub widthmask: i32,
    pub collump: Vec<i32>,
    pub colofs: Vec<u16>,
    pub composite: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: i32, // -1 unset, 0 no, 1 yes
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

#[derive(Default)]
pub struct GfxData {
    pub textures: Vec<Texture>,
    pub firstflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub numspritelumps: usize,
    pub sprites: Vec<SpriteDef>,
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    pub skyflatnum: i32,
}

pub fn patch_width(d: &[u8]) -> i32 {
    rd16(d, 0) as i32
}

impl GfxData {
    pub fn load(w: &Wad, sprnames: &[&str], use_pwad_sprites: bool) -> GfxData {
        let mut g = GfxData {
            textures: Vec::new(), firstflat: 0, numflats: 0, firstspritelump: 0, numspritelumps: 0,
            sprites: Vec::new(), spritewidth: Vec::new(), spriteoffset: Vec::new(), spritetopoffset: Vec::new(),
            colormaps: Vec::new(), playpal: Vec::new(), skyflatnum: 0,
        };
        g.init_textures(w);
        g.firstflat = w.get_num("F_START") + 1;
        let lastflat = w.get_num("F_END") - 1;
        g.numflats = lastflat + 1 - g.firstflat;
        g.firstspritelump = w.get_num("S_START") + 1;
        let lastsprite = w.get_num("S_END") - 1;
        g.numspritelumps = lastsprite + 1 - g.firstspritelump;
        for i in 0..g.numspritelumps {
            let d = w.data(g.firstspritelump + i);
            if d.len() >= 8 {
                g.spritewidth.push((rd16(d, 0) as i32) << 16);
                g.spriteoffset.push((rd16(d, 4) as i32) << 16);
                g.spritetopoffset.push((rd16(d, 6) as i32) << 16);
            } else {
                g.spritewidth.push(0);
                g.spriteoffset.push(0);
                g.spritetopoffset.push(0);
            }
        }
        g.init_sprites(w, sprnames, use_pwad_sprites);
        g.colormaps = w.by_name("COLORMAP").to_vec();
        g.playpal = w.by_name("PLAYPAL").to_vec();
        g.skyflatnum = g.flat_num(w, "F_SKY1");
        g
    }

    fn init_textures(&mut self, w: &Wad) {
        let pn = w.by_name("PNAMES");
        let nummappatches = rd32(pn, 0).max(0) as usize;
        let mut patchlookup = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            patchlookup.push(w.check8(&pn[4 + i * 8..4 + i * 8 + 8]));
        }
        let mut lumps = vec![w.get_num("TEXTURE1")];
        if let Some(t2) = w.check("TEXTURE2") {
            lumps.push(t2);
        }
        for &l in &lumps {
            let d = w.data(l);
            let n = rd32(d, 0).max(0) as usize;
            for i in 0..n {
                let off = rd32(d, 4 + i * 4);
                if off < 0 || off as usize > d.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let o = off as usize;
                let mut name = [0u8; 8];
                name.copy_from_slice(&norm8(&d[o..o + 8]));
                let width = rd16(d, o + 12) as i32;
                let height = rd16(d, o + 14) as i32;
                let pc = rd16(d, o + 20) as i32;
                let mut patches = Vec::new();
                for p in 0..pc.max(0) as usize {
                    let po = o + 22 + p * 10;
                    let pnum = rd16(d, po + 4) as i32;
                    let lump = if pnum >= 0 && (pnum as usize) < patchlookup.len() { patchlookup[pnum as usize] } else { None };
                    if lump.is_none() {
                        crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push(TexPatch { originx: rd16(d, po) as i32, originy: rd16(d, po + 2) as i32, patch: lump });
                }
                let mut j = 1;
                while j * 2 <= width {
                    j <<= 1;
                }
                let tex = Texture {
                    name, width, height, patches, widthmask: j - 1,
                    collump: vec![0; width.max(0) as usize], colofs: vec![0; width.max(0) as usize], composite: Vec::new(),
                };
                self.textures.push(tex);
            }
        }
        for t in 0..self.textures.len() {
            self.generate_lookup(w, t);
        }
    }

    fn generate_lookup(&mut self, w: &Wad, t: usize) {
        let tex = &mut self.textures[t];
        let width = tex.width.max(0) as usize;
        let mut patchcount = vec![0u8; width];
        for p in &tex.patches {
            let lump = p.patch.unwrap();
            let d = w.data(lump);
            let pw = rd16(d, 0) as i32;
            let x1 = p.originx;
            let mut x2 = x1 + pw;
            let mut x = if x1 < 0 { 0 } else { x1 };
            if x2 > tex.width {
                x2 = tex.width;
            }
            while x < x2 {
                patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
                tex.collump[x as usize] = lump as i32;
                tex.colofs[x as usize] = (rd32(d, 8 + 4 * (x - x1) as usize).wrapping_add(3)) as u16;
                x += 1;
            }
        }
        let mut compositesize: i32 = 0;
        for x in 0..width {
            if patchcount[x] == 0 {
                eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&tex.name));
                break;
            }
            if patchcount[x] > 1 {
                tex.collump[x] = -1;
                tex.colofs[x] = compositesize as u16;
                if compositesize > 0x10000 - tex.height {
                    crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&tex.name)));
                }
                compositesize += tex.height;
            }
        }
        // generate the composite
        let mut block = vec![0u8; compositesize.max(0) as usize];
        if compositesize > 0 {
            for p in &tex.patches {
                let lump = p.patch.unwrap();
                let d = w.data(lump);
                let pw = rd16(d, 0) as i32;
                let x1 = p.originx;
                let mut x2 = x1 + pw;
                let mut x = if x1 < 0 { 0 } else { x1 };
                if x2 > tex.width {
                    x2 = tex.width;
                }
                while x < x2 {
                    if tex.collump[x as usize] < 0 {
                        let colstart = rd32(d, 8 + 4 * (x - x1) as usize) as usize;
                        let base = tex.colofs[x as usize] as usize;
                        draw_column_in_cache(d, colstart, &mut block, base, p.originy, tex.height);
                    }
                    x += 1;
                }
            }
        }
        tex.composite = block;
    }

    fn init_sprites(&mut self, w: &Wad, names: &[&str], use_pwad: bool) {
        self.sprites = vec![SpriteDef::default(); names.len()];
        let start = self.firstspritelump - 1;
        let end = self.firstspritelump + self.numspritelumps;
        for (i, nm) in names.iter().enumerate() {
            let mut frames = [SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe: i32 = -1;
            let nmb = nm.as_bytes();
            for l in start + 1..end {
                let ln = &w.lumps[l].name;
                if ln[0..4].eq_ignore_ascii_case(&nmb[0..4]) {
                    let frame = ln[4] as i32 - b'A' as i32;
                    let rotation = ln[5] as i32 - b'0' as i32;
                    let patched = if use_pwad { w.check8(ln).unwrap_or(l) } else { l };
                    install_frame(&mut frames, &mut maxframe, (patched - self.firstspritelump) as i32, frame, rotation, false, nm);
                    if ln[6] != 0 {
                        let frame = ln[6] as i32 - b'A' as i32;
                        let rotation = ln[7] as i32 - b'0' as i32;
                        install_frame(&mut frames, &mut maxframe, (l - self.firstspritelump) as i32, frame, rotation, true, nm);
                    }
                }
            }
            if maxframe == -1 {
                continue;
            }
            maxframe += 1;
            for f in 0..maxframe as usize {
                match frames[f].rotate {
                    -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", nm, (f as u8 + b'A') as char)),
                    0 => {}
                    _ => {
                        for r in 0..8 {
                            if frames[f].lump[r] == -1 {
                                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", nm, (f as u8 + b'A') as char));
                            }
                        }
                    }
                }
            }
            self.sprites[i].frames = frames[0..maxframe as usize].to_vec();
        }
    }

    pub fn flat_num(&self, w: &Wad, name: &str) -> i32 {
        match w.check(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }
    pub fn flat_num8(&self, w: &Wad, n: &[u8]) -> i32 {
        match w.check8(n) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name_str(&norm8(n)))),
        }
    }
    pub fn check_texture(&self, n: &[u8]) -> Option<i32> {
        if n[0] == b'-' {
            return Some(0);
        }
        let k = norm8(n);
        self.textures.iter().position(|t| t.name == k).map(|i| i as i32)
    }
    pub fn texture_num(&self, n: &[u8]) -> i32 {
        match self.check_texture(n) {
            Some(i) => i,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(&norm8(n)))),
        }
    }
}

fn install_frame(frames: &mut [SpriteFrame; 29], maxframe: &mut i32, lump: i32, frame: i32, rotation: i32, flipped: bool, nm: &str) {
    if !(0..29).contains(&frame) || !(0..=8).contains(&rotation) {
        crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
    }
    if frame > *maxframe {
        *maxframe = frame;
    }
    let f = &mut frames[frame as usize];
    if rotation == 0 {
        if f.rotate == 0 {
            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multiple rot=0 lump", nm, (frame as u8 + b'A') as char));
        }
        if f.rotate == 1 {
            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", nm, (frame as u8 + b'A') as char));
        }
        f.rotate = 0;
        for r in 0..8 {
            f.lump[r] = lump;
            f.flip[r] = flipped;
        }
        return;
    }
    if f.rotate == 0 {
        crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", nm, (frame as u8 + b'A') as char));
    }
    f.rotate = 1;
    let r = (rotation - 1) as usize;
    if f.lump[r] != -1 {
        crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", nm, (frame as u8 + b'A') as char, (rotation as u8 + b'0') as char));
    }
    f.lump[r] = lump;
    f.flip[r] = flipped;
}

fn draw_column_in_cache(d: &[u8], mut p: usize, cache: &mut [u8], base: usize, originy: i32, cacheheight: i32) {
    while p < d.len() && d[p] != 0xff {
        let topdelta = d[p] as i32;
        let mut count = d[p + 1] as i32;
        let source = p + 3;
        let mut position = originy + topdelta;
        if position < 0 {
            count += position;
            position = 0;
        }
        if position + count > cacheheight {
            count = cacheheight - position;
        }
        if count > 0 {
            for k in 0..count as usize {
                if source + k < d.len() {
                    cache[base + position as usize + k] = d[source + k];
                }
            }
        }
        p += d[p + 1] as usize + 4;
    }
}
