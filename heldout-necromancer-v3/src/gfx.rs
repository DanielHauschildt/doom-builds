//! Graphics data (textures, flats, sprites, colormaps), the five screens and the 2D patch layer
//! (spec 03 §5, 09 §2-4).
use crate::game::Game;
use crate::tables::*;
use crate::wad::*;
use std::collections::HashMap;

pub struct TexPatch { pub ox: i32, pub oy: i32, pub lump: usize }
pub struct Texture { pub name: [u8; 8], pub width: i32, pub height: i32, pub patches: Vec<TexPatch>, pub mask: i32, pub cols: Vec<(u32, u32)> }
#[derive(Clone, Copy)]
pub struct SprFrame { pub rotate: i32, pub lump: [i32; 8], pub flip: [bool; 8] }
/// A sprite patch: padded lump bytes plus header fields (16.16).
pub struct SprPatch { pub data: Vec<u8>, pub width: i32, pub left: i32, pub top: i32 }

/// Extra zero bytes after every column buffer, so that `pos + 127` is always readable.
const PAD: usize = 256;

pub struct Gfx {
    pub textures: Vec<Texture>, pub textranslation: Vec<i32>,
    texnames: HashMap<[u8; 8], i32>,
    pub bufs: Vec<Vec<u8>>, lumpbuf: HashMap<usize, u32>,
    pub firstflat: usize, pub numflats: usize, pub flattranslation: Vec<i32>, pub skyflatnum: i32,
    pub firstsprite: usize, pub lastsprite: usize, pub sprites: Vec<Vec<SprFrame>>, pub sprpatch: Vec<Option<SprPatch>>,
    pub colormaps: Vec<u8>, pub playpal: Vec<u8>, pub trans: [[u8; 256]; 3],
    pub screens: [Vec<u8>; 5], pub palette: i32, pub usegamma: usize,
    pub fontw: [i32; 63], pub fontlump: [usize; 63], pub fonth: i32,
}

impl Gfx {
    pub fn new(wad: &Wad) -> Gfx {
        let pn = wad.lump("PNAMES");
        let names: Vec<Option<usize>> = (0..rd_i32(pn, 0) as usize).map(|i| wad.check_num8(&pn[4 + i * 8..12 + i * 8])).collect();
        let mut textures: Vec<Texture> = vec![];
        for t in ["TEXTURE1", "TEXTURE2"] {
            let Some(n) = wad.check_num(t) else {
                if t == "TEXTURE1" { panic!("W_GetNumForName: TEXTURE1 not found!"); }
                continue;
            };
            let d = wad.data(n);
            for i in 0..rd_i32(d, 0) as usize {
                let o = rd_i32(d, 4 + i * 4) as usize;
                if o > d.len() { panic!("R_InitTextures: bad texture directory"); }
                let width = rd_i16(d, o + 12);
                let name = name8(&d[o..o + 8]);
                let patches = (0..rd_i16(d, o + 20) as usize)
                    .map(|p| {
                        let q = o + 22 + p * 10;
                        let lump = names[rd_i16(d, q + 4) as usize]
                            .unwrap_or_else(|| panic!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                        TexPatch { ox: rd_i16(d, q), oy: rd_i16(d, q + 2), lump }
                    })
                    .collect();
                let mut j = 1;
                while j * 2 <= width { j <<= 1; }
                textures.push(Texture { name, width, height: rd_i16(d, o + 14), patches, mask: j - 1, cols: vec![] });
            }
        }
        let mut texnames = HashMap::new();
        for (i, t) in textures.iter().enumerate() {
            let mut k = t.name;
            k.make_ascii_uppercase();
            texnames.entry(k).or_insert(i as i32);
        }
        let firstflat = wad.get_num("F_START") + 1;
        let numflats = wad.get_num("F_END") - firstflat;
        let firstsprite = wad.get_num("S_START") + 1;
        let lastsprite = wad.get_num("S_END") - 1;
        let mut trans = [[0u8; 256]; 3];
        for i in 0..256 {
            for (t, base) in [0x60u8, 0x40, 0x20].iter().enumerate() {
                trans[t][i] = if (0x70..0x80).contains(&i) { base + (i as u8 & 15) } else { i as u8 };
            }
        }
        let mut fontw = [0; 63];
        let mut fontlump = [0; 63];
        for i in 0..63 {
            fontlump[i] = wad.get_num(&format!("STCFN{:03}", i + 33));
            fontw[i] = rd_i16(wad.data(fontlump[i]), 0);
        }
        Gfx {
            textranslation: (0..=textures.len() as i32).collect(),
            textures, texnames, bufs: vec![], lumpbuf: HashMap::new(),
            firstflat, numflats, flattranslation: (0..=numflats as i32).collect(), skyflatnum: wad.get_num("F_SKY1") as i32 - firstflat as i32,
            firstsprite, lastsprite, sprites: init_sprites(wad, firstsprite, lastsprite),
            sprpatch: (firstsprite..=lastsprite).map(|_| None).collect(),
            colormaps: wad.lump("COLORMAP").to_vec(), playpal: wad.lump("PLAYPAL").to_vec(), trans,
            screens: [vec![0; 64000], vec![0; 64000], vec![0; 64000], vec![0; 64000], vec![0; 320 * 32]],
            palette: 0, usegamma: 0, fontw, fontlump, fonth: rd_i16(wad.data(fontlump[0]), 2),
        }
    }
    pub fn check_tex_num(&self, name: &[u8]) -> Option<i32> {
        if name[0] == b'-' { return Some(0); }
        let mut k = name8(name);
        k.make_ascii_uppercase();
        self.texnames.get(&k).copied()
    }
    pub fn tex_num(&self, name: &[u8]) -> i32 {
        self.check_tex_num(name).unwrap_or_else(|| panic!("R_TextureNumForName: {} not found", name_str(name)))
    }
    pub fn flat_num(&self, wad: &Wad, name: &[u8]) -> i32 {
        match wad.check_num8(name) {
            Some(n) => n as i32 - self.firstflat as i32,
            None => panic!("R_FlatNumForName: {} not found", name_str(name)),
        }
    }

    /// R_GenerateLookup + R_GenerateComposite, on first use.
    pub fn ensure_tex(&mut self, wad: &Wad, t: usize) {
        if !self.textures[t].cols.is_empty() { return; }
        let (w, h) = (self.textures[t].width, self.textures[t].height);
        let n = w as usize;
        let mut count = vec![0; n];
        let mut lump = vec![0usize; n];
        let mut cols = vec![(0u32, 0u32); n];
        let clip = |p: &TexPatch, d: &[u8]| (p.ox.max(0), (p.ox + rd_i16(d, 0)).min(w));
        for p in &self.textures[t].patches {
            let d = wad.data(p.lump);
            let (a, b) = clip(p, d);
            for x in a..b {
                let i = x as usize;
                count[i] += 1;
                lump[i] = p.lump;
                cols[i].1 = rd_i32(d, 8 + 4 * (x - p.ox) as usize) as u32 + 3;
            }
        }
        let mut size = 0;
        let mut comp = vec![false; n];
        for x in 0..n {
            if count[x] == 0 { break; }
            if count[x] > 1 {
                comp[x] = true;
                cols[x].1 = size as u32;
                size += h as usize;
            }
        }
        if size > 0 {
            // 3 bytes in front so that "column - 3" of the first column ends at once (Medusa).
            let mut b = vec![0u8; 3 + size];
            b[0] = 0xff;
            for p in &self.textures[t].patches {
                let d = wad.data(p.lump);
                let (x1, x2) = clip(p, d);
                for x in x1..x2 {
                    if !comp[x as usize] { continue; }
                    let base = 3 + cols[x as usize].1 as usize;
                    let mut q = rd_i32(d, 8 + 4 * (x - p.ox) as usize) as usize;
                    while d[q] != 0xff {
                        let len = d[q + 1] as i32;
                        let (mut cnt, mut pos) = (len, p.oy + d[q] as i32);
                        if pos < 0 { cnt += pos; pos = 0; }
                        if pos + cnt > h { cnt = h - pos; }
                        if cnt > 0 {
                            let at = base + pos as usize;
                            b[at..at + cnt as usize].copy_from_slice(&d[q + 3..q + 3 + cnt as usize]);
                        }
                        q += len as usize + 4;
                    }
                }
            }
            // Model of the zone memory behind the block (spec 09 §3.1).
            let al = (size + 7) & !7;
            b.resize(3 + al + PAD, 0);
            let hd = 3 + al;
            b[hd..hd + 4].copy_from_slice(&(al as i32 + 40).to_le_bytes());
            b[hd + 16..hd + 20].copy_from_slice(&1i32.to_le_bytes());
            b[hd + 20..hd + 24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
            let bi = self.bufs.len() as u32;
            self.bufs.push(b);
            for x in 0..n { if comp[x] { cols[x] = (bi, cols[x].1 + 3); } }
        }
        for x in 0..n {
            if comp[x] { continue; }
            let l = lump[x];
            cols[x].0 = match self.lumpbuf.get(&l) {
                Some(&b) => b,
                None => {
                    let mut b = wad.data(l).to_vec();
                    b.resize(b.len() + PAD, 0);
                    self.bufs.push(b);
                    self.lumpbuf.insert(l, self.bufs.len() as u32 - 1);
                    self.bufs.len() as u32 - 1
                }
            };
        }
        self.textures[t].cols = cols;
    }
    /// R_GetColumn: (buffer, position).
    #[inline]
    pub fn get_column(&self, tex: usize, col: i32) -> (u32, u32) {
        let t = &self.textures[tex];
        t.cols[(col & t.mask) as usize]
    }
    pub fn ensure_sprite(&mut self, wad: &Wad, l: usize) {
        if self.sprpatch[l].is_none() {
            let mut data = wad.data(self.firstsprite + l).to_vec();
            let (width, left, top) = (rd_i16(&data, 0) << 16, rd_i16(&data, 4) << 16, rd_i16(&data, 6) << 16);
            data.resize(data.len() + PAD, 0);
            self.sprpatch[l] = Some(SprPatch { data, width, left, top });
        }
    }

    pub fn draw_patch_lump(&mut self, d: &[u8], x: i32, y: i32, scrn: usize, flipped: bool) {
        let (w, h) = (rd_i16(d, 0), rd_i16(d, 2));
        let x = x - rd_i16(d, 4);
        let y = y - rd_i16(d, 6);
        let rows = if scrn == 4 { 32 } else { 200 };
        if x < 0 || x + w > 320 || y < 0 || y + h > rows { return; }
        let s = &mut self.screens[scrn];
        for col in 0..w {
            let c = if flipped { w - 1 - col } else { col };
            let mut p = rd_i32(d, 8 + 4 * c as usize) as usize;
            while d[p] != 0xff {
                let len = d[p + 1] as usize;
                let mut o = (y + d[p] as i32) as usize * 320 + (x + col) as usize;
                for k in 0..len {
                    if o < s.len() { s[o] = d[p + 3 + k]; }
                    o += 320;
                }
                p += len + 4;
            }
        }
    }
    /// Active palette as displayed: gamma, then the 6-bit DAC.
    pub fn rgb_palette(&self) -> [u8; 768] {
        let mut out = [0; 768];
        let o = self.palette as usize * 768;
        for i in 0..768 { out[i] = GAMMATABLE[self.usegamma][self.playpal[o + i] as usize] & 0xfc; }
        out
    }
}

fn init_sprites(wad: &Wad, first: usize, last: usize) -> Vec<Vec<SprFrame>> {
    SPRNAMES
        .iter()
        .map(|name| {
            let mut tmp = [SprFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe = -1i32;
            let mut install = |lump: usize, frame: i32, rot: i32, flip: bool| {
                if !(0..29).contains(&frame) || !(0..=8).contains(&rot) { panic!("R_InstallSpriteLump: Bad frame characters in lump {}", lump); }
                maxframe = maxframe.max(frame);
                let f = &mut tmp[frame as usize];
                let l = (lump - first) as i32;
                if rot == 0 {
                    if f.rotate != -1 { panic!("R_InitSprites: Sprite {} frame {} has a conflicting rot=0 lump", name, frame); }
                    *f = SprFrame { rotate: 0, lump: [l; 8], flip: [flip; 8] };
                    return;
                }
                let r = rot as usize - 1;
                if f.rotate == 0 || f.lump[r] != -1 { panic!("R_InitSprites: Sprite {} frame {} has conflicting rotations", name, frame); }
                f.rotate = 1;
                f.lump[r] = l;
                f.flip[r] = flip;
            };
            for l in first..=last {
                let n = &wad.lumps[l].name;
                if &n[0..4] != name.as_bytes() { continue; }
                install(l, n[4] as i32 - 'A' as i32, n[5] as i32 - '0' as i32, false);
                if n[6] != 0 { install(l, n[6] as i32 - 'A' as i32, n[7] as i32 - '0' as i32, true); }
            }
            for f in 0..=maxframe {
                let t = &tmp[f as usize];
                if t.rotate == -1 { panic!("R_InitSprites: No patches found for {} frame {}", name, (b'A' + f as u8) as char); }
                if t.rotate == 1 && t.lump.contains(&-1) { panic!("R_InitSprites: Sprite {} frame {} is missing rotations", name, f); }
            }
            tmp[..(maxframe + 1) as usize].to_vec()
        })
        .collect()
}

impl Game {
    /// V_DrawPatch by lump name.
    pub fn patch(&mut self, x: i32, y: i32, scrn: usize, name: &str) {
        let n = self.wad.get_num(name);
        self.gfx.draw_patch_lump(self.wad.data(n), x, y, scrn, false);
    }
    /// (width, height) of a patch lump.
    pub fn patch_size(&self, name: &str) -> (i32, i32) {
        let d = self.wad.lump(name);
        (rd_i16(d, 0), rd_i16(d, 2))
    }
    pub fn draw_char(&mut self, x: i32, y: i32, c: usize) {
        let n = self.gfx.fontlump[c];
        self.gfx.draw_patch_lump(self.wad.data(n), x, y, 0, false);
    }
    /// Font slot of a character, None for characters outside the font.
    pub fn font_index(c: u8) -> Option<usize> {
        let c = c.to_ascii_uppercase();
        if (b'!'..=b'_').contains(&c) { Some((c - b'!') as usize) } else { None }
    }
}
