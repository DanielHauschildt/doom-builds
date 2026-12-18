//! Cheats (chapter 01 §9).
use super::input::Event;
use super::*;
use crate::tables::*;

#[derive(Default, Clone)]
pub struct CheatSeq {
    pub read: usize,
    pub params: Vec<u8>,
}

#[derive(Default, Clone)]
pub struct CheatState {
    pub seqs: std::collections::HashMap<&'static str, CheatSeq>,
}

impl Game {
    /// cht_CheckCheat
    fn check_cheat(&mut self, name: &'static str, nparams: usize, key: u8) -> bool {
        let seq = self.info.cheat(name).to_vec();
        let c = self.cheat.seqs.entry(name).or_default();
        if c.read < seq.len() {
            if key == seq[c.read] {
                c.read += 1;
            } else {
                c.read = 0;
            }
            c.params.clear();
        } else if c.params.len() < nparams {
            c.params.push(key);
        }
        if c.read >= seq.len() && c.params.len() >= nparams {
            c.read = 0;
            return true;
        }
        false
    }

    fn cheat_params(&self, name: &'static str) -> Vec<u8> {
        self.cheat.seqs.get(name).map(|c| c.params.clone()).unwrap_or_default()
    }

    fn cheat_msg(&mut self, key: &str) {
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.info.text(key).to_string());
    }

    pub fn cheat_responder(&mut self, ev: Event) {
        let Event::KeyDown(k) = ev else { return };
        if !(0..256).contains(&k) {
            return;
        }
        let key = (k as u8).to_ascii_lowercase();
        let cp = self.consoleplayer;
        if !self.netgame && self.gameskill != 4 {
            let noclip = if self.mode == Mode::Commercial { "No Clipping 2" } else { "No Clipping 1" };
            if self.check_cheat("God mode", 0, key) {
                self.players[cp].cheats ^= CF_GODMODE;
                if self.players[cp].cheats & CF_GODMODE != 0 {
                    if let Some(mo) = self.players[cp].mo {
                        self.mobjs[mo].health = 100;
                    }
                    self.players[cp].health = 100;
                    self.cheat_msg("STSTR_DQDON");
                } else {
                    self.cheat_msg("STSTR_DQDOFF");
                }
            } else if self.check_cheat("Ammo", 0, key) {
                let p = &mut self.players[cp];
                p.armorpoints = 200;
                p.armortype = 2;
                p.weaponowned = [true; 9];
                p.ammo = p.maxammo;
                self.cheat_msg("STSTR_FAADDED");
            } else if self.check_cheat("Ammo & Keys", 0, key) {
                let p = &mut self.players[cp];
                p.armorpoints = 200;
                p.armortype = 2;
                p.weaponowned = [true; 9];
                p.ammo = p.maxammo;
                p.cards = [true; 6];
                self.cheat_msg("STSTR_KFAADDED");
            } else if self.check_cheat("Change music", 2, key) {
                let buf = self.cheat_params("Change music");
                let a = buf[0] as i32 - '0' as i32;
                let b = buf[1] as i32 - '0' as i32;
                if self.mode == Mode::Commercial || self.version < Version::Ultimate {
                    let n = a * 10 + b;
                    if n > 35 {
                        self.cheat_msg("STSTR_NOMUS");
                    } else {
                        let base = MUSIC_NAMES.iter().position(|&m| m == "runnin").unwrap() as i32;
                        let idx = base + n - 1;
                        if idx < 1 || idx as usize >= MUSIC_NAMES.len() {
                            crate::fatal("Bad music number");
                        }
                        self.cheat_msg("STSTR_MUS");
                        self.s_start_music(MUSIC_NAMES[idx as usize], true);
                    }
                } else {
                    let n = 9 * (a - 1) + (b - 1);
                    if n > 31 {
                        self.cheat_msg("STSTR_NOMUS");
                    } else {
                        let base = MUSIC_NAMES.iter().position(|&m| m == "e1m1").unwrap() as i32;
                        let idx = base + n;
                        if idx < 1 || idx as usize >= MUSIC_NAMES.len() {
                            crate::fatal("Bad music number");
                        }
                        self.cheat_msg("STSTR_MUS");
                        self.s_start_music(MUSIC_NAMES[idx as usize], true);
                    }
                }
            } else if self.check_cheat(noclip, 0, key) {
                self.players[cp].cheats ^= CF_NOCLIP;
                if self.players[cp].cheats & CF_NOCLIP != 0 {
                    self.cheat_msg("STSTR_NCON");
                } else {
                    self.cheat_msg("STSTR_NCOFF");
                }
            }
            const BEHOLD: [&str; 6] = ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"];
            const POWER: [usize; 6] = [PW_INVULNERABILITY, PW_STRENGTH, PW_INVISIBILITY, PW_IRONFEET, PW_ALLMAP, PW_INFRARED];
            for i in 0..6 {
                if self.check_cheat(BEHOLD[i], 0, key) {
                    let pw = POWER[i];
                    if self.players[cp].powers[pw] == 0 {
                        self.give_power(cp, pw);
                    } else if pw != PW_STRENGTH {
                        self.players[cp].powers[pw] = 1;
                    } else {
                        self.players[cp].powers[pw] = 0;
                    }
                    self.cheat_msg("STSTR_BEHOLDX");
                }
            }
            if self.check_cheat("BEHOLD menu", 0, key) {
                self.cheat_msg("STSTR_BEHOLD");
            } else if self.check_cheat("Chainsaw", 0, key) {
                self.players[cp].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.cheat_msg("STSTR_CHOPPERS");
            } else if self.check_cheat("Player Position", 0, key) {
                if let Some(mo) = self.players[cp].mo {
                    let m = &self.mobjs[mo];
                    let msg = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32);
                    self.players[cp].message = Some(msg);
                }
            }
        }
        if !self.netgame && self.check_cheat("Level Warp", 2, key) {
            let buf = self.cheat_params("Level Warp");
            let (epsd, map) = if self.mode == Mode::Commercial {
                (0, (buf[0] as i32 - '0' as i32) * 10 + buf[1] as i32 - '0' as i32)
            } else {
                (buf[0] as i32 - '0' as i32, buf[1] as i32 - '0' as i32)
            };
            if self.mode != Mode::Commercial {
                let maxep = if self.version >= Version::Ultimate { 4 } else { 3 };
                if epsd < 1 || epsd > maxep || map < 1 || map > 9 {
                    return;
                }
            } else if map < 1 || map > 40 {
                return;
            }
            self.cheat_msg("STSTR_CLEV");
            let skill = self.gameskill;
            self.defered_init_new(skill, epsd, map);
        }
    }
}
