// The patch inside the game file (chapter 15).
use crate::game::Game;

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
        if v > i32::MAX as i64 + 1 {
            v = i32::MAX as i64 + 1;
        }
        i += 1;
    }
    let v = if neg { -v } else { v };
    v as i32
}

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

#[derive(PartialEq)]
enum Block {
    None,
    Frame(Option<usize>),
    Strings,
    Cheat,
    Skip,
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

impl Game {
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        let text: Vec<u8> = data.iter().copied().filter(|&b| b != 0).collect();
        let text = String::from_utf8_lossy(&text).into_owned();
        let mut lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if lines.is_empty() {
            return;
        }
        let first = lines.remove(0);
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            eprintln!("DEHACKED: wrong first line");
            return;
        }
        let mut extended = false;
        let mut block = Block::None;
        let mut i = 0;
        while i < lines.len() {
            let mut line = lines[i].trim_start().to_string();
            i += 1;
            if block == Block::Strings {
                // joining lines that end in a backslash
                while line.ends_with('\\') && !line.ends_with("\\\\") && i < lines.len() {
                    line.pop();
                    line.push_str(lines[i].trim_start());
                    i += 1;
                }
                if !line.starts_with('#') && !line.is_empty() {
                    if let Some(eq) = line.find('=') {
                        let name = line[..eq].trim();
                        let value = unescape(line[eq + 1..].trim());
                        let value = value.trim().to_string();
                        self.set_patch_text(name, &value);
                    }
                    continue;
                }
            }
            if line.starts_with('#') {
                if line.contains("*allow-extended-strings*") {
                    extended = true;
                }
                continue;
            }
            if line.is_empty() {
                block = Block::None;
                continue;
            }
            if block != Block::None {
                let Some(eq) = line.find('=') else { continue };
                let name = line[..eq].trim().to_ascii_lowercase();
                let value = line[eq + 1..].trim().to_string();
                match &block {
                    Block::Frame(Some(966)) => {
                        let v = parse_int(&value);
                        let w = &mut self.weaponinfo[0];
                        match name.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v as usize,
                            "next frame" => w.downstate = v as usize,
                            "unknown 1" => w.readystate = v as usize,
                            "unknown 2" => w.atkstate = v as usize,
                            _ => {
                                eprintln!("DEHACKED: bad field for state 966");
                                return;
                            }
                        }
                    }
                    Block::Frame(Some(n)) => {
                        let v = parse_int(&value);
                        let s = &mut self.states[*n];
                        match name.as_str() {
                            "sprite number" => s.sprite = v as u16,
                            "sprite subnumber" => s.frame = v as u32,
                            "duration" => s.tics = v,
                            "next frame" => s.next = v as u16,
                            "unknown 1" => s.misc1 = v,
                            "unknown 2" => s.misc2 = v,
                            _ => {}
                        }
                    }
                    Block::Cheat => {
                        if !nocheats {
                            self.set_cheat_code(&name, &value);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            let word = line.split_whitespace().next().unwrap_or("");
            let lw = word.to_ascii_lowercase();
            match lw.as_str() {
                "frame" => {
                    let num = line[word.len()..].trim();
                    let n = if word == "Frame" && !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
                        num.parse::<usize>().ok().filter(|&n| n <= 966)
                    } else {
                        None
                    };
                    block = Block::Frame(n);
                }
                "[strings]" => {
                    if extended {
                        block = Block::Strings;
                    }
                }
                "cheat" => block = Block::Cheat,
                "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => block = Block::Skip,
                _ => {}
            }
        }
    }

    fn set_patch_text(&mut self, name: &str, value: &str) {
        match name {
            "EMPTYSTRING" | "HUSTR_CHATMACRO0" | "HUSTR_CHATMACRO1" | "HUSTR_CHATMACRO2" | "HUSTR_CHATMACRO3"
            | "HUSTR_CHATMACRO4" | "HUSTR_CHATMACRO5" | "HUSTR_CHATMACRO6" | "HUSTR_CHATMACRO7" | "HUSTR_CHATMACRO8"
            | "HUSTR_CHATMACRO9" => return,
            "BGFLATE1" | "BGFLATE2" | "BGFLATE3" | "BGFLATE4" | "BGFLAT06" | "BGFLAT11" | "BGFLAT20" | "BGFLAT30"
            | "BGFLAT15" | "BGFLAT31" | "BGCASTCALL" => {
                self.bg_names.retain(|(n, _)| n != name);
                self.bg_names.push((name.to_string(), value.to_string()));
                return;
            }
            _ => {}
        }
        if let Some(i) = crate::texts::Texts::index_of_patch(name) {
            let key = crate::tables::TEXTS[i].0;
            if key == "startup CD-ROM" {
                return;
            }
            if key == "ask quicksave" || key == "ask quickload" {
                let n_s = value.matches("%s").count();
                let n_pct = value.matches('%').count();
                if n_s > 1 || n_pct > n_s {
                    return;
                }
            }
            self.texts.replace_by_name(name, value);
        }
    }

    fn set_cheat_code(&mut self, name: &str, value: &str) {
        for &(n, orig) in CHEAT_NAMES.iter() {
            if n == name {
                let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                code.truncate(orig.len());
                self.cheat_progress.set_code(orig, code);
            }
        }
    }
}
