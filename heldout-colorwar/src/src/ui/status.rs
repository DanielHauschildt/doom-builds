//! The status bar and the colors of the picture (chapter 10 §1).
use super::canvas::Canvas;
use crate::draw::gfx::{Gfx, Pic};
use crate::game::*;

pub struct Status {
    // the face
    pub face: String,
    left: i32,
    rank: i32,
    fire: Option<i32>,
    oldhealth: i32,
    oldowned: [bool; 9],
    // values of this tic
    keys: [i32; 3],
    frags: i32,
    // what is drawn now
    drawn_weapons: [i32; 6],
    drawn_face: String,
    drawn_keys: [i32; 3],
    /// the next picture needs everything
    pub full: bool,
    bar: Vec<u8>,
    /// number of the palette that was set last, -1 if forgotten
    pub palette: i32,
}

impl Default for Status {
    fn default() -> Self {
        Status {
            face: "STFST00".into(), left: 0, rank: 0, fire: None, oldhealth: -1, oldowned: [false; 9], keys: [-1; 3], frags: 0,
            drawn_weapons: [-1; 6], drawn_face: String::new(), drawn_keys: [-1; 3], full: true, bar: vec![0; 320 * 32], palette: -1,
        }
    }
}

impl Status {
    /// The local player's body was created.
    pub fn start(&mut self, g: &Game) {
        self.face = "STFST00".into();
        self.oldhealth = -1;
        self.oldowned = g.players[g.consoleplayer].owned;
        self.keys = [-1; 3];
        self.drawn_weapons = [-1; 6];
        self.drawn_keys = [-1; 3];
        self.drawn_face.clear();
        self.full = true;
        self.palette = -1;
    }

    pub fn tic(&mut self, g: &mut Game) {
        let draw = g.mrandom();
        let me = g.consoleplayer;
        let p = &g.players[me];
        let pain = (100 - p.health.min(100)) * 5 / 101;
        let (mut face, mut now, mut left) = (None, self.rank, self.left);
        let mut set = |f: String, rank, time| {
            face = Some(f);
            now = rank;
            left = time;
        };
        let mut rank = self.rank;
        if rank < 10 && p.health <= 0 {
            set("STFDEAD0".into(), 9, 1);
            rank = 9;
        }
        if rank < 9 && p.bonuscount != 0 && p.owned != self.oldowned {
            self.oldowned = p.owned;
            set(format!("STFEVL{pain}"), 8, 70);
            rank = 8;
        }
        let ouch = p.health - self.oldhealth > 20;
        if rank < 8 && p.damagecount != 0 && p.attacker != NONE && p.attacker != p.mo {
            let (o, a) = (&g.mo[p.mo], &g.mo[p.attacker]);
            let f = if ouch {
                "OUCH"
            } else {
                let b = angle_to(o.x, o.y, a.x, a.y);
                let (d, right) = if b > o.angle { (b - o.angle, b - o.angle > ANG180) } else { (o.angle - b, o.angle - b <= ANG180) };
                if d < ANG90 / 2 { "KILL" } else if right { "TR" } else { "TL" }
            };
            set(if f.len() == 2 { format!("STF{f}{pain}0") } else { format!("STF{f}{pain}") }, 7, 35);
            rank = 7;
        }
        if rank < 7 && p.damagecount != 0 {
            rank = if ouch { 7 } else { 6 };
            set(if ouch { format!("STFOUCH{pain}") } else { format!("STFKILL{pain}") }, rank, 35);
        }
        if rank < 6 {
            if p.attackdown {
                match self.fire {
                    None => self.fire = Some(70),
                    Some(n) if n > 1 => self.fire = Some(n - 1),
                    _ => {
                        set(format!("STFKILL{pain}"), 5, 1);
                        rank = 5;
                        self.fire = Some(1);
                    }
                }
            } else {
                self.fire = None;
            }
        }
        if rank < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULN] != 0) {
            set("STFGOD0".into(), 4, 1);
        }
        if left == 0 {
            (face, now, left) = (Some(format!("STFST{pain}{}", draw % 3)), 0, 17);
        }
        self.face = face.unwrap_or(std::mem::take(&mut self.face));
        self.rank = now;
        self.left = left - 1;
        self.oldhealth = p.health;
        for i in 0..3 {
            self.keys[i] = if p.cards[i + 3] { i as i32 + 3 } else if p.cards[i] { i as i32 } else { -1 };
        }
        self.frags = (0..4).map(|i| if i == me { -p.frags[i] } else { p.frags[i] }).sum();
    }

    fn restore(&self, cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
        for r in y.max(168)..(y + h).min(200) {
            for c in x.max(0)..(x + w).min(320) {
                cv.put(c, r, self.bar[((r - 168) * 320 + c) as usize]);
            }
        }
    }
    fn field(&self, cv: &mut Canvas, p: &Pic, x: i32, y: i32) {
        self.restore(cv, x - p.left, y - p.top, p.w, p.h);
    }
    fn number(&self, cv: &mut Canvas, gfx: &Gfx, x: i32, y: i32, digits: i32, v: i32, font: &str) {
        let zero = gfx.need(&format!("{font}0"));
        self.restore(cv, x - zero.w * digits, y, zero.w * digits, zero.h);
        draw_number(cv, gfx, x, y, digits, v, font, "STTMINUS");
    }

    /// Draws all of the bar, or only what has changed.
    pub fn draw(&mut self, cv: &mut Canvas, gfx: &Gfx, g: &Game, full: bool, holes: bool) {
        let p = &g.players[g.consoleplayer];
        if full {
            let mut t = Canvas::default();
            match gfx.pic("STBAR") {
                Some(b) => t.pic(&b, 0, 168),
                None => {
                    t.named(gfx, "STMBARL", 0, 168);
                    t.named(gfx, "STMBARR", 104, 168);
                }
            }
            if g.netgame {
                t.named(gfx, "STFB0", 143, 168);
            }
            self.bar.copy_from_slice(&t.px[168 * 320..]);
            self.restore(cv, 0, 168, 320, 32);
        }
        // the tank stands where the ammo was, for every weapon
        self.number(cv, gfx, 44, 171, 3, p.ammo[0], "STTNUM");
        for (i, y) in [(0, 173), (1, 179), (2, 191), (3, 185)] {
            self.number(cv, gfx, 288, y, 3, p.ammo[i], "STYSNUM");
            self.number(cv, gfx, 314, y, 3, p.maxammo[i], "STYSNUM");
        }
        for (x, v) in [(90, p.health), (221, p.armorpoints)] {
            if full {
                cv.named(gfx, "STTPRCNT", x, 171);
            }
            self.number(cv, gfx, x, 171, 3, v, "STTNUM");
        }
        if g.deathmatch == 0 {
            if full {
                cv.named(gfx, "STARMS", 104, 168);
            }
            for i in 0..6 {
                let own = p.owned[i + 1] as i32;
                if !full && own == self.drawn_weapons[i] {
                    continue;
                }
                let (x, y) = (111 + 12 * (i as i32 % 3), 172 + 10 * (i as i32 / 3));
                let name = |o: i32| gfx.need(&format!("{}{}", if o == 1 { "STYSNUM" } else { "STGNUM" }, i + 2));
                if self.drawn_weapons[i] >= 0 && holes {
                    self.field(cv, &name(self.drawn_weapons[i]), x, y);
                }
                cv.pic(&name(own), x, y);
                self.drawn_weapons[i] = own;
            }
        }
        if full || self.face != self.drawn_face {
            if !self.drawn_face.is_empty() {
                let old = gfx.need(&self.drawn_face);
                self.field(cv, &old, 143, 168);
            }
            cv.named(gfx, &self.face, 143, 168);
            self.drawn_face = self.face.clone();
        }
        for i in 0..3 {
            let (k, y) = (self.keys[i], 171 + 10 * i as i32);
            if k < 0 || (!full && k == self.drawn_keys[i]) {
                continue;
            }
            if self.drawn_keys[i] >= 0 {
                self.field(cv, &gfx.need(&format!("STKEYS{}", self.drawn_keys[i])), 239, y);
            }
            cv.named(gfx, &format!("STKEYS{k}"), 239, y);
            self.drawn_keys[i] = k;
        }
        if g.deathmatch != 0 {
            self.number(cv, gfx, 138, 171, 2, self.frags, "STTNUM");
        }
    }

    /// The palette for this picture.
    pub fn choose_palette(&mut self, g: &Game) -> i32 {
        let p = &g.players[g.consoleplayer];
        let mut red = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            red = red.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let suit = p.powers[PW_SUIT];
        self.palette = if red > 0 {
            ((red + 7) >> 3).min(7) + 1
        } else if p.bonuscount > 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if suit > 128 || suit & 8 != 0 {
            13
        } else {
            0
        };
        self.palette
    }
}

/// A right-aligned number: x is the column right of its last digit. `digits` -1: as many as needed.
pub fn draw_number(cv: &mut Canvas, gfx: &Gfx, x: i32, y: i32, digits: i32, v: i32, font: &str, minus: &str) -> i32 {
    if v == 1994 {
        return x;
    }
    let w = gfx.need(&format!("{font}0")).w;
    let mut n = match (v < 0, digits) {
        (true, 2) => v.max(-9),
        (true, 3) => v.max(-99),
        _ => v,
    }
    .unsigned_abs();
    let mut x = x;
    let mut k = 0;
    loop {
        if digits >= 0 && k >= digits {
            break;
        }
        x -= w;
        cv.named(gfx, &format!("{font}{}", n % 10), x, y);
        n /= 10;
        k += 1;
        if n == 0 {
            break;
        }
    }
    if v < 0 {
        x -= 8;
        if let Some(p) = gfx.pic(minus) {
            cv.pic(&p, x, y);
        }
    }
    x
}
