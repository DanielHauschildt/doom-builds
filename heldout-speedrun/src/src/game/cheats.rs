//! Cheats (chapter 01 §9). `iddt` belongs to the automap.
use super::*;
use crate::game::gameloop::music_index;

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pos: usize,
    params: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct CheatState {
    /// progress per cheat name
    progress: Vec<(&'static str, Progress)>,
}

/// Original codes, for the length rule of patched parameter cheats.
const ORIG_MUS: usize = 5;
const ORIG_CLEV: usize = 6;

impl Game {
    /// Offer one key to a cheat. Returns the parameters when it happens.
    fn cheat_check(&mut self, name: &'static str, nparams: usize, key: i32) -> Option<Vec<u8>> {
        let code = self.info.cheat(name).to_vec();
        if nparams > 0 {
            let orig = if name == "Change music" { ORIG_MUS } else { ORIG_CLEV };
            if code.len() < orig {
                return None;
            }
        }
        let st = &mut self.cheat;
        let idx = match st.progress.iter().position(|(n, _)| *n == name) {
            Some(i) => i,
            None => {
                st.progress.push((name, Progress::default()));
                st.progress.len() - 1
            }
        };
        let p = &mut st.progress[idx].1;
        let key = (key & 0xff) as u8;
        if code.is_empty() && nparams == 0 {
            return Some(Vec::new());
        }
        if p.pos < code.len() {
            if key == code[p.pos] {
                p.pos += 1;
            } else {
                p.pos = 0;
                p.params.clear();
            }
        } else {
            p.params.push(key);
            p.pos += 1;
        }
        if p.pos == code.len() + nparams && p.pos > 0 {
            p.pos = 0;
            return Some(std::mem::take(&mut p.params));
        }
        None
    }

    /// A key going down during a level (§9.1-§9.3).
    pub fn cheat_feed(&mut self, key: i32) {
        if self.netgame {
            return;
        }
        let cp = self.consoleplayer;
        if self.gameskill != 4 {
            let noclip = if self.mode == GameMode::Commercial { "No Clipping 2" } else { "No Clipping 1" };
            if self.cheat_check("God mode", 0, key).is_some() {
                self.sr_cheat_used();
                let p = &mut self.players[cp];
                p.cheats ^= CF_GODMODE;
                if p.cheats & CF_GODMODE != 0 {
                    if let Some(m) = p.mo {
                        self.mobjs[m].health = 100;
                    }
                    self.players[cp].health = 100;
                    self.message(cp, self.text("STSTR_DQDON"));
                } else {
                    self.message(cp, self.text("STSTR_DQDOFF"));
                }
            } else if self.cheat_check("Ammo", 0, key).is_some() {
                self.sr_cheat_used();
                self.cheat_give_all(false);
                self.message(cp, self.text("STSTR_FAADDED"));
            } else if self.cheat_check("Ammo & Keys", 0, key).is_some() {
                self.sr_cheat_used();
                self.cheat_give_all(true);
                self.message(cp, self.text("STSTR_KFAADDED"));
            } else if let Some(b) = self.cheat_check("Change music", 2, key) {
                self.cheat_music(&b);
            } else if self.cheat_check(noclip, 0, key).is_some() {
                self.sr_cheat_used();
                let p = &mut self.players[cp];
                p.cheats ^= CF_NOCLIP;
                let on = p.cheats & CF_NOCLIP != 0;
                self.message(cp, self.text(if on { "STSTR_NCON" } else { "STSTR_NCOFF" }));
            }
            const BEHOLD: [&str; 6] =
                ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"];
            for (i, name) in BEHOLD.iter().enumerate() {
                if self.cheat_check(name, 0, key).is_some() {
                    self.sr_cheat_used();
                    if self.players[cp].powers[i] == 0 {
                        self.give_power(cp, i);
                    } else if i != PW_STRENGTH {
                        self.players[cp].powers[i] = 1;
                    } else {
                        self.players[cp].powers[i] = 0;
                    }
                    self.message(cp, self.text("STSTR_BEHOLDX"));
                }
            }
            if self.cheat_check("BEHOLD menu", 0, key).is_some() {
                self.sr_cheat_used();
                self.message(cp, self.text("STSTR_BEHOLD"));
            } else if self.cheat_check("Chainsaw", 0, key).is_some() {
                self.sr_cheat_used();
                self.players[cp].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.message(cp, self.text("STSTR_CHOPPERS"));
            } else if self.cheat_check("Player Position", 0, key).is_some() {
                if let Some(m) = self.players[cp].mo {
                    let m = &self.mobjs[m];
                    let s = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32);
                    self.message(cp, s);
                }
            }
        }
        if let Some(b) = self.cheat_check("Level Warp", 2, key) {
            self.cheat_level(&b);
        }
    }

    fn cheat_give_all(&mut self, keys: bool) {
        let cp = self.consoleplayer;
        let p = &mut self.players[cp];
        p.armorpoints = 200;
        p.armortype = 2;
        for w in p.weaponowned.iter_mut() {
            *w = true;
        }
        for i in 0..NUMAMMO {
            p.ammo[i] = p.maxammo[i];
        }
        if keys {
            for c in p.cards.iter_mut() {
                *c = true;
            }
        }
    }

    /// §9.5
    fn cheat_music(&mut self, b: &[u8]) {
        let cp = self.consoleplayer;
        self.message(cp, self.text("STSTR_MUS"));
        let a = b[0] as i32 - b'0' as i32;
        let c = b[1] as i32 - b'0' as i32;
        let musnum;
        if self.mode == GameMode::Commercial || self.version < GameVersion::Ultimate {
            let n = a * 10 + c;
            if n > 35 && self.version >= GameVersion::V18 {
                self.message(cp, self.text("STSTR_NOMUS"));
                return;
            }
            musnum = music_index("runnin") + n - 1;
        } else {
            let n = (a - 1) * 9 + (c - 1);
            if n > 31 {
                self.message(cp, self.text("STSTR_NOMUS"));
                return;
            }
            musnum = music_index("e1m1") + n;
        }
        self.change_music(musnum, true);
    }

    /// §9.6
    fn cheat_level(&mut self, b: &[u8]) {
        let (epsd, map);
        if self.mode == GameMode::Commercial {
            epsd = 0;
            map = (b[0] as i32 - b'0' as i32) * 10 + b[1] as i32 - b'0' as i32;
            if !(1..=40).contains(&map) {
                return;
            }
        } else {
            epsd = b[0] as i32 - b'0' as i32;
            map = b[1] as i32 - b'0' as i32;
            let maxep = match self.mode {
                GameMode::Shareware => 1,
                _ if self.version >= GameVersion::Ultimate => 4,
                _ => 3,
            };
            if !(1..=maxep).contains(&epsd) || !(1..=9).contains(&map) {
                return;
            }
        }
        let name = if self.mode == GameMode::Commercial {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", epsd, map)
        };
        if self.wad.check_num(&name).is_none() {
            fatal(&format!("W_GetNumForName: {} not found!", name));
        }
        self.sr_cheat_used();
        let cp = self.consoleplayer;
        self.message(cp, self.text("STSTR_CLEV"));
        self.defer_new_game(self.gameskill, epsd, map);
    }
}
