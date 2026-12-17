// Status bar state and messages (chapter 10 §1, §2).
use crate::fixed::*;
use crate::game::*;

#[derive(Clone, Debug)]
pub struct StState {
    pub palette: i32,
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub lastattackdown: i32,
    pub lastcalc: i32,
    pub oldhealth_calc: i32,
    pub keyboxes: [i32; 3],
}

impl Default for StState {
    fn default() -> Self {
        StState {
            palette: -1,
            faceindex: 0,
            facecount: 0,
            priority: 0,
            oldhealth: -1,
            oldweaponsowned: [false; 9],
            lastattackdown: -1,
            lastcalc: 0,
            oldhealth_calc: -1,
            keyboxes: [-1; 3],
        }
    }
}

impl StState {
    pub fn palette_reset(&mut self) {
        self.palette = -1;
    }
}

#[derive(Clone, Default, Debug)]
pub struct HuState {
    pub message: Option<String>,
    pub message_on: bool,
    pub message_counter: i32,
}

const ST_FACESTRIDE: i32 = 8;
const ST_TURNOFFSET: i32 = 3;
const ST_OUCHOFFSET: i32 = 5;
const ST_EVILGRINOFFSET: i32 = 6;
const ST_RAMPAGEOFFSET: i32 = 7;
const ST_GODFACE: i32 = 40;
const ST_DEADFACE: i32 = 41;

impl Game {
    pub fn st_start(&mut self) {
        self.st.palette_reset();
        self.st.faceindex = 0;
        self.st.oldhealth = -1;
        let p = &self.players[self.consoleplayer];
        self.st.oldweaponsowned = p.weaponowned;
        self.st.keyboxes = [-1; 3];
    }

    pub fn hu_start(&mut self) {
        self.hu.message = None;
        self.hu.message_on = false;
        self.players[self.consoleplayer].message = None;
    }

    fn calc_pain_offset(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health;
        let health = if h > 100 { 100 } else { h };
        if health != self.st.oldhealth_calc {
            self.st.lastcalc = ST_FACESTRIDE * (((100 - health) * 5) / 101);
            self.st.oldhealth_calc = health;
        }
        self.st.lastcalc
    }

    pub fn st_ticker(&mut self) {
        let randomnumber = self.face_random();
        let cp = self.consoleplayer;
        // keys
        for i in 0..3 {
            let p = &self.players[cp];
            self.st.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.st.keyboxes[i] = i as i32 + 3;
            }
        }
        // face
        let (health, bonus, damage, attacker, mo, attackdown, cheats, invul) = {
            let p = &self.players[cp];
            (p.health, p.bonuscount, p.damagecount, p.attacker, p.mo, p.attackdown, p.cheats, p.powers[PW_INVULNERABILITY])
        };
        if self.st.priority < 10 && health == 0 {
            self.st.priority = 9;
            self.st.faceindex = ST_DEADFACE;
            self.st.facecount = 1;
        }
        if self.st.priority < 9 && bonus != 0 {
            let mut grin = false;
            for i in 0..9 {
                let w = self.players[cp].weaponowned[i];
                if self.st.oldweaponsowned[i] != w {
                    grin = true;
                    self.st.oldweaponsowned[i] = w;
                }
            }
            if grin {
                self.st.priority = 8;
                self.st.facecount = 70;
                self.st.faceindex = self.calc_pain_offset() + ST_EVILGRINOFFSET;
            }
        }
        if self.st.priority < 8 && damage != 0 && attacker >= 0 && attacker != mo {
            self.st.priority = 7;
            if health - self.st.oldhealth > 20 {
                self.st.facecount = 35;
                self.st.faceindex = self.calc_pain_offset() + ST_OUCHOFFSET;
            } else {
                let (mx, my, ma) = (self.mo(mo).x, self.mo(mo).y, self.mo(mo).angle);
                let (ax, ay) = (self.mo(attacker).x, self.mo(attacker).y);
                let badguyangle = point_to_angle2(mx, my, ax, ay);
                let (diffang, i) = if badguyangle > ma {
                    let d = badguyangle.wrapping_sub(ma);
                    (d, d > ANG180)
                } else {
                    let d = ma.wrapping_sub(badguyangle);
                    (d, d <= ANG180)
                };
                self.st.facecount = 35;
                let po = self.calc_pain_offset();
                self.st.faceindex = po
                    + if diffang < ANG45 {
                        ST_RAMPAGEOFFSET
                    } else if i {
                        ST_TURNOFFSET
                    } else {
                        ST_TURNOFFSET + 1
                    };
            }
        }
        if self.st.priority < 7 && damage != 0 {
            if health - self.st.oldhealth > 20 {
                self.st.priority = 7;
                self.st.facecount = 35;
                self.st.faceindex = self.calc_pain_offset() + ST_OUCHOFFSET;
            } else {
                self.st.priority = 6;
                self.st.facecount = 35;
                self.st.faceindex = self.calc_pain_offset() + ST_RAMPAGEOFFSET;
            }
        }
        if self.st.priority < 6 {
            if attackdown {
                if self.st.lastattackdown == -1 {
                    self.st.lastattackdown = 70;
                } else {
                    self.st.lastattackdown -= 1;
                    if self.st.lastattackdown == 0 {
                        self.st.priority = 5;
                        self.st.faceindex = self.calc_pain_offset() + ST_RAMPAGEOFFSET;
                        self.st.facecount = 1;
                        self.st.lastattackdown = 1;
                    }
                }
            } else {
                self.st.lastattackdown = -1;
            }
        }
        if self.st.priority < 5 && (cheats & CF_GODMODE != 0 || invul != 0) {
            self.st.priority = 4;
            self.st.faceindex = ST_GODFACE;
            self.st.facecount = 1;
        }
        if self.st.facecount == 0 {
            self.st.faceindex = self.calc_pain_offset() + (randomnumber % 3);
            self.st.facecount = 17;
            self.st.priority = 0;
        }
        self.st.facecount -= 1;
        self.st.oldhealth = self.players[cp].health;
    }

    pub fn hu_ticker(&mut self) {
        if self.hu.message_counter > 0 {
            self.hu.message_counter -= 1;
            if self.hu.message_counter == 0 {
                self.hu.message_on = false;
            }
        }
        let cp = self.consoleplayer;
        if let Some(m) = self.players[cp].message.take() {
            self.hu.message = Some(m);
            self.hu.message_on = true;
            self.hu.message_counter = 140;
        }
    }
}
