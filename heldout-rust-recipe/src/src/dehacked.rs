//! The subset of DEHACKED patches of chapter 15.
use crate::game::*;
use crate::info::*;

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

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') { neg = b[i] == b'-'; i += 1; }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as i64;
        v &= 0xffff_ffff;
        i += 1;
    }
    let v = v as u32 as i32;
    if neg { v.wrapping_neg() } else { v }
}

fn count_markers(s: &str) -> (usize, bool) {
    // number of %s, and whether any other marker exists
    let b = s.as_bytes();
    let mut n = 0;
    let mut other = false;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 1 < b.len() {
            if b[i + 1] == b's' { n += 1; } else if b[i + 1] != b'%' { other = true; } else { i += 1; }
            i += 1;
        }
        i += 1;
    }
    (n, other)
}

impl Game {
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        // split into lines, handling \r and NUL; then backslash rules
        let raw: Vec<u8> = data.iter().copied().filter(|&c| c != 0).collect();
        let mut lines: Vec<String> = Vec::new();
        for l in raw.split(|&c| c == b'\n') {
            let mut l = l.to_vec();
            if l.last() == Some(&b'\r') { l.pop(); }
            lines.push(l.iter().map(|&c| c as char).collect()); // bytes kept as they are
        }
        // first line
        if lines.is_empty() { return; }
        let first = lines[0].as_str();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" { return; }
        // join backslash-continued lines and process escapes
        let mut joined: Vec<(String, bool)> = Vec::new();
        let mut i = 1;
        while i < lines.len() {
            let mut cur = String::new();
            let mut line = lines[i].clone();
            let mut was_joined = false;
            loop {
                let b: Vec<char> = line.chars().collect();
                let mut k = 0;
                let mut cont = false;
                while k < b.len() {
                    if b[k] == '\\' {
                        if k + 1 == b.len() { cont = true; break; }
                        if b[k + 1] == 'n' { cur.push('\n'); } else { cur.push(b[k + 1]); }
                        k += 2;
                    } else {
                        cur.push(b[k]);
                        k += 1;
                    }
                }
                if cont && i + 1 < lines.len() {
                    i += 1;
                    was_joined = true;
                    line = lines[i].trim_start().to_string();
                    continue;
                }
                break;
            }
            joined.push((cur, was_joined));
            i += 1;
        }
        #[derive(PartialEq)]
        enum Block { None, Frame(Option<usize>), Strings, Cheat, Skip }
        let mut block = Block::None;
        let mut extended = false;
        for (line, was_joined) in joined.iter() {
            let t = line.trim_start();
            // a joined line is never a comment or an empty line (15 §4)
            if !*was_joined && t.starts_with('#') {
                if t.contains("*allow-extended-strings*") { extended = true; }
                continue;
            }
            if !*was_joined && t.trim().is_empty() {
                block = Block::None;
                continue;
            }
            if block == Block::None {
                let word = t.split_whitespace().next().unwrap_or("");
                let lw = word.to_lowercase();
                if lw == "frame" {
                    let num = t.split_whitespace().nth(1).and_then(|s| s.parse::<i64>().ok());
                    let ok = word == "Frame" && matches!(num, Some(n) if (0..=966).contains(&n));
                    block = Block::Frame(if ok { Some(num.unwrap() as usize) } else { None });
                } else if lw == "[strings]" && extended {
                    block = Block::Strings;
                } else if lw == "cheat" {
                    block = Block::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                    block = Block::Skip;
                }
                continue;
            }
            let (name, value) = match t.find('=') {
                Some(p) => (t[..p].trim(), t[p + 1..].trim()),
                None => continue,
            };
            match block {
                Block::Frame(Some(n)) => {
                    let v = parse_int(value);
                    let ln = name.to_lowercase();
                    if n == 966 {
                        let w = &mut self.weaponinfo[0];
                        match ln.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => return, // an error ends the patch
                        }
                    } else {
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
                }
                Block::Strings => self.dehacked_text(name, value),
                Block::Cheat => {
                    if nocheats { continue; }
                    let ln = name.to_lowercase();
                    for (cname, orig) in CHEAT_NAMES.iter() {
                        if cname.to_lowercase() == ln {
                            let mut seq: Vec<u8> = value.chars().map(|c| c as u32 as u8).take_while(|&c| c != 255).collect();
                            seq.truncate(orig.len());
                            if let Some(e) = self.cheat_codes.iter_mut().find(|e| e.0 == *cname) { e.1 = seq; }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn dehacked_text(&mut self, name: &str, value: &str) {
        if name.starts_with("BG") {
            if ["BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30", "BGFLAT15", "BGFLAT31", "BGCASTCALL"].contains(&name) {
                self.bgflats.insert(name.to_string(), value.to_string());
                return;
            }
        }
        if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") { return; }
        let idx = match TEXTS.iter().position(|t| t.2 == name) { Some(i) => i, None => return };
        if TEXTS[idx].0 == "startup CD-ROM" { return; }
        if TEXTS[idx].0 == "ask quicksave" || TEXTS[idx].0 == "ask quickload" {
            let (n, other) = count_markers(value);
            if n > 1 || other { return; }
        }
        let orig = TEXTS[idx].1;
        for (i, t) in TEXTS.iter().enumerate() {
            if t.1 == orig { self.texts[i] = value.to_string(); }
        }
    }
}
