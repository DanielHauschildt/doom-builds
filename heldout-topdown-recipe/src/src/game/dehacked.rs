//! DEHACKED patches inside game files (chapter 15).
use super::Game;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Block {
    None,
    Frame(Option<usize>),
    Strings,
    Cheat,
    Skip,
}

const NUMSTATES: usize = 967;

/// Whole number with optional sign; reading stops at the first other character (§3).
fn parse_num(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = (v * 10 + (b[i] - b'0') as i64).min(i32::MAX as i64);
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}

/// Backslash rules of §4 applied to one joined text line.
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
        } else {
            out.push(c);
        }
    }
    out
}

impl Game {
    /// Applies a patch text (chapter 15). Errors end the reading but keep what was changed.
    pub fn apply_dehacked(&mut self, text: &str, nocheats: bool) {
        // lines: split at line feeds, drop a carriage return before it and all zero bytes
        let raw: Vec<String> = text
            .split('\n')
            .map(|l| {
                let l: String = l.chars().filter(|&c| c != '\0').collect();
                l.strip_suffix('\r').map(|s| s.to_string()).unwrap_or(l)
            })
            .collect();
        if raw.is_empty() {
            return;
        }
        let first = raw[0].as_str();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("DEHACKED: wrong first line, patch ignored");
            return;
        }
        let mut extended = false;
        let mut block = Block::None;
        let mut i = 1;
        while i < raw.len() {
            // a text block joins lines ending in a backslash before anything else is looked at
            let mut line = raw[i].clone();
            i += 1;
            if block == Block::Strings {
                while line.ends_with('\\') && i < raw.len() {
                    line.pop();
                    line.push_str(raw[i].trim_start());
                    i += 1;
                }
                if line.ends_with('\\') {
                    line.pop();
                }
            }
            let t = line.trim_start();
            if t.starts_with('#') {
                if t.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if t.trim_end().is_empty() {
                block = Block::None;
                continue;
            }
            if block == Block::None {
                let word = t.split_whitespace().next().unwrap_or("");
                let lw = word.to_ascii_lowercase();
                block = match lw.as_str() {
                    "frame" => {
                        let num = t[word.len()..].trim();
                        let ok = word == "Frame" && !num.is_empty() && num.bytes().all(|c| c.is_ascii_digit());
                        let n = if ok { num.parse::<usize>().ok().filter(|&n| n < NUMSTATES) } else { None };
                        Block::Frame(n)
                    }
                    "[strings]" if extended => Block::Strings,
                    "cheat" => Block::Cheat,
                    "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => Block::Skip,
                    _ => Block::None,
                };
                continue;
            }
            let Some(eq) = t.find('=') else { continue };
            let name = t[..eq].trim();
            let value_raw = t[eq + 1..].trim();
            match block {
                Block::Frame(None) | Block::Skip | Block::None => {}
                Block::Frame(Some(n)) => {
                    let v = parse_num(value_raw);
                    let ln = name.to_ascii_lowercase();
                    if n == NUMSTATES - 1 {
                        // the original mistake: state 966 changes the fist (§3)
                        let w = &mut self.weaponinfo[0];
                        match ln.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => {
                                eprintln!("DEHACKED: invalid name '{}' for frame {}; rest of patch ignored", name, n);
                                return;
                            }
                        }
                        continue;
                    }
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
                Block::Strings => {
                    let value = unescape(value_raw).trim().to_string();
                    self.deh_text(&unescape(name), value);
                }
                Block::Cheat => {
                    if nocheats {
                        continue;
                    }
                    self.cheat_codes.set(name, value_raw.as_bytes());
                }
            }
        }
    }

    fn deh_text(&mut self, name: &str, value: String) {
        self.texts.set(name, &value);
    }
}


#[cfg(test)]
mod tests {
    use super::super::flow::Args;
    use super::super::Game;

    fn game(extra: &[&str]) -> Game {
        let home = std::env::var("HOME").unwrap();
        let mut a = vec!["-iwad".to_string(), format!("{}/spec/iwads/freedoom1.wad", home)];
        a.extend(extra.iter().map(|s| s.to_string()));
        Game::new(&Args::new(a).unwrap()).unwrap()
    }

    #[test]
    fn freedoom_patch() {
        let g = game(&[]);
        assert_eq!(g.states[47].tics, 4);
        assert_eq!(g.states[48].tics, 3);
        for s in [185, 419, 685, 687, 689] {
            assert_eq!(g.states[s].frame, 32773);
        }
        assert_eq!(g.cheat_codes.noclip1.seq, b"idclip");
        assert_eq!(g.cheat_codes.noclip2.seq, b"idspis");
        assert_ne!(g.text("GOTARMOR"), "Picked up the armor.");
        let g = game(&["-nodeh"]);
        assert_eq!(g.states[47].tics, 5);
        assert_eq!(g.text("GOTARMOR"), "Picked up the armor.");
    }

    #[test]
    fn rules() {
        let mut g = game(&["-nodeh"]);
        let p = "Patch File for DeHackEd v3.0\n# *allow-extended-strings*\nframe 10\nDuration = 9\n\nFrame 11\nduration = -3x\nNext Frame=abc\n\n[STRINGS]\nGOTARMOR = a\\\n   b\\nc \\\nQSPROMPT = x %d %s\nQLPROMPT = y %s\n\nFrame 966\nDuration = 2\nSprite number = 1\n\nFrame 12\nDuration = 77\n";
        let t10 = g.states[10].tics;
        g.apply_dehacked(p, false);
        assert_eq!(g.states[10].tics, t10); // "frame" in lower case has no effect
        assert_eq!(g.states[11].tics, -3);
        assert_eq!(g.states[11].next, 0);
        assert_eq!(g.text("GOTARMOR"), "ab\nc QSPROMPT = x %d %s");
        assert_eq!(g.text("QLPROMPT"), "y %s");
        assert_eq!(g.weaponinfo[0].ammo, 2);
        assert_ne!(g.states[12].tics, 77); // reading ended at the error
    }
}
