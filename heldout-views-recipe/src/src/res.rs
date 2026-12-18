//! Pictures, textures, flats, sprites and colors from the game file (chapter 03 §4).
use crate::wad::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub lump: Option<usize>,
}

#[derive(Clone)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
    pub widthmask: i32,
    /// for each column: (source buffer, offset of pixel 0)
    pub cols: Vec<(Arc<Vec<u8>>, usize)>,
    /// true if the column is put together (composite)
    pub composite: Vec<bool>,
    /// size of the composite data (put-together columns), before padding
    pub composite_size: usize,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8], // sprite lump index (into spritelumps list), -1 none
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

/// A picture lump (patch format), with padded data
#[derive(Clone)]
pub struct Patch {
    pub data: Arc<Vec<u8>>,
    pub len: usize,
}

impl Patch {
    pub fn width(&self) -> i32 {
        rd16(&self.data, 0) as i32
    }
    pub fn height(&self) -> i32 {
        rd16(&self.data, 2) as i32
    }
    pub fn leftoffset(&self) -> i32 {
        rd16(&self.data, 4) as i32
    }
    pub fn topoffset(&self) -> i32 {
        rd16(&self.data, 6) as i32
    }
    pub fn colofs(&self, c: i32) -> usize {
        let o = 8 + c as usize * 4;
        if o + 4 > self.data.len() {
            return 0;
        }
        rd32(&self.data, o) as u32 as usize
    }
}

pub struct Resources {
    pub wad: Arc<Wad>,
    pub textures: Vec<Texture>,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub numspritelumps: usize,
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,
    pub sprites: Vec<SpriteDef>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    pub skyflatnum: i32,
    /// lump index for sprite lump number (after PWAD replacement rule)
    pub spritelump_for: Vec<usize>,
}

pub fn fatal(s: &str) -> ! {
    crate::fatal(s)
}

impl Resources {
    pub fn new(wad: Arc<Wad>, files_added: bool) -> Resources {
        let mut r = Resources {
            wad: wad.clone(),
            textures: vec![],
            firstflat: 0,
            lastflat: 0,
            numflats: 0,
            firstspritelump: 0,
            numspritelumps: 0,
            spritewidth: vec![],
            spriteoffset: vec![],
            spritetopoffset: vec![],
            sprites: vec![],
            colormaps: vec![],
            playpal: vec![],
            skyflatnum: 0,
            spritelump_for: vec![],
        };
        r.init_textures();
        r.init_flats();
        r.init_sprite_lumps();
        r.init_sprites(files_added);
        r.colormaps = wad.by_name("COLORMAP").to_vec();
        if r.colormaps.len() < 34 * 256 {
            r.colormaps.resize(34 * 256, 0);
        }
        r.playpal = wad.by_name("PLAYPAL").to_vec();
        r.skyflatnum = r.flat_num("F_SKY1");
        r
    }

    fn init_textures(&mut self) {
        let wad = self.wad.clone();
        let pnames = wad.by_name("PNAMES");
        let nummappatches = rd32(pnames, 0).max(0) as usize;
        let mut patchlookup: Vec<Option<usize>> = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            let n = name_from_bytes(&pnames[4 + i * 8..4 + i * 8 + 8]);
            patchlookup.push(wad.check_num8(&n));
        }
        let mut lumps = vec![wad.by_name("TEXTURE1").to_vec()];
        if let Some(i) = wad.check_num("TEXTURE2") {
            lumps.push(wad.lump(i).to_vec());
        }
        for tl in &lumps {
            let num = rd32(tl, 0).max(0) as usize;
            for i in 0..num {
                let off = rd32(tl, 4 + i * 4);
                if off < 0 || off as usize > tl.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let off = off as usize;
                let name = name_from_bytes(&tl[off..off + 8]);
                let width = rd16(tl, off + 12) as i32;
                let height = rd16(tl, off + 14) as i32;
                let pc = rd16(tl, off + 20).max(0) as usize;
                let mut patches = vec![];
                for p in 0..pc {
                    let po = off + 22 + p * 10;
                    let ox = rd16(tl, po) as i32;
                    let oy = rd16(tl, po + 2) as i32;
                    let pn = rd16(tl, po + 4) as i32;
                    let lump = if pn >= 0 && (pn as usize) < patchlookup.len() { patchlookup[pn as usize] } else { None };
                    if lump.is_none() {
                        fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push(TexPatch { originx: ox, originy: oy, lump });
                }
                let mut j = 1;
                while j * 2 <= width {
                    j <<= 1;
                }
                self.textures.push(Texture {
                    name,
                    width,
                    height,
                    patches,
                    widthmask: j - 1,
                    cols: vec![],
                    composite: vec![],
                    composite_size: 0,
                });
            }
        }
        for t in 0..self.textures.len() {
            self.generate_lookup(t);
        }
    }

    fn generate_lookup(&mut self, t: usize) {
        let wad = self.wad.clone();
        let tex = &self.textures[t];
        let w = tex.width.max(0) as usize;
        let mut patchcount = vec![0u8; w];
        let mut collump: Vec<i64> = vec![0; w];
        let mut colofs: Vec<usize> = vec![0; w];
        for p in &tex.patches {
            let lump = p.lump.unwrap();
            let pd = wad.lump_padded(lump);
            let pw = rd16(pd, 0) as i32;
            let x1 = p.originx;
            let x2 = x1 + pw;
            let x = x1.max(0);
            let x2 = x2.min(tex.width);
            for xx in x..x2 {
                patchcount[xx as usize] = patchcount[xx as usize].wrapping_add(1);
                collump[xx as usize] = lump as i64;
                let co = rd32(pd, 8 + (xx - x1) as usize * 4) as u32;
                colofs[xx as usize] = ((co.wrapping_add(3)) & 0xffff) as usize;
            }
        }
        let mut compsize: usize = 0;
        let mut composite = vec![false; w];
        for x in 0..w {
            if patchcount[x] == 0 {
                eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&tex.name));
                break;
            }
            if patchcount[x] > 1 {
                collump[x] = -1;
                composite[x] = true;
                colofs[x] = compsize & 0xffff;
                if compsize as i64 > 0x10000 - tex.height as i64 {
                    fatal(&format!("R_GenerateLookup: texture {} is >64k", t));
                }
                compsize += tex.height.max(0) as usize;
            }
        }
        // build composite buffer
        let n8 = (compsize + 7) & !7;
        let mut buf = vec![0u8; n8 + 24 + 2048];
        let put32 = |b: &mut Vec<u8>, o: usize, v: u32| b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        put32(&mut buf, n8, (n8 + 40) as u32);
        put32(&mut buf, n8 + 16, 1);
        put32(&mut buf, n8 + 20, 0x1D4A11);
        for p in &tex.patches {
            let lump = p.lump.unwrap();
            let pd = wad.lump_padded(lump);
            let pw = rd16(pd, 0) as i32;
            let x1 = p.originx;
            let x = x1.max(0);
            let x2 = (x1 + pw).min(tex.width);
            for xx in x..x2 {
                if collump[xx as usize] >= 0 {
                    continue;
                }
                let co = rd32(pd, 8 + (xx - x1) as usize * 4) as u32 as usize;
                // draw column in cache
                let mut pp = co;
                let cacheheight = tex.height;
                let base = colofs[xx as usize];
                loop {
                    if pp + 1 >= pd.len() {
                        break;
                    }
                    let topdelta = pd[pp];
                    if topdelta == 0xff {
                        break;
                    }
                    let length = pd[pp + 1] as i32;
                    let source = pp + 3;
                    let mut count = length;
                    let mut position = p.originy + topdelta as i32;
                    if position < 0 {
                        count += position;
                        position = 0;
                    }
                    if position + count > cacheheight {
                        count = cacheheight - position;
                    }
                    if count > 0 {
                        for k in 0..count as usize {
                            let s = source + k;
                            let v = if s < pd.len() { pd[s] } else { 0 };
                            buf[base + position as usize + k] = v;
                        }
                    }
                    pp = pp + length as usize + 4;
                }
            }
        }
        let comp = Arc::new(buf);
        let mut cols = Vec::with_capacity(w);
        for x in 0..w {
            if collump[x] >= 0 && patchcount[x] > 0 {
                cols.push((wad.lump_padded(collump[x] as usize).clone(), colofs[x]));
            } else if collump[x] < 0 {
                cols.push((comp.clone(), colofs[x]));
            } else {
                // no patch at all (undefined): first put-together column
                cols.push((comp.clone(), 0));
            }
        }
        let tex = &mut self.textures[t];
        tex.cols = cols;
        tex.composite = composite;
        tex.composite_size = compsize;
        if tex.cols.is_empty() {
            tex.cols.push((comp.clone(), 0));
            tex.composite.push(true);
        }
    }

    fn init_flats(&mut self) {
        let s = self.wad.get_num("F_START");
        let e = self.wad.get_num("F_END");
        self.firstflat = s + 1;
        self.lastflat = e.saturating_sub(1);
        self.numflats = e.saturating_sub(s + 1);
    }

    fn init_sprite_lumps(&mut self) {
        let s = self.wad.get_num("S_START");
        let e = self.wad.get_num("S_END");
        self.firstspritelump = s + 1;
        self.numspritelumps = e.saturating_sub(s + 1);
        for i in 0..self.numspritelumps {
            let d = self.wad.lump_padded(self.firstspritelump + i);
            self.spritewidth.push((rd16(d, 0) as i32) << 16);
            self.spriteoffset.push((rd16(d, 4) as i32) << 16);
            self.spritetopoffset.push((rd16(d, 6) as i32) << 16);
            self.spritelump_for.push(self.firstspritelump + i);
        }
    }

    fn init_sprites(&mut self, files_added: bool) {
        let names = crate::data::SPRNAMES;
        for (si, sn) in names.iter().enumerate() {
            let sname = sn.as_bytes();
            let mut frames: Vec<SpriteFrame> = vec![SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut rotset: Vec<i32> = vec![-1; 29]; // -1 unknown, 0 no rot, 1 rot
            let mut maxframe: i32 = -1;
            for l in 0..self.numspritelumps {
                let lname = self.wad.lumps[self.firstspritelump + l].name;
                if &lname[0..4] != sname {
                    continue;
                }
                let frame = lname[4] as i32 - b'A' as i32;
                let rotation = lname[5] as i32 - b'0' as i32;
                // with -file: the first picture uses the last lump with the same full name
                let patched = if files_added {
                    let full = self.wad.check_num8(&lname).unwrap();
                    if full >= self.firstspritelump && full < self.firstspritelump + self.numspritelumps {
                        (full - self.firstspritelump) as i32
                    } else {
                        // lump outside the range: undefined width/offsets; use original
                        l as i32
                    }
                } else {
                    l as i32
                };
                install(sn, &mut frames, &mut rotset, &mut maxframe, frame, rotation, false, patched);
                if lname[6] != 0 {
                    let frame = lname[6] as i32 - b'A' as i32;
                    let rotation = lname[7] as i32 - b'0' as i32;
                    install(sn, &mut frames, &mut rotset, &mut maxframe, frame, rotation, true, l as i32);
                }
            }
            if maxframe == -1 {
                self.sprites.push(SpriteDef { frames: vec![] });
                continue;
            }
            maxframe += 1;
            for f in 0..maxframe as usize {
                match rotset[f] {
                    -1 => fatal(&format!("R_InitSprites: No patches found for {} frame {}", sn, (f as u8 + b'A') as char)),
                    0 => {}
                    _ => {
                        for r in 0..8 {
                            if frames[f].lump[r] == -1 {
                                fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", sn, (f as u8 + b'A') as char));
                            }
                        }
                    }
                }
            }
            frames.truncate(maxframe as usize);
            let _ = si;
            self.sprites.push(SpriteDef { frames });
        }
    }

    pub fn sprite_patch(&self, spritelump: i32) -> Patch {
        let l = self.firstspritelump + spritelump as usize;
        Patch { data: self.wad.lump_padded(l).clone(), len: self.wad.lumps[l].len }
    }

    pub fn patch(&self, name: &str) -> Patch {
        let i = self.wad.get_num(name);
        Patch { data: self.wad.lump_padded(i).clone(), len: self.wad.lumps[i].len }
    }
    pub fn patch_opt(&self, name: &str) -> Option<Patch> {
        self.wad.check_num(name).map(|i| Patch { data: self.wad.lump_padded(i).clone(), len: self.wad.lumps[i].len })
    }

    /// texture number by name: "-" is 0, otherwise first match; unknown: None
    pub fn check_texture(&self, name: &[u8; 8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        for (i, t) in self.textures.iter().enumerate() {
            if &t.name == name {
                return Some(i as i32);
            }
        }
        None
    }
    pub fn texture_num(&self, name: &[u8; 8]) -> i32 {
        match self.check_texture(name) {
            Some(i) => i,
            None => fatal(&format!("R_TextureNumForName: {} not found", name_str(name))),
        }
    }
    pub fn flat_num(&self, name: &str) -> i32 {
        self.flat_num8(&name8(name))
    }
    pub fn flat_num8(&self, n: &[u8; 8]) -> i32 {
        match self.wad.check_num8(n) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", name_str(n))),
        }
    }
    /// flat pixels (64*64) for a flat number; out-of-range numbers read some lump
    pub fn flat_data(&self, num: i32) -> &[u8] {
        let l = self.firstflat as i64 + num as i64;
        let l = l.clamp(0, self.wad.lumps.len() as i64 - 1) as usize;
        &self.wad.lumps[l].data
    }
    pub fn colormap(&self, i: usize) -> &[u8] {
        &self.colormaps[i * 256..i * 256 + 256]
    }
}

fn install(
    sn: &str,
    frames: &mut Vec<SpriteFrame>,
    rotset: &mut Vec<i32>,
    maxframe: &mut i32,
    frame: i32,
    rotation: i32,
    flipped: bool,
    lump: i32,
) {
    if !(0..29).contains(&frame) || !(0..=8).contains(&rotation) {
        fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
    }
    if frame > *maxframe {
        *maxframe = frame;
    }
    let f = frame as usize;
    if rotation == 0 {
        if rotset[f] == 0 {
            fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", sn, (f as u8 + b'A') as char));
        }
        if rotset[f] == 1 {
            fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sn, (f as u8 + b'A') as char));
        }
        rotset[f] = 0;
        frames[f].rotate = false;
        for r in 0..8 {
            frames[f].lump[r] = lump;
            frames[f].flip[r] = flipped;
        }
        return;
    }
    if rotset[f] == 0 {
        fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sn, (f as u8 + b'A') as char));
    }
    rotset[f] = 1;
    frames[f].rotate = true;
    let r = (rotation - 1) as usize;
    if frames[f].lump[r] != -1 {
        fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sn, (f as u8 + b'A') as char, (b'1' + r as u8) as char));
    }
    frames[f].lump[r] = lump;
    frames[f].flip[r] = flipped;
}
