// Cheats (spec chapter 01 §9).
use crate::defs::*;
use crate::game::*;

#[derive(Clone, Default)]
pub struct Cheat {
    pub name: &'static str,
    pub seq: Vec<u8>,
    pub params: usize, // 0 or 2
    pub pos: usize,
    pub args: Vec<u8>,
    pub never: bool,
}

#[derive(Default)]
pub struct CheatState {
    pub list: Vec<Cheat>,
}

impl Cheat {
    /// Offers a key; returns true when the cheat is complete.
    fn check(&mut self, key: u8) -> bool {
        if self.never {
            return false;
        }
        if self.seq.is_empty() && self.params == 0 {
            return true;
        }
        if self.pos < self.seq.len() {
            if key == self.seq[self.pos] {
                self.pos += 1;
                if self.pos == self.seq.len() && self.params == 0 {
                    self.pos = 0;
                    return true;
                }
            } else {
                self.pos = 0;
            }
            return false;
        }
        self.args.push(key);
        if self.args.len() == self.params {
            self.pos = 0;
            return true;
        }
        false
    }
}

impl Game {
    pub fn cheats_init(&mut self) {
        let mut list = vec![];
        for (name, orig) in crate::dehacked::CHEAT_NAMES.iter() {
            let mut seq = orig.as_bytes().to_vec();
            if let Some((_, s)) = self.ui.cheat_override.iter().rev().find(|(n, _)| n == name) {
                seq = s.clone();
            }
            let params = if *name == "Change music" || *name == "Level Warp" { 2 } else { 0 };
            let never = params == 2 && seq.len() < orig.len();
            list.push(Cheat { name, seq, params, pos: 0, args: vec![], never });
        }
        self.cheats.list = list;
    }

    fn cheat_idx(&self, name: &str) -> usize {
        self.cheats.list.iter().position(|c| c.name == name).unwrap()
    }

    fn try_cheat(&mut self, name: &str, key: u8) -> Option<Vec<u8>> {
        let i = self.cheat_idx(name);
        let c = &mut self.cheats.list[i];
        if c.check(key) {
            Some(std::mem::take(&mut c.args))
        } else {
            None
        }
    }

    fn cheat_msg(&mut self, patchname: &str) {
        let t = self.text(patchname);
        self.players[self.consoleplayer].message = Some(t);
    }

    /// A key went down during a level (spec 01 §9). Never uses up the key.
    pub fn cheat_responder(&mut self, key: u8) {
        if self.netgame {
            return;
        }
        let cp = self.consoleplayer;
        let key = key.to_ascii_lowercase();
        if self.gameskill != 4 {
            // group 1, first only
            let noclip = if self.gamemode == GameMode::Commercial { "No Clipping 2" } else { "No Clipping 1" };
            let group1 = ["God mode", "Ammo", "Ammo & Keys", "Change music", noclip];
            for name in group1 {
                if let Some(args) = self.try_cheat(name, key) {
                    self.cheat_effect(name, &args, cp);
                    break;
                }
            }
            // group 2: all six
            let beholds = ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"];
            for (i, name) in beholds.iter().enumerate() {
                if self.try_cheat(name, key).is_some() {
                    let pl = &mut self.players[cp];
                    if pl.powers[i] == 0 {
                        self.give_power(cp, i);
                    } else if i != PW_STRENGTH {
                        pl.powers[i] = 1;
                    } else {
                        pl.powers[i] = 0;
                    }
                    self.cheat_msg("STSTR_BEHOLDX");
                }
            }
            // group 3, first only
            for name in ["BEHOLD menu", "Chainsaw", "Player Position"] {
                if self.try_cheat(name, key).is_some() {
                    self.cheat_effect(name, &[], cp);
                    break;
                }
            }
        }
        if let Some(args) = self.try_cheat("Level Warp", key) {
            self.cheat_effect("Level Warp", &args, cp);
        }
    }

    fn cheat_effect(&mut self, name: &str, args: &[u8], cp: usize) {
        match name {
            "God mode" => {
                let pl = &mut self.players[cp];
                pl.cheats ^= CF_GODMODE;
                if pl.cheats & CF_GODMODE != 0 {
                    pl.health = 100;
                    if let Some(m) = pl.mo {
                        self.mobjs[m as usize].health = 100;
                    }
                    self.cheat_msg("STSTR_DQDON");
                } else {
                    self.cheat_msg("STSTR_DQDOFF");
                }
            }
            "Ammo" | "Ammo & Keys" => {
                let pl = &mut self.players[cp];
                pl.armorpoints = 200;
                pl.armortype = 2;
                for w in pl.weaponowned.iter_mut() {
                    *w = true;
                }
                for i in 0..NUMAMMO {
                    pl.ammo[i] = pl.maxammo[i];
                }
                if name == "Ammo & Keys" {
                    for c in pl.cards.iter_mut() {
                        *c = true;
                    }
                    self.cheat_msg("STSTR_KFAADDED");
                } else {
                    self.cheat_msg("STSTR_FAADDED");
                }
            }
            "No Clipping 1" | "No Clipping 2" => {
                let pl = &mut self.players[cp];
                pl.cheats ^= CF_NOCLIP;
                if pl.cheats & CF_NOCLIP != 0 {
                    self.cheat_msg("STSTR_NCON");
                } else {
                    self.cheat_msg("STSTR_NCOFF");
                }
            }
            "BEHOLD menu" => self.cheat_msg("STSTR_BEHOLD"),
            "Chainsaw" => {
                let pl = &mut self.players[cp];
                pl.weaponowned[7] = true;
                pl.powers[PW_INVULNERABILITY] = 1;
                self.cheat_msg("STSTR_CHOPPERS");
            }
            "Player Position" => {
                if let Some(m) = self.players[cp].mo {
                    let mo = &self.mobjs[m as usize];
                    let msg = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", mo.angle, mo.x as u32, mo.y as u32);
                    self.players[cp].message = Some(msg);
                }
            }
            "Change music" => {
                self.cheat_msg("STSTR_MUS");
                let a = args[0] as i32 - b'0' as i32;
                let b = args[1] as i32 - b'0' as i32;
                let names = &crate::data::MUSIC_NAMES;
                let idx = if self.gamemode == GameMode::Commercial || self.gamemode != GameMode::Retail {
                    let n = 10 * a + b;
                    if n > 35 {
                        None
                    } else {
                        Some(names.iter().position(|&s| s == "runnin").unwrap() as i32 + n - 1)
                    }
                } else {
                    let n = 9 * (a - 1) + (b - 1);
                    if n > 31 {
                        None
                    } else {
                        Some(names.iter().position(|&s| s == "e1m1").unwrap() as i32 + n)
                    }
                };
                match idx {
                    None => self.cheat_msg("STSTR_NOMUS"),
                    Some(i) => {
                        if i < 1 || i as usize >= names.len() {
                            crate::wad::fatal("Bad music number");
                        }
                        let n = names[i as usize];
                        if self.wad.check_num_for_name(&format!("D_{}", n)).is_none() {
                            crate::wad::fatal(&format!("W_GetNumForName: D_{} not found!", n.to_uppercase()));
                        }
                        self.start_music_name(n, true);
                    }
                }
            }
            "Level Warp" => {
                let a = args[0] as i32 - b'0' as i32;
                let b = args[1] as i32 - b'0' as i32;
                let (epsd, map) = if self.gamemode == GameMode::Commercial {
                    let m = a * 10 + b;
                    if !(1..=40).contains(&m) {
                        return;
                    }
                    (0, m)
                } else {
                    let maxep = if self.gamemode == GameMode::Retail { 4 } else { 3 };
                    if a < 1 || a > maxep || !(1..=9).contains(&b) {
                        return;
                    }
                    (a, b)
                };
                self.cheat_msg("STSTR_CLEV");
                let sk = self.gameskill;
                self.defered_init_new(sk, epsd, map);
            }
            _ => {}
        }
    }
}
