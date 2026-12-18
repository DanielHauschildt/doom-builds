//! Mutable copies of the data tables and the DEHACKED subset (chapter 15).
use crate::data::*;

#[derive(Clone)]
pub struct Data {
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    /// text key -> current text
    pub texts: std::collections::HashMap<String, String>,
    pub cheats: std::collections::HashMap<&'static str, Vec<u8>>,
    pub initial_health: i32,
    pub initial_bullets: i32,
    pub infighting: bool,
    pub bgflats: std::collections::HashMap<String, String>,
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

impl Data {
    pub fn new() -> Data {
        let mut texts = std::collections::HashMap::new();
        for (k, t, _) in TEXTS.iter() {
            texts.insert(k.to_string(), t.to_string());
        }
        let mut cheats = std::collections::HashMap::new();
        for (_, c) in CHEAT_NAMES.iter() {
            cheats.insert(*c, c.as_bytes().to_vec());
        }
        Data {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weaponinfo: WEAPONINFO.to_vec(),
            texts,
            cheats,
            initial_health: 100,
            initial_bullets: 50,
            infighting: false,
            bgflats: Default::default(),
        }
    }

    pub fn text(&self, key: &str) -> String {
        match self.texts.get(key) {
            Some(s) => s.clone(),
            None => key.to_string(),
        }
    }

    /// Apply a DEHACKED patch text.
    pub fn apply_dehacked(&mut self, src: &[u8], nocheats: bool) {
        // split into lines; handle backslash joins etc.
        let text: Vec<u8> = src.iter().cloned().filter(|&b| b != 0).collect();
        let mut raw_lines: Vec<String> = text
            .split(|&b| b == b'\n')
            .map(|l| {
                let l = if l.last() == Some(&b'\r') { &l[..l.len() - 1] } else { l };
                String::from_utf8_lossy(l).to_string()
            })
            .collect();
        if raw_lines.is_empty() {
            return;
        }
        let first = raw_lines.remove(0);
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("DEHACKED: wrong first line");
            return;
        }
        // process backslash escapes and line joining
        let mut lines: Vec<String> = vec![];
        let mut i = 0;
        while i < raw_lines.len() {
            let mut cur = String::new();
            let mut line = raw_lines[i].clone();
            i += 1;
            loop {
                let chars: Vec<char> = line.chars().collect();
                let mut j = 0;
                let mut joined = false;
                while j < chars.len() {
                    let c = chars[j];
                    if c == '\\' {
                        if j + 1 >= chars.len() {
                            joined = true;
                            break;
                        }
                        let n = chars[j + 1];
                        if n == 'n' {
                            cur.push('\n');
                        } else {
                            cur.push(n);
                        }
                        j += 2;
                        continue;
                    }
                    cur.push(c);
                    j += 1;
                }
                if joined && i < raw_lines.len() {
                    line = raw_lines[i].trim_start().to_string();
                    i += 1;
                    continue;
                }
                break;
            }
            lines.push(cur);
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
        let mut extended = false;
        let mut text_by_patch: std::collections::HashMap<String, String> = Default::default();
        for l in lines.iter() {
            let t = l.trim_start();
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
            if block == Block::None {
                let first_word = t.split_whitespace().next().unwrap_or("");
                let fw = first_word.to_ascii_lowercase();
                if fw == "frame" {
                    if first_word != "Frame" {
                        block = Block::Frame(None);
                    } else {
                        let n = t.split_whitespace().nth(1).and_then(|s| s.parse::<i64>().ok());
                        block = match n {
                            Some(n) if (0..=966).contains(&n) => Block::Frame(Some(n as usize)),
                            _ => Block::Frame(None),
                        };
                    }
                } else if fw == "[strings]" && extended {
                    block = Block::Strings;
                } else if fw == "cheat" {
                    block = Block::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&fw.as_str()) {
                    block = Block::Skip;
                }
                continue;
            }
            let (name, value) = match t.find('=') {
                Some(p) => (t[..p].trim().to_string(), t[p + 1..].trim().to_string()),
                None => continue,
            };
            match block {
                Block::Frame(Some(n)) => {
                    let v = parse_int(&value);
                    let ln = name.to_ascii_lowercase();
                    if n == 966 {
                        let w = &mut self.weaponinfo[0];
                        match ln.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => {
                                eprintln!("DEHACKED: bad field for frame 966");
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
                    text_by_patch.insert(name, value);
                }
                Block::Cheat => {
                    if nocheats {
                        continue;
                    }
                    let ln = name.to_ascii_lowercase();
                    for (cn, orig) in CHEAT_NAMES.iter() {
                        if cn.to_ascii_lowercase() == ln {
                            let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                            code.truncate(orig.len());
                            self.cheats.insert(orig, code);
                        }
                    }
                }
                _ => {}
            }
        }
        // apply texts: by patch name, and to every other text with the same wording
        for (pname, value) in text_by_patch.iter() {
            if pname.starts_with("BGFLAT") || pname == "BGCASTCALL" {
                self.bgflats.insert(pname.clone(), value.clone());
                continue;
            }
            if pname == "EMPTYSTRING" || pname.starts_with("HUSTR_CHATMACRO") {
                continue;
            }
            let mut orig_text = None;
            for (k, t, p) in TEXTS.iter() {
                if p == pname {
                    orig_text = Some((k.to_string(), t.to_string()));
                }
            }
            if let Some((key, orig)) = orig_text {
                if key == "startup CD-ROM" {
                    continue;
                }
                let mut val = value.clone();
                if key == "ask quicksave" || key == "ask quickload" {
                    let n = val.matches('%').count();
                    let ns = val.matches("%s").count();
                    if ns > 1 || n != ns {
                        continue;
                    }
                    if ns == 0 {
                        val = val.clone();
                    }
                }
                for (k, t, _) in TEXTS.iter() {
                    if *t == orig {
                        if *k == "empty slot" || k.starts_with("chat macro") || *k == "startup CD-ROM" {
                            continue;
                        }
                        self.texts.insert(k.to_string(), val.clone());
                    }
                }
            }
        }
    }
}

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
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
