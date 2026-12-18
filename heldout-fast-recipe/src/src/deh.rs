// DEHACKED subset (chapter 15).
use crate::info::Tables;

fn parse_int(s: &str) -> i32 {
    let b = s.trim().as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as i64;
        i += 1;
    }
    let v = if neg { -v } else { v };
    v as i32
}

fn is_blank(s: &str) -> bool {
    s.trim().is_empty()
}

pub fn apply(t: &mut Tables, raw: &[u8]) {
    // Pre-process: remove zero bytes, split lines, strip CR.
    let text: Vec<u8> = raw.iter().copied().filter(|&c| c != 0).collect();
    let text = String::from_utf8_lossy(&text).into_owned();
    let mut lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    if lines.is_empty() {
        return;
    }
    let first = lines.remove(0);
    if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
        return;
    }
    // Join backslash continuations (only meaningful in text blocks, but applied before parsing).
    let mut joined: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let mut l = lines[i].clone();
        i += 1;
        while l.ends_with('\\') && !l.ends_with("\\\\") && i < lines.len() {
            l.pop();
            let next = lines[i].trim_start().to_string();
            i += 1;
            l.push_str(&next);
        }
        joined.push(l);
    }
    #[derive(PartialEq)]
    enum Block {
        None,
        Frame(i32),
        Strings,
        Cheat,
        Skip,
    }
    let mut block = Block::None;
    let mut extended = false;
    for line in joined.iter() {
        let l = line.trim_start();
        if l.starts_with('#') {
            if l.contains("*allow-extended-strings*") {
                extended = true;
            }
            continue;
        }
        if is_blank(l) {
            block = Block::None;
            continue;
        }
        if block == Block::None {
            let word = l.split_whitespace().next().unwrap_or("");
            let lw = word.to_ascii_lowercase();
            if lw == "frame" {
                let num = l.split_whitespace().nth(1);
                let n = match num {
                    Some(s) if s.bytes().all(|c| c.is_ascii_digit()) && !s.is_empty() => s.parse::<i32>().unwrap_or(-1),
                    _ => -1,
                };
                if word == "Frame" && (0..=966).contains(&n) {
                    block = Block::Frame(n);
                } else {
                    block = Block::Frame(-1);
                }
            } else if word == "[STRINGS]" || lw == "[strings]" {
                if extended {
                    block = Block::Strings;
                }
            } else if lw == "cheat" {
                block = Block::Cheat;
            } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&lw.as_str()) {
                block = Block::Skip;
            }
            continue;
        }
        let (name, value) = match l.find('=') {
            Some(p) => (l[..p].trim().to_string(), l[p + 1..].trim().to_string()),
            None => continue,
        };
        match block {
            Block::Frame(n) => {
                if n < 0 {
                    continue;
                }
                let v = parse_int(&value);
                let ln = name.to_ascii_lowercase();
                if n == 966 {
                    let w = &mut t.weaponinfo[0];
                    match ln.as_str() {
                        "duration" => w.ammo = v,
                        "codep frame" => w.upstate = v,
                        "next frame" => w.downstate = v,
                        "unknown 1" => w.readystate = v,
                        "unknown 2" => w.atkstate = v,
                        _ => return, // error ends reading
                    }
                    continue;
                }
                let s = &mut t.states[n as usize];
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
                let val = unescape(&value);
                apply_string(t, &name, val);
            }
            Block::Cheat => {
                apply_cheat(t, &name, &value);
            }
            _ => {}
        }
    }
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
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
    out.trim().to_string()
}

fn count_markers(s: &str) -> (usize, usize) {
    // (count of %s, count of other % markers)
    let b = s.as_bytes();
    let mut ss = 0;
    let mut other = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 1 < b.len() {
            let c = b[i + 1];
            if c == b's' {
                ss += 1;
            } else if c.is_ascii_alphabetic() {
                other += 1;
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    (ss, other)
}

fn apply_string(t: &mut Tables, name: &str, val: String) {
    match name {
        "BGFLATE1" | "BGFLATE2" | "BGFLATE3" | "BGFLATE4" | "BGFLAT06" | "BGFLAT11" | "BGFLAT20" | "BGFLAT30" | "BGFLAT15"
        | "BGFLAT31" | "BGCASTCALL" => {
            t.bgflats.insert(name.to_string(), val);
            return;
        }
        "EMPTYSTRING" => return,
        _ => {}
    }
    if name.starts_with("HUSTR_CHATMACRO") {
        return;
    }
    // Find the entry with this patch name.
    let mut orig: Option<&'static str> = None;
    let mut key: Option<&'static str> = None;
    for (k, txt, pn) in crate::data::TEXTS.iter() {
        if *pn == name {
            key = Some(*k);
            orig = Some(*txt);
        }
    }
    let (key, orig) = match (key, orig) {
        (Some(k), Some(o)) => (k, o),
        _ => return,
    };
    if key == "startup CD-ROM" {
        return;
    }
    if key == "ask quicksave" || key == "ask quickload" {
        let (ss, other) = count_markers(&val);
        if ss > 1 || other > 0 {
            return;
        }
    }
    // Replace this text and every other text with the same original wording.
    let keys: Vec<&'static str> =
        crate::data::TEXTS.iter().filter(|(_, txt, _)| *txt == orig).map(|(k, _, _)| *k).collect();
    for k in keys {
        if k == "empty slot" || k.starts_with("chat macro") || k == "startup CD-ROM" {
            continue;
        }
        t.texts.map.insert(k, val.clone());
    }
    let _ = key;
}

fn apply_cheat(t: &mut Tables, name: &str, value: &str) {
    let ln = name.to_ascii_lowercase();
    let c = &mut t.cheats;
    let target = match ln.as_str() {
        "change music" => &mut c.mus,
        "chainsaw" => &mut c.choppers,
        "god mode" => &mut c.god,
        "ammo & keys" => &mut c.ammo,
        "ammo" => &mut c.ammonokey,
        "no clipping 1" => &mut c.noclip,
        "no clipping 2" => &mut c.commercial_noclip,
        "invincibility" => &mut c.powerup[0],
        "berserk" => &mut c.powerup[1],
        "invisibility" => &mut c.powerup[2],
        "radiation suit" => &mut c.powerup[3],
        "auto-map" => &mut c.powerup[4],
        "lite-amp goggles" => &mut c.powerup[5],
        "behold menu" => &mut c.powerup[6],
        "level warp" => &mut c.clev,
        "player position" => &mut c.mypos,
        "map cheat" => &mut c.amap,
        _ => return,
    };
    let mut seq: Vec<u8> = Vec::new();
    for &b in value.as_bytes() {
        if b == 255 || seq.len() >= target.orig_len {
            break;
        }
        seq.push(b);
    }
    target.seq = seq;
    target.pos = 0;
}
