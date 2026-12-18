//! The race: racers, driving, powers, laps, rivals (variant kart §1 to §6).
use super::level::*;
use super::mobj::ONFLOORZ;
use super::*;

pub const U: Fixed = FRACUNIT;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Power {
    Seeker,
    Plasma,
    Slick,
    Burst,
    Shield,
    Warp,
}

pub const POWERS: [Power; 6] = [Power::Seeker, Power::Plasma, Power::Slick, Power::Burst, Power::Shield, Power::Warp];
pub const POWER_ICONS: [&str; 6] = ["ROCKA0", "CELLA0", "POL5A0", "PSTRA0", "PINVA0", "TFOGA0"];
pub const POWER_NAMES: [&str; 6] = ["SEEKER", "PLASMA", "SLICK", "BURST", "SHIELD", "WARP"];
const DRAW_TABLE: [[i32; 4]; 6] = [[0, 64, 80, 64], [96, 64, 48, 32], [128, 64, 32, 0], [32, 48, 64, 80], [0, 16, 16, 32], [0, 0, 16, 48]];

pub const RIVAL_TYPES: [usize; 7] = [mt::IMP, mt::DEMON, mt::BARON, mt::SHOTGUN_GUY, mt::SPECTRE, mt::ZOMBIEMAN, mt::LOST_SOUL];
pub const RIVAL_NAMES: [&str; 7] = ["imp", "demon", "baron", "sergeant", "spectre", "zombieman", "lost soul"];

impl Power {
    pub fn index(self) -> usize {
        POWERS.iter().position(|&p| p == self).unwrap()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Racer {
    pub mo: MobjId,
    pub player: Option<usize>,
    pub rival: Option<usize>,
    pub cmd: TicCmd,
    pub prev_fire: bool,
    pub burst: i32,
    pub shield: i32,
    pub spin: i32,
    pub roll: i32,
    pub stall: i32,
    pub volley: i32,
    pub spin_angle: Angle,
    pub drifting: bool,
    pub drift_dir: i32,
    pub charge: i32,
    pub power: Option<Power>,
    pub power_held: i32,
    pub air: i32,
    pub throttle_count: i32,
    pub last_sq: usize,
    pub laps: i32,
    pub finished: bool,
    pub finish_place: i32,
    pub finish_time: i32,
    pub lap_start: i32,
    pub best_lap: Option<i32>,
    pub outside_count: i32,
    pub use_count: i32,
    pub slow_count: i32,
    pub wrongway: i32,
    pub stuck_count: i32,
    pub backup: i32,
    pub on_spin_floor: bool,
    /// level clock of the last firing, for the picture
    pub fired_at: i32,
    /// level clock when the last lap ended (for the banner)
    pub lap_end_at: i32,
    pub finish_at: i32,
    pub camera_snap: u32,
    pub was_on_ground: bool,
}

#[derive(Clone, Debug, Default)]
pub struct KartState {
    pub racers: Vec<Racer>,
    /// racer numbers in position order
    pub positions: Vec<usize>,
    pub finished_count: i32,
    pub first_finish: Option<i32>,
    pub race_over: Option<i32>,
    pub exit_done: bool,
    pub slicks: Vec<MobjId>,
    pub qualified: bool,
    pub grid_angle: Angle,
}

impl Game {
    pub fn race_clock(&self) -> i32 {
        self.leveltime - 105
    }

    pub fn racer_cmd(&self, r: usize) -> TicCmd {
        let rc = &self.kart.racers[r];
        match rc.player {
            Some(p) if !rc.finished => self.players[p].cmd,
            _ => rc.cmd,
        }
    }

    pub fn racer_f(&self, mo: MobjId) -> Fixed {
        let m = &self.mobjs[mo as usize];
        fixed_mul(m.momx, cos_a(m.angle)).wrapping_add(fixed_mul(m.momy, sin_a(m.angle)))
    }

    pub fn racer_g(&self, mo: MobjId) -> Fixed {
        let m = &self.mobjs[mo as usize];
        fixed_mul(m.momy, cos_a(m.angle)).wrapping_sub(fixed_mul(m.momx, sin_a(m.angle)))
    }

    pub fn set_racer_fg(&mut self, mo: MobjId, f: Fixed, g: Fixed) {
        let m = &mut self.mobjs[mo as usize];
        let (c, s) = (cos_a(m.angle), sin_a(m.angle));
        m.momx = fixed_mul(f, c).wrapping_sub(fixed_mul(g, s));
        m.momy = fixed_mul(f, s).wrapping_add(fixed_mul(g, c));
    }

    fn on_ground(&self, mo: MobjId) -> bool {
        let m = &self.mobjs[mo as usize];
        m.z <= m.floorz
    }

    fn racer_sector(&self, mo: MobjId) -> usize {
        self.level.subsectors[self.mobjs[mo as usize].subsector].sector
    }

    pub fn position_of(&self, r: usize) -> usize {
        self.kart.positions.iter().position(|&x| x == r).map(|p| p + 1).unwrap_or(r + 1)
    }

    pub fn progress(&self, r: usize) -> i64 {
        let rc = &self.kart.racers[r];
        let c = &self.course;
        let d = c.d as i64;
        let dist = c.dist.get(rc.last_sq).copied().unwrap_or(0).max(0) as i64;
        rc.laps as i64 * d + d - dist
    }

    /// §3.4 start a spin
    pub fn start_spin(&mut self, r: usize, direct_missile: bool) {
        let rc = &self.kart.racers[r];
        if rc.spin != 0 || rc.shield != 0 || rc.finished {
            if rc.shield != 0 && rc.spin == 0 {
                *self.stats.entry("spin blocked by shield").or_insert(0) += 1;
            }
            return;
        }
        let mo = rc.mo;
        self.note(if direct_missile { "spin: direct missile" } else { "spin" });
        let angle = self.mobjs[mo as usize].angle;
        {
            let rc = &mut self.kart.racers[r];
            rc.spin = 35;
            rc.spin_angle = angle;
            rc.drifting = false;
            rc.charge = 0;
            rc.burst = 0;
        }
        let ps = self.mobjinfo[self.mobjs[mo as usize].type_].painsound;
        if ps != 0 {
            self.start_sound(Some(mo), ps);
        }
        if direct_missile {
            self.mobjs[mo as usize].momz = 6 * U;
        }
    }

    fn give_burst(&mut self, r: usize, n: i32) {
        let rc = &mut self.kart.racers[r];
        rc.burst = rc.burst.max(n);
    }

    /// §3.3 a racer's tic
    pub fn racer_tic(&mut self, r: usize, cmd: TicCmd) {
        let mo = self.kart.racers[r].mo;
        let is_player = self.kart.racers[r].player.is_some();
        let finished = self.kart.racers[r].finished;
        let rc_clock = self.race_clock();
        let mut throttle = cmd.forwardmove > 0;
        let brake = cmd.forwardmove < 0;
        // 1. before the start
        if rc_clock < 0 {
            let rc = &mut self.kart.racers[r];
            if throttle {
                rc.throttle_count += 1;
            } else {
                rc.throttle_count = 0;
            }
            rc.prev_fire = cmd.buttons & BT_ATTACK != 0;
            return;
        }
        if rc_clock == 0 && is_player {
            let cnt = self.kart.racers[r].throttle_count;
            if (1..=15).contains(&cnt) {
                self.give_burst(r, 35);
                self.note("start burst");
            } else if cnt >= 36 {
                self.kart.racers[r].stall = 18;
                self.note("start stall");
            }
        }
        let on_ground = self.on_ground(mo);
        let sec = self.racer_sector(mo);
        // spinning floors (§3.2)
        let on_spin = on_ground && self.sector_is_spinning(sec);
        if on_spin && !self.kart.racers[r].on_spin_floor {
            self.note("spinning floor entered");
            self.start_spin(r, false);
        }
        self.kart.racers[r].on_spin_floor = on_spin;
        let slow = on_ground && self.sector_is_slow(sec);
        if self.kart.racers[r].stall != 0 {
            throttle = false;
        }
        // 2. top speed and acceleration
        let rc = &self.kart.racers[r];
        let mut t = if rc.rival.is_some() || finished { self.rival_top_speed(r) } else { 18 * U };
        if slow {
            t /= 2;
        }
        let mass = self.mobjinfo[self.mobjs[mo as usize].type_].mass;
        let mut a = if mass <= 100 {
            3 * U / 8
        } else if mass <= 400 {
            5 * U / 16
        } else {
            U / 4
        };
        if rc.burst != 0 {
            t = 26 * U;
            a = U;
        }
        // 3. spin
        if self.kart.racers[r].spin != 0 {
            {
                let m = &mut self.mobjs[mo as usize];
                m.angle = m.angle.wrapping_add(0x1000_0000);
            }
            if on_ground {
                let f = self.racer_f(mo);
                let g = self.racer_g(mo);
                self.set_racer_fg(mo, f.wrapping_mul(7) / 8, g.wrapping_mul(7) / 8);
            }
            if self.kart.racers[r].drifting {
                self.kart.racers[r].drifting = false;
                self.kart.racers[r].charge = 0;
            }
        } else {
            // 4. drift
            let f = self.racer_f(mo);
            let use_ = cmd.buttons & BT_USE != 0;
            {
                let rc = &mut self.kart.racers[r];
                if rc.drifting {
                    if !use_ {
                        if rc.charge >= 80 {
                            rc.burst = rc.burst.max(40);
                            *self.stats.entry("drift burst 40").or_insert(0) += 1;
                        } else if rc.charge >= 35 {
                            rc.burst = rc.burst.max(18);
                            *self.stats.entry("drift burst 18").or_insert(0) += 1;
                        }
                        rc.drifting = false;
                        rc.charge = 0;
                    } else if f < 6 * U {
                        rc.drifting = false;
                        rc.charge = 0;
                    }
                } else if use_ && on_ground && f >= 10 * U && cmd.angleturn != 0 {
                    rc.drifting = true;
                    *self.stats.entry("drift start").or_insert(0) += 1;
                    rc.drift_dir = if cmd.angleturn > 0 { 1 } else { -1 };
                    rc.charge = 0;
                }
                if rc.drifting && on_ground {
                    rc.charge += 1;
                }
            }
            // 5. steering
            // the size of f in 1/8192 units: raw / 8
            let mut q = (f.wrapping_abs() / 8).min(64);
            if !on_ground {
                q /= 2;
            }
            let turn = cmd.angleturn as i32;
            let rc = &self.kart.racers[r];
            let steer = if rc.drifting {
                let k = (turn * rc.drift_dir).clamp(-320, 480);
                rc.drift_dir * (480 + k)
            } else {
                turn.clamp(-640, 640)
            };
            {
                let m = &mut self.mobjs[mo as usize];
                m.angle = m.angle.wrapping_add((steer.wrapping_mul(1024).wrapping_mul(q)) as u32);
            }
            // 6. speed, on the ground
            if on_ground {
                let mut f = self.racer_f(mo);
                let mut g = self.racer_g(mo);
                if throttle {
                    if f < t {
                        f = (f + a).min(t);
                    } else if f > t {
                        let dec = if slow { U / 2 } else { U / 8 };
                        f = (f - dec).max(t);
                    }
                } else if brake {
                    if f > 0 {
                        f = (f - U).max(0);
                    } else {
                        f = (f - U / 4).max(-6 * U);
                    }
                } else if f > 0 {
                    f = (f - U / 8).max(0);
                } else if f < 0 {
                    f = (f + U / 8).min(0);
                }
                if self.kart.racers[r].drifting {
                    g = g.wrapping_mul(3) / 4;
                } else {
                    g /= 4;
                }
                self.set_racer_fg(mo, f, g);
            }
            // 7. in the air
            if !on_ground {
                self.kart.racers[r].air += 1;
            } else {
                if self.kart.racers[r].air >= 18 && cmd.forwardmove > 0 {
                    self.note("landing burst");
                    self.give_burst(r, 18);
                }
                self.kart.racers[r].air = 0;
            }
            // 8. power
            let fire = cmd.buttons & BT_ATTACK != 0;
            if fire && !self.kart.racers[r].prev_fire && self.kart.racers[r].roll == 0 && !finished {
                if let Some(p) = self.kart.racers[r].power {
                    self.use_power(r, p);
                }
            }
        }
        // 9. counters
        let spin_before = self.kart.racers[r].spin;
        {
            let rc = &mut self.kart.racers[r];
            rc.prev_fire = cmd.buttons & BT_ATTACK != 0;
            for c in [&mut rc.burst, &mut rc.shield, &mut rc.spin, &mut rc.roll, &mut rc.stall, &mut rc.volley] {
                if *c != 0 {
                    *c -= 1;
                }
            }
            if rc.power.is_some() {
                rc.power_held += 1;
            }
        }
        if spin_before != 0 && self.kart.racers[r].spin == 0 {
            let a = self.kart.racers[r].spin_angle;
            self.mobjs[mo as usize].angle = a;
        }
        let v = self.kart.racers[r].volley;
        if (v == 5 || v == 1) && self.kart.racers[r].spin == 0 {
            let th = self.fire_shot(r, mt::PLASMA_SHOT, None);
            self.check_missile_spawn(th);
        }
    }

    /// after the sideways movement (§3.3 movement, a jump)
    pub fn racer_jump(&mut self, mo: MobjId, _r: usize, on_ground_at_start: bool) {
        if !on_ground_at_start {
            return;
        }
        let f = self.racer_f(mo);
        let m = &self.mobjs[mo as usize];
        if f >= 10 * U && m.z.wrapping_sub(m.floorz) > 24 * U {
            self.note("jump");
            self.mobjs[mo as usize].momz = 4 * U;
        }
    }

    /// §3.3 bump
    pub fn bump(&mut self, mover: MobjId, other: MobjId) {
        let mass = |g: &Game, id: MobjId| -> i64 {
            let m = &g.mobjs[id as usize];
            if let Some(r) = m.racer {
                if g.kart.racers[r].shield != 0 {
                    return 2000;
                }
            }
            g.mobjinfo[m.type_].mass as i64
        };
        let m = mass(self, mover);
        let n = mass(self, other);
        let (mx, my) = {
            let a = &self.mobjs[mover as usize];
            (a.momx as i64, a.momy as i64)
        };
        let tot = m + n;
        if tot == 0 {
            return;
        }
        {
            let o = &mut self.mobjs[other as usize];
            o.momx = o.momx.wrapping_add((mx * m / tot) as i32);
            o.momy = o.momy.wrapping_add((my * m / tot) as i32);
        }
        {
            let a = &mut self.mobjs[mover as usize];
            a.momx = (mx * n / tot) as i32;
            a.momy = (my * n / tot) as i32;
        }
        self.note("bump");
        if m == 2000 || n == 2000 {
            self.note("bump with shield");
        }
        if mx.abs().max(my.abs()) >= 8 * U as i64 {
            self.note("bump punch");
            self.start_sound(Some(other), sfx::PUNCH);
        }
    }

    /// §6.1 touching a pack
    pub fn touch_pack(&mut self, pack: MobjId, r: usize) {
        let rc = &self.kart.racers[r];
        if rc.power.is_some() || rc.roll != 0 {
            self.note("pack refused");
            return;
        }
        self.note("pack taken");
        let rnd = self.rng.p_random();
        let n = self.kart.racers.len().max(1);
        let pos = self.position_of(r);
        let g = (((pos - 1) * 4) / n).min(3);
        let mut sum = 0;
        let mut chosen = Power::Burst;
        for (i, row) in DRAW_TABLE.iter().enumerate() {
            sum += row[g];
            if sum > rnd {
                chosen = POWERS[i];
                break;
            }
        }
        {
            let rc = &mut self.kart.racers[r];
            rc.power = Some(chosen);
            rc.power_held = 0;
            rc.roll = 35;
        }
        if let Some(p) = self.kart.racers[r].player {
            self.players[p].bonuscount += 6;
            if p == self.consoleplayer {
                self.start_sound(None, sfx::ITEMUP);
            }
        }
        let m = &mut self.mobjs[pack as usize];
        m.flags &= !mf::PICKUP;
        m.reactiontime = 350;
    }

    /// after step 3 of an object's turn: resting packs and slicks
    pub fn kart_after_animation(&mut self, id: MobjId) {
        let m = &self.mobjs[id as usize];
        if m.pack && m.flags & mf::PICKUP == 0 {
            self.mobjs[id as usize].reactiontime -= 1;
            if self.mobjs[id as usize].reactiontime <= 0 {
                self.mobjs[id as usize].reactiontime = 0;
                self.mobjs[id as usize].flags |= mf::PICKUP;
                self.note("pack back");
                let (x, y) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
                let fog = self.spawn_mobj(x, y, ONFLOORZ, mt::ITEM_FOG);
                self.start_sound(Some(fog), sfx::ITMBK);
            }
        } else if m.slick {
            self.mobjs[id as usize].reactiontime -= 1;
            if self.mobjs[id as usize].reactiontime <= 0 {
                self.note("slick expired");
                self.remove_mobj(id);
            }
        }
    }

    /// a shot of a racer (§6.3)
    fn fire_shot(&mut self, r: usize, type_: usize, speed: Option<Fixed>) -> MobjId {
        let mo = self.kart.racers[r].mo;
        let (x, y, z, angle) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.z, m.angle)
        };
        let th = self.spawn_mobj(x, y, z.wrapping_add(24 * U), type_);
        let speed = speed.unwrap_or(self.mobjinfo[type_].speed);
        {
            let t = &mut self.mobjs[th as usize];
            t.target = Some(mo);
            t.angle = angle;
            t.momx = fixed_mul(speed, cos_a(angle));
            t.momy = fixed_mul(speed, sin_a(angle));
            t.momz = 0;
        }
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound(Some(th), ss);
        }
        self.kart.racers[r].fired_at = self.leveltime;
        th
    }

    fn use_power(&mut self, r: usize, p: Power) {
        if self.kart.racers[r].rival.is_some() && self.kart.racers[r].power_held >= 350 {
            self.note("rival fires after 350");
        }
        self.kart.racers[r].power = None;
        self.kart.racers[r].power_held = 0;
        self.note(match p {
            Power::Seeker => "use seeker",
            Power::Plasma => "use plasma",
            Power::Slick => "use slick",
            Power::Burst => "use burst",
            Power::Shield => "use shield",
            Power::Warp => "use warp",
        });
        match p {
            Power::Seeker => {
                let pos = self.position_of(r);
                let mut tracer = None;
                if pos >= 2 {
                    let ahead = self.kart.positions[pos - 2];
                    if !self.kart.racers[ahead].finished {
                        tracer = Some(self.kart.racers[ahead].mo);
                    }
                }
                let th = self.fire_shot_seeker(r);
                let t = &mut self.mobjs[th as usize];
                t.tracer = tracer;
                t.reactiontime = 175;
                t.seeker = true;
                self.check_missile_spawn(th);
            }
            Power::Plasma => {
                self.kart.racers[r].volley = 9;
                let th = self.fire_shot(r, mt::PLASMA_SHOT, None);
                self.check_missile_spawn(th);
            }
            Power::Slick => {
                let mo = self.kart.racers[r].mo;
                let (x, y, angle) = {
                    let m = &self.mobjs[mo as usize];
                    (m.x, m.y, m.angle)
                };
                let back = angle.wrapping_add(ANG180);
                let sx = x.wrapping_add(fixed_mul(40 * U, cos_a(back)));
                let sy = y.wrapping_add(fixed_mul(40 * U, sin_a(back)));
                let th = self.spawn_mobj(sx, sy, ONFLOORZ, mt::POOL_OF_BLOOD_AND_FLESH);
                let t = &mut self.mobjs[th as usize];
                t.flags |= mf::DROPPED;
                t.target = Some(mo);
                t.reactiontime = 1050;
                t.slick = true;
                self.kart.slicks.push(th);
                self.kart.racers[r].fired_at = self.leveltime;
            }
            Power::Burst => self.give_burst(r, 52),
            Power::Shield => self.kart.racers[r].shield = 175,
            Power::Warp => {
                let c = &self.course;
                let mut s = self.kart.racers[r].last_sq;
                let mut cost = 0;
                while cost < 1024 {
                    let nx = c.next[s];
                    if nx < 0 {
                        break;
                    }
                    let nx = nx as usize;
                    if c.goal[nx] {
                        break;
                    }
                    let (r0, c0) = c.rc(s);
                    let (r1, c1) = c.rc(nx);
                    let diag = r0 != r1 && c0 != c1;
                    cost += c.move_cost(nx, if diag { 1 } else { 0 });
                    s = nx;
                }
                self.rescue_to(r, s, true);
            }
        }
    }

    fn fire_shot_seeker(&mut self, r: usize) -> MobjId {
        self.fire_shot(r, mt::ROCKET, Some(24 * U))
    }

    /// a seeker in flight (§6.3)
    pub fn seeker_turn(&mut self, id: MobjId) {
        self.mobjs[id as usize].reactiontime -= 1;
        if self.mobjs[id as usize].reactiontime <= 0 {
            self.note("seeker timed out");
            self.explode_missile(id);
            return;
        }
        if let Some(t) = self.mobjs[id as usize].tracer {
            let tr = self.mobjs[t as usize].racer;
            if let Some(tr) = tr {
                if !self.kart.racers[tr].finished && !self.mobjs[t as usize].removed {
                    let (tx, ty, tz) = {
                        let tm = &self.mobjs[t as usize];
                        (tm.x, tm.y, tm.z)
                    };
                    let m = &mut self.mobjs[id as usize];
                    let b = point_to_angle2(m.x, m.y, tx, ty);
                    let delta = b.wrapping_sub(m.angle) as i32;
                    if delta.unsigned_abs() <= 0x0400_0000 {
                        m.angle = b;
                    } else if delta > 0 {
                        m.angle = m.angle.wrapping_add(0x0400_0000);
                    } else {
                        m.angle = m.angle.wrapping_sub(0x0400_0000);
                    }
                    m.momz = (tz.wrapping_add(24 * U).wrapping_sub(m.z)).clamp(-4 * U, 4 * U);
                    *self.stats.entry("seeker homing").or_insert(0) += 1;
                }
            }
        }
        let m = &mut self.mobjs[id as usize];
        m.momx = fixed_mul(24 * U, cos_a(m.angle));
        m.momy = fixed_mul(24 * U, sin_a(m.angle));
    }

    // ---------------- grid ----------------

    fn slot_point(&self, s: usize, extra_back: i32) -> (Fixed, Fixed) {
        let st = self.playerstarts[0].unwrap_or_default();
        let (sx, sy) = ((st.x as i32) << 16, (st.y as i32) << 16);
        let a = self.kart.grid_angle;
        let back = 72 * (s as i32 / 2) + extra_back;
        let x = sx.wrapping_sub(fixed_mul(back * U, cos_a(a)));
        let y = sy.wrapping_sub(fixed_mul(back * U, sin_a(a)));
        let side = if s % 2 == 0 { a.wrapping_add(ANG90) } else { a.wrapping_sub(ANG90) };
        (x.wrapping_add(fixed_mul(24 * U, cos_a(side))), y.wrapping_add(fixed_mul(24 * U, sin_a(side))))
    }

    /// §2.4: a point fails
    fn point_fails(&mut self, mo: Option<MobjId>, flags: u32, x: Fixed, y: Fixed) -> bool {
        match self.course.square_at(x, y) {
            Some(i) if self.course.open[i] => {}
            _ => return true,
        }
        let id = match mo {
            Some(m) => m,
            None => {
                let mut t = Mobj::default();
                t.flags = flags;
                t.radius = 16 * U;
                t.height = 56 * U;
                t.x = i32::MIN / 2;
                t.y = i32::MIN / 2;
                t.racer = Some(usize::MAX);
                t.removed = true;
                self.mobjs.push(t);
                (self.mobjs.len() - 1) as MobjId
            }
        };
        let old_r = self.mobjs[id as usize].radius;
        self.mobjs[id as usize].radius = 16 * U;
        self.g.test_only = true;
        let ok = self.check_position(id, x, y);
        self.g.test_only = false;
        self.mobjs[id as usize].radius = old_r;
        let fits = self.g.tmceilingz.wrapping_sub(self.g.tmfloorz) >= 56 * U;
        if mo.is_none() {
            self.mobjs.pop();
        }
        !ok || !fits
    }

    fn grid_place(&mut self, s: usize, flags: u32) -> (Fixed, Fixed) {
        for k in 0..=8 {
            let (x, y) = self.slot_point(s, 32 * k);
            if !self.point_fails(None, flags, x, y) {
                return (x, y);
            }
        }
        self.slot_point(s, 0)
    }

    /// chapter 05 §5 step 3
    fn move_to(&mut self, mo: MobjId, x: Fixed, y: Fixed) {
        self.g.test_only = true;
        self.check_position(mo, x, y);
        self.g.test_only = false;
        let (fh, ch) = (self.g.tmfloorz, self.g.tmceilingz);
        self.unset_thing_position(mo);
        {
            let m = &mut self.mobjs[mo as usize];
            m.x = x;
            m.y = y;
            m.floorz = fh;
            m.ceilingz = ch;
        }
        self.set_thing_position(mo);
    }

    /// kart §2.1 step 3: fill the grid
    pub fn fill_grid(&mut self) {
        let c = &self.course;
        if !c.valid {
            crate::fatal("this map has no course");
        }
        let target = c.follow(c.start, 4);
        let (sx, sy) = c.center_fixed(c.start);
        let (tx, ty) = c.center_fixed(target);
        self.kart.grid_angle = point_to_angle2(sx, sy, tx, ty);
        let nrivals = self.totalrivals;
        self.kart.racers.clear();
        // players' bodies first, in number order
        let mut k = 0;
        for p in 0..4 {
            if !self.playeringame[p] {
                continue;
            }
            let slot = nrivals + k;
            k += 1;
            let flags = self.mobjinfo[mt::PLAYER].flags;
            let (x, y) = self.grid_place(slot, flags);
            self.spawn_player_at(p, x, y, self.kart.grid_angle);
            let mo = self.players[p].mo.unwrap();
            let r = self.kart.racers.len();
            self.mobjs[mo as usize].racer = Some(r);
            self.kart.racers.push(Racer { mo, player: Some(p), last_sq: self.course.start, ..Default::default() });
        }
        for i in 0..nrivals {
            let flags = mf::SOLID | mf::SHOOTABLE | mf::PICKS_UP_ITEMS | mf::CROSSES_LEDGES | if i == 4 { mf::SHADOWED } else { 0 };
            let (x, y) = self.grid_place(i, flags);
            let mo = self.spawn_mobj(x, y, ONFLOORZ, RIVAL_TYPES[i]);
            {
                let m = &mut self.mobjs[mo as usize];
                m.radius = 16 * U;
                m.height = 56 * U;
                m.health = 100;
                m.flags = flags;
                m.angle = self.kart.grid_angle;
            }
            let r = self.kart.racers.len();
            self.mobjs[mo as usize].racer = Some(r);
            self.kart.racers.push(Racer { mo, rival: Some(i), last_sq: self.course.start, ..Default::default() });
        }
        // grid order: rivals by slot, then players
        let np = self.kart.racers.iter().filter(|r| r.player.is_some()).count();
        let mut order: Vec<usize> = (np..self.kart.racers.len()).collect();
        order.extend(0..np);
        self.kart.positions = order;
    }

    /// Chapter 04 §7.1 at a slot
    fn spawn_player_at(&mut self, p: usize, x: Fixed, y: Fixed, angle: Angle) {
        if self.players[p].playerstate == PlayerState::Reborn {
            self.player_reborn(p);
        }
        let mo = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        let health = self.players[p].health;
        {
            let m = &mut self.mobjs[mo as usize];
            if p > 0 {
                m.flags |= (p as u32) << 26;
            }
            m.angle = angle;
            m.player = Some(p);
            m.health = health;
            m.radius = 16 * U;
            m.height = 56 * U;
        }
        let pl = &mut self.players[p];
        pl.mo = Some(mo);
        pl.playerstate = PlayerState::Live;
        pl.refire = 0;
        pl.message = None;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.viewheight = mobj::VIEWHEIGHT;
        if self.deathmatch != 0 {
            pl.cards = [true; 6];
        }
        self.flow.player_spawned[p] = true;
    }

    /// warp after a lap (§2.3)
    fn warp_to_grid(&mut self, r: usize) {
        let mo = self.kart.racers[r].mo;
        let flags = self.mobjs[mo as usize].flags;
        let mut place = None;
        for s in 0..12 {
            let (x, y) = self.slot_point(s, 0);
            if !self.point_fails(Some(mo), flags, x, y) {
                place = Some((x, y));
                break;
            }
        }
        if place.is_none() {
            self.note("grid warp: all slots fail");
        }
        self.note("grid warp");
        let (x, y) = place.unwrap_or_else(|| self.slot_point(0, 0));
        let f = self.racer_f(mo);
        let (ox, oy, oz, ofloor) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.z, m.floorz)
        };
        let above = oz.wrapping_sub(ofloor);
        self.move_to(mo, x, y);
        let ga = self.kart.grid_angle;
        {
            let m = &mut self.mobjs[mo as usize];
            m.angle = ga;
            m.z = m.floorz.wrapping_add(above);
        }
        self.set_racer_fg(mo, f, 0);
        let fog = self.spawn_mobj(ox, oy, oz, mt::TELEPORT_FOG);
        self.start_sound(Some(fog), sfx::TELEPT);
        let z = self.mobjs[mo as usize].z;
        let fog = self.spawn_mobj(x, y, z, mt::TELEPORT_FOG);
        self.start_sound(Some(fog), sfx::TELEPT);
        self.kart.racers[r].last_sq = self.course.start;
        self.kart.racers[r].camera_snap += 1;
        if self.kart.racers[r].spin != 0 {
            self.kart.racers[r].spin_angle = ga;
        }
    }

    /// rescue (§4.1 step 3) or warp power: to square s or the next ones
    fn rescue_to(&mut self, r: usize, s: usize, keep_f: bool) -> bool {
        let mo = self.kart.racers[r].mo;
        let flags = self.mobjs[mo as usize].flags;
        let mut sq = s;
        let mut found = None;
        for _ in 0..9 {
            let (x, y) = self.course.center_fixed(sq);
            if !self.point_fails(Some(mo), flags, x, y) {
                found = Some(sq);
                break;
            }
            let nx = self.course.next[sq];
            if nx < 0 {
                break;
            }
            sq = nx as usize;
        }
        let sq = match found {
            Some(s) => s,
            None => {
                self.note("rescue: all points fail");
                return false;
            }
        };
        if sq != s {
            self.note("rescue: next square used");
        }
        let (x, y) = self.course.center_fixed(sq);
        let f = self.racer_f(mo);
        let (ox, oy, oz) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.z)
        };
        let angle = {
            let nx = self.course.next[sq];
            if nx >= 0 {
                let (tx, ty) = self.course.center_fixed(nx as usize);
                point_to_angle2(x, y, tx, ty)
            } else {
                self.mobjs[mo as usize].angle
            }
        };
        self.move_to(mo, x, y);
        {
            let m = &mut self.mobjs[mo as usize];
            m.angle = angle;
            m.z = m.floorz;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        if keep_f {
            self.set_racer_fg(mo, f, 0);
        }
        let fog = self.spawn_mobj(ox, oy, oz, mt::TELEPORT_FOG);
        self.start_sound(Some(fog), sfx::TELEPT);
        let z = self.mobjs[mo as usize].z;
        let fog = self.spawn_mobj(x, y, z, mt::TELEPORT_FOG);
        self.start_sound(Some(fog), sfx::TELEPT);
        let rc = &mut self.kart.racers[r];
        rc.last_sq = sq;
        rc.outside_count = 0;
        rc.use_count = 0;
        rc.slow_count = 0;
        rc.wrongway = 0;
        rc.camera_snap += 1;
        if rc.spin != 0 {
            rc.spin_angle = angle;
        }
        true
    }

    // ---------------- rivals (§5) ----------------

    pub fn rival_top_speed(&self, r: usize) -> Fixed {
        let skill = self.gameskill.clamp(0, 4);
        let mut t = 14 + skill;
        if self.fastparm {
            t += 2;
        }
        let me = self.progress(r);
        let mut best: Option<i64> = None;
        for (i, rc) in self.kart.racers.iter().enumerate() {
            if rc.player.is_some() && !rc.finished {
                let p = self.progress(i);
                best = Some(best.map_or(p, |b: i64| b.max(p)));
            }
        }
        if let Some(b) = best {
            let l = me - b;
            if l > 2048 {
                t -= 2;
            } else if l > 1024 {
                t -= 1;
            } else if l < -2048 {
                t += 2;
            } else if l < -1024 {
                t += 1;
            }
        }
        t * U
    }

    /// a rival's command (§5)
    pub fn rival_cmd(&mut self, r: usize) -> TicCmd {
        let mo = self.kart.racers[r].mo;
        let mut cmd = TicCmd::default();
        let target = self.course.follow(self.kart.racers[r].last_sq, 4);
        let (tx, ty) = self.course.center_fixed(target);
        let (x, y, angle) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.angle)
        };
        let delta = point_to_angle2(x, y, tx, ty).wrapping_sub(angle) as i32;
        let f = self.racer_f(mo);
        let deg = |d: f64| (d / 360.0 * 4294967296.0) as i64;
        let ad = (delta as i64).abs();
        cmd.angleturn = (delta / 65536).clamp(-640, 640) as i16;
        cmd.forwardmove = if ad > deg(60.0) && f > 10 * U { -50 } else { 50 };
        let rc = &self.kart.racers[r];
        let use_ = if !rc.drifting {
            ad >= deg(25.0) && f >= 12 * U
        } else {
            !(ad < deg(8.0) || (delta.signum() != 0 && delta.signum() != rc.drift_dir))
        };
        if use_ {
            cmd.buttons |= BT_USE;
        }
        // stuck
        let started = self.race_clock() >= 0;
        {
            let rc = &mut self.kart.racers[r];
            if rc.backup > 0 {
                rc.backup -= 1;
                cmd.forwardmove = -50;
                cmd.angleturn = if delta > 0 { -640 } else { 640 };
            } else if started {
                if f < 2 * U {
                    rc.stuck_count += 1;
                    if rc.stuck_count >= 35 {
                        *self.stats.entry("rival backs up").or_insert(0) += 1;
                        rc.stuck_count = 0;
                        rc.backup = 24;
                    }
                } else {
                    rc.stuck_count = 0;
                }
            }
        }
        // fire
        let rc = &self.kart.racers[r];
        if !rc.finished && rc.roll == 0 {
            if let Some(p) = rc.power {
                let fire = rc.power_held >= 350
                    || match p {
                        Power::Seeker | Power::Warp => true,
                        Power::Plasma => self.racer_near(r, 1024, true),
                        Power::Slick => self.racer_near(r, 768, false),
                        Power::Burst => ad < deg(10.0),
                        Power::Shield => self.seeker_near(mo, 384),
                    };
                if fire && !rc.prev_fire {
                    cmd.buttons |= BT_ATTACK;
                }
            }
        }
        cmd
    }

    fn racer_near(&self, r: usize, within: i64, ahead: bool) -> bool {
        let me = self.progress(r);
        for (i, rc) in self.kart.racers.iter().enumerate() {
            if i == r || rc.finished {
                continue;
            }
            let p = self.progress(i);
            if ahead && p > me && p - me <= within {
                return true;
            }
            if !ahead && p < me && me - p <= within {
                return true;
            }
        }
        false
    }

    fn seeker_near(&self, mo: MobjId, within: i32) -> bool {
        let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        for t in &self.thinkers {
            if let ThinkerKind::Mobj(id) = t.kind {
                let m = &self.mobjs[id as usize];
                if m.removed || !m.seeker || m.flags & mf::MISSILE == 0 || m.tracer != Some(mo) {
                    continue;
                }
                if approx_distance(m.x.wrapping_sub(x), m.y.wrapping_sub(y)) <= within * U {
                    return true;
                }
            }
        }
        false
    }

    /// kart §4.1, after step 1 of the level tic
    pub fn rivals_tic(&mut self) {
        for r in 0..self.kart.racers.len() {
            if self.kart.racers[r].player.is_some() {
                continue;
            }
            let cmd = self.rival_cmd(r);
            self.kart.racers[r].cmd = cmd;
            self.racer_tic(r, cmd);
        }
    }

    /// command of a finished player, replaced (§4.2)
    pub fn finished_player_cmd(&mut self, r: usize) -> TicCmd {
        let mut c = self.rival_cmd(r);
        c.buttons &= !BT_ATTACK;
        self.kart.racers[r].cmd = c;
        c
    }

    /// kart §4.1, after step 2 of the level tic
    pub fn race_tic(&mut self) {
        let clock = self.race_clock();
        let n = self.kart.racers.len();
        for r in 0..n {
            let mo = self.kart.racers[r].mo;
            let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            // 1. course square, laps
            let sq = self.course.square_at(x, y).filter(|&i| self.course.is_course(i));
            match sq {
                Some(i) => {
                    self.kart.racers[r].last_sq = i;
                    self.kart.racers[r].outside_count = 0;
                }
                None => self.kart.racers[r].outside_count += 1,
            }
            if let Some(i) = sq {
                if self.course.goal[i] {
                    let rc = &mut self.kart.racers[r];
                    if rc.finished {
                        *self.stats.entry("finished racer warped at goal").or_insert(0) += 1;
                        self.warp_to_grid(r);
                    } else {
                        let lap_time = clock - rc.lap_start;
                        rc.best_lap = Some(rc.best_lap.map_or(lap_time, |b| b.min(lap_time)));
                        rc.lap_start = clock;
                        rc.laps += 1;
                        *self.stats.entry("lap ended").or_insert(0) += 1;
                        if rc.laps >= self.course.laps {
                            *self.stats.entry("racer finished").or_insert(0) += 1;
                            self.kart.finished_count += 1;
                            rc.finished = true;
                            rc.finish_place = self.kart.finished_count;
                            rc.finish_time = clock;
                            rc.finish_at = self.leveltime;
                            rc.power = None;
                            rc.drifting = false;
                            if self.kart.first_finish.is_none() {
                                self.kart.first_finish = Some(self.leveltime);
                            }
                            let m = &mut self.mobjs[mo as usize];
                            m.flags &= !(mf::SOLID | mf::SHOOTABLE | mf::PICKS_UP_ITEMS);
                        } else {
                            rc.lap_end_at = self.leveltime;
                            self.warp_to_grid(r);
                        }
                    }
                }
            }
            // 2. slicks
            if self.on_ground(mo) {
                let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
                let mut hit = None;
                for (k, &s) in self.kart.slicks.iter().enumerate() {
                    let sm = &self.mobjs[s as usize];
                    if sm.removed {
                        continue;
                    }
                    if sm.target == Some(mo) && 1050 - sm.reactiontime < 35 {
                        continue;
                    }
                    if (sm.x.wrapping_sub(x)).wrapping_abs() < 36 * U && (sm.y.wrapping_sub(y)).wrapping_abs() < 36 * U {
                        hit = Some(k);
                        break;
                    }
                }
                if let Some(k) = hit {
                    self.note("slick hit");
                    let s = self.kart.slicks.remove(k);
                    self.remove_mobj(s);
                    self.start_sound(Some(s), sfx::SLOP);
                    self.start_spin(r, false);
                }
            }
            self.kart.slicks.retain(|&s| !self.mobjs[s as usize].removed);
            // 3. rescue
            let f = self.racer_f(mo);
            let mut rescue = self.kart.racers[r].outside_count >= 105;
            let cmd = self.racer_cmd(r);
            {
                let is_player = self.kart.racers[r].player.is_some() && !self.kart.racers[r].finished;
                let rc = &mut self.kart.racers[r];
                if is_player {
                    if cmd.buttons & BT_USE != 0 && f < U {
                        rc.use_count += 1;
                    } else {
                        rc.use_count = 0;
                    }
                    if rc.use_count >= 35 {
                        rescue = true;
                    }
                } else {
                    if clock >= 0 && f < U {
                        rc.slow_count += 1;
                    } else {
                        rc.slow_count = 0;
                    }
                    if rc.slow_count >= 105 {
                        rescue = true;
                    }
                }
            }
            if rescue {
                self.note(if self.kart.racers[r].outside_count >= 105 {
                    "rescue: outside course"
                } else if self.kart.racers[r].use_count >= 35 {
                    "rescue: player held use"
                } else {
                    "rescue: rival slow"
                });
                let s = self.kart.racers[r].last_sq;
                self.rescue_to(r, s, false);
            }
            // 4. wrong way
            if self.kart.racers[r].player.is_some() {
                let s = self.kart.racers[r].last_sq;
                let nx = self.course.next.get(s).copied().unwrap_or(-1);
                let mut wrong = false;
                if nx >= 0 {
                    let (ax, ay) = self.course.center_fixed(s);
                    let (bx, by) = self.course.center_fixed(nx as usize);
                    let dir = point_to_angle2(ax, ay, bx, by);
                    let d = (self.mobjs[mo as usize].angle.wrapping_sub(dir) as i32).unsigned_abs();
                    let f = self.racer_f(mo);
                    wrong = d > 0x5555_5555 && f > 2 * U;
                }
                let rc = &mut self.kart.racers[r];
                if wrong {
                    rc.wrongway += 1;
                } else {
                    rc.wrongway = 0;
                }
                if rc.wrongway == 35 {
                    *self.stats.entry("wrong way shown").or_insert(0) += 1;
                }
                if rc.wrongway >= 175 {
                    *self.stats.entry("rescue: wrong way").or_insert(0) += 1;
                    let s = rc.last_sq;
                    self.rescue_to(r, s, false);
                    self.kart.racers[r].wrongway = 0;
                }
            }
        }
        // engine sound of the local player's body (§7)
        if let Some(r) = self.kart.racers.iter().position(|r| r.player == Some(self.consoleplayer)) {
            let mo = self.kart.racers[r].mo;
            if self.leveltime % 8 == 0 && self.racer_f(mo).wrapping_abs() >= 4 * U {
                self.start_sound(Some(mo), sfx::SAWIDL);
            }
        }
        // positions, kept once the race is over
        if self.kart.race_over.is_none() {
            self.update_positions();
        }
        self.race_end_tic();
    }

    fn update_positions(&mut self) {
        let prev = self.kart.positions.clone();
        let mut order: Vec<(usize, usize)> = prev.iter().enumerate().map(|(k, &r)| (k, r)).collect();
        let keyf = |g: &Game, r: usize| -> (i32, i64) {
            let rc = &g.kart.racers[r];
            if rc.finished { (0, rc.finish_place as i64) } else { (1, -g.progress(r)) }
        };
        order.sort_by(|a, b| keyf(self, a.1).cmp(&keyf(self, b.1)).then(a.0.cmp(&b.0)));
        self.kart.positions = order.into_iter().map(|(_, r)| r).collect();
    }

    fn race_end_tic(&mut self) {
        // the end (§4.2)
        if self.kart.race_over.is_none() {
            let all_players = self.kart.racers.iter().filter(|r| r.player.is_some()).all(|r| r.finished);
            let timeout = self.kart.first_finish.map(|t| self.leveltime - t >= 1050).unwrap_or(false);
            if all_players || timeout {
                self.note(if all_players { "race over: all players" } else { "race over: 1050 after first" });
                self.kart.race_over = Some(self.leveltime);
                // qualification of the local player
                let me = self.kart.racers.iter().position(|r| r.player == Some(self.consoleplayer));
                self.kart.qualified = me.map(|r| self.position_of(r) <= 3).unwrap_or(false);
            }
        }
        if let Some(t) = self.kart.race_over {
            if !self.kart.exit_done && self.leveltime - t >= 140 {
                self.kart.exit_done = true;
                self.exit_level_race();
            }
        }
    }
}

pub fn _unused(_l: &Level) {}
