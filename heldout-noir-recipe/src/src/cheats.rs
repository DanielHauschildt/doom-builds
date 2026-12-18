// Cheats (chapter 01 §9).
use crate::defs::*;
use crate::game::Game;
use crate::tables::MUSIC;

#[derive(Clone, Default, Debug)]
pub struct CheatState {
    pub chars_read: usize,
    pub param_read: usize,
    pub params: [u8; 2],
}

const PARAM_CHEATS: [&str; 2] = ["idmus", "idclev"];

impl Game {
    /// compares a key with one cheat; true when it happens
    fn check_cheat(&mut self, name: &'static str, key: i32) -> bool {
        let code = self.cheat_codes.get(name).cloned().unwrap_or_else(|| name.as_bytes().to_vec());
        let nparams = if PARAM_CHEATS.contains(&name) { 2 } else { 0 };
        if nparams > 0 && code.len() < name.len() {
            return false;
        }
        let st = self.cheat_state.entry(name).or_default();
        let key = key as u8;
        if st.chars_read < code.len() {
            if key == code[st.chars_read] {
                st.chars_read += 1;
            } else {
                st.chars_read = 0;
            }
            st.param_read = 0;
        } else if st.param_read < nparams {
            st.params[st.param_read] = key;
            st.param_read += 1;
        }
        if st.chars_read >= code.len() && st.param_read >= nparams {
            st.chars_read = 0;
            st.param_read = 0;
            return true;
        }
        false
    }

    fn cheat_params(&self, name: &'static str) -> [u8; 2] {
        self.cheat_state.get(name).map(|s| s.params).unwrap_or([0, 0])
    }

    pub fn cheat_responder(&mut self, key: i32) {
        if !(0..256).contains(&key) {
            return;
        }
        let pn = self.consoleplayer;
        if !self.netgame && self.gameskill != 4 {
            if self.check_cheat("iddqd", key) {
                self.players[pn].cheats ^= CF_GODMODE;
                if self.players[pn].cheats & CF_GODMODE != 0 {
                    if let Some(m) = self.players[pn].mo {
                        self.mobjs[m as usize].health = 100;
                    }
                    self.players[pn].health = self.deh_god_health;
                    self.players[pn].message = Some(self.text("cheat god mode on"));
                } else {
                    self.players[pn].message = Some(self.text("cheat god mode off"));
                }
            } else if self.check_cheat("idfa", key) {
                self.give_all(pn, false);
                self.players[pn].message = Some(self.text("cheat weapons"));
            } else if self.check_cheat("idkfa", key) {
                self.give_all(pn, true);
                self.players[pn].message = Some(self.text("cheat weapons and keys"));
            } else if self.check_cheat("idmus", key) {
                let p = self.cheat_params("idmus");
                self.cheat_music(p);
            } else if {
                let name = if self.mission == GameMission::Doom || self.mission == GameMission::Chex { "idspispopd" } else { "idclip" };
                self.check_cheat(name, key)
            } {
                self.players[pn].cheats ^= CF_NOCLIP;
                if self.players[pn].cheats & CF_NOCLIP != 0 {
                    self.players[pn].message = Some(self.text("cheat no clipping on"));
                } else {
                    self.players[pn].message = Some(self.text("cheat no clipping off"));
                }
            }
            const POW: [&str; 6] = ["idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl"];
            for (i, name) in POW.iter().enumerate() {
                if self.check_cheat(name, key) {
                    if self.players[pn].powers[i] == 0 {
                        self.give_power(pn, i);
                    } else if i != PW_STRENGTH {
                        self.players[pn].powers[i] = 1;
                    } else {
                        self.players[pn].powers[i] = 0;
                    }
                    self.players[pn].message = Some(self.text("cheat power-up toggled"));
                }
            }
            if self.check_cheat("idbehold", key) {
                self.players[pn].message = Some(self.text("cheat power-up list"));
            } else if self.check_cheat("idchoppers", key) {
                self.players[pn].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[pn].powers[PW_INVULNERABILITY] = 1;
                self.players[pn].message = Some(self.text("cheat chainsaw"));
            } else if self.check_cheat("idmypos", key) {
                if let Some(m) = self.players[pn].mo {
                    let m = &self.mobjs[m as usize];
                    let msg = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32);
                    self.players[pn].message = Some(msg);
                }
            }
        }
        if !self.netgame && self.check_cheat("idclev", key) {
            let p = self.cheat_params("idclev");
            let a = p[0] as i32 - b'0' as i32;
            let b = p[1] as i32 - b'0' as i32;
            let (epsd, map);
            if self.is_commercial() {
                epsd = 0;
                map = a * 10 + b;
                if !(1..=40).contains(&map) {
                    return;
                }
            } else {
                epsd = a;
                map = b;
                let maxep = if self.version >= GameVersion::Ultimate { 4 } else { 3 };
                if !(1..=maxep).contains(&epsd) || !(1..=9).contains(&map) {
                    return;
                }
            }
            self.players[pn].message = Some(self.text("cheat changing level"));
            let skill = self.gameskill;
            self.defered_init_new(skill, epsd, map);
        }
    }

    fn give_all(&mut self, pn: usize, keys: bool) {
        let p = &mut self.players[pn];
        p.armorpoints = self.deh_idfa_armor;
        p.armortype = self.deh_idfa_armor_class;
        for w in 0..NUMWEAPONS {
            p.weaponowned[w] = true;
        }
        for a in 0..4 {
            p.ammo[a] = p.maxammo[a];
        }
        if keys {
            p.cards = [true; 6];
        }
    }

    fn cheat_music(&mut self, p: [u8; 2]) {
        let pn = self.consoleplayer;
        self.players[pn].message = Some(self.text("cheat music"));
        let a = p[0] as i32 - b'0' as i32;
        let b = p[1] as i32 - b'0' as i32;
        let idx_of = |name: &str| MUSIC.iter().position(|m| *m == name).unwrap() as i32;
        let musnum;
        if self.is_commercial() || self.version < GameVersion::Ultimate {
            let n = a * 10 + b;
            if n > 35 && self.version >= GameVersion::V1_8 {
                self.players[pn].message = Some(self.text("cheat no such music"));
                return;
            }
            musnum = idx_of("runnin") + n - 1;
        } else {
            let n = 9 * (a - 1) + (b - 1);
            if n > 31 {
                self.players[pn].message = Some(self.text("cheat no such music"));
                return;
            }
            musnum = idx_of("e1m1") + n;
        }
        if musnum < 1 || musnum as usize >= MUSIC.len() {
            crate::fatal(&format!("Bad music number {}", musnum));
        }
        self.s_change_music(musnum as usize, true);
    }
}
