//! Runtime copies of the data tables, which a patch (chapter 15) may change.
use crate::data::*;
use std::collections::HashMap;

pub const CHEAT_NAMES: [(&str, &str); 17] = [
    ("change music", "idmus"),
    ("chainsaw", "idchoppers"),
    ("god mode", "iddqd"),
    ("ammo & keys", "idkfa"),
    ("ammo", "idfa"),
    ("no clipping 1", "idspispopd"),
    ("no clipping 2", "idclip"),
    ("invincibility", "idbeholdv"),
    ("berserk", "idbeholds"),
    ("invisibility", "idbeholdi"),
    ("radiation suit", "idbeholdr"),
    ("auto-map", "idbeholda"),
    ("lite-amp goggles", "idbeholdl"),
    ("behold menu", "idbehold"),
    ("level warp", "idclev"),
    ("player position", "idmypos"),
    ("map cheat", "iddt"),
];

pub struct Defs {
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weapons: Vec<WeaponInfo>,
    pub texts: HashMap<&'static str, String>,
    pub cheats: Vec<Vec<u8>>, // same order as CHEAT_NAMES
    pub bgflats: HashMap<String, String>,
}

impl Defs {
    pub fn new() -> Defs {
        let mut texts = HashMap::new();
        for (k, v, _) in TEXTS.iter() {
            texts.insert(*k, v.to_string());
        }
        Defs {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weapons: WEAPONINFO.to_vec(),
            texts,
            cheats: CHEAT_NAMES.iter().map(|(_, c)| c.as_bytes().to_vec()).collect(),
            bgflats: HashMap::new(),
        }
    }
    pub fn text(&self, key: &str) -> &str {
        match self.texts.get(key) {
            Some(s) => s.as_str(),
            None => panic!("unknown text key {}", key),
        }
    }
    pub fn bgflat(&self, name: &str, default: &str) -> String {
        self.bgflats.get(name).cloned().unwrap_or_else(|| default.to_string())
    }

    /// Applies a DEHACKED patch (chapter 15).
    pub fn apply_dehacked(&mut self, raw: &[u8], nocheats: bool) {
        // Split into lines, dropping zero bytes and CR before LF, joining backslash continuations.
        let text: Vec<u8> = raw.iter().copied().filter(|&b| b != 0).collect();
        let mut lines: Vec<String> = Vec::new();
        for l in text.split(|&b| b == b'\n') {
            let mut l = l.to_vec();
            if l.last() == Some(&b'\r') {
                l.pop();
            }
            lines.push(l.iter().map(|&b| b as char).collect());
        }
        if lines.is_empty() {
            return;
        }
        let first = lines[0].as_str();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            return;
        }
        let mut allow_ext = false;
        #[derive(PartialEq)]
        enum Block {
            None,
            Frame(Option<usize>),
            Strings,
            Cheat,
            Skip,
        }
        let mut block = Block::None;
        let mut text_patches: Vec<(String, String)> = Vec::new();
        let mut i = 1;
        while i < lines.len() {
            let mut line = lines[i].clone();
            i += 1;
            // backslash processing for text blocks: join lines ending with a backslash
            if block == Block::Strings {
                while line.ends_with('\\') && i < lines.len() {
                    line.pop();
                    let next = lines[i].trim_start().to_string();
                    i += 1;
                    line.push_str(&next);
                    // A "\\" pair at the end would be ambiguous; ignore.
                }
            }
            let t = line.trim_start();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    allow_ext = true;
                }
                continue;
            }
            if t.trim().is_empty() {
                block = Block::None;
                continue;
            }
            if block != Block::None {
                let Some(eq) = t.find('=') else { continue };
                let name = t[..eq].trim();
                let value = t[eq + 1..].trim();
                match &block {
                    Block::Frame(Some(n)) => {
                        let v = parse_int(value);
                        let n = *n;
                        let lname = name.to_ascii_lowercase();
                        if n == 966 {
                            let w = &mut self.weapons[0];
                            match lname.as_str() {
                                "duration" => w.ammo = v,
                                "codep frame" => w.upstate = v,
                                "next frame" => w.downstate = v,
                                "unknown 1" => w.readystate = v,
                                "unknown 2" => w.atkstate = v,
                                _ => return, // an error ends reading the patch
                            }
                        } else {
                            let s = &mut self.states[n];
                            match lname.as_str() {
                                "sprite number" => s.sprite = v,
                                "sprite subnumber" => s.frame = v,
                                "duration" => s.tics = v,
                                "next frame" => s.next = v,
                                "unknown 1" => s.misc1 = v,
                                "unknown 2" => s.misc2 = v,
                                _ => {}
                            }
                        }
                    }
                    Block::Strings => {
                        text_patches.push((name.to_string(), unescape(value)));
                    }
                    Block::Cheat => {
                        if nocheats {
                            continue;
                        }
                        let lname = name.to_ascii_lowercase();
                        if let Some(ci) = CHEAT_NAMES.iter().position(|(n, _)| *n == lname) {
                            let orig = CHEAT_NAMES[ci].1.len();
                            let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                            code.truncate(orig);
                            self.cheats[ci] = code;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            // possible heading
            let first_word = t.split_whitespace().next().unwrap_or("");
            let lw = first_word.to_ascii_lowercase();
            if lw == "frame" {
                if first_word == "Frame" {
                    let num = t.split_whitespace().nth(1).and_then(|s| s.parse::<i64>().ok());
                    block = Block::Frame(num.filter(|&n| (0..=966).contains(&n)).map(|n| n as usize));
                } else {
                    block = Block::Frame(None);
                }
            } else if first_word == "[STRINGS]" || lw == "[strings]" {
                if allow_ext {
                    block = Block::Strings;
                }
            } else if lw == "cheat" {
                block = Block::Cheat;
            } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                block = Block::Skip;
            }
        }
        // apply texts
        let mut bypatch: HashMap<String, String> = HashMap::new();
        for (n, v) in text_patches {
            bypatch.insert(n, v);
        }
        for (pname, value) in bypatch.iter() {
            if pname.starts_with("BGFLAT") || pname == "BGCASTCALL" {
                self.bgflats.insert(pname.clone(), value.clone());
                continue;
            }
            if pname == "EMPTYSTRING" || pname.starts_with("HUSTR_CHATMACRO") {
                continue;
            }
            let Some((key, orig, _)) = TEXTS.iter().find(|(_, _, p)| p == pname) else { continue };
            if *key == "startup CD-ROM" {
                continue;
            }
            let mut value = value.clone();
            if *key == "ask quicksave" || *key == "ask quickload" {
                let n = value.matches('%').count();
                let ns = value.matches("%s").count();
                if ns > 1 || n > ns {
                    continue;
                }
                if ns == 0 {
                    value = value.clone();
                }
            }
            for (k2, o2, _) in TEXTS.iter() {
                if o2 == orig && *k2 != "empty slot" && *k2 != "startup CD-ROM" && !k2.starts_with("chat macro") {
                    self.texts.insert(k2, value.clone());
                }
            }
        }
    }
}

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as i64;
        if v > 1 << 40 {
            break;
        }
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}
