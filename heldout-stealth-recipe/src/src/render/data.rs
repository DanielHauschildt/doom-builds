//! Picture data for the renderer (03 §4): wall texture columns with their original quirks,
//! sprite frames, flats, light tables, palettes and player color translations.
use crate::assets::Assets;
use crate::wad::{name_str, rd_i16, rd_i32, Wad};
use std::sync::Arc;

/// Zero bytes after every copied lump, so reads past the end give 0 (09 §7 "after the end of the file").
pub const PAD: usize = 1024;
/// Arena position of a run of zero bytes (used for "unrelated memory").
pub const ZERO_POS: usize = 16;

/// One wall texture, ready for drawing.
pub struct Tex {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    /// texture width (largest power of two not above the real width) minus 1
    pub widthmask: i32,
    /// arena position of the first pixel of each column
    pub cols: Vec<usize>,
    /// for walls with holes (09 §10): position at which reading strip heads stops; 0 = column never drawn
    pub mlimit: Vec<usize>,
}

#[derive(Clone)]
pub struct SpriteFrame { pub rotate: bool, pub lump: [usize; 8], pub flip: [bool; 8] }
#[derive(Clone, Default)]
pub struct SpriteDef { pub frames: Vec<SpriteFrame> }

#[derive(Clone)]
struct LumpRef { data: Arc<Vec<u8>>, off: usize, size: usize, ok: bool }

pub struct Data {
    pub arena: Vec<u8>,
    /// arena position of each lump copy, usize::MAX if not copied
    pub lump_pos: Vec<usize>,
    pub lump_size: Vec<usize>,
    pub textures: Vec<Tex>,
    pub sprites: Vec<SpriteDef>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    /// 3 tables of 256: player colors 1..3 (03 §4.7)
    pub translations: Vec<u8>,
    pub firstflat: usize,
    pub numflats: usize,
    pub skyflatnum: i32,
    lumps: Vec<LumpRef>,
    lump_names: Vec<[u8; 8]>,
}

impl Data {
    pub fn lump_data(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        if !l.ok { crate::fatal(&format!("lump {} extends past end of file", name_str(&self.lump_names[i]))); }
        &l.data[l.off..l.off + l.size]
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        let n = crate::wad::name8(name);
        (0..self.lump_names.len()).rev().find(|&i| self.lump_names[i] == n)
    }
    pub fn num_lumps(&self) -> usize { self.lumps.len() }

    fn copy_lump(&mut self, i: usize) -> usize {
        if self.lump_pos[i] != usize::MAX { return self.lump_pos[i]; }
        let pos = self.arena.len();
        let l = self.lumps[i].clone();
        if !l.ok { crate::fatal(&format!("lump {} extends past end of file", name_str(&self.lump_names[i]))); }
        self.arena.extend_from_slice(&l.data[l.off..l.off + l.size]);
        self.arena.extend(std::iter::repeat(0u8).take(PAD));
        self.lump_pos[i] = pos;
        self.lump_size[i] = l.size;
        pos
    }

    /// The 4096 bytes of a flat lump (zero-padded if shorter). `lump` may be any lump number.
    pub fn flat_bytes(&self, lump: usize) -> std::borrow::Cow<'_, [u8]> {
        let p = self.lump_pos[lump];
        if p != usize::MAX && self.lump_size[lump] >= 4096 {
            return std::borrow::Cow::Borrowed(&self.arena[p..p + 4096]);
        }
        let d = self.lump_data(lump);
        let mut v = vec![0u8; 4096];
        let n = d.len().min(4096);
        v[..n].copy_from_slice(&d[..n]);
        std::borrow::Cow::Owned(v)
    }

    pub fn new(wad: &Wad, assets: &Assets, modified: bool) -> Data {
        let lumps: Vec<LumpRef> = wad.lumps.iter().map(|l| LumpRef { data: l.data.clone(), off: l.offset, size: l.size, ok: l.ok }).collect();
        let lump_names: Vec<[u8; 8]> = wad.lumps.iter().map(|l| l.name).collect();
        let n = lumps.len();
        let mut d = Data {
            arena: vec![0u8; 2048], lump_pos: vec![usize::MAX; n], lump_size: vec![0; n], textures: Vec::new(), sprites: Vec::new(),
            colormaps: Vec::new(), playpal: Vec::new(), translations: Vec::new(), firstflat: assets.firstflat,
            numflats: assets.numflats(), skyflatnum: assets.skyflatnum, lumps, lump_names,
        };
        // light tables and palettes
        let cm = wad.lump("COLORMAP");
        d.colormaps = vec![0u8; 34 * 256];
        let k = cm.len().min(34 * 256);
        d.colormaps[..k].copy_from_slice(&cm[..k]);
        let pp = wad.lump("PLAYPAL");
        d.playpal = vec![0u8; 14 * 768];
        let k = pp.len().min(14 * 768);
        d.playpal[..k].copy_from_slice(&pp[..k]);
        // player translations
        d.translations = vec![0u8; 3 * 256];
        for i in 0..256usize {
            for t in 0..3usize {
                d.translations[t * 256 + i] = if (0x70..=0x7f).contains(&i) {
                    [0x60u8, 0x40, 0x20][t] + (i as u8 & 0xf)
                } else { i as u8 };
            }
        }
        // flats
        for l in assets.firstflat..assets.lastflat { d.copy_lump(l); }
        // textures
        for t in &assets.textures { let tex = d.build_texture(wad, assets, t); d.textures.push(tex); }
        // sprites
        d.init_sprites(wad, assets, modified);
        d
    }

    fn build_texture(&mut self, wad: &Wad, assets: &Assets, t: &crate::assets::TextureDef) -> Tex {
        let w = t.width.max(0) as usize;
        let height = t.height;
        let mut j = 1i32;
        while j * 2 <= t.width { j <<= 1; }
        // patch lumps
        let mut plumps = Vec::with_capacity(t.patches.len());
        for &(_, _, pi) in &t.patches {
            let lump = if pi >= 0 && (pi as usize) < assets.pnames.len() { wad.check8(&assets.pnames[pi as usize]) } else { None };
            let Some(lump) = lump else {
                crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&t.name)))
            };
            self.copy_lump(lump);
            plumps.push(lump);
        }
        // R_GenerateLookup
        #[derive(Clone, Copy)]
        enum Col { Unset, Patch(usize, u16), Comp(u16) }
        let mut col = vec![Col::Unset; w];
        let mut count = vec![0u8; w];
        for (pi, &(ox, _oy, _)) in t.patches.iter().enumerate() {
            let lump = plumps[pi];
            let pos = self.lump_pos[lump];
            let pw = self.rd16(pos, 0) as i32;
            let x1 = ox;
            let x2 = (x1 + pw).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                let xi = x as usize;
                count[xi] = count[xi].wrapping_add(1);
                let co = self.rd32(pos, 8 + 4 * (x - x1) as usize);
                col[xi] = Col::Patch(lump, (co.wrapping_add(3)) as u16);
                x += 1;
            }
        }
        let mut compsize: usize = 0;
        for x in 0..w {
            if count[x] == 0 {
                eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&t.name));
                break;
            }
            if count[x] > 1 {
                col[x] = Col::Comp(compsize as u16);
                if compsize as i64 > 0x10000 - height as i64 {
                    crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&t.name)));
                }
                compsize += height.max(0) as usize;
            }
        }
        // R_GenerateComposite
        let mut block = vec![0u8; compsize];
        for (pi, &(ox, oy, _)) in t.patches.iter().enumerate() {
            let lump = plumps[pi];
            let pos = self.lump_pos[lump];
            let size = self.lump_size[lump];
            let pw = self.rd16(pos, 0) as i32;
            let x1 = ox;
            let x2 = (x1 + pw).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                let xi = x as usize;
                if let Col::Comp(cofs) = col[xi] {
                    let mut p = self.rd32(pos, 8 + 4 * (x - x1) as usize) as i64 as usize;
                    let mut guard = 0;
                    loop {
                        if p >= size || guard > 1000 { break; }
                        guard += 1;
                        let td = self.arena[pos + p];
                        if td == 0xff { break; }
                        let len = if p + 1 < size { self.arena[pos + p + 1] as i32 } else { 0 };
                        let mut count = len;
                        let mut position = oy + td as i32;
                        if position < 0 { count += position; position = 0; }
                        if position + count > height { count = height - position; }
                        for k in 0..count.max(0) {
                            let s = p + 3 + k as usize;
                            let v = if s < size { self.arena[pos + s] } else { 0 };
                            block[cofs as usize + position as usize + k as usize] = v;
                        }
                        p += len as usize + 4;
                    }
                }
                x += 1;
            }
        }
        // composite block in the arena: columns, zeros to a multiple of 8, then the "zone" pattern (09 §7)
        let comp_start = self.arena.len();
        self.arena.extend_from_slice(&block);
        let nround = (compsize + 7) & !7;
        while self.arena.len() < comp_start + nround { self.arena.push(0); }
        let mut pat = [0u8; 24];
        pat[0..4].copy_from_slice(&((nround as u32) + 40).to_le_bytes());
        pat[16..20].copy_from_slice(&1u32.to_le_bytes());
        pat[20..24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
        self.arena.extend_from_slice(&pat);
        self.arena.extend(std::iter::repeat(0u8).take(PAD));
        let mut cols = Vec::with_capacity(w);
        let mut mlimit = Vec::with_capacity(w);
        for x in 0..w {
            match col[x] {
                Col::Unset | Col::Comp(0) => { cols.push(comp_start); mlimit.push(0); }
                Col::Comp(o) => { cols.push(comp_start + o as usize); mlimit.push(comp_start + compsize); }
                Col::Patch(lump, o) => {
                    let pos = self.lump_pos[lump];
                    let end = pos + self.lump_size[lump] + PAD;
                    let p = pos + o as usize;
                    if p + 128 > end { cols.push(ZERO_POS); mlimit.push(0); } else { cols.push(p); mlimit.push(end - 260); }
                }
            }
        }
        if w == 0 { cols.push(ZERO_POS); mlimit.push(0); }
        Tex { name: t.name, width: t.width, height, widthmask: j - 1, cols, mlimit }
    }

    #[inline]
    pub fn rd16(&self, pos: usize, o: usize) -> i16 { if pos + o + 2 > self.arena.len() { 0 } else { rd_i16(&self.arena, pos + o) } }
    #[inline]
    pub fn rd32(&self, pos: usize, o: usize) -> i32 { if pos + o + 4 > self.arena.len() { 0 } else { rd_i32(&self.arena, pos + o) } }

    fn init_sprites(&mut self, wad: &Wad, assets: &Assets, modified: bool) {
        let first = assets.firstspritelump;
        let last = assets.lastspritelump;
        for l in first..last { self.copy_lump(l); }
        for (si, sname) in crate::tables::SPRITE_NAMES.iter().enumerate() {
            let sb = sname.as_bytes();
            let mut tmp: Vec<(i32, [usize; 8], [bool; 8])> = vec![(-1, [usize::MAX; 8], [false; 8]); 29];
            let mut maxframe: i32 = -1;
            let mut install = |lump: usize, frame: i32, rot: i32, flipped: bool, lname: &[u8; 8]| {
                if !(0..29).contains(&frame) || !(0..=8).contains(&rot) {
                    crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", name_str(lname)));
                }
                if frame > maxframe { maxframe = frame; }
                let f = &mut tmp[frame as usize];
                let fc = (b'A' + frame as u8) as char;
                if rot == 0 {
                    if f.0 == 0 { crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", sname, fc)); }
                    if f.0 == 1 { crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, fc)); }
                    f.0 = 0;
                    for r in 0..8 { f.1[r] = lump; f.2[r] = flipped; }
                    return;
                }
                if f.0 == 0 { crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, fc)); }
                f.0 = 1;
                let r = (rot - 1) as usize;
                if f.1[r] != usize::MAX { crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sname, fc, (b'1' + r as u8) as char)); }
                f.1[r] = lump;
                f.2[r] = flipped;
            };
            let mut patched_lumps = Vec::new();
            for l in first..last {
                let n = self.lump_names[l];
                if &n[0..4] != sb { continue; }
                let frame = n[4] as i32 - b'A' as i32;
                let rot = n[5] as i32 - b'0' as i32;
                let patched = if modified { wad.check8(&n).unwrap_or(l) } else { l };
                if patched != l { patched_lumps.push(patched); }
                install(patched, frame, rot, false, &n);
                if n[6] != 0 {
                    let frame = n[6] as i32 - b'A' as i32;
                    let rot = n[7] as i32 - b'0' as i32;
                    install(l, frame, rot, true, &n);
                }
            }
            for p in patched_lumps { self.copy_lump(p); }
            let mut def = SpriteDef::default();
            if maxframe >= 0 {
                for f in 0..=maxframe as usize {
                    let fc = (b'A' + f as u8) as char;
                    match tmp[f].0 {
                        -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", sname, fc)),
                        0 => {}
                        _ => {
                            if tmp[f].1.iter().any(|&l| l == usize::MAX) {
                                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", sname, fc));
                            }
                        }
                    }
                    def.frames.push(SpriteFrame { rotate: tmp[f].0 == 1, lump: tmp[f].1, flip: tmp[f].2 });
                }
            }
            let _ = si;
            self.sprites.push(def);
        }
    }

    /// Width, left offset, top offset of a picture lump copied into the arena.
    #[inline]
    pub fn patch_dims(&self, lump: usize) -> (i32, i32, i32) {
        let p = self.lump_pos[lump];
        if p == usize::MAX { return (0, 0, 0); }
        (self.rd16(p, 0) as i32, self.rd16(p, 4) as i32, self.rd16(p, 6) as i32)
    }
}
