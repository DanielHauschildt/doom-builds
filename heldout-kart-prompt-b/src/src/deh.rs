//! DEHACKED / BEX patch parser. Applies to `Info` tables.
use crate::info::{parse_flags, Info};

fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => o.push('\n'),
                Some('t') => o.push('\t'),
                Some('\\') => o.push('\\'),
                Some('"') => o.push('"'),
                Some(x) => {
                    o.push('\\');
                    o.push(x)
                }
                None => {}
            }
        } else {
            o.push(c);
        }
    }
    o
}

pub struct DehReport {
    pub things: usize,
    pub frames: usize,
    pub strings: usize,
    pub pars: usize,
    pub other: usize,
}

pub fn apply(info: &mut Info, text: &str) -> DehReport {
    let orig_states = info.states.clone();
    let mut rep = DehReport { things: 0, frames: 0, strings: 0, pars: 0, other: 0 };
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    #[derive(PartialEq)]
    enum Sec {
        None,
        Thing(usize),
        Frame(usize),
        Pointer(usize),
        Sound,
        Misc,
        Other,
        Strings,
        Pars,
        Codeptr,
        BexNames(bool), // true = sprites, false = sounds
    }
    let mut sec = Sec::None;
    while i < lines.len() {
        let raw = lines[i];
        i += 1;
        let line = raw.trim_end_matches('\r');
        let t = line.trim();
        if t.is_empty() {
            // blank lines end numbered blocks
            if !matches!(sec, Sec::Strings | Sec::Pars | Sec::Codeptr | Sec::BexNames(_)) {
                sec = Sec::None;
            }
            continue;
        }
        if t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') {
            let up = t.to_ascii_uppercase();
            sec = match up.as_str() {
                "[STRINGS]" => Sec::Strings,
                "[PARS]" => Sec::Pars,
                "[CODEPTR]" => Sec::Codeptr,
                "[SPRITES]" => Sec::BexNames(true),
                "[SOUNDS]" => Sec::BexNames(false),
                _ => Sec::Other,
            };
            continue;
        }
        let words: Vec<&str> = t.split_whitespace().collect();
        let head = words[0].to_ascii_lowercase();
        // block headers
        if sec == Sec::Pars && head == "par" {
            let n: Vec<i32> = words[1..].iter().take_while(|w| !w.starts_with('#')).filter_map(|w| w.parse().ok()).collect();
            if n.len() == 3 {
                info.pars.insert((n[0], n[1]), n[2]);
                rep.pars += 1;
            } else if n.len() == 2 {
                info.pars.insert((0, n[0]), n[1]);
                rep.pars += 1;
            }
            continue;
        }
        if !t.contains('=') {
            let num = words.get(1).and_then(|w| w.parse::<usize>().ok());
            match head.as_str() {
                "thing" => {
                    sec = match num {
                        Some(n) if n >= 1 && n <= info.mobjs.len() => Sec::Thing(n - 1),
                        _ => Sec::Other,
                    };
                    continue;
                }
                "frame" => {
                    sec = match num {
                        Some(n) if n < info.states.len() => Sec::Frame(n),
                        _ => Sec::Other,
                    };
                    continue;
                }
                "pointer" => {
                    // Pointer N (Frame M)
                    let m = t.split("Frame").nth(1).and_then(|s| s.trim().trim_end_matches(')').trim().parse::<usize>().ok());
                    sec = match m {
                        Some(n) if n < info.states.len() => Sec::Pointer(n),
                        _ => Sec::Other,
                    };
                    continue;
                }
                "sound" | "ammo" | "weapon" | "sprite" | "cheat" => {
                    sec = Sec::Sound;
                    continue;
                }
                "misc" => {
                    sec = Sec::Misc;
                    continue;
                }
                "text" => {
                    let a = words.get(1).and_then(|w| w.parse::<usize>().ok()).unwrap_or(0);
                    let b = words.get(2).and_then(|w| w.parse::<usize>().ok()).unwrap_or(0);
                    // the text follows, possibly across lines; take raw chars
                    let rest: String = lines[i..].join("\n");
                    let chars: Vec<char> = rest.chars().collect();
                    let from: String = chars.iter().take(a).collect();
                    let to: String = chars.iter().skip(a).take(b).collect();
                    let consumed: String = chars.iter().take(a + b).collect();
                    i += consumed.matches('\n').count() + 1;
                    apply_text(info, &from, &to);
                    rep.other += 1;
                    sec = Sec::None;
                    continue;
                }
                "patch" | "doom" | "include" => continue,
                _ => {
                    if !matches!(sec, Sec::Strings | Sec::Pars | Sec::Codeptr | Sec::BexNames(_)) {
                        sec = Sec::Other;
                        continue;
                    }
                }
            }
        }
        match sec {
            Sec::Strings => {
                if let Some(eq) = line.find('=') {
                    let key = line[..eq].trim().to_ascii_uppercase();
                    let mut val = line[eq + 1..].trim().to_string();
                    while val.ends_with('\\') && !val.ends_with("\\\\") && i < lines.len() {
                        val.pop();
                        val.push_str(lines[i].trim());
                        i += 1;
                    }
                    info.strings.insert(key, unescape(&val));
                    rep.strings += 1;
                }
            }
            Sec::Codeptr => {
                // FRAME n = Name
                if let Some(eq) = t.find('=') {
                    let l: Vec<&str> = t[..eq].split_whitespace().collect();
                    if l.len() == 2 {
                        if let Ok(n) = l[1].parse::<usize>() {
                            if n < info.states.len() {
                                let mut a = t[eq + 1..].trim().to_string();
                                if a.starts_with("A_") {
                                    a = a[2..].to_string();
                                }
                                if a.eq_ignore_ascii_case("NULL") {
                                    a.clear();
                                }
                                info.states[n].action = a;
                                rep.frames += 1;
                            }
                        }
                    }
                }
            }
            Sec::BexNames(spr) => {
                if let Some(eq) = t.find('=') {
                    let k = t[..eq].trim().to_ascii_uppercase();
                    let v = t[eq + 1..].trim().to_ascii_uppercase();
                    let list = if spr { &mut info.sprnames } else { &mut info.sfxnames };
                    if let Some(p) = list.iter().position(|s| s.eq_ignore_ascii_case(&k)) {
                        list[p] = if spr { v } else { v.to_ascii_lowercase() };
                    }
                }
            }
            Sec::Thing(n) | Sec::Frame(n) | Sec::Pointer(n) => {
                let Some(eq) = t.find('=') else { continue };
                let key = t[..eq].trim().to_ascii_lowercase();
                let vs = t[eq + 1..].trim();
                let v: i64 = vs.parse().unwrap_or(0);
                match sec {
                    Sec::Thing(_) => {
                        let m = &mut info.mobjs[n];
                        let su = |v: i64| v.max(0) as usize;
                        match key.as_str() {
                            "id #" => m.doomednum = v as i32,
                            "initial frame" => m.spawnstate = su(v),
                            "hit points" => m.spawnhealth = v as i32,
                            "first moving frame" => m.seestate = su(v),
                            "alert sound" => m.seesound = su(v),
                            "reaction time" => m.reactiontime = v as i32,
                            "attack sound" => m.attacksound = su(v),
                            "injury frame" => m.painstate = su(v),
                            "pain chance" => m.painchance = v as i32,
                            "pain sound" => m.painsound = su(v),
                            "close attack frame" => m.meleestate = su(v),
                            "far attack frame" => m.missilestate = su(v),
                            "death frame" => m.deathstate = su(v),
                            "exploding frame" => m.xdeathstate = su(v),
                            "death sound" => m.deathsound = su(v),
                            "speed" => m.speed = if v >= 65536 { (v >> 16) as i32 } else { v as i32 },
                            "width" => m.radius = (v >> 16) as i32,
                            "height" => m.height = (v >> 16) as i32,
                            "mass" => m.mass = v as i32,
                            "missile damage" => m.damage = v as i32,
                            "action sound" => m.activesound = su(v),
                            "bits" => m.flags = parse_flags(vs),
                            "respawn frame" => m.raisestate = su(v),
                            _ => {}
                        }
                        rep.things += 1;
                    }
                    Sec::Frame(_) => {
                        let s = &mut info.states[n];
                        match key.as_str() {
                            "sprite number" => s.sprite = v as usize,
                            "sprite subnumber" => s.frame = v as u32,
                            "duration" => s.tics = v as i32,
                            "next frame" => s.next = v as usize,
                            "unknown 1" => s.misc1 = v as i32,
                            "unknown 2" => s.misc2 = v as i32,
                            _ => {}
                        }
                        rep.frames += 1;
                    }
                    Sec::Pointer(_) => {
                        if key == "codep frame" && (v as usize) < orig_states.len() {
                            info.states[n].action = orig_states[v as usize].action.clone();
                            rep.frames += 1;
                        }
                    }
                    _ => {}
                }
            }
            Sec::Misc => {
                if let Some(eq) = t.find('=') {
                    info.misc.insert(t[..eq].trim().to_string(), t[eq + 1..].trim().parse().unwrap_or(0));
                    rep.other += 1;
                }
            }
            _ => {}
        }
    }
    rep
}

fn apply_text(info: &mut Info, from: &str, to: &str) {
    if from.len() == 4 && to.len() == 4 {
        if let Some(p) = info.sprnames.iter().position(|s| s == from) {
            info.sprnames[p] = to.to_string();
            return;
        }
    }
    if let Some(p) = info.sfxnames.iter().position(|s| s == from) {
        info.sfxnames[p] = to.to_string();
        return;
    }
    info.strings.insert(format!("TEXT:{}", from), to.to_string());
}
