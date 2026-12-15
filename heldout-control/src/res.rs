//! Static game data derived from the WAD: textures, flats, DEHACKED patches.
use crate::info::*;
use crate::wad::*;
use std::collections::HashMap;

pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub lump: usize,
}

pub struct Texture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

pub struct Res {
    pub wad: Wad,
    pub textures: Vec<Texture>,
    texindex: HashMap<String, i32>,
    pub firstflat: usize,
    pub numflats: usize,
    pub skyflat: i32,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub strings: HashMap<String, String>,
    pub pars: HashMap<(i32, i32), i32>,
    pub commercial: bool,
    /// The executable is "The Ultimate DOOM" (as opposed to DOOM II v1.9).
    pub ultimate: bool,
}

static DEFAULT_STRINGS: &[(&str, &str)] = &[
    ("GOTARMOR", "Picked up the armor."),
    ("GOTMEGA", "Picked up the MegaArmor!"),
    ("GOTHTHBONUS", "Picked up a health bonus."),
    ("GOTARMBONUS", "Picked up an armor bonus."),
    ("GOTSTIM", "Picked up a stimpack."),
    ("GOTMEDINEED", "Picked up a medikit that you REALLY need!"),
    ("GOTMEDIKIT", "Picked up a medikit."),
    ("GOTSUPER", "Supercharge!"),
    ("GOTBLUECARD", "Picked up a blue keycard."),
    ("GOTYELWCARD", "Picked up a yellow keycard."),
    ("GOTREDCARD", "Picked up a red keycard."),
    ("GOTBLUESKUL", "Picked up a blue skull key."),
    ("GOTYELWSKUL", "Picked up a yellow skull key."),
    ("GOTREDSKULL", "Picked up a red skull key."),
    ("GOTINVUL", "Invulnerability!"),
    ("GOTBERSERK", "Berserk!"),
    ("GOTINVIS", "Partial Invisibility"),
    ("GOTSUIT", "Radiation Shielding Suit"),
    ("GOTMAP", "Computer Area Map"),
    ("GOTVISOR", "Light Amplification Visor"),
    ("GOTMSPHERE", "MegaSphere!"),
    ("GOTCLIP", "Picked up a clip."),
    ("GOTCLIPBOX", "Picked up a box of bullets."),
    ("GOTROCKET", "Picked up a rocket."),
    ("GOTROCKBOX", "Picked up a box of rockets."),
    ("GOTCELL", "Picked up an energy cell."),
    ("GOTCELLBOX", "Picked up an energy cell pack."),
    ("GOTSHELLS", "Picked up 4 shotgun shells."),
    ("GOTSHELLBOX", "Picked up a box of shotgun shells."),
    ("GOTBACKPACK", "Picked up a backpack full of ammo!"),
    ("GOTBFG9000", "You got the BFG9000!  Oh, yes."),
    ("GOTCHAINGUN", "You got the chaingun!"),
    ("GOTCHAINSAW", "A chainsaw!  Find some meat!"),
    ("GOTLAUNCHER", "You got the rocket launcher!"),
    ("GOTPLASMA", "You got the plasma gun!"),
    ("GOTSHOTGUN", "You got the shotgun!"),
    ("GOTSHOTGUN2", "You got the super shotgun!"),
    ("PD_BLUEO", "You need a blue key to activate this object"),
    ("PD_REDO", "You need a red key to activate this object"),
    ("PD_YELLOWO", "You need a yellow key to activate this object"),
    ("PD_BLUEK", "You need a blue key to open this door"),
    ("PD_REDK", "You need a red key to open this door"),
    ("PD_YELLOWK", "You need a yellow key to open this door"),
];

impl Res {
    pub fn load(path: &str) -> Result<Res, String> {
        let wad = Wad::open(path)?;
        let commercial = wad.check("MAP01").is_some();
        let ultimate = !commercial && wad.check("E4M1").is_some();
        let firstflat = wad.check("F_START").ok_or("no F_START")? + 1;
        let lastflat = wad.check("F_END").ok_or("no F_END")?;
        let mut textures = Vec::new();
        let pn = wad.get("PNAMES");
        let pnames: Vec<Option<usize>> =
            (0..i32at(pn, 0) as usize).map(|i| wad.check(&name8(&pn[4 + i * 8..]))).collect();
        for t in ["TEXTURE1", "TEXTURE2"] {
            let Some(l) = wad.check(t) else { continue };
            let d = wad.lump(l);
            for i in 0..i32at(d, 0) as usize {
                let o = i32at(d, 4 + i * 4) as usize;
                let np = i16at(d, o + 20) as usize;
                let name = name8(&d[o..]);
                let mut patches = Vec::new();
                for p in 0..np {
                    let po = o + 22 + p * 10;
                    let pi = i16at(d, po + 4) as usize;
                    let lump = pnames[pi].ok_or_else(|| format!("R_InitTextures: missing patch in texture {name}"))?;
                    patches.push(TexPatch { originx: i16at(d, po), originy: i16at(d, po + 2), lump });
                }
                textures.push(Texture { name, width: i16at(d, o + 12), height: i16at(d, o + 14), patches });
            }
        }
        let mut texindex = HashMap::new();
        for (i, t) in textures.iter().enumerate() {
            texindex.entry(t.name.clone()).or_insert(i as i32); // first definition wins
        }
        let mut r = Res {
            wad,
            textures,
            texindex,
            firstflat,
            numflats: lastflat - firstflat,
            skyflat: 0,
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            strings: DEFAULT_STRINGS.iter().map(|&(a, b)| (a.to_string(), b.to_string())).collect(),
            pars: HashMap::new(),
            commercial,
            ultimate,
        };
        r.skyflat = r.flat_num("F_SKY1");
        if let Some(l) = r.wad.check("DEHACKED") {
            let text: String = r.wad.lump(l).iter().map(|&c| c as char).collect();
            r.dehacked(&text);
        }
        Ok(r)
    }

    pub fn check_texture(&self, name: &str) -> Option<i32> {
        if name.starts_with('-') {
            return Some(0);
        }
        self.texindex.get(&name.to_ascii_uppercase()).copied()
    }
    pub fn texture_num(&self, name: &str) -> i32 {
        self.check_texture(name).unwrap_or_else(|| panic!("R_TextureNumForName: {name} not found"))
    }
    pub fn check_flat(&self, name: &str) -> Option<i32> {
        self.wad.check(name).map(|l| l as i32 - self.firstflat as i32)
    }
    pub fn flat_num(&self, name: &str) -> i32 {
        self.check_flat(name).unwrap_or_else(|| panic!("R_FlatNumForName: {name} not found"))
    }

    fn dehacked(&mut self, text: &str) {
        let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
        #[derive(PartialEq)]
        enum Sec {
            None,
            Frame(usize),
            Thing(usize),
            Pointer(usize),
            Pars,
            Strings,
            Unsupported,
        }
        let mut sec = Sec::None;
        let mut i = 0;
        while i < lines.len() {
            let mut line = lines[i].trim_start().to_string();
            i += 1;
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                sec = match line.trim() {
                    "[PARS]" => Sec::Pars,
                    "[STRINGS]" => Sec::Strings,
                    _ => Sec::Unsupported,
                };
                continue;
            }
            let words: Vec<String> = line.split_whitespace().map(|s| s.to_string()).collect();
            let has_eq = line.contains('=');
            if !has_eq && words.len() >= 2 && sec != Sec::Strings {
                let n = words[1].parse::<usize>();
                match (words[0].as_str(), n) {
                    ("Frame", Ok(n)) if n < self.states.len() => { sec = Sec::Frame(n); continue }
                    ("Thing", Ok(n)) if (1..=self.mobjinfo.len()).contains(&n) => { sec = Sec::Thing(n - 1); continue }
                    ("Pointer", Ok(_)) => {
                        // "Pointer xxx (Frame yyy)"
                        let f = line.rsplit("Frame").next().and_then(|s| s.trim().trim_end_matches(')').parse().ok());
                        sec = f.map_or(Sec::Unsupported, Sec::Pointer);
                        continue;
                    }
                    ("Cheat" | "Sound" | "Sprite" | "Weapon" | "Ammo" | "Misc" | "Text", _) => {
                        sec = Sec::Unsupported;
                        if words[0] != "Cheat" {
                            eprintln!("DEHACKED: section '{}' is not supported", line);
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            match sec {
                Sec::Pars => {
                    let n: Vec<i32> =
                        words.iter().skip(1).take_while(|w| !w.starts_with('#')).filter_map(|w| w.parse().ok()).collect();
                    if words[0].eq_ignore_ascii_case("par") {
                        match n[..] {
                            [e, m, t] => { self.pars.insert((e, m), t); }
                            [m, t] => { self.pars.insert((1, m), t); }
                            _ => {}
                        }
                    }
                }
                Sec::Strings => {
                    if !has_eq && words.len() == 2 && words[0] == "Cheat" {
                        sec = Sec::Unsupported;
                        continue;
                    }
                    // a trailing backslash continues the value on the next line
                    while line.ends_with('\\') && i < lines.len() {
                        line.pop();
                        line.push_str(lines[i].trim_start());
                        i += 1;
                    }
                    if let Some((k, v)) = line.split_once('=') {
                        self.strings.insert(k.trim().to_string(), unescape(v.trim_start()));
                    }
                }
                Sec::Frame(n) => {
                    let Some((k, v)) = keyval(&line) else { continue };
                    let s = &mut self.states[n];
                    match k.as_str() {
                        "sprite number" => s.sprite = v,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v,
                        _ => eprintln!("DEHACKED: unknown frame field {k}"),
                    }
                }
                Sec::Pointer(n) => {
                    if let Some((k, v)) = keyval(&line) {
                        if k == "codep frame" {
                            self.states[n].action = STATES[v as usize].action;
                        }
                    }
                }
                Sec::Thing(n) => {
                    let Some((k, v)) = keyval(&line) else { continue };
                    let t = &mut self.mobjinfo[n];
                    match k.as_str() {
                        "id #" => t.doomednum = v,
                        "initial frame" => t.spawnstate = v,
                        "hit points" => t.spawnhealth = v,
                        "first moving frame" => t.seestate = v,
                        "alert sound" => t.seesound = v,
                        "reaction time" => t.reactiontime = v,
                        "attack sound" => t.attacksound = v,
                        "injury frame" => t.painstate = v,
                        "pain chance" => t.painchance = v,
                        "pain sound" => t.painsound = v,
                        "close attack frame" => t.meleestate = v,
                        "far attack frame" => t.missilestate = v,
                        "death frame" => t.deathstate = v,
                        "exploding frame" => t.xdeathstate = v,
                        "death sound" => t.deathsound = v,
                        "speed" => t.speed = v,
                        "width" => t.radius = v,
                        "height" => t.height = v,
                        "mass" => t.mass = v,
                        "missile damage" => t.damage = v,
                        "action sound" => t.activesound = v,
                        "bits" => t.flags = v,
                        "respawn frame" => t.raisestate = v,
                        _ => eprintln!("DEHACKED: unknown thing field {k}"),
                    }
                }
                Sec::None | Sec::Unsupported => {}
            }
        }
    }
}

fn keyval(line: &str) -> Option<(String, i32)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim().to_ascii_lowercase(), v.split_whitespace().next()?.parse().ok()?))
}

fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => o.push('\n'),
                Some(c) => o.push(c),
                None => {}
            }
        } else {
            o.push(c);
        }
    }
    o
}
