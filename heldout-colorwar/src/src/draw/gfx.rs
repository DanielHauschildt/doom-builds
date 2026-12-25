//! Pictures, textures, sprites, palettes: everything from the game file that is drawn (chapter 03 §4, chapter 09 §7).
use crate::game::map::{i16le, i32le};
use crate::game::wad::{fatal, Wad};
use crate::game::{tables, Game};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// A picture: raw lump for strip by strip drawing, and unpacked pixels.
#[derive(Default, Clone)]
pub struct Pic {
    pub w: i32,
    pub h: i32,
    pub left: i32,
    pub top: i32,
    pub raw: Vec<u8>,
    /// color and whether there is one, row by row
    pub px: Vec<u8>,
    pub on: Vec<bool>,
    /// for blotches of paint: the share of pixels (0 to 255) that gets painted before this one
    pub rank: Vec<u8>,
}

impl Pic {
    pub fn decode(raw: Vec<u8>) -> Pic {
        if raw.len() < 8 {
            return Pic::default();
        }
        let (w, h) = (i16le(&raw, 0).max(0) as i32, i16le(&raw, 2).max(0) as i32);
        let mut p = Pic { w, h, left: i16le(&raw, 4) as i32, top: i16le(&raw, 6) as i32, ..Default::default() };
        p.px = vec![0; (w * h) as usize];
        p.on = vec![false; (w * h) as usize];
        if raw.len() >= 8 + w as usize * 4 {
            for x in 0..w as usize {
                let mut o = i32le(&raw, 8 + x * 4) as usize;
                while o + 1 < raw.len() && raw[o] != 255 {
                    let (t, n) = (raw[o] as i32, raw[o + 1] as usize);
                    for k in 0..n {
                        let y = t + k as i32;
                        if y < h && o + 3 + k < raw.len() {
                            let i = (y * w) as usize + x;
                            p.px[i] = raw[o + 3 + k];
                            p.on[i] = true;
                        }
                    }
                    o += n + 4;
                }
            }
        }
        p.raw = raw;
        p
    }
    /// A picture made by the program, packed into the same format.
    pub fn from_pixels(w: i32, h: i32, left: i32, top: i32, px: &[Option<u8>]) -> Pic {
        let mut raw = vec![];
        for v in [w, h, left, top] {
            raw.extend((v as i16).to_le_bytes());
        }
        let mut data = vec![];
        for x in 0..w {
            raw.extend((8 + w * 4 + data.len() as i32).to_le_bytes());
            let mut y = 0;
            while y < h {
                let at = |y: i32| px[(y * w + x) as usize];
                if at(y).is_none() {
                    y += 1;
                    continue;
                }
                let s = y;
                while y < h && at(y).is_some() {
                    y += 1;
                }
                data.extend([s as u8, (y - s) as u8, at(s).unwrap()]);
                data.extend((s..y).map(|y| at(y).unwrap()));
                data.push(at(y - 1).unwrap());
            }
            data.push(255);
        }
        raw.extend(data);
        Pic::decode(raw)
    }
}

/// A wall texture, both as the original reads it and clean.
#[derive(Default, Clone)]
pub struct Tex {
    pub w: i32,
    pub h: i32,
    /// width of the part that repeats, minus 1
    pub mask: i32,
    /// 128 bytes for each column, with what the original reads behind a column's end
    pub cols: Vec<u8>,
    pub px: Vec<u8>,
    pub on: Vec<bool>,
    /// columns made from one patch keep its strips: lump and position
    pub strips: Vec<Option<(u32, u32)>>,
    /// all put-together columns, and where each begins
    pub block: Vec<u8>,
    pub ofs: Vec<usize>,
    pub tint: Vec<[u8; 256]>,
    pub holes: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Frame {
    pub rot: bool,
    pub lump: [u32; 8],
    pub flip: [bool; 8],
}

pub struct Gfx {
    pub playpal: Vec<u8>,
    pub colormap: Vec<[u8; 256]>,
    /// brightness of each color, 0 to 1
    pub lum: [f32; 256],
    pub tex: Vec<Tex>,
    pub flats: Vec<Vec<u8>>,
    /// recoloring of each flat to yours and theirs
    pub flat_tint: Vec<[[u8; 256]; 2]>,
    pub sprites: Vec<Pic>,
    pub sprite_tint: Vec<[[u8; 256]; 2]>,
    /// for each sprite name its pictures
    pub frames: Vec<Vec<Frame>>,
    /// sprite numbers of the white flag, waving
    pub flag: Vec<u32>,
    wad: Arc<Wad>,
    pics: Mutex<HashMap<String, Option<Arc<Pic>>>>,
    pub sky: i32,
    pub white: u8,
}

/// Recolors to the 16 shades of a side: the middle of the range lands on the seventh, lighter ones before it.
pub fn tint_table(lum: &[f32; 256], range: (f32, f32)) -> [[u8; 256]; 2] {
    let mid = (range.0 + range.1) / 2.0;
    let half = ((range.1 - range.0) / 2.0).max(0.07);
    let mut t = [[0; 256]; 2];
    for c in 0..256 {
        let d = (mid - lum[c]) / half;
        let k = (6.0 + d * if d < 0.0 { 3.6 } else { 5.5 }).round().clamp(1.0, 13.0) as u8;
        t[0][c] = 208 + k;
        t[1][c] = 192 + k;
    }
    t
}

fn lum_range(lum: &[f32; 256], px: impl Iterator<Item = u8>) -> (f32, f32) {
    let mut v: Vec<f32> = px.map(|c| lum[c as usize]).collect();
    if v.is_empty() {
        return (0.0, 1.0);
    }
    v.sort_by(f32::total_cmp);
    (v[v.len() / 20], v[v.len() - 1 - v.len() / 20])
}

impl Gfx {
    pub fn load(g: &Game) -> Gfx {
        let wad = &g.wad;
        let playpal = wad.must("PLAYPAL").to_vec();
        let colormap: Vec<[u8; 256]> = wad.must("COLORMAP").chunks_exact(256).map(|c| c.try_into().unwrap()).collect();
        let mut lum = [0f32; 256];
        for (c, l) in lum.iter_mut().enumerate() {
            let p = &playpal[c * 3..c * 3 + 3];
            *l = (0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32) / 255.0;
        }
        let mut x = Gfx {
            playpal,
            colormap,
            lum,
            tex: vec![],
            flats: vec![],
            flat_tint: vec![],
            sprites: vec![],
            sprite_tint: vec![],
            frames: vec![],
            flag: vec![],
            wad: g.wad.clone(),
            pics: Default::default(),
            sky: 0,
            white: 4,
        };
        x.white = (0..256).max_by(|&a, &b| x.lum[a].total_cmp(&x.lum[b])).unwrap() as u8;
        x.load_textures(g);
        let ff = g.res.firstflat as usize;
        for i in 0..g.res.numflats as usize {
            let d = wad.data(ff + i);
            let mut v = d.to_vec();
            v.resize(4096, 0);
            x.flat_tint.push(tint_table(&lum, lum_range(&lum, v.iter().copied())));
            x.flats.push(v);
        }
        x.load_sprites(wad);
        x.make_flags();
        x
    }

    fn load_textures(&mut self, g: &Game) {
        let wad = &g.wad;
        let mut patches: HashMap<&str, (usize, Pic)> = HashMap::new();
        for d in &g.res.tex {
            for p in &d.patches {
                if !patches.contains_key(p.2.as_str()) {
                    let Some(l) = wad.find(&p.2) else { fatal(&format!("R_InitTextures: Missing patch {} in texture {}", p.2, d.name)) };
                    patches.insert(&p.2, (l, Pic::decode(wad.data(l).to_vec())));
                }
            }
        }
        for d in &g.res.tex {
            let (w, h) = (d.width.max(1), d.height.max(1));
            let mut t = Tex { w, h, mask: (1 << (31 - w.leading_zeros())) - 1, ..Default::default() };
            t.px = vec![0; (w * h) as usize];
            t.on = vec![false; (w * h) as usize];
            for (px, py, name) in &d.patches {
                let p = &patches[name.as_str()].1;
                for y in 0..p.h {
                    for c in 0..p.w {
                        let i = (y * p.w + c) as usize;
                        let (tx, ty) = (px + c, py + y);
                        if p.on[i] && tx >= 0 && ty >= 0 && tx < w && ty < h {
                            t.px[(ty * w + tx) as usize] = p.px[i];
                            t.on[(ty * w + tx) as usize] = true;
                        }
                    }
                }
            }
            t.holes = t.on.iter().any(|o| !o);
            // what the original reads
            let mut count = vec![0u8; w as usize];
            let mut last = vec![(0usize, 0i32); w as usize];
            for (k, (px, _, name)) in d.patches.iter().enumerate() {
                let p = &patches[name.as_str()].1;
                for x in (*px).max(0)..(px + p.w).min(w) {
                    count[x as usize] = count[x as usize].wrapping_add(1);
                    last[x as usize] = (k, x - px);
                }
            }
            let mut block: Vec<u8> = vec![];
            let mut ofs = vec![0usize; w as usize];
            for x in 0..w as usize {
                if count[x] <= 1 {
                    continue;
                }
                ofs[x] = block.len();
                let mut col = vec![0u8; h as usize];
                for (px, py, name) in &d.patches {
                    let p = &patches[name.as_str()].1;
                    let c = x as i32 - px;
                    if c < 0 || c >= p.w {
                        continue;
                    }
                    let mut o = i32le(&p.raw, 8 + c as usize * 4) as usize;
                    while o + 1 < p.raw.len() && p.raw[o] != 255 {
                        let n = p.raw[o + 1] as i32;
                        let mut pos = py + p.raw[o] as i32;
                        let mut cnt = n;
                        if pos < 0 {
                            cnt += pos;
                            pos = 0;
                        }
                        if pos + cnt > h {
                            cnt = h - pos;
                        }
                        for k in 0..cnt.max(0) {
                            col[(pos + k) as usize] = p.raw.get(o + 3 + k as usize).copied().unwrap_or(0);
                        }
                        o += n as usize + 4;
                    }
                }
                block.extend(col);
            }
            let size = block.len().next_multiple_of(8);
            let used = block.len();
            block.resize(size + 160, 0);
            if used > 0 {
                block[size..size + 4].copy_from_slice(&(size as u32 + 40).to_le_bytes());
                block[size + 16] = 1;
                block[size + 20..size + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
            }
            t.cols = vec![0; w as usize * 128];
            t.strips = vec![None; w as usize];
            for x in 0..w as usize {
                let out = &mut t.cols[x * 128..x * 128 + 128];
                if count[x] == 1 {
                    let (k, c) = last[x];
                    let (lump, p) = &patches[d.patches[k].2.as_str()];
                    let o = i32le(&p.raw, 8 + c as usize * 4) as usize;
                    for (i, b) in out.iter_mut().enumerate() {
                        *b = p.raw.get(o + 3 + i).copied().unwrap_or(0);
                    }
                    t.strips[x] = Some((*lump as u32, o as u32));
                } else {
                    for (i, b) in out.iter_mut().enumerate() {
                        *b = block.get(ofs[x] + i).copied().unwrap_or(0);
                    }
                }
            }
            block.truncate(used);
            t.block = block;
            t.ofs = ofs;
            t.tint = tint_table(&self.lum, lum_range(&self.lum, t.px.iter().zip(&t.on).filter(|p| *p.1).map(|p| *p.0))).to_vec();
            self.tex.push(t);
        }
    }

    fn load_sprites(&mut self, wad: &Wad) {
        let find = |n: &[&str]| n.iter().find_map(|n| wad.find(n));
        let (Some(a), Some(b)) = (find(&["S_START", "SS_START"]), find(&["S_END", "SS_END"])) else { fatal("No sprites in the game file") };
        let mut byname: HashMap<[u8; 4], usize> = HashMap::new();
        for (i, s) in tables::SPRITES.iter().enumerate() {
            byname.entry(s.as_bytes().try_into().unwrap()).or_insert(i);
        }
        let mut t: Vec<Vec<[Option<(u32, bool)>; 9]>> = vec![vec![]; tables::SPRITES.len()];
        for l in a + 1..b {
            let n = wad.lumps[l].name.as_bytes();
            if n.len() < 6 {
                continue;
            }
            let Some(&s) = byname.get(&n[0..4]) else { continue };
            let lump = if wad.has_pwad { wad.find(&wad.lumps[l].name).unwrap() } else { l };
            let id = self.sprites.len() as u32;
            self.sprites.push(Pic::decode(wad.data(lump).to_vec()));
            let mut put = |f: u8, r: u8, flip: bool| {
                let (f, r) = (f.wrapping_sub(b'A') as usize, r.wrapping_sub(b'0') as usize);
                if f > 28 || r > 8 {
                    fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", wad.lumps[l].name));
                }
                if t[s].len() <= f {
                    t[s].resize(f + 1, [None; 9]);
                }
                if t[s][f][r].is_none() {
                    t[s][f][r] = Some((id, flip));
                }
            };
            put(n[4], n[5], false);
            if n.len() >= 8 {
                put(n[6], n[7], true);
            }
        }
        self.frames = t
            .iter()
            .enumerate()
            .map(|(s, fs)| {
                fs.iter()
                    .enumerate()
                    .map(|(f, r)| {
                        let mut x = Frame::default();
                        if let Some((l, fl)) = r[0] {
                            x.lump = [l; 8];
                            x.flip = [fl; 8];
                        } else {
                            x.rot = true;
                            for i in 0..8 {
                                match r[i + 1] {
                                    Some((l, fl)) => {
                                        x.lump[i] = l;
                                        x.flip[i] = fl;
                                    }
                                    None => fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", tables::SPRITES[s], (b'A' + f as u8) as char)),
                                }
                            }
                        }
                        x
                    })
                    .collect()
            })
            .collect();
        let noise = super::look::Noise::new();
        for p in &mut self.sprites {
            rank_pixels(p, &noise);
            self.sprite_tint.push(tint_table(&self.lum, lum_range(&self.lum, p.px.iter().zip(&p.on).filter(|p| *p.1).map(|p| *p.0))));
        }
    }

    /// A small white flag on a stick, 14 pixels wide, in four positions.
    fn make_flags(&mut self) {
        let (w, h) = (14i32, 22i32);
        let white = self.white;
        let shade = self.near(200, 200, 205);
        let dark = self.near(150, 150, 155);
        let stick = self.near(120, 80, 40);
        for f in 0..4 {
            let mut px = vec![None; (w * h) as usize];
            for y in 0..h {
                px[(y * w + 1) as usize] = Some(stick);
            }
            for x in 2..w {
                let a = (x as f32 * 0.65) - f as f32 * std::f32::consts::FRAC_PI_2;
                let lift = (a.sin() * 1.6 * (x - 1) as f32 / 12.0).round() as i32;
                let c = if a.cos() > 0.45 { white } else if a.cos() > -0.45 { shade } else { dark };
                for y in 0..9 {
                    let yy = y + 2 + lift;
                    if yy >= 0 && yy < h {
                        px[(yy * w + x) as usize] = Some(c);
                    }
                }
            }
            let p = Pic::from_pixels(w, h, 2, h, &px);
            self.flag.push(self.sprites.len() as u32);
            self.sprites.push(p);
            self.sprite_tint.push([[0; 256]; 2]);
        }
    }

    /// The color number that is closest to a color.
    pub fn near(&self, r: i32, g: i32, b: i32) -> u8 {
        let d = |c: usize, k: usize, v: i32| (self.playpal[c * 3 + k] as i32 - v).pow(2);
        (0..256usize).min_by_key(|&c| d(c, 0, r) + d(c, 1, g) + d(c, 2, b)).unwrap() as u8
    }
    /// A picture for the status bar, menus and so on.
    pub fn pic(&self, name: &str) -> Option<Arc<Pic>> {
        let mut m = self.pics.lock().unwrap();
        if let Some(p) = m.get(name) {
            return p.clone();
        }
        let p = self.wad.get(name).map(|d| Arc::new(Pic::decode(d.to_vec())));
        m.insert(name.to_string(), p.clone());
        p
    }
    /// The same, for a picture that must exist.
    pub fn need(&self, name: &str) -> Arc<Pic> {
        self.pic(name).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {name} not found!")))
    }
}

/// Puts the pixels of a body into the order in which paint covers them: in blotches with a fixed place on the body.
fn rank_pixels(p: &mut Pic, noise: &super::look::Noise) {
    let mut v: Vec<(f32, usize)> = vec![];
    for y in 0..p.h {
        for x in 0..p.w {
            let i = (y * p.w + x) as usize;
            if p.on[i] {
                // places count from the feet, so that they agree between the pictures of a body
                let (u, w) = ((x - p.left) as f32, (y - p.top) as f32);
                v.push((noise.at(u * 0.16 + 37.0, w * 0.16 + 91.0) * 0.8 + noise.at(u * 0.45 + 11.0, w * 0.45 + 5.0) * 0.2, i));
            }
        }
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    p.rank = vec![255; p.px.len()];
    let n = v.len().max(1);
    for (k, (_, i)) in v.iter().enumerate() {
        p.rank[*i] = (k * 255 / n) as u8;
    }
}
