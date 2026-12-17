//! Mutable copies of the data tables, game identification, and the DEHACKED subset (chapter 15, 16).
use crate::data::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Version {
    V12,
    V15,
    V1666,
    V17,
    V18,
    V19,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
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

#[derive(Clone)]
pub struct Info {
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weapons: Vec<WeaponInfo>,
    /// key -> text
    pub texts: HashMap<&'static str, String>,
    /// cheat codes by name (index in CHEAT_NAMES)
    pub cheats: Vec<Vec<u8>>,
    pub bgflats: HashMap<String, String>,
    pub initial_health: i32,
    pub initial_bullets: i32,
}

impl Info {
    pub fn new() -> Info {
        let mut texts = HashMap::new();
        for (k, _, t) in TEXTS.iter() {
            texts.insert(*k, t.to_string());
        }
        Info {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weapons: WEAPONINFO.to_vec(),
            texts,
            cheats: CHEAT_NAMES.iter().map(|(_, c)| c.as_bytes().to_vec()).collect(),
            bgflats: HashMap::new(),
            initial_health: 100,
            initial_bullets: 50,
        }
    }
    pub fn text(&self, key: &str) -> &str {
        match self.texts.get(key) {
            Some(s) => s.as_str(),
            None => panic!("unknown text {}", key),
        }
    }

    /// Applies a DEHACKED patch (chapter 15).
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        // split lines, drop \0 and trailing \r, then join backslash continuations
        let mut raw: Vec<String> = Vec::new();
        let mut cur = Vec::new();
        for &b in data {
            if b == 0 {
                continue;
            }
            if b == b'\n' {
                if cur.last() == Some(&b'\r') {
                    cur.pop();
                }
                raw.push(cur.iter().map(|&c| c as char).collect());
                cur.clear();
            } else {
                cur.push(b);
            }
        }
        if !cur.is_empty() {
            if cur.last() == Some(&b'\r') {
                cur.pop();
            }
            raw.push(cur.iter().map(|&c| c as char).collect());
        }
        if raw.is_empty() {
            return;
        }
        let first = raw[0].clone();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            return;
        }
        #[derive(PartialEq)]
        enum Block {
            None,
            Frame(Option<usize>),
            Strings,
            Cheat,
            Skip,
        }
        let mut block = Block::None;
        let mut ext_strings = false;
        let mut i = 1;
        while i < raw.len() {
            // backslash processing: build the logical line
            let mut line = String::new();
            let mut l = raw[i].clone();
            i += 1;
            loop {
                let mut out = String::new();
                let chars: Vec<char> = l.chars().collect();
                let mut k = 0;
                let mut joined = false;
                while k < chars.len() {
                    if chars[k] == '\\' {
                        if k + 1 == chars.len() {
                            joined = true;
                            k += 1;
                            break;
                        }
                        let c = chars[k + 1];
                        if c == 'n' {
                            out.push('\n');
                        } else {
                            out.push(c);
                        }
                        k += 2;
                    } else {
                        out.push(chars[k]);
                        k += 1;
                    }
                }
                line.push_str(&out);
                if joined && i < raw.len() {
                    l = raw[i].trim_start().to_string();
                    i += 1;
                    continue;
                }
                break;
            }
            let t = line.trim_start();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    ext_strings = true;
                }
                continue;
            }
            if t.is_empty() {
                block = Block::None;
                continue;
            }
            if block == Block::None {
                let word = t.split_whitespace().next().unwrap_or("");
                let lw = word.to_ascii_lowercase();
                if lw == "frame" {
                    let num = t.split_whitespace().nth(1).and_then(|s| s.parse::<i64>().ok());
                    let ok = word == "Frame" && matches!(num, Some(n) if (0..NUMSTATES as i64).contains(&n));
                    block = Block::Frame(if ok { Some(num.unwrap() as usize) } else { None });
                } else if word == "[STRINGS]" {
                    if ext_strings {
                        block = Block::Strings;
                    }
                } else if lw == "cheat" {
                    block = Block::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                    block = Block::Skip;
                }
                continue;
            }
            let Some(eq) = t.find('=') else { continue };
            let name = t[..eq].trim();
            let value = t[eq + 1..].trim();
            match &block {
                Block::Frame(Some(n)) => {
                    let v = parse_int(value);
                    let ln = name.to_ascii_lowercase();
                    if *n == NUMSTATES - 1 {
                        // original mistake: changes the fist weapon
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
                    let s = &mut self.states[*n];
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
                Block::Strings => {
                    if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
                        continue;
                    }
                    if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
                        self.bgflats.insert(name.to_string(), value.to_string());
                        continue;
                    }
                    // find the English text of this patch name
                    let orig: Vec<&'static str> = TEXTS.iter().filter(|(_, p, _)| *p == Some(name)).map(|(_, _, t)| *t).collect();
                    if orig.is_empty() {
                        continue;
                    }
                    if name == "QSPROMPT" || name == "QLPROMPT" {
                        let cnt = value.matches('%').count();
                        let cnt_s = value.matches("%s").count();
                        if cnt_s > 1 || cnt != cnt_s {
                            continue;
                        }
                    }
                    for o in orig {
                        for (k, _, t) in TEXTS.iter() {
                            if *t == o && *k != "startup CD-ROM" && *k != "empty slot" && !k.starts_with("chat macro") {
                                self.texts.insert(*k, value.to_string());
                            }
                        }
                    }
                }
                Block::Cheat => {
                    if nocheats {
                        continue;
                    }
                    let ln = name.to_ascii_lowercase();
                    if let Some(idx) = CHEAT_NAMES.iter().position(|(n, _)| n.to_ascii_lowercase() == ln) {
                        let orig_len = CHEAT_NAMES[idx].1.len();
                        let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                        code.truncate(orig_len);
                        let two_digit = idx == 0 || idx == 14;
                        if two_digit && code.len() < orig_len {
                            code = vec![0xff; 64]; // never works
                        }
                        self.cheats[idx] = code;
                    }
                }
                _ => {}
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

/// Finds a state's index by its label prefix in data (helper for code readability).
pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
