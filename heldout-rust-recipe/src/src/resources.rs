//! Textures, flats, sprites, switches and animations (03 §4, 08 §10-11).
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::wad::*;

impl Game {
    pub fn init_resources(&mut self) {
        self.init_textures();
        self.init_flats();
        self.init_sprites();
        self.skyflatnum = self.flat_num_for_name("F_SKY1");
        self.init_switches();
        self.init_anims();
    }

    fn init_textures(&mut self) {
        let pnames = self.wad.lump_name("PNAMES").to_vec();
        let nump = rd32(&pnames, 0).max(0) as usize;
        let mut patchlookup = Vec::with_capacity(nump);
        for i in 0..nump {
            let n = name_from_bytes(&pnames[4 + i * 8..4 + i * 8 + 8]);
            patchlookup.push(self.wad.check_num8(&n).map(|x| x as i32).unwrap_or(-1));
        }
        let mut texlumps = vec![self.wad.lump_name("TEXTURE1").to_vec()];
        if let Some(n) = self.wad.check_num("TEXTURE2") { texlumps.push(self.wad.lump(n).to_vec()); }
        let mut textures = Vec::new();
        for tl in &texlumps {
            let num = rd32(tl, 0).max(0) as usize;
            for i in 0..num {
                let ofs = rd32(tl, 4 + i * 4);
                if ofs < 0 || ofs as usize > tl.len() { fatal("R_InitTextures: bad texture directory"); }
                let o = ofs as usize;
                let mut t = Texture::default();
                t.name = name_from_bytes(&tl[o..o + 8]);
                t.width = rd16(tl, o + 12);
                t.height = rd16(tl, o + 14);
                let pc = rd16(tl, o + 20).max(0) as usize;
                for p in 0..pc {
                    let po = o + 22 + p * 10;
                    let ox = rd16(tl, po);
                    let oy = rd16(tl, po + 2);
                    let pn = rd16(tl, po + 4);
                    let lump = if pn >= 0 && (pn as usize) < patchlookup.len() { patchlookup[pn as usize] } else { -1 };
                    if lump == -1 {
                        fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&t.name)));
                    }
                    t.patches.push((ox, oy, lump));
                }
                let mut j = 1;
                while j * 2 <= t.width { j <<= 1; }
                t.widthmask = j - 1;
                textures.push(t);
            }
        }
        for t in textures.iter_mut() { self.generate_lookup(t); }
        self.texture_map.clear();
        for (i, t) in textures.iter().enumerate() {
            self.texture_map.entry(t.name).or_insert(i);
        }
        self.texturetranslation = (0..textures.len() as i32).collect();
        self.textures = textures;
    }

    fn generate_lookup(&self, t: &mut Texture) {
        let w = t.width.max(0) as usize;
        let mut patchcount = vec![0u8; w];
        t.collump = vec![0; w];
        t.colofs = vec![0; w];
        for &(ox, _oy, lump) in &t.patches {
            let p = self.wad.lump(lump as usize);
            let pw = rd16(p, 0);
            let x1 = ox;
            let x2 = (x1 + pw).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                let xi = x as usize;
                patchcount[xi] = patchcount[xi].wrapping_add(1);
                t.collump[xi] = lump;
                let co = rd32(p, 8 + 4 * (x - x1) as usize);
                t.colofs[xi] = (co.wrapping_add(3)) as u16;
                x += 1;
            }
        }
        let mut size: i32 = 0;
        for x in 0..w {
            if patchcount[x] == 0 {
                // undefined in the original: use the first put-together column (09 §7)
                t.collump[x] = -1;
                t.colofs[x] = 0;
                continue;
            }
            if patchcount[x] > 1 {
                t.collump[x] = -1;
                t.colofs[x] = size as u16;
                if size > 0x10000 - t.height { fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&t.name))); }
                size += t.height;
            }
        }
        // composite
        let mut block = vec![0u8; size.max(0) as usize];
        for &(ox, oy, lump) in &t.patches {
            let p = self.wad.lump(lump as usize);
            let pw = rd16(p, 0);
            let x1 = ox;
            let x2 = (x1 + pw).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                let xi = x as usize;
                if t.collump[xi] < 0 {
                    let mut c = rd32(p, 8 + 4 * (x - x1) as usize) as usize;
                    let base = t.colofs[xi] as usize;
                    while c < p.len() && p[c] != 0xff {
                        let len = p[c + 1] as i32;
                        let mut count = len;
                        let mut pos = oy + p[c] as i32;
                        let src = c + 3;
                        if pos < 0 { count += pos; pos = 0; }
                        if pos + count > t.height { count = t.height - pos; }
                        if count > 0 {
                            for k in 0..count as usize {
                                if base + pos as usize + k < block.len() && src + k < p.len() {
                                    block[base + pos as usize + k] = p[src + k];
                                }
                            }
                        }
                        c += len as usize + 4;
                    }
                }
                x += 1;
            }
        }
        let n = (block.len() + 7) & !7;
        let mut ext = block.clone();
        ext.resize(n + 64, 0);
        ext[n..n + 4].copy_from_slice(&((n as u32) + 40).to_le_bytes());
        ext[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
        ext[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
        t.composite_ext = std::rc::Rc::new(ext);
        t.composite = block;
    }

    pub fn check_texture_num(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') { return 0; }
        let n = name_from_bytes(name);
        self.texture_map.get(&n).map(|&i| i as i32).unwrap_or(-1)
    }
    pub fn texture_num(&self, name: &[u8]) -> i32 {
        let i = self.check_texture_num(name);
        if i == -1 { fatal(&format!("R_TextureNumForName: {} not found", name_str(&name_from_bytes(name)))); }
        i
    }
    pub fn texture_num_str(&self, s: &str) -> i32 { self.texture_num(s.as_bytes()) }

    fn init_flats(&mut self) {
        self.firstflat = self.wad.get_num("F_START") as i32 + 1;
        let last = self.wad.get_num("F_END") as i32 - 1;
        self.numflats = last - self.firstflat + 1;
        self.flattranslation = (0..self.numflats.max(0)).collect();
    }

    pub fn flat_num_for_name(&self, name: &str) -> i32 {
        match self.wad.check_num(name) {
            Some(i) => i as i32 - self.firstflat,
            None => fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }
    pub fn flat_num_for_name8(&self, n: &[u8; 8]) -> i32 {
        match self.wad.check_num8(n) {
            Some(i) => i as i32 - self.firstflat,
            None => fatal(&format!("R_FlatNumForName: {} not found", name_str(n))),
        }
    }

    fn init_sprites(&mut self) {
        let first = self.wad.get_num("S_START") as i32 + 1;
        let last = self.wad.get_num("S_END") as i32 - 1;
        self.firstspritelump = first;
        self.numspritelumps = last - first + 1;
        self.spritewidth.clear();
        self.spriteoffset.clear();
        self.spritetopoffset.clear();
        for l in first..=last {
            let p = self.wad.lump(l as usize);
            if p.len() >= 8 {
                self.spritewidth.push(rd16(p, 0) << 16);
                self.spriteoffset.push(rd16(p, 4) << 16);
                self.spritetopoffset.push(rd16(p, 6) << 16);
            } else {
                self.spritewidth.push(0);
                self.spriteoffset.push(0);
                self.spritetopoffset.push(0);
            }
        }
        let modified = self.wad_file_count > 1;
        let mut sprites = Vec::new();
        for sname in SPRNAMES.iter() {
            let sb = sname.as_bytes();
            let mut tmp: Vec<(i32, [i32; 8], [bool; 8])> = vec![(-1, [-1; 8], [false; 8]); 29];
            let mut maxframe: i32 = -1;
            for l in first..=last {
                let ln = self.wad.lumps[l as usize].name;
                if ln[..4].iter().zip(sb.iter()).all(|(a, b)| a.to_ascii_uppercase() == b.to_ascii_uppercase()) {
                    let frame = ln[4].wrapping_sub(b'A') as u32;
                    let rot = ln[5].wrapping_sub(b'0') as u32;
                    let patched = if modified { self.wad.check_num8(&ln).unwrap() as i32 } else { l };
                    install(&mut tmp, &mut maxframe, patched - first, frame, rot, false, sname);
                    if ln[6] != 0 {
                        let frame = ln[6].wrapping_sub(b'A') as u32;
                        let rot = ln[7].wrapping_sub(b'0') as u32;
                        install(&mut tmp, &mut maxframe, l - first, frame, rot, true, sname);
                    }
                }
            }
            let mut def = SpriteDef::default();
            if maxframe >= 0 {
                for f in 0..=maxframe as usize {
                    match tmp[f].0 {
                        -1 => fatal(&format!("R_InitSprites: No patches found for {} frame {}", sname, (f as u8 + b'A') as char)),
                        0 => {}
                        _ => {
                            for r in 0..8 {
                                if tmp[f].1[r] == -1 {
                                    fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", sname, (f as u8 + b'A') as char));
                                }
                            }
                        }
                    }
                    def.frames.push(SpriteFrame { rotate: tmp[f].0 == 1, lump: tmp[f].1, flip: tmp[f].2 });
                }
            }
            sprites.push(def);
        }
        self.sprites = sprites;

        fn install(tmp: &mut Vec<(i32, [i32; 8], [bool; 8])>, maxframe: &mut i32, lump: i32, frame: u32, rot: u32, flip: bool, sname: &str) {
            if frame >= 29 || rot > 8 {
                fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
            }
            let f = frame as usize;
            if frame as i32 > *maxframe { *maxframe = frame as i32; }
            if rot == 0 {
                if tmp[f].0 == 0 { fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", sname, (f as u8 + b'A') as char)); }
                if tmp[f].0 == 1 { fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (f as u8 + b'A') as char)); }
                tmp[f].0 = 0;
                for r in 0..8 { tmp[f].1[r] = lump; tmp[f].2[r] = flip; }
                return;
            }
            if tmp[f].0 == 0 { fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sname, (f as u8 + b'A') as char)); }
            tmp[f].0 = 1;
            let r = (rot - 1) as usize;
            if tmp[f].1[r] != -1 { fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sname, (f as u8 + b'A') as char, (r as u8 + b'1') as char)); }
            tmp[f].1[r] = lump;
            tmp[f].2[r] = flip;
        }
    }

    fn init_switches(&mut self) {
        let episode = match self.mode { GameMode::Shareware => 1, GameMode::Registered | GameMode::Retail => 2, GameMode::Commercial => 3 };
        self.switchlist.clear();
        for &(off, on, g) in SWITCHES.iter() {
            if g <= episode {
                let a = self.texture_num_str(off);
                let b = self.texture_num_str(on);
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.numswitches = self.switchlist.len() / 2;
    }

    fn init_anims(&mut self) {
        self.anims.clear();
        for &(istex, start, end, _speed) in ANIMDEFS.iter() {
            if istex {
                if self.check_texture_num(start.as_bytes()) == -1 { continue; }
                let pic = self.texture_num_str(end);
                let base = self.texture_num_str(start);
                let n = pic - base + 1;
                if n < 2 { fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end)); }
                self.anims.push((true, pic, base, n));
            } else {
                if self.wad.check_num(start).is_none() { continue; }
                let pic = self.flat_num_for_name(end);
                let base = self.flat_num_for_name(start);
                let n = pic - base + 1;
                if n < 2 { fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end)); }
                self.anims.push((false, pic, base, n));
            }
        }
    }

    /// Animated textures and flats (08 §11.1).
    pub fn update_anims(&mut self) {
        for k in 0..self.anims.len() {
            let (istex, _pic, base, n) = self.anims[k];
            for i in base..base + n {
                let p = base + ((self.leveltime / 8 + i) % n);
                if istex {
                    if (i as usize) < self.texturetranslation.len() { self.texturetranslation[i as usize] = p; }
                } else if i >= 0 && (i as usize) < self.flattranslation.len() {
                    self.flattranslation[i as usize] = p;
                }
            }
        }
    }
}

pub fn _unused(_: &Seg) {}
