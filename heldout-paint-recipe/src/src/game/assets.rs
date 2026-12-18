//! Textures, flats and sprites (chapter 03 §4).
use super::info::SPRNAMES;
use super::wad::*;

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
    pub widthmask: i32,
    pub patches: Vec<TexPatch>,
    /// For each column: Some(lump) if it is taken from a single patch, None if composite.
    pub collump: Vec<Option<usize>>,
    /// Byte offset (16 bits) into the patch lump, or into the composite buffer.
    pub colofs: Vec<u16>,
    pub composite: Vec<u8>,
}

#[derive(Clone, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

#[derive(Clone, Default)]
pub struct Assets {
    pub textures: Vec<Texture>,
    pub firstflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub numspritelumps: usize,
    pub sprites: Vec<SpriteDef>,
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,
    pub skyflatnum: i32,
    pub warnings: Vec<String>,
}

fn fatal(s: &str) -> ! {
    crate::game::fatal(s)
}

pub fn patch_width(b: &[u8]) -> i32 {
    if b.len() < 8 { 0 } else { rd_i16(b, 0) as i32 }
}

impl Assets {
    pub fn load(wad: &Wad, file_added: bool) -> Assets {
        let mut a = Assets {
            textures: Vec::new(),
            firstflat: 0,
            numflats: 0,
            firstspritelump: 0,
            numspritelumps: 0,
            sprites: Vec::new(),
            spritewidth: Vec::new(),
            spriteoffset: Vec::new(),
            spritetopoffset: Vec::new(),
            skyflatnum: 0,
            warnings: Vec::new(),
        };
        a.init_textures(wad);
        a.firstflat = wad.get_num("F_START") + 1;
        let lastflat = wad.get_num("F_END");
        a.numflats = lastflat.saturating_sub(a.firstflat);
        a.firstspritelump = wad.get_num("S_START") + 1;
        let lastsprite = wad.get_num("S_END");
        a.numspritelumps = lastsprite.saturating_sub(a.firstspritelump);
        for i in 0..a.numspritelumps {
            let l = &wad.lumps[a.firstspritelump + i];
            let b = if l.valid && l.len >= 8 { l.bytes() } else { &[0u8; 8][..] };
            a.spritewidth.push(rd_i16(b, 0) as i32);
            a.spriteoffset.push(rd_i16(b, 4) as i32);
            a.spritetopoffset.push(rd_i16(b, 6) as i32);
        }
        a.init_sprites(wad, file_added);
        a.skyflatnum = a.flat_num(wad, "F_SKY1");
        a
    }

    fn init_textures(&mut self, wad: &Wad) {
        let pnames = wad.lump_by_name("PNAMES");
        let nummappatches = rd_i32(pnames, 0).max(0) as usize;
        let mut patchlookup: Vec<Option<usize>> = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            let o = 4 + i * 8;
            if o + 8 > pnames.len() {
                patchlookup.push(None);
                continue;
            }
            let n = name8_bytes(&pnames[o..o + 8]);
            patchlookup.push(wad.check_num8(&n));
        }
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let Some(li) = wad.check_num(lname) else { continue };
            let data = wad.lump(li);
            let numtex = rd_i32(data, 0).max(0) as usize;
            for i in 0..numtex {
                let off = rd_i32(data, 4 + i * 4);
                if off < 0 || off as usize > data.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let o = off as usize;
                let name = name8_bytes(&data[o..o + 8]);
                let width = rd_i16(data, o + 12) as i32;
                let height = rd_i16(data, o + 14) as i32;
                let patchcount = rd_i16(data, o + 20).max(0) as usize;
                let mut patches = Vec::with_capacity(patchcount);
                for p in 0..patchcount {
                    let po = o + 22 + p * 10;
                    let originx = rd_i16(data, po) as i32;
                    let originy = rd_i16(data, po + 2) as i32;
                    let pn = rd_i16(data, po + 4) as i32;
                    let lump = if pn >= 0 && (pn as usize) < patchlookup.len() { patchlookup[pn as usize] } else { None };
                    if lump.is_none() {
                        fatal(&format!("R_InitTextures: Missing patch in texture {}", name_to_string(&name)));
                    }
                    patches.push(TexPatch { originx, originy, lump });
                }
                let mut j = 1i32;
                while j * 2 <= width {
                    j <<= 1;
                }
                self.textures.push(Texture {
                    name,
                    width,
                    height,
                    widthmask: j - 1,
                    patches,
                    collump: Vec::new(),
                    colofs: Vec::new(),
                    composite: Vec::new(),
                });
            }
        }
        for t in 0..self.textures.len() {
            self.generate_lookup(wad, t);
        }
    }

    fn generate_lookup(&mut self, wad: &Wad, texnum: usize) {
        let tex = &self.textures[texnum];
        let w = tex.width.max(0) as usize;
        let height = tex.height;
        let mut patchcount = vec![0u8; w];
        let mut collump: Vec<Option<usize>> = vec![None; w];
        let mut colofs: Vec<u16> = vec![0; w];
        for p in &tex.patches {
            let lump = p.lump.unwrap();
            let pd = wad.lump(lump);
            let pw = patch_width(pd);
            let x1 = p.originx;
            let x2 = x1 + pw;
            let x = x1.max(0);
            let x2 = x2.min(tex.width);
            for xx in x..x2 {
                let xu = xx as usize;
                patchcount[xu] = patchcount[xu].wrapping_add(1);
                collump[xu] = Some(lump);
                let co = 8 + 4 * (xx - x1) as usize;
                let cofs = if co + 4 <= pd.len() { rd_i32(pd, co) } else { 0 };
                colofs[xu] = (cofs + 3) as u16;
            }
        }
        let mut compositesize: i64 = 0;
        let mut composite_cols: Vec<usize> = Vec::new();
        let mut stop = false;
        for x in 0..w {
            if patchcount[x] == 0 {
                self.warnings.push(format!("R_GenerateLookup: column without a patch ({})", name_to_string(&tex.name)));
                stop = true;
                break;
            }
            if patchcount[x] > 1 {
                collump[x] = None;
                colofs[x] = compositesize as u16;
                if compositesize > 0x10000 - height as i64 {
                    fatal(&format!("R_GenerateLookup: texture {} is >64k", texnum));
                }
                compositesize += height as i64;
                composite_cols.push(x);
            }
        }
        let _ = stop;
        // build the composite
        let mut comp = vec![0u8; compositesize.max(0) as usize];
        for &x in &composite_cols {
            let base = colofs[x] as usize;
            for p in &tex.patches {
                let lump = p.lump.unwrap();
                let pd = wad.lump(lump);
                let pw = patch_width(pd);
                let x1 = p.originx;
                let x2 = x1 + pw;
                if (x as i32) < x1 || (x as i32) >= x2 {
                    continue;
                }
                let co = 8 + 4 * (x as i32 - x1) as usize;
                if co + 4 > pd.len() {
                    continue;
                }
                let mut po = rd_i32(pd, co) as usize;
                loop {
                    if po >= pd.len() || pd[po] == 0xff {
                        break;
                    }
                    let topdelta = pd[po] as i32;
                    let length = pd.get(po + 1).copied().unwrap_or(0) as i32;
                    let src = po + 3;
                    let mut count = length;
                    let mut position = p.originy + topdelta;
                    if position < 0 {
                        count += position;
                        position = 0;
                    }
                    if position + count > height {
                        count = height - position;
                    }
                    if count > 0 {
                        for k in 0..count as usize {
                            let s = pd.get(src + k).copied().unwrap_or(0);
                            let d = base + position as usize + k;
                            if d < comp.len() {
                                comp[d] = s;
                            }
                        }
                    }
                    po += length as usize + 4;
                }
            }
        }
        let t = &mut self.textures[texnum];
        t.collump = collump;
        t.colofs = colofs;
        t.composite = comp;
    }

    /// Texture number for a name (first match), 0 for "-".
    pub fn check_texture(&self, name: &[u8; 8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        let mut n = *name;
        for c in n.iter_mut() {
            *c = c.to_ascii_uppercase();
        }
        for (i, t) in self.textures.iter().enumerate() {
            let mut tn = t.name;
            for c in tn.iter_mut() {
                *c = c.to_ascii_uppercase();
            }
            if tn == n {
                return Some(i as i32);
            }
        }
        None
    }
    pub fn texture_num(&self, name: &[u8; 8]) -> i32 {
        match self.check_texture(name) {
            Some(i) => i,
            None => fatal(&format!("R_TextureNumForName: {} not found", name_to_string(name))),
        }
    }
    pub fn texture_num_str(&self, s: &str) -> Option<i32> {
        self.check_texture(&name8(s))
    }

    pub fn flat_num(&self, wad: &Wad, name: &str) -> i32 {
        match wad.check_num(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }
    pub fn flat_num8(&self, wad: &Wad, name: &[u8; 8]) -> i32 {
        match wad.check_num8(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", name_to_string(name))),
        }
    }

    fn init_sprites(&mut self, wad: &Wad, file_added: bool) {
        for (si, sname) in SPRNAMES.iter().enumerate() {
            let _ = si;
            let sn = name8(sname);
            let mut frames: Vec<SpriteFrame> = vec![SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut rotate_state: Vec<i32> = vec![-1; 29]; // -1 unset, 0 no rotations, 1 rotations
            let mut maxframe: i32 = -1;
            for l in self.firstspritelump..self.firstspritelump + self.numspritelumps {
                let lname = wad.lumps[l].name;
                if lname[0..4] != sn[0..4] {
                    continue;
                }
                let patched = if file_added { wad.check_num8(&lname).unwrap_or(l) } else { l };
                let frame = lname[4] as i32 - b'A' as i32;
                let rotation = lname[5] as i32 - b'0' as i32;
                self.install_frame(sname, &mut frames, &mut rotate_state, &mut maxframe, (patched - self.firstspritelump) as i32, frame, rotation, false);
                if lname[6] != 0 {
                    let frame2 = lname[6] as i32 - b'A' as i32;
                    let rotation2 = lname[7] as i32 - b'0' as i32;
                    self.install_frame(sname, &mut frames, &mut rotate_state, &mut maxframe, (l - self.firstspritelump) as i32, frame2, rotation2, true);
                }
            }
            if maxframe == -1 {
                self.sprites.push(SpriteDef { frames: Vec::new() });
                continue;
            }
            maxframe += 1;
            for f in 0..maxframe as usize {
                match rotate_state[f] {
                    -1 => fatal(&format!("R_InitSprites: No patches found for {} frame {}", sname, (f as u8 + b'A') as char)),
                    0 => {}
                    _ => {
                        for r in 0..8 {
                            if frames[f].lump[r] == -1 {
                                fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", sname, (f as u8 + b'A') as char));
                            }
                        }
                    }
                }
            }
            frames.truncate(maxframe as usize);
            self.sprites.push(SpriteDef { frames });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn install_frame(&self, sname: &str, frames: &mut [SpriteFrame], rs: &mut [i32], maxframe: &mut i32, lump: i32, frame: i32, rotation: i32, flipped: bool) {
        if !(0..29).contains(&frame) || !(0..=8).contains(&rotation) {
            fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {} ({})", lump, sname));
        }
        let f = frame as usize;
        if frame > *maxframe {
            *maxframe = frame;
        }
        if rotation == 0 {
            if rs[f] == 0 {
                fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", sname, (frame as u8 + b'A') as char));
            }
            if rs[f] == 1 {
                fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (frame as u8 + b'A') as char));
            }
            rs[f] = 0;
            frames[f].rotate = false;
            for r in 0..8 {
                frames[f].lump[r] = lump;
                frames[f].flip[r] = flipped;
            }
            return;
        }
        if rs[f] == 0 {
            fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (frame as u8 + b'A') as char));
        }
        rs[f] = 1;
        frames[f].rotate = true;
        let r = (rotation - 1) as usize;
        if frames[f].lump[r] != -1 {
            fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sname, (frame as u8 + b'A') as char, (rotation as u8 + b'1') as char));
        }
        frames[f].lump[r] = lump;
        frames[f].flip[r] = flipped;
    }
}
