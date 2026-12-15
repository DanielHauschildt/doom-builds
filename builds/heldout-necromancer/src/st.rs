//! Status bar (spec ch10 §10.1), drawn incrementally like the original.
use crate::game::*;
use crate::math::*;
use crate::tables::WEAPONINFO;
use crate::video::{draw_patch, Patch, W};
use crate::wad::Wad;

const ST_Y: i32 = 168;
const NOTAPPLICABLE: i32 = 1994;

pub struct St {
    pub firsttime: bool,
    pub statusbaron: bool,
    faceindex: i32,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    oldweaponsowned: [bool; 9],
    /// palette last set, -1 = none
    palette: i32,
    randomnumber: i32,
    keyboxes: [i32; 3],
    // ST_calcPainOffset statics
    lastcalc: i32,
    painhealth: i32,
    // widget memory
    oldarms: [i32; 6],
    oldface: i32,
    oldkeys: [i32; 3],
    /// console player at startup (STFB patch)
    pub faceback: usize,
    pub cheats: crate::cheat::Cheats,
}

impl Default for St {
    fn default() -> Self {
        St {
            firsttime: true,
            statusbaron: true,
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; 9],
            palette: -1,
            randomnumber: 0,
            keyboxes: [-1; 3],
            lastcalc: 0,
            painhealth: -1,
            oldarms: [-1; 6],
            oldface: -1,
            oldkeys: [-1; 3],
            faceback: 0,
            cheats: Default::default(),
        }
    }
}

fn face_lump(i: i32) -> String {
    let p = i / 8;
    match i {
        40 => "STFGOD0".into(),
        41 => "STFDEAD0".into(),
        _ => match i % 8 {
            n @ 0..=2 => format!("STFST{p}{n}"),
            3 => format!("STFTR{p}0"),
            4 => format!("STFTL{p}0"),
            5 => format!("STFOUCH{p}"),
            6 => format!("STFEVL{p}"),
            _ => format!("STFKILL{p}"),
        },
    }
}

impl Game {
    /// ST_Start
    pub fn st_start(&mut self) {
        self.vid.palette = 0;
        let s = &mut self.st;
        s.firsttime = true;
        s.statusbaron = true;
        s.faceindex = 0;
        s.palette = -1;
        s.oldhealth = -1;
        s.oldweaponsowned = self.players[self.consoleplayer].weaponowned;
        s.keyboxes = [-1; 3];
        s.oldarms = [-1; 6];
        s.oldface = -1;
        s.oldkeys = [-1; 3];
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
        self.update_face();
        self.st.oldhealth = self.players[self.consoleplayer].health;
    }

    fn update_face(&mut self) {
        let p = &self.players[self.consoleplayer];
        let s = &mut self.st;
        let mut pain = || {
            let h = p.health.min(100);
            if h != s.painhealth {
                s.lastcalc = 8 * (((100 - h) * 5) / 101);
                s.painhealth = h;
            }
            s.lastcalc
        };
        if s.priority < 10 && p.health == 0 {
            s.priority = 9;
            s.faceindex = 41;
            s.facecount = 1;
        }
        if s.priority < 9 && p.bonuscount != 0 && s.oldweaponsowned != p.weaponowned {
            s.oldweaponsowned = p.weaponowned;
            s.priority = 8;
            s.facecount = 70;
            s.faceindex = pain() + 6;
        }
        if s.priority < 8 && p.damagecount != 0 && p.attacker != NIL && p.attacker != p.mo {
            s.priority = 7;
            s.facecount = 35;
            if p.health - s.oldhealth > 20 {
                s.faceindex = pain() + 5;
            } else {
                let (m, a) = (&self.mo[p.mo], &self.mo[p.attacker]);
                let bad = point_to_angle(m.x, m.y, a.x, a.y);
                let (diff, right) = if bad > m.angle {
                    (bad - m.angle, bad - m.angle > ANG180)
                } else {
                    (m.angle - bad, m.angle - bad <= ANG180)
                };
                s.faceindex = pain()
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
            if p.health - s.oldhealth > 20 {
                s.priority = 7;
                s.faceindex = pain() + 5;
            } else {
                s.priority = 6;
                s.faceindex = pain() + 7;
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
                        s.faceindex = pain() + 7;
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
            s.faceindex = pain() + s.randomnumber % 3;
            s.facecount = 17;
            s.priority = 0;
        }
        s.facecount -= 1;
    }

    /// ST_doPaletteStuff
    fn st_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            cnt = cnt.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let suit = p.powers[PW_IRONFEET];
        let pal = if cnt != 0 {
            if self.gameversion == EXE_CHEX {
                13
            } else {
                ((cnt + 7) >> 3).min(7) + 1
            }
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if suit > 4 * 32 || suit & 8 != 0 {
            13
        } else {
            0
        };
        if pal != self.st.palette {
            self.st.palette = pal;
            self.vid.palette = pal as usize;
        }
    }

    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.st.statusbaron = !fullscreen || self.am.active;
        self.st.firsttime |= refresh;
        self.st_palette();
        let refresh = std::mem::replace(&mut self.st.firsttime, false);
        if !self.st.statusbaron {
            return;
        }
        if refresh {
            self.vid.patch(&self.wad, "STBAR", 4, 0, 0);
            if self.netgame {
                self.vid.patch(&self.wad, &format!("STFB{}", self.st.faceback), 4, 143, 0);
            }
            let (a, b) = self.vid.screens.split_at_mut(4);
            let o = ST_Y as usize * W;
            a[0][o..o + 32 * W].copy_from_slice(&b[0][..32 * W]);
        }
        self.st_widgets(refresh);
    }

    fn st_widgets(&mut self, refresh: bool) {
        let p = &self.players[self.consoleplayer];
        let wad = &self.wad;
        let (a, b) = self.vid.screens.split_at_mut(4);
        let mut d = Bar { scr: &mut a[0], bg: &b[0], wad };
        let dm = self.deathmatch != 0;

        let ammo = WEAPONINFO[p.readyweapon as usize].ammo;
        let ready = if ammo < 4 { p.ammo[ammo] } else { NOTAPPLICABLE };
        d.num(44, 171, 3, "STTNUM", ready);
        for (k, i) in [0usize, 1, 2, 3].into_iter().enumerate() {
            let y = 173 + 6 * [0, 1, 3, 2][k];
            d.num(288, y, 3, "STYSNUM", p.ammo[i]);
            d.num(314, y, 3, "STYSNUM", p.maxammo[i]);
        }
        for (x, v) in [(90, p.health), (221, p.armorpoints)] {
            if refresh {
                d.draw("STTPRCNT", x, 171);
            }
            d.num(x, 171, 3, "STTNUM", v);
        }
        if refresh && !dm {
            d.draw("STARMS", 104, 168);
        }
        let s = &mut self.st;
        if !dm {
            for i in 0..6 {
                let owned = p.weaponowned[i + 1] as i32;
                let name = |o: i32| format!("{}{}", if o != 0 { "STYSNUM" } else { "STGNUM" }, i + 2);
                let (x, y) = (111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10);
                d.icon(x, y, &mut s.oldarms[i], owned, refresh, name);
            }
        }
        d.icon(143, 168, &mut s.oldface, s.faceindex, refresh, face_lump);
        for i in 0..3 {
            d.icon(239, 171 + 10 * i as i32, &mut s.oldkeys[i], s.keyboxes[i], refresh, |k| format!("STKEYS{k}"));
        }
        if dm {
            let me = self.consoleplayer;
            let frags: i32 = (0..4).map(|i| if i == me { -p.frags[i] } else { p.frags[i] }).sum();
            d.num(138, 171, 2, "STTNUM", frags);
        }
    }
}

struct Bar<'a> {
    scr: &'a mut [u8],
    bg: &'a [u8],
    wad: &'a Wad,
}

impl Bar<'_> {
    fn draw(&mut self, name: &str, x: i32, y: i32) {
        draw_patch(self.scr, self.wad.by_name(name), x, y, false);
    }
    fn erase(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for r in y..y + h {
            let o = (r * W as i32 + x) as usize;
            let b = ((r - ST_Y) * W as i32 + x) as usize;
            self.scr[o..o + w as usize].copy_from_slice(&self.bg[b..b + w as usize]);
        }
    }
    /// STlib_drawNum
    fn num(&mut self, x: i32, y: i32, mut width: i32, font: &str, mut num: i32) {
        let zero = Patch(self.wad.by_name(&format!("{font}0")));
        let (w, h) = (zero.width(), zero.height());
        let neg = num < 0;
        if neg {
            num = -num.max(if width == 2 { -9 } else { -99 });
        }
        self.erase(x - width * w, y, width * w, h);
        if num == NOTAPPLICABLE {
            return;
        }
        let mut cx = x;
        if num == 0 {
            self.draw(&format!("{font}0"), cx - w, y);
        }
        while num != 0 && width > 0 {
            width -= 1;
            cx -= w;
            self.draw(&format!("{font}{}", num % 10), cx, y);
            num /= 10;
        }
        if neg {
            self.draw("STTMINUS", cx - 8, y);
        }
    }
    /// STlib_updateMultIcon
    fn icon(&mut self, x: i32, y: i32, old: &mut i32, new: i32, refresh: bool, name: impl Fn(i32) -> String) {
        if (*old != new || refresh) && new != -1 {
            if *old != -1 {
                let p = Patch(self.wad.by_name(&name(*old)));
                self.erase(x - p.left(), y - p.top(), p.width(), p.height());
            }
            self.draw(&name(new), x, y);
            *old = new;
        }
    }
}
