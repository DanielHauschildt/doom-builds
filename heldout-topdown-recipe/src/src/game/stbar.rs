//! Status bar logic (chapter 10 §1).
use super::defs::*;
use super::fixed::*;
use super::Game;

pub const ST_NUMPAINFACES: i32 = 5;
pub const ST_NUMSTRAIGHTFACES: i32 = 3;
pub const ST_FACESTRIDE: i32 = 8;
pub const ST_TURNOFFSET: i32 = 3;
pub const ST_OUCHOFFSET: i32 = 5;
pub const ST_EVILGRINOFFSET: i32 = 6;
pub const ST_RAMPAGEOFFSET: i32 = 7;
pub const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
pub const ST_DEADFACE: i32 = ST_GODFACE + 1;

#[derive(Clone, Debug)]
pub struct StatusBar {
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    /// fire count; -1 is "none"
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    pub randomnumber: i32,
    /// palette number set last (-1: forgotten)
    pub st_palette: SCell<i32>,
    /// palette shown now
    pub shown_palette: SCell<usize>,
    /// last weapon-number graphic drawn for the arms (-1: none since the body was created)
    pub arms_old: SCell<[i32; 6]>,
    /// player number at the program start, for the face background
    pub faceback: Option<usize>,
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
            keyboxes: [-1; 3],
            fragscount: 0,
            randomnumber: 0,
            st_palette: SCell::new(-1),
            shown_palette: SCell::new(0),
            arms_old: SCell::new([-1; 6]),
            faceback: None,
        }
    }
}

/// Graphic name of a face index.
pub fn face_name(idx: i32) -> String {
    if idx == ST_GODFACE {
        return "STFGOD0".into();
    }
    if idx >= ST_DEADFACE {
        return "STFDEAD0".into();
    }
    let p = idx / ST_FACESTRIDE;
    let o = idx % ST_FACESTRIDE;
    match o {
        0..=2 => format!("STFST{}{}", p, o),
        3 => format!("STFTR{}0", p),
        4 => format!("STFTL{}0", p),
        5 => format!("STFOUCH{}", p),
        6 => format!("STFEVL{}", p),
        _ => format!("STFKILL{}", p),
    }
}

impl Game {
    fn st_pain_offset(&self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        ST_FACESTRIDE * (((100 - h) * 5) / 101)
    }

    pub fn st_start(&mut self) {
        let cp = self.consoleplayer;
        if self.stbar.faceback.is_none() {
            self.stbar.faceback = Some(if self.demo.playback { 0 } else { cp });
        }
        self.stbar.faceindex = 0;
        self.stbar.st_palette.set(-1);
        self.stbar.shown_palette.set(0);
        self.stbar.oldhealth = -1;
        self.stbar.oldweaponsowned = self.players[cp].weaponowned;
        self.stbar.keyboxes = [-1; 3];
        self.stbar.arms_old.set([-1; 6]);
    }

    /// Once per tic of a level (chapter 10 §1.4).
    pub fn st_ticker(&mut self) {
        self.stbar.randomnumber = self.rng.m_random();
        self.st_update_face();
        let cp = self.consoleplayer;
        let p = &self.players[cp];
        for i in 0..3 {
            let mut k = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                k = i as i32 + 3;
            }
            self.stbar.keyboxes[i] = k;
        }
        let mut frags = 0;
        for i in 0..MAXPLAYERS {
            if i != cp {
                frags += p.frags[i];
            } else {
                frags -= p.frags[i];
            }
        }
        self.stbar.fragscount = frags;
        self.stbar.oldhealth = self.players[cp].health;
    }

    fn st_update_face(&mut self) {
        let cp = self.consoleplayer;
        if self.stbar.priority < 10 && self.players[cp].health == 0 {
            self.stbar.priority = 9;
            self.stbar.faceindex = ST_DEADFACE;
            self.stbar.facecount = 1;
        }
        if self.stbar.priority < 9 && self.players[cp].bonuscount != 0 {
            let mut grin = false;
            for i in 0..NUMWEAPONS {
                if self.stbar.oldweaponsowned[i] != self.players[cp].weaponowned[i] {
                    grin = true;
                    self.stbar.oldweaponsowned[i] = self.players[cp].weaponowned[i];
                }
            }
            if grin {
                self.stbar.priority = 8;
                self.stbar.facecount = 70;
                self.stbar.faceindex = self.st_pain_offset() + ST_EVILGRINOFFSET;
            }
        }
        if self.stbar.priority < 8 {
            let p = &self.players[cp];
            if p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
                let att = p.attacker.unwrap();
                self.stbar.priority = 7;
                if p.health - self.stbar.oldhealth > 20 {
                    self.stbar.facecount = 35;
                    self.stbar.faceindex = self.st_pain_offset() + ST_OUCHOFFSET;
                } else if let Some(mo) = p.mo {
                    let (mx, my, ma) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].angle);
                    let bad = point_to_angle2(mx, my, self.mobjs[att].x, self.mobjs[att].y);
                    let (diff, turn_a) = if bad > ma {
                        let d = bad.wrapping_sub(ma);
                        (d, d > ANG180)
                    } else {
                        let d = ma.wrapping_sub(bad);
                        (d, d <= ANG180)
                    };
                    self.stbar.facecount = 35;
                    let base = self.st_pain_offset();
                    self.stbar.faceindex = if diff < ANG45 {
                        base + ST_RAMPAGEOFFSET
                    } else if turn_a {
                        base + ST_TURNOFFSET
                    } else {
                        base + ST_TURNOFFSET + 1
                    };
                }
            }
        }
        if self.stbar.priority < 7 && self.players[cp].damagecount != 0 {
            if self.players[cp].health - self.stbar.oldhealth > 20 {
                self.stbar.priority = 7;
                self.stbar.facecount = 35;
                self.stbar.faceindex = self.st_pain_offset() + ST_OUCHOFFSET;
            } else {
                self.stbar.priority = 6;
                self.stbar.facecount = 35;
                self.stbar.faceindex = self.st_pain_offset() + ST_RAMPAGEOFFSET;
            }
        }
        if self.stbar.priority < 6 {
            if self.players[cp].attackdown {
                if self.stbar.lastattackdown == -1 {
                    self.stbar.lastattackdown = 70;
                } else {
                    self.stbar.lastattackdown -= 1;
                    if self.stbar.lastattackdown == 0 {
                        self.stbar.priority = 5;
                        self.stbar.faceindex = self.st_pain_offset() + ST_RAMPAGEOFFSET;
                        self.stbar.facecount = 1;
                        self.stbar.lastattackdown = 1;
                    }
                }
            } else {
                self.stbar.lastattackdown = -1;
            }
        }
        if self.stbar.priority < 5
            && (self.players[cp].cheats & CF_GODMODE != 0 || self.players[cp].powers[PW_INVULNERABILITY] != 0)
        {
            self.stbar.priority = 4;
            self.stbar.faceindex = ST_GODFACE;
            self.stbar.facecount = 1;
        }
        if self.stbar.facecount == 0 {
            self.stbar.faceindex = self.st_pain_offset() + self.stbar.randomnumber % 3;
            self.stbar.facecount = 17;
            self.stbar.priority = 0;
        }
        self.stbar.facecount -= 1;
    }

    /// Cheats (chapter 01 §9) see every key going down in a level. Never uses the key up.
    pub fn st_responder(&mut self, ev: super::Event) -> bool {
        if let super::Event::KeyDown(k) = ev {
            let c = super::input::scancode_char(k).unwrap_or(0xff);
            self.cheat_key(c);
        }
        false
    }
}

/// A copyable value that drawing (shared between threads) may update.
#[derive(Debug, Default)]
pub struct SCell<T: Copy>(std::sync::Mutex<T>);

impl<T: Copy> SCell<T> {
    pub fn new(v: T) -> Self {
        SCell(std::sync::Mutex::new(v))
    }
    pub fn get(&self) -> T {
        *self.0.lock().unwrap()
    }
    pub fn set(&self, v: T) {
        *self.0.lock().unwrap() = v;
    }
}

impl<T: Copy> Clone for SCell<T> {
    fn clone(&self) -> Self {
        SCell::new(self.get())
    }
}
