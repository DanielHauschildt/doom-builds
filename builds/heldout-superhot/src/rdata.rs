//! Chapter 03 §5: textures, flats, sprites, colormaps.
use crate::data::*;
use crate::math::*;
use crate::wad::*;

pub struct TexPatch { pub ox: i32, pub oy: i32, pub lump: usize }
pub struct Texture {
    pub name: [u8; 8], pub width: i32, pub height: i32, pub widthmask: i32, pub patches: Vec<TexPatch>,
    /// Per column: lump number, or -1 for the composite block.
    pub collump: Vec<i32>, pub colofs: Vec<i32>, pub compositesize: i32,
    pub composite: Option<Vec<u8>>,
}
#[derive(Clone, Copy)]
pub struct SprFrame { pub rotate: i32, pub lump: [i32; 8], pub flip: [bool; 8] }
#[derive(Default)]
pub struct RData {
    pub textures: Vec<Texture>,
    pub texturetranslation: Vec<i32>,
    pub firstflat: usize, pub numflats: usize, pub flattranslation: Vec<i32>, pub skyflatnum: i32,
    pub firstsprite: usize, pub spritewidth: Vec<i32>, pub spriteoffset: Vec<i32>, pub spritetop: Vec<i32>,
    pub sprites: Vec<Vec<SprFrame>>,
    pub colormaps: Vec<u8>, pub playpal: Vec<u8>, pub translations: Vec<Vec<u8>>,
    /// The packed "longest texture name → number" lookup, first definition wins.
    names: std::collections::HashMap<[u8; 8], i32>,
}
fn upname(b: &[u8]) -> [u8; 8] {
    let mut k = [0u8; 8];
    for (i, &c) in b.iter().take(8).enumerate() { if c == 0 { break; } k[i] = c.to_ascii_uppercase(); }
    k
}
impl Default for TexPatch { fn default() -> Self { TexPatch { ox: 0, oy: 0, lump: 0 } } }
impl RData {
    pub fn check_texture(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') { return 0; }
        self.names.get(&upname(name)).copied().unwrap_or(-1)
    }
    pub fn texture_num(&self, name: &[u8]) -> i32 {
        let i = self.check_texture(name);
        if i == -1 { fatal(&format!("R_TextureNumForName: {} not found", String::from_utf8_lossy(name))); }
        i
    }
    pub fn load(w: &Wad) -> RData {
        let mut r = RData::default();
        r.load_textures(w);
        r.firstflat = w.get("F_START") + 1;
        r.numflats = w.get("F_END") - r.firstflat;
        r.flattranslation = (0..=r.numflats as i32).collect();
        let sky = w.check("F_SKY1");
        if sky < 0 { fatal("R_FlatNumForName: F_SKY1 not found"); }
        r.skyflatnum = sky - r.firstflat as i32;
        r.load_sprites(w);
        r.colormaps = w.named("COLORMAP").to_vec();
        r.playpal = w.named("PLAYPAL").to_vec();
        r.translations = vec![vec![0; 256]; 3];
        for i in 0..256usize {
            for (t, base) in [0x60u8, 0x40, 0x20].into_iter().enumerate() {
                r.translations[t][i] = if (0x70..=0x7F).contains(&i) { base + (i as u8 & 15) } else { i as u8 };
            }
        }
        r
    }
    fn load_textures(&mut self, w: &Wad) {
        let pn = w.named("PNAMES");
        let lookup: Vec<i32> = (0..i32at(pn, 0) as usize).map(|i| w.check8(raw8(&pn[4 + i * 8..12 + i * 8]))).collect();
        for tl in ["TEXTURE1", "TEXTURE2"] {
            if tl == "TEXTURE2" && w.check(tl) < 0 { break; }
            let d = w.named(tl);
            for i in 0..i32at(d, 0) as usize {
                let o = i32at(d, 4 + i * 4) as usize;
                if o > d.len() { fatal("R_InitTextures: bad texture directory"); }
                let d = &d[o..];
                let name = upname(&d[..8]);
                let (width, height) = (i16at(d, 12), i16at(d, 14));
                let mut patches = Vec::new();
                for j in 0..i16at(d, 20) as usize {
                    let p = &d[22 + j * 10..];
                    let lump = lookup[i16at(p, 4) as usize];
                    if lump == -1 { fatal(&format!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&name))); }
                    patches.push(TexPatch { ox: i16at(p, 0), oy: i16at(p, 2), lump: lump as usize });
                }
                let mut j = 1;
                while j * 2 <= width { j <<= 1; }
                let mut t = Texture { name, width, height, widthmask: j - 1, patches, collump: vec![0; width as usize], colofs: vec![0; width as usize], compositesize: 0, composite: None };
                t.generate_lookup(w);
                self.names.entry(name).or_insert(self.textures.len() as i32);
                self.textures.push(t);
            }
        }
        self.texturetranslation = (0..=self.textures.len() as i32).collect();
    }
    fn load_sprites(&mut self, w: &Wad) {
        self.firstsprite = w.get("S_START") + 1;
        let end = w.get("S_END");
        for i in self.firstsprite..end {
            let d = w.data(i);
            let (a, b, c) = if d.len() >= 8 { (i16at(d, 0), i16at(d, 4), i16at(d, 6)) } else { (0, 0, 0) };
            self.spritewidth.push(a << 16);
            self.spriteoffset.push(b << 16);
            self.spritetop.push(c << 16);
        }
        for sname in SPRNAMES.iter() {
            let mut tmp = [SprFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe = -1i32;
            for l in self.firstsprite..end {
                let n = w.lumps[l].name;
                if &n[..4] != sname.as_bytes() { continue; }
                let mut install = |f: u8, rot: u8, flip: bool| {
                    let (f, rot) = (f.wrapping_sub(b'A') as usize, rot.wrapping_sub(b'0') as usize);
                    if f >= 29 || rot > 8 { fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {l}")); }
                    maxframe = maxframe.max(f as i32);
                    let rel = (l - self.firstsprite) as i32;
                    let t = &mut tmp[f];
                    if rot == 0 {
                        if t.rotate != -1 { fatal(&format!("R_InitSprites: Sprite {sname} frame {f} has rotations and a rot=0 lump")); }
                        *t = SprFrame { rotate: 0, lump: [rel; 8], flip: [flip; 8] };
                    } else {
                        if t.rotate == 0 || t.lump[rot - 1] != -1 { fatal(&format!("R_InitSprites: Sprite {sname} frame {f} has two lumps mapped to it")); }
                        t.rotate = 1; t.lump[rot - 1] = rel; t.flip[rot - 1] = flip;
                    }
                };
                install(n[4], n[5], false);
                if n[6] != 0 { install(n[6], n[7], true); }
            }
            let frames = tmp[..(maxframe + 1) as usize].to_vec();
            for (f, t) in frames.iter().enumerate() {
                if t.rotate == -1 { fatal(&format!("R_InitSprites: No patches found for {sname} frame {f}")); }
                if t.lump.contains(&-1) { fatal(&format!("R_InitSprites: Sprite {sname} frame {f} is missing rotations")); }
            }
            self.sprites.push(frames);
        }
    }
    pub fn generate_composite(&mut self, w: &Wad, t: usize) {
        if self.textures[t].composite.is_none() { let c = self.textures[t].build_composite(w); self.textures[t].composite = Some(c); }
    }
}
impl Texture {
    fn generate_lookup(&mut self, w: &Wad) {
        let mut count = vec![0; self.width as usize];
        for p in &self.patches {
            let d = w.data(p.lump);
            let (x1, x2) = (p.ox, (p.ox + i16at(d, 0)).min(self.width));
            for x in x1.max(0)..x2 {
                count[x as usize] += 1;
                self.collump[x as usize] = p.lump as i32;
                self.colofs[x as usize] = i32at(d, 8 + (x - x1) as usize * 4) + 3;
            }
        }
        for x in 0..self.width as usize {
            if count[x] == 0 { return; }
            if count[x] > 1 {
                self.collump[x] = -1;
                self.colofs[x] = self.compositesize;
                if self.compositesize > 0x10000 - self.height { fatal("R_GenerateLookup: texture is >64k"); }
                self.compositesize += self.height;
            }
        }
    }
    fn build_composite(&self, w: &Wad) -> Vec<u8> {
        let mut block = vec![0u8; self.compositesize as usize];
        for p in &self.patches {
            let d = w.data(p.lump);
            let (x1, x2) = (p.ox, (p.ox + i16at(d, 0)).min(self.width));
            for x in x1.max(0)..x2 {
                if self.collump[x as usize] >= 0 { continue; }
                let mut o = i32at(d, 8 + (x - x1) as usize * 4) as usize;
                while o + 1 < d.len() && d[o] != 0xFF {
                    let (mut pos, mut n) = (p.oy + d[o] as i32, d[o + 1] as i32);
                    if pos < 0 { n += pos; pos = 0; }
                    if pos + n > self.height { n = self.height - pos; }
                    if n > 0 {
                        let dst = (self.colofs[x as usize] + pos) as usize;
                        block[dst..dst + n as usize].copy_from_slice(&d[o + 3..o + 3 + n as usize]);
                    }
                    o += d[o + 1] as usize + 4;
                }
            }
        }
        block
    }
}
