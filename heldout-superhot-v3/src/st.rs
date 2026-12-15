//! Status bar and HUD messages (spec/10 10.1, 10.2).
use crate::game::Game;
use crate::math::*;
use crate::tables::*;
use crate::types::*;
use crate::video::{draw_patch, W};

pub struct St {
    pub firsttime: bool,
    statusbaron: bool,
    faceindex: i32,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    oldweapons: [bool; 9],
    keyboxes: [i32; 3],
    randomnumber: i32,
    pain: (i32, i32), // ST_calcPainOffset cache: (health, offset)
    pub palette: i32,
    fragscount: i32,
    // last drawn values of the icon widgets
    old_armsbg: bool,
    old_arms: [i32; 6],
    old_face: i32,
    old_keys: [i32; 3],
}

impl St {
    pub fn new() -> St {
        St {
            firsttime: true,
            statusbaron: true,
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweapons: [false; 9],
            keyboxes: [-1; 3],
            randomnumber: 0,
            pain: (-1, 0),
            palette: -1,
            fragscount: 0,
            old_armsbg: false,
            old_arms: [-1; 6],
            old_face: -1,
            old_keys: [-1; 3],
        }
    }
}

#[derive(Default)]
pub struct Hu {
    pub line: String,
    pub on: bool,
    pub counter: i32,
    nottobe: bool,
    pub force: bool,
}

fn face_name(i: i32) -> String {
    let (p, k) = (i / 8, i % 8);
    match (i, k) {
        (40, _) => "STFGOD0".into(),
        (41, _) => "STFDEAD0".into(),
        (_, 0..=2) => format!("STFST{p}{k}"),
        (_, 3) => format!("STFTR{p}0"),
        (_, 4) => format!("STFTL{p}0"),
        (_, 5) => format!("STFOUCH{p}"),
        (_, 6) => format!("STFEVL{p}"),
        _ => format!("STFKILL{p}"),
    }
}

impl Game {
    /// ST_Start (the console player was spawned)
    pub fn st_start(&mut self) {
        self.v.palette = 0;
        let s = &mut self.st;
        s.firsttime = true;
        s.statusbaron = true;
        s.faceindex = 0;
        s.palette = -1;
        s.oldhealth = -1;
        s.oldweapons = self.players[self.consoleplayer].weaponowned;
        s.keyboxes = [-1; 3];
        s.old_armsbg = false;
        s.old_arms = [-1; 6];
        s.old_face = -1;
        s.old_keys = [-1; 3];
    }

    fn st_pain_offset(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        if h != self.st.pain.0 {
            self.st.pain = (h, 8 * (((100 - h) * 5) / 101));
        }
        self.st.pain.1
    }

    pub fn st_ticker(&mut self) {
        self.st.randomnumber = self.m_random();
        let pn = self.consoleplayer;
        for i in 0..3 {
            let c = &self.players[pn].cards;
            self.st.keyboxes[i] = if c[i + 3] {
                i as i32 + 3
            } else if c[i] {
                i as i32
            } else {
                -1
            };
        }
        self.st_update_face();
        let f = &self.players[pn].frags;
        self.st.fragscount = (0..4).map(|i| if i != pn { f[i] } else { -f[i] }).sum();
        self.st.oldhealth = self.players[pn].health;
    }

    fn st_update_face(&mut self) {
        let pn = self.consoleplayer;
        let pain = self.st_pain_offset();
        let p = &self.players[pn];
        let s = &mut self.st;
        if s.priority < 10 && p.health == 0 {
            s.priority = 9;
            s.faceindex = 41;
            s.facecount = 1;
        }
        if s.priority < 9 && p.bonuscount != 0 && s.oldweapons != p.weaponowned {
            s.oldweapons = p.weaponowned;
            s.priority = 8;
            s.facecount = 70;
            s.faceindex = pain + 6;
        }
        if s.priority < 8 && p.damagecount != 0 && p.attacker != NIL && p.attacker != p.mo {
            s.priority = 7;
            s.facecount = 35;
            if p.health - s.oldhealth > 20 {
                s.faceindex = pain + 5;
            } else {
                let (mo, at) = (&self.mo[p.mo], &self.mo[p.attacker]);
                let bad = point_to_angle2(mo.x, mo.y, at.x, at.y);
                let (diff, right) = if bad > mo.angle {
                    let d = bad - mo.angle;
                    (d, d > ANG180)
                } else {
                    let d = mo.angle - bad;
                    (d, d <= ANG180)
                };
                s.faceindex = pain + if diff < ANG45 { 7 } else if right { 3 } else { 4 };
            }
        }
        if s.priority < 7 && p.damagecount != 0 {
            s.facecount = 35;
            if p.health - s.oldhealth > 20 {
                s.priority = 7;
                s.faceindex = pain + 5;
            } else {
                s.priority = 6;
                s.faceindex = pain + 7;
            }
        }
        if s.priority < 6 {
            if p.attackdown {
                if s.lastattackdown == -1 {
                    s.lastattackdown = 70;
                } else {
                    s.lastattackdown -= 1;
                    if s.lastattackdown == 0 {
                        s.priority = 5;
                        s.faceindex = pain + 7;
                        s.facecount = 1;
                        s.lastattackdown = 1;
                    }
                }
            } else {
                s.lastattackdown = -1;
            }
        }
        if s.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            s.priority = 4;
            s.faceindex = 40;
            s.facecount = 1;
        }
        if s.facecount == 0 {
            s.faceindex = pain + s.randomnumber % 3;
            s.facecount = 17;
            s.priority = 0;
        }
        s.facecount -= 1;
    }

    fn st_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            cnt = cnt.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let suit = p.powers[PW_IRONFEET];
        let pal = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if suit > 4 * 32 || suit & 8 != 0 {
            13
        } else {
            0
        };
        if pal != self.st.palette {
            self.st.palette = pal;
            self.v.palette = pal as usize;
        }
    }

    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.st.statusbaron = !fullscreen || self.am.active;
        self.st.firsttime |= refresh;
        self.st_palette();
        let r = self.st.firsttime;
        if !self.st.statusbaron {
            self.st.firsttime = false;
            return;
        }
        if r {
            self.st.firsttime = false;
            draw_patch(&mut self.v.bar, self.wad.get("STBAR"), 0, 0, false);
            if self.netgame {
                // the number was chosen at startup, always player 0 (spec/10 10.1.2)
                draw_patch(&mut self.v.bar, self.wad.get("STFB0"), 143, 0, false);
            }
            let o = (168 * W) as usize;
            let Self { v, .. } = self;
            v.screen[o..].copy_from_slice(&v.bar);
        }
        let p = self.players[self.consoleplayer].clone();
        let ammo = WEAPONINFO[p.readyweapon].ammo;
        self.st_num(44, 171, if ammo < 4 { p.ammo[ammo] } else { 1994 }, 3, "STTNUM");
        for (i, y) in [(0, 173), (1, 179), (2, 191), (3, 185)] {
            self.st_num(288, y, p.ammo[i], 3, "STYSNUM");
            self.st_num(314, y, p.maxammo[i], 3, "STYSNUM");
        }
        for (x, n) in [(90, p.health), (221, p.armorpoints)] {
            if r {
                self.patch(x, 171, "STTPRCNT");
            }
            self.st_num(x, 171, n, 3, "STTNUM");
        }
        if self.deathmatch == 0 {
            if !self.st.old_armsbg || r {
                self.patch(104, 168, "STARMS");
                self.st.old_armsbg = true;
            }
            for i in 0..6 {
                let name = |v: i32| if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                let v = p.weaponowned[i + 1] as i32;
                let old = self.st.old_arms[i];
                self.st_icon(111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, v, old, r, &name);
                self.st.old_arms[i] = v;
            }
        }
        let f = self.st.faceindex;
        self.st_icon(143, 168, f, self.st.old_face, r, &face_name);
        self.st.old_face = f;
        for i in 0..3 {
            let k = self.st.keyboxes[i];
            self.st_icon(239, 171 + 10 * i as i32, k, self.st.old_keys[i], r, &|k| format!("STKEYS{k}"));
            if k != -1 {
                self.st.old_keys[i] = k;
            }
        }
        if self.deathmatch != 0 {
            self.st_num(138, 171, self.st.fragscount, 2, "STTNUM");
        }
    }

    /// STlib_updateMultIcon
    fn st_icon(&mut self, x: i32, y: i32, v: i32, old: i32, refresh: bool, name: &dyn Fn(i32) -> String) {
        if (v == old && !refresh) || v == -1 {
            return;
        }
        if old != -1 {
            let i = self.pinfo(&name(old));
            self.bar_erase(x - i.left, y - i.top, i.w, i.h);
        }
        self.patch(x, y, &name(v));
    }

    /// STlib_drawNum
    fn st_num(&mut self, x: i32, y: i32, num: i32, width: i32, font: &str) {
        let i = self.pinfo(&format!("{font}0"));
        let neg = num < 0;
        let mut n = num;
        if neg {
            n = -n.max(if width == 2 { -9 } else { -99 });
        }
        self.bar_erase(x - width * i.w, y, width * i.w, i.h);
        if n == 1994 {
            return;
        }
        let mut x = x;
        if n == 0 {
            self.patch(x - i.w, y, &format!("{font}0"));
        }
        let mut width = width;
        while n != 0 && width > 0 {
            width -= 1;
            x -= i.w;
            self.patch(x, y, &format!("{font}{}", n % 10));
            n /= 10;
        }
        if neg {
            self.patch(x - 8, y, "STTMINUS");
        }
    }

    // ---- HUD messages ------------------------------------------------------

    pub fn hu_start(&mut self) {
        self.hu.on = false;
        self.hu.force = false;
        self.hu.nottobe = false;
        self.hu.line.clear();
    }

    pub fn hu_ticker(&mut self) {
        let h = &mut self.hu;
        if h.counter != 0 {
            h.counter -= 1;
            if h.counter == 0 {
                h.on = false;
                h.nottobe = false;
            }
        }
        if self.menu.show_messages || h.force {
            let p = &mut self.players[self.consoleplayer];
            if p.message.is_some() && (!h.nottobe || h.force) {
                h.line = p.message.take().unwrap().chars().take(80).collect();
                h.on = true;
                h.counter = 140;
                h.nottobe = h.force;
                h.force = false;
            }
        }
    }

    pub fn hu_drawer(&mut self) {
        if self.hu.on {
            let l = self.hu.line.clone();
            self.draw_text_line(0, 0, &l, false);
        }
        if self.am.active {
            let key = if self.mode == GameMode::Commercial {
                format!("HUSTR_{}", self.gamemap)
            } else {
                format!("HUSTR_E{}M{}", self.gameepisode, self.gamemap)
            };
            let t = self.strings.get(key.as_str()).cloned().unwrap_or_default();
            let y = 167 - self.pinfo("STCFN033").h;
            self.draw_text_line(0, y, &t, false);
        }
    }
}
