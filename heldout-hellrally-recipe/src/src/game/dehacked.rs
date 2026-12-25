//! Chapter 15: the patch inside the game file.
use super::*;

pub struct Patchable<'a> {
    pub states: &'a mut Vec<State>,
    pub weapons: &'a mut Vec<WeaponInfo>,
    pub texts: &'a mut std::collections::HashMap<String, String>,
    pub cheats: &'a mut cheats::CheatCodes,
    pub use_cheats: bool,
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

enum Block {
    None,
    Frame(Option<usize>),
    Strings,
    Cheat,
    Skip,
}

pub fn apply(data: &[u8], p: &mut Patchable) {
    let text: Vec<u8> = data.iter().copied().filter(|&b| b != 0).collect();
    let text = String::from_utf8_lossy(&text).to_string();
    let mut raw: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    if raw.is_empty() {
        return;
    }
    let first = raw.remove(0);
    if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
        eprintln!("dehacked: wrong first line");
        return;
    }
    let mut extended = false;
    let mut block = Block::None;
    let mut i = 0;
    // English texts by key, to replace texts with the same wording
    let english: Vec<(&str, &str, &str)> = crate::data::TEXTS.to_vec();
    while i < raw.len() {
        // backslash handling (in text blocks): joins
        let mut line = raw[i].clone();
        i += 1;
        if matches!(block, Block::Strings) {
            while line.ends_with('\\') && !line.ends_with("\\\\") && i < raw.len() {
                line.pop();
                line.push_str(raw[i].trim_start());
                i += 1;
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
            block = Block::None;
            continue;
        }
        match block {
            Block::None => {
                let word = t.split_whitespace().next().unwrap_or("");
                let lw = word.to_ascii_lowercase();
                if lw == "frame" {
                    let n = t.split_whitespace().nth(1).map(|s| s.parse::<i64>().ok()).flatten();
                    let valid = word == "Frame" && n.map(|n| (0..=966).contains(&n)).unwrap_or(false);
                    block = Block::Frame(if valid { Some(n.unwrap() as usize) } else { None });
                } else if word == "[STRINGS]" && extended {
                    block = Block::Strings;
                } else if lw == "cheat" {
                    block = Block::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                    block = Block::Skip;
                }
            }
            Block::Skip => {}
            Block::Frame(n) => {
                let Some((name, value)) = t.split_once('=') else { continue };
                let (name, value) = (name.trim().to_ascii_lowercase(), value.trim());
                let Some(n) = n else { continue };
                let v = parse_int(value);
                if n == 966 {
                    let w = &mut p.weapons[0];
                    match name.as_str() {
                        "duration" => w.ammo = v,
                        "codep frame" => w.upstate = v as usize,
                        "next frame" => w.downstate = v as usize,
                        "unknown 1" => w.readystate = v as usize,
                        "unknown 2" => w.atkstate = v as usize,
                        _ => {
                            eprintln!("dehacked: bad name for state 966");
                            return;
                        }
                    }
                    continue;
                }
                let s = &mut p.states[n];
                match name.as_str() {
                    "sprite number" => s.sprite = v as u16,
                    "sprite subnumber" => s.frame = v as u16,
                    "duration" => s.tics = v,
                    "next frame" => s.next = v as u16,
                    "unknown 1" => s.misc1 = v,
                    "unknown 2" => s.misc2 = v,
                    _ => {}
                }
            }
            Block::Strings => {
                let Some((name, value)) = t.split_once('=') else { continue };
                let name = name.trim();
                let value = unescape(value.trim());
                if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
                    p.texts.insert(name.to_string(), value);
                    continue;
                }
                if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
                    continue;
                }
                if let Some(&(key, eng, _)) = english.iter().find(|e| e.2 == name) {
                    if key == "startup CD-ROM" {
                        continue;
                    }
                    if key == "ask quicksave" || key == "ask quickload" {
                        let markers = value.matches('%').count();
                        let s_count = value.matches("%s").count();
                        if s_count > 1 || markers > s_count {
                            continue;
                        }
                    }
                    for e in english.iter() {
                        if e.1 == eng {
                            p.texts.insert(e.0.to_string(), value.clone());
                        }
                    }
                }
            }
            Block::Cheat => {
                if !p.use_cheats {
                    continue;
                }
                let Some((name, value)) = t.split_once('=') else { continue };
                p.cheats.set_by_name(name.trim(), value.trim().as_bytes());
            }
        }
    }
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
    out.trim().to_string()
}
