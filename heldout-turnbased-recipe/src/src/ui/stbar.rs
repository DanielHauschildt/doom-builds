//! Status bar (chapter 10 §1) and the colors of the picture (§1.5).

use super::gfx;
use crate::draw::video;
use crate::game::fixed::point_to_angle2;
use crate::game::*;

const ST_Y: i32 = 168;
const ANG45: u32 = 0x2000_0000;
const ANG180: u32 = 0x8000_0000;

// face offsets within one pain level
const ST_NUMSTRAIGHTFACES: i32 = 3;
const ST_TURNOFFSET: i32 = 3;
const ST_OUCHOFFSET: i32 = 5;
const ST_EVILGRINOFFSET: i32 = 6;
const ST_RAMPAGEOFFSET: i32 = 7;
const ST_FACESTRIDE: i32 = 8;
const ST_GODFACE: i32 = 40;
const ST_DEADFACE: i32 = 41;

/// A number field (STlib number).
#[derive(Clone, Copy)]
struct NumField {
    x: i32,
    y: i32,
    width: i32,
}

/// A graphic that changes (STlib multicon): remembers the graphic drawn last.
#[derive(Clone, Copy)]
struct MultIcon {
    x: i32,
    y: i32,
    oldinum: i32,
}

pub struct StatusBar {
    /// Empty bar (rows 168..199 used) in a full screen buffer.
    bg: Vec<u8>,
    pub firsttime: bool,
    statusbaron: bool,
    // face
    faceindex: i32,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    oldweaponsowned: [bool; NUMWEAPONS],
    pain_oldhealth: i32,
    pain_lastcalc: i32,
    randomnumber: i32,
    keyboxes: [i32; 3],
    fragscount: i32,
    // widgets
    arms: [MultIcon; 6],
    face: MultIcon,
    keys: [MultIcon; 3],
    armsbg_old: bool,
    /// The palette set last; -1 = forgotten.
    pub palette: i32,
    /// Number of the local player when the program started (face background in a network game).
    start_consoleplayer: usize,
    face_names: Vec<String>,
}

impl StatusBar {
    pub fn new(game: &Game) -> StatusBar {
        let mut face_names = Vec::new();
        for p in 0..5 {
            for s in 0..ST_NUMSTRAIGHTFACES {
                face_names.push(format!("STFST{}{}", p, s));
            }
            face_names.push(format!("STFTR{}0", p));
            face_names.push(format!("STFTL{}0", p));
            face_names.push(format!("STFOUCH{}", p));
            face_names.push(format!("STFEVL{}", p));
            face_names.push(format!("STFKILL{}", p));
        }
        face_names.push("STFGOD0".into());
        face_names.push("STFDEAD0".into());
        let mi = |x, y| MultIcon { x, y, oldinum: -1 };
        StatusBar {
            bg: video::new_screen(),
            firsttime: true,
            statusbaron: true,
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; NUMWEAPONS],
            pain_oldhealth: -1,
            pain_lastcalc: 0,
            randomnumber: 0,
            keyboxes: [-1; 3],
            fragscount: 0,
            arms: [mi(111, 172), mi(123, 172), mi(135, 172), mi(111, 182), mi(123, 182), mi(135, 182)],
            face: mi(143, 168),
            keys: [mi(239, 171), mi(239, 181), mi(239, 191)],
            armsbg_old: false,
            palette: -1,
            start_consoleplayer: game.consoleplayer,
            face_names,
        }
    }

    /// ST_Start: the local player's body was created.
    pub fn start(&mut self, game: &Game) {
        let p = &game.players[game.consoleplayer];
        self.firsttime = true;
        self.statusbaron = true;
        self.faceindex = 0;
        self.palette = -1;
        self.oldhealth = -1;
        self.oldweaponsowned = p.weaponowned;
        self.keyboxes = [-1; 3];
        for a in self.arms.iter_mut() {
            a.oldinum = -1;
        }
        self.face.oldinum = -1;
        for k in self.keys.iter_mut() {
            k.oldinum = -1;
        }
        self.armsbg_old = false;
    }

    fn calc_pain_offset(&mut self, game: &Game) -> i32 {
        let p = &game.players[game.consoleplayer];
        let health = if p.health > 100 { 100 } else { p.health };
        if health != self.pain_oldhealth {
            self.pain_lastcalc = ST_FACESTRIDE * (((100 - health) * 5) / 101);
            self.pain_oldhealth = health;
        }
        self.pain_lastcalc
    }

    /// ST_Ticker: once per tic of a level.
    pub fn ticker(&mut self, game: &mut Game) {
        self.randomnumber = game.rng.m_random();
        let c = game.consoleplayer;
        // keys
        for i in 0..3 {
            let p = &game.players[c];
            self.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.keyboxes[i] = i as i32 + 3;
            }
        }
        self.update_face(game);
        // frags
        let p = &game.players[c];
        self.fragscount = 0;
        for i in 0..MAXPLAYERS {
            if i != c {
                self.fragscount += p.frags[i];
            } else {
                self.fragscount -= p.frags[i];
            }
        }
        self.oldhealth = game.players[c].health;
    }

    fn update_face(&mut self, game: &Game) {
        let c = game.consoleplayer;
        let p = game.players[c].clone();
        if self.priority < 10 && p.health == 0 {
            self.priority = 9;
            self.faceindex = ST_DEADFACE;
            self.facecount = 1;
        }
        if self.priority < 9 && p.bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..NUMWEAPONS {
                if self.oldweaponsowned[i] != p.weaponowned[i] {
                    doevilgrin = true;
                    self.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if doevilgrin {
                self.priority = 8;
                self.facecount = 70;
                self.faceindex = self.calc_pain_offset(game) + ST_EVILGRINOFFSET;
            }
        }
        if self.priority < 8 && p.damagecount != 0 {
            if let (Some(att), Some(mo)) = (p.attacker, p.mo) {
                if att != mo && att < game.mobjs.len() {
                    self.priority = 7;
                    if p.health - self.oldhealth > 20 {
                        self.facecount = 35;
                        self.faceindex = self.calc_pain_offset(game) + ST_OUCHOFFSET;
                    } else {
                        let m = &game.mobjs[mo];
                        let a = &game.mobjs[att];
                        let badguyangle = point_to_angle2(m.x, m.y, a.x, a.y);
                        let (diffang, i) = if badguyangle > m.angle {
                            let d = badguyangle.wrapping_sub(m.angle);
                            (d, d > ANG180)
                        } else {
                            let d = m.angle.wrapping_sub(badguyangle);
                            (d, d <= ANG180)
                        };
                        self.facecount = 35;
                        self.faceindex = self.calc_pain_offset(game);
                        if diffang < ANG45 {
                            self.faceindex += ST_RAMPAGEOFFSET;
                        } else if i {
                            self.faceindex += ST_TURNOFFSET;
                        } else {
                            self.faceindex += ST_TURNOFFSET + 1;
                        }
                    }
                }
            }
        }
        if self.priority < 7 && p.damagecount != 0 {
            if p.health - self.oldhealth > 20 {
                self.priority = 7;
                self.facecount = 35;
                self.faceindex = self.calc_pain_offset(game) + ST_OUCHOFFSET;
            } else {
                self.priority = 6;
                self.facecount = 35;
                self.faceindex = self.calc_pain_offset(game) + ST_RAMPAGEOFFSET;
            }
        }
        if self.priority < 6 {
            if p.attackdown {
                if self.lastattackdown == -1 {
                    self.lastattackdown = 70;
                } else {
                    self.lastattackdown -= 1;
                    if self.lastattackdown == 0 {
                        self.priority = 5;
                        self.faceindex = self.calc_pain_offset(game) + ST_RAMPAGEOFFSET;
                        self.facecount = 1;
                        self.lastattackdown = 1;
                    }
                }
            } else {
                self.lastattackdown = -1;
            }
        }
        if self.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            self.priority = 4;
            self.faceindex = ST_GODFACE;
            self.facecount = 1;
        }
        if self.facecount == 0 {
            self.faceindex = self.calc_pain_offset(game) + self.randomnumber % 3;
            self.facecount = 17;
            self.priority = 0;
        }
        self.facecount -= 1;
    }

    /// The palette for this picture (§1.5): Some(n) if it has to be set.
    pub fn palette_stuff(&mut self, game: &Game) -> Option<usize> {
        let p = &game.players[game.consoleplayer];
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
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if palette != self.palette {
            self.palette = palette;
            return Some(palette as usize);
        }
        None
    }

    /// ST_Drawer.
    pub fn drawer(&mut self, game: &Game, screen: &mut [u8], fullscreen: bool, refresh: bool, automapactive: bool) {
        self.statusbaron = !fullscreen || automapactive;
        self.firsttime = self.firsttime || refresh;
        if self.firsttime {
            self.firsttime = false;
            if self.statusbaron {
                self.refresh_background(game);
                gfx::copy_rect(&self.bg, screen, 0, ST_Y, 320, 32);
            }
            self.draw_widgets(game, screen, true);
        } else {
            self.draw_widgets(game, screen, false);
        }
    }

    fn refresh_background(&mut self, game: &Game) {
        if gfx::exists(game, "STBAR") {
            gfx::draw(&mut self.bg, game, 0, ST_Y, "STBAR");
        } else {
            gfx::draw(&mut self.bg, game, 0, ST_Y, "STMBARL");
            gfx::draw(&mut self.bg, game, 104, ST_Y, "STMBARR");
        }
        if game.netgame {
            gfx::draw(&mut self.bg, game, 143, ST_Y, &format!("STFB{}", self.start_consoleplayer));
        }
    }

    fn draw_num(&self, game: &Game, screen: &mut [u8], f: NumField, num: i32, big: bool) {
        let prefix = if big { "STTNUM" } else { "STYSNUM" };
        let p0 = gfx::info(game, &format!("{}0", prefix));
        let (w, h) = (p0.width, p0.height);
        let mut numdigits = f.width;
        let mut num = num;
        let neg = num < 0;
        if neg {
            if numdigits == 2 && num < -9 {
                num = -9;
            } else if numdigits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let mut x = f.x - numdigits * w;
        gfx::copy_rect(&self.bg, screen, x, f.y, w * numdigits, h);
        if num == 1994 {
            return;
        }
        x = f.x;
        if num == 0 {
            gfx::draw(screen, game, x - w, f.y, &format!("{}0", prefix));
        }
        while num != 0 && numdigits > 0 {
            numdigits -= 1;
            x -= w;
            gfx::draw(screen, game, x, f.y, &format!("{}{}", prefix, num % 10));
            num /= 10;
        }
        if neg {
            gfx::draw_opt(screen, game, x - 8, f.y, "STTMINUS");
        }
    }

    fn update_mult_icon(&self, game: &Game, screen: &mut [u8], mi: &mut MultIcon, inum: i32, on: bool, refresh: bool, name: &dyn Fn(i32) -> String) {
        if on && (mi.oldinum != inum || refresh) && inum != -1 {
            if mi.oldinum != -1 {
                let pi = gfx::info(game, &name(mi.oldinum));
                let x = mi.x - pi.leftoffset;
                let y = mi.y - pi.topoffset;
                if y - ST_Y < 0 {
                    fatal("updateMultIcon: y - ST_Y < 0");
                }
                gfx::copy_rect(&self.bg, screen, x, y, pi.width, pi.height);
            }
            gfx::draw(screen, game, mi.x, mi.y, &name(inum));
            mi.oldinum = inum;
        }
    }

    fn draw_widgets(&mut self, game: &Game, screen: &mut [u8], refresh: bool) {
        let p = &game.players[game.consoleplayer];
        let on = self.statusbaron;
        let armson = on && game.deathmatch == 0;
        let fragson = game.deathmatch != 0 && on;
        if on {
            let ammotype = game.info.weapons[p.readyweapon.clamp(0, 8) as usize].ammo;
            let ready = if ammotype == AM_NOAMMO || !(0..4).contains(&ammotype) { 1994 } else { p.ammo[ammotype as usize] };
            self.draw_num(game, screen, NumField { x: 44, y: 171, width: 3 }, ready, true);
            let ys = [173, 179, 191, 185];
            for i in 0..4 {
                self.draw_num(game, screen, NumField { x: 288, y: ys[i], width: 3 }, p.ammo[i], false);
                self.draw_num(game, screen, NumField { x: 314, y: ys[i], width: 3 }, p.maxammo[i], false);
            }
            if refresh {
                gfx::draw(screen, game, 90, 171, "STTPRCNT");
            }
            self.draw_num(game, screen, NumField { x: 90, y: 171, width: 3 }, p.health, true);
            if refresh {
                gfx::draw(screen, game, 221, 171, "STTPRCNT");
            }
            self.draw_num(game, screen, NumField { x: 221, y: 171, width: 3 }, p.armorpoints, true);
            // arms panel (binary icon)
            let notdm = game.deathmatch == 0;
            if self.armsbg_old != notdm || refresh {
                if notdm {
                    gfx::draw(screen, game, 104, 168, "STARMS");
                } else {
                    let pi = gfx::info(game, "STARMS");
                    gfx::copy_rect(&self.bg, screen, 104 - pi.leftoffset, 168 - pi.topoffset, pi.width, pi.height);
                }
                self.armsbg_old = notdm;
            }
        }
        for i in 0..6 {
            let mut mi = self.arms[i];
            let owned = p.weaponowned[i + 1] as i32;
            let n = i as i32 + 2;
            self.update_mult_icon(game, screen, &mut mi, owned, armson, refresh, &|v| if v != 0 { format!("STYSNUM{}", n) } else { format!("STGNUM{}", n) });
            self.arms[i] = mi;
        }
        let mut mi = self.face;
        let names = self.face_names.clone();
        self.update_mult_icon(game, screen, &mut mi, self.faceindex, on, refresh, &|v| names[v as usize].clone());
        self.face = mi;
        for i in 0..3 {
            let mut mi = self.keys[i];
            self.update_mult_icon(game, screen, &mut mi, self.keyboxes[i], on, refresh, &|v| format!("STKEYS{}", v));
            self.keys[i] = mi;
        }
        if fragson {
            self.draw_num(game, screen, NumField { x: 138, y: 171, width: 2 }, self.fragscount, true);
        }
    }
}
