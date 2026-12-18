// DEHACKED / BEX patch parser
use crate::defs::*;
use crate::game::Game;
use crate::info::*;

#[derive(Clone, Debug)]
pub struct DehMisc {
    pub initial_health: i32,
    pub initial_bullets: i32,
    pub max_health: i32,
    pub max_armor: i32,
    pub green_armor_class: i32,
    pub blue_armor_class: i32,
    pub max_soulsphere: i32,
    pub soulsphere_health: i32,
    pub megasphere_health: i32,
    pub god_mode_health: i32,
    pub idfa_armor: i32,
    pub idfa_armor_class: i32,
    pub idkfa_armor: i32,
    pub idkfa_armor_class: i32,
    pub bfg_cells: i32,
}

impl Default for DehMisc {
    fn default() -> Self {
        DehMisc {
            initial_health: 100,
            initial_bullets: 50,
            max_health: 200,
            max_armor: 200,
            green_armor_class: 1,
            blue_armor_class: 2,
            max_soulsphere: 200,
            soulsphere_health: 100,
            megasphere_health: 200,
            god_mode_health: 100,
            idfa_armor: 200,
            idfa_armor_class: 2,
            idkfa_armor: 200,
            idkfa_armor_class: 2,
            bfg_cells: 40,
        }
    }
}

const FLAG_NAMES: [&str; 28] = [
    "SPECIAL", "SOLID", "SHOOTABLE", "NOSECTOR", "NOBLOCKMAP", "AMBUSH", "JUSTHIT", "JUSTATTACKED",
    "SPAWNCEILING", "NOGRAVITY", "DROPOFF", "PICKUP", "NOCLIP", "SLIDE", "FLOAT", "TELEPORT", "MISSILE",
    "DROPPED", "SHADOW", "NOBLOOD", "CORPSE", "INFLOAT", "COUNTKILL", "COUNTITEM", "SKULLFLY", "NOTDMATCH",
    "TRANSLATION1", "TRANSLATION2",
];

fn parse_int(s: &str) -> Option<i32> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return i64::from_str_radix(h, 16).ok().map(|v| v as i32);
    }
    s.parse::<i64>().ok().map(|v| v as i32)
}

fn parse_bits(s: &str) -> u32 {
    if let Some(v) = parse_int(s) {
        return v as u32;
    }
    let mut bits = 0u32;
    for tok in s.split(|c: char| c == '+' || c == '|' || c == ',' || c.is_whitespace()) {
        let t = tok.trim().to_ascii_uppercase();
        if t.is_empty() { continue; }
        if let Some(v) = parse_int(&t) { bits |= v as u32; continue; }
        let t = t.strip_prefix("MF_").unwrap_or(&t).to_string();
        if t == "TRANSLATION" { bits |= 1 << 26; continue; }
        if let Some(i) = FLAG_NAMES.iter().position(|&n| n == t) {
            bits |= 1 << i;
        } else {
            eprintln!("dehacked: unknown flag {}", t);
        }
    }
    bits
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some(o) => { out.push('\\'); out.push(o); }
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(PartialEq, Clone, Copy)]
enum Sec { None, Thing(usize), Frame(usize), Pointer(usize), Weapon(usize), Ammo(usize), Misc, Sound, Sprite, Cheat, Strings, Pars, Codeptr, Ignore }

impl Game {
    pub fn apply_dehacked(&mut self, text: &str) {
        let orig_actions: Vec<Action> = self.states.iter().map(|s| s.action).collect();
        let lines: Vec<&str> = text.lines().collect();
        let mut sec = Sec::None;
        let mut i = 0;
        while i < lines.len() {
            let raw = lines[i].trim_end_matches('\r');
            i += 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            // BEX section headers
            if line.starts_with('[') {
                sec = match line.to_ascii_uppercase().as_str() {
                    "[STRINGS]" => Sec::Strings,
                    "[PARS]" => Sec::Pars,
                    "[CODEPTR]" => Sec::Codeptr,
                    _ => Sec::Ignore,
                };
                continue;
            }
            let words: Vec<&str> = line.split_whitespace().collect();
            let kw = words[0].to_ascii_lowercase();
            let num = words.get(1).and_then(|w| parse_int(w));
            // classic section headers
            if !line.contains('=') || (kw == "text") {
                let newsec = match (kw.as_str(), num) {
                    ("thing", Some(n)) => Some(Sec::Thing(n as usize)),
                    ("frame", Some(n)) => Some(Sec::Frame(n as usize)),
                    ("pointer", Some(_)) => {
                        // "Pointer N (Frame M)"
                        let m = line.split("Frame").nth(1).and_then(|r| parse_int(r.trim().trim_end_matches(')')));
                        Some(Sec::Pointer(m.unwrap_or(0) as usize))
                    }
                    ("weapon", Some(n)) => Some(Sec::Weapon(n as usize)),
                    ("ammo", Some(n)) => Some(Sec::Ammo(n as usize)),
                    ("misc", _) => Some(Sec::Misc),
                    ("sound", _) => Some(Sec::Sound),
                    ("sprite", _) => Some(Sec::Sprite),
                    ("cheat", _) => Some(Sec::Cheat),
                    ("text", _) => {
                        let a = words.get(1).and_then(|w| parse_int(w)).unwrap_or(0) as usize;
                        let b = words.get(2).and_then(|w| parse_int(w)).unwrap_or(0) as usize;
                        // read a+b characters across lines
                        let mut buf = String::new();
                        while buf.chars().count() < a + b && i < lines.len() {
                            if !buf.is_empty() { buf.push('\n'); }
                            buf.push_str(lines[i].trim_end_matches('\r'));
                            i += 1;
                        }
                        let chars: Vec<char> = buf.chars().collect();
                        let old: String = chars.iter().take(a).collect();
                        let new: String = chars.iter().skip(a).take(b).collect();
                        self.deh_text_replace(&old, &new);
                        Some(Sec::None)
                    }
                    ("patch", _) | ("doom", _) => None,
                    _ => None,
                };
                if let Some(s) = newsec {
                    sec = s;
                    continue;
                }
                if sec != Sec::Pars && sec != Sec::Codeptr {
                    continue;
                }
            }
            match sec {
                Sec::Strings => {
                    let Some(eq) = line.find('=') else { continue };
                    let key = line[..eq].trim().to_ascii_uppercase();
                    let mut val = line[eq + 1..].trim_start().to_string();
                    while val.ends_with('\\') && i < lines.len() {
                        val.pop();
                        val.push_str(lines[i].trim_end_matches('\r').trim());
                        i += 1;
                    }
                    let mut v = unescape(&val);
                    if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
                        v = v[1..v.len() - 1].to_string();
                    }
                    self.strings.insert(key, v);
                }
                Sec::Pars => {
                    let nums: Vec<i32> = line.split('#').next().unwrap().split_whitespace().skip(1).filter_map(parse_int).collect();
                    if kw != "par" { continue; }
                    if nums.len() >= 3 {
                        let (e, m, t) = (nums[0] as usize, nums[1] as usize, nums[2]);
                        if e < 4 && m < 10 { self.pars[e][m] = t; }
                    } else if nums.len() == 2 {
                        let (m, t) = (nums[0] as usize, nums[1]);
                        if m >= 1 && m <= 32 { self.cpars[m - 1] = t; }
                    }
                }
                Sec::Codeptr => {
                    // FRAME n = ACTION
                    let Some(eq) = line.find('=') else { continue };
                    let lhs: Vec<&str> = line[..eq].split_whitespace().collect();
                    if lhs.len() < 2 { continue; }
                    let Some(f) = parse_int(lhs[1]) else { continue };
                    let name = line[eq + 1..].trim();
                    let name = name.strip_prefix("A_").unwrap_or(name);
                    let act = if name.eq_ignore_ascii_case("NULL") { Some(Action::None) } else {
                        ACTION_NAMES.iter().position(|n| n.eq_ignore_ascii_case(name)).map(|p| ALL_ACTIONS[p])
                    };
                    if let (Some(a), Some(st)) = (act, self.states.get_mut(f as usize)) { st.action = a; }
                }
                Sec::None | Sec::Ignore => {}
                _ => {
                    let Some(eq) = line.find('=') else { continue };
                    let key = line[..eq].trim().to_ascii_lowercase();
                    let valstr = line[eq + 1..].trim();
                    let val = parse_int(valstr);
                    self.deh_set(sec, &key, valstr, val, &orig_actions);
                }
            }
        }
    }

    fn deh_text_replace(&mut self, old: &str, new: &str) {
        if old.len() == 4 {
            for s in self.sprnames.iter_mut() {
                if s.eq_ignore_ascii_case(old) {
                    *s = new.to_ascii_uppercase();
                    return;
                }
            }
        }
        // string replacement by original text
        for key in crate::strings::all_keys() {
            if crate::strings::default_string(key) == old {
                self.strings.insert(key.to_string(), new.to_string());
                return;
            }
        }
    }

    fn deh_set(&mut self, sec: Sec, key: &str, valstr: &str, val: Option<i32>, orig: &[Action]) {
        match sec {
            Sec::Thing(n) => {
                if n < 1 || n > self.mobjinfo.len() { return; }
                let mi = &mut self.mobjinfo[n - 1];
                if key == "bits" {
                    mi.flags = parse_bits(valstr);
                    return;
                }
                let Some(v) = val else { return };
                let u = v.max(0) as usize;
                match key {
                    "id #" => mi.doomednum = v,
                    "initial frame" => mi.spawnstate = u,
                    "hit points" => mi.spawnhealth = v,
                    "first moving frame" => mi.seestate = u,
                    "alert sound" => mi.seesound = u,
                    "reaction time" => mi.reactiontime = v,
                    "attack sound" => mi.attacksound = u,
                    "injury frame" => mi.painstate = u,
                    "pain chance" => mi.painchance = v,
                    "pain sound" => mi.painsound = u,
                    "close attack frame" => mi.meleestate = u,
                    "far attack frame" => mi.missilestate = u,
                    "death frame" => mi.deathstate = u,
                    "exploding frame" => mi.xdeathstate = u,
                    "death sound" => mi.deathsound = u,
                    "speed" => mi.speed = v,
                    "width" => mi.radius = v,
                    "height" => mi.height = v,
                    "mass" => mi.mass = v,
                    "missile damage" => mi.damage = v,
                    "action sound" => mi.activesound = u,
                    "respawn frame" => mi.raisestate = u,
                    _ => eprintln!("dehacked: unknown thing field {}", key),
                }
            }
            Sec::Frame(n) => {
                let Some(v) = val else { return };
                let Some(st) = self.states.get_mut(n) else { return };
                match key {
                    "sprite number" => st.sprite = v as usize,
                    "sprite subnumber" => st.frame = v,
                    "duration" => st.tics = v,
                    "next frame" => st.nextstate = v as usize,
                    "unknown 1" => st.misc1 = v,
                    "unknown 2" => st.misc2 = v,
                    _ => eprintln!("dehacked: unknown frame field {}", key),
                }
            }
            Sec::Pointer(n) => {
                if key == "codep frame" {
                    if let (Some(v), true) = (val, n < self.states.len()) {
                        if (v as usize) < orig.len() { self.states[n].action = orig[v as usize]; }
                    }
                }
            }
            Sec::Weapon(n) => {
                let Some(v) = val else { return };
                if n >= NUMWEAPONS { return; }
                let w = &mut self.weaponinfo[n];
                let u = v as usize;
                match key {
                    "ammo type" => w.ammo = u,
                    "deselect frame" => w.downstate = u,
                    "select frame" => w.upstate = u,
                    "bobbing frame" => w.readystate = u,
                    "shooting frame" => w.atkstate = u,
                    "firing frame" => w.flashstate = u,
                    _ => {}
                }
            }
            Sec::Ammo(n) => {
                let Some(v) = val else { return };
                if n >= NUMAMMO { return; }
                match key {
                    "max ammo" => self.maxammo[n] = v,
                    "per ammo" => self.clipammo[n] = v,
                    _ => {}
                }
            }
            Sec::Misc => {
                let Some(v) = val else { return };
                let d = &mut self.deh;
                match key {
                    "initial health" => d.initial_health = v,
                    "initial bullets" => d.initial_bullets = v,
                    "max health" => d.max_health = v,
                    "max armor" => d.max_armor = v,
                    "green armor class" => d.green_armor_class = v,
                    "blue armor class" => d.blue_armor_class = v,
                    "max soulsphere" => d.max_soulsphere = v,
                    "soulsphere health" => d.soulsphere_health = v,
                    "megasphere health" => d.megasphere_health = v,
                    "god mode health" => d.god_mode_health = v,
                    "idfa armor" => d.idfa_armor = v,
                    "idfa armor class" => d.idfa_armor_class = v,
                    "idkfa armor" => d.idkfa_armor = v,
                    "idkfa armor class" => d.idkfa_armor_class = v,
                    "bfg cells/shot" => d.bfg_cells = v,
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
