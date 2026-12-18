//! Status bar face (chapter 10 §1.4), messages (§2) and cheats (chapter 01 §9).
use super::input::*;
use super::types::*;
use super::*;
use crate::data::*;

#[derive(Clone, Default)]
pub struct StatusBar {
    /// face: (kind, number). The drawing turns it into a graphic name.
    pub face: Face,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32, // -1 = none
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub randomnumber: i32,
    pub firsttime_done: bool,
    /// palette chosen for the picture (§1.5)
    pub palette: i32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Face {
    #[default]
    Straight0,
    Straight(i32, i32),
    TurnA(i32),
    TurnB(i32),
    Ouch(i32),
    Grin(i32),
    Rage(i32),
    God,
    Dead,
}

#[derive(Clone, Default)]
pub struct Hud {
    pub message: Option<String>,
    pub message_on: bool,
    pub message_counter: i32,
    pub message_nottobefuckedwith: bool,
    pub message_dontfuckwithme: bool,
    pub last_message: String,
    pub screenshot_requested: bool,
    pub automap_hides_view: bool,
    pub border_dirty: i32,
    pub gamma_reset_palette: bool,
    pub maptitle: String,
    pub cheat_progress: Vec<usize>,
    pub cheat_args: Vec<Vec<u8>>,
    /// counts creations of the local player's body (for the status bar drawing)
    pub spawn_count: u32,
}

fn pain_level(health: i32) -> i32 {
    let h = health.min(100);
    (100 - h) * 5 / 101
}

impl Game {
    pub fn ui_player_spawned(&mut self) {
        let p = &self.players[self.consoleplayer];
        let owned = p.weaponowned;
        self.st.face = Face::Straight(0, 0);
        self.st.oldhealth = -1;
        self.st.oldweaponsowned = owned;
        if !self.st.firsttime_done {
            self.st.firsttime_done = true;
            self.st.lastattackdown = -1;
        }
        self.st.palette = 0;
        self.hu.message_on = false;
        self.hu.message = None;
        self.hu.message_dontfuckwithme = false;
        self.hu.message_nottobefuckedwith = false;
        self.players[self.consoleplayer].message = None;
        self.hu.maptitle = self.map_title();
        self.hu.spawn_count = self.hu.spawn_count.wrapping_add(1);
    }

    pub fn map_title(&self) -> String {
        let key = if self.commercial() {
            if self.gamemap > 32 {
                return String::new();
            }
            match self.mission {
                Mission::Plutonia => format!("title Plutonia MAP{:02}", self.gamemap),
                Mission::Tnt => format!("title TNT MAP{:02}", self.gamemap),
                _ => format!("title MAP{:02}", self.gamemap),
            }
        } else if self.gameepisode == 5 {
            "title episode 5".to_string()
        } else {
            format!("title E{}M{}", self.gameepisode, self.gamemap)
        };
        if self.defs.texts.contains_key(key.as_str()) {
            self.text(&key)
        } else {
            String::new()
        }
    }

    /// §1.4, once per tic of a level.
    pub fn st_ticker(&mut self) {
        self.st.randomnumber = self.m_random();
        let p = self.players[self.consoleplayer].clone();
        let st = &mut self.st;
        let pl = pain_level(p.health);
        if st.priority < 10 && p.health == 0 {
            st.priority = 9;
            st.face = Face::Dead;
            st.facecount = 1;
        }
        if st.priority < 9 && p.bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..9 {
                if st.oldweaponsowned[i] != p.weaponowned[i] {
                    doevilgrin = true;
                    st.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if doevilgrin {
                st.priority = 8;
                st.facecount = 70;
                st.face = Face::Grin(pl);
            }
        }
        if st.priority < 8 && p.damagecount != 0 && p.attacker != NOMOBJ && p.attacker != p.mo {
            st.priority = 7;
            if p.health - st.oldhealth > 20 {
                st.face = Face::Ouch(pl);
            } else {
                let m = &self.mobjs[p.mo as usize];
                let a = &self.mobjs[p.attacker as usize];
                let badguyangle = point_to_angle2(m.x, m.y, a.x, a.y);
                let (diffang, right) = if badguyangle > m.angle {
                    let d = badguyangle.wrapping_sub(m.angle);
                    (d, d > ANG180)
                } else {
                    let d = m.angle.wrapping_sub(badguyangle);
                    (d, d <= ANG180)
                };
                st.face = if diffang < ANG45 {
                    Face::Rage(pl)
                } else if right {
                    Face::TurnA(pl)
                } else {
                    Face::TurnB(pl)
                };
            }
            st.facecount = 35;
        }
        if st.priority < 7 && p.damagecount != 0 {
            if p.health - st.oldhealth > 20 {
                st.priority = 7;
                st.face = Face::Ouch(pl);
            } else {
                st.priority = 6;
                st.face = Face::Rage(pl);
            }
            st.facecount = 35;
        }
        if st.priority < 6 {
            if p.attackdown {
                if st.lastattackdown == -1 {
                    st.lastattackdown = 70;
                } else {
                    st.lastattackdown -= 1;
                    if st.lastattackdown == 0 {
                        st.priority = 5;
                        st.face = Face::Rage(pl);
                        st.facecount = 1;
                        st.lastattackdown = 1;
                    }
                }
            } else {
                st.lastattackdown = -1;
            }
        }
        if st.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            st.priority = 4;
            st.face = Face::God;
            st.facecount = 1;
        }
        if st.facecount == 0 {
            st.face = Face::Straight(pl, st.randomnumber % 3);
            st.facecount = 17;
            st.priority = 0;
        }
        st.facecount -= 1;
        st.oldhealth = p.health;
    }

    /// §1.5: the palette for this picture.
    pub fn st_palette(&self) -> i32 {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        if cnt != 0 {
            let mut pal = (cnt + 7) >> 3;
            if pal >= 8 {
                pal = 7;
            }
            pal + 1
        } else if p.bonuscount != 0 {
            let mut pal = (p.bonuscount + 7) >> 3;
            if pal >= 4 {
                pal = 3;
            }
            pal + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        }
    }

    /// §2.2
    pub fn hu_ticker(&mut self) {
        if self.hu.message_counter != 0 {
            self.hu.message_counter -= 1;
            if self.hu.message_counter == 0 {
                self.hu.message_on = false;
                self.hu.message_nottobefuckedwith = false;
            }
        }
        let cp = self.consoleplayer;
        if self.show_messages || self.hu.message_dontfuckwithme {
            if let Some(m) = self.players[cp].message.clone() {
                if !self.hu.message_nottobefuckedwith || self.hu.message_dontfuckwithme {
                    let m: String = m.chars().take(80).collect();
                    self.hu.last_message = m.clone();
                    self.hu.message = Some(m);
                    self.players[cp].message = None;
                    self.hu.message_on = true;
                    self.hu.message_counter = 140;
                    self.hu.message_nottobefuckedwith = self.hu.message_dontfuckwithme;
                    self.hu.message_dontfuckwithme = false;
                }
            }
        }
    }

    /// A message with priority (messages on/off).
    pub fn priority_message(&mut self, key: &str) {
        let t = self.text(key);
        self.players[self.consoleplayer].message = Some(t);
        self.hu.message_dontfuckwithme = true;
    }

    pub fn hu_responder(&mut self, ev: Event) -> bool {
        if let Event::KeyDown(KEY_ENTER) = ev {
            self.hu.message_on = true;
            self.hu.message_counter = 140;
            if self.hu.message.is_none() {
                self.hu.message = Some(self.hu.last_message.clone());
            }
            return true;
        }
        false
    }

    // ---------- cheats ----------

    /// Feeds one key to cheat number `i`. Returns true when it is complete.
    fn cheat_check(&mut self, i: usize, key: u8) -> bool {
        if self.hu.cheat_progress.len() != self.defs.cheats.len() {
            self.hu.cheat_progress = vec![0; self.defs.cheats.len()];
            self.hu.cheat_args = vec![Vec::new(); self.defs.cheats.len()];
        }
        let seq = &self.defs.cheats[i];
        let nargs = if i == 0 || i == 14 { 2 } else { 0 };
        let pos = self.hu.cheat_progress[i];
        if pos >= seq.len() {
            // reading arguments
            self.hu.cheat_args[i].push(key);
            self.hu.cheat_progress[i] += 1;
        } else if seq[pos] == key.to_ascii_lowercase() {
            self.hu.cheat_progress[i] += 1;
            if pos == 0 {
                self.hu.cheat_args[i].clear();
            }
        } else {
            self.hu.cheat_progress[i] = 0;
            self.hu.cheat_args[i].clear();
            return false;
        }
        if self.hu.cheat_progress[i] == seq.len() + nargs {
            self.hu.cheat_progress[i] = 0;
            return true;
        }
        false
    }

    fn cheat_msg(&mut self, key: &str) {
        let t = self.text(key);
        self.players[self.consoleplayer].message = Some(t);
    }

    pub fn st_responder(&mut self, ev: Event) -> bool {
        let Event::KeyDown(k) = ev else { return false };
        if !(0..256).contains(&k) {
            return false;
        }
        self.cheat_key(k as u8);
        false
    }

    pub fn cheat_key(&mut self, key: u8) {
        if self.netgame {
            return;
        }
        let cp = self.consoleplayer;
        if self.gameskill != 4 {
            // group 1, first only
            let noclip = if self.commercial() { 6 } else { 5 };
            if self.cheat_check(2, key) {
                self.mark_cheat();
                let p = &mut self.players[cp];
                p.cheats ^= CF_GODMODE;
                if p.cheats & CF_GODMODE != 0 {
                    p.health = 100;
                    let mo = p.mo;
                    if mo != NOMOBJ {
                        self.mobjs[mo as usize].health = 100;
                    }
                    self.cheat_msg("cheat god mode on");
                } else {
                    self.cheat_msg("cheat god mode off");
                }
            } else if self.cheat_check(4, key) {
                self.mark_cheat();
                self.give_all(false);
                self.cheat_msg("cheat weapons");
            } else if self.cheat_check(3, key) {
                self.mark_cheat();
                self.give_all(true);
                self.cheat_msg("cheat weapons and keys");
            } else if self.cheat_check(0, key) {
                let args = self.hu.cheat_args[0].clone();
                self.cheat_music(args[0], args[1]);
            } else if self.cheat_check(noclip, key) {
                self.mark_cheat();
                let p = &mut self.players[cp];
                p.cheats ^= CF_NOCLIP;
                if p.cheats & CF_NOCLIP != 0 {
                    self.cheat_msg("cheat no clipping on");
                } else {
                    self.cheat_msg("cheat no clipping off");
                }
            }
            // group 2, all six
            for i in 0..6 {
                if self.cheat_check(7 + i, key) {
                    self.mark_cheat();
                    let pw = i;
                    if self.players[cp].powers[pw] == 0 {
                        self.give_power(cp, pw);
                    } else if pw != PW_STRENGTH {
                        self.players[cp].powers[pw] = 1;
                    } else {
                        self.players[cp].powers[pw] = 0;
                    }
                    self.cheat_msg("cheat power-up toggled");
                }
            }
            // group 3, first only
            if self.cheat_check(13, key) {
                self.mark_cheat();
                self.cheat_msg("cheat power-up list");
            } else if self.cheat_check(1, key) {
                self.mark_cheat();
                self.players[cp].weaponowned[WP_CHAINSAW] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.cheat_msg("cheat chainsaw");
            } else if self.cheat_check(15, key) {
                self.mark_cheat();
                let mo = self.players[cp].mo;
                if mo != NOMOBJ {
                    let m = &self.mobjs[mo as usize];
                    let t = self
                        .text("cheat position")
                        .replacen("%x", &format!("{:x}", m.angle), 1)
                        .replacen("%x", &format!("{:x}", m.x), 1)
                        .replacen("%x", &format!("{:x}", m.y), 1);
                    self.players[cp].message = Some(t);
                }
            }
        }
        if self.cheat_check(14, key) {
            let args = self.hu.cheat_args[14].clone();
            let a = args[0] as i32 - b'0' as i32;
            let b = args[1] as i32 - b'0' as i32;
            let (epsd, map) = if self.commercial() { (1, a * 10 + b) } else { (a, b) };
            let ok = if self.commercial() {
                (1..=40).contains(&map)
            } else {
                let maxep = if self.version >= 8 { 4 } else { 3 };
                (1..=maxep).contains(&epsd) && (1..=9).contains(&map)
            };
            if ok {
                self.cheat_msg("cheat changing level");
                self.mark_cheat();
                let seed = self.run.seed;
                let skill = self.gameskill;
                self.defer_init_new(skill, epsd, map, seed, true);
            }
        }
    }

    fn give_all(&mut self, keys: bool) {
        let p = &mut self.players[self.consoleplayer];
        p.armorpoints = 200;
        p.armortype = 2;
        p.weaponowned = [true; 9];
        for i in 0..4 {
            p.ammo[i] = p.maxammo[i];
        }
        if keys {
            p.cards = [true; 6];
        }
    }

    fn cheat_music(&mut self, a: u8, b: u8) {
        let a = a as i32 - b'0' as i32;
        let b = b as i32 - b'0' as i32;
        let idx = if self.commercial() || self.version < 8 {
            let n = a * 10 + b;
            if n > 35 && !(self.version < 5 && self.commercial()) {
                self.cheat_msg("cheat no such music");
                return;
            }
            MUSIC.iter().position(|m| *m == "runnin").unwrap() as i32 + n - 1
        } else {
            let n = 9 * (a - 1) + (b - 1);
            if n > 31 {
                self.cheat_msg("cheat no such music");
                return;
            }
            1 + n
        };
        self.mark_cheat();
        self.cheat_msg("cheat music");
        if idx < 1 || idx as usize >= MUSIC.len() {
            crate::fatal("Bad music number");
        }
        let name = MUSIC[idx as usize];
        self.s_change_music_name(name, true);
    }
}
