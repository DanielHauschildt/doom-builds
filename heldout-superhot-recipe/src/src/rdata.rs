// Textures, flats, sprites and colors (spec chapter 03 §4).
use crate::wad::*;

pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    /// (originx, originy, patch lump or -1)
    pub patches: Vec<(i32, i32, i32)>,
    /// Per column: lump (>0 patch lump; otherwise composite) and offset.
    pub collump: Vec<i32>,
    pub colofs: Vec<u16>,
    pub composite: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: i32, // -1 unset, 0 no, 1 yes
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

pub struct GfxData {
    pub textures: Vec<Texture>,
    pub texturetranslation: Vec<i32>,
    pub firstflat: usize,
    pub numflats: usize,
    pub flattranslation: Vec<i32>,
    pub firstspritelump: usize,
    pub numspritelumps: usize,
    pub sprites: Vec<SpriteDef>,
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    pub skyflatnum: i32,
}

pub fn texture_name_eq(a: &[u8; 8], b: &[u8]) -> bool {
    let bn = name_from_bytes(b);
    *a == bn
}

impl GfxData {
    pub fn new(wad: &Wad, sprnames: &[&str]) -> GfxData {
        // patches
        let pn = wad.lump_by_name("PNAMES");
        let nummappatches = rd_i32(pn, 0).max(0) as usize;
        let mut patchlookup = vec![];
        for i in 0..nummappatches {
            let n = name_from_bytes(&pn[4 + i * 8..4 + i * 8 + 8]);
            patchlookup.push(wad.check_num_for_name8(&n).map(|x| x as i32).unwrap_or(-1));
        }
        let mut textures = vec![];
        let mut tlumps = vec![wad.get_num_for_name("TEXTURE1")];
        if let Some(t2) = wad.check_num_for_name("TEXTURE2") {
            tlumps.push(t2);
        }
        for tl in tlumps {
            let d = wad.lump(tl);
            let n = rd_i32(d, 0).max(0) as usize;
            for i in 0..n {
                let ofs = rd_i32(d, 4 + i * 4) as usize;
                if ofs > d.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let name = name_from_bytes(&d[ofs..ofs + 8]);
                let width = rd_i16(d, ofs + 12);
                let height = rd_i16(d, ofs + 14);
                let pc = rd_i16(d, ofs + 20).max(0) as usize;
                let mut patches = vec![];
                for p in 0..pc {
                    let po = ofs + 22 + p * 10;
                    let pi = rd_i16(d, po + 4);
                    let lump = if pi >= 0 && (pi as usize) < patchlookup.len() { patchlookup[pi as usize] } else { -1 };
                    if lump == -1 {
                        fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push((rd_i16(d, po), rd_i16(d, po + 2), lump));
                }
                let mut j = 1;
                while j * 2 <= width {
                    j <<= 1;
                }
                textures.push(Texture {
                    name,
                    width,
                    height,
                    widthmask: j - 1,
                    patches,
                    collump: vec![],
                    colofs: vec![],
                    composite: vec![],
                });
            }
        }
        for t in textures.iter_mut() {
            Self::generate_lookup(wad, t);
        }
        let texturetranslation = (0..textures.len() as i32 + 1).collect();
        // flats
        let firstflat = wad.get_num_for_name("F_START") + 1;
        let lastflat = wad.get_num_for_name("F_END") - 1;
        let numflats = lastflat + 1 - firstflat;
        let flattranslation = (0..numflats as i32 + 1).collect();
        // sprites
        let firstspritelump = wad.get_num_for_name("S_START") + 1;
        let lastspritelump = wad.get_num_for_name("S_END") - 1;
        let numspritelumps = lastspritelump + 1 - firstspritelump;
        let mut spritewidth = vec![];
        let mut spriteoffset = vec![];
        let mut spritetopoffset = vec![];
        for i in 0..numspritelumps {
            let d = wad.lump(firstspritelump + i);
            if d.len() >= 8 {
                spritewidth.push(rd_i16(d, 0) << 16);
                spriteoffset.push(rd_i16(d, 4) << 16);
                spritetopoffset.push(rd_i16(d, 6) << 16);
            } else {
                spritewidth.push(0);
                spriteoffset.push(0);
                spritetopoffset.push(0);
            }
        }
        let mut sprites = vec![];
        let modified = wad.files.len() > 1;
        for sn in sprnames {
            let sn = sn.as_bytes();
            let mut tmp = vec![SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe: i32 = -1;
            let mut install = |lump: i32, frame: i32, rot: i32, flip: bool, name: &str, tmp: &mut Vec<SpriteFrame>| {
                if !(0..29).contains(&frame) || !(0..=8).contains(&rot) {
                    fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", name));
                }
                if frame > maxframe {
                    maxframe = frame;
                }
                let f = &mut tmp[frame as usize];
                if rot == 0 {
                    if f.rotate == 0 {
                        fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, frame));
                    }
                    if f.rotate == 1 {
                        fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, frame));
                    }
                    f.rotate = 0;
                    for r in 0..8 {
                        f.lump[r] = lump - firstspritelump as i32;
                        f.flip[r] = flip;
                    }
                    return;
                }
                if f.rotate == 0 {
                    fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, frame));
                }
                f.rotate = 1;
                let r = (rot - 1) as usize;
                if f.lump[r] != -1 {
                    fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, frame, rot));
                }
                f.lump[r] = lump - firstspritelump as i32;
                f.flip[r] = flip;
            };
            for l in firstspritelump..=lastspritelump {
                let ln = wad.lumps[l].name;
                if ln[0..4] == sn[0..4] {
                    let nm = name_str(&ln);
                    let frame = ln[4] as i32 - b'A' as i32;
                    let rot = ln[5] as i32 - b'0' as i32;
                    let patched = if modified { wad.check_num_for_name8(&ln).unwrap_or(l) } else { l };
                    install(patched as i32, frame, rot, false, &nm, &mut tmp);
                    if ln[6] != 0 {
                        let frame = ln[6] as i32 - b'A' as i32;
                        let rot = ln[7] as i32 - b'0' as i32;
                        install(l as i32, frame, rot, true, &nm, &mut tmp);
                    }
                }
            }
            if maxframe == -1 {
                sprites.push(SpriteDef { frames: vec![] });
                continue;
            }
            let nframes = (maxframe + 1) as usize;
            for f in 0..nframes {
                match tmp[f].rotate {
                    -1 => fatal(&format!("R_InitSprites: No patches found for {} frame {}", String::from_utf8_lossy(sn), f)),
                    0 => {}
                    _ => {
                        for r in 0..8 {
                            if tmp[f].lump[r] == -1 {
                                fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", String::from_utf8_lossy(sn), f));
                            }
                        }
                    }
                }
            }
            tmp.truncate(nframes);
            sprites.push(SpriteDef { frames: tmp });
        }
        let colormaps = wad.lump_by_name("COLORMAP").to_vec();
        let playpal = wad.lump_by_name("PLAYPAL").to_vec();
        let mut g = GfxData {
            textures,
            texturetranslation,
            firstflat,
            numflats,
            flattranslation,
            firstspritelump,
            numspritelumps,
            sprites,
            spritewidth,
            spriteoffset,
            spritetopoffset,
            colormaps,
            playpal,
            skyflatnum: 0,
        };
        g.skyflatnum = g.flat_num_for_name(wad, b"F_SKY1");
        g
    }

    fn generate_lookup(wad: &Wad, t: &mut Texture) {
        let w = t.width.max(0) as usize;
        let mut patchcount = vec![0u8; w];
        let mut collump = vec![-1i32; w];
        let mut colofs = vec![0u16; w];
        for &(ox, _oy, lump) in &t.patches {
            let p = wad.lump(lump as usize);
            let pw = rd_i16(p, 0);
            let x1 = ox;
            let mut x2 = x1 + pw;
            let mut x = if x1 < 0 { 0 } else { x1 };
            if x2 > t.width {
                x2 = t.width;
            }
            while x < x2 {
                patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
                collump[x as usize] = lump;
                colofs[x as usize] = (rd_i32(p, 8 + 4 * (x - x1) as usize).wrapping_add(3)) as u16;
                x += 1;
            }
        }
        let mut size: i32 = 0;
        let mut multi = vec![false; w];
        for x in 0..w {
            if patchcount[x] == 0 {
                eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&t.name));
                break;
            }
            if patchcount[x] > 1 {
                collump[x] = -1;
                multi[x] = true;
                colofs[x] = size as u16;
                if size > 0x10000 - t.height {
                    fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&t.name)));
                }
                size += t.height;
            }
        }
        // build composite
        let n = ((size as usize) + 7) & !7;
        let mut comp = vec![0u8; n + 512];
        comp[n..n + 4].copy_from_slice(&((n as i32) + 40).to_le_bytes());
        comp[n + 16..n + 20].copy_from_slice(&1i32.to_le_bytes());
        comp[n + 20..n + 24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
        for &(ox, oy, lump) in &t.patches {
            let p = wad.lump_tail(lump as usize);
            let pw = rd_i16(p, 0);
            let x1 = ox;
            let mut x2 = x1 + pw;
            let mut x = if x1 < 0 { 0 } else { x1 };
            if x2 > t.width {
                x2 = t.width;
            }
            while x < x2 {
                let xu = x as usize;
                if collump[xu] >= 0 {
                    x += 1;
                    continue;
                }
                let mut pc = rd_i32(p, 8 + 4 * (x - x1) as usize) as usize;
                let base = colofs[xu] as usize;
                loop {
                    if pc >= p.len() {
                        break;
                    }
                    let top = p[pc];
                    if top == 0xff {
                        break;
                    }
                    let len = p[pc + 1] as i32;
                    let mut count = len;
                    let mut position = oy + top as i32;
                    let mut src = pc + 3;
                    if position < 0 {
                        count += position;
                        position = 0;
                    }
                    let _ = &mut src;
                    if position + count > t.height {
                        count = t.height - position;
                    }
                    if count > 0 {
                        for k in 0..count as usize {
                            let b = p.get(src + k).copied().unwrap_or(0);
                            if base + position as usize + k < comp.len() {
                                comp[base + position as usize + k] = b;
                            }
                        }
                    }
                    pc += len as usize + 4;
                }
                x += 1;
            }
        }
        t.collump = collump;
        t.colofs = colofs;
        t.composite = comp;
        let _ = multi;
    }

    pub fn check_texture_num(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') {
            return 0;
        }
        let n = name_from_bytes(name);
        for (i, t) in self.textures.iter().enumerate() {
            if t.name == n {
                return i as i32;
            }
        }
        -1
    }

    pub fn texture_num(&self, name: &[u8]) -> i32 {
        let i = self.check_texture_num(name);
        if i == -1 {
            fatal(&format!("R_TextureNumForName: {} not found", name_str(&name_from_bytes(name))));
        }
        i
    }

    pub fn flat_num_for_name(&self, wad: &Wad, name: &[u8]) -> i32 {
        let n = name_from_bytes(name);
        match wad.check_num_for_name8(&n) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", name_str(&n))),
        }
    }

    pub fn texture_height(&self, t: i32) -> i32 {
        self.textures[t as usize].height << 16
    }
}
