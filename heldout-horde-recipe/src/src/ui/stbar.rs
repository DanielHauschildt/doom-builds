//! Status bar logic, face (chapter 10 §1). OWNER: UI-B agent.
use crate::game::fixed::*;
use crate::game::*;

/// Face numbers: 8 per pain level (3 straight, turned A, turned B, ouch, grin, rage), then god, dead.
pub const FACE_STRIDE: i32 = 8;
pub const FACE_TURN: i32 = 3;
pub const FACE_OUCH: i32 = 5;
pub const FACE_GRIN: i32 = 6;
pub const FACE_RAGE: i32 = 7;
pub const FACE_GOD: i32 = 40;
pub const FACE_DEAD: i32 = 41;

#[derive(Debug, Clone)]
pub struct StState {
    /// next picture draws the bar completely (§1.2)
    pub firsttime: bool,
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    /// fire count; -1 = none
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub randomnumber: i32,
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    pub calc_oldhealth: i32,
    pub calc_last: i32,
    /// remembered palette number of §1.5 (-1 = forgotten)
    pub palette: i32,
    /// the palette that is shown now (what the platform layer uses); gamma choice sets this to 0 only
    pub hw_palette: usize,
    // drawing state of the widgets ("old" values)
    pub old_arms: [i32; 6],
    pub old_face: i32,
    pub old_keys: [i32; 3],
    /// set by the menu side: the menu drew a help page in the last picture (§1.2)
    pub inhelpscreens: bool,
    /// set by the menu side when the view-size slider was stepped (also without change), chapter 10 §0.5
    pub setsizeneeded: bool,
}

impl Default for StState {
    fn default() -> Self {
        StState {
            firsttime: true,
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; 9],
            randomnumber: 0,
            keyboxes: [-1; 3],
            fragscount: 0,
            calc_oldhealth: -1,
            calc_last: 0,
            palette: -1,
            hw_palette: 0,
            old_arms: [-1; 6],
            old_face: -1,
            old_keys: [-1; 3],
            inhelpscreens: false,
            setsizeneeded: false,
        }
    }
}

impl Game {
    /// The local player's body was created (§1.2, §1.4, §1.5).
    pub fn st_start(&mut self) {
        let p = self.consoleplayer;
        let st = &mut self.ui.st;
        st.hw_palette = 0;
        st.palette = -1;
        st.firsttime = true;
        st.faceindex = 0;
        st.oldhealth = -1;
        st.oldweaponsowned = self.players[p].weaponowned;
        st.keyboxes = [-1; 3];
        st.old_arms = [-1; 6];
        st.old_face = -1;
        st.old_keys = [-1; 3];
    }

    /// End of a level: palette 0, number forgotten (§1.5).
    pub fn st_level_end(&mut self) {
        self.ui.st.hw_palette = 0;
        self.ui.st.palette = -1;
    }

    fn st_pain_offset(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        let st = &mut self.ui.st;
        if h != st.calc_oldhealth {
            st.calc_last = FACE_STRIDE * (((100 - h) * 5) / 101);
            st.calc_oldhealth = h;
        }
        st.calc_last
    }

    pub fn st_ticker(&mut self) {
        self.ui.st.randomnumber = self.m_random();
        self.st_update_face();
        let cp = self.consoleplayer;
        let p = &self.players[cp];
        let mut frags = 0;
        for i in 0..4 {
            if i != cp {
                frags += p.frags[i];
            } else {
                frags -= p.frags[i];
            }
        }
        let mut kb = [-1; 3];
        for i in 0..3 {
            if p.cards[i] {
                kb[i] = i as i32;
            }
            if p.cards[i + 3] {
                kb[i] = i as i32 + 3;
            }
        }
        let health = p.health;
        self.ui.st.fragscount = frags;
        self.ui.st.keyboxes = kb;
        self.ui.st.oldhealth = health;
    }

    fn st_update_face(&mut self) {
        let cp = self.consoleplayer;
        if self.ui.st.priority < 10 && self.players[cp].health == 0 {
            let st = &mut self.ui.st;
            st.priority = 9;
            st.faceindex = FACE_DEAD;
            st.facecount = 1;
        }
        if self.ui.st.priority < 9 && self.players[cp].bonuscount != 0 {
            let owned = self.players[cp].weaponowned;
            let mut grin = false;
            for i in 0..9 {
                if self.ui.st.oldweaponsowned[i] != owned[i] {
                    grin = true;
                    self.ui.st.oldweaponsowned[i] = owned[i];
                }
            }
            if grin {
                let f = self.st_pain_offset() + FACE_GRIN;
                let st = &mut self.ui.st;
                st.priority = 8;
                st.facecount = 70;
                st.faceindex = f;
            }
        }
        if self.ui.st.priority < 8 {
            let p = &self.players[cp];
            if p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
                let much = p.health - self.ui.st.oldhealth > 20;
                let att = p.attacker.unwrap();
                let body = p.mo;
                self.ui.st.priority = 7;
                if much {
                    let f = self.st_pain_offset() + FACE_OUCH;
                    self.ui.st.facecount = 35;
                    self.ui.st.faceindex = f;
                } else {
                    let (bx, by, bang) = match body {
                        Some(m) => (self.lvl.mobjs[m].x, self.lvl.mobjs[m].y, self.lvl.mobjs[m].angle),
                        None => (0, 0, 0),
                    };
                    let a = &self.lvl.mobjs[att];
                    let badguy = point_to_angle2(bx, by, a.x, a.y);
                    let (diff, turn_a) = if badguy > bang {
                        let d = badguy.wrapping_sub(bang);
                        (d, d > ANG180)
                    } else {
                        let d = bang.wrapping_sub(badguy);
                        (d, d <= ANG180)
                    };
                    let mut f = self.st_pain_offset();
                    if diff < ANG45 {
                        f += FACE_RAGE;
                    } else if turn_a {
                        f += FACE_TURN;
                    } else {
                        f += FACE_TURN + 1;
                    }
                    self.ui.st.facecount = 35;
                    self.ui.st.faceindex = f;
                }
            }
        }
        if self.ui.st.priority < 7 && self.players[cp].damagecount != 0 {
            let much = self.players[cp].health - self.ui.st.oldhealth > 20;
            let off = self.st_pain_offset();
            let st = &mut self.ui.st;
            if much {
                st.priority = 7;
                st.faceindex = off + FACE_OUCH;
            } else {
                st.priority = 6;
                st.faceindex = off + FACE_RAGE;
            }
            st.facecount = 35;
        }
        if self.ui.st.priority < 6 {
            if self.players[cp].attackdown {
                if self.ui.st.lastattackdown == -1 {
                    self.ui.st.lastattackdown = 70;
                } else {
                    self.ui.st.lastattackdown -= 1;
                    if self.ui.st.lastattackdown == 0 {
                        let off = self.st_pain_offset();
                        let st = &mut self.ui.st;
                        st.priority = 5;
                        st.faceindex = off + FACE_RAGE;
                        st.facecount = 1;
                        st.lastattackdown = 1;
                    }
                }
            } else {
                self.ui.st.lastattackdown = -1;
            }
        }
        if self.ui.st.priority < 5 {
            let p = &self.players[cp];
            if p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0 {
                let st = &mut self.ui.st;
                st.priority = 4;
                st.faceindex = FACE_GOD;
                st.facecount = 1;
            }
        }
        if self.ui.st.facecount == 0 {
            let off = self.st_pain_offset();
            let st = &mut self.ui.st;
            st.faceindex = off + st.randomnumber % 3;
            st.facecount = 17;
            st.priority = 0;
        }
        self.ui.st.facecount -= 1;
    }

    /// Palette for this picture (§1.5); called while drawing a level picture.
    pub fn st_do_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let pal = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if pal != self.ui.st.palette {
            self.ui.st.palette = pal;
            self.ui.st.hw_palette = pal as usize;
        }
    }
}
