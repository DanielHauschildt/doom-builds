//! Chapter 03 §4 and chapter 09 §7: wall textures, flats and sprites as the drawing reads them.
use doom_core::res::Res;
use doom_core::wad::{i16le, i32le, Wad};

#[inline]
pub fn at(d: &[u8], i: i64) -> u8 { if i < 0 { 0 } else { d.get(i as usize).copied().unwrap_or(0) } }

pub struct Tex {
    #[allow(dead_code)]
    pub w: i32,
    pub h: i32,
    pub mask: i32,
    /// for each column: lump, or −1 for a column put together, and the place of its first pixel
    cols: Vec<(i32, u32)>,
    comp: Vec<u8>,
    comp_len: usize,
    /// 128 bytes for each column, as walls read them
    pub wall: Vec<u8>,
    /// the whole picture with holes (−1), for the views of chapter 17: column by column
    pub clean: Vec<i16>,
}
/// Calls `f` with row, place of the first pixel and length of each strip.
pub fn strips(d: &[u8], mut p: usize, mut f: impl FnMut(i32, usize, usize)) {
    while p < d.len() && d[p] != 255 {
        let n = at(d, p as i64 + 1) as usize;
        f(d[p] as i32, p + 3, n);
        p += n + 4;
    }
}
fn load(wad: &Wad, res: &Res, n: usize) -> Tex {
    let t = &res.textures[n];
    let w = t.width.max(1);
    let mut mask = 1;
    while mask * 2 <= w {
        mask *= 2;
    }
    let mask = mask - 1;
    let wu = w as usize;
    let mut count = vec![0u8; wu];
    let mut cols = vec![(-1i32, 0u32); wu];
    for p in &t.patches {
        let d = wad.data(p.lump as usize);
        let pw = i16le(d, 0) as i32;
        for x in p.x.max(0)..(p.x + pw).min(w) {
            count[x as usize] = count[x as usize].wrapping_add(1);
            cols[x as usize] = (p.lump, (i32le(d, 8 + 4 * (x - p.x) as usize) as u32).wrapping_add(3) & 0xffff);
        }
    }
    let h = t.height.max(0) as usize;
    let mut size = 0usize;
    for x in 0..wu {
        if count[x] == 0 {
            eprintln!("texture {} has a column without a patch", String::from_utf8_lossy(&t.name).trim_end_matches('\0'));
            cols[x] = (-1, 0);
            break;
        }
        if count[x] > 1 {
            if size > 0x10000 - h {
                doom_core::fatal("a texture put together is larger than 64 kilobytes");
            }
            cols[x] = (-1, size as u32 & 0xffff);
            size += h;
        }
    }
    let mut comp = vec![0u8; (size + 7 & !7) + 512];
    let mut clean = vec![-1i16; wu * h];
    for p in &t.patches {
        let d = wad.data(p.lump as usize);
        let pw = i16le(d, 0) as i32;
        for x in p.x.max(0)..(p.x + pw).min(w) {
            let o = i32le(d, 8 + 4 * (x - p.x) as usize) as usize;
            let c = cols[x as usize];
            strips(d, o, |row, src, n| {
                let pos = p.y + row;
                let (start, mut n) = if pos < 0 { (0, n as i32 + pos) } else { (pos, n as i32) };
                n = n.min(h as i32 - start);
                for k in 0..n.max(0) {
                    let v = at(d, src as i64 + k as i64);
                    if c.0 < 0 {
                        comp[c.1 as usize + (start + k) as usize] = v;
                    }
                    clean[x as usize * h + (start + k) as usize] = at(d, src as i64 + (k + (start - pos)) as i64) as i16;
                }
            });
        }
    }
    let e = size + 7 & !7;
    comp[e..e + 4].copy_from_slice(&(e as u32 + 40).to_le_bytes());
    comp[e + 16..e + 20].copy_from_slice(&1u32.to_le_bytes());
    comp[e + 20..e + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
    let mut wall = vec![0u8; (mask as usize + 1) * 128];
    for x in 0..=mask as usize {
        let (l, o) = cols[x];
        let d = if l < 0 { &comp[..] } else { wad.data(l as usize) };
        for y in 0..128 {
            wall[x * 128 + y] = at(d, o as i64 + y as i64);
        }
    }
    Tex { w, h: t.height, mask, cols, comp, comp_len: size, wall, clean }
}
impl Tex {
    /// The strips of a column of a wall with holes: the bytes, and for each strip its row, place and length.
    pub fn holes<'a>(&'a self, wad: &'a Wad, col: i32, mut f: impl FnMut(&'a [u8], i32, usize, usize)) {
        let (l, o) = self.cols[(col & self.mask) as usize];
        if l < 0 {
            if o >= 3 {
                let d = &self.comp[..];
                let mut p = o as usize - 3;
                while p < self.comp_len && d[p] != 255 {
                    let n = d[p + 1] as usize;
                    f(d, d[p] as i32, p + 3, n);
                    p += n + 4;
                }
            }
        } else {
            let d = wad.data(l as usize);
            strips(d, (o as usize).wrapping_sub(3), |r, p, n| f(d, r, p, n));
        }
    }
}
#[derive(Default)]
pub struct Textures { v: Vec<Option<Box<Tex>>> }
impl Textures {
    /// Loads a texture if it isn't there yet.
    pub fn need(&mut self, wad: &Wad, res: &Res, n: i32) {
        if self.v.len() < res.textures.len() {
            self.v.resize_with(res.textures.len(), || None);
        }
        if self.v[n as usize].is_none() {
            self.v[n as usize] = Some(Box::new(load(wad, res, n as usize)));
        }
    }
    #[inline]
    pub fn get(&self, n: i32) -> &Tex { self.v[n as usize].as_ref().unwrap() }
}
/// A flat's 4096 bytes.
pub fn flat<'a>(wad: &'a Wad, res: &Res, shown: i32) -> &'a [u8] {
    static EMPTY: [u8; 4096] = [0; 4096];
    let l = res.first_flat + shown;
    if l < 0 || l as usize >= wad.lumps.len() {
        return &EMPTY;
    }
    let d = wad.data(l as usize);
    if d.len() >= 4096 { d } else { &EMPTY }
}
/// A picture in the format of chapter 03 §4.1.
#[derive(Clone, Copy)]
pub struct Pic<'a> { pub d: &'a [u8], pub w: i32, pub h: i32, pub left: i32, pub top: i32 }
impl<'a> Pic<'a> {
    pub fn new(d: &'a [u8]) -> Pic<'a> { Pic { d, w: i16le(d, 0) as i32, h: i16le(d, 2) as i32, left: i16le(d, 4) as i32, top: i16le(d, 6) as i32 } }
    pub fn col(&self, x: i32) -> usize { i32le(self.d, 8 + 4 * x as usize) as usize }
}
