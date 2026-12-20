//! Status bar logic (chapter 10 §1): the face, keys, frags, and the choice
//! of the palette. Drawing is in `crate::draw::ui::stbar`.
use crate::game::defs::*;
use crate::game::fixed::*;
use crate::game::{Game, GameVersion};

pub const ST_NUMPAINFACES: i32 = 5;
pub const ST_NUMSTRAIGHTFACES: i32 = 3;
pub const ST_FACESTRIDE: i32 = 8;
pub const ST_TURNOFFSET: i32 = 3;
pub const ST_OUCHOFFSET: i32 = 5;
pub const ST_EVILGRINOFFSET: i32 = 6;
pub const ST_RAMPAGEOFFSET: i32 = 7;
pub const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
pub const ST_DEADFACE: i32 = ST_GODFACE + 1;
pub const ST_NUMFACES: i32 = ST_DEADFACE + 1;

/// Graphic name of face number `i`.
pub fn face_name(i: i32) -> String {
    if i == ST_GODFACE {
        return "STFGOD0".into();
    }
    if i == ST_DEADFACE {
        return "STFDEAD0".into();
    }
    let p = i / ST_FACESTRIDE;
    match i % ST_FACESTRIDE {
        k @ 0..=2 => format!("STFST{}{}", p, k),
        3 => format!("STFTR{}0", p),
        4 => format!("STFTL{}0", p),
        5 => format!("STFOUCH{}", p),
        6 => format!("STFEVL{}", p),
        _ => format!("STFKILL{}", p),
    }
}

#[derive(Clone)]
pub struct StatusBar {
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    /// -1 = none
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub randomnumber: i32,
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    /// the next drawing of the bar is complete
    pub firsttime: bool,
    /// palette number last chosen, -1 = forgotten
    pub last_palette: i32,
    /// palette shown on the display
    pub shown_palette: i32,
    /// generation counter: increments at every st_start so the drawing side
    /// forgets which graphics it has drawn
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
            oldweaponsowned: [false; NUMWEAPONS],
            randomnumber: 0,
            keyboxes: [-1; 3],
            fragscount: 0,
            firsttime: true,
            last_palette: -1,
            shown_palette: 0,
            generation: 0,
        }
    }
}

impl Game {
    /// When the local player's body is created (chapter 10 §1.2, §1.4).
    pub fn st_start(&mut self) {
        let p = &self.players[self.consoleplayer];
        let owned = p.weaponowned;
        let st = &mut self.ui.st;
        st.firsttime = true;
        st.faceindex = 0;
        st.last_palette = -1;
        st.shown_palette = 0;
        st.oldhealth = -1;
        st.oldweaponsowned = owned;
        st.keyboxes = [-1; 3];
        st.generation = st.generation.wrapping_add(1);
    }

    /// The end of a level shows palette 0 and forgets the number.
    pub fn st_palette_reset(&mut self) {
        self.ui.st.last_palette = -1;
        self.ui.st.shown_palette = 0;
    }

    fn st_pain_offset(&self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        ST_FACESTRIDE * (((100 - h) * ST_NUMPAINFACES) / 101)
    }

    fn st_update_face(&mut self) {
        let cp = self.consoleplayer;
        let painoff = self.st_pain_offset();
        let (health, bonus, damage, attacker, mo, attackdown, cheats, invul, owned) = {
            let p = &self.players[cp];
            (p.health, p.bonuscount, p.damagecount, p.attacker, p.mo, p.attackdown, p.cheats, p.powers[PW_INVULNERABILITY], p.weaponowned)
        };
        let st = &mut self.ui.st;
        if st.priority < 10 && health == 0 {
            st.priority = 9;
            st.faceindex = ST_DEADFACE;
            st.facecount = 1;
        }
        if st.priority < 9 && bonus != 0 {
            let mut grin = false;
            for i in 0..NUMWEAPONS {
                if st.oldweaponsowned[i] != owned[i] {
                    grin = true;
                    st.oldweaponsowned[i] = owned[i];
                }
            }
            if grin {
                st.priority = 8;
                st.facecount = 70;
                st.faceindex = painoff + ST_EVILGRINOFFSET;
            }
        }
        if st.priority < 8 && damage != 0 && attacker.is_some() && attacker != mo {
            st.priority = 7;
            if health - st.oldhealth > 20 {
                st.facecount = 35;
                st.faceindex = painoff + ST_OUCHOFFSET;
            } else {
                let m = &self.mobjs[mo.unwrap()];
                let a = &self.mobjs[attacker.unwrap()];
                let badguyangle = point_to_angle2(m.x, m.y, a.x, a.y);
                let (diffang, i) = if badguyangle > m.angle {
                    let d = badguyangle.wrapping_sub(m.angle);
                    (d, d > ANG180)
                } else {
                    let d = m.angle.wrapping_sub(badguyangle);
                    (d, d <= ANG180)
                };
                st.facecount = 35;
                st.faceindex = painoff;
                if diffang < ANG45 {
                    st.faceindex += ST_RAMPAGEOFFSET;
                } else if i {
                    st.faceindex += ST_TURNOFFSET;
                } else {
                    st.faceindex += ST_TURNOFFSET + 1;
                }
            }
        }
        if st.priority < 7 && damage != 0 {
            if health - st.oldhealth > 20 {
                st.priority = 7;
                st.facecount = 35;
                st.faceindex = painoff + ST_OUCHOFFSET;
            } else {
                st.priority = 6;
                st.facecount = 35;
                st.faceindex = painoff + ST_RAMPAGEOFFSET;
            }
        }
        if st.priority < 6 {
            if attackdown {
                if st.lastattackdown == -1 {
                    st.lastattackdown = 70;
                } else {
                    st.lastattackdown -= 1;
                    if st.lastattackdown == 0 {
                        st.priority = 5;
                        st.faceindex = painoff + ST_RAMPAGEOFFSET;
                        st.facecount = 1;
                        st.lastattackdown = 1;
                    }
                }
            } else {
                st.lastattackdown = -1;
            }
        }
        if st.priority < 5 && ((cheats & CF_GODMODE) != 0 || invul != 0) {
            st.priority = 4;
            st.faceindex = ST_GODFACE;
            st.facecount = 1;
        }
        if st.facecount == 0 {
            st.faceindex = painoff + (st.randomnumber % 3);
            st.facecount = 17;
            st.priority = 0;
        }
        st.facecount -= 1;
    }

    /// Once per tic of a level (chapter 10 §1.4).
    pub fn st_ticker(&mut self) {
        self.ui.st.randomnumber = self.m_random();
        let cp = self.consoleplayer;
        // keys
        let cards = self.players[cp].cards;
        for i in 0..3 {
            let mut k = if cards[i] { i as i32 } else { -1 };
            if cards[i + 3] {
                k = i as i32 + 3;
            }
            self.ui.st.keyboxes[i] = k;
        }
        self.st_update_face();
        // frags
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if i != cp {
                f += self.players[cp].frags[i];
            } else {
                f -= self.players[cp].frags[i];
            }
        }
        self.ui.st.fragscount = f;
        self.ui.st.oldhealth = self.players[cp].health;
    }

    /// Palette for a picture of a level (chapter 10 §1.5); sets it if the
    /// number differs from the one set last.
    pub fn st_do_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let palette = if cnt != 0 {
            if self.version == GameVersion::Chex { 13 } else { ((cnt + 7) >> 3).min(7) + 1 }
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if palette != self.ui.st.last_palette {
            self.ui.st.last_palette = palette;
            self.ui.st.shown_palette = palette;
        }
    }
}
