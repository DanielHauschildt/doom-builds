//! Data the 3D view needs: texture columns, sprite frames, light tables (chapter 03 §4, chapter 09 §7).

use crate::game::data::SPRITE_NAMES;
use crate::game::fatal;
use crate::game::fixed::*;
use crate::game::wad::{name_str, rd16, rd32, Wad};
use crate::game::Game;

/// Where a texture column's bytes come from.
#[derive(Clone, Copy)]
pub enum ColSrc {
    /// Lump of a patch, offset of the first pixel (16 bits kept).
    Patch(usize, usize),
    /// Offset into the texture's put-together columns.
    Composite(usize),
}

pub struct TexData {
    pub width: i32,
    pub height: Fixed,
    pub widthmask: i32,
    pub cols: Vec<ColSrc>,
    /// Put-together columns followed by the imitation of the memory after them (ch09 §7).
    pub composite: Vec<u8>,
    /// Size of the put-together columns in bytes.
    pub compsize: usize,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [usize; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

/// Width, left offset, top offset of a sprite lump, as fixed-point numbers.
#[derive(Clone, Copy, Default)]
pub struct SpriteDims {
    pub width: Fixed,
    pub offset: Fixed,
    pub topoffset: Fixed,
}

pub struct RData {
    pub textures: Vec<TexData>,
    pub sprites: Vec<SpriteDef>,
    pub colormaps: Vec<u8>,
    pub translations: [[u8; 256]; 3],
}

fn build_texture(wad: &Wad, t: &crate::game::textures::Texture) -> TexData {
    let width = t.width.max(0);
    let w = width as usize;
    let mut patchcount = vec![0u8; w];
    let mut collump: Vec<i64> = vec![i64::MIN; w];
    let mut colofs: Vec<usize> = vec![0; w];
    for p in &t.patches {
        let lump = match p.patch {
            Some(l) => l,
            None => continue,
        };
        let data = wad.lump(lump);
        let pw = rd16(data, 0);
        let x1 = p.originx;
        let mut x2 = x1 + pw;
        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > width {
            x2 = width;
        }
        while x < x2 {
            let xi = x as usize;
            patchcount[xi] = patchcount[xi].wrapping_add(1);
            collump[xi] = lump as i64;
            let co = 8 + 4 * (x - x1) as usize;
            let ofs = if co + 4 <= data.len() { rd32(data, co) } else { 0 };
            colofs[xi] = (ofs.wrapping_add(3) as u32 & 0xffff) as usize;
            x += 1;
        }
    }
    let mut compsize = 0usize;
    for x in 0..w {
        if patchcount[x] == 0 {
            eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&t.name));
            // This column: undefined; use the first put-together column.
            collump[x] = -2;
            colofs[x] = 0;
            break;
        }
        if patchcount[x] > 1 {
            collump[x] = -1;
            colofs[x] = compsize & 0xffff;
            if compsize as i64 > 0x10000 - t.height as i64 {
                fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&t.name)));
            }
            compsize += t.height.max(0) as usize;
        }
    }
    // Put the columns together.
    let n = (compsize + 7) & !7;
    let mut composite = vec![0u8; n + 24];
    let th = t.height;
    for p in &t.patches {
        let lump = match p.patch {
            Some(l) => l,
            None => continue,
        };
        let data = wad.lump(lump);
        let pw = rd16(data, 0);
        let x1 = p.originx;
        let mut x2 = x1 + pw;
        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > width {
            x2 = width;
        }
        while x < x2 {
            let xi = x as usize;
            x += 1;
            if collump[xi] != -1 {
                continue;
            }
            let co = 8 + 4 * (xi as i32 - x1) as usize;
            let mut pp = rd32(data, co) as usize;
            let base = colofs[xi];
            while pp < data.len() && data[pp] != 0xff {
                let top = data[pp] as i32;
                let len = *data.get(pp + 1).unwrap_or(&0) as i32;
                let mut count = len;
                let mut position = p.originy + top;
                let src = pp + 3;
                if position < 0 {
                    count += position;
                    position = 0;
                }
                if position + count > th {
                    count = th - position;
                }
                for k in 0..count.max(0) as usize {
                    let b = *data.get(src + k).unwrap_or(&0);
                    if base + position as usize + k < composite.len() {
                        composite[base + position as usize + k] = b;
                    }
                }
                pp += len as usize + 4;
            }
        }
    }
    let put = |c: &mut Vec<u8>, o: usize, v: u32| c[o..o + 4].copy_from_slice(&v.to_le_bytes());
    put(&mut composite, n, (n + 40) as u32);
    put(&mut composite, n + 16, 1);
    put(&mut composite, n + 20, 0x1D4A11);
    let cols = (0..w)
        .map(|x| match collump[x] {
            l if l >= 0 => ColSrc::Patch(l as usize, colofs[x]),
            -1 => ColSrc::Composite(colofs[x]),
            _ => ColSrc::Composite(0),
        })
        .collect();
    let mut j = 1;
    while j * 2 <= width {
        j <<= 1;
    }
    TexData { width, height: t.height << FRACBITS, widthmask: j - 1, cols, composite, compsize }
}

fn init_sprites(wad: &Wad, first: usize, num: usize) -> Vec<SpriteDef> {
    let modified = wad.files.len() > 1;
    let mut out = Vec::with_capacity(SPRITE_NAMES.len());
    for sname in SPRITE_NAMES.iter() {
        let sb = sname.as_bytes();
        let mut tmp: Vec<(i32, [Option<usize>; 8], [bool; 8])> = vec![(-1, [None; 8], [false; 8]); 29];
        let mut maxframe: i32 = -1;
        let mut install = |lump: usize, frame: i32, rotation: i32, flipped: bool, maxframe: &mut i32| {
            if !(0..29).contains(&frame) || !(0..=8).contains(&rotation) {
                fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
            }
            if frame > *maxframe {
                *maxframe = frame;
            }
            let t = &mut tmp[frame as usize];
            if rotation == 0 {
                if t.0 == 0 {
                    fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", sname, (b'A' + frame as u8) as char));
                }
                if t.0 == 1 {
                    fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (b'A' + frame as u8) as char));
                }
                t.0 = 0;
                for r in 0..8 {
                    t.1[r] = Some(lump);
                    t.2[r] = flipped;
                }
                return;
            }
            if t.0 == 0 {
                fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (b'A' + frame as u8) as char));
            }
            t.0 = 1;
            let r = (rotation - 1) as usize;
            if t.1[r].is_some() {
                fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sname, (b'A' + frame as u8) as char, (b'1' + r as u8) as char));
            }
            t.1[r] = Some(lump);
            t.2[r] = flipped;
        };
        for l in first..first + num {
            let n = &wad.lumps[l].name;
            if &n[0..4] != sb {
                continue;
            }
            let frame = n[4] as i32 - b'A' as i32;
            let rotation = n[5] as i32 - b'0' as i32;
            let patched = if modified { wad.check_num8(n).unwrap_or(l) } else { l };
            install(patched, frame, rotation, false, &mut maxframe);
            if n[6] != 0 {
                install(l, n[6] as i32 - b'A' as i32, n[7] as i32 - b'0' as i32, true, &mut maxframe);
            }
        }
        if maxframe == -1 {
            out.push(SpriteDef::default());
            continue;
        }
        let mut frames = Vec::new();
        for f in 0..=maxframe as usize {
            let t = &tmp[f];
            match t.0 {
                -1 => fatal(&format!("R_InitSprites: No patches found for {} frame {}", sname, (b'A' + f as u8) as char)),
                0 => {}
                _ => {
                    for r in 0..8 {
                        if t.1[r].is_none() {
                            fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", sname, (b'A' + f as u8) as char));
                        }
                    }
                }
            }
            frames.push(SpriteFrame { rotate: t.0 == 1, lump: t.1.map(|x| x.unwrap_or(0)), flip: t.2 });
        }
        out.push(SpriteDef { frames });
    }
    out
}

impl RData {
    pub fn load(game: &Game) -> RData {
        let wad = &game.wad;
        let textures = game.tex.textures.iter().map(|t| build_texture(wad, t)).collect();
        let sprites = init_sprites(wad, game.tex.firstspritelump, game.tex.numspritelumps);
        let mut colormaps = wad.lump_by_name("COLORMAP").to_vec();
        colormaps.resize(34 * 256, 0);
        let mut translations = [[0u8; 256]; 3];
        for i in 0..256usize {
            for t in 0..3 {
                translations[t][i] = if (0x70..=0x7f).contains(&i) {
                    [0x60u8, 0x40, 0x20][t] + (i as u8 & 0xf)
                } else {
                    i as u8
                };
            }
        }
        RData { textures, sprites, colormaps, translations }
    }

    pub fn sprite_dims(wad: &Wad, lump: usize) -> SpriteDims {
        let d = wad.lump(lump);
        if d.len() < 8 {
            return SpriteDims::default();
        }
        SpriteDims { width: rd16(d, 0) << FRACBITS, offset: rd16(d, 4) << FRACBITS, topoffset: rd16(d, 6) << FRACBITS }
    }
}
