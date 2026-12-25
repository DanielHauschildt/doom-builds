//! DEHACKED / BEX patch parser, applied to the info tables.

use crate::info::{action_by_name, parse_flags, Info};

pub fn apply(info: &mut Info, text: &str, log: &mut Vec<String>) {
    let orig_actions: Vec<_> = info.states.iter().map(|s| s.action).collect();
    // Join BEX continuation lines inside [STRINGS].
    let raw: Vec<&str> = text.lines().collect();
    let mut i = 0;
    #[derive(PartialEq)]
    enum Sec {
        None,
        Thing(usize),
        Frame(usize),
        Pointer(usize),
        Misc,
        Strings,
        Pars,
        CodePtr,
        Skip,
    }
    let mut sec = Sec::None;
    let mut changes = 0;
    while i < raw.len() {
        let line = raw[i].trim_end_matches('\r');
        i += 1;
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        // Section headers
        let first = t.split_whitespace().next().unwrap_or("");
        let lower_first = first.to_ascii_lowercase();
        if t.starts_with('[') {
            sec = match t.to_ascii_uppercase().as_str() {
                "[STRINGS]" => Sec::Strings,
                "[PARS]" => Sec::Pars,
                "[CODEPTR]" => Sec::CodePtr,
                _ => Sec::Skip,
            };
            continue;
        }
        let num_after = |s: &str| -> Option<usize> { s.split_whitespace().nth(1).and_then(|x| x.parse().ok()) };
        if !t.contains('=') {
            match lower_first.as_str() {
                "thing" => {
                    sec = match num_after(t) {
                        Some(n) if n >= 1 && n <= info.mobjs.len() => Sec::Thing(n - 1),
                        _ => Sec::Skip,
                    }
                }
                "frame" => {
                    sec = match num_after(t) {
                        Some(n) if n < info.states.len() => Sec::Frame(n),
                        _ => Sec::Skip,
                    }
                }
                "pointer" => {
                    // Pointer N (Frame M)
                    let m = t.split("Frame").nth(1).and_then(|x| x.trim().trim_end_matches(')').trim().parse::<usize>().ok());
                    sec = match m {
                        Some(m) if m < info.states.len() => Sec::Pointer(m),
                        _ => Sec::Skip,
                    }
                }
                "misc" => sec = Sec::Misc,
                "text" => {
                    // Text <oldlen> <newlen>: following raw characters
                    let parts: Vec<usize> = t.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
                    if parts.len() == 2 {
                        let rest: String = raw[i..].join("\n");
                        let chars: Vec<char> = rest.chars().collect();
                        let total = parts[0] + parts[1];
                        if chars.len() >= total {
                            let old: String = chars[..parts[0]].iter().collect();
                            let new: String = chars[parts[0]..total].iter().collect();
                            apply_text(info, &old, &new);
                            changes += 1;
                            // advance i over consumed lines
                            let consumed: String = chars[..total].iter().collect();
                            i += consumed.matches('\n').count() + 1;
                        }
                    }
                    sec = Sec::None;
                }
                "patch" | "doom" => {}
                _ => {
                    if sec == Sec::Pars && lower_first == "par" {
                        let n: Vec<i32> = t.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
                        if n.len() >= 3 {
                            info.pars.insert((n[0], n[1]), n[2]);
                        } else if n.len() == 2 {
                            info.pars.insert((0, n[0]), n[1]);
                        }
                        changes += 1;
                    } else if matches!(lower_first.as_str(), "sound" | "ammo" | "weapon" | "cheat" | "sprite") {
                        sec = Sec::Skip;
                    }
                }
            }
            continue;
        }
        // key = value
        let (k, v) = match t.split_once('=') {
            Some((k, v)) => (k.trim(), v.trim()),
            None => continue,
        };
        match sec {
            Sec::Strings => {
                let mut val = v.to_string();
                while val.ends_with('\\') && i < raw.len() {
                    val.pop();
                    val.push_str(raw[i].trim());
                    i += 1;
                }
                let val = val.replace("\\n", "\n").replace("\\\"", "\"");
                info.strings.insert(k.to_ascii_uppercase(), val);
                changes += 1;
            }
            Sec::Thing(n) => {
                let val: i64 = v.parse().unwrap_or(0);
                let m = &mut info.mobjs[n];
                let vi = val as i32;
                let vs = val as usize;
                match k.to_ascii_lowercase().as_str() {
                    "id #" => m.doomednum = vi,
                    "initial frame" => m.spawnstate = vs,
                    "hit points" => m.spawnhealth = vi,
                    "first moving frame" => m.seestate = vs,
                    "alert sound" => m.seesound = vs,
                    "reaction time" => m.reactiontime = vi,
                    "attack sound" => m.attacksound = vs,
                    "injury frame" => m.painstate = vs,
                    "pain chance" => m.painchance = vi,
                    "pain sound" => m.painsound = vs,
                    "close attack frame" => m.meleestate = vs,
                    "far attack frame" => m.missilestate = vs,
                    "death frame" => m.deathstate = vs,
                    "exploding frame" => m.xdeathstate = vs,
                    "death sound" => m.deathsound = vs,
                    "speed" => m.speed = vi,
                    "width" => m.radius = vi,
                    "height" => m.height = vi,
                    "mass" => m.mass = vi,
                    "missile damage" => m.damage = vi,
                    "action sound" => m.activesound = vs,
                    "bits" => {
                        m.flags = if v.chars().all(|c| c.is_ascii_digit() || c == '-') { val as u32 } else { parse_flags(v) }
                    }
                    "respawn frame" => m.raisestate = vs,
                    _ => {}
                }
                changes += 1;
            }
            Sec::Frame(n) => {
                let val: i32 = v.parse().unwrap_or(0);
                let s = &mut info.states[n];
                match k.to_ascii_lowercase().as_str() {
                    "sprite number" => s.sprite = val as usize,
                    "sprite subnumber" => s.frame = val,
                    "duration" => s.tics = val,
                    "next frame" => s.next = val as usize,
                    "unknown 1" => s.misc1 = val,
                    "unknown 2" => s.misc2 = val,
                    _ => {}
                }
                changes += 1;
            }
            Sec::Pointer(m) => {
                if k.eq_ignore_ascii_case("codep frame") {
                    if let Ok(src) = v.parse::<usize>() {
                        if src < orig_actions.len() {
                            info.states[m].action = orig_actions[src];
                            changes += 1;
                        }
                    }
                }
            }
            Sec::CodePtr => {
                // FRAME n = ActionName
                if let Some(n) = k.split_whitespace().nth(1).and_then(|x| x.parse::<usize>().ok()) {
                    if n < info.states.len() {
                        info.states[n].action = action_by_name(v);
                        changes += 1;
                    }
                }
            }
            Sec::Misc | Sec::Skip | Sec::None | Sec::Pars => {}
        }
    }
    log.push(format!("DEHACKED: {} changes applied", changes));
}

fn apply_text(info: &mut Info, old: &str, new: &str) {
    if old.len() == 4 && new.len() == 4 {
        for s in info.sprites.iter_mut() {
            if s == old {
                *s = new.to_string();
                return;
            }
        }
    }
    for s in info.sounds.iter_mut() {
        if s == old {
            *s = new.to_string();
            return;
        }
    }
    for v in info.strings.values_mut() {
        if v == old {
            *v = new.to_string();
        }
    }
}
