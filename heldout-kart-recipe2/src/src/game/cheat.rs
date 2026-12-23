//! Chapter 01 §9: cheats.
#![allow(dead_code)]
use super::defs::*;
use super::*;

#[derive(Default)]
pub struct CheatState {
    /// progress for each cheat of Info::cheats, and the extra keys typed for idmus / idclev
    pub progress: Vec<usize>,
    pub extra: Vec<Vec<u8>>,
}

impl CheatState {
    pub fn on_level_start(&mut self) {}
}

const IDMUS: usize = 0;
const IDCHOPPERS: usize = 1;
const IDDQD: usize = 2;
const IDKFA: usize = 3;
const IDFA: usize = 4;
const IDSPISPOPD: usize = 5;
const IDCLIP: usize = 6;
const IDBEHOLD_V: usize = 7;
const IDBEHOLD: usize = 13;
const IDCLEV: usize = 14;
const IDMYPOS: usize = 15;

impl Game {
    /// Feed one key (already lower case) to one cheat. Returns true if it completed.
    fn cheat_step(&mut self, i: usize, key: u8) -> Option<Vec<u8>> {
        let n = self.info.cheats.len();
        if self.cheats.progress.len() != n {
            self.cheats.progress = vec![0; n];
            self.cheats.extra = vec![Vec::new(); n];
        }
        let seq = self.info.cheats[i].clone();
        let takes_two = i == IDMUS || i == IDCLEV;
        let p = self.cheats.progress[i];
        if p < seq.len() {
            if seq[p] == key {
                self.cheats.progress[i] += 1;
                if self.cheats.progress[i] == seq.len() && !takes_two {
                    self.cheats.progress[i] = 0;
                    return Some(vec![]);
                }
            } else {
                self.cheats.progress[i] = 0;
            }
            None
        } else {
            self.cheats.extra[i].push(key);
            if self.cheats.extra[i].len() == 2 {
                let e = std::mem::take(&mut self.cheats.extra[i]);
                self.cheats.progress[i] = 0;
                return Some(e);
            }
            None
        }
    }

    /// A key going down in a level that chat didn't take.
    pub fn cheat_key(&mut self, key: u8) {
        if self.netgame || self.gamestate != GameState::Level {
            return;
        }
        let key = key.to_ascii_lowercase();
        let nightmare = self.gameskill == 4;
        let cp = self.consoleplayer;
        let noclip = if self.doom2 { IDCLIP } else { IDSPISPOPD };
        // group 1: first only
        if !nightmare {
            for &i in &[IDDQD, IDFA, IDKFA, IDMUS, noclip] {
                if let Some(extra) = self.cheat_step(i, key) {
                    self.cheat_effect(i, &extra);
                    break;
                }
            }
            for k in 0..6 {
                if let Some(extra) = self.cheat_step(IDBEHOLD_V + k, key) {
                    self.cheat_effect(IDBEHOLD_V + k, &extra);
                }
            }
            for &i in &[IDBEHOLD, IDCHOPPERS, IDMYPOS] {
                if let Some(extra) = self.cheat_step(i, key) {
                    self.cheat_effect(i, &extra);
                    break;
                }
            }
        }
        if let Some(extra) = self.cheat_step(IDCLEV, key) {
            self.cheat_effect(IDCLEV, &extra);
        }
        let _ = cp;
    }

    fn cheat_effect(&mut self, i: usize, extra: &[u8]) {
        let cp = self.consoleplayer;
        let msg = |g: &mut Game, key: &str| {
            let t = g.info.text(key);
            g.message(cp, &t);
        };
        match i {
            IDDQD => {
                self.players[cp].cheats ^= CF_GODMODE;
                if self.players[cp].cheats & CF_GODMODE != 0 {
                    self.players[cp].health = 100;
                    let mo = self.players[cp].mo;
                    if mo != NONE {
                        self.mo_mut(mo).health = 100;
                    }
                    msg(self, "cheat god mode on");
                } else {
                    msg(self, "cheat god mode off");
                }
            }
            IDFA | IDKFA => {
                let pl = &mut self.players[cp];
                pl.armorpoints = 200;
                pl.armortype = 2;
                pl.weaponowned = [true; 9];
                pl.ammo = pl.maxammo;
                if i == IDKFA {
                    pl.cards = [true; 6];
                    msg(self, "cheat weapons and keys");
                } else {
                    msg(self, "cheat weapons");
                }
            }
            IDSPISPOPD | IDCLIP => {
                self.players[cp].cheats ^= CF_NOCLIP;
                if self.players[cp].cheats & CF_NOCLIP != 0 {
                    msg(self, "cheat no clipping on");
                } else {
                    msg(self, "cheat no clipping off");
                }
            }
            IDMUS => {
                let a = extra[0] as i32 - b'0' as i32;
                let b = extra[1] as i32 - b'0' as i32;
                let ultimate1 = !self.doom2 && self.version >= GameVersion::Ultimate;
                let idx = if ultimate1 {
                    let n = 9 * (a - 1) + (b - 1);
                    if n > 31 { None } else { Some(1 + n) }
                } else {
                    let n = 10 * a + b;
                    if n > 35 { None } else { Some(33 + n - 1) }
                };
                match idx {
                    Some(k) if k >= 1 && (k as usize) < crate::data::MUSIC.len() => {
                        msg(self, "cheat music");
                        let name = crate::data::MUSIC[k as usize].to_string();
                        self.sound.current_music = None;
                        self.change_music(&name, true);
                    }
                    Some(_) => crate::fatal("Bad music number"),
                    None => msg(self, "cheat no such music"),
                }
            }
            IDCHOPPERS => {
                self.players[cp].weaponowned[7] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                msg(self, "cheat chainsaw");
            }
            IDMYPOS => {
                let mo = self.players[cp].mo;
                if mo != NONE {
                    let m = self.mo(mo);
                    let t = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32);
                    self.message(cp, &t);
                }
            }
            IDBEHOLD => msg(self, "cheat power-up list"),
            IDCLEV => {
                let a = extra[0] as i32 - b'0' as i32;
                let b = extra[1] as i32 - b'0' as i32;
                let (ep, map) = if self.doom2 {
                    (1, a * 10 + b)
                } else {
                    (a, b)
                };
                if self.doom2 {
                    if !(1..=40).contains(&map) {
                        return;
                    }
                } else {
                    let maxep = if self.version >= GameVersion::Ultimate { 4 } else { 3 };
                    if ep < 1 || ep > maxep || !(1..=9).contains(&map) {
                        return;
                    }
                }
                msg(self, "cheat changing level");
                let s = self.gameskill;
                self.defer_new_game(s, ep, map);
            }
            k if (IDBEHOLD_V..IDBEHOLD_V + 6).contains(&k) => {
                let pw = k - IDBEHOLD_V;
                let pl = &mut self.players[cp];
                if pl.powers[pw] == 0 {
                    pl.powers[pw] = match pw {
                        PW_INVULNERABILITY => 30 * 35,
                        PW_STRENGTH => 1,
                        PW_INVISIBILITY => 60 * 35,
                        PW_IRONFEET => 60 * 35,
                        PW_ALLMAP => 1,
                        _ => 120 * 35,
                    };
                } else if pw == PW_STRENGTH {
                    pl.powers[pw] = 0;
                } else {
                    pl.powers[pw] = 1;
                }
                msg(self, "cheat power-up toggled");
            }
            _ => {}
        }
    }
}
