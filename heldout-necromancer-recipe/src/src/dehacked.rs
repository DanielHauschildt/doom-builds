//! The DEHACKED subset of chapter 15.
use crate::game::Game;
use crate::info::*;

pub const CHEAT_NAMES: [(&str, &str); 17] = [
    ("change music", "idmus"), ("chainsaw", "idchoppers"), ("god mode", "iddqd"),
    ("ammo & keys", "idkfa"), ("ammo", "idfa"), ("no clipping 1", "idspispopd"),
    ("no clipping 2", "idclip"), ("invincibility", "idbeholdv"), ("berserk", "idbeholds"),
    ("invisibility", "idbeholdi"), ("radiation suit", "idbeholdr"), ("auto-map", "idbeholda"),
    ("lite-amp goggles", "idbeholdl"), ("behold menu", "idbehold"), ("level warp", "idclev"),
    ("player position", "idmypos"), ("map cheat", "iddt"),
];

pub const BG_NAMES: [&str; 11] = [
    "BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30",
    "BGFLAT15", "BGFLAT31", "BGCASTCALL",
];

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') { neg = b[i] == b'-'; i += 1; }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = (v * 10 + (b[i] - b'0') as i64) & 0xffff_ffff;
        i += 1;
    }
    let v = v as u32 as i32;
    if neg { v.wrapping_neg() } else { v }
}

/// Unescape a text value: `\n` = line break, `\x` = x.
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
        } else { out.push(c); }
    }
    out
}

fn count_markers(s: &str) -> (usize, usize) {
    // (number of %s, number of other % markers)
    let b = s.as_bytes();
    let (mut ns, mut other) = (0, 0);
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 1 < b.len() && b[i + 1] == b'%' { i += 2; continue; }
            // skip flags/width
            let mut j = i + 1;
            while j < b.len() && (b"-+ #0123456789.lh".contains(&b[j])) { j += 1; }
            if j < b.len() && b[j] == b's' { ns += 1; } else { other += 1; }
            i = j + 1;
            continue;
        }
        i += 1;
    }
    (ns, other)
}

#[derive(PartialEq)]
enum Block { None, Frame(Option<usize>), Strings, Cheat, Skip }

impl Game {
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        let text: Vec<u8> = data.iter().copied().filter(|&b| b != 0).collect();
        let text = String::from_utf8_lossy(&text).to_string();
        let mut raw_lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if raw_lines.last().map(|l| l.is_empty()).unwrap_or(false) { raw_lines.pop(); }
        if raw_lines.is_empty() { return; }
        let first = raw_lines[0].as_str();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("DEHACKED: wrong first line, patch ignored");
            return;
        }
        let mut allow_ext = false;
        let mut block = Block::None;
        let mut i = 1;
        while i < raw_lines.len() {
            let mut line = raw_lines[i].clone();
            i += 1;
            // Line joining inside a text block.
            if block == Block::Strings {
                while line.ends_with('\\') && !line.ends_with("\\\\") && i < raw_lines.len() {
                    line.pop();
                    line.push_str(raw_lines[i].trim_start());
                    i += 1;
                }
            }
            let l = line.trim_start();
            if l.starts_with('#') {
                if l.contains("*allow-extended-strings*") { allow_ext = true; }
                continue;
            }
            if l.trim().is_empty() { block = Block::None; continue; }
            if block == Block::None {
                let word = l.split_whitespace().next().unwrap_or("");
                let lw = word.to_ascii_lowercase();
                if lw == "frame" {
                    let num = l.split_whitespace().nth(1).and_then(|n| n.parse::<i64>().ok());
                    let ok = word == "Frame" && matches!(num, Some(n) if (0..=966).contains(&n));
                    block = Block::Frame(if ok { Some(num.unwrap() as usize) } else { None });
                } else if word == "[STRINGS]" && allow_ext {
                    block = Block::Strings;
                } else if lw == "cheat" {
                    block = Block::Cheat;
                } else if matches!(lw.as_str(), "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer") {
                    block = Block::Skip;
                }
                continue;
            }
            let Some(eq) = l.find('=') else { continue; };
            let name = l[..eq].trim();
            let value = l[eq + 1..].trim();
            match &block {
                Block::Frame(Some(n)) => {
                    let n = *n;
                    let v = parse_int(value);
                    let lname = name.to_ascii_lowercase();
                    if n == 966 {
                        let w = &mut self.weaponinfo[0];
                        match lname.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => { eprintln!("DEHACKED: bad field for frame 966, patch reading ends"); return; }
                        }
                        continue;
                    }
                    let st = &mut self.states[n];
                    match lname.as_str() {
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
                    let value = unescape(value);
                    let value = value.trim().to_string();
                    self.deh_text(name, value);
                }
                Block::Cheat => {
                    if nocheats { continue; }
                    let lname = name.to_ascii_lowercase();
                    if let Some(&(_, orig)) = CHEAT_NAMES.iter().find(|(n, _)| *n == lname) {
                        let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                        code.truncate(orig.len());
                        self.cheat_codes.insert(orig, code);
                    }
                }
                _ => {}
            }
        }
    }

    fn deh_text(&mut self, name: &str, value: String) {
        if let Some(bg) = BG_NAMES.iter().find(|b| **b == name) {
            self.texts.map.insert(bg, value);
            return;
        }
        if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") { return; }
        let Some(&(key, english, _)) = TEXTS.iter().find(|(_, _, p)| *p == name) else { return; };
        if key == "startup CD-ROM" { return; }
        if key == "ask quicksave" || key == "ask quickload" {
            let (ns, other) = count_markers(&value);
            if ns > 1 || other > 0 { return; }
        }
        for &(k, e, _) in TEXTS.iter() {
            if e == english && k != "startup CD-ROM" && k != "empty slot" && !k.starts_with("chat macro") {
                self.texts.map.insert(k, value.clone());
            }
        }
    }
}
