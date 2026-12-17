//! Graphics data for the renderer: light tables, texture columns (ch03 §4.2, ch09 §7),
//! flats (ch03 §4.4), sprite frames (ch03 §4.5) and player color translations (ch03 §4.7).
use crate::fixed::*;
use crate::textures::Textures;
use crate::wad::*;

/// Zero bytes after every block in the pool, so that reads past a column stay inside (ch09 §7: "use 0").
pub const POOL_PAD: usize = 512;

/// One column of a wall texture.
#[derive(Clone, Copy, Default)]
pub struct TexCol {
    /// absolute pool offset of the first pixel of the column
    pub ofs: u32,
    /// absolute pool offset where the source block (patch lump or composite data) ends
    pub end: u32,
    /// absolute pool offset of the start of the source block
    pub start: u32,
    /// column put together from several patches
    pub composite: bool,
}

pub struct TexInfo {
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub columns: Vec<TexCol>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteLump {
    /// pool offset of the lump
    pub ofs: u32,
    pub len: u32,
    pub width: Fixed,
    pub offset: Fixed,
    pub topoffset: Fixed,
    pub pwidth: i32,
}

pub struct GfxData {
    pub pool: Vec<u8>,
    pub colormaps: Vec<u8>,
    pub textures: Vec<TexInfo>,
    pub textureheight: Vec<Fixed>,
    pub flats: Vec<u8>,
    pub numflats: usize,
    pub sprites: Vec<SpriteDef>,
    pub spritelumps: Vec<SpriteLump>,
    pub translations: Vec<u8>,
}

fn pool_add(pool: &mut Vec<u8>, data: &[u8]) -> u32 {
    let o = pool.len();
    pool.extend_from_slice(data);
    pool.resize(pool.len() + POOL_PAD, 0);
    o as u32
}

impl GfxData {
    pub fn load(wad: &Wad, tex: &Textures) -> GfxData {
        let mut pool: Vec<u8> = Vec::with_capacity(16 << 20);
        // ---- light tables
        let cm = wad.lump_by_name("COLORMAP").unwrap_or_else(|| crate::fatal("W_GetNumForName: COLORMAP not found!"));
        let mut colormaps = vec![0u8; 34 * 256];
        let n = cm.len().min(colormaps.len());
        colormaps[..n].copy_from_slice(&cm[..n]);

        // ---- patches used by textures go into the pool once each
        let mut lump_pool: Vec<Option<u32>> = vec![None; wad.lumps.len()];
        let mut textures = Vec::with_capacity(tex.defs.len());
        let mut textureheight = Vec::with_capacity(tex.defs.len());
        for def in &tex.defs {
            for p in &def.patches {
                if let Some(l) = p.lump {
                    if lump_pool[l].is_none() {
                        lump_pool[l] = Some(pool_add(&mut pool, wad.lump(l)));
                    }
                }
            }
            textures.push(build_texture(wad, def, &lump_pool, &mut pool));
            textureheight.push(def.height << FRACBITS);
        }

        // ---- flats
        let numflats = tex.numflats;
        let mut flats = vec![0u8; numflats.max(1) * 4096];
        for i in 0..numflats {
            let d = wad.lump(tex.firstflat + i);
            let n = d.len().min(4096);
            flats[i * 4096..i * 4096 + n].copy_from_slice(&d[..n]);
        }

        // ---- sprite lumps
        let mut spritelumps = Vec::with_capacity(tex.numspritelumps);
        for i in 0..tex.numspritelumps {
            let d = wad.lump(tex.firstspritelump + i);
            let o = pool_add(&mut pool, d);
            let (w, lo, to) = if d.len() >= 8 { (rd16(d, 0), rd16(d, 4), rd16(d, 6)) } else { (0, 0, 0) };
            spritelumps.push(SpriteLump {
                ofs: o,
                len: d.len() as u32,
                width: w << FRACBITS,
                offset: lo << FRACBITS,
                topoffset: to << FRACBITS,
                pwidth: w,
            });
        }
        let sprites = init_sprite_defs(wad, tex);

        // ---- translations (ch03 §4.7)
        let mut translations = vec![0u8; 3 * 256];
        for i in 0..256usize {
            if (0x70..=0x7f).contains(&i) {
                translations[i] = (0x60 + (i & 0xf)) as u8;
                translations[i + 256] = (0x40 + (i & 0xf)) as u8;
                translations[i + 512] = (0x20 + (i & 0xf)) as u8;
            } else {
                translations[i] = i as u8;
                translations[i + 256] = i as u8;
                translations[i + 512] = i as u8;
            }
        }
        pool.resize(pool.len() + POOL_PAD, 0);
        GfxData { pool, colormaps, textures, textureheight, flats, numflats, sprites, spritelumps, translations }
    }

    /// Flat pixels for a (translated) flat number; unknown numbers give a black flat.
    #[inline]
    pub fn flat(&self, num: i32) -> &[u8] {
        if num >= 0 && (num as usize) < self.numflats {
            &self.flats[num as usize * 4096..num as usize * 4096 + 4096]
        } else {
            &ZERO_FLAT
        }
    }

    /// R_GetColumn: the column of a texture, number taken modulo the texture width.
    #[inline]
    pub fn tex_column(&self, tex: i32, col: i32) -> TexCol {
        match self.textures.get(tex as usize) {
            Some(t) if !t.columns.is_empty() => t.columns[(col & t.widthmask) as usize],
            _ => TexCol { ofs: 0, end: 0, start: 0, composite: false },
        }
    }
}

static ZERO_FLAT: [u8; 4096] = [0; 4096];

fn largest_pow2(w: i32) -> i32 {
    let mut j = 1;
    while j * 2 <= w {
        j <<= 1;
    }
    j
}

/// R_GenerateLookup + R_GenerateComposite.
fn build_texture(wad: &Wad, def: &crate::textures::TextureDef, lump_pool: &[Option<u32>], pool: &mut Vec<u8>) -> TexInfo {
    let width = def.width.max(0);
    let height = def.height;
    let w = width as usize;
    let mut patchcount = vec![0u8; w];
    let mut collump: Vec<Option<usize>> = vec![None; w];
    let mut colofs: Vec<u16> = vec![0; w];
    for p in &def.patches {
        let Some(l) = p.lump else { continue };
        let d = wad.lump(l);
        if d.len() < 8 {
            continue;
        }
        let pw = rd16(d, 0);
        let x1 = p.originx;
        let x2 = x1 + pw;
        let mut x = x1.max(0);
        let x2 = x2.min(width);
        while x < x2 {
            patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
            collump[x as usize] = Some(l);
            let co = 8 + (x - x1) as usize * 4;
            let cofs = if co + 4 <= d.len() { rd32(d, co) } else { 0 };
            colofs[x as usize] = (cofs.wrapping_add(3) & 0xffff) as u16;
            x += 1;
        }
    }
    // composite columns
    let mut composite_size: i32 = 0;
    let mut is_comp = vec![false; w];
    let mut nopatch = vec![false; w];
    for x in 0..w {
        if patchcount[x] == 0 {
            eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&def.name));
            nopatch[x] = true;
            break;
        }
        if patchcount[x] > 1 {
            is_comp[x] = true;
            colofs[x] = composite_size as u16;
            if composite_size > 0x10000 - height {
                crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&def.name)));
            }
            composite_size += height;
        }
    }
    // build the composite block
    let csize = composite_size.max(0) as usize;
    let n = (csize + 7) & !7;
    let mut block = vec![0u8; n + 24];
    let put32 = |b: &mut Vec<u8>, o: usize, v: u32| b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    put32(&mut block, n, (n + 40) as u32);
    put32(&mut block, n + 16, 1);
    put32(&mut block, n + 20, 0x1D4A11);
    for p in &def.patches {
        let Some(l) = p.lump else { continue };
        let d = wad.lump(l);
        if d.len() < 8 {
            continue;
        }
        let pw = rd16(d, 0);
        let x1 = p.originx;
        let x2 = (x1 + pw).min(width);
        let mut x = x1.max(0);
        while x < x2 {
            if is_comp[x as usize] {
                let co = 8 + (x - x1) as usize * 4;
                if co + 4 <= d.len() {
                    let mut o = rd32(d, co) as u32 as usize;
                    let base = colofs[x as usize] as usize;
                    // R_DrawColumnInCache
                    while o < d.len() && d[o] != 0xff {
                        let top = d[o] as i32;
                        let mut count = d.get(o + 1).copied().unwrap_or(0) as i32;
                        let src = o + 3;
                        let mut position = p.originy + top;
                        if position < 0 {
                            count += position;
                            position = 0;
                        }
                        if position + count > height {
                            count = height - position;
                        }
                        if count > 0 {
                            for i in 0..count as usize {
                                let v = d.get(src + i).copied().unwrap_or(0);
                                block[base + position as usize + i] = v;
                            }
                        }
                        o += d.get(o + 1).copied().unwrap_or(0) as usize + 4;
                    }
                }
            }
            x += 1;
        }
    }
    let cstart = pool_add(pool, &block);
    let cend = cstart + csize as u32;
    let mut columns = Vec::with_capacity(w);
    for x in 0..w {
        let c = if is_comp[x] || nopatch[x] || collump[x].is_none() {
            let ofs = if is_comp[x] { colofs[x] as u32 } else { 0 };
            TexCol { ofs: cstart + ofs, end: cend, start: cstart, composite: true }
        } else {
            let l = collump[x].unwrap();
            let ps = lump_pool[l].unwrap_or(0);
            let len = wad.lumps[l].len as u32;
            TexCol { ofs: ps + colofs[x] as u32, end: ps + len, start: ps, composite: false }
        };
        columns.push(c);
    }
    TexInfo { width, height, widthmask: largest_pow2(width.max(1)) - 1, columns }
}

/// R_InitSpriteDefs (ch03 §4.5).
fn init_sprite_defs(wad: &Wad, tex: &Textures) -> Vec<SpriteDef> {
    let mut out = Vec::with_capacity(crate::data::SPRITE_NAMES.len());
    let start = tex.firstspritelump;
    let end = start + tex.numspritelumps;
    for sname in crate::data::SPRITE_NAMES.iter() {
        let sn = name8(sname);
        let mut tmp: Vec<(i32, [i32; 8], [bool; 8])> = vec![(-1, [-1; 8], [false; 8]); 29];
        let mut maxframe: i32 = -1;
        let mut install = |lump: usize, frame: i32, rot: i32, flipped: bool, maxframe: &mut i32| {
            if !(0..29).contains(&frame) || !(0..=8).contains(&rot) {
                crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
            }
            if frame > *maxframe {
                *maxframe = frame;
            }
            let t = &mut tmp[frame as usize];
            let rel = (lump - start) as i32;
            if rot == 0 {
                if t.0 == 0 {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", sname, (b'A' + frame as u8) as char));
                }
                if t.0 == 1 {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (b'A' + frame as u8) as char));
                }
                t.0 = 0;
                for r in 0..8 {
                    t.1[r] = rel;
                    t.2[r] = flipped;
                }
                return;
            }
            if t.0 == 0 {
                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (b'A' + frame as u8) as char));
            }
            t.0 = 1;
            let r = (rot - 1) as usize;
            if t.1[r] != -1 {
                crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sname, (b'A' + frame as u8) as char, rot));
            }
            t.1[r] = rel;
            t.2[r] = flipped;
        };
        for l in start..end {
            let nm = wad.lumps[l].name;
            if nm[0..4] != sn[0..4] {
                continue;
            }
            let frame = nm[4] as i32 - b'A' as i32;
            let rot = nm[5] as i32 - b'0' as i32;
            install(l, frame, rot, false, &mut maxframe);
            if nm[6] != 0 {
                let frame = nm[6] as i32 - b'A' as i32;
                let rot = nm[7] as i32 - b'0' as i32;
                install(l, frame, rot, true, &mut maxframe);
            }
        }
        let mut def = SpriteDef::default();
        if maxframe >= 0 {
            for f in 0..=maxframe as usize {
                let t = tmp[f];
                match t.0 {
                    -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", sname, (b'A' + f as u8) as char)),
                    1 => {
                        if t.1.iter().any(|&l| l == -1) {
                            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", sname, (b'A' + f as u8) as char));
                        }
                    }
                    _ => {}
                }
                def.frames.push(SpriteFrame { rotate: t.0 == 1, lump: t.1, flip: t.2 });
            }
        }
        out.push(def);
    }
    out
}
