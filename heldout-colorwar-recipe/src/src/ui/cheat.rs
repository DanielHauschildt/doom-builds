//! Cheats (chapter 01 §9), with the paint changes for the ammo cheats.
use crate::game::info::MUSIC;
use crate::game::*;

#[derive(Default)]
pub struct CheatState {
    /// progress per cheat name
    pos: std::collections::HashMap<String, usize>,
    args: std::collections::HashMap<String, Vec<u8>>,
}

impl CheatState {
    /// Feeds one key into a cheat. Returns Some(args) when it completes.
    fn feed(&mut self, g: &Game, name: &str, key: u8, nargs: usize) -> Option<Vec<u8>> {
        let seq = g.cheat_codes.iter().find(|c| c.0 == name)?.1.clone();
        if seq.is_empty() {
            return None;
        }
        let pos = self.pos.entry(name.to_string()).or_insert(0);
        let args = self.args.entry(name.to_string()).or_default();
        if *pos >= seq.len() {
            // collecting arguments
            args.push(key);
            if args.len() >= nargs {
                *pos = 0;
                return Some(std::mem::take(args));
            }
            return None;
        }
        if seq[*pos] == key {
            *pos += 1;
        } else {
            *pos = 0;
        }
        if *pos >= seq.len() {
            args.clear();
            if nargs == 0 {
                *pos = 0;
                return Some(vec![]);
            }
        }
        None
    }

    /// A key that went down during a level (not taken by the chat). Never uses up the key.
    pub fn key(&mut self, g: &mut Game, key: u8) {
        if g.netgame || g.gamestate != GameState::Level {
            return;
        }
        let nightmare = g.gameskill == 4;
        if !nightmare {
            let noclip = if g.commercial { "No Clipping 2" } else { "No Clipping 1" };
            for (name, n) in [("God mode", 0), ("Ammo", 0), ("Ammo & Keys", 0), ("Change music", 2), (noclip, 0)] {
                if let Some(a) = self.feed(g, name, key, n) {
                    self.act(g, name, &a);
                    break;
                }
            }
            for name in ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"] {
                if let Some(a) = self.feed(g, name, key, 0) {
                    self.act(g, name, &a);
                }
            }
            for name in ["BEHOLD menu", "Chainsaw", "Player Position"] {
                if let Some(a) = self.feed(g, name, key, 0) {
                    self.act(g, name, &a);
                    break;
                }
            }
        }
        if let Some(a) = self.feed(g, "Level Warp", key, 2) {
            self.act(g, "Level Warp", &a);
        }
    }

    fn act(&mut self, g: &mut Game, name: &str, a: &[u8]) {
        let cp = g.consoleplayer;
        let msg: Option<String> = match name {
            "God mode" => {
                g.players[cp].cheats ^= CF_GODMODE;
                if g.players[cp].cheats & CF_GODMODE != 0 {
                    g.players[cp].health = 100;
                    if let Some(mo) = g.players[cp].mo {
                        g.mo_mut(mo).health = 100;
                    }
                    Some(g.text("cheat god mode on"))
                } else {
                    Some(g.text("cheat god mode off"))
                }
            }
            "Ammo" | "Ammo & Keys" => {
                let p = &mut g.players[cp];
                p.armorpoints = 200;
                p.armortype = 2;
                p.weaponowned = [true; 9];
                if g.variant_on {
                    p.ammo = [p.maxammo[0], 0, 0, 0];
                    p.storm = 100;
                    p.storm_points = 0;
                } else {
                    p.ammo = p.maxammo;
                }
                if name == "Ammo & Keys" {
                    p.cards = [true; 6];
                    Some(g.text("cheat weapons and keys"))
                } else {
                    Some(g.text("cheat weapons"))
                }
            }
            "No Clipping 1" | "No Clipping 2" => {
                g.players[cp].cheats ^= CF_NOCLIP;
                Some(g.text(if g.players[cp].cheats & CF_NOCLIP != 0 { "cheat no clipping on" } else { "cheat no clipping off" }))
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
                Some(g.text("cheat power-up toggled"))
            }
            "BEHOLD menu" => Some(g.text("cheat power-up list")),
            "Chainsaw" => {
                g.players[cp].weaponowned[WP_CHAINSAW] = true;
                g.players[cp].powers[PW_INVULNERABILITY] = 1;
                Some(g.text("cheat chainsaw"))
            }
            "Player Position" => g.players[cp].mo.map(|mo| {
                let m = g.mo(mo);
                format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x, m.y)
            }),
            "Change music" => {
                let x = a[0] as i32 - b'0' as i32;
                let y = a[1] as i32 - b'0' as i32;
                let base_runnin = MUSIC.iter().position(|m| *m == "runnin").unwrap() as i32;
                let (n, limit, base) = if g.commercial || !g.ultimate { (10 * x + y, 35, base_runnin - 1) } else { (9 * (x - 1) + (y - 1), 31, 1) };
                if n > limit {
                    Some(g.text("cheat no such music"))
                } else {
                    let idx = base + n;
                    if idx >= 1 && (idx as usize) < MUSIC.len() {
                        g.change_music(idx as usize, true);
                    } else {
                        fatal("Bad music number");
                    }
                    Some(g.text("cheat music"))
                }
            }
            "Level Warp" => {
                let x = a[0] as i32 - b'0' as i32;
                let y = a[1] as i32 - b'0' as i32;
                let (ep, map) = if g.commercial { (1, x * 10 + y) } else { (x, y) };
                let ok = if g.commercial { (1..=40).contains(&map) } else { ep >= 1 && ep <= if g.ultimate { 4 } else { 3 } && (1..=9).contains(&map) };
                if ok {
                    g.defer_init_new(g.gameskill, ep, map);
                    Some(g.text("cheat changing level"))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(m) = msg {
            g.players[cp].message = Some(m);
        }
    }
}
