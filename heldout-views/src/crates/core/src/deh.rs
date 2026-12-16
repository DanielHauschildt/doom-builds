//! Chapter 15: the patch inside a game file.
use crate::cheat::CODES;
use crate::tables::*;
use crate::*;

#[derive(PartialEq)]
enum Block { None, Skip, Frame(Option<usize>), Texts, Cheat }

fn number(s: &str) -> i32 {
    let s = s.trim_start();
    let (neg, d) = match s.as_bytes().first() { Some(b'-') => (true, &s[1..]), Some(b'+') => (false, &s[1..]), _ => (false, s) };
    let n = d.bytes().take_while(|c| c.is_ascii_digit()).fold(0i64, |n, c| (n * 10 + (c - 48) as i64).min(1 << 33));
    (if neg { -n } else { n }) as i32
}
fn is_space(c: char) -> bool { matches!(c, ' ' | '\t' | '\r' | '\x0b' | '\x0c' | '\n') }

impl Game {
    pub fn apply_patch(&mut self, data: &[u8]) {
        let text: String = data.iter().filter(|&&c| c != 0).map(|&c| c as char).collect();
        let text = text.replace("\r\n", "\n");
        let mut it = text.split('\n');
        let first = it.next().unwrap_or("");
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            return;
        }
        let mut block = Block::None;
        let mut strings = false;
        while let Some(l) = it.next() {
            let mut line = if block == Block::Texts { join(l, &mut it) } else { l.to_string() };
            line = line.trim_start_matches(is_space).to_string();
            if line.starts_with('#') {
                strings |= line.contains("*allow-extended-strings*");
                continue;
            }
            if line.is_empty() {
                block = Block::None;
                continue;
            }
            if block == Block::None {
                let w = line.split(is_space).next().unwrap_or("");
                block = match w.to_ascii_lowercase().as_str() {
                    "frame" => {
                        let r = line[w.len()..].trim_start_matches(is_space);
                        let n = number(r);
                        let ok = w == "Frame" && r.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') && (0..STATES.len() as i32).contains(&n);
                        Block::Frame(if ok { Some(n as usize) } else { None })
                    }
                    "[strings]" if strings => Block::Texts,
                    "cheat" => Block::Cheat,
                    "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => Block::Skip,
                    _ => Block::None,
                };
                continue;
            }
            let Some((name, value)) = line.split_once('=') else { continue };
            let (name, value) = (name.trim_matches(is_space), value.trim_matches(is_space));
            match block {
                Block::Frame(Some(n)) => {
                    if !self.patch_frame(n, name, number(value)) {
                        return;
                    }
                }
                Block::Texts => self.patch_text(name, value),
                Block::Cheat => {
                    if !self.opt.nocheats {
                        if let Some(i) = CODES.iter().position(|c| c.0.eq_ignore_ascii_case(name)) {
                            let v: Vec<u8> = value.chars().map(|c| c as u32 as u8).take_while(|&c| c != 255).take(CODES[i].1.len()).collect();
                            self.cheatcodes[i] = v;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    fn patch_frame(&mut self, n: usize, name: &str, v: i32) -> bool {
        let name = name.to_ascii_lowercase();
        if n == STATES.len() - 1 {
            let w = &mut self.weapons[0];
            match name.as_str() {
                "duration" => w.ammo = v,
                "codep frame" => w.up = v,
                "next frame" => w.down = v,
                "unknown 1" => w.ready = v,
                "unknown 2" => w.fire = v,
                _ => return false,
            }
            return true;
        }
        let s = &mut self.states[n];
        match name.as_str() {
            "sprite number" => s.sprite = v,
            "sprite subnumber" => s.frame = v,
            "duration" => s.tics = v,
            "next frame" => s.next = v,
            "unknown 1" => s.misc1 = v,
            "unknown 2" => s.misc2 = v,
            _ => {}
        }
        true
    }
    fn patch_text(&mut self, name: &str, value: &str) {
        if name.starts_with("BG") {
            if let Some(k) = ["BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30", "BGFLAT15", "BGFLAT31", "BGCASTCALL"].iter().find(|k| **k == name) {
                self.backgrounds.insert(k, value.to_string());
            }
            return;
        }
        if name.is_empty() || name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
            return;
        }
        let Some(t) = TEXTS.iter().find(|t| t.2 == name) else { return };
        if t.0 == "startup CD-ROM" {
            return;
        }
        if t.0 == "ask quicksave" || t.0 == "ask quickload" {
            let rest = value.replacen("%s", "", 1).replace("%%", "");
            if rest.contains('%') {
                return;
            }
        }
        // every text with the same wording changes
        for u in TEXTS.iter().filter(|u| u.1 == t.1) {
            self.texts.insert(u.0, value.to_string());
        }
    }
}
/// A line of a text block: the rules for the backslash.
fn join<'a>(first: &str, it: &mut impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    let mut l = first.trim_start_matches(is_space).to_string();
    loop {
        let mut c = l.chars();
        let mut go_on = false;
        while let Some(x) = c.next() {
            if x != '\\' {
                out.push(x);
                continue;
            }
            match c.next() {
                Some('n') => out.push('\n'),
                Some(y) => out.push(y),
                None => go_on = true,
            }
        }
        if !go_on {
            return out;
        }
        match it.next() {
            Some(n) => l = n.trim_start_matches(is_space).to_string(),
            None => return out,
        }
    }
}
