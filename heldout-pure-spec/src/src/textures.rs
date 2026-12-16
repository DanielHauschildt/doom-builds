//! Wall textures, flats, sprites and their animation (spec chapter 03 section 4, 08 section 11, 09 section 7).
use crate::game::Edition;
use crate::tables::*;
use crate::wad::*;
use std::collections::HashMap;

/// How many bytes can be read past the end of a stored picture without a check.
const PAD: usize = 70000;

/// A picture lump (patch format).
pub struct Pic {
    pub width: i32,
    pub height: i32,
    pub left: i32,
    pub top: i32,
    pub data: Vec<u8>,
}

impl Pic {
    pub fn new(d: &[u8]) -> Pic {
        if d.len() < 8 {
            return Pic { width: 0, height: 0, left: 0, top: 0, data: vec![0; 300] };
        }
        let mut data = d.to_vec();
        data.resize(d.len() + 300, 0);
        Pic { width: rd16(d, 0) as i32, height: rd16(d, 2) as i32, left: rd16(d, 4) as i32, top: rd16(d, 6) as i32, data }
    }
    /// Offset of a column.
    pub fn col(&self, x: i32) -> usize {
        let o = 8 + x as usize * 4;
        if o + 4 > self.data.len() {
            return self.data.len();
        }
        rd32(&self.data, o) as u32 as usize
    }
}

/// One column of a texture: where its first pixel lies.
#[derive(Clone, Copy)]
pub struct Col {
    /// number in `patches`, or -1 for the put-together columns of the texture
    pub patch: i32,
    pub ofs: u16,
}

pub struct Texture {
    pub mask: i32,
    pub cols: Vec<Col>,
    /// put-together columns with the bytes that follow them
    pub comp: Vec<u8>,
    pub compsize: usize,
}

#[derive(Clone, Copy)]
pub struct Frame {
    pub rotate: i8,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Default)]
pub struct Textures {
    pub textures: Vec<Texture>,
    pub patches: Vec<Vec<u8>>,
    names: HashMap<[u8; 8], i32>,
    /// heights in fixed point
    pub heights: Vec<i32>,
    pub textrans: Vec<i32>,
    pub firstflat: usize,
    pub numflats: usize,
    pub flattrans: Vec<i32>,
    pub skyflat: i32,
    /// pairs of off and on
    pub switches: Vec<i32>,
    anims: Vec<(bool, i32, i32, i32)>,
    pub sprites: Vec<Vec<Frame>>,
    pub pics: Vec<Pic>,
}

impl Textures {
    pub fn load(w: &Wad, edition: Edition) -> Textures {
        let mut t = Textures::default();
        t.load_textures(w);
        t.firstflat = w.get("F_START") + 1;
        t.numflats = (w.get("F_END") as i64 - t.firstflat as i64).max(0) as usize;
        t.flattrans = (0..t.numflats as i32 + 1).collect();
        t.skyflat = t.flat_num(w, b"F_SKY1");
        let group = match edition {
            Edition::Shareware => 1,
            Edition::Commercial => 3,
            _ => 2,
        };
        for &(off, on, g) in SWITCHES.iter() {
            if g <= group {
                t.switches.push(t.texture_num(off.as_bytes()));
                t.switches.push(t.texture_num(on.as_bytes()));
            }
        }
        for &(wall, first, last, tics) in ANIMS.iter() {
            let (a, b) = if wall {
                if !t.names.contains_key(&name8(first)) {
                    continue;
                }
                (t.texture_num(first.as_bytes()), t.texture_num(last.as_bytes()))
            } else {
                if w.find(first).is_none() {
                    continue;
                }
                (t.flat_num(w, first.as_bytes()), t.flat_num(w, last.as_bytes()))
            };
            if b - a + 1 < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            t.anims.push((wall, a, b - a + 1, tics));
        }
        t.load_sprites(w);
        t
    }

    fn load_textures(&mut self, w: &Wad) {
        let pn = w.lump("PNAMES");
        let n = rd32(pn, 0) as usize;
        let plumps: Vec<Option<usize>> = (0..n).map(|i| w.find8(&pn[4 + i * 8..12 + i * 8])).collect();
        let mut loaded: HashMap<usize, i32> = HashMap::new();
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let d = match w.find(tl) {
                Some(l) => w.data(l),
                None if tl == "TEXTURE2" => continue,
                None => crate::fatal("W_GetNumForName: TEXTURE1 not found!"),
            };
            for i in 0..rd32(d, 0) as usize {
                let o = rd32(d, 4 + i * 4) as usize;
                if o > d.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let name = name8b(&d[o..o + 8]);
                let width = rd16(d, o + 12) as i32;
                let height = rd16(d, o + 14) as i32;
                let np = rd16(d, o + 20) as usize;
                let mut parts = Vec::new();
                for p in 0..np {
                    let e = o + 22 + p * 10;
                    let k = rd16(d, e + 4) as usize;
                    let l = match plumps.get(k) {
                        Some(Some(l)) => *l,
                        _ => crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&name))),
                    };
                    let pi = *loaded.entry(l).or_insert_with(|| {
                        let mut v = w.data(l).to_vec();
                        v.resize(v.len() + PAD.min(400), 0);
                        self.patches.push(v);
                        self.patches.len() as i32 - 1
                    });
                    parts.push((rd16(d, e) as i32, rd16(d, e + 2) as i32, pi));
                }
                self.names.entry(name).or_insert(self.textures.len() as i32);
                let t = Self::build(&self.patches, width, height, &parts, &name);
                self.textures.push(t);
                self.heights.push(height << 16);
            }
        }
        self.textrans = (0..self.textures.len() as i32).collect();
    }

    fn build(patches: &[Vec<u8>], width: i32, height: i32, parts: &[(i32, i32, i32)], name: &[u8; 8]) -> Texture {
        let mut mask = 1;
        while mask * 2 <= width {
            mask *= 2;
        }
        let colofs = |p: &Vec<u8>, c: i32| rd32(p, 8 + c as usize * 4) as usize;
        let w = width.max(0) as usize;
        let mut count = vec![0u8; w];
        let mut cols = vec![Col { patch: -1, ofs: 0 }; w.max(1)];
        for &(ox, _, p) in parts {
            let d = &patches[p as usize];
            let pw = rd16(d, 0) as i32;
            for x in ox.max(0)..(ox + pw).min(width) {
                count[x as usize] = count[x as usize].wrapping_add(1);
                cols[x as usize] = Col { patch: p, ofs: (colofs(d, x - ox) + 3) as u16 };
            }
        }
        let mut size = 0usize;
        for x in 0..w {
            if count[x] == 0 {
                println!("R_GenerateLookup: column without a patch ({})", String::from_utf8_lossy(name));
                break;
            }
            if count[x] > 1 {
                if size as i32 > 0x10000 - height {
                    crate::fatal("R_GenerateLookup: texture is >64k");
                }
                cols[x] = Col { patch: -1, ofs: size as u16 };
                size += height as usize;
            }
        }
        let mut comp = vec![0u8; size];
        for &(ox, oy, p) in parts {
            let d = &patches[p as usize];
            let pw = rd16(d, 0) as i32;
            for x in ox.max(0)..(ox + pw).min(width) {
                let c = cols[x as usize];
                if c.patch >= 0 || count[x as usize] < 2 {
                    continue;
                }
                let base = c.ofs as usize;
                let mut q = colofs(d, x - ox);
                while d[q] != 255 {
                    let n = d[q + 1] as i32;
                    let (mut pos, mut cnt) = (oy + d[q] as i32, n);
                    if pos < 0 {
                        cnt += pos;
                        pos = 0;
                    }
                    if pos + cnt > height {
                        cnt = height - pos;
                    }
                    if cnt > 0 {
                        let (a, b) = (base + pos as usize, q + 3);
                        comp[a..a + cnt as usize].copy_from_slice(&d[b..b + cnt as usize]);
                    }
                    q += n as usize + 4;
                }
            }
        }
        // what the original's memory holds behind it
        let n = (size + 7) & !7;
        comp.resize(n + 600, 0);
        comp[n..n + 4].copy_from_slice(&(n as u32 + 40).to_le_bytes());
        comp[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
        comp[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
        Texture { mask: mask - 1, cols, comp, compsize: size }
    }

    /// The bytes of a column, starting with its first pixel. At least 128 can be read.
    #[inline]
    pub fn column(&self, tex: i32, x: i32) -> &[u8] {
        let t = &self.textures[tex as usize];
        let c = t.cols[(x & t.mask) as usize];
        let d = if c.patch >= 0 { &self.patches[c.patch as usize] } else { &t.comp };
        let o = c.ofs as usize;
        if o + 128 <= d.len() { &d[o..] } else { &ZEROS }
    }

    fn load_sprites(&mut self, w: &Wad) {
        let (a, b) = (w.get("S_START") + 1, w.get("S_END"));
        self.sprites = vec![Vec::new(); SPRITE_NAMES.len()];
        let index: HashMap<&[u8], usize> = SPRITE_NAMES.iter().enumerate().map(|(i, n)| (n.as_bytes(), i)).collect();
        for l in a..b {
            let n = w.lumps[l].name;
            self.pics.push(Pic::new(w.data(l)));
            let pic = self.pics.len() as i32 - 1;
            let s = match index.get(&n[..4]) {
                Some(&s) => s,
                None => continue,
            };
            let mut front = pic;
            if w.added() {
                // an added file can replace the view, but not the mirrored one
                let last = w.find8(&n).unwrap_or(l);
                if last != l {
                    self.pics.push(Pic::new(w.data(last)));
                    front = self.pics.len() as i32 - 1;
                }
            }
            self.install(s, n[4], n[5], front, false);
            if n[6] != 0 {
                self.install(s, n[6], n[7], pic, true);
            }
        }
        for (i, s) in self.sprites.iter().enumerate() {
            for (k, f) in s.iter().enumerate() {
                if f.rotate < 0 {
                    crate::fatal(&format!("R_InstallSpriteLump: No patches found for {} frame {}", SPRITE_NAMES[i], k));
                }
                if f.rotate == 1 && f.lump.contains(&-1) {
                    crate::fatal(&format!("R_InstallSpriteLump: Sprite {} frame {} is missing rotations", SPRITE_NAMES[i], k));
                }
            }
        }
    }
    fn install(&mut self, s: usize, f: u8, r: u8, pic: i32, flip: bool) {
        let (f, r) = (f.wrapping_sub(b'A') as usize, r.wrapping_sub(b'0') as usize);
        if f >= 29 || r > 8 {
            crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", pic));
        }
        let v = &mut self.sprites[s];
        while v.len() <= f {
            v.push(Frame { rotate: -1, lump: [-1; 8], flip: [false; 8] });
        }
        let fr = &mut v[f];
        if r == 0 {
            if fr.rotate != -1 {
                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has several views", SPRITE_NAMES[s], f));
            }
            *fr = Frame { rotate: 0, lump: [pic; 8], flip: [flip; 8] };
        } else {
            if fr.rotate == 0 || fr.lump[r - 1] != -1 {
                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has two lumps mapped to it", SPRITE_NAMES[s], f));
            }
            fr.rotate = 1;
            fr.lump[r - 1] = pic;
            fr.flip[r - 1] = flip;
        }
    }

    pub fn texture_num(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') {
            return 0;
        }
        match self.names.get(&name8b(name)) {
            Some(&n) => n,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", String::from_utf8_lossy(name))),
        }
    }
    pub fn flat_num(&self, w: &Wad, name: &[u8]) -> i32 {
        match w.find8(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", String::from_utf8_lossy(name))),
        }
    }

    pub fn animate(&mut self, clock: i32) {
        for &(wall, first, n, tics) in &self.anims {
            for i in first..first + n {
                let p = first + (clock / tics + i) % n;
                if wall {
                    self.textrans[i as usize] = p;
                } else if let Some(t) = self.flattrans.get_mut(i as usize) {
                    *t = p;
                }
            }
        }
    }
}
static ZEROS: [u8; 128] = [0; 128];
