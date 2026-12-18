//! Pictures for the renderer: texture columns (chapter 09 §7), flats, sprites (chapter 03 §4.5), light tables.
use crate::data::SPRNAMES;
use crate::level::Graphics;
use crate::wad::{name_str, Wad};
use std::rc::Rc;

/// A place in memory: a byte buffer and a position in it. Reading past the end gives 0.
#[derive(Clone)]
pub struct Mem {
    pub data: Rc<Vec<u8>>,
    pub pos: isize,
}

impl Mem {
    #[inline]
    pub fn at(&self, k: isize) -> u8 {
        let i = self.pos + k;
        if i < 0 {
            return 0;
        }
        *self.data.get(i as usize).unwrap_or(&0)
    }
}

pub struct TexData {
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    /// for each column: where its first pixel is
    pub columns: Vec<Mem>,
    /// for each column: is it put together from several patches
    pub composite: Vec<bool>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

pub struct PatchInfo {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
}

pub struct RenderData {
    pub textures: Vec<TexData>,
    pub flats: Vec<Rc<Vec<u8>>>,
    pub sprites: Vec<Vec<SpriteFrame>>,
    /// sprite lumps: info, and the lump number in the wad
    pub sprite_lumps: Vec<(PatchInfo, usize)>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    pub translations: [[u8; 256]; 3],
}

pub fn patch_info(d: &[u8]) -> PatchInfo {
    let s = |o: usize| -> i32 {
        if o + 2 <= d.len() {
            i16::from_le_bytes([d[o], d[o + 1]]) as i32
        } else {
            0
        }
    };
    PatchInfo { width: s(0), height: s(2), leftoffset: s(4), topoffset: s(6) }
}

fn lump_mem(wad: &Wad, lump: usize, off: usize) -> Mem {
    let l = &wad.lumps[lump];
    Mem { data: l.data.clone(), pos: (l.offset + off) as isize }
}

fn col_ofs(wad: &Wad, lump: usize, col: i32) -> usize {
    let d = wad.lump(lump);
    let o = 8 + 4 * col as usize;
    if o + 4 > d.len() {
        return d.len();
    }
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize
}

impl RenderData {
    pub fn new(wad: &Wad, gfx: &Graphics) -> RenderData {
        // textures
        let mut textures = Vec::new();
        for t in &gfx.textures {
            let w = t.width.max(1);
            let h = t.height;
            let mut j = 1;
            while j * 2 <= w {
                j <<= 1;
            }
            let mut count = vec![0; w as usize];
            let mut single: Vec<Option<(usize, i32)>> = vec![None; w as usize];
            for &(ox, _oy, lump) in &t.patches {
                let Some(lump) = lump else { continue };
                let pw = patch_info(wad.lump(lump)).width;
                let x1 = ox;
                let x2 = x1 + pw;
                for x in x1.max(0)..x2.min(w) {
                    count[x as usize] += 1;
                    single[x as usize] = Some((lump, x - x1));
                }
            }
            let mut comp_ofs = vec![0usize; w as usize];
            let mut size = 0usize;
            for x in 0..w as usize {
                if count[x] > 1 {
                    comp_ofs[x] = size;
                    size += h.max(0) as usize;
                }
            }
            let n = (size + 7) & !7;
            let mut buf = vec![0u8; n + 24];
            buf[n..n + 4].copy_from_slice(&((n + 40) as u32).to_le_bytes());
            buf[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
            buf[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
            for &(ox, oy, lump) in &t.patches {
                let Some(lump) = lump else { continue };
                let d = wad.lump(lump);
                let pw = patch_info(d).width;
                for x in ox.max(0)..(ox + pw).min(w) {
                    if count[x as usize] <= 1 {
                        continue;
                    }
                    let mut p = col_ofs(wad, lump, x - ox);
                    loop {
                        if p >= d.len() || d[p] == 0xff {
                            break;
                        }
                        let top = d[p] as i32;
                        let len = *d.get(p + 1).unwrap_or(&0) as i32;
                        let mut count_ = len;
                        let mut pos = oy + top;
                        let mut src = p + 3;
                        if pos < 0 {
                            count_ += pos;
                            src = (src as i32 - pos) as usize;
                            pos = 0;
                        }
                        if pos + count_ > h {
                            count_ = h - pos;
                        }
                        for k in 0..count_.max(0) as usize {
                            buf[comp_ofs[x as usize] + pos as usize + k] = *d.get(src + k).unwrap_or(&0);
                        }
                        p += len as usize + 4;
                    }
                }
            }
            let buf = Rc::new(buf);
            let first_comp = (0..w as usize).find(|&x| count[x] > 1);
            let mut columns = Vec::new();
            let mut composite = Vec::new();
            for x in 0..w as usize {
                if count[x] == 1 {
                    let (lump, c) = single[x].unwrap();
                    columns.push(lump_mem(wad, lump, col_ofs(wad, lump, c) + 3));
                    composite.push(false);
                } else if count[x] > 1 {
                    columns.push(Mem { data: buf.clone(), pos: comp_ofs[x] as isize });
                    composite.push(true);
                } else {
                    let ofs = first_comp.map(|f| comp_ofs[f]).unwrap_or(0);
                    columns.push(Mem { data: buf.clone(), pos: ofs as isize });
                    composite.push(true);
                }
            }
            textures.push(TexData { width: w, height: h, widthmask: j - 1, columns, composite });
        }
        // flats
        let mut flats = Vec::new();
        for i in 0..gfx.numflats {
            let d = wad.lump(gfx.firstflat + i);
            let mut v = d.to_vec();
            v.resize(4096, 0);
            flats.push(Rc::new(v));
        }
        // sprites
        let s_start = wad.check_num("S_START").unwrap_or(0) + 1;
        let s_end = wad.check_num("S_END").unwrap_or(wad.lumps.len());
        let mut sprite_lumps = Vec::new();
        let mut lump_index = std::collections::HashMap::new();
        let mut sprites = Vec::new();
        for name in SPRNAMES.iter() {
            let up = name.to_ascii_uppercase();
            let mut frames: Vec<SpriteFrame> = Vec::new();
            let mut set: Vec<[bool; 9]> = Vec::new();
            for l in s_start..s_end {
                let ln = name_str(&wad.lumps[l].name);
                if ln.len() < 6 || ln[..4].to_ascii_uppercase() != up {
                    continue;
                }
                let li = *lump_index.entry(l).or_insert_with(|| {
                    sprite_lumps.push((patch_info(wad.lump(l)), l));
                    sprite_lumps.len() - 1
                }) as i32;
                let b = ln.as_bytes();
                let mut install = |fr: u8, rot: u8, flip: bool| {
                    if !(b'A'..=b']').contains(&fr) || !(b'0'..=b'8').contains(&rot) {
                        crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", ln));
                    }
                    let f = (fr - b'A') as usize;
                    let r = (rot - b'0') as usize;
                    while frames.len() <= f {
                        frames.push(SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] });
                        set.push([false; 9]);
                    }
                    if r == 0 {
                        if set[f].iter().any(|&s| s) {
                            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", up, fr as char));
                        }
                        set[f][0] = true;
                        frames[f].rotate = false;
                        for k in 0..8 {
                            frames[f].lump[k] = li;
                            frames[f].flip[k] = flip;
                        }
                    } else {
                        if set[f][0] {
                            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", up, fr as char));
                        }
                        if set[f][r] {
                            crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", up, fr as char, rot as char));
                        }
                        set[f][r] = true;
                        frames[f].rotate = true;
                        frames[f].lump[r - 1] = li;
                        frames[f].flip[r - 1] = flip;
                    }
                };
                install(b[4], b[5], false);
                if b.len() >= 8 {
                    install(b[6], b[7], true);
                }
            }
            for (f, s) in set.iter().enumerate() {
                if !s.iter().any(|&x| x) {
                    crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", up, (f as u8 + b'A') as char));
                }
                if !s[0] && !s[1..].iter().all(|&x| x) {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", up, (f as u8 + b'A') as char));
                }
            }
            sprites.push(frames);
        }
        let colormaps = wad.lump(wad.get_num("COLORMAP")).to_vec();
        let playpal = wad.lump(wad.get_num("PLAYPAL")).to_vec();
        let mut translations = [[0u8; 256]; 3];
        for i in 0..256 {
            for t in 0..3 {
                translations[t][i] = if (0x70..=0x7f).contains(&i) {
                    let base = [0x60, 0x40, 0x20][t];
                    (base + (i & 0xf)) as u8
                } else {
                    i as u8
                };
            }
        }
        RenderData { textures, flats, sprites, sprite_lumps, colormaps, playpal, translations }
    }
}
