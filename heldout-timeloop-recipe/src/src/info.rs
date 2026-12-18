//! Runtime copies of the data tables, changeable by patches (chapter 15) and fast monsters.
use crate::tables::*;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Info {
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weapons: Vec<WeaponInfo>,
    /// key -> text
    pub texts: HashMap<&'static str, String>,
    /// cheat name -> key sequence
    pub cheats: HashMap<&'static str, Vec<u8>>,
    pub bg: HashMap<&'static str, String>,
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

pub const BG_NAMES: [(&str, &str); 11] = [
    ("BGFLATE1", "FLOOR4_8"), ("BGFLATE2", "SFLR6_1"), ("BGFLATE3", "MFLR8_4"), ("BGFLATE4", "MFLR8_3"),
    ("BGFLAT06", "SLIME16"), ("BGFLAT11", "RROCK14"), ("BGFLAT20", "RROCK07"), ("BGFLAT30", "RROCK17"),
    ("BGFLAT15", "RROCK13"), ("BGFLAT31", "RROCK19"), ("BGCASTCALL", "BOSSBACK"),
];

impl Info {
    pub fn new() -> Self {
        let mut texts = HashMap::new();
        for (k, t, _) in TEXTS.iter() {
            texts.insert(*k, t.to_string());
        }
        let mut cheats = HashMap::new();
        for (n, c) in CHEAT_NAMES.iter() {
            cheats.insert(*n, c.as_bytes().to_vec());
        }
        let mut bg = HashMap::new();
        for (n, c) in BG_NAMES.iter() {
            bg.insert(*n, c.to_string());
        }
        Info {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weapons: WEAPONINFO.to_vec(),
            texts,
            cheats,
            bg,
        }
    }
    pub fn text(&self, key: &str) -> &str {
        if let Some(s) = self.texts.get(key) {
            return s.as_str();
        }
        for (k, _, n) in TEXTS.iter() {
            if *n == Some(key) {
                return self.texts[k].as_str();
            }
        }
        panic!("missing text {}", key)
    }
    pub fn cheat(&self, name: &str) -> &[u8] { &self.cheats[name] }

    /// Apply a DEHACKED patch (chapter 15).
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        let text: String = data.iter().filter(|&&b| b != 0).map(|&b| b as char).collect();
        let mut raw_lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if raw_lines.is_empty() { return; }
        let first = raw_lines.remove(0);
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("dehacked: wrong first line");
            return;
        }
        #[derive(PartialEq)]
        enum Blk { None, Frame(Option<usize>), Strings, Cheat, Skip }
        let mut blk = Blk::None;
        let mut ext = false;
        let mut i = 0;
        // text replacement by patch name: patch name -> new text
        let mut repl: Vec<(String, String)> = Vec::new();
        while i < raw_lines.len() {
            let mut line = raw_lines[i].clone();
            i += 1;
            if blk == Blk::Strings {
                // join lines ending in a backslash
                while line.ends_with('\\') && !line.ends_with("\\\\") && i < raw_lines.len() {
                    line.pop();
                    let next = raw_lines[i].trim_start().to_string();
                    i += 1;
                    line.push_str(&next);
                }
            }
            let l = line.trim_start();
            if l.starts_with('#') {
                if l.contains("*allow-extended-strings*") { ext = true; }
                continue;
            }
            if l.trim().is_empty() {
                blk = Blk::None;
                continue;
            }
            if blk == Blk::None {
                let word = l.split_whitespace().next().unwrap_or("");
                let lw = word.to_ascii_lowercase();
                if lw == "frame" {
                    let num = l.split_whitespace().nth(1).and_then(|s| s.parse::<i64>().ok());
                    let ok = word == "Frame" && matches!(num, Some(n) if (0..=966).contains(&n));
                    blk = Blk::Frame(if ok { Some(num.unwrap() as usize) } else { None });
                } else if word == "[STRINGS]" && ext {
                    blk = Blk::Strings;
                } else if lw == "cheat" {
                    blk = Blk::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                    blk = Blk::Skip;
                }
                continue;
            }
            let Some(eq) = l.find('=') else { continue };
            let name = l[..eq].trim();
            let value = l[eq + 1..].trim();
            match &blk {
                Blk::Frame(Some(n)) => {
                    let n = *n;
                    let v = parse_int(value);
                    let ln = name.to_ascii_lowercase();
                    if n == 966 {
                        let w = &mut self.weapons[0];
                        match ln.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => { eprintln!("dehacked: error at state 966"); return; }
                        }
                        continue;
                    }
                    let s = &mut self.states[n];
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
                Blk::Strings => {
                    let mut out = String::new();
                    let mut ch = value.chars().peekable();
                    while let Some(c) = ch.next() {
                        if c == '\\' {
                            match ch.next() {
                                Some('n') => out.push('\n'),
                                Some(o) => out.push(o),
                                None => {}
                            }
                        } else {
                            out.push(c);
                        }
                    }
                    let out = out.trim().to_string();
                    repl.push((name.to_string(), out));
                }
                Blk::Cheat => {
                    if nocheats { continue; }
                    let ln = name.to_ascii_lowercase();
                    for (cn, orig) in CHEAT_NAMES.iter() {
                        if cn.to_ascii_lowercase() == ln {
                            let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                            code.truncate(orig.len());
                            self.cheats.insert(cn, code);
                        }
                    }
                }
                _ => {}
            }
        }
        // apply texts
        for (pname, newtext) in repl {
            if pname == "EMPTYSTRING" || pname.starts_with("HUSTR_CHATMACRO") { continue; }
            if let Some(b) = BG_NAMES.iter().find(|(n, _)| *n == pname) {
                self.bg.insert(b.0, newtext.clone());
                continue;
            }
            let Some((key, orig, _)) = TEXTS.iter().find(|(_, _, p)| *p == Some(pname.as_str())) else { continue };
            if *key == "startup CD-ROM" { continue; }
            let mut nt = newtext.clone();
            if *key == "ask quicksave" || *key == "ask quickload" {
                let cnt_s = nt.matches("%s").count();
                let other = nt.matches('%').count() - cnt_s;
                if cnt_s > 1 || other > 0 { continue; }
                if cnt_s == 0 { nt = nt.clone(); }
            }
            let keys: Vec<&'static str> = TEXTS.iter().filter(|(_, t, _)| t == orig).map(|(k, _, _)| *k).collect();
            for k in keys {
                if k == "empty slot" || k.starts_with("chat macro") || k == "startup CD-ROM" { continue; }
                self.texts.insert(k, nt.clone());
            }
        }
    }
}

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') { neg = b[i] == b'-'; i += 1; }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as i64;
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}

impl Default for Info {
    fn default() -> Self {
        Info::new()
    }
}
