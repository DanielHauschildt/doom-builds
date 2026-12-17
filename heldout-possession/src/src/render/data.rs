//! Picture data for the 3D view (ch03 §4, ch09 §7): composite wall textures with their original
//! mistakes, flats, sprites with rotations and mirroring, light tables and player colors.
use crate::assets::Assets;
use crate::info::Info;
use crate::wad::{fatal, name_str, rd_i16, rd_i32, Wad};
use std::collections::HashMap;

/// Zero bytes appended to every byte buffer, so that reads past a column's end find something.
const PAD: usize = 512;

/// A wall texture ready for drawing.
pub struct Texture {
    pub width: i32,
    pub height: i32,
    /// height as a fixed-point number
    pub height_fixed: i32,
    pub widthmask: i32,
    /// per column: (buffer, offset of the column's first byte)
    pub cols: Vec<(u32, u32)>,
    /// buffer of the put-together columns
    pub composite: u32,
    /// bytes of put-together columns (without the tail)
    pub composite_size: usize,
}

#[derive(Clone, Copy)]
pub struct SpriteFrame {
    pub rotate: bool,
    /// absolute lump numbers
    pub lump: [usize; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Copy, Default)]
pub struct SpriteLump {
    pub buf: u32,
    pub width: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
}

pub struct RenderData {
    /// byte buffers: lumps (padded) and put-together texture columns
    pub bufs: Vec<Vec<u8>>,
    /// lump number -> buffer
    lump_buf: HashMap<usize, u32>,
    pub textures: Vec<Texture>,
    pub sprites: Vec<Vec<SpriteFrame>>,
    /// lump number -> sprite picture info
    pub sprite_lumps: HashMap<usize, SpriteLump>,
    /// 34 light tables of 256
    pub colormaps: Vec<u8>,
    /// player colors 1..3 (index 0 = identity)
    pub translations: [[u8; 256]; 4],
    /// flats by lump number, built on demand (4096 bytes each)
    flats: HashMap<usize, Box<[u8; 4096]>>,
    pub firstflat: i32,
    pub numlumps: usize,
    /// shared lump data (cheap clone of Arcs)
    wad: Wad,
}

impl RenderData {
    pub fn new(wad: &Wad, assets: &Assets, info: &Info) -> RenderData {
        let mut d = RenderData {
            bufs: Vec::new(),
            lump_buf: HashMap::new(),
            textures: Vec::new(),
            sprites: Vec::new(),
            sprite_lumps: HashMap::new(),
            colormaps: Vec::new(),
            translations: [[0u8; 256]; 4],
            flats: HashMap::new(),
            firstflat: assets.firstflat as i32,
            numlumps: wad.lumps.len(),
            wad: wad.clone(),
        };
        let mut cm = wad.lump_by_name("COLORMAP").to_vec();
        cm.resize(34 * 256, 0);
        d.colormaps = cm;
        for t in 0..4 {
            for i in 0..256 {
                d.translations[t][i] = i as u8;
                if t > 0 && (0x70..=0x7f).contains(&i) {
                    let base = [0, 0x60, 0x40, 0x20][t];
                    d.translations[t][i] = (base + (i & 0xf)) as u8;
                }
            }
        }
        d.init_textures(wad, assets);
        d.init_sprites(wad, assets, info);
        d
    }

    fn buf_for_lump(&mut self, wad: &Wad, lump: usize) -> u32 {
        if let Some(&b) = self.lump_buf.get(&lump) {
            return b;
        }
        let mut v = wad.lump(lump).to_vec();
        v.resize(v.len() + PAD, 0);
        self.bufs.push(v);
        let b = (self.bufs.len() - 1) as u32;
        self.lump_buf.insert(lump, b);
        b
    }

    /// R_InitTextures + R_GenerateLookup + R_GenerateComposite (ch03 §4.2, ch09 §7).
    fn init_textures(&mut self, wad: &Wad, assets: &Assets) {
        for def in &assets.textures {
            let width = def.width.max(0);
            let height = def.height;
            let wcount = width as usize;
            // patch buffers (missing patch used by a texture: fatal)
            let mut pbufs = Vec::new();
            for &(_, _, pn) in &def.patches {
                let lump = match assets.patch_lumps.get(pn as usize).copied().flatten() {
                    Some(l) if pn >= 0 => l,
                    _ => fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&def.name))),
                };
                pbufs.push((lump, self.buf_for_lump(wad, lump)));
            }
            // lookup
            let mut patchcount = vec![0u8; wcount];
            let mut collump: Vec<i64> = vec![-2; wcount]; // -2 undefined, -1 composite, else buffer
            let mut colofs: Vec<u32> = vec![0; wcount];
            for (pi, &(ox, _oy, _)) in def.patches.iter().enumerate() {
                let (lump, b) = pbufs[pi];
                let p = wad.lump(lump);
                let pw = rd_i16(p, 0) as i32;
                let x1 = ox;
                let x2 = (x1 + pw).min(width);
                let mut x = x1.max(0);
                while x < x2 {
                    patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
                    collump[x as usize] = b as i64;
                    let cofs = rd_i32(p, 8 + (x - x1) as usize * 4);
                    colofs[x as usize] = (cofs.wrapping_add(3) as u32) & 0xffff;
                    x += 1;
                }
            }
            let mut compsize: usize = 0;
            for x in 0..wcount {
                if patchcount[x] == 0 {
                    eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&def.name));
                    break;
                }
                if patchcount[x] > 1 {
                    collump[x] = -1;
                    colofs[x] = (compsize & 0xffff) as u32;
                    if compsize as i64 > 0x10000 - height as i64 {
                        fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&def.name)));
                    }
                    compsize += height.max(0) as usize;
                }
            }
            // composite with the tail of ch09 §7
            let n = (compsize + 7) & !7;
            let mut comp = vec![0u8; n + 24 + PAD];
            comp[n..n + 4].copy_from_slice(&((n + 40) as u32).to_le_bytes());
            comp[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
            comp[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
            for (pi, &(ox, oy, _)) in def.patches.iter().enumerate() {
                let (lump, _) = pbufs[pi];
                let p = wad.lump(lump);
                let pw = rd_i16(p, 0) as i32;
                let x1 = ox;
                let x2 = (x1 + pw).min(width);
                let mut x = x1.max(0);
                while x < x2 {
                    if collump[x as usize] == -1 {
                        let base = colofs[x as usize] as usize;
                        let mut o = rd_i32(p, 8 + (x - x1) as usize * 4) as usize;
                        // R_DrawColumnInCache
                        loop {
                            let Some(&top) = p.get(o) else { break };
                            if top == 0xff {
                                break;
                            }
                            let len = *p.get(o + 1).unwrap_or(&0) as i32;
                            let mut count = len;
                            let mut position = oy + top as i32;
                            if position < 0 {
                                count += position;
                                position = 0;
                            }
                            if position + count > height {
                                count = height - position;
                            }
                            for i in 0..count.max(0) as usize {
                                comp[base + position as usize + i] = *p.get(o + 3 + i).unwrap_or(&0);
                            }
                            o += len as usize + 4;
                        }
                    }
                    x += 1;
                }
            }
            self.bufs.push(comp);
            let cb = (self.bufs.len() - 1) as u32;
            let cols = (0..wcount)
                .map(|x| match collump[x] {
                    -1 => (cb, colofs[x]),
                    -2 => (cb, 0),
                    b => (b as u32, colofs[x]),
                })
                .collect();
            let mut j = 1;
            while j * 2 <= width {
                j <<= 1;
            }
            self.textures.push(Texture {
                width,
                height,
                height_fixed: height << 16,
                widthmask: j - 1,
                cols,
                composite: cb,
                composite_size: compsize,
            });
        }
        if self.textures.is_empty() {
            fatal("R_InitTextures: no textures");
        }
    }

    /// R_InitSprites (ch03 §4.5).
    fn init_sprites(&mut self, wad: &Wad, assets: &Assets, info: &Info) {
        let modified = wad.file_starts.len() > 1;
        let first = assets.firstspritelump;
        let last = assets.lastspritelump;
        for name in &info.sprnames {
            let nb = name.as_bytes();
            let mut temp: Vec<(i32, [i64; 8], [bool; 8])> = vec![(-1, [-1; 8], [false; 8]); 29];
            let mut maxframe: i32 = -1;
            let mut install = |lump: usize, frame: i32, rot: i32, flipped: bool, maxframe: &mut i32| {
                if !(0..29).contains(&frame) || !(0..=8).contains(&rot) {
                    fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {lump}"));
                }
                let f = &mut temp[frame as usize];
                if frame > *maxframe {
                    *maxframe = frame;
                }
                if rot == 0 {
                    if f.0 == 0 {
                        fatal(&format!("R_InitSprites: Sprite {name} frame {} has multip rot=0 lump", (b'A' + frame as u8) as char));
                    }
                    if f.0 == 1 {
                        fatal(&format!("R_InitSprites: Sprite {name} frame {} has rotations and a rot=0 lump", (b'A' + frame as u8) as char));
                    }
                    f.0 = 0;
                    for r in 0..8 {
                        f.1[r] = lump as i64;
                        f.2[r] = flipped;
                    }
                    return;
                }
                if f.0 == 0 {
                    fatal(&format!("R_InitSprites: Sprite {name} frame {} has rotations and a rot=0 lump", (b'A' + frame as u8) as char));
                }
                f.0 = 1;
                let r = (rot - 1) as usize;
                if f.1[r] != -1 {
                    fatal(&format!("R_InitSprites: Sprite {name} : {} : {} has two lumps mapped to it", (b'A' + frame as u8) as char, (b'1' + r as u8) as char));
                }
                f.1[r] = lump as i64;
                f.2[r] = flipped;
            };
            if last >= first {
                for l in first..=last {
                    let ln = &wad.lumps[l].name;
                    if &ln[0..4] != &nb[0..4.min(nb.len())] {
                        continue;
                    }
                    let frame = ln[4] as i32 - b'A' as i32;
                    let rot = ln[5] as i32 - b'0' as i32;
                    let patched = if modified { wad.check_num(&name_str(ln)).unwrap_or(l) } else { l };
                    install(patched, frame, rot, false, &mut maxframe);
                    if ln[6] != 0 {
                        let frame = ln[6] as i32 - b'A' as i32;
                        let rot = ln[7] as i32 - b'0' as i32;
                        install(l, frame, rot, true, &mut maxframe);
                    }
                }
            }
            let mut frames = Vec::new();
            for f in 0..=maxframe {
                let t = &temp[f as usize];
                match t.0 {
                    -1 => fatal(&format!("R_InitSprites: No patches found for {name} frame {}", (b'A' + f as u8) as char)),
                    0 => {}
                    _ => {
                        if t.1.iter().any(|&l| l == -1) {
                            fatal(&format!("R_InitSprites: Sprite {name} frame {} is missing rotations", (b'A' + f as u8) as char));
                        }
                    }
                }
                let mut lump = [0usize; 8];
                for r in 0..8 {
                    lump[r] = t.1[r] as usize;
                }
                frames.push(SpriteFrame { rotate: t.0 == 1, lump, flip: t.2 });
            }
            for fr in &frames {
                for &l in &fr.lump {
                    if !self.sprite_lumps.contains_key(&l) {
                        let b = self.buf_for_lump(wad, l);
                        let p = wad.lump(l);
                        let sl = if p.len() >= 8 {
                            SpriteLump { buf: b, width: rd_i16(p, 0) as i32, leftoffset: rd_i16(p, 4) as i32, topoffset: rd_i16(p, 6) as i32 }
                        } else {
                            SpriteLump { buf: b, ..Default::default() }
                        };
                        self.sprite_lumps.insert(l, sl);
                    }
                }
            }
            self.sprites.push(frames);
        }
    }

    /// Bytes of a flat (flat number already translated). Missing bytes are 0.
    pub fn flat(&mut self, flatnum: i32) -> &[u8; 4096] {
        let lump = self.firstflat as i64 + flatnum as i64;
        let key = if lump < 0 || lump as usize >= self.numlumps { usize::MAX } else { lump as usize };
        let wad = &self.wad;
        self.flats.entry(key).or_insert_with(|| {
            let mut b = Box::new([0u8; 4096]);
            if key != usize::MAX && !wad.lumps[key].truncated {
                let v = wad.lump(key);
                let n = v.len().min(4096);
                b[..n].copy_from_slice(&v[..n]);
            }
            b
        })
    }

    /// Buffer and offset of a wall column (R_GetColumn): column taken modulo the texture width.
    #[inline]
    pub fn column(&self, tex: usize, col: i32) -> (usize, usize) {
        let t = &self.textures[tex];
        if t.cols.is_empty() {
            return (t.composite as usize, 0);
        }
        let c = (col & t.widthmask) as usize;
        let (b, o) = t.cols[c.min(t.cols.len() - 1)];
        (b as usize, o as usize)
    }
}
