//! Cheats (chapter 01 §9).
use super::*;

#[derive(Clone, Debug, Default)]
pub struct CheatState {
    /// progress per cheat (by name), and collected argument keys
    pub progress: std::collections::HashMap<String, usize>,
    pub args: std::collections::HashMap<String, Vec<u8>>,
}

impl Game {
    fn cheat_code(&self, name: &str) -> String {
        self.cheat_codes.iter().find(|(n, _)| n == name).map(|(_, c)| c.clone()).unwrap_or_default()
    }

    /// Offers a key to one cheat; returns the argument keys when it completes.
    fn cheat_check(&mut self, name: &str, key: u8, nargs: usize) -> Option<Vec<u8>> {
        let code = self.cheat_code(name).into_bytes();
        let prog = *self.cheats.progress.get(name).unwrap_or(&0);
        if code.is_empty() && nargs == 0 { return Some(vec![]); }
        if prog < code.len() {
            if key == code[prog] {
                let np = prog + 1;
                if np == code.len() && nargs == 0 {
                    self.cheats.progress.insert(name.into(), 0);
                    return Some(vec![]);
                }
                self.cheats.progress.insert(name.into(), np);
                self.cheats.args.insert(name.into(), vec![]);
            } else {
                self.cheats.progress.insert(name.into(), 0);
            }
            None
        } else {
            let a = self.cheats.args.entry(name.into()).or_default();
            a.push(key);
            if a.len() >= nargs {
                let r = a.clone();
                self.cheats.progress.insert(name.into(), 0);
                self.cheats.args.insert(name.into(), vec![]);
                Some(r)
            } else { None }
        }
    }

    /// Called for each key going down during a level (not taken by chat). Never keeps the key.
    pub fn cheat_responder(&mut self, key: u8) {
        if self.netgame { return; }
        let key = key.to_ascii_lowercase();
        let nightmare = self.gameskill == 4;
        let p = self.consoleplayer;
        if !nightmare {
            // group 1
            let noclip = if self.mode == Mode::Commercial { "No Clipping 2" } else { "No Clipping 1" };
            for name in ["God mode", "Ammo", "Ammo & Keys", "Change music", noclip] {
                let nargs = if name == "Change music" { 2 } else { 0 };
                if let Some(args) = self.cheat_check(name, key, nargs) {
                    self.cheat_effect(name, &args);
                    break;
                }
            }
            // group 2
            for (i, name) in ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"].iter().enumerate() {
                if self.cheat_check(name, key, 0).is_some() {
                    let pw = [PW_INVULNERABILITY, PW_STRENGTH, PW_INVISIBILITY, PW_IRONFEET, PW_ALLMAP, PW_INFRARED][i];
                    if self.players[p].powers[pw] == 0 { self.give_power(p, pw); }
                    else if pw == PW_STRENGTH { self.players[p].powers[pw] = 0; }
                    else { self.players[p].powers[pw] = 1; }
                    self.players[p].message = Some(self.text("cheat power-up toggled"));
                }
            }
            // group 3
            for name in ["BEHOLD menu", "Chainsaw", "Player Position"] {
                if let Some(args) = self.cheat_check(name, key, 0) {
                    self.cheat_effect(name, &args);
                    break;
                }
            }
        }
        if let Some(args) = self.cheat_check("Level Warp", key, 2) {
            self.cheat_effect("Level Warp", &args);
        }
    }

    fn cheat_effect(&mut self, name: &str, args: &[u8]) {
        let p = self.consoleplayer;
        match name {
            "God mode" => {
                self.players[p].cheats ^= CF_GODMODE;
                if self.players[p].cheats & CF_GODMODE != 0 {
                    if let Some(m) = self.players[p].mo { self.mobjs[m].health = 100; }
                    self.players[p].health = 100;
                    self.players[p].message = Some(self.text("cheat god mode on"));
                } else {
                    self.players[p].message = Some(self.text("cheat god mode off"));
                }
            }
            "Ammo" | "Ammo & Keys" => {
                let pl = &mut self.players[p];
                pl.armorpoints = 200;
                pl.armortype = 2;
                for w in 0..9 { pl.weaponowned[w] = true; }
                for a in 0..4 { pl.ammo[a] = pl.maxammo[a]; }
                if name == "Ammo & Keys" {
                    for k in 0..6 { pl.cards[k] = true; }
                    self.players[p].message = Some(self.text("cheat weapons and keys"));
                } else {
                    self.players[p].message = Some(self.text("cheat weapons"));
                }
            }
            "No Clipping 1" | "No Clipping 2" => {
                self.players[p].cheats ^= CF_NOCLIP;
                let k = if self.players[p].cheats & CF_NOCLIP != 0 { "cheat no clipping on" } else { "cheat no clipping off" };
                self.players[p].message = Some(self.text(k));
            }
            "BEHOLD menu" => self.players[p].message = Some(self.text("cheat power-up list")),
            "Chainsaw" => {
                self.players[p].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[p].powers[PW_INVULNERABILITY] = 1;
                self.players[p].message = Some(self.text("cheat chainsaw"));
            }
            "Player Position" => {
                if let Some(m) = self.players[p].mo {
                    let mo = &self.mobjs[m];
                    self.players[p].message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", mo.angle, mo.x as u32, mo.y as u32));
                }
            }
            "Change music" => {
                let a = args[0] as i32 - b'0' as i32;
                let b = args[1] as i32 - b'0' as i32;
                let base: i64; let n: i64; let limit;
                if self.mode == Mode::Commercial || self.version < Version::Ultimate {
                    n = (10 * a + b) as i64 - 1; base = Game::music_num("runnin") as i64; limit = 35 - 1;
                } else {
                    n = (9 * (a - 1) + (b - 1)) as i64; base = Game::music_num("e1m1") as i64; limit = 31;
                }
                if n > limit {
                    self.players[p].message = Some(self.text("cheat no such music"));
                } else {
                    self.players[p].message = Some(self.text("cheat music"));
                    let num = base + n;
                    if num < 1 { crate::fatal("Bad music number"); }
                    self.change_music(num as usize, true);
                }
            }
            "Level Warp" => {
                let a = args[0] as i32 - b'0' as i32;
                let b = args[1] as i32 - b'0' as i32;
                let (ep, map);
                if self.mode == Mode::Commercial {
                    ep = 0; map = a * 10 + b;
                    if !(1..=40).contains(&map) { return; }
                } else {
                    ep = a; map = b;
                    let maxep = if self.version >= Version::Ultimate { 4 } else { 3 };
                    if ep < 1 || ep > maxep || !(1..=9).contains(&map) { return; }
                }
                self.players[p].message = Some(self.text("cheat changing level"));
                if self.res.wad.find(&self.map_name(if ep == 0 { 1 } else { ep }, map)).is_none() {
                    crate::fatal(&format!("W_GetNumForName: {} not found!", self.map_name(ep.max(1), map)));
                }
                self.defered_init_new(self.gameskill, ep, map);
            }
            _ => {}
        }
    }
}
