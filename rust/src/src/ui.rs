//! Status bar / HUD state and tickers (spec chapter 10 §10.1, §10.2).
//! Only visual state lives here; nothing in this module affects the play simulation
//! except the M_Random calls, which are not part of the state hash.
use crate::fixed::*;
use crate::game::*;
use crate::tables::WEAPONINFO;

#[derive(Clone, Debug)]
pub struct UiState {
    // status bar
    pub st_clock: i32,
    pub st_randomnumber: i32,
    pub st_faceindex: i32,
    pub st_facecount: i32,
    pub st_oldhealth: i32,
    pub st_palette: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub pain_oldhealth: i32,
    pub pain_lastcalc: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub keyboxes: [i32; 3],
    pub st_fragscount: i32,
    // HUD
    pub message_on: bool,
    pub message_counter: i32,
    pub message_nottobefuckedwith: bool,
    pub message_dontfuckwithme: bool,
    pub message_text: String,
    pub show_messages: bool,
    // display
    pub wipegamestate: i32,
    // status bar widget memory (incremental drawing, st_lib)
    pub st_firsttime: bool,
    pub arms_old: [i32; 6],
    pub face_old: i32,
    pub keys_old: [i32; 3],
}

impl Default for UiState {
    fn default() -> Self {
        UiState {
            st_clock: 0,
            st_randomnumber: 0,
            st_faceindex: 0,
            st_facecount: 0,
            st_oldhealth: -1,
            st_palette: -1,
            priority: 0,
            lastattackdown: -1,
            pain_oldhealth: -1,
            pain_lastcalc: 0,
            oldweaponsowned: [false; NUMWEAPONS],
            keyboxes: [-1; 3],
            st_fragscount: 0,
            message_on: false,
            message_counter: 0,
            message_nottobefuckedwith: false,
            message_dontfuckwithme: false,
            message_text: String::new(),
            show_messages: true,
            wipegamestate: GS_DEMOSCREEN,
            st_firsttime: true,
            arms_old: [-1; 6],
            face_old: -1,
            keys_old: [-1; 3],
        }
    }
}

impl Game {
    /// ST_Start + HU_Start (called when the console player is spawned).
    pub fn st_hu_start(&mut self) {
        let pn = self.consoleplayer;
        let u = &mut self.ui;
        u.st_clock = 0;
        u.st_faceindex = 0;
        u.st_palette = -1;
        u.st_oldhealth = -1;
        u.oldweaponsowned = self.players[pn].weaponowned;
        u.keyboxes = [-1; 3];
        u.st_firsttime = true;
        u.arms_old = [-1; 6];
        u.face_old = -1;
        u.keys_old = [-1; 3];
        u.message_on = false;
        u.message_dontfuckwithme = false;
        u.message_nottobefuckedwith = false;
    }

    fn st_calc_pain_offset(&mut self) -> i32 {
        let health = self.players[self.consoleplayer].health.min(100);
        let u = &mut self.ui;
        if health != u.pain_oldhealth {
            u.pain_lastcalc = 8 * (((100 - health) * 5) / 101);
            u.pain_oldhealth = health;
        }
        u.pain_lastcalc
    }

    fn st_update_face_widget(&mut self) {
        let pn = self.consoleplayer;
        if self.ui.priority < 10 && self.players[pn].health == 0 {
            self.ui.priority = 9;
            self.ui.st_faceindex = 41;
            self.ui.st_facecount = 1;
        }
        if self.ui.priority < 9 && self.players[pn].bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..NUMWEAPONS {
                if self.ui.oldweaponsowned[i] != self.players[pn].weaponowned[i] {
                    doevilgrin = true;
                    self.ui.oldweaponsowned[i] = self.players[pn].weaponowned[i];
                }
            }
            if doevilgrin {
                self.ui.priority = 8;
                self.ui.st_facecount = 70;
                self.ui.st_faceindex = self.st_calc_pain_offset() + 6;
            }
        }
        if self.ui.priority < 8 {
            let p = &self.players[pn];
            if p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
                self.ui.priority = 7;
                if p.health - self.ui.st_oldhealth > 20 {
                    self.ui.st_facecount = 35;
                    self.ui.st_faceindex = self.st_calc_pain_offset() + 5;
                } else {
                    let mo = &self.mobjs[p.mo.unwrap()];
                    let at = &self.mobjs[p.attacker.unwrap()];
                    let badguyangle = point_to_angle2(mo.x, mo.y, at.x, at.y);
                    let (diffang, i) = if badguyangle > mo.angle {
                        let d = badguyangle.wrapping_sub(mo.angle);
                        (d, d > ANG180)
                    } else {
                        let d = mo.angle.wrapping_sub(badguyangle);
                        (d, d <= ANG180)
                    };
                    self.ui.st_facecount = 35;
                    self.ui.st_faceindex = self.st_calc_pain_offset();
                    if diffang < ANG45 {
                        self.ui.st_faceindex += 7;
                    } else if i {
                        self.ui.st_faceindex += 3;
                    } else {
                        self.ui.st_faceindex += 4;
                    }
                }
            }
        }
        if self.ui.priority < 7 && self.players[pn].damagecount != 0 {
            if self.players[pn].health - self.ui.st_oldhealth > 20 {
                self.ui.priority = 7;
                self.ui.st_facecount = 35;
                self.ui.st_faceindex = self.st_calc_pain_offset() + 5;
            } else {
                self.ui.priority = 6;
                self.ui.st_facecount = 35;
                self.ui.st_faceindex = self.st_calc_pain_offset() + 7;
            }
        }
        if self.ui.priority < 6 {
            if self.players[pn].attackdown {
                if self.ui.lastattackdown == -1 {
                    self.ui.lastattackdown = 70;
                } else {
                    self.ui.lastattackdown -= 1;
                    if self.ui.lastattackdown == 0 {
                        self.ui.priority = 5;
                        self.ui.st_faceindex = self.st_calc_pain_offset() + 7;
                        self.ui.st_facecount = 1;
                        self.ui.lastattackdown = 1;
                    }
                }
            } else {
                self.ui.lastattackdown = -1;
            }
        }
        if self.ui.priority < 5 {
            let p = &self.players[pn];
            if (p.cheats & CF_GODMODE) != 0 || p.powers[PW_INVULNERABILITY] != 0 {
                self.ui.priority = 4;
                self.ui.st_faceindex = 40;
                self.ui.st_facecount = 1;
            }
        }
        if self.ui.st_facecount == 0 {
            self.ui.st_faceindex = self.st_calc_pain_offset() + (self.ui.st_randomnumber % 3);
            self.ui.st_facecount = 17;
            self.ui.priority = 0;
        }
        self.ui.st_facecount -= 1;
    }

    /// ST_Ticker (§10.1.8).
    pub fn st_ticker(&mut self) {
        self.ui.st_clock += 1;
        self.ui.st_randomnumber = self.m_random();
        // ST_updateWidgets
        let pn = self.consoleplayer;
        for i in 0..3 {
            let p = &self.players[pn];
            self.ui.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.ui.keyboxes[i] = i as i32 + 3;
            }
        }
        self.st_update_face_widget();
        let p = &self.players[pn];
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if i != pn {
                f += p.frags[i];
            } else {
                f -= p.frags[i];
            }
        }
        self.ui.st_fragscount = f;
        self.ui.st_oldhealth = self.players[pn].health;
    }

    /// HU_Ticker (§10.2.5), single-player part.
    pub fn hu_ticker(&mut self) {
        let pn = self.consoleplayer;
        let u = &mut self.ui;
        if u.message_counter != 0 {
            u.message_counter -= 1;
            if u.message_counter == 0 {
                u.message_on = false;
                u.message_nottobefuckedwith = false;
            }
        }
        if u.show_messages || u.message_dontfuckwithme {
            if self.players[pn].message.is_some() && (!u.message_nottobefuckedwith || u.message_dontfuckwithme) {
                u.message_text = self.players[pn].message.take().unwrap();
                u.message_on = true;
                u.message_counter = 4 * 35;
                u.message_nottobefuckedwith = u.message_dontfuckwithme;
                u.message_dontfuckwithme = false;
            }
        }
    }

    /// ST_doPaletteStuff (§10.1.9): returns the palette number to use.
    pub fn st_do_palette_stuff(&mut self) -> i32 {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let palette = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || (p.powers[PW_IRONFEET] & 8) != 0 {
            13
        } else {
            0
        };
        self.ui.st_palette = palette;
        palette
    }

    /// Ammo shown by the w_ready widget (1994 = nothing).
    pub fn st_ready_ammo(&self) -> i32 {
        let p = &self.players[self.consoleplayer];
        let am = WEAPONINFO[p.readyweapon as usize].ammo;
        if am == AM_NOAMMO {
            1994
        } else {
            p.ammo[am]
        }
    }
}
