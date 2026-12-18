//! The DEHACKED subset of chapter 15.
use super::info::*;
use super::*;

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

fn parse_int(v: &str) -> i32 {
    let b = v.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut n: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        n = (n * 10 + (b[i] - b'0') as i64) & 0xffff_ffff;
        i += 1;
    }
    let n = n as u32 as i32;
    if neg { n.wrapping_neg() } else { n }
}

#[derive(PartialEq)]
enum Block {
    None,
    Frame(Option<usize>),
    Text,
    Cheat,
    Skip,
}

impl Game {
    pub fn init_cheat_codes(&mut self) {
        self.cheat_codes = CHEAT_NAMES.iter().map(|(n, c)| (n.to_string(), c.as_bytes().to_vec())).collect();
    }

    /// Applies the patch text. Returns an error message if reading stopped.
    pub fn apply_dehacked(&mut self, data: &[u8], use_cheats: bool) -> Result<(), String> {
        let text: Vec<u8> = data.iter().copied().filter(|&c| c != 0).collect();
        let text = String::from_utf8_lossy(&text).to_string();
        let mut raw_lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if raw_lines.is_empty() {
            return Err("empty patch".into());
        }
        let first = raw_lines.remove(0);
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            return Err("not a DeHackEd patch".into());
        }
        let mut extended = false;
        let mut block = Block::None;
        let english: Vec<(&'static str, &'static str, &'static str)> = TEXTS.to_vec();
        let mut i = 0;
        while i < raw_lines.len() {
            let mut line = raw_lines[i].clone();
            i += 1;
            // backslash handling inside a text block (and joining lines)
            if block == Block::Text {
                let mut out = String::new();
                loop {
                    let chars: Vec<char> = line.chars().collect();
                    let mut k = 0;
                    let mut joined = false;
                    while k < chars.len() {
                        if chars[k] == '\\' {
                            if k + 1 == chars.len() {
                                joined = true;
                                k += 1;
                                continue;
                            }
                            if chars[k + 1] == 'n' {
                                out.push('\n');
                            } else {
                                out.push(chars[k + 1]);
                            }
                            k += 2;
                            continue;
                        }
                        out.push(chars[k]);
                        k += 1;
                    }
                    if joined && i < raw_lines.len() {
                        line = raw_lines[i].trim_start().to_string();
                        i += 1;
                        continue;
                    }
                    break;
                }
                let t = out.trim_start().to_string();
                if t.is_empty() {
                    block = Block::None;
                    continue;
                }
                if t.starts_with('#') && !raw_lines[i - 1].contains('\\') {
                    if t.contains("*allow-extended-strings*") {
                        extended = true;
                    }
                    continue;
                }
                if let Some(eq) = t.find('=') {
                    let name = t[..eq].trim();
                    let value = t[eq + 1..].trim().to_string();
                    self.deh_text(&english, name, value);
                }
                continue;
            }
            let t = line.trim_start();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if t.is_empty() {
                block = Block::None;
                continue;
            }
            match &block {
                Block::None => {
                    let word = t.split_whitespace().next().unwrap_or("");
                    let lw = word.to_ascii_lowercase();
                    if lw == "frame" {
                        let num = t[word.len()..].trim().split_whitespace().next().and_then(|s| s.parse::<i64>().ok());
                        let ok = word == "Frame";
                        block = Block::Frame(match num {
                            Some(n) if ok && (0..=966).contains(&n) => Some(n as usize),
                            _ => None,
                        });
                    } else if lw == "[strings]" {
                        if extended {
                            block = Block::Text;
                        }
                    } else if lw == "cheat" {
                        block = Block::Cheat;
                    } else if matches!(lw.as_str(), "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer") {
                        block = Block::Skip;
                    }
                }
                Block::Frame(n) => {
                    let Some(n) = *n else { continue };
                    let Some(eq) = t.find('=') else { continue };
                    let name = t[..eq].trim().to_ascii_lowercase();
                    let v = parse_int(t[eq + 1..].trim());
                    if n == 966 {
                        let w = &mut self.weaponinfo[0];
                        match name.as_str() {
                            "duration" => w.ammo = v as usize,
                            "codep frame" => w.upstate = v as usize,
                            "next frame" => w.downstate = v as usize,
                            "unknown 1" => w.readystate = v as usize,
                            "unknown 2" => w.atkstate = v as usize,
                            _ => return Err(format!("bad name {} for frame 966", name)),
                        }
                        continue;
                    }
                    let s = &mut self.states[n];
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
                Block::Cheat => {
                    if !use_cheats {
                        continue;
                    }
                    let Some(eq) = t.find('=') else { continue };
                    let name = t[..eq].trim().to_ascii_lowercase();
                    let value = t[eq + 1..].trim();
                    if let Some(c) = self.cheat_codes.iter_mut().find(|(n, _)| n.to_ascii_lowercase() == name) {
                        let orig_len = CHEAT_NAMES.iter().find(|(n, _)| n.to_ascii_lowercase() == name).map(|(_, o)| o.len()).unwrap_or(0);
                        let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                        code.truncate(orig_len);
                        c.1 = code;
                    }
                }
                Block::Text | Block::Skip => {}
            }
        }
        Ok(())
    }

    fn deh_text(&mut self, english: &[(&'static str, &'static str, &'static str)], name: &str, value: String) {
        match name {
            "BGFLATE1" | "BGFLATE2" | "BGFLATE3" | "BGFLATE4" | "BGFLAT06" | "BGFLAT11" | "BGFLAT20" | "BGFLAT30" | "BGFLAT15" | "BGFLAT31" | "BGCASTCALL" => {
                let key: &'static str = Box::leak(name.to_string().into_boxed_str());
                self.texts.insert(key, value);
                return;
            }
            "EMPTYSTRING" => return,
            n if n.starts_with("HUSTR_CHATMACRO") => return,
            _ => {}
        }
        let Some(&(key, eng, _)) = english.iter().find(|(_, _, p)| *p == name) else { return };
        if key == "startup CD-ROM" {
            return;
        }
        if key == "ask quicksave" || key == "ask quickload" {
            let n = value.matches('%').count();
            let s = value.matches("%s").count();
            if s > 1 || n != s {
                return;
            }
        }
        for (k, e, _) in english.iter() {
            if *e == eng {
                self.texts.insert(*k, value.clone());
            }
        }
    }
}
