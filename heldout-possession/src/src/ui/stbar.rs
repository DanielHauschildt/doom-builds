//! §1 Status bar: parts, complete and partial drawing, numbers, the face, palette. VARIANT §8 health/ammo fields.
use crate::fixed::*;
use crate::game::*;
use crate::ui::gfx::*;
use crate::video::{Video, SCREENWIDTH};
use crate::wad::Wad;

const ST_Y: i32 = 168;
const FACESTRIDE: i32 = 8;
const TURNOFFSET: i32 = 3;
const OUCHOFFSET: i32 = 5;
const EVILGRINOFFSET: i32 = 6;
const RAMPAGEOFFSET: i32 = 7;
const GODFACE: i32 = 40;
const DEADFACE: i32 = 41;

pub struct StatusBar {
    /// the empty bar (BG screen), 320×200, rows 0..32 used
    bg: Vec<u8>,
    pub firsttime: bool,
    pub statusbaron: bool,
    // face
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub randomnumber: i32,
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    pub notdeathmatch: bool,
    pub palette: i32,
    // widget memories
    arms_old: [i32; 6],
    face_old: i32,
    keys_old: [i32; 3],
    armsbg_old: bool,
    /// player number for the face background (consoleplayer when the program started)
    pub faceback: usize,
}

fn face_name(i: i32) -> String {
    if i == GODFACE {
        return "STFGOD0".into();
    }
    if i == DEADFACE {
        return "STFDEAD0".into();
    }
    let (p, k) = (i / FACESTRIDE, i % FACESTRIDE);
    match k {
        0..=2 => format!("STFST{p}{k}"),
        3 => format!("STFTR{p}0"),
        4 => format!("STFTL{p}0"),
        5 => format!("STFOUCH{p}"),
        6 => format!("STFEVL{p}"),
        _ => format!("STFKILL{p}"),
    }
}
fn key_name(i: i32) -> String {
    format!("STKEYS{i}")
}
fn arms_name(i: usize, owned: bool) -> String {
    format!("{}{}", if owned { "STYSNUM" } else { "STGNUM" }, i + 2)
}

impl StatusBar {
    pub fn new(faceback: usize) -> Self {
        StatusBar {
            bg: vec![0; SCREENWIDTH * 200],
            firsttime: true,
            statusbaron: true,
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; NUMWEAPONS],
            randomnumber: 0,
            keyboxes: [-1; 3],
            fragscount: 0,
            notdeathmatch: true,
            palette: -1,
            arms_old: [-1; 6],
            face_old: -1,
            keys_old: [-1; 3],
            armsbg_old: true,
            faceback,
        }
    }

    /// ST_Start: the local player's body was created.
    pub fn start(&mut self, w: &World) {
        let p = &w.players[w.opts.consoleplayer];
        self.firsttime = true;
        self.statusbaron = true;
        self.faceindex = 0;
        self.palette = -1;
        self.oldhealth = -1;
        self.oldweaponsowned = p.weaponowned;
        self.keyboxes = [-1; 3];
        self.arms_old = [-1; 6];
        self.face_old = -1;
        self.keys_old = [-1; 3];
        self.armsbg_old = true;
    }

    fn pain_offset(health: i32) -> i32 {
        let h = health.min(100);
        FACESTRIDE * (((100 - h) * 5) / 101)
    }

    /// ST_Ticker (§1.4), once per level tic.
    pub fn ticker(&mut self, w: &mut World) {
        self.randomnumber = w.rng.m_random();
        let cp = w.opts.consoleplayer;
        let p = &w.players[cp];
        // keys
        for i in 0..3 {
            self.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.keyboxes[i] = i as i32 + 3;
            }
        }
        // face
        if self.priority < 10 && p.health == 0 {
            self.priority = 9;
            self.faceindex = DEADFACE;
            self.facecount = 1;
        }
        if self.priority < 9 && p.bonuscount != 0 {
            let mut grin = false;
            for i in 0..NUMWEAPONS {
                if self.oldweaponsowned[i] != p.weaponowned[i] {
                    grin = true;
                    self.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if grin {
                self.priority = 8;
                self.facecount = 70;
                self.faceindex = Self::pain_offset(p.health) + EVILGRINOFFSET;
            }
        }
        if self.priority < 8 && p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
            self.priority = 7;
            if p.health - self.oldhealth > 20 {
                self.facecount = 35;
                self.faceindex = Self::pain_offset(p.health) + OUCHOFFSET;
            } else if let (Some(a), Some(m)) = (p.attacker, p.mo) {
                let (a, m) = (&w.mobjs[a], &w.mobjs[m]);
                let bad = point_to_angle2(m.x, m.y, a.x, a.y);
                let (diff, i) = if bad > m.angle {
                    let d = bad.wrapping_sub(m.angle);
                    (d, d > ANG180)
                } else {
                    let d = m.angle.wrapping_sub(bad);
                    (d, d <= ANG180)
                };
                self.facecount = 35;
                self.faceindex = Self::pain_offset(p.health);
                if diff < ANG45 {
                    self.faceindex += RAMPAGEOFFSET;
                } else if i {
                    self.faceindex += TURNOFFSET;
                } else {
                    self.faceindex += TURNOFFSET + 1;
                }
            }
        }
        if self.priority < 7 && p.damagecount != 0 {
            if p.health - self.oldhealth > 20 {
                self.priority = 7;
                self.facecount = 35;
                self.faceindex = Self::pain_offset(p.health) + OUCHOFFSET;
            } else {
                self.priority = 6;
                self.facecount = 35;
                self.faceindex = Self::pain_offset(p.health) + RAMPAGEOFFSET;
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
                        self.faceindex = Self::pain_offset(p.health) + RAMPAGEOFFSET;
                        self.facecount = 1;
                        self.lastattackdown = 1;
                    }
                }
            } else {
                self.lastattackdown = -1;
            }
        }
        if self.priority < 5 && ((p.cheats & CF_GODMODE) != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            self.priority = 4;
            self.faceindex = GODFACE;
            self.facecount = 1;
        }
        if self.facecount == 0 {
            self.faceindex = Self::pain_offset(p.health) + self.randomnumber % 3;
            self.facecount = 17;
            self.priority = 0;
        }
        self.facecount -= 1;
        // frags
        self.notdeathmatch = w.opts.deathmatch == 0;
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if i != cp {
                f += p.frags[i];
            } else {
                f -= p.frags[i];
            }
        }
        self.fragscount = f;
        self.oldhealth = p.health;
    }

    /// §1.5: palette of the picture.
    pub fn palette_stuff(&mut self, w: &World, v: &mut Video) {
        let p = &w.players[w.opts.consoleplayer];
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
        if pal != self.palette {
            self.palette = pal;
            v.palette = pal as usize;
        }
    }

    /// ST_Drawer: `fullscreen` = view of 200 rows; `refresh` = complete drawing asked for.
    pub fn drawer(&mut self, w: &World, wad: &Wad, v: &mut Video, fullscreen: bool, automap: bool, refresh: bool) {
        self.statusbaron = !fullscreen || automap;
        self.firsttime = self.firsttime || refresh;
        self.palette_stuff(w, v);
        if self.firsttime {
            self.firsttime = false;
            if self.statusbaron {
                self.bg.iter_mut().for_each(|b| *b = 0);
                match pic_opt(wad, "STBAR") {
                    Some(p) => draw_buf(&mut self.bg, 0, 0, p),
                    None => {
                        draw_buf(&mut self.bg, 0, 0, pic(wad, "STMBARL"));
                        draw_buf(&mut self.bg, 104, 0, pic(wad, "STMBARR"));
                    }
                }
                if w.opts.netgame {
                    draw_buf(&mut self.bg, 143, 0, pic(wad, &format!("STFB{}", self.faceback)));
                }
                self.copy_bg(v, 0, 0, 320, 32);
            }
            self.draw_widgets(w, wad, v, true);
        } else {
            self.draw_widgets(w, wad, v, false);
        }
    }

    /// Copy a rectangle of the empty bar (y relative to the bar) onto screen 0 at row y + 168.
    fn copy_bg(&self, v: &mut Video, x: i32, y: i32, wdt: i32, h: i32) {
        if x < 0 || y < 0 || wdt <= 0 || h <= 0 || x + wdt > 320 || y + h > 32 {
            return;
        }
        for r in y..y + h {
            let o = r as usize * SCREENWIDTH + x as usize;
            let d = (r + ST_Y) as usize * SCREENWIDTH + x as usize;
            v.screens[0][d..d + wdt as usize].copy_from_slice(&self.bg[o..o + wdt as usize]);
        }
    }

    /// STlib_drawNum (§1.3) with large (`STTNUM`) or small (`STYSNUM`) digits.
    fn draw_num(&self, wad: &Wad, v: &mut Video, x: i32, y: i32, digits: i32, num: i32, small: bool) {
        let dn = |d: i32| pic(wad, &format!("{}{}", if small { "STYSNUM" } else { "STTNUM" }, d));
        let p0 = dn(0);
        let (w, h) = (width(p0), height(p0));
        let mut num = num;
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 {
                num = -9;
            } else if digits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let x0 = x - digits * w;
        self.copy_bg(v, x0, y - ST_Y, w * digits, h);
        if num == 1994 {
            return;
        }
        let mut x = x;
        if num == 0 {
            v.draw_patch(0, x - w, y, p0);
        }
        let mut nd = digits;
        while num != 0 && nd > 0 {
            nd -= 1;
            x -= w;
            v.draw_patch(0, x, y, dn(num % 10));
            num /= 10;
        }
        if neg {
            if let Some(m) = pic_opt(wad, "STTMINUS") {
                v.draw_patch(0, x - 8, y, m);
            }
        }
    }

    /// STlib_updateMultIcon.
    fn multicon(&self, wad: &Wad, v: &mut Video, x: i32, y: i32, old: &mut i32, new: i32, name: &dyn Fn(i32) -> String, refresh: bool) {
        if (*old != new || refresh) && new != -1 {
            if *old != -1 {
                let op = pic(wad, &name(*old));
                let h = crate::video::patch_header(op);
                let (ox, oy) = (x - h.leftoffset, y - h.topoffset);
                self.copy_bg(v, ox, oy - ST_Y, h.width, h.height);
            }
            v.draw_patch(0, x, y, pic(wad, &name(new)));
            *old = new;
        }
    }

    fn draw_widgets(&mut self, w: &World, wad: &Wad, v: &mut Video, refresh: bool) {
        let p = &w.players[w.opts.consoleplayer];
        let on = self.statusbaron;
        let armson = on && w.opts.deathmatch == 0;
        let fragson = w.opts.deathmatch != 0 && on;
        if on {
            // ammo field: VARIANT §8 seconds of possession while there is a host
            let ammo = if p.host.is_some() {
                (p.possess_time + 34) / 35
            } else {
                let a = w.info.weapons[p.readyweapon].ammo;
                if a == AM_NOAMMO || a >= NUMAMMO { 1994 } else { p.ammo[a] }
            };
            self.draw_num(wad, v, 44, 171, 3, ammo, false);
            const AY: [i32; 4] = [173, 179, 191, 185];
            for i in 0..4 {
                self.draw_num(wad, v, 288, AY[i], 3, p.ammo[i], true);
                self.draw_num(wad, v, 314, AY[i], 3, p.maxammo[i], true);
            }
            let health = match p.host {
                Some(h) => w.mobjs[h].health,
                None => p.health,
            };
            if refresh {
                draw_name(v, wad, 90, 171, "STTPRCNT");
            }
            self.draw_num(wad, v, 90, 171, 3, health, false);
            if refresh {
                draw_name(v, wad, 221, 171, "STTPRCNT");
            }
            self.draw_num(wad, v, 221, 171, 3, p.armorpoints, false);
        }
        // arms panel (binicon: on = not deathmatch, value = bar on)
        if self.notdeathmatch && (self.armsbg_old != on || refresh) {
            if on {
                draw_name(v, wad, 104, 168, "STARMS");
            } else {
                let h = crate::video::patch_header(pic(wad, "STARMS"));
                self.copy_bg(v, 104 - h.leftoffset, 168 - h.topoffset - ST_Y, h.width, h.height);
            }
            self.armsbg_old = on;
        }
        if armson {
            for i in 0..6 {
                let mut old = self.arms_old[i];
                let x = 111 + (i as i32 % 3) * 12;
                let y = 172 + (i as i32 / 3) * 10;
                self.multicon(wad, v, x, y, &mut old, p.weaponowned[i + 1] as i32, &|o| arms_name(i, o != 0), refresh);
                self.arms_old[i] = old;
            }
        }
        if on {
            let mut old = self.face_old;
            self.multicon(wad, v, 143, 168, &mut old, self.faceindex, &face_name, refresh);
            self.face_old = old;
            for i in 0..3 {
                let mut old = self.keys_old[i];
                self.multicon(wad, v, 239, 171 + i as i32 * 10, &mut old, self.keyboxes[i], &key_name, refresh);
                self.keys_old[i] = old;
            }
        }
        if fragson {
            self.draw_num(wad, v, 138, 171, 2, self.fragscount, false);
        }
    }
}
