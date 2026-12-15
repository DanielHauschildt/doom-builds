//! Status bar (spec 10 §10.1).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::video::*;
use crate::wad::*;

const ST_Y: i32 = 168;
const NA: i32 = 1994;

pub struct StBar {
    // face logic
    oldhealth: i32,
    facecount: i32,
    pub faceindex: i32,
    priority: i32,
    lastattackdown: i32,
    pain_old: i32,
    pain_calc: i32,
    oldweapons: [bool; 9],
    randomnumber: i32,
    keyboxes: [i32; 3],
    // drawing
    pub firsttime: bool,
    palette: i32,
    oldarms: [i32; 6],
    oldface: i32,
    oldkeys: [i32; 3],
    oldarmsbg: bool,
}
impl Default for StBar {
    fn default() -> Self {
        StBar {
            oldhealth: -1, facecount: 0, faceindex: 0, priority: 0, lastattackdown: -1, pain_old: -1, pain_calc: 0,
            oldweapons: [false; 9], randomnumber: 0, keyboxes: [-1; 3], firsttime: true, palette: -1, oldarms: [-1; 6],
            oldface: -1, oldkeys: [-1; 3], oldarmsbg: false,
        }
    }
}

fn face_lump(i: i32) -> String {
    let p = i / 8;
    match i {
        40 => "STFGOD0".into(),
        41 => "STFDEAD0".into(),
        _ => match i % 8 {
            3 => format!("STFTR{}0", p),
            4 => format!("STFTL{}0", p),
            5 => format!("STFOUCH{}", p),
            6 => format!("STFEVL{}", p),
            7 => format!("STFKILL{}", p),
            k => format!("STFST{}{}", p, k),
        },
    }
}

impl Game {
    /// ST_Start + ST_initData + ST_createWidgets
    pub fn st_start(&mut self) {
        let owned = self.players[self.consoleplayer].weaponowned;
        let s = &mut self.st;
        s.firsttime = true;
        s.faceindex = 0;
        s.palette = -1;
        s.oldhealth = -1;
        s.oldweapons = owned;
        s.keyboxes = [-1; 3];
        s.oldarms = [-1; 6];
        s.oldface = -1;
        s.oldkeys = [-1; 3];
        s.oldarmsbg = false;
    }

    fn st_pain(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        if h != self.st.pain_old {
            self.st.pain_calc = 8 * (((100 - h) * 5) / 101);
            self.st.pain_old = h;
        }
        self.st.pain_calc
    }

    pub fn st_ticker(&mut self) {
        self.st.randomnumber = self.m_random();
        let p = &self.players[self.consoleplayer];
        for i in 0..3 {
            self.st.keyboxes[i] = if p.cards[i + 3] {
                i as i32 + 3
            } else if p.cards[i] {
                i as i32
            } else {
                -1
            };
        }
        self.st_update_face();
        self.st.oldhealth = self.players[self.consoleplayer].health;
    }

    fn st_update_face(&mut self) {
        let pain = self.st_pain(); // cached value, no side effects beyond the cache
        let p = &self.players[self.consoleplayer];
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
        let ouch = p.health - s.oldhealth > 20;
        if s.priority < 8 && p.damagecount != 0 && p.attacker != NIL && p.attacker != p.mo {
            s.priority = 7;
            s.facecount = 35;
            if ouch {
                s.faceindex = pain + 5;
            } else {
                let (m, a) = (&self.mo[p.mo], &self.mo[p.attacker]);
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
                        7
                    } else if right {
                        3
                    } else {
                        4
                    };
            }
        }
        if s.priority < 7 && p.damagecount != 0 {
            s.facecount = 35;
            if ouch {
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

    fn st_palette(&mut self, v: &mut Video) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            cnt = cnt.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let iron = p.powers[PW_IRONFEET];
        let pal = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if iron > 4 * 32 || iron & 8 != 0 {
            13
        } else {
            0
        };
        if pal != self.st.palette {
            self.st.palette = pal;
            v.palnum = pal as usize;
        }
    }

    /// ST_Drawer
    pub fn st_drawer(&mut self, v: &mut Video, fullscreen: bool, refresh: bool) {
        self.st.firsttime |= refresh;
        self.st_palette(v);
        if fullscreen && !self.automapactive {
            // the widgets are all disabled; a pending refresh only fills the background buffer
            if self.st.firsttime {
                self.st.firsttime = false;
                self.st_background(v);
            }
            return;
        }
        let refresh = std::mem::replace(&mut self.st.firsttime, false);
        if refresh {
            self.st_background(v);
            v.copy_rect(0, 0, 4, SW, 32, 0, ST_Y as usize, 0);
        }
        self.st_widgets(v, refresh);
    }

    fn st_background(&self, v: &mut Video) {
        v.named(self, 0, 0, 4, "STBAR");
        if self.netgame {
            v.named(self, 143, 0, 4, "STFB0");
        }
    }

    fn st_widgets(&mut self, v: &mut Video, refresh: bool) {
        let res = self.res.clone();
        let w = &res.wad;
        let p = self.players[self.consoleplayer].clone();
        let num = |v: &mut Video, x: i32, y: i32, n: i32, width: i32, tall: bool| {
            let font = if tall { "STTNUM" } else { "STYSNUM" };
            let d0 = w.lump(if tall { "STTNUM0" } else { "STYSNUM0" });
            let (dw, dh) = (i16le(d0, 0), i16le(d0, 2));
            let neg = n < 0;
            let mut n = match width {
                2 if n < -9 => -9,
                3 if n < -99 => -99,
                _ => n,
            }
            .abs();
            let left = x - width * dw;
            v.copy_rect(left as usize, (y - ST_Y) as usize, 4, (width * dw) as usize, dh as usize, left as usize, y as usize, 0);
            if n == NA {
                return;
            }
            let mut x = x;
            if n == 0 {
                v.patch(x - dw, y, 0, d0);
            }
            let mut k = width;
            while n != 0 && k > 0 {
                x -= dw;
                v.patch(x, y, 0, w.lump(&format!("{}{}", font, n % 10)));
                n /= 10;
                k -= 1;
            }
            if neg {
                v.patch(x - 8, y, 0, w.lump("STTMINUS"));
            }
        };
        let erase = |v: &mut Video, x: i32, y: i32, d: &[u8]| {
            let (x, y) = (x - i16le(d, 4), y - i16le(d, 6));
            if x >= 0 && y >= ST_Y && x + i16le(d, 0) <= 320 && y + i16le(d, 2) <= 200 {
                v.copy_rect(
                    x as usize, (y - ST_Y) as usize, 4, i16le(d, 0) as usize, i16le(d, 2) as usize, x as usize, y as usize, 0,
                );
            }
        };
        let icon = |v: &mut Video, x: i32, y: i32, new: i32, old: &mut i32, name: &dyn Fn(i32) -> String| {
            if (*old != new || refresh) && new != -1 {
                if *old != -1 {
                    erase(v, x, y, w.lump(&name(*old)));
                }
                v.patch(x, y, 0, w.lump(&name(new)));
                *old = new;
            }
        };
        let dm = self.deathmatch != 0;

        let a = WEAPONINFO[p.readyweapon as usize].ammo as usize;
        num(v, 44, 171, if a == AM_NOAMMO { NA } else { p.ammo[a] }, 3, true);
        for (i, y) in [(0usize, 173), (1, 179), (2, 191), (3, 185)] {
            num(v, 288, y, p.ammo[i], 3, false);
            num(v, 314, y, p.maxammo[i], 3, false);
        }
        for (x, n) in [(90, p.health), (221, p.armorpoints)] {
            if refresh {
                v.patch(x, 171, 0, w.lump("STTPRCNT"));
            }
            num(v, x, 171, n, 3, true);
        }
        let st = &mut self.st;
        if refresh || st.oldarmsbg == dm {
            let d = w.lump("STARMS");
            if dm {
                erase(v, 104, 168, d);
            } else {
                v.patch(104, 168, 0, d);
            }
            st.oldarmsbg = !dm;
        }
        if !dm {
            for i in 0..6 {
                let k = i as i32;
                icon(v, 111 + (k % 3) * 12, 172 + (k / 3) * 10, p.weaponowned[i + 1] as i32, &mut st.oldarms[i], &|o| {
                    format!("{}{}", if o != 0 { "STYSNUM" } else { "STGNUM" }, k + 2)
                });
            }
        }
        icon(v, 143, 168, st.faceindex, &mut st.oldface, &face_lump);
        for i in 0..3 {
            icon(v, 239, 171 + 10 * i as i32, st.keyboxes[i], &mut st.oldkeys[i], &|o| format!("STKEYS{}", o));
        }
        if dm {
            let c = self.consoleplayer;
            let f: i32 = (0..4).map(|i| if i == c { -p.frags[i] } else { p.frags[i] }).sum();
            num(v, 138, 171, f, 2, true);
        }
    }
}
