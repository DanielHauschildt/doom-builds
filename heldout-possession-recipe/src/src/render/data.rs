//! Graphics prepared at start: texture columns (chapter 03 §4.2, chapter 09 §7), sprites (chapter 03 §4.5),
//! light tables and player colors (chapter 03 §4.6, §4.7).
use crate::gfx::TextureNames;
use crate::wad::{name_str, rd16, rd32, Wad};
use std::collections::HashMap;

/// Zero bytes added after each memory buffer so that reads past the end give 0.
const PAD: usize = 1024;

/// A column of a texture: index of a buffer and byte position of the first pixel.
#[derive(Clone, Copy, Default)]
pub struct ColRef { pub buf: u32, pub ofs: u32 }

#[allow(dead_code)]
pub struct Texture {
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub cols: Vec<ColRef>,
    /// buffer holding the put-together columns
    pub composite_buf: u32,
    /// bytes of put-together columns (their end)
    pub composite_size: u32,
}

pub struct SpriteFrame { pub rotate: bool, pub lump: [usize; 8], pub flip: [bool; 8] }
pub struct SpriteDef { pub frames: Vec<SpriteFrame> }

/// Header of a sprite lump, fixed point.
#[derive(Clone, Copy, Default)]
pub struct SpriteInfo { pub width: i32, pub offset: i32, pub topoffset: i32, pub pwidth: i32 }

pub struct RenderData {
    /// memory buffers: patch lumps and composite blocks, each followed by zero padding
    pub bufs: Vec<Vec<u8>>,
    /// real length of each buffer before the padding
    pub buf_len: Vec<usize>,
    pub textures: Vec<Texture>,
    pub sprites: Vec<SpriteDef>,
    pub sprite_info: HashMap<usize, SpriteInfo>,
    /// 34 light tables of 256 bytes
    pub colormaps: Vec<u8>,
    /// 3 translation tables of 256 bytes, for color values 1..3
    pub translations: Vec<u8>,
    /// flat lumps of the flat range, 4096 bytes each
    pub flats: Vec<Vec<u8>>,
    pub firstflat: usize,
}

fn padded(d: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(d.len() + PAD);
    v.extend_from_slice(d);
    v.resize(d.len() + PAD, 0);
    v
}

impl RenderData {
    pub fn new(wad: &Wad, tex: &TextureNames, modified: bool) -> RenderData {
        let mut rd = RenderData {
            bufs: Vec::new(), buf_len: Vec::new(), textures: Vec::new(), sprites: Vec::new(), sprite_info: HashMap::new(),
            colormaps: Vec::new(), translations: Vec::new(), flats: Vec::new(), firstflat: tex.firstflat,
        };
        // light tables
        let cm = wad.lump("COLORMAP");
        let mut cmv = cm.to_vec();
        cmv.resize(34 * 256, 0);
        rd.colormaps = cmv;
        // player colors
        for base in [0x60u8, 0x40, 0x20] {
            for i in 0..256usize {
                rd.translations.push(if (0x70..=0x7f).contains(&i) { base + (i as u8 & 15) } else { i as u8 });
            }
        }
        // flats
        for l in tex.firstflat..=tex.lastflat.max(tex.firstflat) {
            if l >= wad.lumps.len() { break; }
            let mut v = wad.data(l).to_vec();
            v.resize(4096, 0);
            rd.flats.push(v);
        }
        rd.init_textures(wad, tex);
        rd.init_sprites(wad, tex, modified);
        rd
    }

    fn add_buf(&mut self, d: &[u8]) -> u32 {
        self.bufs.push(padded(d));
        self.buf_len.push(d.len());
        (self.bufs.len() - 1) as u32
    }

    fn init_textures(&mut self, wad: &Wad, tex: &TextureNames) {
        let mut patch_buf: HashMap<usize, u32> = HashMap::new();
        for t in &tex.textures {
            // patch lumps of this texture
            let mut lumps = Vec::new();
            for p in &t.patches {
                let lump = match tex.patch_lumps.get(p.patch as usize).copied().flatten() {
                    Some(l) if p.patch >= 0 => l,
                    _ => crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&t.name))),
                };
                if !patch_buf.contains_key(&lump) {
                    let b = self.add_buf(wad.data(lump));
                    patch_buf.insert(lump, b);
                }
                lumps.push(lump);
            }
            let w = t.width.max(0) as usize;
            // lookup (R_GenerateLookup)
            let mut count = vec![0u8; w];
            let mut colbuf: Vec<Option<u32>> = vec![None; w]; // None = put together
            let mut colofs = vec![0u16; w];
            let mut set = vec![false; w];
            for (pi, p) in t.patches.iter().enumerate() {
                let b = patch_buf[&lumps[pi]];
                let d = &self.bufs[b as usize];
                let pw = rd16(d, 0) as i32;
                let x1 = p.originx;
                let x2 = (x1 + pw).min(t.width);
                let mut x = x1.max(0);
                while x < x2 {
                    let xi = x as usize;
                    count[xi] = count[xi].wrapping_add(1);
                    colbuf[xi] = Some(b);
                    set[xi] = true;
                    let co = rd32(d, 8 + 4 * (x - x1) as usize);
                    colofs[xi] = (co.wrapping_add(3)) as u16;
                    x += 1;
                }
            }
            let mut size: usize = 0;
            let mut composite = vec![false; w];
            let mut empty = vec![false; w];
            for x in 0..w {
                if count[x] == 0 {
                    eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&t.name));
                    // this column and those not set at all use the first put-together column
                    for xx in x..w { if !set[xx] || xx == x { empty[xx] = true; } }
                    break;
                }
                if count[x] > 1 {
                    composite[x] = true;
                    colofs[x] = size as u16;
                    if size > 0x10000 - t.height as usize {
                        crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&t.name)));
                    }
                    size += t.height.max(0) as usize;
                }
            }
            // composite block (R_GenerateComposite) with the memory after it (chapter 09 §7)
            let n = (size + 7) & !7;
            let mut block = vec![0u8; n + 24];
            let put32 = |blk: &mut Vec<u8>, o: usize, v: u32| blk[o..o + 4].copy_from_slice(&v.to_le_bytes());
            put32(&mut block, n, (n + 40) as u32);
            put32(&mut block, n + 16, 1);
            put32(&mut block, n + 20, 0x1D4A11);
            for (pi, p) in t.patches.iter().enumerate() {
                let b = patch_buf[&lumps[pi]];
                let d = &self.bufs[b as usize];
                let pw = rd16(d, 0) as i32;
                let x1 = p.originx;
                let x2 = (x1 + pw).min(t.width);
                let mut x = x1.max(0);
                while x < x2 {
                    let xi = x as usize;
                    if composite[xi] {
                        let mut po = rd32(d, 8 + 4 * (x - x1) as usize) as usize;
                        let base = colofs[xi] as usize;
                        loop {
                            let top = d.get(po).copied().unwrap_or(0xff);
                            if top == 0xff { break; }
                            let len = d.get(po + 1).copied().unwrap_or(0) as i32;
                            let mut count = len;
                            let mut position = p.originy + top as i32;
                            if position < 0 { count += position; position = 0; }
                            if position + count > t.height { count = t.height - position; }
                            if count > 0 {
                                for i in 0..count as usize {
                                    let v = d.get(po + 3 + i).copied().unwrap_or(0);
                                    block[base + position as usize + i] = v;
                                }
                            }
                            po += len as usize + 4;
                            if po >= d.len() { break; }
                        }
                    }
                    x += 1;
                }
            }
            let cbuf = self.add_buf(&block);
            let mut cols = Vec::with_capacity(w);
            for x in 0..w {
                if empty[x] || composite[x] {
                    cols.push(ColRef { buf: cbuf, ofs: if empty[x] { 0 } else { colofs[x] as u32 } });
                } else {
                    cols.push(ColRef { buf: colbuf[x].unwrap_or(cbuf), ofs: colofs[x] as u32 });
                }
            }
            if cols.is_empty() { cols.push(ColRef { buf: cbuf, ofs: 0 }); }
            let mut j = 1;
            while j * 2 <= t.width { j <<= 1; }
            self.textures.push(Texture { width: t.width, height: t.height, widthmask: j - 1, cols, composite_buf: cbuf, composite_size: size as u32 });
        }
    }

    /// 128 bytes of a texture column for walls and sky.
    #[inline]
    pub fn column(&self, tex: usize, col: i32) -> &[u8] {
        let t = &self.textures[tex];
        let c = t.cols[((col & t.widthmask) as usize).min(t.cols.len() - 1)];
        let b = &self.bufs[c.buf as usize];
        let o = c.ofs as usize;
        if o + 128 <= b.len() { &b[o..o + 128] } else { &ZERO128 }
    }

    /// Column of a texture for walls with holes: buffer, first pixel position, and whether it is put together.
    pub fn masked_column(&self, tex: usize, col: i32) -> (u32, usize, bool) {
        let t = &self.textures[tex];
        let c = t.cols[((col & t.widthmask) as usize).min(t.cols.len() - 1)];
        (c.buf, c.ofs as usize, c.buf == t.composite_buf)
    }

    fn init_sprites(&mut self, wad: &Wad, tex: &TextureNames, modified: bool) {
        let first = tex.firstspritelump;
        let last = tex.lastspritelump;
        for name in crate::data::tables::SPRITE_NAMES.iter() {
            let nb = name.as_bytes();
            let mut tmp: Vec<(i32, [Option<usize>; 8], [bool; 8])> = (0..29).map(|_| (-1, [None; 8], [false; 8])).collect();
            let mut maxframe: i32 = -1;
            let install = |lump: usize, frame: i32, rot: i32, flipped: bool, tmp: &mut Vec<(i32, [Option<usize>; 8], [bool; 8])>, maxframe: &mut i32| {
                if frame as u32 >= 29 || rot as u32 > 8 {
                    crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
                }
                if frame > *maxframe { *maxframe = frame; }
                let fc = (b'A' + frame as u8) as char;
                let f = &mut tmp[frame as usize];
                if rot == 0 {
                    if f.0 == 0 { crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, fc)); }
                    if f.0 == 1 { crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc)); }
                    f.0 = 0;
                    for r in 0..8 { f.1[r] = Some(lump); f.2[r] = flipped; }
                    return;
                }
                if f.0 == 0 { crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc)); }
                f.0 = 1;
                let r = (rot - 1) as usize;
                if f.1[r].is_some() {
                    crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, fc, (b'1' + r as u8) as char));
                }
                f.1[r] = Some(lump);
                f.2[r] = flipped;
            };
            if last >= first {
                for l in first..=last {
                    let ln = &wad.lumps[l].name;
                    if !ln[..4].eq_ignore_ascii_case(nb) { continue; }
                    let frame = ln[4] as i32 - b'A' as i32;
                    let rot = ln[5] as i32 - b'0' as i32;
                    let patched = if modified { wad.check_bytes(ln).unwrap_or(l) } else { l };
                    install(patched, frame, rot, false, &mut tmp, &mut maxframe);
                    if ln[6] != 0 {
                        let frame = ln[6] as i32 - b'A' as i32;
                        let rot = ln[7] as i32 - b'0' as i32;
                        install(l, frame, rot, true, &mut tmp, &mut maxframe);
                    }
                }
            }
            let mut frames = Vec::new();
            for f in 0..(maxframe + 1) as usize {
                let fc = (b'A' + f as u8) as char;
                let e = &tmp[f];
                match e.0 {
                    -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", name, fc)),
                    0 => {}
                    _ => {
                        if e.1.iter().any(|x| x.is_none()) {
                            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", name, fc));
                        }
                    }
                }
                let mut lump = [0usize; 8];
                for r in 0..8 { lump[r] = e.1[r].unwrap(); }
                frames.push(SpriteFrame { rotate: e.0 == 1, lump, flip: e.2 });
            }
            for fr in &frames {
                for &l in &fr.lump {
                    if !self.sprite_info.contains_key(&l) {
                        let d = wad.data(l);
                        let h = |o: usize| if d.len() >= o + 2 { rd16(d, o) as i32 } else { 0 };
                        self.sprite_info.insert(l, SpriteInfo { width: h(0) << 16, offset: h(4) << 16, topoffset: h(6) << 16, pwidth: h(0) });
                    }
                }
            }
            self.sprites.push(SpriteDef { frames });
        }
    }
}

static ZERO128: [u8; 128] = [0; 128];
