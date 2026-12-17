// Status bar (spec 10 §1) - logic part (face, keys, frags once per tic)
use crate::fixed::*;
use crate::game::Game;

#[derive(Clone, Default)]
pub struct StState {
    pub clock: i32,
    pub randomnumber: i32,
    // face
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32, // -1 = none
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    // drawing state (reset at ST_Start)
    pub firsttime: bool,
}

impl Game {
    pub fn st_init(&mut self) {
        self.st.lastattackdown = -1;
        self.st.faceindex = 0;
        self.st.facecount = 0;
        self.st.priority = 0;
    }

    /// ST_Start: called when the local player's body is created
    pub fn st_start(&mut self) {
        let cp = self.consoleplayer;
        self.st.firsttime = true;
        self.st.clock = 0;
        self.st.faceindex = 0;
        self.st.oldhealth = -1;
        self.st.oldweaponsowned = self.players[cp].weaponowned;
        self.st.keyboxes = [-1; 3];
    }

    fn calc_pain_offset(&self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        8 * (((100 - h) * 5) / 101)
    }

    pub fn st_ticker(&mut self) {
        self.st.clock += 1;
        self.st.randomnumber = self.m_random();
        if !self.draw { return; }
        let cp = self.consoleplayer;
        // keys
        for i in 0..3 {
            self.st.keyboxes[i] = if self.players[cp].cards[i] { i as i32 } else { -1 };
            if self.players[cp].cards[i + 3] { self.st.keyboxes[i] = i as i32 + 3; }
        }
        self.update_face();
        let p = &self.players[cp];
        let mut fr = 0;
        for i in 0..4 { if i != cp { fr += p.frags[i]; } else { fr -= p.frags[i]; } }
        self.st.fragscount = fr;
        self.st.oldhealth = self.players[cp].health;
    }

    fn update_face(&mut self) {
        let cp = self.consoleplayer;
        if self.st.priority < 10 && self.players[cp].health == 0 {
            self.st.priority = 9;
            self.st.faceindex = 41;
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
                self.st.faceindex = self.calc_pain_offset() + 6;
            }
        }
        if self.st.priority < 8 {
            let p = &self.players[cp];
            if p.damagecount != 0 && p.attacker != crate::defs::NIL && p.attacker != p.mo {
                self.st.priority = 7;
                if p.health - self.st.oldhealth > 20 {
                    self.st.facecount = 35;
                    self.st.faceindex = self.calc_pain_offset() + 5;
                } else {
                    let mo = &self.mobjs[p.mo as usize];
                    let at = &self.mobjs[p.attacker as usize];
                    let badguyangle = point_to_angle2(mo.x, mo.y, at.x, at.y);
                    let (diffang, i) = if badguyangle > mo.angle {
                        let d = badguyangle.wrapping_sub(mo.angle);
                        (d, d > ANG180)
                    } else {
                        let d = mo.angle.wrapping_sub(badguyangle);
                        (d, d <= ANG180)
                    };
                    self.st.facecount = 35;
                    self.st.faceindex = self.calc_pain_offset();
                    if diffang < ANG45 { self.st.faceindex += 7; } else if i { self.st.faceindex += 3; } else { self.st.faceindex += 4; }
                }
            }
        }
        if self.st.priority < 7 {
            let p = &self.players[cp];
            if p.damagecount != 0 {
                if p.health - self.st.oldhealth > 20 {
                    self.st.priority = 7;
                    self.st.facecount = 35;
                    self.st.faceindex = self.calc_pain_offset() + 5;
                } else {
                    self.st.priority = 6;
                    self.st.facecount = 35;
                    self.st.faceindex = self.calc_pain_offset() + 7;
                }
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
                        self.st.faceindex = self.calc_pain_offset() + 7;
                        self.st.facecount = 1;
                        self.st.lastattackdown = 1;
                    }
                }
            } else {
                self.st.lastattackdown = -1;
            }
        }
        if self.st.priority < 5 {
            let p = &self.players[cp];
            if p.cheats & crate::defs::CF_GODMODE != 0 || p.powers[crate::defs::PW_INVULNERABILITY] != 0 {
                self.st.priority = 4;
                self.st.faceindex = 40;
                self.st.facecount = 1;
            }
        }
        if self.st.facecount == 0 {
            self.st.faceindex = self.calc_pain_offset() + (self.st.randomnumber % 3);
            self.st.facecount = 17;
            self.st.priority = 0;
        }
        self.st.facecount -= 1;
    }
}
