// DEHACKED subset (chapter 15).
use crate::info::*;

pub fn initial_health() -> i32 {
    100
}
pub fn initial_bullets() -> i32 {
    50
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
        if v > i32::MAX as i64 + 1 {
            v = i32::MAX as i64 + 1;
        }
        i += 1;
    }
    let v = if neg { -v } else { v };
    v as i32
}

#[derive(PartialEq)]
enum Block {
    None,
    Frame(i32), // -1 = invalid
    Strings,
    Cheat,
    Skip,
}

pub struct Patch<'a> {
    pub states: &'a mut Vec<State>,
    pub weaponinfo: &'a mut Vec<WeaponInfo>,
    pub texts: &'a mut Vec<(String, String, String)>,
    pub extra_texts: &'a mut Vec<(String, String)>,
}

pub fn apply(p: &mut Patch, data: &[u8]) {
    let text: Vec<u8> = data.iter().copied().filter(|&c| c != 0).collect();
    let text = String::from_utf8_lossy(&text).into_owned();
    let mut raw: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    if raw.is_empty() {
        return;
    }
    let first = raw.remove(0);
    if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
        return;
    }
    let mut extended = false;
    let mut block = Block::None;
    let mut idx = 0;
    // text replacements collected: patch name -> value
    while idx < raw.len() {
        let mut line = raw[idx].clone();
        idx += 1;
        if block == Block::Strings {
            // backslash processing: joins and escapes
            let mut out = String::new();
            loop {
                let mut chars = line.chars().peekable();
                let mut joined = false;
                while let Some(c) = chars.next() {
                    if c == '\\' {
                        match chars.next() {
                            None => {
                                joined = true;
                            }
                            Some('n') => out.push('\n'),
                            Some(o) => out.push(o),
                        }
                    } else {
                        out.push(c);
                    }
                }
                if joined && idx < raw.len() {
                    line = raw[idx].trim_start().to_string();
                    idx += 1;
                    continue;
                }
                break;
            }
            let t = out.trim_start();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if t.is_empty() && !out.contains('\n') {
                block = Block::None;
                continue;
            }
            if let Some(eq) = out.find('=') {
                let name = out[..eq].trim().to_string();
                let value = out[eq + 1..].trim().to_string();
                set_text(p, &name, &value);
            }
            continue;
        }
        let t = line.trim_start().to_string();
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
        if block != Block::None {
            let Some(eq) = t.find('=') else { continue };
            let name = t[..eq].trim().to_lowercase();
            let value = t[eq + 1..].trim();
            match block {
                Block::Frame(n) if n >= 0 => {
                    let v = parse_int(value);
                    if n == 966 {
                        let w = &mut p.weaponinfo[0];
                        match name.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => return,
                        }
                    } else {
                        let s = &mut p.states[n as usize];
                        match name.as_str() {
                            "sprite number" => s.sprite = v as u16,
                            "sprite subnumber" => s.frame = v as u32,
                            "duration" => s.tics = v,
                            "next frame" => s.next = v as u16,
                            "unknown 1" => s.misc1 = v,
                            "unknown 2" => s.misc2 = v,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        // possible heading
        let mut words = t.split_whitespace();
        let w0 = words.next().unwrap_or("");
        let lw = w0.to_lowercase();
        match lw.as_str() {
            "frame" => {
                let n = words.next().map(|s| s.parse::<i32>().ok()).flatten();
                let ok = w0 == "Frame" && matches!(n, Some(x) if (0..=966).contains(&x));
                block = Block::Frame(if ok { n.unwrap() } else { -1 });
            }
            "[strings]" => {
                if extended {
                    block = Block::Strings;
                }
            }
            "cheat" => block = Block::Cheat,
            "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => block = Block::Skip,
            _ => {}
        }
    }
}

fn set_text(p: &mut Patch, name: &str, value: &str) {
    match name {
        "EMPTYSTRING" | "HUSTR_CHATMACRO0" | "HUSTR_CHATMACRO1" | "HUSTR_CHATMACRO2" | "HUSTR_CHATMACRO3" | "HUSTR_CHATMACRO4"
        | "HUSTR_CHATMACRO5" | "HUSTR_CHATMACRO6" | "HUSTR_CHATMACRO7" | "HUSTR_CHATMACRO8" | "HUSTR_CHATMACRO9" => return,
        "BGFLATE1" | "BGFLATE2" | "BGFLATE3" | "BGFLATE4" | "BGFLAT06" | "BGFLAT11" | "BGFLAT20" | "BGFLAT30" | "BGFLAT15" | "BGFLAT31"
        | "BGCASTCALL" => {
            p.extra_texts.retain(|(k, _)| k != name);
            p.extra_texts.push((name.to_string(), value.to_string()));
            return;
        }
        _ => {}
    }
    let Some(i) = p.texts.iter().position(|(k, _, pn)| pn == name && k != "startup CD-ROM") else { return };
    let original = crate::tables::TEXTS[i].1;
    for (j, t) in p.texts.iter_mut().enumerate() {
        if crate::tables::TEXTS[j].1 == original && t.0 != "startup CD-ROM" && t.0 != "empty slot" {
            t.1 = value.to_string();
        }
    }
}
