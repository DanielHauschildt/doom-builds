//! Status bar (chapter 10 §1)
use crate::data::*;
use crate::game::*;
use crate::video::*;

pub struct StatusBar {
    // face
    face: String,
    time: i32,
    rank: i32,
    fire: i32,
    oldhealth: i32,
    oldweapons: [bool; 9],
    // values taken once per tic
    keys: [i32; 3],
    frags: i32,
    // what is on the screen
    pub first: bool,
    oldarms: [i32; 6],
    oldface: String,
    oldkeys: [i32; 3],
    /// the empty bar, 320 x 32
    bg: Vec<u8>,
    pub palnum: i32,
}
impl StatusBar {
    pub fn new() -> StatusBar {
        StatusBar {
            face: "STFST01".into(),
            time: 0,
            rank: 0,
            fire: -1,
            oldhealth: -1,
            oldweapons: [false; 9],
            keys: [-1; 3],
            frags: 0,
            first: true,
            oldarms: [-1; 6],
            oldface: String::new(),
            oldkeys: [-1; 3],
            bg: vec![0; 64000],
            palnum: -1,
        }
    }
}
fn restore(scr: &mut [u8], bg: &[u8], x: i32, y: i32, w: i32, h: i32) {
    for r in y.max(168)..(y + h).min(200) {
        let o = r as usize * 320;
        let (a, b) = (o + x.max(0) as usize, o + (x + w).clamp(0, 320) as usize);
        if a < b {
            scr[a..b].copy_from_slice(&bg[a..b]);
        }
    }
}
impl Game {
    /// the local player's body is created
    pub fn st_start(&mut self) {
        let p = &self.players[self.consoleplayer];
        let s = &mut self.st;
        s.first = true;
        s.face = "STFST00".into();
        s.oldhealth = -1;
        s.oldweapons = p.owned;
        s.keys = [-1; 3];
        s.oldarms = [-1; 6];
        s.oldface.clear();
        s.oldkeys = [-1; 3];
        s.palnum = -1;
        self.v.pal = 0;
    }
    fn pain(&self) -> i32 {
        (100 - self.players[self.consoleplayer].health.min(100)) * 5 / 101
    }
    /// Once per tic (§1.4)
    pub fn st_ticker(&mut self) {
        let rnd = self.mrandom();
        let c = self.consoleplayer;
        let pain = self.pain();
        let p = &self.players[c];
        for i in 0..3 {
            self.st.keys[i] = if p.cards[i + 3] {
                i as i32 + 3
            } else if p.cards[i] {
                i as i32
            } else {
                -1
            };
        }
        self.st.frags = (0..4).map(|i| if i == c { -p.frags[i] } else { p.frags[i] }).sum();
        let s = &mut self.st;
        if s.rank < 10 && p.health == 0 {
            s.rank = 9;
            s.face = "STFDEAD0".into();
            s.time = 1;
        }
        if s.rank < 9 && p.bonuscount != 0 && s.oldweapons != p.owned {
            s.oldweapons = p.owned;
            s.rank = 8;
            s.time = 70;
            s.face = format!("STFEVL{pain}");
        }
        let risen = p.health - s.oldhealth > 20;
        if s.rank < 8 && p.damagecount != 0 && p.attacker >= 0 && p.attacker != p.mo {
            s.rank = 7;
            s.time = 35;
            if risen {
                s.face = format!("STFOUCH{pain}");
            } else {
                let (m, a) = (&self.mobjs[p.mo as usize], &self.mobjs[p.attacker as usize]);
                let b = angle_to(m.x, m.y, a.x, a.y);
                let (d, turned_a) = if b > m.angle {
                    let d = b.wrapping_sub(m.angle);
                    (d, d > ANG180)
                } else {
                    let d = m.angle.wrapping_sub(b);
                    (d, d <= ANG180)
                };
                s.face = if d < ANG45 {
                    format!("STFKILL{pain}")
                } else if turned_a {
                    format!("STFTR{pain}0")
                } else {
                    format!("STFTL{pain}0")
                };
            }
        }
        if s.rank < 7 && p.damagecount != 0 {
            s.time = 35;
            if risen {
                s.rank = 7;
                s.face = format!("STFOUCH{pain}");
            } else {
                s.rank = 6;
                s.face = format!("STFKILL{pain}");
            }
        }
        if s.rank < 6 {
            if p.attackdown {
                if s.fire == -1 {
                    s.fire = 70;
                } else {
                    s.fire -= 1;
                    if s.fire == 0 {
                        s.rank = 5;
                        s.time = 1;
                        s.fire = 1;
                        s.face = format!("STFKILL{pain}");
                    }
                }
            } else {
                s.fire = -1;
            }
        }
        if s.rank < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVUL] != 0) {
            s.rank = 4;
            s.face = "STFGOD0".into();
            s.time = 1;
        }
        if s.time == 0 {
            s.face = format!("STFST{pain}{}", rnd % 3);
            s.time = 17;
            s.rank = 0;
        }
        s.time -= 1;
        s.oldhealth = p.health;
    }

    fn st_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut red = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            red = red.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let n = if red != 0 {
            ((red + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 128 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if n != self.st.palnum {
            self.st.palnum = n;
            self.v.pal = n.clamp(0, 13) as usize;
        }
    }
    fn st_num(&mut self, x: i32, y: i32, digits: i32, val: i32, font: &str) {
        let (w, h, ..) = self.pic_dim(&format!("{font}0"));
        restore(&mut self.v.scr, &self.st.bg, x - digits * w, y, digits * w, h);
        if val == 1994 {
            return;
        }
        let neg = val < 0;
        let mut v = val;
        if neg {
            v = -match digits {
                2 => v.max(-9),
                3 => v.max(-99),
                _ => v,
            };
        }
        let (mut x, mut n) = (x, digits);
        if v == 0 {
            self.draw(&format!("{font}0"), x - w, y);
        }
        while v != 0 && n > 0 {
            x -= w;
            self.draw(&format!("{font}{}", v % 10), x, y);
            v /= 10;
            n -= 1;
        }
        if neg && self.wad.check("STTMINUS").is_some() {
            self.draw("STTMINUS", x - 8, y);
        }
    }
    fn st_restore_pic(&mut self, name: &str, x: i32, y: i32) {
        let (w, h, l, t) = self.pic_dim(name);
        restore(&mut self.v.scr, &self.st.bg, x - l, y - t, w, h);
    }
    pub fn st_draw(&mut self, fullscreen: bool, redraw: bool) {
        let on = !fullscreen || self.am.active;
        let full = self.st.first || redraw;
        self.st_palette();
        self.st.first = false;
        if !on {
            return;
        }
        let dm = self.deathmatch != 0;
        if full {
            let mut bg = std::mem::take(&mut self.st.bg);
            if self.wad.check("STBAR").is_some() {
                patch(&mut bg, self.wad.get("STBAR"), 0, 168, false);
            } else {
                patch(&mut bg, self.wad.get("STMBARL"), 0, 168, false);
                patch(&mut bg, self.wad.get("STMBARR"), 104, 168, false);
            }
            if self.netgame {
                patch(&mut bg, self.wad.get(&format!("STFB{}", self.bar_player)), 143, 168, false);
            }
            self.v.scr[168 * 320..].copy_from_slice(&bg[168 * 320..]);
            self.st.bg = bg;
        }
        let p = self.players[self.consoleplayer].clone();
        let a = self.d.weapons[p.ready as usize].ammo;
        let ammo = if (0..4).contains(&a) { p.ammo[a as usize] } else { 1994 };
        self.st_num(44, 171, 3, ammo, "STTNUM");
        for (i, y) in [173, 179, 191, 185].into_iter().enumerate() {
            self.st_num(288, y, 3, p.ammo[i], "STYSNUM");
            self.st_num(314, y, 3, p.maxammo[i], "STYSNUM");
        }
        for (x, v) in [(90, p.health), (221, p.armor)] {
            if full {
                self.draw("STTPRCNT", x, 171);
            }
            self.st_num(x, 171, 3, v, "STTNUM");
        }
        if !dm {
            if full {
                self.draw("STARMS", 104, 168);
            }
            for i in 0..6 {
                let (x, y) = (111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10);
                let v = p.owned[i + 1] as i32;
                let o = self.st.oldarms[i];
                if o != v || full {
                    let name = |v: i32| format!("{}{}", if v != 0 { "STYSNUM" } else { "STGNUM" }, i + 2);
                    if o != -1 {
                        self.st_restore_pic(&name(o), x, y);
                    }
                    self.draw(&name(v), x, y);
                    self.st.oldarms[i] = v;
                }
            }
        }
        if full || self.st.oldface != self.st.face {
            let (o, f) = (self.st.oldface.clone(), self.st.face.clone());
            if !o.is_empty() {
                self.st_restore_pic(&o, 143, 168);
            }
            self.draw(&f, 143, 168);
            self.st.oldface = f;
        }
        for i in 0..3 {
            let (v, o) = (self.st.keys[i], self.st.oldkeys[i]);
            if (v != o || full) && v != -1 {
                let y = 171 + 10 * i as i32;
                if o != -1 {
                    self.st_restore_pic(&format!("STKEYS{o}"), 239, y);
                }
                self.draw(&format!("STKEYS{v}"), 239, y);
                self.st.oldkeys[i] = v;
            }
        }
        if dm {
            self.st_num(138, 171, 2, self.st.frags, "STTNUM");
        }
    }
}
