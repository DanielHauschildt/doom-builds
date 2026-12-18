//! Mutable game tables (states, types, weapons, texts, cheats) and the DEHACKED subset (chapter 15).
use crate::data::tables::*;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Info {
    pub states: Vec<StateDef>,
    pub things: Vec<ThingDef>,
    pub weapons: Vec<WeaponDef>,
    pub texts: HashMap<String, String>,
    pub bgflats: HashMap<String, String>,
    pub cheats: HashMap<String, Vec<u8>>,
}

pub const CHEAT_NAMES: [(&str, &str); 17] = [
    ("Change music", "idmus"), ("Chainsaw", "idchoppers"), ("God mode", "iddqd"), ("Ammo & Keys", "idkfa"),
    ("Ammo", "idfa"), ("No Clipping 1", "idspispopd"), ("No Clipping 2", "idclip"), ("Invincibility", "idbeholdv"),
    ("Berserk", "idbeholds"), ("Invisibility", "idbeholdi"), ("Radiation Suit", "idbeholdr"), ("Auto-map", "idbeholda"),
    ("Lite-Amp Goggles", "idbeholdl"), ("BEHOLD menu", "idbehold"), ("Level Warp", "idclev"), ("Player Position", "idmypos"),
    ("Map cheat", "iddt"),
];

impl Info {
    pub fn new() -> Info {
        let mut texts = HashMap::new();
        for (k, t, _) in TEXTS.iter() { texts.insert(k.to_string(), t.to_string()); }
        let mut cheats = HashMap::new();
        for (n, c) in CHEAT_NAMES.iter() { cheats.insert(n.to_string(), c.as_bytes().to_vec()); }
        Info { states: STATES_INIT.to_vec(), things: THINGS_INIT.to_vec(), weapons: WEAPONS_INIT.to_vec(), texts, bgflats: HashMap::new(), cheats }
    }
    pub fn text(&self, key: &str) -> &str {
        match self.texts.get(key) { Some(s) => s, None => { eprintln!("missing text {}", key); "" } }
    }
    pub fn cheat(&self, name: &str) -> &[u8] { &self.cheats[name] }

    /// Apply a DEHACKED patch (chapter 15).
    pub fn apply_deh(&mut self, data: &[u8], nocheats: bool) {
        let raw: Vec<u8> = data.iter().copied().filter(|&b| b != 0).collect();
        let text = String::from_utf8_lossy(&raw).to_string();
        let mut lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if lines.last().map(|l| l.is_empty()).unwrap_or(false) { lines.pop(); }
        if lines.is_empty() { return; }
        let first = lines[0].as_str();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" { return; }
        // Backslash handling for joined lines (done before looking at lines).
        let mut joined: Vec<String> = Vec::new();
        let mut i = 1;
        while i < lines.len() {
            let mut cur = lines[i].clone();
            while cur.ends_with('\\') && i + 1 < lines.len() {
                cur.pop();
                i += 1;
                cur.push_str(lines[i].trim_start());
            }
            joined.push(cur);
            i += 1;
        }
        #[derive(PartialEq)]
        enum B { None, Frame(Option<usize>), Strings, Cheat, Skip }
        let mut block = B::None;
        let mut ext = false;
        for line in joined.iter() {
            let l = line.trim_start();
            if l.starts_with('#') {
                if l.contains("*allow-extended-strings*") { ext = true; }
                continue;
            }
            if l.trim().is_empty() { block = B::None; continue; }
            if block == B::None {
                let w = l.split_whitespace().next().unwrap_or("");
                let lw = w.to_ascii_lowercase();
                if lw == "frame" {
                    let n = l.split_whitespace().nth(1).and_then(|s| s.parse::<i64>().ok());
                    let ok = w == "Frame";
                    block = B::Frame(match n { Some(n) if ok && (0..=966).contains(&n) => Some(n as usize), _ => None });
                } else if lw == "[strings]" && ext {
                    block = B::Strings;
                } else if lw == "cheat" {
                    block = B::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                    block = B::Skip;
                }
                continue;
            }
            let Some(eq) = l.find('=') else { continue };
            let name = l[..eq].trim();
            let value = l[eq + 1..].trim();
            match &block {
                B::Frame(Some(n)) => {
                    let v = parse_int(value);
                    let ln = name.to_ascii_lowercase();
                    if *n == 966 {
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
                B::Strings => self.set_string(name, &unescape(value)),
                B::Cheat => {
                    if nocheats { continue; }
                    let key = CHEAT_NAMES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name));
                    if let Some((n, orig)) = key {
                        let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                        code.truncate(orig.len());
                        self.cheats.insert(n.to_string(), code);
                    }
                }
                _ => {}
            }
        }
    }

    fn set_string(&mut self, pname: &str, value: &str) {
        if pname.starts_with("BGFLAT") || pname == "BGCASTCALL" {
            self.bgflats.insert(pname.to_string(), value.to_string());
            return;
        }
        if pname == "EMPTYSTRING" || pname.starts_with("HUSTR_CHATMACRO") { return; }
        let Some((key, orig, _)) = TEXTS.iter().find(|(_, _, p)| *p == pname) else { return };
        if *key == "ask quicksave" || *key == "ask quickload" {
            let n = value.matches('%').count();
            let s = value.matches("%s").count();
            if n != s || s > 1 { return; }
        }
        for (k, t, _) in TEXTS.iter() {
            if *t == *orig && *k != "startup CD-ROM" { self.texts.insert(k.to_string(), value.to_string()); }
        }
    }
}

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') { neg = b[i] == b'-'; i += 1; }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() { v = v * 10 + (b[i] - b'0') as i64; i += 1; }
    (if neg { -v } else { v }) as i32
}

fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() { Some('n') => o.push('\n'), Some(x) => o.push(x), None => {} }
        } else { o.push(c); }
    }
    o
}
