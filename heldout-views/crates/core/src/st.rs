//! Chapter 10 §1: what the status bar remembers. Drawing is in the render crate.
use crate::math::*;
use crate::*;

/// Faces: pain level × 8 + one of these, or god, or dead.
pub const FACE_TURN_A: i32 = 3;
pub const FACE_TURN_B: i32 = 4;
pub const FACE_OUCH: i32 = 5;
pub const FACE_GRIN: i32 = 6;
pub const FACE_RAGE: i32 = 7;
pub const FACE_GOD: i32 = 40;
pub const FACE_DEAD: i32 = 41;

pub struct St {
    pub face: i32,
    time: i32,
    rank: i32,
    /// −1: none
    fire: i32,
    oldhealth: i32,
    oldweapons: [bool; 9],
    /// blue, yellow, red: −1 none, 0 to 2 cards, 3 to 5 skulls
    pub keys: [i32; 3],
    pub frags: i32,
    /// counts creations of the local player's body
    pub starts: u32,
}
impl Default for St {
    fn default() -> Self { St { face: 0, time: 0, rank: 0, fire: -1, oldhealth: -1, oldweapons: [false; 9], keys: [-1; 3], frags: 0, starts: 0 } }
}
impl Game {
    pub fn st_start(&mut self) {
        self.pal_shown = 0;
        self.pal_number = -1;
        let owned = self.players[self.localplayer].owned;
        let s = &mut self.st;
        s.face = 0;
        s.oldhealth = -1;
        s.oldweapons = owned;
        s.keys = [-1; 3];
        s.starts = s.starts.wrapping_add(1);
        self.full_bar = self.full_bar.wrapping_add(1);
    }
    pub fn st_tick(&mut self) {
        let draw = self.display_draw();
        let i = self.localplayer;
        let p = &self.players[i];
        for k in 0..3 {
            self.st.keys[k] = if p.keys[k + 3] { k as i32 + 3 } else if p.keys[k] { k as i32 } else { -1 };
        }
        self.st.frags = (0..4).map(|k| if k == i { -p.frags[k] } else { p.frags[k] }).sum();
        let health = p.health;
        let pain = (100 - health.min(100)) * 5 / 101 * 8;
        let s = &mut self.st;
        if s.rank < 10 && health == 0 {
            s.rank = 9;
            s.face = FACE_DEAD;
            s.time = 1;
        }
        if s.rank < 9 && p.bonuscount != 0 && s.oldweapons != p.owned {
            s.oldweapons = p.owned;
            s.rank = 8;
            s.time = 70;
            s.face = pain + FACE_GRIN;
        }
        if s.rank < 8 && p.damagecount != 0 && self.obj.valid(p.attacker) && p.attacker != p.mo {
            s.rank = 7;
            s.time = 35;
            s.face = pain + if health - s.oldhealth > 20 {
                FACE_OUCH
            } else {
                let (m, a) = (&self.obj[p.mo], &self.obj[p.attacker]);
                let to = point_to_angle(m.x, m.y, a.x, a.y);
                let (d, second) = if to > m.angle { (to - m.angle, to - m.angle > ANG180) } else { (m.angle - to, m.angle - to <= ANG180) };
                if d < ANG45 { FACE_RAGE } else if second { FACE_TURN_A } else { FACE_TURN_B }
            };
        }
        if s.rank < 7 && p.damagecount != 0 {
            let ouch = health - s.oldhealth > 20;
            s.rank = if ouch { 7 } else { 6 };
            s.time = 35;
            s.face = pain + if ouch { FACE_OUCH } else { FACE_RAGE };
        }
        if s.rank < 6 {
            if p.attackdown {
                if s.fire == -1 {
                    s.fire = 70;
                } else {
                    s.fire -= 1;
                    if s.fire == 0 {
                        s.rank = 5;
                        s.face = pain + FACE_RAGE;
                        s.time = 1;
                        s.fire = 1;
                    }
                }
            } else {
                s.fire = -1;
            }
        }
        if s.rank < 5 && (p.cheats & CF_GOD != 0 || p.powers[PW_INVULN] != 0) {
            s.rank = 4;
            s.face = FACE_GOD;
            s.time = 1;
        }
        if s.time == 0 {
            s.face = pain + draw % 3;
            s.time = 17;
            s.rank = 0;
        }
        s.time -= 1;
        s.oldhealth = health;
    }
    /// §1.5: called when a picture of a level is drawn.
    pub fn choose_palette(&mut self) {
        let p = &self.players[self.localplayer];
        let mut red = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            red = red.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let n = if red != 0 {
            if self.version == Version::Chex { 13 } else { ((red + 7) >> 3).min(7) + 1 }
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_SUIT] > 128 || p.powers[PW_SUIT] & 8 != 0 {
            13
        } else {
            0
        };
        if n != self.pal_number {
            self.pal_number = n;
            self.pal_shown = n;
        }
    }
}
