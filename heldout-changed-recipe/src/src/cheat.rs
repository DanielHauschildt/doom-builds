// Cheats (chapter 01 §9).
use crate::game::*;
use std::sync::Mutex;

struct Progress {
    pos: Vec<usize>,      // per cheat name index
    args: Vec<Vec<u8>>,   // for idmus / idclev
}

static PROGRESS: Mutex<Option<Progress>> = Mutex::new(None);

const ORDER: [&[&str]; 4] = [
    &["God mode", "Ammo", "Ammo & Keys", "Change music", "NOCLIP"],
    &["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"],
    &["BEHOLD menu", "Chainsaw", "Player Position"],
    &["Level Warp"],
];

/// Feeds one key to a cheat; returns true when it completes.
fn feed(g: &Game, pr: &mut Progress, idx: usize, name: &str, key: u8, nargs: usize) -> bool {
    let seq = g.info.cheat(name).to_vec();
    if seq.is_empty() {
        return false;
    }
    let p = pr.pos[idx];
    if p < seq.len() {
        if key == seq[p] {
            pr.pos[idx] += 1;
            if pr.pos[idx] == seq.len() && nargs == 0 {
                pr.pos[idx] = 0;
                return true;
            }
            if pr.pos[idx] == seq.len() {
                pr.args[idx].clear();
            }
        } else {
            pr.pos[idx] = 0;
        }
        false
    } else {
        pr.args[idx].push(key);
        if pr.args[idx].len() == nargs {
            pr.pos[idx] = 0;
            return true;
        }
        false
    }
}

pub fn cheat_key(g: &mut Game, key: i32) {
    if !(0..256).contains(&key) {
        return;
    }
    let key = (key as u8).to_ascii_lowercase();
    if g.netgame {
        return;
    }
    let mut guard = PROGRESS.lock().unwrap();
    if guard.is_none() {
        *guard = Some(Progress { pos: vec![0; 32], args: vec![Vec::new(); 32] });
    }
    let pr = guard.as_mut().unwrap();
    let nightmare = g.gameskill == 4;
    let noclip_name = if g.is_commercial() { "No Clipping 2" } else { "No Clipping 1" };
    let mut fired: Vec<(String, Vec<u8>)> = Vec::new();
    for (gi, group) in ORDER.iter().enumerate() {
        for name in group.iter() {
            let real = if *name == "NOCLIP" { noclip_name } else { name };
            if real != "Level Warp" && nightmare {
                continue;
            }
            let idx = crate::info::CHEAT_NAMES.iter().position(|(n, _)| *n == real).unwrap_or(31);
            let nargs = if real == "Level Warp" || real == "Change music" { 2 } else { 0 };
            if feed(g, pr, idx, real, key, nargs) {
                fired.push((real.to_string(), pr.args[idx].clone()));
                if gi != 1 {
                    break;
                }
            }
        }
    }
    drop(guard);
    for (name, args) in fired {
        do_cheat(g, &name, &args);
    }
}

fn do_cheat(g: &mut Game, name: &str, args: &[u8]) {
    let cp = g.consoleplayer;
    let msg: String;
    match name {
        "God mode" => {
            g.players[cp].cheats ^= CF_GODMODE;
            if g.players[cp].cheats & CF_GODMODE != 0 {
                if let Some(mo) = g.players[cp].mo {
                    g.mobjs[mo].health = 100;
                }
                g.players[cp].health = 100;
                msg = g.text("cheat god mode on");
            } else {
                msg = g.text("cheat god mode off");
            }
        }
        "Ammo" | "Ammo & Keys" => {
            let p = &mut g.players[cp];
            p.armorpoints = 200;
            p.armortype = 2;
            p.weaponowned = [true; 9];
            for i in 0..4 {
                p.ammo[i] = p.maxammo[i];
            }
            if name == "Ammo & Keys" {
                p.cards = [true; 6];
                msg = g.text("cheat weapons and keys");
            } else {
                msg = g.text("cheat weapons");
            }
        }
        "No Clipping 1" | "No Clipping 2" => {
            g.players[cp].cheats ^= CF_NOCLIP;
            msg = if g.players[cp].cheats & CF_NOCLIP != 0 { g.text("cheat no clipping on") } else { g.text("cheat no clipping off") };
        }
        "Invincibility" | "Berserk" | "Invisibility" | "Radiation Suit" | "Auto-map" | "Lite-Amp Goggles" => {
            let i = ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"].iter().position(|n| *n == name).unwrap();
            if g.players[cp].powers[i] == 0 {
                g.give_power(cp, i);
            } else if i != PW_STRENGTH {
                g.players[cp].powers[i] = 1;
            } else {
                g.players[cp].powers[i] = 0;
            }
            msg = g.text("cheat power-up toggled");
        }
        "BEHOLD menu" => msg = g.text("cheat power-up list"),
        "Chainsaw" => {
            g.players[cp].weaponowned[7] = true;
            g.players[cp].powers[PW_INVULNERABILITY] = 1;
            msg = g.text("cheat chainsaw");
        }
        "Player Position" => {
            let (a, x, y) = g.players[cp].mo.map(|m| (g.mobjs[m].angle, g.mobjs[m].x, g.mobjs[m].y)).unwrap_or((0, 0, 0));
            msg = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", a, x as u32, y as u32);
        }
        "Change music" => {
            let a = args[0] as i32 - '0' as i32;
            let b = args[1] as i32 - '0' as i32;
            let (n, ok, base) = if g.is_commercial() || g.version < Version::Ultimate {
                let n = 10 * a + b;
                (n - 1, n <= 35, crate::tables::mus::RUNNIN)
            } else {
                let n = 9 * (a - 1) + (b - 1);
                (n, n <= 31, 1)
            };
            if ok {
                g.change_music(base + n, true);
                msg = g.text("cheat music");
            } else {
                msg = g.text("cheat no such music");
            }
        }
        "Level Warp" => {
            let a = args[0] as i32 - '0' as i32;
            let b = args[1] as i32 - '0' as i32;
            let (e, m) = if g.is_commercial() {
                let m = a * 10 + b;
                if !(1..=40).contains(&m) {
                    return;
                }
                (1, m)
            } else {
                let maxe = if g.version >= Version::Ultimate { 4 } else { 3 };
                if !(1..=maxe).contains(&a) || !(1..=9).contains(&b) {
                    return;
                }
                (a, b)
            };
            msg = g.text("cheat changing level");
            let sk = g.gameskill;
            g.defer_init_new(sk, e, m);
        }
        _ => return,
    }
    g.players[cp].message = Some(msg);
}
