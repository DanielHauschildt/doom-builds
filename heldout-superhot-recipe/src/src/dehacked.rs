// The DEHACKED subset of spec chapter 15.
use crate::game::*;

pub struct Cheats {
    pub seqs: Vec<(String, Vec<u8>)>, // name, key sequence
}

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
        n = n * 10 + (b[i] - b'0') as i64;
        i += 1;
    }
    (if neg { -n } else { n }) as i32
}

impl Game {
    /// Applies a patch text. `nocheats` ignores the cheat block.
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        // bytes of value 0 are ignored
        let text: Vec<u8> = data.iter().copied().filter(|&c| c != 0).collect();
        let text = String::from_utf8_lossy(&text).to_string();
        let mut raw: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if raw.last().map(|s| s.is_empty()).unwrap_or(false) {
            raw.pop();
        }
        if raw.is_empty() {
            return;
        }
        let first = raw[0].clone();
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("DEHACKED: wrong first line");
            return;
        }
        // Join continued lines (backslash at the very end).
        let mut lines: Vec<String> = Vec::new();
        let mut i = 1;
        while i < raw.len() {
            let mut l = raw[i].clone();
            while l.ends_with('\\') && i + 1 < raw.len() {
                l.pop();
                i += 1;
                l.push_str(raw[i].trim_start());
            }
            lines.push(l);
            i += 1;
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
        for line in lines {
            let l = line.trim_start();
            if l.starts_with('#') {
                if l.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if l.trim().is_empty() {
                block = Block::None;
                continue;
            }
            if block == Block::None {
                let word = l.split_whitespace().next().unwrap_or("");
                let lw = word.to_lowercase();
                if lw == "frame" {
                    if word == "Frame" {
                        let num = l[word.len()..].trim();
                        match num.parse::<i32>() {
                            Ok(n) if (0..=966).contains(&n) => block = Block::Frame(n),
                            _ => block = Block::Skip,
                        }
                    } else {
                        block = Block::Skip;
                    }
                } else if lw == "[strings]" {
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
                    let v = parse_int(&value);
                    let ln = name.to_lowercase();
                    if n == 966 {
                        let w = &mut self.weaponinfo[0];
                        match ln.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => {
                                eprintln!("DEHACKED: error in frame 966");
                                return;
                            }
                        }
                        continue;
                    }
                    let st = &mut self.states[n as usize];
                    match ln.as_str() {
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
                    let value = unescape(&value);
                    self.set_deh_string(&name, &value);
                }
                Block::Cheat => {
                    if nocheats {
                        continue;
                    }
                    let ln = name.to_lowercase();
                    for (cn, orig) in CHEAT_NAMES.iter() {
                        if cn.to_lowercase() == ln {
                            let mut seq: Vec<u8> = Vec::new();
                            for &c in value.as_bytes() {
                                if c == 255 || seq.len() >= orig.len() {
                                    break;
                                }
                                seq.push(c);
                            }
                            self.ui.cheat_override.push((cn.to_string(), seq));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn set_deh_string(&mut self, name: &str, value: &str) {
        match name {
            "EMPTYSTRING" => return,
            _ if name.starts_with("HUSTR_CHATMACRO") => return,
            _ => {}
        }
        if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
            self.ui.deh_names.retain(|(k, _)| k != name);
            self.ui.deh_names.push((name.to_string(), value.to_string()));
            return;
        }
        let mut found = None;
        for (i, t) in crate::data::TEXTS.iter().enumerate() {
            if t.2 == name {
                found = Some(i);
                break;
            }
        }
        let i = match found {
            Some(i) => i,
            None => return,
        };
        let key = crate::data::TEXTS[i].0;
        if key == "startup CD-ROM" {
            return;
        }
        if key == "ask quicksave" || key == "ask quickload" {
            let n = value.matches('%').count();
            let ns = value.matches("%s").count();
            if n > 1 || (n == 1 && ns != 1) {
                return;
            }
        }
        // Replace this text and every other text with the same English wording.
        let english = crate::data::TEXTS[i].1;
        for (j, t) in crate::data::TEXTS.iter().enumerate() {
            if t.1 == english {
                self.texts[j] = value.to_string();
            }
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
    out
}
