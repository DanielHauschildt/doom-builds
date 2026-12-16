//! Texture/flat names, DEHACKED (ch. 15), switch list & animations init (ch. 08 §12-13).
use crate::game::*;
use crate::tables::*;
use crate::wad::{name_str, rd16, rd32};

impl Game {
    pub fn init_data(&mut self) {
        // PNAMES
        let pn = self.wad.by_name("PNAMES").to_vec();
        let n = rd32(&pn, 0) as usize;
        let patchlookup: Vec<i32> = (0..n)
            .map(|i| {
                let nm = name_str(&pn[4 + i * 8..12 + i * 8]);
                self.wad.check_num(&nm).map(|x| x as i32).unwrap_or(-1)
            })
            .collect();
        let mut texs = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            let Some(ln) = self.wad.check_num(lname) else { continue };
            let d = self.wad.data(ln).to_vec();
            let num = rd32(&d, 0) as usize;
            for i in 0..num {
                let ofs = rd32(&d, 4 + i * 4) as usize;
                let mut name = [0u8; 8];
                name.copy_from_slice(&d[ofs..ofs + 8]);
                let width = rd16(&d, ofs + 12);
                let height = rd16(&d, ofs + 14);
                let pc = rd16(&d, ofs + 20) as usize;
                let mut patches = Vec::new();
                for p in 0..pc {
                    let o = ofs + 22 + p * 10;
                    let idx = rd16(&d, o + 4) as usize;
                    patches.push((rd16(&d, o), rd16(&d, o + 2), *patchlookup.get(idx).unwrap_or(&-1)));
                }
                texs.push(Texture { name, width, height, patches });
            }
        }
        self.textureheight = texs.iter().map(|t| t.height << 16).collect();
        self.texturetranslation = (0..=texs.len() as i32).collect();
        self.textures = texs;
        let f0 = self.wad.get_num("F_START") + 1;
        let f1 = self.wad.get_num("F_END") - 1;
        self.firstflat = f0;
        self.numflats = f1 - f0 + 1;
        self.flattranslation = (0..=self.numflats as i32).collect();
    }

    pub fn check_texture_num(&self, name: &[u8]) -> i32 {
        if name[0] == b'-' {
            return 0;
        }
        let key = name_str(name).to_ascii_uppercase();
        let key = &key[..key.len().min(8)];
        for (i, t) in self.textures.iter().enumerate() {
            if name_str(&t.name).to_ascii_uppercase() == key {
                return i as i32;
            }
        }
        -1
    }
    pub fn texture_num_for_name(&self, name: &[u8]) -> i32 {
        let r = self.check_texture_num(name);
        if r == -1 {
            panic!("R_TextureNumForName: {} not found", name_str(name));
        }
        r
    }
    pub fn texture_num(&self, name: &str) -> i32 {
        self.texture_num_for_name(name.as_bytes())
    }
    pub fn flat_num_for_name(&self, name: &[u8]) -> i32 {
        let n = name_str(name);
        match self.wad.check_num(&n) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => panic!("R_FlatNumForName: {} not found", n),
        }
    }
    pub fn flat_num(&self, name: &str) -> i32 {
        self.flat_num_for_name(name.as_bytes())
    }

    pub fn init_switch_list(&mut self) {
        let cutoff = match self.gamemode {
            GameMode::Commercial => 3,
            GameMode::Registered | GameMode::Retail => 2,
            _ => 1,
        };
        self.switchlist.clear();
        for &(n1, n2, ep) in SWITCHES.iter() {
            if ep <= cutoff && ep > 0 {
                let a = self.texture_num(n1);
                let b = self.texture_num(n2);
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for &(istex, end, start, speed) in ANIMDEFS.iter() {
            let (picnum, basepic);
            if istex {
                if self.check_texture_num(start.as_bytes()) == -1 {
                    continue;
                }
                picnum = self.texture_num(end);
                basepic = self.texture_num(start);
            } else {
                if self.wad.check_num(start).is_none() {
                    continue;
                }
                picnum = self.flat_num(end);
                basepic = self.flat_num(start);
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                panic!("P_InitPicAnims: bad cycle from {} to {}", start, end);
            }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics, speed });
        }
    }

    pub fn init_strings(&mut self) {}

    /// Apply the IWAD DEHACKED lump (chapter 15 subset).
    pub fn apply_dehacked(&mut self) {
        if std::env::args().any(|a| a == "-nodeh") {
            return;
        }
        let Some(n) = self.wad.check_num("DEHACKED") else { return };
        let text: String = self.wad.data(n).iter().map(|&b| b as char).collect();
        let lines: Vec<&str> = text.lines().collect();
        #[derive(PartialEq)]
        enum Blk {
            None,
            Frame(usize),
            Pars,
            Strings,
            Other,
        }
        let mut blk = Blk::None;
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].trim();
            i += 1;
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let lower = line.to_ascii_lowercase();
            let words: Vec<&str> = line.split_whitespace().collect();
            if lower.starts_with("frame ") && words.len() == 2 && words[1].parse::<usize>().is_ok() {
                blk = Blk::Frame(words[1].parse().unwrap());
                continue;
            }
            if lower == "[pars]" {
                blk = Blk::Pars;
                continue;
            }
            if lower == "[strings]" {
                blk = Blk::Strings;
                continue;
            }
            if !line.contains('=') && !matches!(blk, Blk::Pars | Blk::Strings)
                || (line.starts_with('[') && line.ends_with(']'))
            {
                // other header
                if words.len() >= 1
                    && ["thing", "sound", "sprite", "ammo", "weapon", "pointer", "cheat", "misc", "text", "frame"]
                        .contains(&words[0].to_ascii_lowercase().as_str())
                {
                    blk = Blk::Other;
                }
                continue;
            }
            match blk {
                Blk::Frame(f) => {
                    if let Some((k, v)) = line.split_once('=') {
                        let k = k.trim().to_ascii_lowercase();
                        let Ok(v) = v.trim().parse::<i64>() else { continue };
                        if f >= self.states.len() {
                            continue;
                        }
                        let st = &mut self.states[f];
                        match k.as_str() {
                            "sprite number" => st.sprite = v as i32,
                            "sprite subnumber" => st.frame = v as i32,
                            "duration" => st.tics = v as i32,
                            "next frame" => st.nextstate = v as usize,
                            "unknown 1" => st.misc1 = v as i32,
                            "unknown 2" => st.misc2 = v as i32,
                            _ => {}
                        }
                    }
                }
                Blk::Pars => {
                    let l = line.split('#').next().unwrap();
                    let w: Vec<i32> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
                    if l.to_ascii_lowercase().starts_with("par") {
                        if w.len() == 3 {
                            if (1..=3).contains(&w[0]) && (1..=9).contains(&w[1]) {
                                self.pars[w[0] as usize][w[1] as usize] = w[2];
                            }
                        } else if w.len() == 2 && (1..=32).contains(&w[0]) {
                            self.cpars[w[0] as usize - 1] = w[1];
                        }
                    }
                }
                Blk::Strings => {
                    if let Some((k, v)) = line.split_once('=') {
                        let mut val = v.trim_start().to_string();
                        while val.ends_with('\\') && i < lines.len() {
                            val.pop();
                            val.push_str(lines[i].trim());
                            i += 1;
                        }
                        let val = val.replace("\\n", "\n");
                        self.strings.insert(k.trim().to_string(), val);
                    }
                }
                _ => {}
            }
        }
    }
}
