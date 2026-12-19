// The patch inside the game file (chapter 15).
use crate::game::*;
use crate::tables::*;

pub const CH_MUSIC: usize = 0;
pub const CH_CHAINSAW: usize = 1;
pub const CH_GOD: usize = 2;
pub const CH_AMMOKEYS: usize = 3;
pub const CH_AMMO: usize = 4;
pub const CH_NOCLIP1: usize = 5;
pub const CH_NOCLIP2: usize = 6;
pub const CH_BEHOLD_V: usize = 7;
pub const CH_BEHOLD_S: usize = 8;
pub const CH_BEHOLD_I: usize = 9;
pub const CH_BEHOLD_R: usize = 10;
pub const CH_BEHOLD_A: usize = 11;
pub const CH_BEHOLD_L: usize = 12;
pub const CH_BEHOLD: usize = 13;
pub const CH_CLEV: usize = 14;
pub const CH_MYPOS: usize = 15;
pub const CH_MAP: usize = 16;

pub const CHEAT_NAMES: [(&str, &str); 17] = [
    ("change music", "idmus"),
    ("chainsaw", "idchoppers"),
    ("god mode", "iddqd"),
    ("ammo & keys", "idkfa"),
    ("ammo", "idfa"),
    ("no clipping 1", "idspispopd"),
    ("no clipping 2", "idclip"),
    ("invincibility", "idbeholdv"),
    ("berserk", "idbeholds"),
    ("invisibility", "idbeholdi"),
    ("radiation suit", "idbeholdr"),
    ("auto-map", "idbeholda"),
    ("lite-amp goggles", "idbeholdl"),
    ("behold menu", "idbehold"),
    ("level warp", "idclev"),
    ("player position", "idmypos"),
    ("map cheat", "iddt"),
];

pub const BG_NAMES: [&str; 11] = [
    "BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30", "BGFLAT15", "BGFLAT31", "BGCASTCALL",
];
pub const BG_DEFAULTS: [&str; 11] = [
    "FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3", "SLIME16", "RROCK14", "RROCK07", "RROCK17", "RROCK13", "RROCK19", "BOSSBACK",
];

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i32 = 0;
    while i < b.len() && b[i] >= b'0' && b[i] <= b'9' {
        v = v.wrapping_mul(10).wrapping_add((b[i] - b'0') as i32);
        i += 1;
    }
    if neg {
        v.wrapping_neg()
    } else {
        v
    }
}

fn count_markers(s: &str) -> (usize, bool) {
    // number of %s, and whether any other % marker appears
    let b = s.as_bytes();
    let mut n = 0;
    let mut other = false;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 1 < b.len() {
            if b[i + 1] == b's' {
                n += 1;
            } else if b[i + 1] == b'%' {
            } else {
                other = true;
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    (n, other)
}

const B_NONE: i32 = 0;
const B_FRAME: i32 = 1;
const B_STRINGS: i32 = 2;
const B_CHEAT: i32 = 3;
const B_SKIP: i32 = 4;

impl Game {
    pub fn init_patch_defaults(&mut self) {
        self.cheat_codes = Vec::new();
        for c in CHEAT_NAMES.iter() {
            self.cheat_codes.push(c.1.as_bytes().to_vec());
        }
        self.finale_flats = Vec::new();
        for i in 0..BG_NAMES.len() {
            self.finale_flats.push((BG_NAMES[i].to_string(), BG_DEFAULTS[i].to_string()));
        }
    }

    pub fn finale_bg(&self, name: &str) -> String {
        for f in self.finale_flats.iter() {
            if f.0 == name {
                return f.1.clone();
            }
        }
        name.to_string()
    }

    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        // split into lines
        let mut raw_lines: Vec<String> = Vec::new();
        let mut cur: Vec<u8> = Vec::new();
        for &c in data.iter() {
            if c == b'\n' {
                if cur.len() > 0 && cur[cur.len() - 1] == b'\r' {
                    cur.pop();
                }
                raw_lines.push(String::from_utf8_lossy(&cur).to_string());
                cur.clear();
            } else if c != 0 {
                cur.push(c);
            }
        }
        if cur.len() > 0 {
            if cur[cur.len() - 1] == b'\r' {
                cur.pop();
            }
            raw_lines.push(String::from_utf8_lossy(&cur).to_string());
        }
        if raw_lines.is_empty() {
            return;
        }
        let first = raw_lines[0].clone();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("DEHACKED: wrong first line");
            return;
        }
        let mut extended = false;
        let mut block = B_NONE;
        let mut frame: i32 = -1;
        let mut li = 1;
        while li < raw_lines.len() {
            let mut line = raw_lines[li].clone();
            li += 1;
            if extended && block == B_STRINGS {
                // backslash processing with joining
                loop {
                    if count_trailing_bs(&line) % 2 == 1 {
                        line.pop();
                        if li < raw_lines.len() {
                            let next = raw_lines[li].trim_start().to_string();
                            li += 1;
                            line.push_str(&next);
                            continue;
                        }
                    }
                    break;
                }
                line = unescape(&line);
            }
            let t = line.trim_start().to_string();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if t.is_empty() {
                block = B_NONE;
                continue;
            }
            if block == B_NONE {
                let word: String = t.split_whitespace().next().unwrap_or("").to_string();
                let lw = word.to_lowercase();
                if lw == "frame" {
                    block = B_FRAME;
                    frame = -1;
                    if word == "Frame" {
                        let rest = t[5..].trim();
                        let b = rest.as_bytes();
                        if b.len() > 0 && (b[0] == b'-' || b[0] == b'+' || (b[0] >= b'0' && b[0] <= b'9')) {
                            let n = parse_int(rest);
                            if n >= 0 && n <= 966 {
                                frame = n;
                            }
                        }
                    }
                } else if lw == "[strings]" && extended {
                    block = B_STRINGS;
                } else if lw == "cheat" {
                    block = B_CHEAT;
                } else if lw == "thing" || lw == "weapon" || lw == "ammo" || lw == "misc" || lw == "sound" || lw == "text" || lw == "pointer" {
                    block = B_SKIP;
                }
                continue;
            }
            let eq = match t.find('=') {
                Some(p) => p,
                None => continue,
            };
            let name = t[..eq].trim().to_string();
            let value = t[eq + 1..].trim().to_string();
            match block {
                B_FRAME => {
                    if frame < 0 {
                        continue;
                    }
                    let v = parse_int(&value);
                    let ln = name.to_lowercase();
                    if frame == 966 {
                        let w = &mut self.weaponinfo[0];
                        if ln == "duration" {
                            w.ammo = v;
                        } else if ln == "codep frame" {
                            w.upstate = v;
                        } else if ln == "next frame" {
                            w.downstate = v;
                        } else if ln == "unknown 1" {
                            w.readystate = v;
                        } else if ln == "unknown 2" {
                            w.atkstate = v;
                        } else {
                            eprintln!("DEHACKED: invalid field for frame 966: {}", name);
                            return;
                        }
                        continue;
                    }
                    let s = &mut self.states[frame as usize];
                    if ln == "sprite number" {
                        s.sprite = v;
                    } else if ln == "sprite subnumber" {
                        s.frame = v;
                    } else if ln == "duration" {
                        s.tics = v;
                    } else if ln == "next frame" {
                        s.next = v;
                    } else if ln == "unknown 1" {
                        s.misc1 = v;
                    } else if ln == "unknown 2" {
                        s.misc2 = v;
                    }
                }
                B_STRINGS => {
                    self.patch_text(&name, &value);
                }
                B_CHEAT => {
                    if nocheats {
                        continue;
                    }
                    let ln = name.to_lowercase();
                    for (i, c) in CHEAT_NAMES.iter().enumerate() {
                        if c.0 == ln {
                            let orig = c.1.as_bytes();
                            let mut code: Vec<u8> = Vec::new();
                            for &b in value.as_bytes().iter() {
                                if b == 255 || code.len() >= orig.len() {
                                    break;
                                }
                                code.push(b);
                            }
                            self.cheat_codes[i] = code;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn patch_text(&mut self, name: &str, value: &str) {
        for i in 0..BG_NAMES.len() {
            if BG_NAMES[i] == name {
                self.finale_flats[i].1 = value.to_string();
                return;
            }
        }
        let mut idx: i32 = -1;
        for (i, t) in TEXTS.iter().enumerate() {
            if t.1 == name && name.len() > 0 {
                idx = i as i32;
            }
        }
        if idx < 0 || idx as usize == T_STARTUP_CD_ROM || idx as usize == T_EMPTY_SLOT {
            return;
        }
        let idx = idx as usize;
        if idx == T_ASK_QUICKSAVE || idx == T_ASK_QUICKLOAD {
            let (n, other) = count_markers(value);
            if n > 1 || other {
                return;
            }
        }
        let orig = TEXTS[idx].0;
        for i in 0..TEXTS.len() {
            if TEXTS[i].0 == orig && i != T_STARTUP_CD_ROM && i != T_EMPTY_SLOT {
                if (i == T_ASK_QUICKSAVE || i == T_ASK_QUICKLOAD) && i != idx {
                    let (n, other) = count_markers(value);
                    if n > 1 || other {
                        continue;
                    }
                }
                self.texts[i] = value.to_string();
            }
        }
    }
}

fn count_trailing_bs(s: &str) -> usize {
    s.bytes().rev().take_while(|&c| c == b'\\').count()
}

fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            if b[i + 1] == b'n' {
                out.push(b'\n');
            } else {
                out.push(b[i + 1]);
            }
            i += 2;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}
