//! Status bar logic (chapter 10 §1): the face and the values that change once per tic.
//! Drawing is in `crate::screen`.
use super::*;

/// Face numbers: pain level × 8 + offset; then god and dead.
pub const ST_FACESTRIDE: i32 = 8;
pub const ST_TURNOFFSET: i32 = 3;
pub const ST_OUCHOFFSET: i32 = 5;
pub const ST_EVILGRINOFFSET: i32 = 6;
pub const ST_RAMPAGEOFFSET: i32 = 7;
pub const ST_GODFACE: i32 = 40;
pub const ST_DEADFACE: i32 = 41;
pub const ST_NUMFACES: usize = 42;

#[derive(Clone)]
pub struct StatusBar {
    /// face shown (index, see constants)
    pub faceindex: i32,
    /// time left for the face
    pub facecount: i32,
    /// rank 0..9
    pub priority: i32,
    /// fire count, -1 = none
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub randomnumber: i32,
    /// keys shown: -1 or 0..5
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    /// the local player's body was created: complete drawing, palette 0 (§1.2, §1.5)
    pub firsttime: bool,
    /// palette number set last, -1 = forgotten
    pub st_palette: i32,
    /// palette shown now (may differ from st_palette after a gamma change)
    pub shown_palette: usize,
    /// counts st_start calls (widgets are created anew)
    pub generation: u32,
}

impl Default for StatusBar {
    fn default() -> Self {
        StatusBar {
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; 9],
            randomnumber: 0,
            keyboxes: [-1; 3],
            fragscount: 0,
            firsttime: true,
            st_palette: -1,
            shown_palette: 0,
            generation: 0,
        }
    }
}

impl Game {
    /// The local player's body was created (§1.2, §1.4).
    pub fn st_start(&mut self) {
        let cp = self.consoleplayer;
        let st = &mut self.st;
        st.firsttime = true;
        st.generation = st.generation.wrapping_add(1);
        st.faceindex = 0;
        st.st_palette = -1;
        st.shown_palette = 0;
        st.oldhealth = -1;
        st.oldweaponsowned = self.players[cp].weaponowned;
        st.keyboxes = [-1; 3];
    }

    fn st_pain_offset(&self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        ST_FACESTRIDE * (((100 - h) * 5) / 101)
    }

    /// Once per tic of a level (§1.4).
    pub fn st_ticker(&mut self) {
        self.st.randomnumber = self.rng.m_random();
        let cp = self.consoleplayer;
        // keys
        for i in 0..3 {
            let p = &self.players[cp];
            self.st.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.st.keyboxes[i] = i as i32 + 3;
            }
        }
        self.st_update_face();
        let p = &self.players[cp];
        let mut f = 0;
        for i in 0..4 {
            if i != cp {
                f += p.frags[i];
            } else {
                f -= p.frags[i];
            }
        }
        self.st.fragscount = f;
        self.st.oldhealth = self.players[cp].health;
    }

    fn st_update_face(&mut self) {
        let cp = self.consoleplayer;
        if self.st.priority < 10 && self.players[cp].health == 0 {
            self.st.priority = 9;
            self.st.faceindex = ST_DEADFACE;
            self.st.facecount = 1;
        }
        if self.st.priority < 9 && self.players[cp].bonuscount != 0 {
            let mut grin = false;
            for i in 0..9 {
                if self.st.oldweaponsowned[i] != self.players[cp].weaponowned[i] {
                    grin = true;
                    self.st.oldweaponsowned[i] = self.players[cp].weaponowned[i];
                }
            }
            if grin {
                self.st.priority = 8;
                self.st.facecount = 70;
                self.st.faceindex = self.st_pain_offset() + ST_EVILGRINOFFSET;
            }
        }
        if self.st.priority < 8 {
            let p = &self.players[cp];
            if p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
                self.st.priority = 7;
                if p.health - self.st.oldhealth > 20 {
                    self.st.facecount = 35;
                    self.st.faceindex = self.st_pain_offset() + ST_OUCHOFFSET;
                } else {
                    let a = p.attacker.unwrap();
                    let mo = p.mo.unwrap_or(a);
                    let (mx, my, mang) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].angle);
                    let bad = point_to_angle2(mx, my, self.mobjs[a].x, self.mobjs[a].y);
                    let (diff, i) = if bad > mang {
                        let d = bad.wrapping_sub(mang);
                        (d, d > ANG180)
                    } else {
                        let d = mang.wrapping_sub(bad);
                        (d, d <= ANG180)
                    };
                    self.st.facecount = 35;
                    let base = self.st_pain_offset();
                    self.st.faceindex = if diff < ANG45 {
                        base + ST_RAMPAGEOFFSET
                    } else if i {
                        base + ST_TURNOFFSET
                    } else {
                        base + ST_TURNOFFSET + 1
                    };
                }
            }
        }
        if self.st.priority < 7 && self.players[cp].damagecount != 0 {
            if self.players[cp].health - self.st.oldhealth > 20 {
                self.st.priority = 7;
                self.st.facecount = 35;
                self.st.faceindex = self.st_pain_offset() + ST_OUCHOFFSET;
            } else {
                self.st.priority = 6;
                self.st.facecount = 35;
                self.st.faceindex = self.st_pain_offset() + ST_RAMPAGEOFFSET;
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
                        self.st.faceindex = self.st_pain_offset() + ST_RAMPAGEOFFSET;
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
            if p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0 {
                self.st.priority = 4;
                self.st.faceindex = ST_GODFACE;
                self.st.facecount = 1;
            }
        }
        if self.st.facecount == 0 {
            self.st.faceindex = self.st_pain_offset() + self.st.randomnumber % 3;
            self.st.facecount = 17;
            self.st.priority = 0;
        }
        self.st.facecount -= 1;
    }

    /// Palette for the picture of a level (§1.5). Sets it if the number changed.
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
        if pal != self.st.st_palette {
            self.st.st_palette = pal;
            self.st.shown_palette = pal.clamp(0, 13) as usize;
        }
    }
}
