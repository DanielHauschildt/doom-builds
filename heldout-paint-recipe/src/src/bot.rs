//! A simple automatic player used to make test recordings. It only makes commands.
use crate::game::fixed::*;
use crate::game::info::mt;
use crate::game::mobj::MF_SURRENDERED;
use crate::game::*;

#[derive(Default)]
pub struct Bot {
    pub seed: u32,
    last_pos: (Fixed, Fixed),
    stuck: i32,
    turn_away: i32,
    pub giveup_at: Option<i32>,
    pub dive_mode: bool,
    pub no_use: bool,
    pub painter: bool,
    refill: bool,
    tic: i32,
    wander_angle: Option<Angle>,
}

impl Bot {
    pub fn new(seed: u32) -> Bot {
        Bot { seed: seed.max(1), ..Default::default() }
    }
    fn rnd(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    pub fn build(&mut self, g: &Game) -> TicCmd {
        self.tic += 1;
        let mut c = TicCmd::default();
        let pn = g.consoleplayer;
        let p = &g.players[pn];
        if g.gamestate != GameState::Level {
            // hurry through intermission and text screens
            if self.tic % 20 == 0 {
                c.buttons = BT_USE;
            }
            return c;
        }
        let Some(mo) = p.mo else { return c };
        let m = &g.mobjs[mo as usize];
        if p.playerstate == PlayerState::Dead {
            if self.tic % 30 == 0 {
                c.buttons = BT_USE;
            }
            return c;
        }
        // giving up
        if let Some(t) = self.giveup_at {
            if g.leveltime >= t && g.leveltime < t + 80 {
                c.buttons = BT_USE | BT_DIVE;
                return c;
            }
        }
        // painter: paint the floor until the storm is ready
        if self.painter && p.storm < 100 {
            if p.ammo[0] < 2 {
                self.refill = true;
            }
            if p.ammo[0] > 150 {
                self.refill = false;
            }
            let square = g.paint_square_at(m.x, m.y);
            c.angleturn = if (self.tic / 300) % 2 == 0 { 120 } else { -200 };
            c.forwardmove = 40;
            if self.refill && square == crate::game::paint::YOURS {
                c.buttons |= BT_DIVE;
                c.forwardmove = 0;
                c.angleturn = 0;
            } else if !self.refill || (self.tic / 20) % 4 == 0 {
                c.buttons |= BT_ATTACK;
            }
            if self.tic % 35 == 0 && p.weaponowned[WP_CHAINGUN] && p.readyweapon != WP_CHAINGUN {
                c.buttons |= BT_CHANGE | (3 << BT_WEAPONSHIFT);
            }
            return c;
        }
        // all clear: hold use
        if g.paint.countdown.is_some() && !self.no_use {
            c.buttons = BT_USE;
            return c;
        }
        // target
        let mut best: Option<(i64, MobjId)> = None;
        for (i, t) in g.mobjs.iter().enumerate() {
            if t.removed || t.health <= 0 || t.flags & MF_SURRENDERED != 0 {
                continue;
            }
            if !(t.ty == mt::LOST_SOUL || t.flags & crate::game::info::mf::COUNTS_AS_KILL != 0) {
                continue;
            }
            let dx = (t.x - m.x) as i64 >> 16;
            let dy = (t.y - m.y) as i64 >> 16;
            let d = dx * dx + dy * dy;
            if d > 1600 * 1600 {
                continue;
            }
            if best.map(|b| d < b.0).unwrap_or(true) && g.paint_way_clear(m.x, m.y, t.x, t.y) {
                best = Some((d, i as MobjId));
            }
        }
        let square = g.paint_square_at(m.x, m.y);
        let mut want: Angle;
        let mut fire = false;
        let mut forward: i32 = 0;
        let mut side: i32 = 0;
        if let Some((d, t)) = best {
            let t = &g.mobjs[t as usize];
            want = point_to_angle2(m.x, m.y, t.x, t.y);
            let diff = want.wrapping_sub(m.angle) as i32;
            if diff.unsigned_abs() < 0x0800_0000 {
                fire = true;
            }
            forward = if d > 400 * 400 { 25 } else if d < 150 * 150 { -20 } else { 0 };
            side = if (self.tic / 40) % 2 == 0 { 20 } else { -20 };
        } else {
            // wander
            let moved = ((m.x - self.last_pos.0).abs() + (m.y - self.last_pos.1).abs()) >> 16;
            if moved < 2 {
                self.stuck += 1;
            } else {
                self.stuck = 0;
            }
            if self.stuck > 8 {
                self.stuck = 0;
                let r = self.rnd();
                self.wander_angle = Some(m.angle.wrapping_add(if r & 1 == 0 { ANG90 } else { ANG270 }).wrapping_add((r >> 8) & 0x1fff_ffff));
                self.turn_away = 20;
            }
            want = self.wander_angle.unwrap_or(m.angle);
            forward = 40;
            if self.tic % 12 == 0 {
                c.buttons |= BT_USE;
            }
        }
        self.last_pos = (m.x, m.y);
        // diving when hurt on own paint
        let tank = p.ammo[0];
        if square == crate::game::paint::YOURS && (p.health < 60 || (tank < 30 && best.is_none()) || (self.dive_mode && best.is_none())) {
            c.buttons |= BT_DIVE;
            fire = false;
        }
        if self.turn_away > 0 {
            self.turn_away -= 1;
            want = self.wander_angle.unwrap_or(want);
        }
        let diff = (want.wrapping_sub(m.angle) as i32) >> 16;
        c.angleturn = diff.clamp(-2560, 2560) as i16;
        c.forwardmove = forward as i8;
        c.sidemove = side as i8;
        if fire {
            c.buttons |= BT_ATTACK;
        }
        // weapons: BFG when the storm is ready, else the best gun
        if p.storm >= 100 && p.weaponowned[WP_BFG] && p.readyweapon != WP_BFG && best.is_some() {
            c.buttons |= BT_CHANGE | (6 << BT_WEAPONSHIFT);
        } else if self.tic % 35 == 0 && p.readyweapon != WP_BFG {
            for (w, n) in [(WP_CHAINGUN, 3u8), (WP_SHOTGUN, 2), (WP_PISTOL, 1)] {
                if p.weaponowned[w] {
                    if p.readyweapon != w {
                        c.buttons |= BT_CHANGE | (n << BT_WEAPONSHIFT);
                    }
                    break;
                }
            }
        }
        c
    }
}
