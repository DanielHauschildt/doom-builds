//! Chapter 10 §1 — status bar (and the palette, §1.5).
use crate::defs::*;
use crate::fixed::point_to_angle2;
use crate::game::Game;
use crate::input::Event;
use crate::video::{draw_patch_buf, patch_header, SCREENWIDTH};

const ST_Y: i32 = 168;
const ST_HEIGHT: usize = 32;
const ST_FACESTRIDE: usize = 8;
const ST_GODFACE: usize = 40;
const ST_DEADFACE: usize = 41;
const ST_TURNOFFSET: usize = 3;
const ST_OUCHOFFSET: usize = 5;
const ST_EVILGRINOFFSET: usize = 6;
const ST_RAMPAGEOFFSET: usize = 7;
const ANG45: u32 = 0x2000_0000;
const ANG180: u32 = 0x8000_0000;

pub struct State {
    /// A complete drawing is due.
    pub firsttime: bool,
    pub statusbaron: bool,
    pub faceindex: usize,
    /// Time left of the face.
    pub facecount: i32,
    /// Rank of the face (0..9).
    pub priority: i32,
    /// Fire count; -1 = none.
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    pub randomnumber: i32,
    /// Palette number set last; -1 = forgotten.
    pub palette: i32,
    /// The empty bar (320 × 32).
    pub bg: Vec<u8>,
    pub old_arms: [i32; 6],
    pub old_face: i32,
    pub old_keys: [i32; 3],
    pub last_automap: bool,
    /// Local player's number at program start (for `stfb`n).
    pub start_consoleplayer: usize,
}

impl Default for State {
    fn default() -> State {
        State {
            firsttime: true, statusbaron: true, faceindex: 0, facecount: 0, priority: 0, lastattackdown: -1,
            oldhealth: -1, oldweaponsowned: [false; NUMWEAPONS], keyboxes: [-1; 3], fragscount: 0, randomnumber: 0,
            palette: -1, bg: vec![0; SCREENWIDTH * ST_HEIGHT], old_arms: [-1; 6], old_face: -1, old_keys: [-1; 3],
            last_automap: false, start_consoleplayer: 0,
        }
    }
}

fn face_name(i: usize) -> String {
    if i == ST_GODFACE { return "STFGOD0".into(); }
    if i == ST_DEADFACE { return "STFDEAD0".into(); }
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

impl Game {
    /// Once at program start.
    pub fn st_init(&mut self) {
        self.ui.st.start_consoleplayer = self.consoleplayer;
    }

    /// The local player's body was created (chapter 10 §1.4, §1.5).
    pub fn st_start(&mut self) {
        self.video.palette = 0;
        let cp = self.consoleplayer;
        let s = &mut self.ui.st;
        s.firsttime = true;
        s.statusbaron = true;
        s.faceindex = 0;
        s.palette = -1;
        s.oldhealth = -1;
        s.oldweaponsowned = self.players[cp].weaponowned;
        s.keyboxes = [-1; 3];
        s.old_arms = [-1; 6];
        s.old_face = -1;
        s.old_keys = [-1; 3];
    }

    /// The end of a level: palette 0, the number is forgotten (§1.5).
    pub fn st_level_end(&mut self) {
        self.video.palette = 0;
        self.ui.st.palette = -1;
    }

    /// Kept for the event path of the original (automap notifications); the automap opening is detected in
    /// `st_drawer` instead.
    pub fn st_responder(&mut self, _ev: &Event) -> bool { false }

    fn st_pain_offset(&self) -> usize {
        let h = self.players[self.consoleplayer].health.min(100);
        (ST_FACESTRIDE as i32 * (((100 - h) * 5) / 101)).clamp(0, 32) as usize
    }

    /// Once per tic of a level (§1.4).
    pub fn st_ticker(&mut self) {
        self.ui.st.randomnumber = self.m_random();
        let cp = self.consoleplayer;
        // keys
        for i in 0..3 {
            let p = &self.players[cp];
            let mut k = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] { k = i as i32 + 3; }
            self.ui.st.keyboxes[i] = k;
        }
        self.st_update_face();
        let mut frags = 0;
        for i in 0..MAXPLAYERS {
            if i != cp { frags += self.players[cp].frags[i]; } else { frags -= self.players[cp].frags[i]; }
        }
        self.ui.st.fragscount = frags;
        self.ui.st.oldhealth = self.players[cp].health;
    }

    fn st_update_face(&mut self) {
        let cp = self.consoleplayer;
        let pain = self.st_pain_offset();
        let health = self.players[cp].health;
        if self.ui.st.priority < 10 && health == 0 {
            let s = &mut self.ui.st;
            s.priority = 9;
            s.faceindex = ST_DEADFACE;
            s.facecount = 1;
        }
        if self.ui.st.priority < 9 && self.players[cp].bonuscount != 0 {
            let mut grin = false;
            for i in 0..NUMWEAPONS {
                if self.ui.st.oldweaponsowned[i] != self.players[cp].weaponowned[i] {
                    grin = true;
                    self.ui.st.oldweaponsowned[i] = self.players[cp].weaponowned[i];
                }
            }
            if grin {
                let s = &mut self.ui.st;
                s.priority = 8;
                s.facecount = 70;
                s.faceindex = pain + ST_EVILGRINOFFSET;
            }
        }
        let p = &self.players[cp];
        if self.ui.st.priority < 8 && p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
            let much = health - self.ui.st.oldhealth > 20;
            let idx = if much {
                pain + ST_OUCHOFFSET
            } else {
                let mo = &self.mobjs[p.mo.unwrap()];
                let at = &self.mobjs[p.attacker.unwrap()];
                let bad = point_to_angle2(mo.x, mo.y, at.x, at.y);
                let (diff, i) = if bad > mo.angle {
                    let d = bad.wrapping_sub(mo.angle);
                    (d, d > ANG180)
                } else {
                    let d = mo.angle.wrapping_sub(bad);
                    (d, d <= ANG180)
                };
                if diff < ANG45 { pain + ST_RAMPAGEOFFSET } else if i { pain + ST_TURNOFFSET } else { pain + ST_TURNOFFSET + 1 }
            };
            let s = &mut self.ui.st;
            s.priority = 7;
            s.facecount = 35;
            s.faceindex = idx;
        }
        let p = &self.players[cp];
        if self.ui.st.priority < 7 && p.damagecount != 0 {
            let much = health - self.ui.st.oldhealth > 20;
            let s = &mut self.ui.st;
            if much {
                s.priority = 7;
                s.faceindex = pain + ST_OUCHOFFSET;
            } else {
                s.priority = 6;
                s.faceindex = pain + ST_RAMPAGEOFFSET;
            }
            s.facecount = 35;
        }
        let attackdown = self.players[cp].attackdown;
        if self.ui.st.priority < 6 {
            let s = &mut self.ui.st;
            if attackdown {
                if s.lastattackdown == -1 {
                    s.lastattackdown = 70;
                } else {
                    s.lastattackdown -= 1;
                    if s.lastattackdown == 0 {
                        s.priority = 5;
                        s.faceindex = pain + ST_RAMPAGEOFFSET;
                        s.facecount = 1;
                        s.lastattackdown = 1;
                    }
                }
            } else {
                s.lastattackdown = -1;
            }
        }
        let p = &self.players[cp];
        if self.ui.st.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            let s = &mut self.ui.st;
            s.priority = 4;
            s.faceindex = ST_GODFACE;
            s.facecount = 1;
        }
        let s = &mut self.ui.st;
        if s.facecount == 0 {
            s.faceindex = pain + (s.randomnumber % 3) as usize;
            s.facecount = 17;
            s.priority = 0;
        }
        s.facecount -= 1;
    }

    /// §1.5
    fn st_do_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt { cnt = bzc; }
        }
        let palette = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if palette != self.ui.st.palette {
            self.ui.st.palette = palette;
            self.video.palette = palette.clamp(0, 13) as usize;
        }
    }

    /// Draws the status bar. `fullscreen` = the view is full-screen; `refresh` = a complete drawing is asked for (§1.2).
    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        // Opening the automap asks for a complete drawing (§1.2).
        if self.automapactive && !self.ui.st.last_automap { self.ui.st.firsttime = true; }
        self.ui.st.last_automap = self.automapactive;
        self.ui.st.statusbaron = !fullscreen || self.automapactive;
        self.ui.st.firsttime = self.ui.st.firsttime || refresh;
        self.st_do_palette();
        if self.ui.st.firsttime {
            self.ui.st.firsttime = false;
            self.st_refresh_background();
            self.st_draw_widgets(true);
        } else {
            self.st_draw_widgets(false);
        }
    }

    fn st_refresh_background(&mut self) {
        if !self.ui.st.statusbaron { return; }
        let mut bg = std::mem::take(&mut self.ui.st.bg);
        if let Some(l) = self.wad.check_num("STBAR") {
            draw_patch_buf(&mut bg, 0, 0, &self.wad.lump(l), false);
        } else {
            draw_patch_buf(&mut bg, 0, 0, &self.wad.lump_name("STMBARL"), false);
            draw_patch_buf(&mut bg, 104, 0, &self.wad.lump_name("STMBARR"), false);
        }
        if self.netgame {
            let name = format!("STFB{}", self.ui.st.start_consoleplayer);
            draw_patch_buf(&mut bg, 143, 0, &self.wad.lump_name(&name), false);
        }
        let off = ST_Y as usize * SCREENWIDTH;
        self.video.screen[off..off + bg.len()].copy_from_slice(&bg);
        self.ui.st.bg = bg;
    }

    /// Copies a rectangle of the empty bar to the screen (screen coordinates).
    fn st_copy_bg(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for row in y.max(ST_Y)..(y + h).min(200) {
            let by = (row - ST_Y) as usize;
            for col in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
                self.video.screen[row as usize * SCREENWIDTH + col as usize] = self.ui.st.bg[by * SCREENWIDTH + col as usize];
            }
        }
    }

    /// Restores the field of a graphic (its rectangle moved by its offsets) from the empty bar.
    fn st_restore_field(&mut self, x: i32, y: i32, name: &str) {
        let (w, h, lo, to) = patch_header(&self.wad.lump_name(name));
        self.st_copy_bg(x - lo, y - to, w, h);
    }

    /// §1.3: a right-aligned number. `big` = `sttnum`, else `stysnum`.
    fn st_draw_num(&mut self, x: i32, y: i32, value: i32, digits: i32, big: bool) {
        let pre = if big { "STTNUM" } else { "STYSNUM" };
        let (w, h, _, _) = patch_header(&self.wad.lump_name(&format!("{}0", pre)));
        let mut num = value;
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 { num = -9; } else if digits == 3 && num < -99 { num = -99; }
            num = -num;
        }
        self.st_copy_bg(x - digits * w, y, w * digits, h);
        if num == 1994 { return; }
        let mut x = x;
        if num == 0 { self.draw_patch_name(x - w, y, &format!("{}0", pre)); }
        let mut n = digits;
        while num != 0 && n > 0 {
            n -= 1;
            x -= w;
            self.draw_patch_name(x, y, &format!("{}{}", pre, num % 10));
            num /= 10;
        }
        if neg && self.wad.check_num("STTMINUS").is_some() {
            self.draw_patch_name(x - 8, y, "STTMINUS");
        }
    }

    fn st_draw_widgets(&mut self, refresh: bool) {
        let on = self.ui.st.statusbaron;
        let dm = self.deathmatch != 0;
        let armson = on && !dm;
        let fragson = dm && on;
        let cp = self.consoleplayer;
        if !on {
            // Nothing is drawn; multi-icons keep their old state.
            return;
        }
        let p = self.players[cp].clone();
        // ready ammo
        let at = self.weaponinfo[p.readyweapon.min(NUMWEAPONS - 1)].ammo;
        let ready = if at == AM_NOAMMO || at < 0 || at as usize >= NUMAMMO { 1994 } else { p.ammo[at as usize] };
        self.st_draw_num(44, 171, ready, 3, true);
        const AMMOY: [i32; 4] = [173, 179, 191, 185];
        for i in 0..4 {
            self.st_draw_num(288, AMMOY[i], p.ammo[i], 3, false);
            self.st_draw_num(314, AMMOY[i], p.maxammo[i], 3, false);
        }
        if refresh { self.draw_patch_name(90, 171, "STTPRCNT"); }
        self.st_draw_num(90, 171, p.health, 3, true);
        if refresh { self.draw_patch_name(221, 171, "STTPRCNT"); }
        self.st_draw_num(221, 171, p.armorpoints, 3, true);
        // arms panel
        if refresh && !dm { self.draw_patch_name(104, 168, "STARMS"); }
        // weapon numbers
        if armson {
            for i in 0..6 {
                let v = p.weaponowned[i + 1] as i32;
                let old = self.ui.st.old_arms[i];
                if old != v || refresh {
                    let name = |v: i32| if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                    let x = 111 + (i as i32 % 3) * 12;
                    let y = 172 + (i as i32 / 3) * 10;
                    if old != -1 { self.st_restore_field(x, y, &name(old)); }
                    self.draw_patch_name(x, y, &name(v));
                    self.ui.st.old_arms[i] = v;
                }
            }
        }
        // face
        let f = self.ui.st.faceindex as i32;
        if self.ui.st.old_face != f || refresh {
            let old = self.ui.st.old_face;
            if old != -1 { self.st_restore_field(143, 168, &face_name(old as usize)); }
            self.draw_patch_name(143, 168, &face_name(f as usize));
            self.ui.st.old_face = f;
        }
        // keys
        for i in 0..3 {
            let k = self.ui.st.keyboxes[i];
            let old = self.ui.st.old_keys[i];
            if (old != k || refresh) && k != -1 {
                let y = 171 + i as i32 * 10;
                if old != -1 { self.st_restore_field(239, y, &format!("STKEYS{}", old)); }
                self.draw_patch_name(239, y, &format!("STKEYS{}", k));
                self.ui.st.old_keys[i] = k;
            }
        }
        if fragson {
            let fr = self.ui.st.fragscount;
            self.st_draw_num(138, 171, fr, 2, true);
        }
    }
}
