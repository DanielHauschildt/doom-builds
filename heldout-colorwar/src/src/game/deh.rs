//! Patches inside game files (chapter 15), and the texts they can change.
use super::tables::*;
use std::collections::HashMap;

pub struct Texts {
    map: HashMap<&'static str, String>,
    /// backgrounds of the finale, by patch name
    pub bg: HashMap<String, String>,
}

impl Default for Texts {
    fn default() -> Self {
        Texts { map: TEXTS.iter().map(|t| (t.0, t.1.to_string())).collect(), bg: HashMap::new() }
    }
}

impl Texts {
    pub fn get(&self, key: &str) -> &str {
        self.map.get(key).map(|s| s.as_str()).unwrap_or("")
    }
    fn patch(&mut self, name: &str, value: &str) {
        if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
            self.bg.insert(name.into(), value.into());
            return;
        }
        let Some(t) = TEXTS.iter().find(|t| t.2 == name) else { return };
        if t.0 == "startup CD-ROM" || name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
            return;
        }
        if t.0 == "ask quicksave" || t.0 == "ask quickload" {
            let marks = value.replace("%%", "").matches('%').count();
            if marks > 1 || (marks == 1 && !value.contains("%s")) {
                return;
            }
        }
        for o in TEXTS.iter().filter(|o| o.1 == t.1) {
            if !matches!(o.0, "empty slot" | "startup CD-ROM") && !o.0.starts_with("chat macro") {
                self.map.insert(o.0, value.to_string());
            }
        }
    }
}

/// The key sequences of the cheats, in the order of chapter 15 §5.
pub const CHEATS: [(&str, &str); 16] = [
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
];

pub struct Patchable {
    pub states: Vec<State>,
    pub weapons: Vec<Weapon>,
    pub texts: Texts,
    /// key sequences; None: can never work
    pub cheats: Vec<Option<Vec<u8>>>,
    pub map_cheat: Vec<u8>,
}

impl Default for Patchable {
    fn default() -> Self {
        Patchable {
            states: STATES.to_vec(),
            weapons: WEAPONS.to_vec(),
            texts: Texts::default(),
            cheats: CHEATS.iter().map(|c| Some(c.1.as_bytes().to_vec())).collect(),
            map_cheat: b"iddt".to_vec(),
        }
    }
}

fn number(s: &str) -> i32 {
    let s = s.trim_start();
    let (neg, d) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let n = d.bytes().take_while(|c| c.is_ascii_digit()).fold(0i64, |a, c| (a * 10 + (c - b'0') as i64).min(1 << 40));
    (if neg { -n } else { n }) as i32
}

enum Block {
    None,
    Skip,
    Frame(Option<usize>),
    Strings,
    Cheat,
}

impl Patchable {
    pub fn apply(&mut self, lump: &[u8], nocheats: bool) {
        let text: String = lump.iter().filter(|&&c| c != 0).map(|&c| c as char).collect();
        let mut lines = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l));
        let first = lines.next().unwrap_or("");
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("This is not a valid dehacked patch file!");
            return;
        }
        let mut ext = false;
        let mut block = Block::None;
        while let Some(raw) = lines.next() {
            let mut line = raw.trim_start().to_string();
            if matches!(block, Block::Strings) && !line.starts_with('#') {
                // the backslash joins lines before the line is looked at
                while line.len() - line.trim_end_matches('\\').len() & 1 == 1 {
                    line.pop();
                    match lines.next() {
                        Some(l) => line.push_str(l.trim_start()),
                        None => break,
                    }
                }
            }
            if line.starts_with('#') {
                if line.contains("*allow-extended-strings*") {
                    ext = true;
                }
                continue;
            }
            if line.trim().is_empty() {
                block = Block::None;
                continue;
            }
            if let Block::None = block {
                let word = line.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
                block = match word.as_str() {
                    "frame" => {
                        let n = line.strip_prefix("Frame").map(|r| r.trim()).filter(|r| r.starts_with(|c: char| c.is_ascii_digit())).map(number);
                        Block::Frame(n.filter(|&n| (0..967).contains(&n)).map(|n| n as usize))
                    }
                    "[strings]" if ext => Block::Strings,
                    "cheat" => Block::Cheat,
                    "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => Block::Skip,
                    _ => Block::None,
                };
                continue;
            }
            let Some((name, value)) = line.split_once('=') else { continue };
            let (name, value) = (name.trim(), value.trim());
            match block {
                Block::Frame(Some(966)) => {
                    let v = number(value);
                    let w = &mut self.weapons[0];
                    match name.to_ascii_lowercase().as_str() {
                        "duration" => w.ammo = v,
                        "codep frame" => w.up = v as u16,
                        "next frame" => w.down = v as u16,
                        "unknown 1" => w.ready = v as u16,
                        "unknown 2" => w.atk = v as u16,
                        _ => return,
                    }
                }
                Block::Frame(Some(n)) => {
                    let v = number(value);
                    let s = &mut self.states[n];
                    match name.to_ascii_lowercase().as_str() {
                        "sprite number" => s.sprite = v as u16,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v as u16,
                        "unknown 1" => s.misc1 = v,
                        "unknown 2" => s.misc2 = v,
                        _ => {}
                    }
                }
                Block::Strings => {
                    let mut v = String::new();
                    let mut it = value.chars();
                    while let Some(c) = it.next() {
                        if c == '\\' {
                            match it.next() {
                                Some('n') => v.push('\n'),
                                Some(c) => v.push(c),
                                None => {}
                            }
                        } else {
                            v.push(c);
                        }
                    }
                    self.texts.patch(name, v.trim());
                }
                Block::Cheat if !nocheats => {
                    let n = name.to_ascii_lowercase();
                    let code: Vec<u8> = value.chars().map(|c| c as u32 as u8).take_while(|&c| c != 255).collect();
                    if n == "map cheat" {
                        self.map_cheat = code.into_iter().take(4).collect();
                    } else if let Some(i) = CHEATS.iter().position(|c| c.0 == n) {
                        let full = CHEATS[i].1.len();
                        let code: Vec<u8> = code.into_iter().take(full).collect();
                        self.cheats[i] = if (i == 0 || i == 14) && code.len() < full { None } else { Some(code) };
                    }
                }
                _ => {}
            }
        }
    }
}
