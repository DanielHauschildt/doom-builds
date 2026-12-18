// Status bar / message tickers (chapter 10 §1.4, §2). Logic that makes display draws lives here;
// drawing is in ui.rs.
use crate::fixed::*;
use crate::game::*;

pub const ST_NUMPAINFACES: i32 = 5;
pub const ST_FACESTRIDE: i32 = 8;
pub const ST_TURNOFFSET: i32 = 3;
pub const ST_OUCHOFFSET: i32 = 5;
pub const ST_EVILGRINOFFSET: i32 = 6;
pub const ST_RAMPAGEOFFSET: i32 = 7;
pub const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
pub const ST_DEADFACE: i32 = ST_GODFACE + 1;

pub struct StState {
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32, // -1 = none
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub randomnumber: i32,
    pub keyboxes: [i32; 3],
    pub frags: i32,
    pub lastcalc: i32,
    pub calc_oldhealth: i32,
}

impl StState {
    pub fn new() -> StState {
        StState {
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; 9],
            randomnumber: 0,
            keyboxes: [-1; 3],
            frags: 0,
            lastcalc: 0,
            calc_oldhealth: -1,
        }
    }
}

pub struct HuState {
    pub message: String,
    pub message_on: bool,
    pub message_counter: i32,
    pub nottobefuckedwith: bool,
    pub dontfuckwithme: bool,
    pub show_messages: bool,
    pub title: String,
    pub chat_on: bool,
    pub chat_line: String,
}

impl HuState {
    pub fn new() -> HuState {
        HuState {
            message: String::new(),
            message_on: false,
            message_counter: 0,
            nottobefuckedwith: false,
            dontfuckwithme: false,
            show_messages: true,
            title: String::new(),
            chat_on: false,
            chat_line: String::new(),
        }
    }
}

impl Game {
    /// ST_Start + HU_Start: the local player's body was created.
    pub fn st_start(&mut self) {
        let p = &self.players[self.consoleplayer];
        self.st.faceindex = 0;
        self.st.oldhealth = -1;
        self.st.oldweaponsowned = p.weaponowned;
        self.st.keyboxes = [-1; 3];
        // messages
        self.hu.message_on = false;
        self.hu.message.clear();
        self.hu.nottobefuckedwith = false;
        self.hu.dontfuckwithme = false;
        self.hu.chat_on = false;
        self.hu.chat_line.clear();
        self.hu.title = self.map_title();
    }

    pub fn map_title(&self) -> String {
        if self.is_commercial() {
            if self.gamemap >= 33 {
                return String::new();
            }
            let key = match self.mission {
                Mission::Plutonia => format!("title Plutonia MAP{:02}", self.gamemap),
                Mission::Tnt => format!("title TNT MAP{:02}", self.gamemap),
                _ => format!("title MAP{:02}", self.gamemap),
            };
            self.text(&key)
        } else if self.gameepisode == 5 {
            self.text("title episode 5")
        } else {
            self.text(&format!("title E{}M{}", self.gameepisode, self.gamemap))
        }
    }

    fn st_calc_pain_offset(&mut self) -> i32 {
        let health = self.players[self.consoleplayer].health.min(100);
        if health != self.st.calc_oldhealth {
            self.st.lastcalc = ST_FACESTRIDE * (((100 - health) * ST_NUMPAINFACES) / 101);
            self.st.calc_oldhealth = health;
        }
        self.st.lastcalc
    }

    fn st_update_face(&mut self) {
        let cp = self.consoleplayer;
        if self.st.priority < 10 && self.players[cp].health == 0 {
            self.st.priority = 9;
            self.st.faceindex = ST_DEADFACE;
            self.st.facecount = 1;
        }
        if self.st.priority < 9 && self.players[cp].bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..9 {
                if self.st.oldweaponsowned[i] != self.players[cp].weaponowned[i] {
                    doevilgrin = true;
                    self.st.oldweaponsowned[i] = self.players[cp].weaponowned[i];
                }
            }
            if doevilgrin {
                self.st.priority = 8;
                self.st.facecount = 70;
                self.st.faceindex = self.st_calc_pain_offset() + ST_EVILGRINOFFSET;
            }
        }
        if self.st.priority < 8 && self.players[cp].damagecount != 0 {
            if let (Some(att), Some(mo)) = (self.players[cp].attacker, self.players[cp].mo) {
                if att != mo {
                    self.st.priority = 7;
                    if self.players[cp].health - self.st.oldhealth > 20 {
                        self.st.facecount = 35;
                        self.st.faceindex = self.st_calc_pain_offset() + ST_OUCHOFFSET;
                    } else {
                        let m = &self.mobjs[mo];
                        let a = &self.mobjs[att];
                        let badguyangle = point_to_angle2(m.x, m.y, a.x, a.y);
                        let (diffang, i) = if badguyangle > m.angle {
                            let d = badguyangle.wrapping_sub(m.angle);
                            (d, d > ANG180)
                        } else {
                            let d = m.angle.wrapping_sub(badguyangle);
                            (d, d <= ANG180)
                        };
                        self.st.facecount = 35;
                        self.st.faceindex = self.st_calc_pain_offset();
                        if diffang < ANG45 {
                            self.st.faceindex += ST_RAMPAGEOFFSET;
                        } else if i {
                            self.st.faceindex += ST_TURNOFFSET;
                        } else {
                            self.st.faceindex += ST_TURNOFFSET + 1;
                        }
                    }
                }
            }
        }
        if self.st.priority < 7 && self.players[cp].damagecount != 0 {
            if self.players[cp].health - self.st.oldhealth > 20 {
                self.st.priority = 7;
                self.st.facecount = 35;
                self.st.faceindex = self.st_calc_pain_offset() + ST_OUCHOFFSET;
            } else {
                self.st.priority = 6;
                self.st.facecount = 35;
                self.st.faceindex = self.st_calc_pain_offset() + ST_RAMPAGEOFFSET;
            }
        }
        if self.st.priority < 6 {
            if self.players[cp].attackdown {
                if self.st.lastattackdown == -1 {
                    self.st.lastattackdown = 70;
                } else {
                    self.st.lastattackdown -= 1;
                    if self.st.lastattackdown == 0 {
                        self.st.priority = 5;
                        self.st.faceindex = self.st_calc_pain_offset() + ST_RAMPAGEOFFSET;
                        self.st.facecount = 1;
                        self.st.lastattackdown = 1;
                    }
                }
            } else {
                self.st.lastattackdown = -1;
            }
        }
        if self.st.priority < 5 && (self.players[cp].cheats & CF_GODMODE != 0 || self.players[cp].powers[PW_INVULNERABILITY] != 0) {
            self.st.priority = 4;
            self.st.faceindex = ST_GODFACE;
            self.st.facecount = 1;
        }
        if self.st.facecount == 0 {
            self.st.faceindex = self.st_calc_pain_offset() + (self.st.randomnumber % 3);
            self.st.facecount = 17;
            self.st.priority = 0;
        }
        self.st.facecount -= 1;
    }

    /// Status bar, automap and message tickers, once per level tic.
    pub fn hud_ticker(&mut self) {
        // ST_Ticker
        self.st.randomnumber = self.rng.m_random();
        self.st_update_face();
        let cp = self.consoleplayer;
        for i in 0..3 {
            self.st.keyboxes[i] = if self.players[cp].cards[i] { i as i32 } else { -1 };
            if self.players[cp].cards[i + 3] {
                self.st.keyboxes[i] = i as i32 + 3;
            }
        }
        let mut f = 0;
        for i in 0..4 {
            if i != cp {
                f += self.players[cp].frags[i];
            } else {
                f -= self.players[cp].frags[i];
            }
        }
        self.st.frags = f;
        self.st.oldhealth = self.players[cp].health;
        self.am_ticker();
        // HU_Ticker
        if self.hu.message_counter != 0 {
            self.hu.message_counter -= 1;
            if self.hu.message_counter == 0 {
                self.hu.message_on = false;
                self.hu.nottobefuckedwith = false;
            }
        }
        if self.hu.show_messages || self.hu.dontfuckwithme {
            if self.players[cp].message.is_some() && (!self.hu.nottobefuckedwith || self.hu.dontfuckwithme) {
                let m = self.players[cp].message.take().unwrap();
                self.hu.message = m.chars().take(80).collect();
                self.hu.message_on = true;
                self.hu.message_counter = 140;
                self.hu.nottobefuckedwith = self.hu.dontfuckwithme;
                self.hu.dontfuckwithme = false;
            }
        }
        if self.netgame {
            for i in 0..4 {
                if !self.playeringame[i] || i == cp {
                    continue;
                }
                // chat letters are not produced by this engine's input; just clear them
                self.players[i].cmd.chatchar = 0;
            }
        }
    }
}
