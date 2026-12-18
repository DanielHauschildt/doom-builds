//! Status bar (chapter 10 §1) with the paint changes, and the palette choice (§1.5).
use super::gfx::*;
use crate::game::fixed::point_to_angle2;
use crate::game::*;

#[derive(Default)]
pub struct StatusBar {
    pub face: String,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32, // -1 = none
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    /// which body we last saw (body id, serial, level start tic)
    pub body: Option<(MobjId, u32, i32)>,
}

impl StatusBar {
    pub fn new() -> StatusBar {
        StatusBar { face: "STFST00".into(), lastattackdown: -1, oldhealth: -1, ..Default::default() }
    }

    fn pain(h: i32) -> i32 {
        let h = h.min(100);
        ((100 - h) * 5 / 101).clamp(0, 4)
    }

    /// The local player's body was created.
    pub fn body_created(&mut self, g: &Game) {
        let p = &g.players[g.consoleplayer];
        self.face = "STFST00".into();
        self.oldhealth = -1;
        self.oldweaponsowned = p.weaponowned;
    }

    /// Once per level tic (§1.4).
    pub fn tick(&mut self, g: &mut Game) {
        let cp = g.consoleplayer;
        // body created?
        if let Some(mo) = g.players[cp].mo {
            let key = (mo, g.mobjs.get(mo as usize).map(|m| m.serial).unwrap_or(0), g.levelstarttic);
            if self.body != Some(key) {
                self.body = Some(key);
                self.body_created(g);
            }
        }
        let rnd = g.rng.m_random();
        let p = g.players[cp].clone();
        let pl = Self::pain(p.health);
        if self.priority < 10 && p.health == 0 {
            self.priority = 9;
            self.face = "STFDEAD0".into();
            self.facecount = 1;
        }
        if self.priority < 9 && p.bonuscount != 0 {
            let mut doevil = false;
            for i in 0..9 {
                if self.oldweaponsowned[i] != p.weaponowned[i] {
                    doevil = true;
                    self.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if doevil {
                self.priority = 8;
                self.facecount = 70;
                self.face = format!("STFEVL{}", pl);
            }
        }
        let attacker = p.attacker.filter(|&a| (a as usize) < g.mobjs.len() && Some(a) != p.mo);
        if self.priority < 8 && p.damagecount != 0 && attacker.is_some() && p.mo.is_some() {
            self.priority = 7;
            if p.health - self.oldhealth > 20 {
                self.face = format!("STFOUCH{}", pl);
            } else {
                let mo = g.mo(p.mo.unwrap());
                let a = g.mo(attacker.unwrap());
                let bad = point_to_angle2(mo.x, mo.y, a.x, a.y);
                let (diff, i) = if bad > mo.angle {
                    let d = bad.wrapping_sub(mo.angle);
                    (d, d > ANG180)
                } else {
                    let d = mo.angle.wrapping_sub(bad);
                    (d, d <= ANG180)
                };
                self.face = if diff < ANG45 {
                    format!("STFKILL{}", pl)
                } else if i {
                    format!("STFTR{}0", pl)
                } else {
                    format!("STFTL{}0", pl)
                };
            }
            self.facecount = 35;
        }
        if self.priority < 7 && p.damagecount != 0 {
            if p.health - self.oldhealth > 20 {
                self.priority = 7;
                self.face = format!("STFOUCH{}", pl);
            } else {
                self.priority = 6;
                self.face = format!("STFKILL{}", pl);
            }
            self.facecount = 35;
        }
        if self.priority < 6 {
            if p.attackdown {
                if self.lastattackdown == -1 {
                    self.lastattackdown = 70;
                } else {
                    self.lastattackdown -= 1;
                    if self.lastattackdown == 0 {
                        self.priority = 5;
                        self.face = format!("STFKILL{}", pl);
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
            self.face = "STFGOD0".into();
            self.facecount = 1;
        }
        if self.facecount == 0 {
            self.face = format!("STFST{}{}", pl, rnd % 3);
            self.facecount = 17;
            self.priority = 0;
        }
        self.facecount -= 1;
        self.oldhealth = p.health;
    }

    /// Palette number (§1.5).
    pub fn palette(g: &Game) -> usize {
        let p = &g.players[g.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bz = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bz > cnt {
                cnt = bz;
            }
        }
        if cnt != 0 {
            (((cnt + 7) >> 3).min(7) + 1) as usize
        } else if p.bonuscount != 0 {
            (((p.bonuscount + 7) >> 3).min(3) + 9) as usize
        } else if p.powers[PW_IRONFEET] > 4 * 32 || (p.powers[PW_IRONFEET] & 8) != 0 {
            13
        } else {
            0
        }
    }

    /// Right-aligned number (§1.3).
    fn num(cv: &mut Canvas, g: &Game, x: i32, y: i32, mut n: i32, digits: i32, prefix: &str) {
        let Some(d0) = lump(g, &format!("{}0", prefix)) else { return };
        let w = patch_w(d0);
        if n == 1994 {
            return;
        }
        let neg = n < 0;
        if neg {
            if digits == 2 && n < -9 {
                n = -9;
            } else if digits == 3 && n < -99 {
                n = -99;
            }
            n = -n;
        }
        let mut x = x;
        if n == 0 {
            cv.patch(x - w, y, d0);
            x -= w;
        }
        let mut left = digits;
        while n != 0 && left > 0 {
            x -= w;
            if let Some(p) = lump(g, &format!("{}{}", prefix, n % 10)) {
                cv.patch(x, y, p);
            }
            n /= 10;
            left -= 1;
        }
        if neg {
            if let Some(m) = lump(g, "STTMINUS") {
                cv.patch(x - 8, y, m);
            }
        }
    }

    /// Complete drawing of the bar (§1.2).
    pub fn draw(&self, cv: &mut Canvas, g: &Game) {
        let cp = g.consoleplayer;
        let p = &g.players[cp];
        if let Some(b) = lump(g, "STBAR") {
            cv.patch(0, 168, b);
        } else {
            cv.named(g, 0, 168, "STMBARL");
            cv.named(g, 104, 168, "STMBARR");
        }
        if g.netgame {
            cv.named(g, 143, 168, &format!("STFB{}", cp));
        }
        // ammo: the tank in paint, for every weapon
        if g.variant_on {
            Self::num(cv, g, 44, 171, p.ammo[AM_CLIP], 3, "STTNUM");
        } else {
            let a = g.weaponinfo.get(p.readyweapon).map(|w| w.ammo).unwrap_or(AM_NOAMMO);
            if a < 4 {
                Self::num(cv, g, 44, 171, p.ammo[a], 3, "STTNUM");
            }
        }
        cv.named(g, 90, 171, "STTPRCNT");
        Self::num(cv, g, 90, 171, p.health, 3, "STTNUM");
        if g.deathmatch == 0 {
            cv.named(g, 104, 168, "STARMS");
            for i in 0..6 {
                let x = 111 + (i % 3) * 12;
                let y = 172 + (i / 3) * 10;
                let owned = p.weaponowned[i as usize + 1];
                let name = if owned { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                cv.named(g, x, y, &name);
            }
        } else {
            let mut f = 0;
            for i in 0..MAXPLAYERS {
                if i != cp {
                    f += p.frags[i];
                } else {
                    f -= p.frags[i];
                }
            }
            Self::num(cv, g, 138, 171, f, 2, "STTNUM");
        }
        cv.named(g, 143, 168, &self.face);
        cv.named(g, 221, 171, "STTPRCNT");
        Self::num(cv, g, 221, 171, p.armorpoints, 3, "STTNUM");
        for i in 0..3 {
            let k = if p.cards[i + 3] {
                Some(i + 3)
            } else if p.cards[i] {
                Some(i)
            } else {
                None
            };
            if let Some(k) = k {
                cv.named(g, 239, 171 + 10 * i as i32, &format!("STKEYS{}", k));
            }
        }
        for (row, a) in [AM_CLIP, AM_SHELL, AM_MISL, AM_CELL].iter().enumerate() {
            let y = 173 + 6 * row as i32;
            Self::num(cv, g, 288, y, p.ammo[*a], 3, "STYSNUM");
            Self::num(cv, g, 314, y, p.maxammo[*a], 3, "STYSNUM");
        }
    }
}
