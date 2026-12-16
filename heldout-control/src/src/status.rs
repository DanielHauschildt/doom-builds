//! Per-tic logic of the status bar face and the message line (st_stuff.c, hu_stuff.c).
//! Drawing lives in `display.rs`.
use crate::defs::*;
use crate::game::Game;
use crate::tables::*;

const FACESTRIDE: i32 = 8;
const TURNOFFSET: i32 = 3;
const OUCHOFFSET: i32 = 5;
const EVILGRINOFFSET: i32 = 6;
const RAMPAGEOFFSET: i32 = 7;
const GODFACE: i32 = 40;
const DEADFACE: i32 = 41;
const TURNCOUNT: i32 = 35;
const STRAIGHTFACECOUNT: i32 = 17;
const EVILGRINCOUNT: i32 = 70;
const RAMPAGEDELAY: i32 = 70;
const MUCHPAIN: i32 = 20;
const MSGTIMEOUT: i32 = 4 * 35;

pub struct StatusBar {
    /// Full redraw requested (ST_Start).
    pub firsttime: bool,
    pub faceindex: i32,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    randomnumber: i32,
    oldhealth: i32,
    oldweaponsowned: [bool; 9],
    pain_oldhealth: i32,
    pain_offset: i32,
}

impl Default for StatusBar {
    fn default() -> Self {
        StatusBar {
            firsttime: true, faceindex: 0, facecount: 0, priority: 0, lastattackdown: -1, randomnumber: 0,
            oldhealth: -1, oldweaponsowned: [false; 9], pain_oldhealth: -1, pain_offset: 0,
        }
    }
}

/// A HUD text line together with its border-erase countdown.
#[derive(Default)]
pub struct TextLine {
    pub text: Vec<u8>,
    pub needsupdate: i32,
}

#[derive(Default)]
pub struct Hud {
    pub message_on: bool,
    message_counter: i32,
    pub line: TextLine,
    pub laston: bool,
    /// The (always empty) chat input line below the message.
    pub chat_needsupdate: i32,
    pub chat_laston: bool,
    /// A level was loaded: the next displayed frame is preceded by a screen melt.
    pub wipe_pending: bool,
}

impl Game {
    pub fn st_start(&mut self) {
        let owned = self.players[self.consoleplayer].weaponowned;
        let s = &mut self.st;
        s.firsttime = true;
        s.faceindex = 0;
        s.oldhealth = -1;
        s.oldweaponsowned = owned;
    }

    fn st_pain_offset(&mut self) -> i32 {
        let health = self.players[self.consoleplayer].health.min(100);
        if health != self.st.pain_oldhealth {
            self.st.pain_offset = FACESTRIDE * (((100 - health) * 5) / 101);
            self.st.pain_oldhealth = health;
        }
        self.st.pain_offset
    }

    fn st_update_face(&mut self) {
        let pain = self.st_pain_offset();
        let p = &self.players[self.consoleplayer];
        let s = &mut self.st;
        if s.priority < 10 && p.health == 0 {
            s.priority = 9; // dead
            s.faceindex = DEADFACE;
            s.facecount = 1;
        }
        if s.priority < 9 && p.bonuscount != 0 && s.oldweaponsowned != p.weaponowned {
            // picking up a weapon
            s.oldweaponsowned = p.weaponowned;
            s.priority = 8;
            s.facecount = EVILGRINCOUNT;
            s.faceindex = pain + EVILGRINOFFSET;
        }
        // sic: the health difference is computed the wrong way around
        let ouch = p.health - s.oldhealth > MUCHPAIN;
        if s.priority < 8 && p.damagecount != 0 && p.attacker != NIL && p.attacker != p.mo {
            // being attacked
            s.priority = 7;
            s.facecount = TURNCOUNT;
            if ouch {
                s.faceindex = pain + OUCHOFFSET;
            } else {
                let (m, a) = (&self.m[p.mo], &self.m[p.attacker]);
                let bad = point_to_angle2(m.x, m.y, a.x, a.y);
                let (diff, right) = if bad > m.angle {
                    let d = bad - m.angle;
                    (d, d > ANG180)
                } else {
                    let d = m.angle - bad;
                    (d, d <= ANG180)
                };
                s.faceindex = pain
                    + if diff < ANG45 {
                        RAMPAGEOFFSET // head-on
                    } else if right {
                        TURNOFFSET
                    } else {
                        TURNOFFSET + 1
                    };
            }
        }
        if s.priority < 7 && p.damagecount != 0 {
            // getting hurt because of your own damn stupidity
            s.facecount = TURNCOUNT;
            s.priority = if ouch { 7 } else { 6 };
            s.faceindex = pain + if ouch { OUCHOFFSET } else { RAMPAGEOFFSET };
        }
        if s.priority < 6 {
            // rapid firing
            if p.attackdown {
                if s.lastattackdown == -1 {
                    s.lastattackdown = RAMPAGEDELAY;
                } else {
                    s.lastattackdown -= 1;
                    if s.lastattackdown == 0 {
                        s.priority = 5;
                        s.faceindex = pain + RAMPAGEOFFSET;
                        s.facecount = 1;
                        s.lastattackdown = 1;
                    }
                }
            } else {
                s.lastattackdown = -1;
            }
        }
        if s.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULN] != 0) {
            s.priority = 4;
            s.faceindex = GODFACE;
            s.facecount = 1;
        }
        // look left or look right if the facecount has timed out
        if s.facecount == 0 {
            s.faceindex = pain + s.randomnumber % 3;
            s.facecount = STRAIGHTFACECOUNT;
            s.priority = 0;
        }
        s.facecount -= 1;
    }

    pub fn st_ticker(&mut self) {
        self.st.randomnumber = self.mrandom();
        self.st_update_face();
        self.st.oldhealth = self.players[self.consoleplayer].health;
    }

    pub fn hu_start(&mut self) {
        let h = &mut self.hu;
        h.message_on = false;
        h.line.text.clear();
        h.line.needsupdate = 1;
        h.laston = true;
        h.chat_needsupdate = 1;
        h.chat_laston = true;
    }

    pub fn hu_ticker(&mut self) {
        let h = &mut self.hu;
        // tick down message counter if message is up
        if h.message_counter != 0 {
            h.message_counter -= 1;
            if h.message_counter == 0 {
                h.message_on = false;
            }
        }
        if let Some(m) = self.players[self.consoleplayer].message.take() {
            h.line.text = m.bytes().take(80).collect();
            h.line.needsupdate = 4;
            h.message_on = true;
            h.message_counter = MSGTIMEOUT;
        }
    }
}
