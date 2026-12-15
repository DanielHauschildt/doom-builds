//! The patch inside the Freedoom files (spec chapter 15).
use crate::game::Game;
use crate::tables::*;
use crate::wad::name8;

fn number(s: &str) -> i32 {
    let s = s.trim_start();
    let (neg, d) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let mut v = 0i64;
    for c in d.bytes().take_while(|c| c.is_ascii_digit()) {
        v = (v * 10 + (c - b'0') as i64).min(i32::MAX as i64 + 1);
    }
    (if neg { -v } else { v }) as i32
}

/// Splits the text into lines. Inside a text block the backslash is special, so the reader
/// takes lines one at a time.
struct Reader { d: Vec<u8>, pos: usize }
impl Reader {
    fn line(&mut self, ext: bool) -> Option<String> {
        if self.pos >= self.d.len() {
            return None;
        }
        let mut v = Vec::new();
        while self.pos < self.d.len() {
            let c = self.d[self.pos];
            self.pos += 1;
            if c == b'\n' {
                break;
            }
            if c == b'\\' && ext {
                let mut n = self.d.get(self.pos).copied().unwrap_or(b'\n');
                if n == b'\r' && self.d.get(self.pos + 1) == Some(&b'\n') {
                    self.pos += 1;
                    n = b'\n';
                }
                self.pos += 1;
                match n {
                    b'\n' => {
                        while self.pos < self.d.len() && self.d[self.pos].is_ascii_whitespace() && self.d[self.pos] != b'\n' {
                            self.pos += 1;
                        }
                    }
                    b'n' => v.push(b'\n'),
                    c => v.push(c),
                }
                continue;
            }
            v.push(c);
        }
        if v.last() == Some(&b'\r') {
            v.pop();
        }
        Some(v.into_iter().map(|b| b as char).collect())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Block { None, Frame(Option<usize>), Strings, Cheat, Skip }

impl Game {
    pub fn apply_patch(&mut self, lump: usize) {
        let mut d = self.wad.data(lump).to_vec();
        d.retain(|&b| b != 0);
        let mut r = Reader { d, pos: 0 };
        let first = r.line(false).unwrap_or_default();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("This is not a valid dehacked patch file!");
            return;
        }
        let mut block = Block::None;
        let mut allow = false;
        while let Some(line) = r.line(block == Block::Strings) {
            let line = line.trim_start_matches(|c: char| c.is_ascii_whitespace());
            if line.starts_with('#') {
                if line.contains("*allow-extended-strings*") {
                    allow = true;
                }
                continue;
            }
            if line.is_empty() {
                block = Block::None;
                continue;
            }
            if block == Block::None {
                let w = line.split_ascii_whitespace().next().unwrap_or("");
                block = match w.to_ascii_lowercase().as_str() {
                    "frame" => {
                        let n = line.strip_prefix("Frame").and_then(|s| {
                            let s = s.trim_start();
                            (s.starts_with(|c: char| c.is_ascii_digit() || c == '-')).then(|| number(s))
                        });
                        Block::Frame(n.filter(|n| (0..967).contains(n)).map(|n| n as usize))
                    }
                    "[strings]" if allow => Block::Strings,
                    "cheat" => Block::Cheat,
                    "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => Block::Skip,
                    _ => Block::None,
                };
                continue;
            }
            let (name, value) = match line.split_once('=') {
                Some((a, b)) => (a.trim_matches(|c: char| c.is_ascii_whitespace()), b.trim_matches(|c: char| c.is_ascii_whitespace())),
                None => continue,
            };
            match block {
                Block::Frame(Some(966)) => {
                    let v = number(value);
                    let w = &mut self.weapons[0];
                    match name.to_ascii_lowercase().as_str() {
                        "duration" => w.ammo = v,
                        "codep frame" => w.up = v as usize,
                        "next frame" => w.down = v as usize,
                        "unknown 1" => w.ready = v as usize,
                        "unknown 2" => w.atk = v as usize,
                        _ => {
                            eprintln!("bad name in state 966 of the patch");
                            return;
                        }
                    }
                }
                Block::Frame(Some(n)) => {
                    let v = number(value);
                    let s = &mut self.states[n];
                    match name.to_ascii_lowercase().as_str() {
                        "sprite number" => s.sprite = v,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v as usize,
                        "unknown 1" => s.misc1 = v,
                        "unknown 2" => s.misc2 = v,
                        _ => {}
                    }
                }
                Block::Strings => self.patch_text(name, value),
                Block::Cheat => {
                    if !self.cheats.locked {
                        let bytes: Vec<u8> = value.chars().map(|c| c as u32 as u8).collect();
                        self.cheats.patch(name, &bytes);
                    }
                }
                _ => {}
            }
        }
    }

    fn patch_text(&mut self, name: &str, value: &str) {
        if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
            return;
        }
        if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
            let n = name8(value);
            let n: String = n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
            self.deh_extra.insert(name.to_string(), n);
            return;
        }
        let (key, orig) = match TEXTS.iter().find(|t| t.2 == name) {
            Some(t) => (t.0, t.1),
            None => return,
        };
        if key == "startup CD-ROM" {
            return;
        }
        if key == "ask quicksave" || key == "ask quickload" {
            let markers = value.replace("%%", "").matches('%').count();
            let s = value.matches("%s").count();
            if s > 1 || markers != s {
                return;
            }
        }
        for t in TEXTS.iter().filter(|t| t.1 == orig && !t.2.starts_with("HUSTR_CHATMACRO") && t.2 != "EMPTYSTRING") {
            self.texts.insert(t.0, value.to_string());
        }
    }
}
