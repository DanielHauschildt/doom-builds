//! Monsters (spec chapter 06) and the actions of all objects.
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const XSTEP: [i32; 8] = [65536, 47000, 0, -47000, -65536, -47000, 0, 47000];
const YSTEP: [i32; 8] = [0, 47000, 65536, 47000, 0, -47000, -65536, -47000];
const NONE: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const GUNRANGE: i32 = 2048 * FRACUNIT;
const FATSPREAD: u32 = 0x0800_0000;
const U: i32 = FRACUNIT;

impl Game {
    // ---- noise ----
    pub fn noise_alert(&mut self, shooter: Id) {
        self.soundtarget = Some(shooter);
        self.validcount += 1;
        let s = self.m(shooter).sector;
        self.noise(s, 0);
    }
    fn noise(&mut self, sec: usize, blocks: i32) {
        let (vc, tgt) = (self.validcount, self.soundtarget);
        let s = &mut self.sectors[sec];
        if s.valid == vc && s.soundtraversed <= blocks + 1 {
            return;
        }
        s.valid = vc;
        s.soundtraversed = blocks + 1;
        s.soundtarget = tgt;
        for k in 0..self.sectors[sec].lines.len() {
            let li = self.sectors[sec].lines[k];
            if self.lines[li].flags & 4 == 0 {
                continue;
            }
            self.line_opening(li);
            if self.openrange <= 0 {
                continue;
            }
            let l = &self.lines[li];
            let other = if l.front == sec { l.back.unwrap() } else { l.front };
            if l.flags & 64 != 0 {
                if blocks == 0 {
                    self.noise(other, 1);
                }
            } else {
                self.noise(other, blocks);
            }
        }
    }

    // ---- shared rules ----
    fn look_for_players(&mut self, m: Id, all: bool) -> bool {
        let stop = (self.m(m).lastlook - 1) & 3;
        let mut n = 0;
        loop {
            let i = self.m(m).lastlook;
            let slot = i as usize & 3;
            if self.ingame[slot] {
                if n == 2 || i == stop {
                    return false;
                }
                n += 1;
                let ok = 'check: {
                    let t = match self.players[slot].mo {
                        Some(t) if self.players[slot].health > 0 => t,
                        _ => break 'check false,
                    };
                    if !self.check_sight(m, t) {
                        break 'check false;
                    }
                    if !all {
                        let (mo, pm) = (self.m(m), self.m(t));
                        let an = point_to_angle2(mo.x, mo.y, pm.x, pm.y).wrapping_sub(mo.angle);
                        if an > ANG90 && an < ANG270 && approx_distance(pm.x.wrapping_sub(mo.x), pm.y.wrapping_sub(mo.y)) > 64 * U {
                            break 'check false;
                        }
                    }
                    self.mm(m).target = Some(t);
                    true
                };
                if ok {
                    return true;
                }
            }
            self.mm(m).lastlook = (i + 1) & 3;
        }
    }

    fn dist_to(&self, m: Id, t: Id) -> i32 {
        let (a, b) = (self.m(m), self.m(t));
        approx_distance(b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y))
    }
    fn check_melee(&mut self, m: Id) -> bool {
        match self.m(m).target {
            None => false,
            Some(t) => self.dist_to(m, t) < (44 * U).wrapping_add(self.info(t).radius) && self.check_sight(m, t),
        }
    }
    fn check_missile(&mut self, m: Id) -> bool {
        let t = match self.m(m).target {
            Some(t) => t,
            None => return false,
        };
        if !self.check_sight(m, t) {
            return false;
        }
        if self.m(m).flags & MF_JUST_HURT != 0 {
            self.mm(m).flags &= !MF_JUST_HURT;
            return true;
        }
        if self.m(m).reactiontime != 0 {
            return false;
        }
        let mut d = self.dist_to(m, t).wrapping_sub(64 * U);
        if self.info(m).meleestate == 0 {
            d = d.wrapping_sub(128 * U);
        }
        d >>= 16;
        let typ = self.m(m).typ;
        match typ {
            MT_ARCH_VILE if d > 896 => return false,
            MT_REVENANT => {
                if d < 196 {
                    return false;
                }
                d >>= 1;
            }
            MT_CYBERDEMON | MT_SPIDER_MASTERMIND | MT_LOST_SOUL => d >>= 1,
            _ => {}
        }
        d = d.min(if typ == MT_CYBERDEMON { 160 } else { 200 });
        self.rnd() >= d
    }

    fn step(&mut self, m: Id) -> bool {
        let mo = self.m(m);
        if mo.movedir == NONE {
            return false;
        }
        if !(0..8).contains(&mo.movedir) {
            crate::fatal("Weird actor->movedir!");
        }
        let sp = self.info(m).speed;
        let d = mo.movedir as usize;
        let x = mo.x.wrapping_add(sp.wrapping_mul(XSTEP[d]));
        let y = mo.y.wrapping_add(sp.wrapping_mul(YSTEP[d]));
        if !self.try_move(m, x, y) {
            if self.m(m).flags & MF_FLOATS != 0 && self.floatok {
                let f = self.tmfloorz;
                let mo = self.mm(m);
                mo.z = if mo.z < f { mo.z.wrapping_add(4 * U) } else { mo.z.wrapping_sub(4 * U) };
                mo.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.numspechit == 0 {
                return false;
            }
            self.mm(m).movedir = NONE;
            let mut good = false;
            while self.numspechit > 0 {
                self.numspechit -= 1;
                let li = self.spechit[self.numspechit as usize];
                if self.use_special_line(m, li, 0) {
                    good = true;
                }
            }
            self.numspechit = -1;
            return good;
        }
        let mo = self.mm(m);
        mo.flags &= !MF_ADJUSTING_HEIGHT;
        if mo.flags & MF_FLOATS == 0 {
            mo.z = mo.floorz;
        }
        true
    }
    fn try_dir(&mut self, m: Id, d: i32) -> bool {
        self.mm(m).movedir = d;
        if !self.step(m) {
            return false;
        }
        self.mm(m).movecount = self.rnd() & 15;
        true
    }
    fn new_chase_dir(&mut self, m: Id) {
        let t = match self.m(m).target {
            Some(t) => t,
            None => crate::fatal("P_NewChaseDir: called with no target"),
        };
        let old = self.m(m).movedir;
        let back = OPPOSITE[old as usize];
        let dx = self.m(t).x.wrapping_sub(self.m(m).x);
        let dy = self.m(t).y.wrapping_sub(self.m(m).y);
        let mut d1 = if dx > 10 * U { 0 } else if dx < -10 * U { 4 } else { NONE };
        let mut d2 = if dy < -10 * U { 6 } else if dy > 10 * U { 2 } else { NONE };
        if d1 != NONE && d2 != NONE {
            let d = match (dy < 0, dx > 0) {
                (false, false) => 3,
                (false, true) => 1,
                (true, false) => 5,
                (true, true) => 7,
            };
            if d != back && self.try_dir(m, d) {
                return;
            }
        }
        if self.rnd() > 200 || dy.wrapping_abs() > dx.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        for d in [d1, d2] {
            if d != NONE && d != back && self.try_dir(m, d) {
                return;
            }
        }
        if old != NONE && self.try_dir(m, old) {
            return;
        }
        let up = self.rnd() & 1 != 0;
        for k in 0..8 {
            let d = if up { k } else { 7 - k };
            if d != back && self.try_dir(m, d) {
                return;
            }
        }
        if back != NONE && self.try_dir(m, back) {
            return;
        }
        self.mm(m).movedir = NONE;
    }

    fn chase(&mut self, m: Id) {
        let i = *self.info(m);
        let th = self.m(m).target.map(|t| self.m(t).health);
        let mo = self.mm(m);
        if mo.reactiontime != 0 {
            mo.reactiontime -= 1;
        }
        if mo.threshold != 0 {
            if th.is_none_or(|h| h <= 0) { mo.threshold = 0 } else { mo.threshold -= 1 }
        }
        if mo.movedir < 8 {
            mo.angle &= 7 << 29;
            let delta = mo.angle.wrapping_sub((mo.movedir as u32) << 29) as i32;
            if delta > 0 {
                mo.angle = mo.angle.wrapping_sub(ANG45);
            } else if delta < 0 {
                mo.angle = mo.angle.wrapping_add(ANG45);
            }
        }
        if !self.m(m).target.is_some_and(|t| self.m(t).flags & MF_SHOOTABLE != 0) {
            if !self.look_for_players(m, true) {
                self.set_state(m, i.spawnstate);
            }
            return;
        }
        let hard = self.skill == 4 || self.params.fast;
        if self.m(m).flags & MF_JUST_ATTACKED != 0 {
            self.mm(m).flags &= !MF_JUST_ATTACKED;
            if !hard {
                self.new_chase_dir(m);
            }
            return;
        }
        if i.meleestate != 0 && self.check_melee(m) {
            if i.attacksound != 0 {
                self.sound_mobj(m, i.attacksound);
            }
            self.set_state(m, i.meleestate);
            return;
        }
        if i.missilestate != 0 && (hard || self.m(m).movecount == 0) && self.check_missile(m) {
            self.set_state(m, i.missilestate);
            self.mm(m).flags |= MF_JUST_ATTACKED;
            return;
        }
        if self.netgame && self.m(m).threshold == 0 {
            let t = self.m(m).target.unwrap();
            if !self.check_sight(m, t) && self.look_for_players(m, true) {
                return;
            }
        }
        self.mm(m).movecount -= 1;
        if self.m(m).movecount < 0 || !self.step(m) {
            self.new_chase_dir(m);
        }
        if i.activesound != 0 && self.rnd() < 3 {
            self.sound_mobj(m, i.activesound);
        }
    }

    fn look(&mut self, m: Id) {
        self.mm(m).threshold = 0;
        let mut seen = false;
        if let Some(t) = self.sectors[self.m(m).sector].soundtarget {
            if self.m(t).flags & MF_SHOOTABLE != 0 {
                self.mm(m).target = Some(t);
                seen = self.m(m).flags & MF_AMBUSH == 0 || self.check_sight(m, t);
            }
        }
        if !seen && !self.look_for_players(m, false) {
            return;
        }
        let i = *self.info(m);
        if i.seesound != 0 {
            let s = match i.seesound {
                SFX_POSIT1..=SFX_POSIT3 => SFX_POSIT1 + self.rnd() % 3,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.rnd() % 2,
                s => s,
            };
            self.boss_sound(m, s);
        }
        self.set_state(m, i.seestate);
    }
    /// The two big bosses are heard everywhere.
    fn boss_sound(&mut self, m: Id, s: i32) {
        if matches!(self.m(m).typ, MT_SPIDER_MASTERMIND | MT_CYBERDEMON) {
            self.sound_none(s);
        } else {
            self.sound_mobj(m, s);
        }
    }

    fn face(&mut self, m: Id) {
        let t = match self.m(m).target {
            Some(t) => t,
            None => return,
        };
        let (tx, ty, tf) = { let t = self.m(t); (t.x, t.y, t.flags) };
        let mo = self.mm(m);
        mo.flags &= !MF_AMBUSH;
        mo.angle = point_to_angle2(mo.x, mo.y, tx, ty);
        if tf & MF_SHADOWED != 0 {
            let s = self.subrnd() << 21;
            let mo = self.mm(m);
            mo.angle = mo.angle.wrapping_add(s as u32);
        }
    }

    fn bullets(&mut self, m: Id, n: i32, slope: i32) {
        let a = self.m(m).angle;
        for _ in 0..n {
            let an = a.wrapping_add((self.subrnd() << 20) as u32);
            let dmg = (self.rnd() % 5 + 1) * 3;
            self.line_attack(Some(m), an, GUNRANGE, slope, dmg);
        }
    }
    fn keep_firing(&mut self, m: Id, limit: i32) {
        self.face(m);
        if self.rnd() < limit {
            return;
        }
        let go = match self.m(m).target {
            None => false,
            Some(t) => self.m(t).health > 0 && self.check_sight(m, t),
        };
        if !go {
            let s = self.info(m).seestate;
            self.set_state(m, s);
        }
    }
    fn hit(&mut self, m: Id, t: Id, sides: i32, mul: i32) {
        let d = (self.rnd() % sides + 1) * mul;
        self.damage_mobj(t, Some(m), Some(m), d);
    }
    /// Sets the sideways momentum of a missile from its angle.
    fn redirect(&mut self, s: Id) {
        let sp = self.info(s).speed;
        let o = self.mm(s);
        o.momx = fmul(sp, cos_a(o.angle));
        o.momy = fmul(sp, sin_a(o.angle));
    }
    fn fat_shot(&mut self, m: Id, turn: u32) {
        let t = self.m(m).target;
        let s = self.spawn_missile(m, t, MT_MANCUBUS_SHOT);
        if turn != 0 {
            let o = self.mm(s);
            o.angle = o.angle.wrapping_add(turn);
            self.redirect(s);
        }
    }

    fn homing(&mut self, m: Id) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, mx, my) = { let o = self.m(m); (o.x, o.y, o.z, o.momx, o.momy) };
        self.spawn_puff(x, y, z);
        let s = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mm(s).momz = U;
        self.shorten(s);
        let t = match self.m(m).tracer {
            Some(t) if self.m(t).health > 0 => t,
            _ => return,
        };
        let (tx, ty, tz) = { let o = self.m(t); (o.x, o.y, o.z) };
        let exact = point_to_angle2(x, y, tx, ty);
        let o = self.mm(m);
        if exact != o.angle {
            if exact.wrapping_sub(o.angle) > ANG180 {
                o.angle = o.angle.wrapping_sub(0x0c00_0000);
                if exact.wrapping_sub(o.angle) < ANG180 {
                    o.angle = exact;
                }
            } else {
                o.angle = o.angle.wrapping_add(0x0c00_0000);
                if exact.wrapping_sub(o.angle) > ANG180 {
                    o.angle = exact;
                }
            }
        }
        self.redirect(m);
        let sp = self.info(m).speed;
        let d = (approx_distance(tx.wrapping_sub(x), ty.wrapping_sub(y)) / sp).max(1);
        let slope = tz.wrapping_add(40 * U).wrapping_sub(z) / d;
        let o = self.mm(m);
        o.momz = if slope < o.momz { o.momz.wrapping_sub(U / 8) } else { o.momz.wrapping_add(U / 8) };
    }

    // ---- arch-vile ----
    fn vile_chase(&mut self, m: Id) {
        let mo = self.m(m);
        if mo.movedir != NONE {
            let sp = self.info(m).speed;
            let d = mo.movedir as usize;
            let x = mo.x.wrapping_add(sp.wrapping_mul(XSTEP[d]));
            let y = mo.y.wrapping_add(sp.wrapping_mul(YSTEP[d]));
            let cell = |v: i32, o: i32, r: i32| v.wrapping_sub(o).wrapping_add(r) >> 23;
            let (xl, xh) = (cell(x, self.borgx, -64 * U), cell(x, self.borgx, 64 * U));
            let (yl, yh) = (cell(y, self.borgy, -64 * U), cell(y, self.borgy, 64 * U));
            for bx in xl..=xh {
                for by in yl..=yh {
                    let mut found = None;
                    self.block_things(bx, by, &mut |g, c| {
                        let o = g.m(c);
                        if o.flags & MF_CORPSE == 0 || o.tics != -1 {
                            return true;
                        }
                        let i = g.info(c);
                        if i.raisestate == 0 {
                            return true;
                        }
                        let r = i.radius.wrapping_add(g.infos[MT_ARCH_VILE].radius);
                        if o.x.wrapping_sub(x).wrapping_abs() > r || o.y.wrapping_sub(y).wrapping_abs() > r {
                            return true;
                        }
                        let (cx, cy) = (o.x, o.y);
                        let o = g.mm(c);
                        o.momx = 0;
                        o.momy = 0;
                        o.height = o.height.wrapping_shl(2);
                        let ok = g.check_position(c, cx, cy);
                        g.mm(c).height >>= 2;
                        if ok {
                            found = Some(c);
                        }
                        !ok
                    });
                    if let Some(c) = found {
                        let keep = self.m(m).target;
                        self.mm(m).target = Some(c);
                        self.face(m);
                        self.mm(m).target = keep;
                        self.set_state(m, S_ARCH_VILE_HEAL_1);
                        self.sound_mobj(c, SFX_SLOP);
                        let i = *self.info(c);
                        self.set_state(c, i.raisestate);
                        let o = self.mm(c);
                        o.height = o.height.wrapping_shl(2);
                        o.flags = i.flags;
                        o.health = i.spawnhealth;
                        o.target = None;
                        return;
                    }
                }
            }
        }
        self.chase(m);
    }
    fn fire_follows(&mut self, f: Id) {
        let (t, v) = match (self.m(f).tracer, self.m(f).target) {
            (Some(t), Some(v)) => (t, v),
            _ => return,
        };
        if !self.check_sight(v, t) {
            return;
        }
        let (x, y, z, a) = { let o = self.m(t); (o.x, o.y, o.z, o.angle) };
        self.unset_thing_position(f);
        let o = self.mm(f);
        o.x = x.wrapping_add(fmul(24 * U, cos_a(a)));
        o.y = y.wrapping_add(fmul(24 * U, sin_a(a)));
        o.z = z;
        self.set_thing_position(f);
    }

    // ---- lost souls ----
    fn skull_charge(&mut self, m: Id) {
        let t = match self.m(m).target {
            Some(t) => t,
            None => return,
        };
        self.mm(m).flags |= MF_CHARGING;
        let s = self.info(m).attacksound;
        self.sound_mobj(m, s);
        self.face(m);
        let d = (self.dist_to(m, t) / (20 * U)).max(1);
        let mid = self.m(t).z.wrapping_add(self.m(t).height >> 1);
        let o = self.mm(m);
        o.momx = fmul(20 * U, cos_a(o.angle));
        o.momy = fmul(20 * U, sin_a(o.angle));
        o.momz = mid.wrapping_sub(o.z) / d;
    }
    fn spit_skull(&mut self, m: Id, a: u32) {
        if self.live_mobjs().iter().filter(|&&i| self.m(i).typ == MT_LOST_SOUL).count() > 20 {
            return;
        }
        let d = (4 * U).wrapping_add((self.info(m).radius.wrapping_add(self.infos[MT_LOST_SOUL].radius)).wrapping_mul(3) / 2);
        let (x, y, z) = { let o = self.m(m); (o.x, o.y, o.z) };
        let (x, y) = (x.wrapping_add(fmul(d, cos_a(a))), y.wrapping_add(fmul(d, sin_a(a))));
        let s = self.spawn_mobj(x, y, z.wrapping_add(8 * U), MT_LOST_SOUL);
        if !self.try_move(s, x, y) {
            self.damage_mobj(s, Some(m), Some(m), 10000);
            return;
        }
        self.mm(s).target = self.m(m).target;
        self.skull_charge(s);
    }

    // ---- last bosses ----
    fn others_alive(&self, m: Id) -> bool {
        let t = self.m(m).typ;
        self.live_mobjs().iter().any(|&o| o != m && self.m(o).typ == t && self.m(o).health > 0)
    }
    fn last_boss(&mut self, m: Id) {
        let t = self.m(m).typ;
        if self.commercial() {
            if self.map != 7 || !matches!(t, MT_MANCUBUS | MT_ARACHNOTRON) {
                return;
            }
        } else if self.version < VULT {
            if self.map != 8 || (t == MT_BARON && self.episode != 1) {
                return;
            }
        } else {
            let ok = match self.episode {
                1 => self.map == 8 && t == MT_BARON,
                2 => self.map == 8 && t == MT_CYBERDEMON,
                3 => self.map == 8 && t == MT_SPIDER_MASTERMIND,
                4 => (self.map == 6 && t == MT_CYBERDEMON) || (self.map == 8 && t == MT_SPIDER_MASTERMIND),
                _ => self.map == 8,
            };
            if !ok {
                return;
            }
        }
        if !(0..4).any(|i| self.ingame[i] && self.players[i].health > 0) || self.others_alive(m) {
            return;
        }
        if self.commercial() {
            if t == MT_MANCUBUS {
                self.do_floor(666, 1, 0);
            } else {
                self.do_floor(667, 5, 0);
            }
            return;
        }
        match (self.episode, self.map) {
            (1, _) | (4, 8) => {
                self.do_floor(666, 1, 0);
            }
            (4, 6) => {
                self.do_door(666, 6);
            }
            _ => self.exit_level(),
        }
    }

    // ---- Icon of Sin ----
    fn icon_explosion(&mut self, x: i32, y: i32) {
        let z = 128 + self.rnd() * 2 * U;
        let r = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mm(r).momz = self.rnd() * 512;
        self.set_state(r, S_ICON_EXPLOSION_1);
        let d = self.rnd() & 7;
        let o = self.mm(r);
        o.tics = o.tics.wrapping_sub(d).max(1);
    }
    fn spit_cube(&mut self, m: Id) {
        self.braineasy = !self.braineasy;
        if self.skill <= 1 && !self.braineasy {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let t = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let c = self.spawn_missile(m, Some(t), MT_SPAWN_CUBE);
        let dy = self.m(t).y.wrapping_sub(self.m(m).y);
        let o = self.mm(c);
        o.target = Some(t);
        let (my, st) = (o.momy, o.state);
        let tics = self.states[st].tics;
        self.mm(c).reactiontime = dy.checked_div(my).unwrap_or(0).checked_div(tics).unwrap_or(0);
        self.sound_none(SFX_BOSPIT);
    }
    fn cube_flies(&mut self, m: Id) {
        let o = self.mm(m);
        o.reactiontime = o.reactiontime.wrapping_sub(1);
        if o.reactiontime != 0 {
            return;
        }
        let (x, y, z) = match self.m(m).target {
            Some(t) => { let t = self.m(t); (t.x, t.y, t.z) }
            None => (0, 0, 0),
        };
        let f = self.spawn_mobj(x, y, z, MT_SPAWN_FIRE);
        self.sound_mobj(f, SFX_TELEPT);
        let r = self.rnd();
        let typ = match r {
            0..=49 => MT_IMP,
            50..=89 => MT_DEMON,
            90..=119 => MT_SPECTRE,
            120..=129 => MT_PAIN_ELEMENTAL,
            130..=159 => MT_CACODEMON,
            160..=161 => MT_ARCH_VILE,
            162..=171 => MT_REVENANT,
            172..=191 => MT_ARACHNOTRON,
            192..=221 => MT_MANCUBUS,
            222..=245 => MT_HELL_KNIGHT,
            _ => MT_BARON,
        };
        let n = self.spawn_mobj(x, y, z, typ);
        if self.look_for_players(n, true) {
            let s = self.info(n).seestate;
            self.set_state(n, s);
        }
        let (nx, ny) = (self.m(n).x, self.m(n).y);
        self.teleport_move(n, nx, ny);
        self.remove_mobj(m);
    }

    fn bfg_rays(&mut self, m: Id) {
        let (src, a) = (self.m(m).target, self.m(m).angle);
        for i in 0..40u32 {
            let an = a.wrapping_sub(ANG45).wrapping_add(i * 0x0199_9999);
            self.aim_line_attack(src, an, 1024 * U);
            let t = match self.linetarget {
                Some(t) => t,
                None => continue,
            };
            let (x, y, z) = { let o = self.m(t); (o.x, o.y, o.z.wrapping_add(o.height >> 2)) };
            self.spawn_mobj(x, y, z, MT_BFG_HIT);
            let mut d = 0;
            for _ in 0..15 {
                d += (self.rnd() & 7) + 1;
            }
            self.damage_mobj(t, src, src, d);
        }
    }

    // ---- all actions of objects ----
    pub fn mobj_action(&mut self, m: Id, a: Action) {
        use std::option::Option::None;
        use Action::*;
        let target = self.m(m).target;
        // most attacks do nothing without a target
        macro_rules! need {
            () => {
                match target {
                    Some(t) => t,
                    None => return,
                }
            };
        }
        match a {
            LookForATarget => self.look(m),
            Chase => self.chase(m),
            ChaseWithHoofStep => {
                self.sound_mobj(m, SFX_HOOF);
                self.chase(m);
            }
            ChaseWithMetalStep => {
                self.sound_mobj(m, SFX_METAL);
                self.chase(m);
            }
            ChaseWithArachnotronStep => {
                self.sound_mobj(m, SFX_BSPWLK);
                self.chase(m);
            }
            FaceTarget => self.face(m),
            ZombiemanShot => {
                need!();
                self.face(m);
                let an = self.m(m).angle;
                let sl = self.aim_line_attack(Some(m), an, GUNRANGE);
                self.sound_mobj(m, SFX_PISTOL);
                self.bullets(m, 1, sl);
            }
            ShotgunGuyShot | ChaingunnerShot => {
                need!();
                self.sound_mobj(m, SFX_SHOTGN);
                self.face(m);
                let an = self.m(m).angle;
                let sl = self.aim_line_attack(Some(m), an, GUNRANGE);
                self.bullets(m, if a == ShotgunGuyShot { 3 } else { 1 }, sl);
            }
            ChaingunnerKeepsFiring => self.keep_firing(m, 40),
            MastermindKeepsFiring => self.keep_firing(m, 10),
            ImpAttack => {
                let t = need!();
                self.face(m);
                if self.check_melee(m) {
                    self.sound_mobj(m, SFX_CLAW);
                    self.hit(m, t, 8, 3);
                } else {
                    self.spawn_missile(m, target, MT_IMP_SHOT);
                }
            }
            DemonBite => {
                let t = need!();
                self.face(m);
                if self.check_melee(m) {
                    self.hit(m, t, 10, 4);
                }
            }
            CacodemonAttack => {
                let t = need!();
                self.face(m);
                if self.check_melee(m) {
                    self.hit(m, t, 6, 10);
                } else {
                    self.spawn_missile(m, target, MT_CACODEMON_SHOT);
                }
            }
            BaronAttack => {
                let t = need!();
                if self.check_melee(m) {
                    self.sound_mobj(m, SFX_CLAW);
                    self.hit(m, t, 8, 10);
                } else {
                    self.spawn_missile(m, target, MT_BARON_SHOT);
                }
            }
            CyberdemonRocket => {
                need!();
                self.face(m);
                self.spawn_missile(m, target, MT_ROCKET);
            }
            ArachnotronShot => {
                need!();
                self.face(m);
                self.spawn_missile(m, target, MT_ARACHNOTRON_SHOT);
            }
            RevenantSwing => {
                need!();
                self.face(m);
                self.sound_mobj(m, SFX_SKESWG);
            }
            RevenantPunch => {
                let t = need!();
                self.face(m);
                if self.check_melee(m) {
                    let d = (self.rnd() % 10 + 1) * 6;
                    self.sound_mobj(m, SFX_SKEPCH);
                    self.damage_mobj(t, Some(m), Some(m), d);
                }
            }
            RevenantLaunch => {
                need!();
                self.face(m);
                let o = self.mm(m);
                o.z = o.z.wrapping_add(16 * U);
                let s = self.spawn_missile(m, target, MT_REVENANT_MISSILE);
                let o = self.mm(m);
                o.z = o.z.wrapping_sub(16 * U);
                let o = self.mm(s);
                o.x = o.x.wrapping_add(o.momx);
                o.y = o.y.wrapping_add(o.momy);
                o.tracer = target;
            }
            Homing => self.homing(m),
            MancubusReady => {
                self.face(m);
                self.sound_mobj(m, SFX_MANATK);
            }
            MancubusVolley1 => {
                self.face(m);
                let o = self.mm(m);
                o.angle = o.angle.wrapping_add(FATSPREAD);
                self.fat_shot(m, 0);
                self.fat_shot(m, FATSPREAD);
            }
            MancubusVolley2 => {
                self.face(m);
                let o = self.mm(m);
                o.angle = o.angle.wrapping_sub(FATSPREAD);
                self.fat_shot(m, 0);
                self.fat_shot(m, 0u32.wrapping_sub(2 * FATSPREAD));
            }
            MancubusVolley3 => {
                self.face(m);
                self.fat_shot(m, 0u32.wrapping_sub(FATSPREAD / 2));
                self.fat_shot(m, FATSPREAD / 2);
            }
            ArchVileChase => self.vile_chase(m),
            ArchVileStart => self.sound_mobj(m, SFX_VILATK),
            ArchVileMark => {
                let t = need!();
                self.face(m);
                let (x, z) = (self.m(t).x, self.m(t).z);
                let f = self.spawn_mobj(x, x, z, MT_ARCH_VILE_FIRE);
                self.mm(m).tracer = Some(f);
                let o = self.mm(f);
                o.target = Some(m);
                o.tracer = Some(t);
                self.fire_follows(f);
            }
            FireFollows => self.fire_follows(m),
            FireFollowsWithCrackle => {
                self.sound_mobj(m, SFX_FLAME);
                self.fire_follows(m);
            }
            FireStarts => {
                self.sound_mobj(m, SFX_FLAMST);
                self.fire_follows(m);
            }
            ArchVileBlast => {
                let t = need!();
                self.face(m);
                if !self.check_sight(m, t) {
                    return;
                }
                self.sound_mobj(m, SFX_BAREXP);
                self.damage_mobj(t, Some(m), Some(m), 20);
                let mass = self.info(t).mass;
                self.mm(t).momz = (1000 * U).checked_div(mass).unwrap_or(0);
                let f = match self.m(m).tracer {
                    Some(f) => f,
                    None => return,
                };
                let an = self.m(m).angle;
                let (x, y) = (self.m(t).x, self.m(t).y);
                let o = self.mm(f);
                o.x = x.wrapping_sub(fmul(24 * U, cos_a(an)));
                o.y = y.wrapping_sub(fmul(24 * U, sin_a(an)));
                self.radius_attack(f, Some(m), 70);
            }
            LostSoulCharge => self.skull_charge(m),
            PainElementalAttack => {
                need!();
                self.face(m);
                let an = self.m(m).angle;
                self.spit_skull(m, an);
            }
            PainElementalDeath => {
                self.mm(m).flags &= !MF_SOLID;
                for d in [ANG90, ANG180, ANG270] {
                    let an = self.m(m).angle.wrapping_add(d);
                    self.spit_skull(m, an);
                }
            }
            PainSound => {
                let s = self.info(m).painsound;
                if s != 0 {
                    self.sound_mobj(m, s);
                }
            }
            BecomePassable => self.mm(m).flags &= !MF_SOLID,
            DeathCry => {
                let s = match self.info(m).deathsound {
                    0 => return,
                    SFX_PODTH1..=SFX_PODTH3 => SFX_PODTH1 + self.rnd() % 3,
                    SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.rnd() % 2,
                    s => s,
                };
                self.boss_sound(m, s);
            }
            GibSound => self.sound_mobj(m, SFX_SLOP),
            PlayerDeathCry => {
                let s = if self.commercial() && self.m(m).health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.sound_mobj(m, s);
            }
            Explode => self.radius_attack(m, target, 128),
            LastBoss => self.last_boss(m),
            LastKeen => {
                self.mm(m).flags &= !MF_SOLID;
                if !self.others_alive(m) {
                    self.do_door(666, 3);
                }
            }
            IconWakes => {
                let v = self.live_mobjs();
                self.braintargets = v.into_iter().filter(|&o| self.m(o).typ == MT_CUBE_TARGET).collect();
                self.braintargeton = 0;
                self.sound_none(SFX_BOSSIT);
            }
            IconPain => self.sound_none(SFX_BOSPN),
            IconDeathExplosions => {
                let (mx, my) = (self.m(m).x, self.m(m).y);
                let mut dx = -196;
                while dx < 320 {
                    self.icon_explosion(mx.wrapping_add(dx * U), my.wrapping_sub(320 * U));
                    dx += 8;
                }
                self.sound_none(SFX_BOSDTH);
            }
            IconExplosionAgain => {
                let x = self.subrnd().wrapping_mul(2048).wrapping_add(self.m(m).x);
                let y = self.m(m).y;
                self.icon_explosion(x, y);
            }
            IconEndsLevel => self.exit_level(),
            SpitCube => self.spit_cube(m),
            CubeFlies => self.cube_flies(m),
            CubeFliesWithSound => {
                self.sound_mobj(m, SFX_BOSCUB);
                self.cube_flies(m);
            }
            BFGRays => self.bfg_rays(m),
            _ => {}
        }
    }
}
