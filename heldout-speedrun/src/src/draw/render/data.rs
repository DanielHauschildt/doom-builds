//! Pictures for the 3D view: wall texture columns (chapter 03 §4.2, chapter 09 §7),
//! flats, sprites (chapter 03 §4.5), light tables and player colors.
use crate::draw::video::{patch_column_ofs, patch_header};
use crate::game::tables::SPRNAMES;
use crate::game::wad::Wad;
use crate::game::Game;

/// Where a texture column comes from.
#[derive(Clone, Copy, Debug)]
pub enum ColSrc {
    /// lump number and offset of the first pixel (16 bits)
    Patch(usize, usize),
    /// offset in the put-together columns (16 bits)
    Comp(usize),
    /// no patch: undefined, the first put-together column is used
    Empty,
}

pub struct Tex {
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub cols: Vec<ColSrc>,
    /// put-together columns followed by the made-up memory of §7
    pub composite: Vec<u8>,
    /// size of the put-together columns
    pub comp_len: usize,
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

pub struct RenderData {
    pub wad: Wad,
    pub textures: Vec<Tex>,
    pub firstflat: usize,
    pub sprites: Vec<SpriteDef>,
    pub colormaps: Vec<u8>,
    /// tables for players 1 to 3: 3 × 256
    pub translations: Vec<u8>,
}

impl RenderData {
    pub fn new(g: &Game) -> RenderData {
        let wad = g.wad.clone();
        let mut textures = Vec::with_capacity(g.tex.textures.len());
        for def in &g.tex.textures {
            textures.push(build_texture(&wad, def));
        }
        // light tables
        let cm = wad.by_name("COLORMAP");
        let mut colormaps = cm.to_vec();
        colormaps.resize(34 * 256, 0);
        let mut translations = vec![0u8; 3 * 256];
        for i in 0..256usize {
            for t in 0..3 {
                translations[t * 256 + i] = if (0x70..=0x7f).contains(&i) {
                    [0x60u8, 0x40, 0x20][t] + (i as u8 & 0xf)
                } else {
                    i as u8
                };
            }
        }
        let sprites = init_sprites(&wad, g.tex.firstspritelump, g.tex.lastspritelump, g.modified_files);
        RenderData { wad, textures, firstflat: g.tex.firstflat, sprites, colormaps, translations }
    }

    /// The bytes of a texture column (R_GetColumn): a buffer and the offset of pixel 0.
    #[inline]
    pub fn column(&self, tex: i32, col: i32) -> (&[u8], usize) {
        let t = match self.textures.get(tex as usize) {
            Some(t) => t,
            None => return (&[], 0),
        };
        let c = (col & t.widthmask) as usize;
        match t.cols.get(c).copied().unwrap_or(ColSrc::Empty) {
            ColSrc::Patch(l, o) => (self.wad.lump(l), o),
            ColSrc::Comp(o) => (&t.composite, o),
            ColSrc::Empty => {
                if t.comp_len > 0 {
                    (&t.composite, 0)
                } else {
                    (&[], 0)
                }
            }
        }
    }

    pub fn flat(&self, lumpnum: i64) -> &[u8] {
        if lumpnum < 0 || lumpnum as usize >= self.wad.lumps.len() {
            return &[];
        }
        self.wad.lump(lumpnum as usize)
    }

    pub fn sprite_lump(&self, l: usize) -> &[u8] {
        self.wad.lump(l)
    }
}

fn build_texture(wad: &Wad, def: &crate::game::textures::TextureDef) -> Tex {
    let width = def.width.max(0);
    let height = def.height;
    let mut j = 1;
    while j * 2 <= width {
        j <<= 1;
    }
    let widthmask = j - 1;
    let w = width as usize;
    let mut patchcount = vec![0u8; w];
    let mut cols = vec![ColSrc::Empty; w];
    let mut lumps = vec![usize::MAX; w];
    for p in &def.patches {
        let lump = match p.lump {
            Some(l) => l,
            None => continue,
        };
        let pd = wad.lump(lump);
        let ph = patch_header(pd);
        let x1 = p.originx;
        let mut x2 = x1 + ph.width;
        let mut x = x1.max(0);
        if x2 > width {
            x2 = width;
        }
        while x < x2 {
            let xi = x as usize;
            patchcount[xi] = patchcount[xi].wrapping_add(1);
            lumps[xi] = lump;
            let ofs = (patch_column_ofs(pd, x - x1) + 3) & 0xffff;
            cols[xi] = ColSrc::Patch(lump, ofs);
            x += 1;
        }
    }
    let mut size: usize = 0;
    let mut composite_cols = vec![false; w];
    for x in 0..w {
        if patchcount[x] == 0 {
            eprintln!("R_GenerateLookup: column without a patch ({})", def.name);
            break;
        }
        if patchcount[x] > 1 {
            if size as i64 > 0x10000 - height as i64 {
                crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", def.name));
            }
            cols[x] = ColSrc::Comp(size & 0xffff);
            composite_cols[x] = true;
            size += height.max(0) as usize;
        }
    }
    let _ = lumps;
    // put together
    let n = (size + 7) & !7;
    let mut composite = vec![0u8; n + 64];
    composite[n..n + 4].copy_from_slice(&((n as u32) + 40).to_le_bytes());
    composite[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
    composite[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
    if size > 0 {
        for p in &def.patches {
            let lump = match p.lump {
                Some(l) => l,
                None => continue,
            };
            let pd = wad.lump(lump);
            let ph = patch_header(pd);
            let x1 = p.originx;
            let mut x2 = x1 + ph.width;
            let mut x = x1.max(0);
            if x2 > width {
                x2 = width;
            }
            while x < x2 {
                let xi = x as usize;
                if composite_cols[xi] {
                    if let ColSrc::Comp(o) = cols[xi] {
                        let mut po = patch_column_ofs(pd, x - x1);
                        // R_DrawColumnInCache
                        loop {
                            if po >= pd.len() || pd[po] == 0xff {
                                break;
                            }
                            let top = pd[po] as i32;
                            let mut count = *pd.get(po + 1).unwrap_or(&0) as i32;
                            let src = po + 3;
                            let mut position = p.originy + top;
                            if position < 0 {
                                count += position;
                                position = 0;
                            }
                            if position + count > height {
                                count = height - position;
                            }
                            if count > 0 {
                                for k in 0..count as usize {
                                    let dst = o + position as usize + k;
                                    if dst < composite.len() {
                                        composite[dst] = *pd.get(src + k).unwrap_or(&0);
                                    }
                                }
                            }
                            po += pd.get(po + 1).copied().unwrap_or(0) as usize + 4;
                        }
                    }
                }
                x += 1;
            }
        }
    }
    Tex { width, height, widthmask, cols, composite, comp_len: size }
}

fn init_sprites(wad: &Wad, first: usize, last: usize, modified: bool) -> Vec<SpriteDef> {
    let mut out = Vec::with_capacity(SPRNAMES.len());
    for name in SPRNAMES.iter() {
        let nb = name.as_bytes();
        // per frame: rotate state -1 none, 0 single, 1 rotations
        let mut rot = [-1i32; 29];
        let mut lumps = [[usize::MAX; 8]; 29];
        let mut flips = [[false; 8]; 29];
        let mut maxframe: i32 = -1;
        let mut install = |lump: usize, frame: i32, rotation: i32, flipped: bool, maxframe: &mut i32| {
            if !(0..29).contains(&frame) || !(0..=8).contains(&rotation) {
                crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
            }
            if frame > *maxframe {
                *maxframe = frame;
            }
            let f = frame as usize;
            let fc = (frame as u8 + b'A') as char;
            if rotation == 0 {
                if rot[f] == 0 {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, fc));
                }
                if rot[f] == 1 {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc));
                }
                rot[f] = 0;
                for r in 0..8 {
                    lumps[f][r] = lump;
                    flips[f][r] = flipped;
                }
                return;
            }
            if rot[f] == 0 {
                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc));
            }
            rot[f] = 1;
            let r = (rotation - 1) as usize;
            if lumps[f][r] != usize::MAX {
                crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, fc, (b'1' + r as u8) as char));
            }
            lumps[f][r] = lump;
            flips[f][r] = flipped;
        };
        if last + 1 > first {
            for l in first..=last {
                let ln = wad.lumps[l].name;
                if ln[0..4] != nb[0..4] {
                    continue;
                }
                let frame = ln[4] as i32 - b'A' as i32;
                let rotation = ln[5] as i32 - b'0' as i32;
                let patched = if modified { wad.check_num(&wad.name(l)).unwrap_or(l) } else { l };
                install(patched, frame, rotation, false, &mut maxframe);
                if ln[6] != 0 {
                    let frame = ln[6] as i32 - b'A' as i32;
                    let rotation = ln[7] as i32 - b'0' as i32;
                    install(l, frame, rotation, true, &mut maxframe);
                }
            }
        }
        let mut def = SpriteDef::default();
        if maxframe >= 0 {
            for f in 0..=maxframe as usize {
                match rot[f] {
                    -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", name, (f as u8 + b'A') as char)),
                    1 => {
                        for r in 0..8 {
                            if lumps[f][r] == usize::MAX {
                                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", name, (f as u8 + b'A') as char));
                            }
                        }
                    }
                    _ => {}
                }
                def.frames.push(SpriteFrame { rotate: rot[f] == 1, lump: lumps[f], flip: flips[f] });
            }
        }
        out.push(def);
    }
    out
}
