//! Controls of views 2 and 3 (VARIANT §4): screen directions, mouse pointer, commands.
use super::*;

#[derive(Default, Clone, Copy)]
pub struct AimState {
    pub mouse_aim: bool,
    pub px: f64,
    pub py: f64,
    pub last_mouse_tic: i32,
    pub wanted: Option<Angle>,
    pub init: bool,
}

const KEY_W: u8 = 17;
const KEY_A: u8 = 30;
const KEY_S: u8 = 31;
const KEY_D: u8 = 32;

impl Game {
    /// Are the controls of views 2 and 3 in effect?
    pub fn views_controls_active(&self) -> bool {
        self.views.view >= 2 && self.gamestate == GameState::Level && self.displayplayer == self.consoleplayer && self.players[self.consoleplayer].mo.is_some()
    }

    /// Replaces movement and turning of the command (called from G_BuildTiccmd).
    pub fn views_control(&mut self, forward: &mut i32, side: &mut i32, turn: &mut i32, run: bool, fwd: [i32; 2], sidem: [i32; 2]) {
        let ctl = self.ctl.clone();
        let kd = |g: &Game, k: u8| k != 0 && g.inp.keydown[k as usize];
        let mo = self.players[self.consoleplayer].mo.unwrap();
        let (bx, by, bang, bfloor) = {
            let m = &self.mobjs[mo as usize];
            (fx(m.x), fx(m.y), m.angle, fx(m.floorz))
        };
        let a = &mut self.views.ctl;
        if !a.init {
            a.init = true;
            a.px = 320.0;
            a.py = 100.0;
        }
        // mouse pointer
        let (mx, my) = (self.inp.mousex, self.inp.mousey);
        if mx != 0 || my != 0 || self.inp.mousebuttons != 0 {
            a.mouse_aim = true;
            a.last_mouse_tic = self.gametic;
            a.px = (a.px + mx as f64).clamp(0.0, 639.0);
            a.py = (a.py - my as f64).clamp(0.0, 335.0);
        }
        let (ma, lmt) = (a.mouse_aim, a.last_mouse_tic);
        if ma && kd(self, ctl.key_fire) && self.gametic - lmt >= 70 {
            self.views.ctl.mouse_aim = false;
        }
        self.inp.mousex = 0;
        self.inp.mousey = 0;
        self.inp.dclicks = 0;
        self.inp.dclicks2 = 0;
        // movement in screen directions
        let up = kd(self, ctl.key_up) || kd(self, KEY_W);
        let down = kd(self, ctl.key_down) || kd(self, KEY_S);
        let left = kd(self, ctl.key_left) || kd(self, KEY_A) || kd(self, ctl.key_strafeleft);
        let right = kd(self, ctl.key_right) || kd(self, KEY_D) || kd(self, ctl.key_straferight);
        let strafe = kd(self, ctl.key_strafe);
        let upang = if self.views.view == 3 || self.ui.automapactive { 90.0f64 } else { 45.0 }.to_radians();
        let vy = up as i32 - down as i32;
        let vx = right as i32 - left as i32;
        let moving = vx != 0 || vy != 0;
        let mut md = 0.0;
        if moving {
            let (ux, uy) = (upang.cos(), upang.sin());
            let (rx, ry) = ((upang - std::f64::consts::FRAC_PI_2).cos(), (upang - std::f64::consts::FRAC_PI_2).sin());
            let dx = ux * vy as f64 + rx * vx as f64;
            let dy = uy * vy as f64 + ry * vx as f64;
            md = dy.atan2(dx);
        }
        let to_angle = |r: f64| -> Angle { ((r / std::f64::consts::TAU).rem_euclid(1.0) * 4294967296.0) as u64 as u32 };
        // wanted direction
        let a = self.views.ctl;
        let mut wanted = a.wanted.unwrap_or(bang);
        if a.mouse_aim {
            let k = [0.5, 1.0, 1.5][self.views.zoom.min(2)];
            let target = self.pointer_target(a.px, a.py, k).unwrap_or_else(|| {
                if self.views.view == 2 {
                    let u = (a.px - 320.0) / (0.625 * k);
                    let s = (168.0 - a.py - (bfloor - self.views.center_z) * 0.75 * k) / (0.3125 * k);
                    (bx + (s + u) / 2.0, by + (s - u) / 2.0)
                } else {
                    (bx + (a.px - 320.0) / (0.75 * k), by + (168.0 - a.py) / (0.75 * k))
                }
            });
            let (dx, dy) = (target.0 - bx, target.1 - by);
            if dx * dx + dy * dy >= 256.0 {
                wanted = to_angle(dy.atan2(dx));
            }
        } else if moving && !strafe {
            wanted = to_angle(md);
        }
        self.views.ctl.wanted = Some(wanted);
        let mut t = (wanted.wrapping_sub(bang) as i32) >> 16;
        t /= self.dup.max(1);
        if self.demorecording {
            self.inp.carry = 0;
            t = ((t + 128) & 0xff00) as i16 as i32;
        }
        *turn = t;
        let newang = bang.wrapping_add((t as u32) << 16);
        if moving {
            let spd = fwd[run as usize] as f64;
            let na = fx(sin_a(newang)).atan2(fx(cos_a(newang)));
            let d = md - na;
            *forward = (spd * d.cos()).round() as i32;
            *side = ((-spd * d.sin()).round() as i32).clamp(-sidem[1], sidem[1]);
        } else {
            *forward = 0;
            *side = 0;
        }
    }

    /// A drawn, living object that can be shot under the pointer: its center.
    fn pointer_target(&self, px: f64, py: f64, k: f64) -> Option<(f64, f64)> {
        let mo = self.players[self.consoleplayer].mo?;
        let b = &self.mobjs[mo as usize];
        let (cx, cy, cz) = (fx(b.x), fx(b.y), self.views.center_z);
        let mut best: Option<(f64, (f64, f64))> = None;
        for (id, m) in self.mobjs.iter().enumerate() {
            if m.removed || id as MobjId == mo || m.flags & crate::data::MF_SHOOTABLE == 0 || m.health <= 0 || !m.in_sector_list {
                continue;
            }
            let (x, y, z) = (fx(m.x), fx(m.y), fx(m.z));
            if !self.views.vis.visible(x, y) {
                continue;
            }
            let (e, n, h) = (x - cx, y - cy, z - cz);
            let (sx, mut sy) = if self.views.view == 2 {
                (320.0 + (e - n) * 0.625 * k, 168.0 - (e + n) * 0.3125 * k - h * 0.75 * k)
            } else {
                (320.0 + e * 0.75 * k, 168.0 - n * 0.75 * k)
            };
            if self.views.view == 3 {
                sy -= (z - fx(m.floorz)) * 0.75 * k / 2.0;
            }
            let rw = fx(m.radius) * 0.75 * k;
            let hh = fx(m.height) * 0.75 * k;
            if px >= sx - rw && px <= sx + rw && py >= sy - hh && py <= sy {
                let depth = if self.views.view == 2 { e + n } else { -n };
                if best.map(|b| depth < b.0).unwrap_or(true) {
                    best = Some((depth, (x, y)));
                }
            }
        }
        best.map(|b| b.1)
    }
}
