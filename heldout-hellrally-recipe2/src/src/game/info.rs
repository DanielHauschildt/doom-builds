//! Runtime copies of the data tables, texts, and the DEHACKED patch of chapter 15.
#![allow(dead_code)]
use crate::data::{MobjInfo, State, MOBJINFO, STATES, TEXTS};
use std::collections::HashMap;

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
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    /// English text -> replacement
    pub replaced: HashMap<String, String>,
    pub key_text: HashMap<&'static str, &'static str>,
    pub cheats: Vec<Vec<u8>>,
    pub bgflats: HashMap<String, String>,
}

impl Info {
    pub fn new() -> Info {
        let mut key_text = HashMap::new();
        for (k, t, _) in TEXTS.iter() {
            key_text.insert(*k, *t);
        }
        Info {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            replaced: HashMap::new(),
            key_text,
            cheats: CHEAT_NAMES.iter().map(|(_, c)| c.as_bytes().to_vec()).collect(),
            bgflats: HashMap::new(),
        }
    }

    /// The text with the given key of texts.json, after patches.
    pub fn text(&self, key: &str) -> String {
        let t = match self.key_text.get(key) {
            Some(t) => *t,
            None => return key.to_string(),
        };
        if key == "empty slot" || key.starts_with("chat macro") || key == "startup CD-ROM" {
            return t.to_string();
        }
        match self.replaced.get(t) {
            Some(r) => r.clone(),
            None => t.to_string(),
        }
    }

    pub fn cheat(&self, name: &str) -> &[u8] {
        let i = CHEAT_NAMES.iter().position(|(n, _)| *n == name).unwrap();
        &self.cheats[i]
    }

    pub fn apply_dehacked(&mut self, text: &[u8]) {
        let s: String = text.iter().filter(|&&b| b != 0).map(|&b| b as char).collect();
        let raw: Vec<&str> = s.split('\n').collect();
        let mut lines: Vec<String> = raw.iter().map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if lines.is_empty() {
            return;
        }
        let first = lines[0].trim_end();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            return;
        }
        lines.remove(0);
        #[derive(PartialEq)]
        enum Blk {
            None,
            Frame(Option<usize>),
            Strings,
            Cheat,
            Skip,
        }
        let mut blk = Blk::None;
        let mut extended = false;
        let mut i = 0;
        while i < lines.len() {
            let mut line = lines[i].clone();
            i += 1;
            if blk == Blk::Strings {
                // backslash processing: join continued lines
                loop {
                    let t = line.trim_end_matches(|c| c == ' ' || c == '\t');
                    let _ = t;
                    if line.ends_with('\\') && !line.ends_with("\\\\") && i < lines.len() {
                        line.pop();
                        let next = lines[i].trim_start().to_string();
                        i += 1;
                        line.push_str(&next);
                    } else {
                        break;
                    }
                }
            }
            let t = line.trim_start();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if t.trim().is_empty() {
                blk = Blk::None;
                continue;
            }
            if blk != Blk::None {
                let (name, value) = match t.find('=') {
                    Some(p) => (t[..p].trim().to_string(), t[p + 1..].trim().to_string()),
                    None => continue,
                };
                match &blk {
                    Blk::Frame(Some(n)) => {
                        let v = parse_int(&value);
                        let ln = name.to_ascii_lowercase();
                        if *n == 966 {
                            // changes the fist (not used by this game)
                            continue;
                        }
                        let st = &mut self.states[*n];
                        match ln.as_str() {
                            "sprite number" => st.sprite = v,
                            "sprite subnumber" => st.frame = v,
                            "duration" => st.tics = v,
                            "next frame" => st.next = v,
                            "unknown 1" => st.misc1 = v,
                            "unknown 2" => st.misc2 = v,
                            _ => {}
                        }
                    }
                    Blk::Strings => {
                        let val = unescape(&value);
                        let val = val.trim().to_string();
                        if let Some(&(_, eng, _)) = TEXTS.iter().find(|(_, _, p)| *p == name) {
                            if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
                                continue;
                            }
                            let ok = if eng.contains("%s") && (name == "QSPROMPT" || name == "QLPROMPT") {
                                let cnt = val.matches('%').count();
                                !(cnt > 1 || (cnt == 1 && !val.contains("%s")))
                            } else {
                                true
                            };
                            if ok {
                                self.replaced.insert(eng.to_string(), val);
                            }
                        } else if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
                            self.bgflats.insert(name.clone(), val);
                        }
                    }
                    Blk::Cheat => {
                        if let Some(ci) = CHEAT_NAMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                            let orig = CHEAT_NAMES[ci].1;
                            let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                            code.truncate(orig.len());
                            self.cheats[ci] = code;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            // block headings
            let mut words = t.split_whitespace();
            let w0 = words.next().unwrap_or("");
            if w0 == "Frame" {
                let n = words.next().and_then(|w| w.parse::<i64>().ok());
                blk = Blk::Frame(match n {
                    Some(n) if (0..=966).contains(&n) => Some(n as usize),
                    _ => None,
                });
            } else if w0.eq_ignore_ascii_case("frame") {
                blk = Blk::Frame(None);
            } else if w0.eq_ignore_ascii_case("[STRINGS]") && extended {
                blk = Blk::Strings;
            } else if w0.eq_ignore_ascii_case("cheat") {
                blk = Blk::Cheat;
            } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].iter().any(|k| w0.eq_ignore_ascii_case(k)) {
                blk = Blk::Skip;
            }
        }
    }
}

fn parse_int(s: &str) -> i32 {
    let s = s.trim();
    let mut v: i64 = 0;
    let mut neg = false;
    let mut chars = s.chars().peekable();
    if let Some(&c) = chars.peek() {
        if c == '-' || c == '+' {
            neg = c == '-';
            chars.next();
        }
    }
    for c in chars {
        if let Some(d) = c.to_digit(10) {
            v = v * 10 + d as i64;
            if v > i64::from(u32::MAX) * 4 {
                break;
            }
        } else {
            break;
        }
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
