// The DEHACKED subset of chapter 15.
use crate::info::{Info, CHEAT_NAMES};
use crate::tables::TEXTS;
use std::collections::HashMap;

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
        v &= 0xffff_ffff;
        i += 1;
    }
    let v = v as u32 as i32;
    if neg { v.wrapping_neg() } else { v }
}

#[derive(PartialEq)]
enum Block { None, Frame(Option<usize>), Strings, Cheat, Skip }

pub fn apply(info: &mut Info, data: &[u8], nocheats: bool) {
    // split into lines; drop zero bytes and CR before LF
    let clean: Vec<u8> = data.iter().copied().filter(|&c| c != 0).collect();
    let text = String::from_utf8_lossy(&clean).to_string();
    let mut raw_lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    if raw_lines.is_empty() {
        return;
    }
    let first = raw_lines.remove(0);
    if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
        eprintln!("DEHACKED: wrong first line");
        return;
    }
    let mut allow_ext = false;
    let mut block = Block::None;
    let mut patched: HashMap<String, String> = HashMap::new();
    let mut i = 0;
    while i < raw_lines.len() {
        let mut line = raw_lines[i].clone();
        i += 1;
        // Backslash handling is done for string blocks: joins
        if block == Block::Strings {
            while line.ends_with('\\') && !line.ends_with("\\\\") && i < raw_lines.len() {
                line.pop();
                let next = raw_lines[i].trim_start().to_string();
                i += 1;
                line.push_str(&next);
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
        if block == Block::None {
            let word = t.split_whitespace().next().unwrap_or("");
            let lw = word.to_ascii_lowercase();
            if lw == "frame" {
                let num = t[word.len()..].trim();
                let ok = word == "Frame";
                let n: Option<usize> = if num.is_empty() || !num.bytes().next().unwrap().is_ascii_digit() && !num.starts_with('-') {
                    None
                } else {
                    let v = parse_int(num);
                    if (0..967).contains(&v) { Some(v as usize) } else { None }
                };
                block = Block::Frame(if ok { n } else { None });
            } else if word == "[STRINGS]" || lw == "[strings]" {
                if allow_ext {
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
                let n = *n;
                let v = parse_int(value);
                let ln = name.to_ascii_lowercase();
                if n == 966 {
                    let w = &mut info.weaponinfo[0];
                    match ln.as_str() {
                        "duration" => w.ammo = v,
                        "codep frame" => w.upstate = v,
                        "next frame" => w.downstate = v,
                        "unknown 1" => w.readystate = v,
                        "unknown 2" => w.atkstate = v,
                        _ => {
                            eprintln!("DEHACKED: error in frame 966");
                            return;
                        }
                    }
                    continue;
                }
                let s = &mut info.states[n];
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
                // process backslash escapes
                let mut out = String::new();
                let mut it = value.chars().peekable();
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
                patched.insert(name.to_string(), out.trim().to_string());
            }
            Block::Cheat => {
                if nocheats {
                    continue;
                }
                let ln = name.to_ascii_lowercase();
                for (cn, orig) in CHEAT_NAMES.iter() {
                    if cn.to_ascii_lowercase() == ln {
                        let mut seq: Vec<u8> = Vec::new();
                        for b in value.bytes() {
                            if b == 255 {
                                break;
                            }
                            seq.push(b);
                        }
                        seq.truncate(orig.len());
                        for c in info.cheats.iter_mut() {
                            if c.0 == *cn {
                                c.1 = seq.clone();
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    // Apply texts: by patch name, and to every text with the same wording.
    let mut by_wording: HashMap<String, String> = HashMap::new();
    for (_k, p, t) in TEXTS.iter() {
        if p.is_empty() {
            continue;
        }
        if let Some(v) = patched.get(*p) {
            by_wording.insert(t.to_string(), v.clone());
        }
    }
    for (k, p, t) in TEXTS.iter() {
        if *k == "empty slot" || k.starts_with("chat macro") || *k == "startup CD-ROM" {
            continue;
        }
        let _ = p;
        if let Some(v) = by_wording.get(*t) {
            let mut v = v.clone();
            if *k == "ask quicksave" || *k == "ask quickload" {
                let n = v.matches('%').count();
                let ns = v.matches("%s").count();
                if ns > 1 || n != ns {
                    continue;
                }
                let _ = &mut v;
            }
            info.texts.insert(k, v);
        }
    }
    for n in ["BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30", "BGFLAT15", "BGFLAT31", "BGCASTCALL"] {
        if let Some(v) = patched.get(n) {
            info.bgflats.insert(n.to_string(), v.clone());
        }
    }
}
