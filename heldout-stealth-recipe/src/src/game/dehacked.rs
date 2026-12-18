//! The DEHACKED subset (chapter 15).
use crate::game::Info;
use crate::tables::TEXTS;

const CHEAT_NAMES: [&str; 17] = ["Change music", "Chainsaw", "God mode", "Ammo & Keys", "Ammo", "No Clipping 1", "No Clipping 2", "Invincibility",
    "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles", "BEHOLD menu", "Level Warp", "Player Position", "Map cheat"];

fn parse_int(v: &str) -> i32 {
    let b = v.as_bytes();
    let mut i = 0; let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') { neg = b[i] == b'-'; i += 1; }
    let mut n: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() { n = (n * 10 + (b[i] - b'0') as i64) & 0xffff_ffff; i += 1; }
    let n = n as i32;
    if neg { n.wrapping_neg() } else { n }
}

/// Apply a DEHACKED lump. `use_cheats` false with -nocheats.
pub fn apply(info: &mut Info, lump: &[u8], use_cheats: bool) {
    // split into lines, handle \r, NUL, and backslash continuation
    let text: Vec<u8> = lump.iter().copied().filter(|&c| c != 0).collect();
    let raw_lines: Vec<String> = String::from_utf8_lossy(&text).split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    if raw_lines.is_empty() { return; }
    let first = raw_lines[0].as_str();
    if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" { eprintln!("DEHACKED: wrong first line"); return; }
    // join continuations and decode escapes
    let mut lines: Vec<String> = Vec::new();
    let mut i = 1;
    while i < raw_lines.len() {
        let mut out = String::new();
        let mut cur = raw_lines[i].clone();
        loop {
            let chars: Vec<char> = cur.chars().collect();
            let mut k = 0; let mut joined = false;
            while k < chars.len() {
                if chars[k] == '\\' {
                    if k + 1 == chars.len() { joined = true; break; }
                    if chars[k + 1] == 'n' { out.push('\n'); } else { out.push(chars[k + 1]); }
                    k += 2;
                } else { out.push(chars[k]); k += 1; }
            }
            if joined && i + 1 < raw_lines.len() { i += 1; cur = raw_lines[i].trim_start().to_string(); } else { break; }
        }
        lines.push(out);
        i += 1;
    }
    #[derive(PartialEq)] enum B { None, Frame(Option<usize>), Text, Cheat, Skip }
    let mut block = B::None;
    let mut ext = false;
    for line in lines {
        let l = line.trim_start_matches(|c: char| c == ' ' || c == '\t');
        if l.starts_with('#') { if l.contains("*allow-extended-strings*") { ext = true; } continue; }
        if l.trim().is_empty() { block = B::None; continue; }
        if block == B::None {
            let w = l.split_whitespace().next().unwrap_or("");
            let wl = w.to_ascii_lowercase();
            block = match wl.as_str() {
                "frame" => {
                    let n = l.split_whitespace().nth(1).and_then(|x| x.parse::<i64>().ok());
                    if w == "Frame" { B::Frame(n.filter(|&n| (0..=966).contains(&n)).map(|n| n as usize)) } else { B::Frame(None) }
                }
                "[strings]" if ext => B::Text,
                "cheat" => B::Cheat,
                "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => B::Skip,
                _ => B::None,
            };
            continue;
        }
        let Some(eq) = l.find('=') else { continue };
        let name = l[..eq].trim(); let value = l[eq + 1..].trim();
        match &block {
            B::Frame(Some(n)) => {
                let v = parse_int(value);
                let nl = name.to_ascii_lowercase();
                if *n == 966 {
                    let w = &mut info.weapons[0];
                    match nl.as_str() {
                        "duration" => w.ammo = v, "codep frame" => w.upstate = v, "next frame" => w.downstate = v,
                        "unknown 1" => w.readystate = v, "unknown 2" => w.atkstate = v,
                        _ => { eprintln!("DEHACKED: bad field for frame 966"); return; }
                    }
                    continue;
                }
                let st = &mut info.states[*n];
                match nl.as_str() {
                    "sprite number" => st.sprite = v, "sprite subnumber" => st.frame = v, "duration" => st.tics = v,
                    "next frame" => st.next = v, "unknown 1" => st.misc1 = v, "unknown 2" => st.misc2 = v, _ => {}
                }
            }
            B::Text => {
                if let Some(bg) = ["BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30", "BGFLAT15", "BGFLAT31", "BGCASTCALL"]
                    .iter().find(|&&b| b == name) {
                    info.bg_overrides.insert(bg.to_string(), value.to_string());
                    continue;
                }
                if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") { continue; }
                let Some((key, orig, _)) = TEXTS.iter().find(|(_, _, pn)| *pn == name) else { continue };
                if *key == "startup CD-ROM" { continue; }
                let mut val = value.to_string();
                if *key == "ask quicksave" || *key == "ask quickload" {
                    let n = val.matches('%').count(); let ns = val.matches("%s").count();
                    if ns > 1 || n > ns { continue; }
                    if ns == 0 { val = val.clone(); }
                }
                for (k2, t2, _) in TEXTS.iter() { if t2 == orig { info.texts.insert(k2.to_string(), val.clone()); } }
            }
            B::Cheat if use_cheats => {
                let Some(cn) = CHEAT_NAMES.iter().find(|c| c.eq_ignore_ascii_case(name)) else { continue };
                let orig_len = info.cheats[*cn].len();
                let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                // original codes: compare with built-in length
                let builtin = crate::game::Info::new().cheats[*cn].len();
                let _ = orig_len;
                code.truncate(builtin);
                if (*cn == "Change music" || *cn == "Level Warp") && code.len() < builtin { info.cheats_broken.insert(cn.to_string()); }
                info.cheats.insert(cn.to_string(), code);
            }
            _ => {}
        }
    }
}
