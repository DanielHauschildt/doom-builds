//! The DEHACKED lump (with the BEX [STRINGS] and [PARS] sections).
use crate::game::Game;

fn defaults() -> Vec<(&'static str, &'static str)> {
    vec![
        ("SAVEDEAD", "You can't save if you aren't playing!\n\npress a key."),
        ("LOADNET", "you can't do load while in a net game!\n\npress a key."),
        ("QLOADNET", "you can't quickload during a netgame!\n\npress a key."),
        ("QSAVESPOT", "you haven't picked a quicksave slot yet!\n\npress a key."),
        ("SAVEDEAD", "You can't save if you aren't playing!\n\npress a key."),
        ("NEWGAME", "you can't start a new game\nwhile in a network game.\n\npress a key."),
        ("NIGHTMARE", "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n."),
        ("ENDGAME", "are you sure you want to end the game?\n\npress y or n."),
        ("NETEND", "you can't end a netgame!\n\npress a key."),
        ("MSGOFF", "Messages OFF"),
        ("MSGON", "Messages ON"),
        ("DETAILHI", "High detail"),
        ("DETAILLO", "Low detail"),
        ("GAMMALVL0", "Gamma correction OFF"),
        ("GAMMALVL1", "Gamma correction level 1"),
        ("GAMMALVL2", "Gamma correction level 2"),
        ("GAMMALVL3", "Gamma correction level 3"),
        ("GAMMALVL4", "Gamma correction level 4"),
        ("EMPTYSTRING", "empty slot"),
        ("DOSY", "(press y to quit to dos.)"),
        ("QUITMSG", "are you sure you want to\nquit this great game?"),
        ("SWSTRING", "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key."),
    ]
}

pub fn apply(g: &mut Game, text: &str) {
    for (k, v) in defaults() {
        g.strings.map.entry(k.to_string()).or_insert_with(|| v.to_string());
    }
    let orig_states = g.states.clone();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    #[derive(PartialEq)]
    enum Sec {
        None,
        Thing(usize),
        Frame(usize),
        Pointer(usize),
        Strings,
        Pars,
        Other,
    }
    let mut sec = Sec::None;
    while i < lines.len() {
        let raw = lines[i];
        i += 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            sec = match line.to_ascii_uppercase().as_str() {
                "[STRINGS]" => Sec::Strings,
                "[PARS]" => Sec::Pars,
                _ => Sec::Other,
            };
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let head = words[0].to_ascii_lowercase();
        let num = words.get(1).and_then(|w| w.parse::<usize>().ok());
        if !line.contains('=') {
            match (head.as_str(), num) {
                ("thing", Some(n)) => sec = Sec::Thing(n),
                ("frame", Some(n)) => sec = Sec::Frame(n),
                ("pointer", Some(_)) => {
                    // Pointer N (Frame M)
                    let m = line.split("Frame").nth(1).and_then(|s| s.trim().trim_end_matches(')').trim().parse::<usize>().ok());
                    sec = m.map(Sec::Pointer).unwrap_or(Sec::Other);
                }
                ("patch", _) | ("doom", _) => {}
                _ => sec = Sec::Other,
            }
            continue;
        }
        let (k, v) = line.split_once('=').unwrap();
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        let ival = || val.parse::<i64>().unwrap_or(0) as i32;
        match sec {
            Sec::Frame(n) if n < g.states.len() => {
                let s = &mut g.states[n];
                match key.as_str() {
                    "sprite number" => s.sprite = ival() as u16,
                    "sprite subnumber" => s.frame = ival() as u32,
                    "duration" => s.tics = ival(),
                    "next frame" => s.next = ival() as u16,
                    "unknown 1" => s.misc1 = ival(),
                    "unknown 2" => s.misc2 = ival(),
                    _ => {}
                }
            }
            Sec::Pointer(n) if n < g.states.len() => {
                if key == "codep frame" {
                    let src = ival() as usize;
                    if src < orig_states.len() {
                        g.states[n].action = orig_states[src].action;
                    }
                }
            }
            Sec::Thing(n) if n >= 1 && n <= g.mobjinfo.len() => {
                let m = &mut g.mobjinfo[n - 1];
                let v = ival();
                match key.as_str() {
                    "id #" => m.doomednum = v,
                    "initial frame" => m.spawnstate = v as u16,
                    "hit points" => m.spawnhealth = v,
                    "first moving frame" => m.seestate = v as u16,
                    "alert sound" => m.seesound = v as u16,
                    "reaction time" => m.reactiontime = v,
                    "attack sound" => m.attacksound = v as u16,
                    "injury frame" => m.painstate = v as u16,
                    "pain chance" => m.painchance = v,
                    "pain sound" => m.painsound = v as u16,
                    "close attack frame" => m.meleestate = v as u16,
                    "far attack frame" => m.missilestate = v as u16,
                    "death frame" => m.deathstate = v as u16,
                    "exploding frame" => m.xdeathstate = v as u16,
                    "death sound" => m.deathsound = v as u16,
                    "speed" => m.speed = v,
                    "width" => m.radius = v,
                    "height" => m.height = v,
                    "mass" => m.mass = v,
                    "missile damage" => m.damage = v,
                    "action sound" => m.activesound = v as u16,
                    "bits" => m.flags = v as u32,
                    "respawn frame" => m.raisestate = v as u16,
                    _ => {}
                }
            }
            Sec::Strings => {
                let name = k.trim().to_ascii_uppercase();
                let mut s = val.to_string();
                while s.ends_with('\\') && i < lines.len() {
                    s.pop();
                    s.push_str(lines[i].trim());
                    i += 1;
                }
                g.strings.map.insert(name, s.replace("\\n", "\n"));
            }
            _ => {}
        }
        if sec == Sec::Pars {
            // "par e m secs" or "par m secs"
        }
    }
    // [PARS] lines have no '=': handled here
    let mut in_pars = false;
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            in_pars = t.eq_ignore_ascii_case("[PARS]");
            continue;
        }
        if in_pars && t.to_ascii_lowercase().starts_with("par") {
            let nums: Vec<i32> = t.split('#').next().unwrap().split_whitespace().skip(1).filter_map(|w| w.parse().ok()).collect();
            match nums.len() {
                3 => {
                    g.strings.map.insert(format!("PAR_E{}M{}", nums[0], nums[1]), nums[2].to_string());
                }
                2 => {
                    g.strings.map.insert(format!("PAR_MAP{:02}", nums[0]), nums[1].to_string());
                }
                _ => {}
            }
        }
    }
}
