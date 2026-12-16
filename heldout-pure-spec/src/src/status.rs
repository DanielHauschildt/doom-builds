//! Status bar, face and palettes (spec chapter 10 section 1).
use crate::display::blit;
use crate::fixed::*;
use crate::game::*;

pub struct Status {
    firsttime: bool,
    stopped: bool,
    baron: bool,
    palette: i32,
    face: i32,
    facecount: i32,
    priority: i32,
    lastattack: i32,
    oldhealth: i32,
    oldweapons: [bool; 9],
    keys: [i32; 3],
    frags: i32,
    back: Vec<u8>,
    oldarms: [i32; 6],
    oldface: i32,
    oldkeys: [i32; 3],
    /// number of the local player when the program started
    pub startplayer: usize,
}

impl Default for Status {
    fn default() -> Status {
        Status {
            firsttime: true, stopped: true, baron: true, palette: -1, face: 0, facecount: 0, priority: 0, lastattack: -1,
            oldhealth: -1, oldweapons: [false; 9], keys: [-1; 3], frags: 0, back: vec![0; 64000], oldarms: [-1; 6],
            oldface: -1, oldkeys: [-1; 3], startplayer: 0,
        }
    }
}

const GOD: i32 = 40;
const DEAD: i32 = 41;

fn face_name(f: i32) -> String {
    match f {
        GOD => "STFGOD0".into(),
        DEAD => "STFDEAD0".into(),
        _ => {
            let p = f / 8;
            match f % 8 {
                k @ 0..=2 => format!("STFST{}{}", p, k),
                3 => format!("STFTR{}0", p),
                4 => format!("STFTL{}0", p),
                5 => format!("STFOUCH{}", p),
                6 => format!("STFEVL{}", p),
                _ => format!("STFKILL{}", p),
            }
        }
    }
}

impl Game {
    pub fn st_level_end(&mut self) {
        if !self.st.stopped {
            self.palette = 0;
            self.st.stopped = true;
        }
    }
    /// The local player's body was created.
    pub fn st_start(&mut self) {
        self.st_level_end();
        let w = self.players[self.consoleplayer].weaponowned;
        let s = &mut self.st;
        s.firsttime = true;
        s.baron = true;
        s.face = 0;
        s.palette = -1;
        s.oldhealth = -1;
        s.oldweapons = w;
        s.keys = [-1; 3];
        s.oldarms = [-1; 6];
        s.oldface = -1;
        s.oldkeys = [-1; 3];
        s.stopped = false;
    }
    pub fn st_redraw(&mut self) {
        self.st.firsttime = true;
    }

    pub fn st_ticker(&mut self) {
        let draw = self.mrnd();
        let pl = &self.players[self.consoleplayer];
        for i in 0..3 {
            self.st.keys[i] = if pl.cards[i + 3] { i as i32 + 3 } else if pl.cards[i] { i as i32 } else { -1 };
        }
        self.update_face(draw);
        let me = self.consoleplayer;
        let pl = &self.players[me];
        self.st.frags = (0..4).map(|i| if i == me { -pl.frags[i] } else { pl.frags[i] }).sum();
        self.st.oldhealth = pl.health;
    }

    fn update_face(&mut self, draw: i32) {
        let pl = &self.players[self.consoleplayer];
        let s = &mut self.st;
        let pain = 8 * ((100 - pl.health.min(100)) * 5 / 101);
        if s.priority < 10 && pl.health == 0 {
            s.priority = 9;
            s.face = DEAD;
            s.facecount = 1;
        }
        if s.priority < 9 && pl.bonuscount != 0 && s.oldweapons != pl.weaponowned {
            s.oldweapons = pl.weaponowned;
            s.priority = 8;
            s.facecount = 70;
            s.face = pain + 6;
        }
        if s.priority < 8 && pl.damagecount != 0 && pl.attacker.is_some() && pl.attacker != pl.mo {
            s.priority = 7;
            s.facecount = 35;
            if pl.health - s.oldhealth > 20 {
                s.face = pain + 5;
            } else {
                let (m, a) = (&self.mobjs[pl.mo.unwrap() as usize], &self.mobjs[pl.attacker.unwrap() as usize]);
                let bad = point_to_angle2(m.x, m.y, a.x, a.y);
                let (d, right) = if bad > m.angle {
                    let d = bad - m.angle;
                    (d, d > ANG180)
                } else {
                    let d = m.angle - bad;
                    (d, d <= ANG180)
                };
                s.face = pain + if d < ANG45 { 7 } else if right { 3 } else { 4 };
            }
        }
        if s.priority < 7 && pl.damagecount != 0 {
            s.facecount = 35;
            if pl.health - s.oldhealth > 20 {
                s.priority = 7;
                s.face = pain + 5;
            } else {
                s.priority = 6;
                s.face = pain + 7;
            }
        }
        if s.priority < 6 {
            if pl.attackdown {
                if s.lastattack == -1 {
                    s.lastattack = 70;
                } else {
                    s.lastattack -= 1;
                    if s.lastattack == 0 {
                        s.priority = 5;
                        s.facecount = 1;
                        s.face = pain + 7;
                        s.lastattack = 1;
                    }
                }
            } else {
                s.lastattack = -1;
            }
        }
        if s.priority < 5 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVUL] != 0) {
            s.priority = 4;
            s.face = GOD;
            s.facecount = 1;
        }
        if s.facecount == 0 {
            s.face = pain + draw % 3;
            s.facecount = 17;
            s.priority = 0;
        }
        s.facecount -= 1;
    }

    // ---- drawing ----
    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.st.baron = !fullscreen || self.am.active;
        self.st_palette();
        let refresh = self.st.firsttime || refresh;
        if refresh {
            self.st.firsttime = false;
            if self.st.baron {
                let mut b = std::mem::take(&mut self.st.back);
                match self.pic_opt("STBAR") {
                    Some(p) => blit(&mut b, 0, 168, &p, false),
                    None => {
                        let (l, r) = (self.pic("STMBARL"), self.pic("STMBARR"));
                        blit(&mut b, 0, 168, &l, false);
                        blit(&mut b, 104, 168, &r, false);
                    }
                }
                if self.netgame {
                    let p = self.pic(&format!("STFB{}", self.st.startplayer));
                    blit(&mut b, 143, 168, &p, false);
                }
                self.screen[168 * 320..].copy_from_slice(&b[168 * 320..]);
                self.st.back = b;
            }
        }
        if !self.st.baron {
            return;
        }
        let dm = self.deathmatch != 0;
        let pl = self.players[self.consoleplayer].clone();
        let am = self.weapons[pl.readyweapon].ammo;
        let ready = if (0..4).contains(&am) { pl.ammo[am as usize] } else { 1994 };
        self.st_num(44, 171, 3, ready, true);
        for (i, y) in [(0, 173), (1, 179), (2, 191), (3, 185)] {
            self.st_num(288, y, 3, pl.ammo[i], false);
            self.st_num(314, y, 3, pl.maxammo[i], false);
        }
        if refresh {
            self.draw_name(90, 171, "STTPRCNT");
        }
        self.st_num(90, 171, 3, pl.health, true);
        if refresh {
            self.draw_name(221, 171, "STTPRCNT");
        }
        self.st_num(221, 171, 3, pl.armorpoints, true);
        if !dm {
            if refresh {
                self.draw_name(104, 168, "STARMS");
            }
            for i in 0..6usize {
                let v = pl.weaponowned[i + 1] as i32;
                let old = self.st.oldarms[i];
                if v != old || refresh {
                    let (x, y) = (111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10);
                    let name = |v: i32| format!("{}{}", if v != 0 { "STYSNUM" } else { "STGNUM" }, i + 2);
                    if old != -1 {
                        self.st_restore(x, y, &name(old));
                    }
                    self.draw_name(x, y, &name(v));
                    self.st.oldarms[i] = v;
                }
            }
        }
        let (f, old) = (self.st.face, self.st.oldface);
        if f != old || refresh {
            if old != -1 {
                self.st_restore(143, 168, &face_name(old));
            }
            self.draw_name(143, 168, &face_name(f));
            self.st.oldface = f;
        }
        for i in 0..3 {
            let (k, old) = (self.st.keys[i], self.st.oldkeys[i]);
            if (k != old || refresh) && k != -1 {
                let y = 171 + i as i32 * 10;
                if old != -1 {
                    self.st_restore(239, y, &format!("STKEYS{}", old));
                }
                self.draw_name(239, y, &format!("STKEYS{}", k));
                self.st.oldkeys[i] = k;
            }
        }
        if dm {
            self.st_num(138, 171, 2, self.st.frags, true);
        }
    }

    /// Brings the field of a graphic back from the empty bar.
    fn st_restore(&mut self, x: i32, y: i32, name: &str) {
        let p = self.pic(name);
        self.st_copy(x - p.left, y - p.top, p.width, p.height);
    }
    fn st_copy(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for r in y.max(168)..(y + h).min(200) {
            let a = (r * 320 + x.max(0)) as usize;
            let b = (r * 320 + (x + w).min(320)) as usize;
            self.screen[a..b].copy_from_slice(&self.st.back[a..b]);
        }
    }

    fn st_num(&mut self, x: i32, y: i32, digits: i32, num: i32, tall: bool) {
        let pre = if tall { "STTNUM" } else { "STYSNUM" };
        let zero = self.pic(&format!("{}0", pre));
        let (w, h) = (zero.width, zero.height);
        self.st_copy(x - digits * w, y, w * digits, h);
        if num == 1994 {
            return;
        }
        let neg = num < 0;
        let mut n = num;
        if neg {
            n = -match digits {
                2 => n.max(-9),
                _ => n.max(-99),
            };
        }
        let mut x = x;
        if n == 0 {
            self.draw_pic(x - w, y, &zero);
            return;
        }
        let mut left = digits;
        while n != 0 && left > 0 {
            x -= w;
            self.draw_name(x, y, &format!("{}{}", pre, n % 10));
            n /= 10;
            left -= 1;
        }
        if neg {
            if let Some(p) = self.pic_opt("STTMINUS") {
                self.draw_pic(x - 8, y, &p);
            }
        }
    }

    fn st_palette(&mut self) {
        let pl = &self.players[self.consoleplayer];
        let mut c = pl.damagecount;
        if pl.powers[PW_STRENGTH] != 0 {
            c = c.max(12 - (pl.powers[PW_STRENGTH] >> 6));
        }
        let p = if c != 0 {
            ((c + 7) >> 3).min(7) + 1
        } else if pl.bonuscount != 0 {
            ((pl.bonuscount + 7) >> 3).min(3) + 9
        } else if pl.powers[PW_IRONFEET] > 128 || pl.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if p != self.st.palette {
            self.st.palette = p;
            self.palette = p as usize;
        }
    }
}
