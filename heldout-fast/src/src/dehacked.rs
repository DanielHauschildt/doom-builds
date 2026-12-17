// DEHACKED subset (spec 15)
use std::collections::HashMap;
use crate::tables::*;

#[derive(Clone, Default)]
pub struct Texts { by_english: HashMap<String, String>, extra: HashMap<String, String> }

impl Texts {
    /// text by key (the texts.json key or the patch name)
    pub fn get(&self, key: &str) -> String {
        for (k, eng, pn) in TEXTS.iter() {
            if *k == key || *pn == key {
                return self.by_english.get(*eng).cloned().unwrap_or_else(|| eng.to_string());
            }
        }
        key.to_string()
    }
    pub fn get_or(&self, key: &str, default: &str) -> String {
        self.extra.get(key).cloned().unwrap_or_else(|| default.to_string())
    }
}

pub struct DehResult { pub texts: Texts }

fn parse_int(s: &str) -> i32 {
    let s = s.trim();
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') { neg = b[i] == b'-'; i += 1; }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() { v = v * 10 + (b[i] - b'0') as i64; i += 1; }
    (if neg { -v } else { v }) as i32
}

pub fn apply(data: &[u8], states: &mut [State], weapons: &mut [WeaponInfo]) -> DehResult {
    let mut texts = Texts::default();
    // physical lines, without CR and NUL
    let text: Vec<u8> = data.iter().copied().filter(|&c| c != 0).collect();
    let raw_lines: Vec<String> = String::from_utf8_lossy(&text).split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    if raw_lines.is_empty() { return DehResult { texts }; }
    let first = raw_lines[0].as_str();
    if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" { return DehResult { texts }; }
    let mut allow_ext = false;
    #[derive(PartialEq)]
    enum Block { None, Frame(i32), Strings, Cheat, Skip }
    let mut block = Block::None;
    let mut i = 1;
    while i < raw_lines.len() {
        // join continuation lines and handle escapes only inside text blocks
        let mut line = raw_lines[i].clone();
        i += 1;
        if block == Block::Strings {
            let mut out = String::new();
            loop {
                let mut chars = line.chars().peekable();
                let mut cont = false;
                while let Some(c) = chars.next() {
                    if c == '\\' {
                        match chars.peek() {
                            None => { cont = true; }
                            Some('n') => { out.push('\n'); chars.next(); }
                            Some(&d) => { out.push(d); chars.next(); }
                        }
                    } else { out.push(c); }
                }
                if cont && i < raw_lines.len() {
                    line = raw_lines[i].trim_start().to_string();
                    i += 1;
                    continue;
                }
                break;
            }
            line = out;
        }
        let t = line.trim_start();
        if t.starts_with('#') {
            if t.contains("*allow-extended-strings*") { allow_ext = true; }
            continue;
        }
        if t.trim().is_empty() { block = Block::None; continue; }
        if block == Block::None {
            let word = t.split_whitespace().next().unwrap_or("");
            let lw = word.to_ascii_lowercase();
            if lw == "frame" {
                let num = t.split_whitespace().nth(1);
                let n = match num { Some(s) if word == "Frame" && s.chars().all(|c| c.is_ascii_digit()) => s.parse::<i32>().unwrap_or(-1), _ => -1 };
                block = Block::Frame(if (0..=966).contains(&n) { n } else { -1 });
            } else if lw == "[strings]" && allow_ext {
                block = Block::Strings;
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
        match block {
            Block::Frame(n) if n >= 0 => {
                let v = parse_int(value);
                let ln = name.to_ascii_lowercase();
                if n == 966 {
                    let w = &mut weapons[0];
                    match ln.as_str() {
                        "duration" => w.ammo = v,
                        "codep frame" => w.upstate = v,
                        "next frame" => w.downstate = v,
                        "unknown 1" => w.readystate = v,
                        "unknown 2" => w.atkstate = v,
                        _ => return DehResult { texts },
                    }
                    continue;
                }
                let st = &mut states[n as usize];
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
            Block::Strings => {
                if let Some((_, eng, _)) = TEXTS.iter().find(|(_, _, pn)| *pn == name) {
                    texts.by_english.insert(eng.to_string(), value.to_string());
                } else if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
                    texts.extra.insert(name.to_string(), value.to_string());
                }
            }
            _ => {}
        }
    }
    DehResult { texts }
}
