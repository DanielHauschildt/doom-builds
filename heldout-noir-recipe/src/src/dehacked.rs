// The patch inside a game file (chapter 15).
use crate::game::Game;
use crate::tables::TEXTS;

pub const CHEAT_NAMES: [(&str, &str); 17] = [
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

const BGNAMES: [&str; 9] = ["BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30", "BGFLAT15"];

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
        if v > 1 << 40 {
            break;
        }
        i += 1;
    }
    let v = if neg { -v } else { v };
    v as i32
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some(x) => out.push(x),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(PartialEq)]
enum Block {
    None,
    Frame(Option<usize>),
    Strings,
    Cheat,
    Skip,
}

impl Game {
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        let text: String = data.iter().filter(|&&b| b != 0).map(|&b| b as char).collect();
        let mut lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if lines.is_empty() {
            return;
        }
        let first = lines.remove(0);
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("DEHACKED: wrong first line");
            return;
        }
        let mut allow_strings = false;
        let mut block = Block::None;
        let mut i = 0;
        while i < lines.len() {
            let mut line = lines[i].trim_start().to_string();
            i += 1;
            if block == Block::Strings {
                // joined lines
                while line.ends_with('\\') && !line.ends_with("\\\\") && i <= lines.len() {
                    line.pop();
                    if i < lines.len() {
                        line.push_str(lines[i].trim_start());
                        i += 1;
                    } else {
                        break;
                    }
                }
            }
            if line.starts_with('#') {
                if line.contains("*allow-extended-strings*") {
                    allow_strings = true;
                }
                continue;
            }
            if line.trim().is_empty() {
                block = Block::None;
                continue;
            }
            if block != Block::None {
                let (name, value) = match line.find('=') {
                    Some(p) => (line[..p].trim().to_string(), line[p + 1..].trim().to_string()),
                    None => continue,
                };
                match &block {
                    Block::Frame(Some(n)) => {
                        if !self.deh_frame(*n, &name, &value) {
                            eprintln!("DEHACKED: error in Frame {}", n);
                            return;
                        }
                    }
                    Block::Strings => {
                        let v = unescape(&value);
                        let v = v.trim().to_string();
                        self.deh_string(&name, v);
                    }
                    Block::Cheat => {
                        if !nocheats {
                            self.deh_cheat(&name, &value);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            // heading
            let mut words = line.split_whitespace();
            let w0 = words.next().unwrap_or("");
            let lw = w0.to_ascii_lowercase();
            match lw.as_str() {
                "frame" => {
                    let n = words.next().map(|s| s.parse::<i64>().ok()).flatten();
                    let ok = w0 == "Frame" && matches!(n, Some(x) if (0..=966).contains(&x));
                    block = Block::Frame(if ok { Some(n.unwrap() as usize) } else { None });
                }
                "[strings]" => {
                    if allow_strings {
                        block = Block::Strings;
                    }
                }
                "cheat" => block = Block::Cheat,
                "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => block = Block::Skip,
                _ => {}
            }
        }
    }

    fn deh_frame(&mut self, n: usize, name: &str, value: &str) -> bool {
        let v = parse_int(value);
        let lname = name.to_ascii_lowercase();
        if n == 966 {
            let w = &mut self.weaponinfo[0];
            match lname.as_str() {
                "duration" => w.ammo = v,
                "codep frame" => w.upstate = v,
                "next frame" => w.downstate = v,
                "unknown 1" => w.readystate = v,
                "unknown 2" => w.atkstate = v,
                _ => return false,
            }
            return true;
        }
        let s = &mut self.states[n];
        match lname.as_str() {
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

    fn deh_string(&mut self, name: &str, value: String) {
        if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") || name == "D_CDROM" {
            return;
        }
        if BGNAMES.contains(&name) || name == "BGFLAT31" || name == "BGCASTCALL" {
            let key: &'static str = match name {
                "BGFLATE1" => "BGFLATE1",
                "BGFLATE2" => "BGFLATE2",
                "BGFLATE3" => "BGFLATE3",
                "BGFLATE4" => "BGFLATE4",
                "BGFLAT06" => "BGFLAT06",
                "BGFLAT11" => "BGFLAT11",
                "BGFLAT20" => "BGFLAT20",
                "BGFLAT30" => "BGFLAT30",
                "BGFLAT15" => "BGFLAT15",
                "BGFLAT31" => "BGFLAT31",
                _ => "BGCASTCALL",
            };
            self.bgflats.insert(key, value.to_ascii_uppercase());
            return;
        }
        let entry = TEXTS.iter().find(|(_, _, p)| *p == Some(name));
        let (key, orig) = match entry {
            Some((k, t, _)) => (*k, *t),
            None => return,
        };
        if key == "ask quicksave" || key == "ask quickload" {
            // at most one %s and no other marker
            let b = value.as_bytes();
            let mut count_s = 0;
            let mut bad = false;
            let mut j = 0;
            while j < b.len() {
                if b[j] == b'%' {
                    if j + 1 < b.len() && b[j + 1] == b's' {
                        count_s += 1;
                    } else {
                        bad = true;
                    }
                    j += 2;
                    continue;
                }
                j += 1;
            }
            if bad || count_s > 1 {
                return;
            }
        }
        for (k, t, _) in TEXTS.iter() {
            if *t == orig && *k != "empty slot" && *k != "startup CD-ROM" && !k.starts_with("chat macro") {
                self.texts.insert(k, value.clone());
            }
        }
        self.texts.insert(key, value);
    }

    fn deh_cheat(&mut self, name: &str, value: &str) {
        let lname = name.to_ascii_lowercase();
        let orig = match CHEAT_NAMES.iter().find(|(n, _)| *n == lname) {
            Some((_, o)) => *o,
            None => return,
        };
        let mut code: Vec<u8> = Vec::new();
        for &b in value.as_bytes() {
            if b == 255 || code.len() >= orig.len() {
                break;
            }
            code.push(b);
        }
        self.cheat_codes.insert(orig, code);
    }
}
