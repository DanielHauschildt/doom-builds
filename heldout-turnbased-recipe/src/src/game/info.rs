//! Mutable copies of the data tables, texts and cheat codes, and the patch reader (chapter 15).

use super::data::*;
use std::collections::HashMap;

pub struct Info {
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weapons: Vec<WeaponInfo>,
    /// key -> current text
    pub texts: HashMap<&'static str, String>,
    pub bg_names: HashMap<String, String>,
    pub cheats: HashMap<&'static str, Vec<u8>>,
    pub initial_health: i32,
    pub initial_bullets: i32,
}

pub const CHEAT_NAMES: [(&str, &str); 17] = [
    ("Change music", "idmus"),
    ("Chainsaw", "idchoppers"),
    ("God mode", "iddqd"),
    ("Ammo & Keys", "idkfa"),
    ("Ammo", "idfa"),
    ("No Clipping 1", "idspispopd"),
    ("No Clipping 2", "idclip"),
    ("Invincibility", "idbeholdv"),
    ("Berserk", "idbeholds"),
    ("Invisibility", "idbeholdi"),
    ("Radiation Suit", "idbeholdr"),
    ("Auto-map", "idbeholda"),
    ("Lite-Amp Goggles", "idbeholdl"),
    ("BEHOLD menu", "idbehold"),
    ("Level Warp", "idclev"),
    ("Player Position", "idmypos"),
    ("Map cheat", "iddt"),
];

impl Info {
    pub fn new() -> Info {
        let mut texts = HashMap::new();
        for (k, _, t) in TEXTS.iter() {
            texts.insert(*k, t.to_string());
        }
        let mut cheats = HashMap::new();
        for (_, c) in CHEAT_NAMES.iter() {
            cheats.insert(*c, c.as_bytes().to_vec());
        }
        Info {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weapons: WEAPONINFO.to_vec(),
            texts,
            bg_names: HashMap::new(),
            cheats,
            initial_health: 100,
            initial_bullets: 50,
        }
    }

    pub fn text(&self, key: &str) -> &str {
        match self.texts.get(key) {
            Some(s) => s.as_str(),
            None => "",
        }
    }

    /// Applies a DEHACKED patch (chapter 15).
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        // Split into lines, drop zero bytes, handle CR before LF.
        let raw: Vec<u8> = data.iter().cloned().filter(|&b| b != 0).collect();
        let mut lines: Vec<String> = Vec::new();
        for l in raw.split(|&b| b == b'\n') {
            let mut l = l.to_vec();
            if l.last() == Some(&b'\r') {
                l.pop();
            }
            lines.push(l.iter().map(|&c| c as char).collect());
        }
        if lines.is_empty() {
            return;
        }
        let first = lines[0].as_str();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            return;
        }
        let mut extended = false;
        #[derive(PartialEq, Clone, Copy)]
        enum Block {
            None,
            Frame(i32, bool),
            Strings,
            Cheat,
            Skip,
        }
        let mut block = Block::None;
        let mut i = 1;
        while i < lines.len() {
            let mut line = lines[i].clone();
            i += 1;
            // Backslash handling inside a text block.
            if block == Block::Strings {
                let mut out = String::new();
                loop {
                    let chars: Vec<char> = line.chars().collect();
                    let mut j = 0;
                    let mut joined = false;
                    while j < chars.len() {
                        let c = chars[j];
                        if c == '\\' {
                            if j + 1 >= chars.len() {
                                joined = true;
                                break;
                            }
                            let n = chars[j + 1];
                            if n == 'n' {
                                out.push('\n');
                            } else {
                                out.push(n);
                            }
                            j += 2;
                            continue;
                        }
                        out.push(c);
                        j += 1;
                    }
                    if joined && i < lines.len() {
                        line = lines[i].trim_start().to_string();
                        i += 1;
                        continue;
                    }
                    break;
                }
                line = out;
            }
            let t = line.trim_start();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if t.trim().is_empty() {
                block = Block::None;
                continue;
            }
            if block == Block::None {
                let word = t.split_whitespace().next().unwrap_or("");
                let lw = word.to_ascii_lowercase();
                if lw == "frame" {
                    let exact = word == "Frame";
                    let num = t[word.len()..].trim().split_whitespace().next().and_then(|s| s.parse::<i32>().ok());
                    match num {
                        Some(n) if (0..=966).contains(&n) && exact => block = Block::Frame(n, true),
                        _ => block = Block::Frame(0, false),
                    }
                } else if word == "[STRINGS]" || lw == "[strings]" {
                    if extended {
                        block = Block::Strings;
                    }
                } else if lw == "cheat" {
                    block = Block::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                    block = Block::Skip;
                }
                continue;
            }
            let (name, value) = match t.find('=') {
                Some(p) => (t[..p].trim().to_string(), t[p + 1..].trim().to_string()),
                None => continue,
            };
            match block {
                Block::Frame(n, valid) => {
                    if !valid {
                        continue;
                    }
                    let v = parse_int(&value);
                    let ln = name.to_ascii_lowercase();
                    if n == 966 {
                        let w = &mut self.weapons[0];
                        match ln.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => return,
                        }
                        continue;
                    }
                    let s = &mut self.states[n as usize];
                    match ln.as_str() {
                        "sprite number" => s.sprite = v,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v,
                        "unknown 1" => s.misc1 = v,
                        "unknown 2" => s.misc2 = v,
                        _ => {}
                    }
                }
                Block::Strings => self.set_text(&name, &value),
                Block::Cheat => {
                    if nocheats {
                        continue;
                    }
                    let ln = name.to_ascii_lowercase();
                    for (cn, orig) in CHEAT_NAMES.iter() {
                        if cn.to_ascii_lowercase() == ln {
                            let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                            code.truncate(orig.len());
                            self.cheats.insert(orig, code);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn set_text(&mut self, name: &str, value: &str) {
        let bgs = ["BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30", "BGFLAT15", "BGFLAT31", "BGCASTCALL"];
        if bgs.contains(&name) {
            self.bg_names.insert(name.to_string(), value.to_string());
            return;
        }
        if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") || name == "D_CDROM" {
            return;
        }
        let mut orig: Option<&str> = None;
        for (_, p, t) in TEXTS.iter() {
            if *p == name {
                orig = Some(t);
            }
        }
        let orig = match orig {
            Some(o) => o,
            None => return,
        };
        let mut v = value.to_string();
        if name == "QSPROMPT" || name == "QLPROMPT" {
            // Exactly one %s and no other marker, otherwise the English text stays.
            let count_pct = v.matches('%').count();
            let count_s = v.matches("%s").count();
            if count_pct > count_s || count_s > 1 {
                return;
            }
            if count_s == 0 {
                v.push_str("");
            }
        }
        for (k, _, t) in TEXTS.iter() {
            if *t == orig && *k != "empty slot" && !k.starts_with("chat macro") && *k != "startup CD-ROM" {
                self.texts.insert(k, v.clone());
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
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}
