//! Patches inside game files (chapter 15).
use crate::info::Info;

/// Finale background replacements (BGFLATE1.. BGCASTCALL)
#[derive(Clone, Debug, Default)]
pub struct DehExtra {
    pub bgflats: Vec<(String, String)>,
}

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
        n = n.wrapping_mul(10).wrapping_add((b[i] - b'0') as i64);
        i += 1;
    }
    (if neg { -n } else { n }) as i32
}

const CHEAT_NAMES: [(&str, &str); 17] = [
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

/// Default cheat sequences, keyed by the original code.
pub fn default_cheats() -> Vec<(String, String)> {
    CHEAT_NAMES.iter().map(|(_, c)| (c.to_string(), c.to_string())).collect()
}

/// Apply a DEHACKED text to `info` (ch15). `nocheats` ignores cheat blocks.
pub fn apply(info: &mut Info, text: &[u8], nocheats: bool, extra: &mut DehExtra) {
    if info.cheats.is_empty() {
        info.cheats = default_cheats();
    }
    // split into lines: LF ends, CR before LF ignored, NUL bytes ignored
    let clean: Vec<u8> = text.iter().copied().filter(|&c| c != 0).collect();
    let mut raw_lines: Vec<String> = Vec::new();
    for l in clean.split(|&c| c == b'\n') {
        let mut l = l.to_vec();
        if l.last() == Some(&b'\r') {
            l.pop();
        }
        raw_lines.push(String::from_utf8_lossy(&l).to_string());
    }
    if raw_lines.is_empty() {
        return;
    }
    let first = raw_lines[0].as_str();
    if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
        eprintln!("DEHACKED: wrong first line");
        return;
    }
    // backslash handling: join lines ending in backslash (§4), done before §2 rules
    let mut lines: Vec<String> = Vec::new();
    let mut i = 1;
    while i < raw_lines.len() {
        let mut cur = String::new();
        let mut line = raw_lines[i].clone();
        loop {
            // process escapes; detect trailing backslash
            let chars: Vec<char> = line.chars().collect();
            let mut k = 0;
            let mut joined = false;
            while k < chars.len() {
                let c = chars[k];
                if c == '\\' {
                    if k + 1 == chars.len() {
                        joined = true;
                        k += 1;
                        break;
                    }
                    let n = chars[k + 1];
                    if n == 'n' {
                        cur.push('\n');
                    } else {
                        cur.push(n);
                    }
                    k += 2;
                } else {
                    cur.push(c);
                    k += 1;
                }
            }
            if joined && i + 1 < raw_lines.len() {
                i += 1;
                line = raw_lines[i].trim_start().to_string();
                continue;
            }
            break;
        }
        lines.push(cur);
        i += 1;
    }

    #[derive(PartialEq)]
    enum Block {
        None,
        Frame(Option<usize>),
        Strings,
        Cheat,
        Skip,
    }
    let mut block = Block::None;
    let mut allow_strings = false;
    for line in lines {
        let t = line.trim_start();
        if t.starts_with('#') {
            if t.contains("*allow-extended-strings*") {
                allow_strings = true;
            }
            continue;
        }
        if t.is_empty() {
            block = Block::None;
            continue;
        }
        if block == Block::None {
            let first_word = t.split_whitespace().next().unwrap_or("");
            let lw = first_word.to_ascii_lowercase();
            if lw == "frame" {
                let num = t.split_whitespace().nth(1).and_then(|n| n.parse::<i64>().ok());
                let ok = first_word == "Frame" && matches!(num, Some(n) if (0..=966).contains(&n));
                block = Block::Frame(if ok { Some(num.unwrap() as usize) } else { None });
            } else if lw == "[strings]" {
                if allow_strings {
                    block = Block::Strings;
                }
            } else if lw == "cheat" {
                block = Block::Cheat;
            } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                block = Block::Skip;
            }
            continue;
        }
        let Some(eq) = t.find('=') else { continue };
        let name = t[..eq].trim();
        let value = t[eq + 1..].trim();
        match &block {
            Block::Frame(Some(s)) => {
                let s = *s;
                let v = parse_int(value);
                let ln = name.to_ascii_lowercase();
                if s == 966 {
                    let w = &mut info.weapons[0];
                    match ln.as_str() {
                        "duration" => w.ammo = v as usize,
                        "codep frame" => w.upstate = v as usize,
                        "next frame" => w.downstate = v as usize,
                        "unknown 1" => w.readystate = v as usize,
                        "unknown 2" => w.atkstate = v as usize,
                        _ => {
                            eprintln!("DEHACKED: error in frame 966");
                            return;
                        }
                    }
                    continue;
                }
                let st = &mut info.states[s];
                match ln.as_str() {
                    "sprite number" => st.sprite = v,
                    "sprite subnumber" => st.frame = v,
                    "duration" => st.tics = v,
                    "next frame" => st.next = v as usize,
                    "unknown 1" => st.misc1 = v,
                    "unknown 2" => st.misc2 = v,
                    _ => {}
                }
            }
            Block::Strings => {
                if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
                    extra.bgflats.retain(|(n, _)| n != name);
                    extra.bgflats.push((name.to_string(), value.to_string()));
                    continue;
                }
                if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
                    continue;
                }
                let Some(idx) = info.texts.iter().position(|t| t.patch_name.as_deref() == Some(name)) else { continue };
                let key = info.texts[idx].key.clone();
                if key == "startup CD-ROM" {
                    continue;
                }
                if key == "ask quicksave" || key == "ask quickload" {
                    // at most one %s, no other markers
                    let cnt_s = value.matches("%s").count();
                    let markers = value.matches('%').count();
                    if cnt_s > 1 || markers > cnt_s {
                        continue;
                    }
                }
                let old = info.texts[idx].text.clone();
                for t in info.texts.iter_mut() {
                    if t.text == old {
                        t.text = value.to_string();
                    }
                }
                info.texts[idx].text = value.to_string();
            }
            Block::Cheat => {
                if nocheats {
                    continue;
                }
                let ln = name.to_ascii_lowercase();
                if let Some((_, orig)) = CHEAT_NAMES.iter().find(|(n, _)| *n == ln) {
                    let mut code: String = value.chars().take_while(|&c| c as u32 != 255).collect();
                    code = code.chars().take(orig.len()).collect();
                    if let Some(e) = info.cheats.iter_mut().find(|(o, _)| o == orig) {
                        e.1 = code;
                    }
                }
            }
            _ => {}
        }
    }
}
