//! Patches inside game files (chapter 15, chapter 16 §16.2.4).
//!
//! Entry points:
//! - `Game::apply_version_patches(&mut self)`: call once at startup, after the
//!   game file is loaded and the version chosen, before anything uses `info`.
//!   Applies the `DEHACKED` lump when the game file has a `FREEDOOM` lump
//!   (Hacx: always its `DEHACKED` lump), unless `-nodeh`. `-nocheats` (read
//!   from `self.args`) makes the cheat blocks have no effect. Chex Quest and
//!   1.2 need separate patch files, which this engine refuses (fatal).
//! - `apply_dehacked(info, text, allow_cheats)`: applies one patch text.
//!
//! Notes for the cheat code reader: a patched code is stored in
//! `info.cheats` already cut to the length of the original code and before
//! any byte 255. For `Change music` and `Level Warp` a code shorter than the
//! original means the cheat never works; an empty code for the others means
//! the cheat works at every key.
use super::defs::GameVersion;
use super::info::Info;
use super::tables;
use super::Game;

impl Game {
    pub fn apply_version_patches(&mut self) {
        if self.args.has("-nodeh") {
            return;
        }
        let allow_cheats = !self.args.has("-nocheats");
        let freedoom = self.wad.check_num("FREEDOOM").is_some();
        if freedoom || self.version == GameVersion::Hacx {
            if let Some(n) = self.wad.check_num("DEHACKED") {
                let data = self.wad.lump(n).to_vec();
                apply_dehacked(&mut self.info, &data, allow_cheats);
            }
        }
        if self.version == GameVersion::Chex {
            crate::fatal("Chex Quest needs chex.deh, which this engine doesn't support");
        }
        if self.version == GameVersion::V12 {
            crate::fatal("Version 1.2 needs doom12.deh, which this engine doesn't support");
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Block {
    None,
    Frame(Option<usize>),
    Strings,
    Cheat,
    Skip,
}

/// Bytes to a string, one char per byte (the game's font is byte based).
fn latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}

fn is_ws(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == 0x0b || c == 0x0c || c == b'\r'
}

fn trim(mut b: &[u8]) -> &[u8] {
    while let Some((&c, rest)) = b.split_first() {
        if is_ws(c) {
            b = rest;
        } else {
            break;
        }
    }
    while let Some((&c, rest)) = b.split_last() {
        if is_ws(c) {
            b = rest;
        } else {
            break;
        }
    }
    b
}

/// A whole number: optional sign and digits; stops at the first other
/// character; without digits it is 0. Returns also whether digits were seen.
fn parse_int(b: &[u8]) -> (i32, bool) {
    let b = trim(b);
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    let mut any = false;
    while i < b.len() && b[i].is_ascii_digit() {
        v = (v * 10 + (b[i] - b'0') as i64) & 0xffff_ffff_ffff;
        any = true;
        i += 1;
    }
    let v = if neg { -v } else { v };
    (v as i32, any)
}

/// Process backslashes in a text-block line. Returns the text and whether
/// the line ended with a joining backslash.
fn unescape(line: &[u8]) -> (Vec<u8>, bool) {
    let mut out = Vec::with_capacity(line.len());
    let mut i = 0;
    while i < line.len() {
        let c = line[i];
        if c == b'\\' {
            if i + 1 >= line.len() {
                return (out, true);
            }
            let n = line[i + 1];
            if n == b'n' {
                out.push(b'\n');
            } else {
                out.push(n);
            }
            i += 2;
        } else {
            out.push(c);
            i += 1;
        }
    }
    (out, false)
}

fn placeholders_ok(v: &[u8]) -> bool {
    let mut s_count = 0;
    let mut i = 0;
    while i < v.len() {
        if v[i] == b'%' {
            if i + 1 < v.len() && v[i + 1] == b's' {
                s_count += 1;
                i += 2;
                continue;
            }
            return false;
        }
        i += 1;
    }
    s_count <= 1
}

/// Applies one patch text to `info` (chapter 15).
pub fn apply_dehacked(info: &mut Info, data: &[u8], allow_cheats: bool) {
    // physical lines: split at LF, drop CR before it and all zero bytes
    let mut lines: Vec<Vec<u8>> = Vec::new();
    for raw in data.split(|&c| c == b'\n') {
        let mut l: Vec<u8> = raw.iter().copied().filter(|&c| c != 0).collect();
        if l.last() == Some(&b'\r') {
            l.pop();
        }
        lines.push(l);
    }
    if data.ends_with(b"\n") {
        lines.pop();
    }
    if lines.is_empty() {
        return;
    }
    let first = &lines[0];
    if first != b"Patch File for DeHackEd v3.0" && first != b"Patch File for DeHackEd v2.3" {
        return;
    }
    let orig_text = |key: &str| tables::TEXTS.iter().find(|t| t.0 == key).map(|t| t.1);

    let mut extended = false;
    let mut block = Block::None;
    let mut li = 1;
    while li < lines.len() {
        let mut line = lines[li].clone();
        li += 1;
        if block == Block::Strings {
            let (mut text, mut join) = unescape(&line);
            while join && li < lines.len() {
                let next = &lines[li];
                li += 1;
                let start = next.iter().position(|&c| !is_ws(c)).unwrap_or(next.len());
                let (t2, j2) = unescape(&next[start..]);
                text.extend_from_slice(&t2);
                join = j2;
            }
            line = text;
        }
        let start = line.iter().position(|&c| !is_ws(c)).unwrap_or(line.len());
        let l = &line[start..];
        if l.first() == Some(&b'#') {
            if l.windows(24).any(|w| w == b"*allow-extended-strings*") {
                extended = true;
            }
            continue;
        }
        if trim(l).is_empty() {
            block = Block::None;
            continue;
        }
        if block == Block::None {
            let word_end = l.iter().position(|&c| is_ws(c)).unwrap_or(l.len());
            let word = &l[..word_end];
            let lw = word.to_ascii_lowercase();
            match &lw[..] {
                b"frame" => {
                    let rest = &l[word_end..];
                    let (n, any) = parse_int(rest);
                    let ok = word == b"Frame" && any && (0..=966).contains(&n);
                    block = Block::Frame(if ok { Some(n as usize) } else { None });
                }
                b"[strings]" if extended => block = Block::Strings,
                b"cheat" => block = Block::Cheat,
                b"thing" | b"weapon" | b"ammo" | b"misc" | b"sound" | b"text" | b"pointer" => block = Block::Skip,
                _ => {}
            }
            continue;
        }
        let Some(eq) = l.iter().position(|&c| c == b'=') else { continue };
        let name = trim(&l[..eq]);
        let value = trim(&l[eq + 1..]);
        match block {
            Block::Frame(Some(n)) => {
                let lname = latin1(name).to_ascii_lowercase();
                let (v, _) = parse_int(value);
                if n == 966 {
                    let w = &mut info.weapons[0];
                    match &lname[..] {
                        "duration" => w.ammo = v,
                        "codep frame" => w.upstate = v,
                        "next frame" => w.downstate = v,
                        "unknown 1" => w.readystate = v,
                        "unknown 2" => w.atkstate = v,
                        _ => return, // an error ends the patch
                    }
                    continue;
                }
                let st = &mut info.states[n];
                match &lname[..] {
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
                let name = latin1(name);
                let val = latin1(value);
                if let Some(bg) = info.bg_flats.iter_mut().find(|(k, _)| *k == name) {
                    bg.1 = val;
                    continue;
                }
                if name.is_empty() || name == "D_CDROM" {
                    continue;
                }
                let Some(entry) = tables::TEXTS.iter().find(|t| t.2 == name) else { continue };
                if (entry.0 == "ask quicksave" || entry.0 == "ask quickload") && !placeholders_ok(value) {
                    continue;
                }
                let wording = entry.1;
                for (key, text) in info.texts.iter_mut() {
                    if *key == "empty slot" || *key == "startup CD-ROM" {
                        continue;
                    }
                    if orig_text(key) == Some(wording) {
                        if (*key == "ask quicksave" || *key == "ask quickload") && !placeholders_ok(value) {
                            continue;
                        }
                        *text = val.clone();
                    }
                }
            }
            Block::Cheat => {
                if !allow_cheats {
                    continue;
                }
                let lname = latin1(name).to_ascii_lowercase();
                let Some(orig) = original_cheat(&lname) else { continue };
                let mut code: Vec<u8> = value.iter().copied().take_while(|&c| c != 255).collect();
                code.truncate(orig.len());
                if let Some(c) = info.cheats.iter_mut().find(|(k, _)| k.to_ascii_lowercase() == lname) {
                    c.1 = code;
                }
            }
            _ => {}
        }
    }
}

fn original_cheat(lname: &str) -> Option<&'static str> {
    const CHEATS: [(&str, &str); 17] = [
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
    CHEATS.iter().find(|c| c.0 == lname).map(|c| c.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::wad::Wad;

    #[test]
    fn freedoom_patches() {
        for (f, idclip) in [("freedoom1.wad", true), ("freedoom2.wad", false)] {
            let path = format!("{}/spec/iwads/{}", std::env::var("HOME").unwrap(), f);
            let mut w = Wad::default();
            if w.add_file(&path).is_err() {
                return;
            }
            let n = w.check_num("DEHACKED").expect("lump");
            let mut info = Info::new();
            apply_dehacked(&mut info, w.lump(n), true);
            assert_eq!(info.states[47].tics, 4);
            assert_eq!(info.states[48].tics, 3);
            for s in [185, 419, 685, 687, 689] {
                assert_eq!(info.states[s].frame, 32773);
            }
            assert_ne!(info.text("pickup green armor"), "Picked up the armor.");
            assert_eq!(info.cheat("No Clipping 1") == b"idclip", idclip);
            if !idclip {
                assert_eq!(info.cheat("No Clipping 2"), b"idclip");
            }
            println!("{}: {:?}", f, info.text("finale E1"));
        }
    }
}
