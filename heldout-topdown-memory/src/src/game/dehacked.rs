//! DeHackEd patches (v3.0 / format 6) with the BEX extensions [STRINGS], [PARS] and [CODEPTR].

use super::defs::*;
use super::info::STATES;

const FLAG_NAMES: &[(&str, u32)] = &[
    ("SPECIAL", MF_SPECIAL),
    ("SOLID", MF_SOLID),
    ("SHOOTABLE", MF_SHOOTABLE),
    ("NOSECTOR", MF_NOSECTOR),
    ("NOBLOCKMAP", MF_NOBLOCKMAP),
    ("AMBUSH", MF_AMBUSH),
    ("JUSTHIT", MF_JUSTHIT),
    ("JUSTATTACKED", MF_JUSTATTACKED),
    ("SPAWNCEILING", MF_SPAWNCEILING),
    ("NOGRAVITY", MF_NOGRAVITY),
    ("DROPOFF", MF_DROPOFF),
    ("PICKUP", MF_PICKUP),
    ("NOCLIP", MF_NOCLIP),
    ("SLIDE", MF_SLIDE),
    ("FLOAT", MF_FLOAT),
    ("TELEPORT", MF_TELEPORT),
    ("MISSILE", MF_MISSILE),
    ("DROPPED", MF_DROPPED),
    ("SHADOW", MF_SHADOW),
    ("NOBLOOD", MF_NOBLOOD),
    ("CORPSE", MF_CORPSE),
    ("INFLOAT", MF_INFLOAT),
    ("COUNTKILL", MF_COUNTKILL),
    ("COUNTITEM", MF_COUNTITEM),
    ("SKULLFLY", MF_SKULLFLY),
    ("NOTDMATCH", MF_NOTDMATCH),
    ("TRANSLATION1", 0x4000000),
    ("TRANSLATION2", 0x8000000),
    ("TRANSLATION", 0x4000000),
];

const ACTION_NAMES: &[(&str, Action)] = &[
    ("NULL", Action::None),
    ("Light0", Action::Light0),
    ("WeaponReady", Action::WeaponReady),
    ("Lower", Action::Lower),
    ("Raise", Action::Raise),
    ("Punch", Action::Punch),
    ("ReFire", Action::ReFire),
    ("FirePistol", Action::FirePistol),
    ("Light1", Action::Light1),
    ("FireShotgun", Action::FireShotgun),
    ("Light2", Action::Light2),
    ("FireShotgun2", Action::FireShotgun2),
    ("CheckReload", Action::CheckReload),
    ("OpenShotgun2", Action::OpenShotgun2),
    ("LoadShotgun2", Action::LoadShotgun2),
    ("CloseShotgun2", Action::CloseShotgun2),
    ("FireCGun", Action::FireCGun),
    ("GunFlash", Action::GunFlash),
    ("FireMissile", Action::FireMissile),
    ("Saw", Action::Saw),
    ("FirePlasma", Action::FirePlasma),
    ("BFGsound", Action::BFGsound),
    ("FireBFG", Action::FireBFG),
    ("BFGSpray", Action::BFGSpray),
    ("Explode", Action::Explode),
    ("Pain", Action::Pain),
    ("PlayerScream", Action::PlayerScream),
    ("Fall", Action::Fall),
    ("XScream", Action::XScream),
    ("Look", Action::Look),
    ("Chase", Action::Chase),
    ("FaceTarget", Action::FaceTarget),
    ("PosAttack", Action::PosAttack),
    ("Scream", Action::Scream),
    ("SPosAttack", Action::SPosAttack),
    ("VileChase", Action::VileChase),
    ("VileStart", Action::VileStart),
    ("VileTarget", Action::VileTarget),
    ("VileAttack", Action::VileAttack),
    ("StartFire", Action::StartFire),
    ("Fire", Action::Fire),
    ("FireCrackle", Action::FireCrackle),
    ("Tracer", Action::Tracer),
    ("SkelWhoosh", Action::SkelWhoosh),
    ("SkelFist", Action::SkelFist),
    ("SkelMissile", Action::SkelMissile),
    ("FatRaise", Action::FatRaise),
    ("FatAttack1", Action::FatAttack1),
    ("FatAttack2", Action::FatAttack2),
    ("FatAttack3", Action::FatAttack3),
    ("BossDeath", Action::BossDeath),
    ("CPosAttack", Action::CPosAttack),
    ("CPosRefire", Action::CPosRefire),
    ("TroopAttack", Action::TroopAttack),
    ("SargAttack", Action::SargAttack),
    ("HeadAttack", Action::HeadAttack),
    ("BruisAttack", Action::BruisAttack),
    ("SkullAttack", Action::SkullAttack),
    ("Metal", Action::Metal),
    ("SpidRefire", Action::SpidRefire),
    ("BabyMetal", Action::BabyMetal),
    ("BspiAttack", Action::BspiAttack),
    ("Hoof", Action::Hoof),
    ("CyberAttack", Action::CyberAttack),
    ("PainAttack", Action::PainAttack),
    ("PainDie", Action::PainDie),
    ("KeenDie", Action::KeenDie),
    ("BrainPain", Action::BrainPain),
    ("BrainScream", Action::BrainScream),
    ("BrainDie", Action::BrainDie),
    ("BrainAwake", Action::BrainAwake),
    ("BrainSpit", Action::BrainSpit),
    ("SpawnSound", Action::SpawnSound),
    ("SpawnFly", Action::SpawnFly),
    ("BrainExplode", Action::BrainExplode),
];

const CHEAT_NAMES: &[(&str, &str)] = &[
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

fn parse_int(s: &str) -> Option<i64> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()
    } else {
        s.parse::<i64>().ok()
    }
}

fn parse_bits(s: &str) -> Option<u32> {
    if let Some(v) = parse_int(s) {
        return Some(v as u32);
    }
    let mut out = 0u32;
    for part in s.split(|c: char| c == '+' || c == '|' || c == ',' || c.is_whitespace()) {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some(v) = parse_int(p) {
            out |= v as u32;
            continue;
        }
        let p = p.to_ascii_uppercase();
        let p = p.strip_prefix("MF_").unwrap_or(&p);
        if let Some((_, f)) = FLAG_NAMES.iter().find(|(n, _)| *n == p) {
            out |= f;
        }
    }
    Some(out)
}

fn action_by_name(name: &str) -> Option<Action> {
    let n = name.trim();
    let n = n.strip_prefix("A_").unwrap_or(n);
    ACTION_NAMES.iter().find(|(a, _)| a.eq_ignore_ascii_case(n)).map(|(_, a)| *a)
}

/// Turn the escape "\n" into a newline.
fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.peek() {
                Some('n') => {
                    it.next();
                    out.push('\n');
                }
                Some('\\') => {
                    it.next();
                    out.push('\\');
                }
                Some('"') => {
                    it.next();
                    out.push('"');
                }
                _ => out.push(c),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(PartialEq)]
enum Section {
    None,
    Thing(usize),
    Frame(usize),
    Weapon(usize),
    Ammo(usize),
    Sound(usize),
    Misc,
    Cheat,
    Pointer(usize),
    Strings,
    Pars,
    CodePtr,
}

pub fn apply(info: &mut Info, text: &str) {
    let lines: Vec<&str> = text.lines().collect();
    let mut sec = Section::None;
    let mut i = 0;
    while i < lines.len() {
        let raw = lines[i].trim_end_matches('\r');
        i += 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // BEX sections
        if line.starts_with('[') {
            let name = line.trim_matches(|c| c == '[' || c == ']').trim().to_ascii_uppercase();
            sec = match name.as_str() {
                "STRINGS" => Section::Strings,
                "PARS" => Section::Pars,
                "CODEPTR" => Section::CodePtr,
                _ => Section::None,
            };
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let first = words[0].to_ascii_lowercase();
        // A new DEHACKED section starts with a keyword followed by a number (no '=')
        if !line.contains('=') {
            let num = words.get(1).and_then(|w| parse_int(w)).unwrap_or(-1);
            let new = match first.as_str() {
                "thing" if num >= 1 => Some(Section::Thing(num as usize - 1)),
                "frame" if num >= 0 => Some(Section::Frame(num as usize)),
                "weapon" if num >= 0 => Some(Section::Weapon(num as usize)),
                "ammo" if num >= 0 => Some(Section::Ammo(num as usize)),
                "sound" if num >= 0 => Some(Section::Sound(num as usize)),
                "misc" => Some(Section::Misc),
                "cheat" => Some(Section::Cheat),
                "pointer" => {
                    // Pointer N (Frame M)
                    let f = line
                        .to_ascii_lowercase()
                        .split("frame")
                        .nth(1)
                        .map(|s| s.trim_matches(|c: char| !c.is_ascii_digit()).to_string())
                        .and_then(|s| parse_int(&s));
                    f.map(|f| Section::Pointer(f as usize))
                }
                "text" => {
                    let oldlen = words.get(1).and_then(|w| parse_int(w)).unwrap_or(0) as usize;
                    let newlen = words.get(2).and_then(|w| parse_int(w)).unwrap_or(0) as usize;
                    // the texts follow, possibly spanning lines
                    let mut rest = String::new();
                    while i < lines.len() && rest.chars().count() < oldlen + newlen {
                        if !rest.is_empty() {
                            rest.push('\n');
                        }
                        rest.push_str(lines[i].trim_end_matches('\r'));
                        i += 1;
                    }
                    let chars: Vec<char> = rest.chars().collect();
                    if chars.len() >= oldlen + newlen {
                        let old: String = chars[..oldlen].iter().collect();
                        let new: String = chars[oldlen..oldlen + newlen].iter().collect();
                        replace_text(info, &old, &new);
                    }
                    Some(Section::None)
                }
                "patch" | "doom" => None,
                _ => None,
            };
            if let Some(n) = new {
                sec = n;
            }
            continue;
        }
        match sec {
            Section::Strings => {
                let (k, v) = match line.split_once('=') {
                    Some(kv) => kv,
                    None => continue,
                };
                let key = k.trim().to_ascii_uppercase();
                let mut val = v.trim().to_string();
                while val.ends_with('\\') {
                    val.pop();
                    if i < lines.len() {
                        val.push_str(lines[i].trim_end_matches('\r').trim());
                        i += 1;
                    } else {
                        break;
                    }
                }
                info.strings.insert(key, unescape(&val));
            }
            Section::Pars => {}
            Section::CodePtr => {
                if let Some((k, v)) = line.split_once('=') {
                    let kw: Vec<&str> = k.split_whitespace().collect();
                    if kw.len() == 2 && kw[0].eq_ignore_ascii_case("frame") {
                        if let (Some(n), Some(a)) = (parse_int(kw[1]), action_by_name(v)) {
                            if let Some(s) = info.states.get_mut(n as usize) {
                                s.action = a;
                            }
                        }
                    }
                }
            }
            _ => {
                if let Some((k, v)) = line.split_once('=') {
                    field(info, &sec, k.trim(), v.trim());
                }
            }
        }
    }
    // [PARS] lines have no '='; parse them in a second pass
    let mut in_pars = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_pars = line.eq_ignore_ascii_case("[PARS]");
            continue;
        }
        if !in_pars {
            continue;
        }
        let line = line.split('#').next().unwrap_or("");
        let w: Vec<i64> = line.split_whitespace().skip(1).filter_map(parse_int).collect();
        if !line.trim_start().to_ascii_lowercase().starts_with("par") {
            continue;
        }
        match w.len() {
            3 => {
                info.pars.insert((w[0] as i32, w[1] as i32), w[2] as i32);
            }
            2 => {
                info.pars.insert((0, w[0] as i32), w[1] as i32);
            }
            _ => {}
        }
    }
}

fn replace_text(info: &mut Info, old: &str, new: &str) {
    for v in info.strings.values_mut() {
        if v == old {
            *v = new.to_string();
        }
    }
    for s in info.sprnames.iter_mut() {
        if s.eq_ignore_ascii_case(old) && new.len() == 4 {
            *s = new.to_ascii_uppercase();
        }
    }
    for s in info.sfx.iter_mut() {
        if s.name.eq_ignore_ascii_case(old) {
            s.name = new.to_ascii_lowercase();
        }
    }
}

fn field(info: &mut Info, sec: &Section, key: &str, val: &str) {
    let k = key.to_ascii_lowercase();
    let n = parse_int(val);
    match *sec {
        Section::Thing(t) => {
            let Some(m) = info.mobjinfo.get_mut(t) else { return };
            if k == "bits" {
                if let Some(b) = parse_bits(val) {
                    m.flags = b;
                }
                return;
            }
            let Some(n) = n else { return };
            let u = n.max(0) as usize;
            let v = n as i32;
            match k.as_str() {
                "id #" => m.doomednum = v,
                "initial frame" => m.spawnstate = u,
                "hit points" => m.spawnhealth = v,
                "first moving frame" => m.seestate = u,
                "alert sound" => m.seesound = u,
                "reaction time" => m.reactiontime = v,
                "attack sound" => m.attacksound = u,
                "injury frame" => m.painstate = u,
                "pain chance" => m.painchance = v,
                "pain sound" => m.painsound = u,
                "close attack frame" => m.meleestate = u,
                "far attack frame" => m.missilestate = u,
                "death frame" => m.deathstate = u,
                "exploding frame" => m.xdeathstate = u,
                "death sound" => m.deathsound = u,
                "speed" => m.speed = v,
                "width" => m.radius = v,
                "height" => m.height = v,
                "mass" => m.mass = v,
                "missile damage" => m.damage = v,
                "action sound" => m.activesound = u,
                "respawn frame" => m.raisestate = u,
                _ => {}
            }
        }
        Section::Frame(f) => {
            let Some(s) = info.states.get_mut(f) else { return };
            let Some(n) = n else { return };
            match k.as_str() {
                "sprite number" => s.sprite = n.max(0) as usize,
                "sprite subnumber" => s.frame = n as i32,
                "duration" => s.tics = n as i32,
                "next frame" => s.nextstate = n.max(0) as usize,
                "unknown 1" => s.misc1 = n as i32,
                "unknown 2" => s.misc2 = n as i32,
                _ => {}
            }
        }
        Section::Pointer(f) => {
            if k == "codep frame" {
                if let (Some(n), true) = (n, f < info.states.len()) {
                    if let Some(orig) = STATES.get(n as usize) {
                        info.states[f].action = orig.action;
                    }
                }
            }
        }
        Section::Weapon(w) => {
            let Some(wi) = info.weapons.get_mut(w) else { return };
            let Some(n) = n else { return };
            let u = n.max(0) as usize;
            match k.as_str() {
                "ammo type" => wi.ammo = u,
                "deselect frame" => wi.downstate = u,
                "select frame" => wi.upstate = u,
                "bobbing frame" => wi.readystate = u,
                "shooting frame" => wi.atkstate = u,
                "firing frame" => wi.flashstate = u,
                _ => {}
            }
        }
        Section::Ammo(a) => {
            let Some(n) = n else { return };
            if a < 4 {
                match k.as_str() {
                    "max ammo" => info.misc.maxammo[a] = n as i32,
                    "per ammo" => info.misc.clipammo[a] = n as i32,
                    _ => {}
                }
            }
        }
        Section::Sound(s) => {
            let Some(n) = n else { return };
            if let Some(sf) = info.sfx.get_mut(s) {
                if k == "value" {
                    sf.priority = n as i32;
                }
            }
        }
        Section::Misc => {
            let Some(n) = n else { return };
            let v = n as i32;
            let m = &mut info.misc;
            match k.as_str() {
                "initial health" => m.initial_health = v,
                "initial bullets" => m.initial_bullets = v,
                "max health" => m.max_health = v,
                "max armor" => m.max_armor = v,
                "green armor class" => m.green_armor_class = v,
                "blue armor class" => m.blue_armor_class = v,
                "max soulsphere" => m.max_soulsphere = v,
                "soulsphere health" => m.soulsphere_health = v,
                "megasphere health" => m.megasphere_health = v,
                "god mode health" => m.god_mode_health = v,
                "idfa armor" => m.idfa_armor = v,
                "idfa armor class" => m.idfa_armor_class = v,
                "idkfa armor" => m.idkfa_armor = v,
                "idkfa armor class" => m.idkfa_armor_class = v,
                "bfg cells/shot" => m.bfg_cells_per_shot = v,
                "monsters infight" => m.monsters_infight = v == 221,
                _ => {}
            }
        }
        Section::Cheat => {
            if let Some((_, c)) = CHEAT_NAMES.iter().find(|(n, _)| *n == k) {
                // the typed text ends at the first char 0xff if present
                let text: String = val.chars().take_while(|&c| c != '\u{ff}').collect();
                if !text.is_empty() {
                    info.cheats.insert(c.to_string(), text);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lump(path: &str, name: &str) -> Vec<u8> {
        let f = std::fs::read(path).unwrap();
        let n = i32::from_le_bytes(f[4..8].try_into().unwrap()) as usize;
        let off = i32::from_le_bytes(f[8..12].try_into().unwrap()) as usize;
        for i in 0..n {
            let e = off + 16 * i;
            let pos = i32::from_le_bytes(f[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(f[e + 4..e + 8].try_into().unwrap()) as usize;
            let nm: Vec<u8> = f[e + 8..e + 16].iter().copied().take_while(|&c| c != 0).collect();
            if nm == name.as_bytes() {
                return f[pos..pos + size].to_vec();
            }
        }
        panic!("no lump");
    }

    #[test]
    fn freedoom1() {
        let d = lump("/home/doombuild115/spec/iwads/freedoom1.wad", "DEHACKED");
        let mut info = Info::new();
        assert_eq!(info.states[47].tics, 5);
        apply(&mut info, &String::from_utf8_lossy(&d));
        assert_eq!(info.strings["GOTARMOR"], "Put on a force field vest.");
        assert_eq!(info.states[185].frame, 32773);
        assert_eq!(info.states[419].frame, 32773);
        assert_eq!(info.states[685].frame, 32773);
        assert_eq!(info.states[47].tics, 4);
        assert_eq!(info.states[48].tics, 3);
        assert_eq!(info.pars[&(1, 9)], 240);
        assert!(info.strings["E1TEXT"].starts_with("Free at last"));
        assert!(info.strings["E1TEXT"].contains('\n'));
        assert!(info.strings["E1TEXT"].contains("When the nightmare first began...\n\nPerfect"));
        assert!(info.strings["NIGHTMARE"].contains("beatable at this skill level.\n\nNot"));
        // DEHACKED "No Clipping 1" is the DOOM 1 slot (vanilla idspispopd), Freedoom puts "idclip" there
        assert_eq!(info.cheats["idspispopd"], "idclip");
        assert_eq!(info.cheats["idclip"], "idspispopd");
        assert_eq!(info.strings["HUSTR_E1M1"], "E1M1: Outer Prison");
    }

    #[test]
    fn freedoom2() {
        let d = lump("/home/doombuild115/spec/iwads/freedoom2.wad", "DEHACKED");
        let mut info = Info::new();
        apply(&mut info, &String::from_utf8_lossy(&d));
        assert_eq!(info.pars[&(0, 12)], 630);
        assert_eq!(info.strings["HUSTR_1"], "MAP01: Hydroelectric Plant");
        assert_eq!(info.cheats["idclip"], "idclip");
    }
}
