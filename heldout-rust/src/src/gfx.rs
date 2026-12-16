// Graphics resources: textures, flats, sprites, palettes, colormaps (spec ch. 03 §5)
#![allow(dead_code)]
use crate::wad::*;

#[derive(Clone, Default)]
pub struct TexPatch { pub originx: i32, pub originy: i32, pub patch: i32 }

#[derive(Clone, Default)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
    pub widthmask: i32,
    pub collump: Vec<i32>,
    pub colofs: Vec<u32>,
    pub compositesize: usize,
    pub composite: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame { pub rotate: i32, pub lump: [i32; 8], pub flip: [bool; 8] }
#[derive(Clone, Default)]
pub struct SpriteDef { pub frames: Vec<SpriteFrame> }

pub struct Gfx {
    pub textures: Vec<Texture>,
    pub textureheight: Vec<i32>,
    pub texturetranslation: Vec<i32>,
    pub firstflat: i32, pub lastflat: i32, pub numflats: i32,
    pub flattranslation: Vec<i32>,
    pub firstspritelump: i32, pub lastspritelump: i32, pub numspritelumps: i32,
    pub spritewidth: Vec<i32>, pub spriteoffset: Vec<i32>, pub spritetopoffset: Vec<i32>,
    pub sprites: Vec<SpriteDef>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    pub translations: [[u8; 256]; 3],
}

impl Gfx {
    pub fn empty() -> Gfx {
        Gfx { textures: vec![], textureheight: vec![], texturetranslation: vec![], firstflat: 0, lastflat: 0, numflats: 0,
              flattranslation: vec![], firstspritelump: 0, lastspritelump: 0, numspritelumps: 0, spritewidth: vec![],
              spriteoffset: vec![], spritetopoffset: vec![], sprites: vec![], colormaps: vec![], playpal: vec![],
              translations: [[0; 256]; 3] }
    }

    pub fn init(wad: &Wad, sprnames: &[&str], modifiedgame: bool) -> Gfx {
        let mut g = Gfx::empty();
        g.init_textures(wad);
        g.firstflat = wad.get_num("F_START") as i32 + 1;
        g.lastflat = wad.get_num("F_END") as i32 - 1;
        g.numflats = g.lastflat - g.firstflat + 1;
        g.flattranslation = (0..=g.numflats).collect();
        g.firstspritelump = wad.get_num("S_START") as i32 + 1;
        g.lastspritelump = wad.get_num("S_END") as i32 - 1;
        g.numspritelumps = g.lastspritelump - g.firstspritelump + 1;
        for i in 0..g.numspritelumps {
            let d = wad.lump((g.firstspritelump + i) as usize);
            if d.len() >= 8 {
                g.spritewidth.push((rd_i16(d, 0) as i32) << 16);
                g.spriteoffset.push((rd_i16(d, 4) as i32) << 16);
                g.spritetopoffset.push((rd_i16(d, 6) as i32) << 16);
            } else {
                g.spritewidth.push(0); g.spriteoffset.push(0); g.spritetopoffset.push(0);
            }
        }
        g.colormaps = wad.lump_by_name("COLORMAP").to_vec();
        g.playpal = wad.lump_by_name("PLAYPAL").to_vec();
        for i in 0..256usize {
            if (0x70..=0x7f).contains(&i) {
                g.translations[0][i] = (0x60 + (i & 0xf)) as u8;
                g.translations[1][i] = (0x40 + (i & 0xf)) as u8;
                g.translations[2][i] = (0x20 + (i & 0xf)) as u8;
            } else {
                for t in 0..3 { g.translations[t][i] = i as u8; }
            }
        }
        g.init_sprites(wad, sprnames, modifiedgame);
        g
    }

    fn init_textures(&mut self, wad: &Wad) {
        let pn = wad.lump_by_name("PNAMES");
        let nummappatches = rd_i32(pn, 0) as usize;
        let mut patchlookup = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            let name = name8(&pn[4 + i * 8..4 + i * 8 + 8]);
            patchlookup.push(wad.check_num(&name));
        }
        let mut lumps = vec![wad.get_num("TEXTURE1")];
        if wad.check_num("TEXTURE2") >= 0 { lumps.push(wad.get_num("TEXTURE2")); }
        for &l in &lumps {
            let d = wad.lump(l);
            let n = rd_i32(d, 0) as usize;
            for i in 0..n {
                let ofs = rd_i32(d, 4 + i * 4) as usize;
                if ofs > d.len() { crate::fatal("R_InitTextures: bad texture directory"); }
                let mut t = Texture::default();
                t.name.copy_from_slice(&d[ofs..ofs + 8]);
                t.width = rd_i16(d, ofs + 12) as i32;
                t.height = rd_i16(d, ofs + 14) as i32;
                let pc = rd_i16(d, ofs + 20) as usize;
                for p in 0..pc {
                    let po = ofs + 22 + p * 10;
                    let idx = rd_i16(d, po + 4) as usize;
                    let patch = patchlookup[idx];
                    if patch == -1 { crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name8(&t.name))); }
                    t.patches.push(TexPatch { originx: rd_i16(d, po) as i32, originy: rd_i16(d, po + 2) as i32, patch });
                }
                let mut j = 1;
                while j * 2 <= t.width { j <<= 1; }
                t.widthmask = j - 1;
                self.textureheight.push(t.height << 16);
                self.textures.push(t);
            }
        }
        self.texturetranslation = (0..=self.textures.len() as i32).collect();
        for i in 0..self.textures.len() { self.generate_lookup(wad, i); }
    }

    fn generate_lookup(&mut self, wad: &Wad, ti: usize) {
        let t = &mut self.textures[ti];
        let w = t.width.max(0) as usize;
        let mut patchcount = vec![0i32; w];
        t.collump = vec![0; w];
        t.colofs = vec![0; w];
        for p in &t.patches {
            let pd = wad.lump(p.patch as usize);
            let pw = rd_i16(pd, 0) as i32;
            let x1 = p.originx;
            let x2 = (x1 + pw).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                patchcount[x as usize] += 1;
                t.collump[x as usize] = p.patch;
                t.colofs[x as usize] = rd_i32(pd, 8 + 4 * (x - x1) as usize) as u32 + 3;
                x += 1;
            }
        }
        t.compositesize = 0;
        for x in 0..w {
            if patchcount[x] == 0 {
                eprintln!("R_GenerateLookup: column without a patch ({})", name8(&t.name));
                return;
            }
            if patchcount[x] > 1 {
                t.collump[x] = -1;
                t.colofs[x] = t.compositesize as u32;
                t.compositesize += t.height as usize;
            }
        }
    }

    /// Build composite block for texture (render only)
    pub fn generate_composite(&mut self, wad: &Wad, ti: usize) {
        let t = &self.textures[ti];
        let mut block = vec![0u8; t.compositesize];
        for p in &t.patches {
            let pd = wad.lump(p.patch as usize);
            let pw = rd_i16(pd, 0) as i32;
            let x1 = p.originx;
            let x2 = (x1 + pw).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                if t.collump[x as usize] < 0 {
                    let mut ofs = rd_i32(pd, 8 + 4 * (x - x1) as usize) as usize;
                    while ofs < pd.len() && pd[ofs] != 0xff {
                        let topdelta = pd[ofs] as i32;
                        let mut count = pd[ofs + 1] as i32;
                        let mut pos = p.originy + topdelta;
                        if pos < 0 { count += pos; pos = 0; }
                        if pos + count > t.height { count = t.height - pos; }
                        if count > 0 {
                            let dst = t.colofs[x as usize] as usize + pos as usize;
                            let src = ofs + 3;
                            for k in 0..count as usize {
                                if src + k < pd.len() && dst + k < block.len() { block[dst + k] = pd[src + k]; }
                            }
                        }
                        ofs += pd[ofs + 1] as usize + 4;
                    }
                }
                x += 1;
            }
        }
        self.textures[ti].composite = Some(block);
    }

    pub fn check_texture_num(&self, name: &str) -> i32 {
        if name.starts_with('-') { return 0; }
        let key: Vec<u8> = name.bytes().take(8).map(|b| b.to_ascii_uppercase()).collect();
        for (i, t) in self.textures.iter().enumerate() {
            let tn = name8(&t.name).to_ascii_uppercase();
            if tn.as_bytes() == &key[..] { return i as i32; }
        }
        -1
    }
    pub fn texture_num(&self, name: &str) -> i32 {
        let i = self.check_texture_num(name);
        if i == -1 { crate::fatal(&format!("R_TextureNumForName: {} not found", name)); }
        i
    }
    pub fn flat_num(&self, wad: &Wad, name: &str) -> i32 {
        let i = wad.check_num(name);
        if i == -1 { crate::fatal(&format!("R_FlatNumForName: {} not found", name)); }
        i - self.firstflat
    }

    fn init_sprites(&mut self, wad: &Wad, sprnames: &[&str], modifiedgame: bool) {
        for s in sprnames {
            let sb = s.as_bytes();
            let mut tmp = [SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe: i32 = -1;
            for l in self.firstspritelump..=self.lastspritelump {
                let name = &wad.lumps[l as usize].name;
                if &name[0..4] != sb { continue; }
                let frame = name[4] as i32 - 'A' as i32;
                let rot = name[5] as i32 - '0' as i32;
                let patched = if modifiedgame { wad.get_num(&name8(name)) as i32 } else { l };
                install(&mut tmp, &mut maxframe, patched - self.firstspritelump, frame, rot, false);
                if name[6] != 0 {
                    install(&mut tmp, &mut maxframe, l - self.firstspritelump, name[6] as i32 - 'A' as i32, name[7] as i32 - '0' as i32, true);
                }
            }
            if maxframe == -1 { self.sprites.push(SpriteDef::default()); continue; }
            maxframe += 1;
            for f in 0..maxframe as usize {
                match tmp[f].rotate {
                    -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", s, (b'A' + f as u8) as char)),
                    1 => { if tmp[f].lump.iter().any(|&x| x == -1) { crate::fatal(&format!("Sprite {} frame {} is missing rotations", s, f)); } }
                    _ => {}
                }
            }
            self.sprites.push(SpriteDef { frames: tmp[..maxframe as usize].to_vec() });
        }
    }
}

fn install(tmp: &mut [SpriteFrame; 29], maxframe: &mut i32, lump: i32, frame: i32, rot: i32, flipped: bool) {
    if frame < 0 || frame >= 29 || rot < 0 || rot > 8 { crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump)); }
    if frame > *maxframe { *maxframe = frame; }
    let f = &mut tmp[frame as usize];
    if rot == 0 {
        if f.rotate == 0 { crate::fatal("R_InitSprites: Sprite has multip rot=0 lump"); }
        if f.rotate == 1 { crate::fatal("R_InitSprites: Sprite has rotations and a rot=0 lump"); }
        f.rotate = 0;
        for r in 0..8 { f.lump[r] = lump; f.flip[r] = flipped; }
        return;
    }
    if f.rotate == 0 { crate::fatal("R_InitSprites: Sprite has rotations and a rot=0 lump"); }
    f.rotate = 1;
    let r = (rot - 1) as usize;
    if f.lump[r] != -1 { crate::fatal("R_InitSprites: Sprite has two lumps mapped to it"); }
    f.lump[r] = lump;
    f.flip[r] = flipped;
}

impl Default for Gfx { fn default() -> Self { Gfx::empty() } }
