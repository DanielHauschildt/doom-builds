// Textures, flats, sprites and colors from the game file (chapter 03 §4).
use crate::wad::{upper_name, Wad};
use std::sync::OnceLock;

#[inline]
pub fn rd16(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
#[inline]
pub fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

#[derive(Clone, Copy)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub patch: i32, // lump number, -1 if missing
}

/// One column of a texture as the wall drawer reads it: a byte source
/// and an offset. Reading past the visible pixels continues in the source.
#[derive(Clone, Copy)]
pub struct ColRef {
    /// 0 = composite buffer of the texture, 1 = patch lump (padded copy)
    pub src: u32,
    pub patch: u32, // lump index when src == 1
    pub ofs: u32,
}

pub struct TexData {
    pub cols: Vec<ColRef>,
    /// put-together columns, padded with the bytes of ch09 §7 and zeros
    pub composite: &'static [u8],
    /// each column's bytes from its first pixel on (at least 128 readable)
    pub col_src: Vec<&'static [u8]>,
    /// bytes of put-together columns (before padding)
    pub composite_len: usize,
}

pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub patches: Vec<TexPatch>,
    pub data: OnceLock<TexData>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],  // lump number used for the picture
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

pub struct Assets {
    pub textures: Vec<Texture>,
    pub firstflat: i32,
    pub numflats: i32,
    pub firstspritelump: usize,
    pub sprites: Vec<SpriteDef>,
    pub colormaps: &'static [u8],
    pub playpal: &'static [u8],
    /// padded copies of patch lumps for wall drawing (index by lump)
    pub padded: Vec<OnceLock<Vec<u8>>>,
}

pub const PAD: usize = 1024;

impl Assets {
    pub fn load(wad: &'static Wad, any_file: bool) -> Assets {
        let colormaps = wad.data_by_name("COLORMAP");
        let playpal = wad.data_by_name("PLAYPAL");
        // patches
        let pn = wad.data_by_name("PNAMES");
        let npatch = rd32(pn, 0).max(0) as usize;
        let mut patchlookup = Vec::with_capacity(npatch);
        for i in 0..npatch {
            let o = 4 + 8 * i;
            patchlookup.push(wad.check_n(&pn[o..o + 8]).map(|x| x as i32).unwrap_or(-1));
        }
        let mut textures = Vec::new();
        for (k, lname) in ["TEXTURE1", "TEXTURE2"].iter().enumerate() {
            let lump = match wad.check(lname) {
                Some(l) => wad.data(l),
                None => {
                    if k == 0 {
                        crate::fatal("TEXTURE1 not found");
                    }
                    continue;
                }
            };
            let n = rd32(lump, 0).max(0) as usize;
            for i in 0..n {
                let off = rd32(lump, 4 + 4 * i);
                if off < 0 || off as usize > lump.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let o = off as usize;
                let name = upper_name(&lump[o..o + 8]);
                let width = rd16(lump, o + 12) as i32;
                let height = rd16(lump, o + 14) as i32;
                let np = rd16(lump, o + 20).max(0) as usize;
                let mut patches = Vec::with_capacity(np);
                for j in 0..np {
                    let po = o + 22 + 10 * j;
                    let pidx = rd16(lump, po + 4) as i32;
                    let lumpn = if pidx >= 0 && (pidx as usize) < patchlookup.len() { patchlookup[pidx as usize] } else { -1 };
                    if lumpn < 0 {
                        crate::fatal(&format!(
                            "R_InitTextures: Missing patch in texture {}",
                            crate::wad::name_str(&name)
                        ));
                    }
                    patches.push(TexPatch { originx: rd16(lump, po) as i32, originy: rd16(lump, po + 2) as i32, patch: lumpn });
                }
                let mut j = 1;
                while j * 2 <= width {
                    j <<= 1;
                }
                textures.push(Texture { name, width, height, widthmask: j - 1, patches, data: OnceLock::new() });
            }
        }
        // flats
        let fstart = wad.get("F_START");
        let fend = wad.get("F_END");
        let firstflat = fstart as i32 + 1;
        let numflats = fend as i32 - firstflat;
        // sprites
        let sstart = wad.get("S_START");
        let send = wad.get("S_END");
        let firstspritelump = sstart + 1;
        let mut sprites = Vec::new();
        for name in crate::tables::SPRITE_NAMES.iter() {
            sprites.push(Self::init_sprite(wad, name.as_bytes(), firstspritelump, send, any_file));
        }
        let mut padded = Vec::with_capacity(wad.lumps.len());
        for _ in 0..wad.lumps.len() {
            padded.push(OnceLock::new());
        }
        Assets { textures, firstflat, numflats, firstspritelump, sprites, colormaps, playpal, padded }
    }

    fn init_sprite(wad: &Wad, name: &[u8], first: usize, end: usize, any_file: bool) -> SpriteDef {
        let mut frames: Vec<Option<SpriteFrame>> = vec![None; 29];
        let mut rotset: Vec<[i32; 8]> = vec![[-1; 8]; 29]; // which rotations set
        let mut maxframe: i32 = -1;
        let mut install = |frame: u8, rot: u8, lump: i32, flip: bool, nm: &[u8; 8],
                           frames: &mut Vec<Option<SpriteFrame>>, rotset: &mut Vec<[i32; 8]>, maxframe: &mut i32| {
            if !(b'A'..=b']').contains(&frame) || rot > b'8' || rot < b'0' {
                crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", crate::wad::name_str(nm)));
            }
            let f = (frame - b'A') as usize;
            let r = (rot - b'0') as i32;
            if f as i32 > *maxframe {
                *maxframe = f as i32;
            }
            let fr = frames[f].get_or_insert(SpriteFrame { rotate: r != 0, lump: [-1; 8], flip: [false; 8] });
            if r == 0 {
                // all directions
                if rotset[f].iter().any(|&x| x >= 0) {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", crate::wad::name_str(nm), frame as char));
                }
                fr.rotate = false;
                for i in 0..8 {
                    fr.lump[i] = lump;
                    fr.flip[i] = flip;
                    rotset[f][i] = 1;
                }
                rotset[f][0] = 2; // mark rot0
                return;
            }
            if rotset[f][0] == 2 {
                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", crate::wad::name_str(nm), frame as char));
            }
            fr.rotate = true;
            let ri = (r - 1) as usize;
            if rotset[f][ri] >= 0 {
                crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", crate::wad::name_str(nm), frame as char, rot as char));
            }
            fr.lump[ri] = lump;
            fr.flip[ri] = flip;
            rotset[f][ri] = 1;
        };
        for l in first..end {
            let ln = &wad.lumps[l].name;
            if ln[0..4] != name[0..4] {
                continue;
            }
            let mut lumpnum = l as i32;
            if any_file {
                // the last lump with the same full name counts
                if let Some(x) = wad.check_n(&ln[..]) {
                    lumpnum = x as i32;
                }
            }
            install(ln[4], ln[5], lumpnum, false, ln, &mut frames, &mut rotset, &mut maxframe);
            if ln[6] != 0 {
                install(ln[6], ln[7], l as i32, true, ln, &mut frames, &mut rotset, &mut maxframe);
            }
        }
        if maxframe < 0 {
            return SpriteDef { frames: Vec::new() };
        }
        let mut out = Vec::new();
        for f in 0..=(maxframe as usize) {
            match frames[f] {
                None => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", String::from_utf8_lossy(&name[0..4]), (b'A' + f as u8) as char)),
                Some(fr) => {
                    if fr.rotate {
                        for r in 0..8 {
                            if fr.lump[r] < 0 {
                                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", String::from_utf8_lossy(&name[0..4]), (b'A' + f as u8) as char));
                            }
                        }
                    }
                    out.push(fr);
                }
            }
        }
        SpriteDef { frames: out }
    }

    pub fn check_texture(&self, name: &[u8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        let n = upper_name(name);
        self.textures.iter().position(|t| t.name == n).map(|x| x as i32)
    }

    pub fn texture_num(&self, name: &[u8]) -> i32 {
        match self.check_texture(name) {
            Some(x) => x,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", crate::wad::name_str(&upper_name(name)))),
        }
    }

    pub fn flat_num(&self, wad: &Wad, name: &[u8]) -> i32 {
        match wad.check_n(name) {
            Some(l) => l as i32 - self.firstflat,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", crate::wad::name_str(&upper_name(name)))),
        }
    }

    pub fn padded_lump(&'static self, wad: &Wad, lump: usize) -> &'static [u8] {
        self.padded[lump].get_or_init(|| {
            let d = wad.data(lump);
            let mut v = Vec::with_capacity(d.len() + PAD);
            v.extend_from_slice(d);
            v.resize(d.len() + PAD, 0);
            v
        })
    }

    /// Build the column lookup of a texture (chapter 03 §4.2, chapter 09 §7).
    pub fn tex_data(&'static self, wad: &Wad, texnum: usize) -> &'static TexData {
        let tex = &self.textures[texnum];
        tex.data.get_or_init(|| {
            let w = tex.width.max(0) as usize;
            let h = tex.height.max(0) as usize;
            let mut patchcount = vec![0u8; w];
            let mut collump = vec![-1i32; w];
            let mut colofs = vec![0u32; w];
            for p in &tex.patches {
                let d = wad.data(p.patch as usize);
                let pw = rd16(d, 0) as i32;
                let x1 = p.originx;
                let x2 = x1 + pw;
                let x = x1.max(0);
                let x2 = x2.min(tex.width);
                for xx in x..x2 {
                    let xi = xx as usize;
                    patchcount[xi] = patchcount[xi].wrapping_add(1);
                    collump[xi] = p.patch;
                    colofs[xi] = (rd32(d, 8 + 4 * (xx - x1) as usize) as u32).wrapping_add(3);
                }
            }
            let mut cols = Vec::with_capacity(w);
            let mut composite_size: usize = 0;
            let mut stop = false;
            let mut compidx: Vec<i32> = vec![-1; w];
            for x in 0..w {
                if !stop && patchcount[x] == 0 {
                    eprintln!("R_GenerateLookup: column without a patch ({})", crate::wad::name_str(&tex.name));
                    stop = true;
                }
                if !stop && patchcount[x] > 1 {
                    // put together
                    if composite_size as i64 > 0x10000 - h as i64 {
                        crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", crate::wad::name_str(&tex.name)));
                    }
                    compidx[x] = composite_size as i32;
                    composite_size += h;
                }
            }
            // build composite
            let n_round = (composite_size + 7) & !7;
            let mut composite = vec![0u8; n_round + 24 + PAD];
            if n_round + 24 <= composite.len() {
                let v = (n_round as u32).wrapping_add(40);
                composite[n_round..n_round + 4].copy_from_slice(&v.to_le_bytes());
                composite[n_round + 16..n_round + 20].copy_from_slice(&1u32.to_le_bytes());
                composite[n_round + 20..n_round + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
            }
            for p in &tex.patches {
                let d = wad.data(p.patch as usize);
                let pw = rd16(d, 0) as i32;
                let x1 = p.originx;
                let x2 = (x1 + pw).min(tex.width);
                let x = x1.max(0);
                for xx in x..x2 {
                    let ci = compidx[xx as usize];
                    if ci < 0 {
                        continue;
                    }
                    let colofs = rd32(d, 8 + 4 * (xx - x1) as usize) as usize;
                    draw_column_in_cache(d, colofs, &mut composite[ci as usize..ci as usize + h], p.originy, h as i32);
                }
            }
            let first_comp = compidx.iter().find(|&&c| c >= 0).copied().unwrap_or(0);
            for x in 0..w {
                if compidx[x] >= 0 {
                    cols.push(ColRef { src: 0, patch: 0, ofs: (compidx[x] as u32) & 0xffff });
                } else if collump[x] >= 0 {
                    cols.push(ColRef { src: 1, patch: collump[x] as u32, ofs: colofs[x] & 0xffff });
                } else {
                    // column without any patch: undefined, use the first put-together column
                    cols.push(ColRef { src: 0, patch: 0, ofs: first_comp as u32 });
                }
            }
            let composite: &'static [u8] = Box::leak(composite.into_boxed_slice());
            let col_src = cols
                .iter()
                .map(|c| {
                    let d: &'static [u8] = if c.src == 1 { self.padded_lump(wad, c.patch as usize) } else { composite };
                    &d[(c.ofs as usize).min(d.len().saturating_sub(PAD))..]
                })
                .collect();
            TexData { cols, composite, col_src, composite_len: composite_size }
        })
    }
}

/// Write the strips of a patch column into a put-together column.
fn draw_column_in_cache(d: &[u8], colofs: usize, cache: &mut [u8], originy: i32, cacheheight: i32) {
    let mut o = colofs;
    loop {
        if o >= d.len() {
            break;
        }
        let topdelta = d[o];
        if topdelta == 0xff {
            break;
        }
        let length = d[o + 1] as i32;
        let src = o + 3;
        let mut count = length;
        let mut position = originy + topdelta as i32;
        let srcstart = src; // pixels that remain are the first of the strip
        if position < 0 {
            count += position;
            position = 0;
        }
        if position + count > cacheheight {
            count = cacheheight - position;
        }
        if count > 0 {
            for i in 0..count as usize {
                let s = srcstart + i;
                cache[position as usize + i] = if s < d.len() { d[s] } else { 0 };
            }
        }
        o += length as usize + 4;
    }
}
