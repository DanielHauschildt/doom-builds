//! The DEHACKED subset of chapter 15.
use super::*;
use crate::data::TEXTS;

pub const CHEAT_NAMES: [(&str, &str); 17] = [
    ("Change music", "idmus"), ("Chainsaw", "idchoppers"), ("God mode", "iddqd"), ("Ammo & Keys", "idkfa"), ("Ammo", "idfa"),
    ("No Clipping 1", "idspispopd"), ("No Clipping 2", "idclip"), ("Invincibility", "idbeholdv"), ("Berserk", "idbeholds"),
    ("Invisibility", "idbeholdi"), ("Radiation Suit", "idbeholdr"), ("Auto-map", "idbeholda"), ("Lite-Amp Goggles", "idbeholdl"),
    ("BEHOLD menu", "idbehold"), ("Level Warp", "idclev"), ("Player Position", "idmypos"), ("Map cheat", "iddt"),
];

fn parse_int(s: &str) -> i32 {
    let s = s.trim();
    let mut chars = s.chars().peekable();
    let mut neg = false;
    if let Some(&c) = chars.peek() { if c == '-' || c == '+' { neg = c == '-'; chars.next(); } }
    let mut v: i64 = 0;
    for c in chars { if let Some(d) = c.to_digit(10) { v = (v * 10 + d as i64) & 0xffff_ffff; } else { break; } }
    let v = v as u32 as i32;
    if neg { v.wrapping_neg() } else { v }
}

impl Game {
    pub fn init_texts_and_cheats(&mut self) {
        self.texts.clear();
        for (k, t, _) in TEXTS.iter() { self.texts.insert(k.to_string(), t.to_string()); }
        self.cheat_codes = CHEAT_NAMES.iter().map(|(n, c)| (n.to_string(), c.to_string())).collect();
    }

    pub fn apply_dehacked(&mut self, text: &[u8], nocheats: bool) {
        // join lines: handle CR, NUL and backslashes
        let raw: Vec<u8> = text.iter().copied().filter(|&b| b != 0).collect();
        let raw = String::from_utf8_lossy(&raw).to_string();
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut joining = false;
        for l in raw.split('\n') {
            let l = l.strip_suffix('\r').unwrap_or(l);
            let l = if joining { l.trim_start() } else { l };
            // process backslashes
            let mut out = String::new();
            let mut it = l.chars().peekable();
            let mut join_next = false;
            while let Some(c) = it.next() {
                if c == '\\' {
                    match it.next() {
                        None => { join_next = true; }
                        Some('n') => out.push('\n'),
                        Some(o) => out.push(o),
                    }
                } else { out.push(c); }
            }
            cur.push_str(&out);
            if join_next { joining = true; continue; }
            joining = false;
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() { lines.push(cur); }
        let mut it = lines.into_iter();
        match it.next() {
            Some(first) if first == "Patch File for DeHackEd v3.0" || first == "Patch File for DeHackEd v2.3" => {}
            _ => return,
        }
        #[derive(PartialEq)]
        enum Block { None, Frame(Option<usize>), Strings, Cheat, Skip }
        let mut block = Block::None;
        let mut extended = false;
        for line in it {
            let l = line.trim_start();
            if l.starts_with('#') {
                if l.contains("*allow-extended-strings*") { extended = true; }
                continue;
            }
            if l.trim().is_empty() { block = Block::None; continue; }
            if block == Block::None {
                let first = l.split_whitespace().next().unwrap_or("");
                let fl = first.to_lowercase();
                if fl == "frame" {
                    let num = l.split_whitespace().nth(1).and_then(|n| n.parse::<i64>().ok());
                    let ok = first == "Frame" && num.map(|n| (0..=966).contains(&n)).unwrap_or(false);
                    block = Block::Frame(if ok { Some(num.unwrap() as usize) } else { None });
                } else if fl == "[strings]" && extended {
                    block = Block::Strings;
                } else if fl == "cheat" {
                    block = Block::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&fl.as_str()) {
                    block = Block::Skip;
                }
                continue;
            }
            let Some(eq) = l.find('=') else { continue };
            let name = l[..eq].trim();
            let value = l[eq + 1..].trim();
            match &block {
                Block::Frame(Some(966)) => {
                    let v = parse_int(value);
                    let w = &mut self.weaponinfo[0];
                    match name.to_lowercase().as_str() {
                        "duration" => w.ammo = v,
                        "codep frame" => w.upstate = v,
                        "next frame" => w.downstate = v,
                        "unknown 1" => w.readystate = v,
                        "unknown 2" => w.atkstate = v,
                        _ => return, // an error ends the patch
                    }
                }
                Block::Frame(Some(n)) => {
                    let v = parse_int(value);
                    let st = &mut self.states[*n];
                    match name.to_lowercase().as_str() {
                        "sprite number" => st.sprite = v,
                        "sprite subnumber" => st.frame = v,
                        "duration" => st.tics = v,
                        "next frame" => st.next = v,
                        "unknown 1" => st.misc1 = v,
                        "unknown 2" => st.misc2 = v,
                        _ => {}
                    }
                }
                Block::Strings => self.dehacked_text(name, value),
                Block::Cheat => {
                    if nocheats { continue; }
                    for (n, orig) in CHEAT_NAMES.iter() {
                        if n.eq_ignore_ascii_case(name) {
                            let mut code: String = value.chars().take_while(|&c| c as u32 != 255).collect();
                            code = code.chars().take(orig.len()).collect();
                            if let Some(e) = self.cheat_codes.iter_mut().find(|(cn, _)| cn == n) { e.1 = code; }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn dehacked_text(&mut self, name: &str, value: &str) {
        if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") { return; }
        if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
            self.texts.insert(format!("bg {}", name), value.to_string());
            return;
        }
        let Some((key, english, _)) = TEXTS.iter().find(|(_, _, p)| *p == Some(name)) else { return };
        if *key == "startup CD-ROM" { return; }
        if *key == "ask quicksave" || *key == "ask quickload" {
            let n = value.matches('%').count();
            let s = value.matches("%s").count();
            if n != s || s > 1 { return; }
        }
        for (k, t, _) in TEXTS.iter() {
            if *t == *english && *k != "startup CD-ROM" { self.texts.insert(k.to_string(), value.to_string()); }
        }
        self.texts.insert(key.to_string(), value.to_string());
    }
}
