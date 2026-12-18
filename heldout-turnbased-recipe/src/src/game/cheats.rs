//! Cheats (chapter 01 §9).

use super::data::MUSIC_NAMES;
use super::*;

#[derive(Clone, Debug, Default)]
pub struct CheatSeq {
    pub progress: usize,
    pub params: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct CheatState {
    pub seqs: std::collections::HashMap<&'static str, CheatSeq>,
}

impl Game {
    fn cheat_code(&self, name: &'static str) -> Vec<u8> {
        self.info.cheats.get(name).cloned().unwrap_or_else(|| name.as_bytes().to_vec())
    }

    /// Feeds one key to a cheat. Returns Some(params) when it completes.
    fn cheat_check(&mut self, name: &'static str, key: u8, nparams: usize) -> Option<Vec<u8>> {
        let code = self.cheat_code(name);
        let st = self.cheats.seqs.entry(name).or_default();
        if st.progress < code.len() {
            if key == code[st.progress] {
                st.progress += 1;
            } else {
                st.progress = 0;
                st.params.clear();
            }
            if st.progress == code.len() && nparams == 0 {
                st.progress = 0;
                return Some(Vec::new());
            }
            return None;
        }
        st.params.push(key);
        if st.params.len() >= nparams {
            let p = std::mem::take(&mut st.params);
            st.progress = 0;
            return Some(p);
        }
        None
    }

    fn cheat_msg(&mut self, key: &str) {
        let t = self.text(key);
        let c = self.consoleplayer;
        self.player_message(c, &t);
    }

    /// A key going down during a level (lower case).
    pub fn cheat_responder(&mut self, key: u8) {
        if self.gamestate != GameState::Level || self.netgame {
            return;
        }
        let key = key.to_ascii_lowercase();
        let c = self.consoleplayer;
        if self.gameskill != SK_NIGHTMARE {
            let noclip = if self.gamemission == GameMission::Doom || self.gamemission == GameMission::Chex { "idspispopd" } else { "idclip" };
            if self.cheat_check("iddqd", key, 0).is_some() {
                self.players[c].cheats ^= CF_GODMODE;
                if self.players[c].cheats & CF_GODMODE != 0 {
                    if let Some(m) = self.players[c].mo {
                        self.mobjs[m].health = 100;
                    }
                    self.players[c].health = 100;
                    self.cheat_msg("cheat god mode on");
                } else {
                    self.cheat_msg("cheat god mode off");
                }
            } else if self.cheat_check("idfa", key, 0).is_some() {
                self.give_all(c, false);
                self.cheat_msg("cheat weapons");
            } else if self.cheat_check("idkfa", key, 0).is_some() {
                self.give_all(c, true);
                self.cheat_msg("cheat weapons and keys");
            } else if let Some(p) = self.cheat_check("idmus", key, 2) {
                self.cheat_music(&p);
            } else if self.cheat_check(noclip, key, 0).is_some() {
                self.players[c].cheats ^= CF_NOCLIP;
                if self.players[c].cheats & CF_NOCLIP != 0 {
                    self.cheat_msg("cheat no clipping on");
                } else {
                    self.cheat_msg("cheat no clipping off");
                }
            }
            let beholds = ["idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl"];
            for (i, name) in beholds.iter().enumerate() {
                if self.cheat_check(name, key, 0).is_some() {
                    if self.players[c].powers[i] == 0 {
                        self.give_power(c, i);
                    } else if i != PW_STRENGTH {
                        self.players[c].powers[i] = 1;
                    } else {
                        self.players[c].powers[i] = 0;
                    }
                    self.cheat_msg("cheat power-up toggled");
                }
            }
            if self.cheat_check("idbehold", key, 0).is_some() {
                self.cheat_msg("cheat power-up list");
            } else if self.cheat_check("idchoppers", key, 0).is_some() {
                self.players[c].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[c].powers[PW_INVULNERABILITY] = 1;
                self.cheat_msg("cheat chainsaw");
            } else if self.cheat_check("idmypos", key, 0).is_some() {
                if let Some(m) = self.players[c].mo {
                    let mo = &self.mobjs[m];
                    let msg = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", mo.angle, mo.x as u32, mo.y as u32);
                    self.player_message(c, &msg);
                }
            }
        }
        if let Some(p) = self.cheat_check("idclev", key, 2) {
            self.cheat_level(&p);
        }
    }

    fn give_all(&mut self, c: usize, keys: bool) {
        let p = &mut self.players[c];
        p.armorpoints = 200;
        p.armortype = 2;
        for i in 0..NUMWEAPONS {
            p.weaponowned[i] = true;
        }
        for i in 0..NUMAMMO {
            p.ammo[i] = p.maxammo[i];
        }
        if keys {
            for i in 0..NUMCARDS {
                p.cards[i] = true;
            }
        }
    }

    fn cheat_music(&mut self, p: &[u8]) {
        let a = p[0] as i32 - b'0' as i32;
        let b = p[1] as i32 - b'0' as i32;
        let c = self.consoleplayer;
        self.cheat_msg("cheat music");
        if self.gamemode == GameMode::Commercial || self.gameversion < GameVersion::Ultimate {
            let n = a * 10 + b;
            if n > 35 && self.gameversion >= GameVersion::V1_8 {
                self.cheat_msg("cheat no such music");
                return;
            }
            let base = MUSIC_NAMES.iter().position(|n| *n == "runnin").unwrap() as i32;
            let m = base + n - 1;
            if m < 1 || m > 67 {
                fatal(&format!("Bad music number {}", m));
            }
            self.change_music(m, true);
        } else {
            let n = (a - 1) * 9 + (b - 1);
            if n > 31 {
                self.cheat_msg("cheat no such music");
                return;
            }
            let base = MUSIC_NAMES.iter().position(|n| *n == "e1m1").unwrap() as i32;
            let m = base + n;
            if m < 1 || m > 67 {
                fatal(&format!("Bad music number {}", m));
            }
            self.change_music(m, true);
        }
        let _ = c;
    }

    fn cheat_level(&mut self, p: &[u8]) {
        let (mut epsd, mut map);
        if self.gamemode == GameMode::Commercial {
            epsd = 1;
            map = (p[0] as i32 - b'0' as i32) * 10 + p[1] as i32 - b'0' as i32;
        } else {
            epsd = p[0] as i32 - b'0' as i32;
            map = p[1] as i32 - b'0' as i32;
        }
        if self.gamemission == GameMission::Chex {
            if epsd > 1 {
                epsd = 1;
            }
            if map > 5 {
                map = 5;
            }
        }
        if epsd < 1 || map < 1 {
            return;
        }
        let ok = match self.gamemode {
            GameMode::Retail => epsd <= 4 && map <= 9,
            GameMode::Registered => epsd <= 3 && map <= 9,
            GameMode::Shareware => epsd <= 1 && map <= 9,
            GameMode::Commercial => epsd <= 1 && map <= 40,
        };
        if !ok {
            return;
        }
        self.cheat_msg("cheat changing level");
        let sk = self.gameskill;
        self.defered_init_new(sk, epsd, map);
    }
}
