//! Monsters (chapter 06), with §4.2, §4.3 and §5 of the variant.
use super::moving::ShotPaint;
use super::*;
use sound::Org;

const NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FU, 47000, 0, -47000, -FU, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FU, 47000, 0, -47000, -FU, -47000];
const MELEE: i32 = 64 * FU;
const GUN: i32 = 2048 * FU;

impl Game {
    // ---- noise (§1) ----
    pub fn noise_alert(&mut self, emitter: usize) {
        self.valid += 1;
        let s = self.mo[emitter].sector;
        self.recursive_sound(s, 0, emitter);
    }
    fn recursive_sound(&mut self, sec: usize, blocks: i32, emitter: usize) {
        let v = self.valid;
        let s = &mut self.sectors[sec];
        if s.valid == v && s.soundtraversed <= blocks + 1 {
            return;
        }
        s.valid = v;
        s.soundtraversed = blocks + 1;
        s.soundtarget = emitter;
        for i in 0..self.sectors[sec].lines.len() {
            let l = self.sectors[sec].lines[i];
            if self.lines[l].flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.line_opening(l);
            if self.openrange <= 0 {
                continue;
            }
            let ln = &self.lines[l];
            let other = if ln.front == sec { ln.back } else { ln.front };
            if ln.flags & ML_SOUNDBLOCK != 0 {
                if blocks == 0 {
                    self.recursive_sound(other, 1, emitter);
                }
            } else {
                self.recursive_sound(other, blocks, emitter);
            }
        }
    }

    // ---- seeing ----

    /// Does monster `a` see `b`? A diving player is hidden from 128 units on.
    fn sees(&mut self, a: usize, b: usize) -> bool {
        let t = &self.mo[b];
        if t.player >= 0 {
            let p = &self.players[t.player as usize];
            if p.diving && p.mo == b && approx_dist(t.x - self.mo[a].x, t.y - self.mo[a].y) >= 128 * FU {
                return false;
            }
        }
        self.check_sight(a, b)
    }

    fn look_for_players(&mut self, m: usize, all: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo[m].lastlook - 1) & 3;
        loop {
            let n = self.mo[m].lastlook as usize;
            if self.playeringame[n] {
                if c == 2 || n as i32 == stop {
                    return false;
                }
                c += 1;
                let b = self.players[n].mo;
                if self.players[n].health > 0 && self.sees(m, b) {
                    let ok = all || {
                        let (o, t) = (&self.mo[m], &self.mo[b]);
                        let an = angle_to(o.x, o.y, t.x, t.y).wrapping_sub(o.angle);
                        !(an > ANG90 && an < ANG270) || approx_dist(t.x - o.x, t.y - o.y) <= MELEE
                    };
                    if ok {
                        self.mo[m].target = b;
                        return true;
                    }
                }
            }
            self.mo[m].lastlook = (self.mo[m].lastlook + 1) & 3;
        }
    }

    fn melee_range(&mut self, m: usize) -> bool {
        let t = self.mo[m].target;
        if t == NONE {
            return false;
        }
        let (o, b) = (&self.mo[m], &self.mo[t]);
        if approx_dist(b.x - o.x, b.y - o.y) >= MELEE - 20 * FU + self.info[b.ty].radius {
            return false;
        }
        self.sees(m, t)
    }

    fn missile_range(&mut self, m: usize) -> bool {
        let t = self.mo[m].target;
        if !self.sees(m, t) {
            return false;
        }
        if self.mo[m].flags & MF_JUSTHIT != 0 {
            self.mo[m].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mo[m].reactiontime != 0 {
            return false;
        }
        let (o, b) = (&self.mo[m], &self.mo[t]);
        let mut d = approx_dist(o.x - b.x, o.y - b.y) - 64 * FU;
        if self.info[o.ty].melee == 0 {
            d -= 128 * FU;
        }
        d >>= 16;
        match o.ty {
            mt::ARCH_VILE if d > 14 * 64 => return false,
            mt::REVENANT => {
                if d < 196 {
                    return false;
                }
                d >>= 1;
            }
            mt::CYBERDEMON | mt::SPIDER_MASTERMIND | mt::LOST_SOUL => d >>= 1,
            _ => {}
        }
        d = d.min(200);
        if o.ty == mt::CYBERDEMON {
            d = d.min(160);
        }
        self.rnd() >= d
    }

    // ---- walking (§4) ----

    fn step(&mut self, m: usize) -> bool {
        let d = self.mo[m].movedir;
        if d == NODIR {
            return false;
        }
        if !(0..8).contains(&d) {
            fatal("Weird actor->movedir!");
        }
        let sp = self.step_speed(m);
        let (x, y) = (
            self.mo[m].x.wrapping_add(sp.wrapping_mul(XSPEED[d as usize])),
            self.mo[m].y.wrapping_add(sp.wrapping_mul(YSPEED[d as usize])),
        );
        if !self.try_move(m, x, y) {
            if self.mo[m].flags & MF_FLOAT != 0 && self.floatok {
                let f = self.tm.floorz;
                let o = &mut self.mo[m];
                o.z += if o.z < f { 4 * FU } else { -4 * FU };
                o.flags |= MF_INFLOAT;
                return true;
            }
            if self.tm.numspechit == 0 {
                return false;
            }
            self.mo[m].movedir = NODIR;
            let mut good = false;
            while self.tm.numspechit > 0 {
                self.tm.numspechit -= 1;
                let l = self.tm.spechit[self.tm.numspechit as usize];
                good |= self.use_special_line(m, l, 0);
            }
            self.tm.numspechit = -1;
            return good;
        }
        let o = &mut self.mo[m];
        o.flags &= !MF_INFLOAT;
        if o.flags & MF_FLOAT == 0 {
            o.z = o.floorz;
        }
        true
    }

    fn try_walk(&mut self, m: usize, d: i32) -> bool {
        self.mo[m].movedir = d;
        if !self.step(m) {
            return false;
        }
        let r = self.rnd() & 15;
        self.mo[m].movecount = r;
        true
    }

    fn new_chase_dir(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NONE {
            fatal("P_NewChaseDir: called with no target");
        }
        let old = self.mo[m].movedir;
        let back = if old == NODIR { NODIR } else { old ^ 4 };
        let dx = self.mo[t].x - self.mo[m].x;
        let dy = self.mo[t].y - self.mo[m].y;
        let mut d1 = if dx > 10 * FU { 0 } else if dx < -10 * FU { 4 } else { NODIR };
        let mut d2 = if dy < -10 * FU { 6 } else if dy > 10 * FU { 2 } else { NODIR };
        if d1 != NODIR && d2 != NODIR {
            let d = [3, 1, 5, 7][((dy < 0) as usize) << 1 | (dx > 0) as usize];
            if d != back && self.try_walk(m, d) {
                return;
            }
        }
        if self.rnd() > 200 || dy.wrapping_abs() > dx.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        for d in [d1, d2] {
            if d != back && d != NODIR && self.try_walk(m, d) {
                return;
            }
        }
        if old != NODIR && self.try_walk(m, old) {
            return;
        }
        let up = self.rnd() & 1 != 0;
        for i in 0..8 {
            let d = if up { i } else { 7 - i };
            if d != back && self.try_walk(m, d) {
                return;
            }
        }
        if back != NODIR && self.try_walk(m, back) {
            return;
        }
        self.mo[m].movedir = NODIR;
    }

    // ---- waking and chasing (§2, §5) ----

    fn look(&mut self, m: usize) {
        self.mo[m].threshold = 0;
        let t = self.sectors[self.mo[m].sector].soundtarget;
        let mut awake = false;
        if t != NONE && self.mo[t].flags & MF_SHOOTABLE != 0 {
            self.mo[m].target = t;
            awake = self.mo[m].flags & MF_AMBUSH == 0 || self.sees(m, t);
        }
        if !awake && !self.look_for_players(m, false) {
            return;
        }
        let ty = self.mo[m].ty;
        let s = self.info[ty].seesound as i32;
        if s != 0 {
            let s = match s {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + self.rnd() % 3,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + self.rnd() % 2,
                s => s,
            };
            let o = if ty == mt::SPIDER_MASTERMIND || ty == mt::CYBERDEMON { Org::None } else { Org::Mobj(m) };
            self.sound(o, s);
        }
        self.set_state(m, self.info[ty].see as usize);
    }

    fn chase(&mut self, m: usize) {
        let o = &mut self.mo[m];
        if o.reactiontime != 0 {
            o.reactiontime -= 1;
        }
        if o.threshold != 0 {
            let t = o.target;
            if t == NONE || self.mo[t].health <= 0 {
                self.mo[m].threshold = 0;
            } else {
                self.mo[m].threshold -= 1;
            }
        }
        let o = &mut self.mo[m];
        if o.movedir < 8 {
            o.angle &= 7 << 29;
            let d = o.angle.wrapping_sub((o.movedir as u32) << 29) as i32;
            if d > 0 {
                o.angle = o.angle.wrapping_sub(ANG45);
            } else if d < 0 {
                o.angle = o.angle.wrapping_add(ANG45);
            }
        }
        let i = self.info[o.ty];
        let t = o.target;
        if t == NONE || self.mo[t].flags & MF_SHOOTABLE == 0 {
            if !self.look_for_players(m, true) {
                self.set_state(m, i.spawn as usize);
            }
            return;
        }
        let quick = self.skill == 4 || self.opt.fast;
        if self.mo[m].flags & MF_JUSTATTACKED != 0 {
            self.mo[m].flags &= !MF_JUSTATTACKED;
            if !quick {
                self.new_chase_dir(m);
            }
            return;
        }
        if i.melee != 0 && self.melee_range(m) {
            if i.attacksound != 0 {
                self.sound(Org::Mobj(m), i.attacksound as i32);
            }
            self.set_state(m, i.melee as usize);
            return;
        }
        if i.missile != 0 && (quick || self.mo[m].movecount == 0) && self.missile_range(m) {
            self.set_state(m, i.missile as usize);
            self.mo[m].flags |= MF_JUSTATTACKED;
            return;
        }
        if self.netgame && self.mo[m].threshold == 0 && !self.sees(m, t) && self.look_for_players(m, true) {
            return;
        }
        self.mo[m].movecount -= 1;
        if self.mo[m].movecount < 0 || !self.step(m) {
            self.new_chase_dir(m);
        }
        if i.activesound != 0 && self.rnd() < 3 {
            self.sound(Org::Mobj(m), i.activesound as i32);
        }
    }

    // ---- attacks (§6) ----

    fn face_target(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NONE {
            return;
        }
        let mut an = angle_to(self.mo[m].x, self.mo[m].y, self.mo[t].x, self.mo[t].y);
        if self.mo[t].flags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.subrnd() << 21) as u32);
        }
        self.mo[m].flags &= !MF_AMBUSH;
        self.mo[m].angle = an;
    }

    fn bullet(&mut self, m: usize, base: u32, slope: i32) {
        let an = base.wrapping_add((self.subrnd() << 20) as u32);
        let d = (self.rnd() % 5 + 1) * 3;
        self.line_attack(m, an, GUN, slope, d, Some(ShotPaint { radius: 24, theirs: true, owner: -1, drip: None }));
    }

    /// A claw or bite that hits.
    fn strike(&mut self, m: usize, damage: i32) {
        let t = self.mo[m].target;
        let (x, y) = (self.mo[t].x, self.mo[t].y);
        self.splat(x, y, 32, true, -1);
        self.damage_mobj(t, m, m, damage);
    }

    fn keeps_firing(&mut self, m: usize, limit: i32) {
        self.face_target(m);
        if self.rnd() < limit {
            return;
        }
        let t = self.mo[m].target;
        if t == NONE || self.mo[t].health <= 0 || !self.sees(m, t) {
            self.set_state(m, self.info[self.mo[m].ty].see as usize);
        }
    }

    fn turn_missile(&mut self, s: usize, by: u32) {
        let sp = self.info[self.mo[s].ty].speed;
        let o = &mut self.mo[s];
        o.angle = o.angle.wrapping_add(by);
        o.momx = fmul(sp, cos(o.angle));
        o.momy = fmul(sp, sin(o.angle));
    }

    fn homing(&mut self, m: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        let o = &self.mo[m];
        let (x, y, z, mx, my) = (o.x, o.y, o.z, o.momx, o.momy);
        let p = self.spawn_puff(x, y, z);
        self.mo[p].tint = 2;
        let s = self.spawn_mobj(x - mx, y - my, z, mt::SMOKE);
        self.mo[s].momz = FU;
        self.shorten(s, 3);
        let d = self.mo[m].tracer;
        if d == NONE || self.mo[d].health <= 0 {
            return;
        }
        let (dx, dy, dz) = (self.mo[d].x, self.mo[d].y, self.mo[d].z);
        let sp = self.info[self.mo[m].ty].speed;
        let o = &mut self.mo[m];
        let exact = angle_to(o.x, o.y, dx, dy);
        if exact != o.angle {
            if exact.wrapping_sub(o.angle) > 0x80000000 {
                o.angle = o.angle.wrapping_sub(0x0C000000);
                if exact.wrapping_sub(o.angle) < 0x80000000 {
                    o.angle = exact;
                }
            } else {
                o.angle = o.angle.wrapping_add(0x0C000000);
                if exact.wrapping_sub(o.angle) > 0x80000000 {
                    o.angle = exact;
                }
            }
        }
        o.momx = fmul(sp, cos(o.angle));
        o.momy = fmul(sp, sin(o.angle));
        let dist = (approx_dist(dx - o.x, dy - o.y) / sp).max(1);
        let slope = (dz + 40 * FU - o.z) / dist;
        o.momz += if slope < o.momz { -FU / 8 } else { FU / 8 };
    }

    fn vile_chase(&mut self, m: usize) {
        let o = &self.mo[m];
        if o.movedir != NODIR {
            let sp = self.info[o.ty].speed;
            let x = o.x + sp * XSPEED[o.movedir as usize];
            let y = o.y + sp * YSPEED[o.movedir as usize];
            let r = 64 * FU;
            let (xl, xh) = ((x - self.bmaporgx - r) >> 23, (x - self.bmaporgx + r) >> 23);
            let (yl, yh) = ((y - self.bmaporgy - r) >> 23, (y - self.bmaporgy + r) >> 23);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if bx < 0 || by < 0 || bx >= self.bmapw || by >= self.bmaph {
                        continue;
                    }
                    let mut t = self.blocklinks[(by * self.bmapw + bx) as usize];
                    while t != NONE {
                        if self.can_raise(m, t, x, y) {
                            let keep = self.mo[m].target;
                            self.mo[m].target = t;
                            self.face_target(m);
                            self.mo[m].target = keep;
                            self.set_state(m, st::ARCH_VILE_HEAL_1);
                            let i = self.info[self.mo[t].ty];
                            self.set_state(t, i.raise as usize);
                            let o = &mut self.mo[t];
                            o.height <<= 2;
                            o.flags = i.flags;
                            o.health = i.health;
                            o.target = NONE;
                            return;
                        }
                        t = self.mo[t].bnext;
                    }
                }
            }
        }
        self.chase(m);
    }
    fn can_raise(&mut self, m: usize, t: usize, x: i32, y: i32) -> bool {
        let o = &self.mo[t];
        if o.flags & MF_CORPSE == 0 || o.tics != -1 || self.info[o.ty].raise == 0 {
            return false;
        }
        let d = self.info[o.ty].radius + self.info[self.mo[m].ty].radius;
        if (o.x - x).wrapping_abs() > d || (o.y - y).wrapping_abs() > d {
            return false;
        }
        let o = &mut self.mo[t];
        o.momx = 0;
        o.momy = 0;
        o.height <<= 2;
        let (x, y) = (o.x, o.y);
        let ok = self.check_position(t, x, y);
        self.mo[t].height >>= 2;
        ok
    }

    fn fire_follows(&mut self, m: usize) {
        let (d, v) = (self.mo[m].tracer, self.mo[m].target);
        if d == NONE || v == NONE || !self.sees(v, d) {
            return;
        }
        self.unset_thing_position(m);
        let (x, y, z, an) = (self.mo[d].x, self.mo[d].y, self.mo[d].z, self.mo[d].angle);
        let o = &mut self.mo[m];
        o.x = x + fmul(24 * FU, cos(an));
        o.y = y + fmul(24 * FU, sin(an));
        o.z = z;
        self.set_thing_position(m);
    }

    fn vile_blast(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NONE {
            return;
        }
        self.face_target(m);
        if !self.sees(m, t) {
            return;
        }
        self.sound(Org::Mobj(m), sfx::BAREXP);
        let (x, y) = (self.mo[t].x, self.mo[t].y);
        self.splat(x, y, 96, true, -1);
        self.damage_mobj(t, m, m, 20);
        if self.mo[m].flags & MF_SURRENDERED != 0 {
            return;
        }
        self.mo[t].momz = 1000 * FU / self.info[self.mo[t].ty].mass;
        let f = self.mo[m].tracer;
        if f == NONE {
            return;
        }
        let an = self.mo[m].angle;
        self.mo[f].x = self.mo[t].x - fmul(24 * FU, cos(an));
        self.mo[f].y = self.mo[t].y - fmul(24 * FU, sin(an));
        self.radius_attack(f, m, 70);
    }

    fn skull_attack(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NONE || self.mo[m].flags & MF_SURRENDERED != 0 {
            return;
        }
        self.mo[m].flags |= MF_SKULLFLY;
        self.sound(Org::Mobj(m), self.info[self.mo[m].ty].attacksound as i32);
        self.face_target(m);
        let (dx, dy, dz) = (self.mo[t].x, self.mo[t].y, self.mo[t].z + (self.mo[t].height >> 1));
        let o = &mut self.mo[m];
        o.momx = fmul(20 * FU, cos(o.angle));
        o.momy = fmul(20 * FU, sin(o.angle));
        let dist = (approx_dist(dx - o.x, dy - o.y) / (20 * FU)).max(1);
        o.momz = (dz - o.z) / dist;
    }

    fn shoot_skull(&mut self, m: usize, an: u32) {
        let count = self.thinkers.iter().filter(|t| matches!(t, Thinker::Mobj(i) if !self.mo[*i].removed && self.mo[*i].ty == mt::LOST_SOUL)).count();
        if count > 20 {
            return;
        }
        let o = &self.mo[m];
        let pre = 4 * FU + 3 * (self.info[o.ty].radius + self.info[mt::LOST_SOUL].radius) / 2;
        let (x, y, z) = (o.x + fmul(pre, cos(an)), o.y + fmul(pre, sin(an)), o.z + 8 * FU);
        let n = self.spawn_mobj(x, y, z, mt::LOST_SOUL);
        if !self.try_move(n, x, y) {
            self.damage_mobj(n, m, m, 10000);
            return;
        }
        self.mo[n].target = self.mo[m].target;
        self.skull_attack(n);
    }

    // ---- bosses (§7.1, §8) ----

    fn others_alive(&self, m: usize) -> bool {
        self.thinkers.iter().any(|t| matches!(t, Thinker::Mobj(i) if *i != m && !self.mo[*i].removed && self.mo[*i].ty == self.mo[m].ty && self.mo[*i].health > 0))
    }

    pub fn last_boss(&mut self, m: usize) {
        let ty = self.mo[m].ty;
        if !matches!(ty, mt::MANCUBUS | mt::BARON | mt::SPIDER_MASTERMIND | mt::ARACHNOTRON | mt::CYBERDEMON) {
            return;
        }
        if self.doom2() {
            if self.map != 7 || (ty != mt::MANCUBUS && ty != mt::ARACHNOTRON) {
                return;
            }
        } else if self.version >= Version::Ultimate {
            let ok = match self.episode {
                1 => self.map == 8 && ty == mt::BARON,
                2 => self.map == 8 && ty == mt::CYBERDEMON,
                3 => self.map == 8 && ty == mt::SPIDER_MASTERMIND,
                4 => (self.map == 6 && ty == mt::CYBERDEMON) || (self.map == 8 && ty == mt::SPIDER_MASTERMIND),
                _ => self.map == 8,
            };
            if !ok {
                return;
            }
        } else if self.map != 8 || (ty == mt::BARON && self.episode != 1) {
            return;
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) || self.others_alive(m) {
            return;
        }
        if self.doom2() {
            if ty == mt::MANCUBUS {
                self.do_floor(666, NONE, spec::F_LOWER_LOWEST);
            } else {
                self.do_floor(667, NONE, spec::F_RAISE_TEXTURE);
            }
            return;
        }
        match (self.episode, self.map) {
            (1, _) | (4, 8) => {
                self.do_floor(666, NONE, spec::F_LOWER_LOWEST);
            }
            (4, 6) => {
                self.do_door(666, spec::D_BLAZE_OPEN);
            }
            _ => self.exit_level(),
        }
    }

    pub fn last_keen(&mut self, m: usize) {
        self.mo[m].flags &= !MF_SOLID;
        if !self.others_alive(m) {
            self.do_door(666, spec::D_OPEN);
        }
    }

    fn icon_explosion(&mut self, x: i32, y: i32) {
        let z = 128 + self.rnd() * 2 * FU;
        let m = self.spawn_mobj(x, y, z, mt::ROCKET);
        let r = self.rnd();
        self.mo[m].momz = r * 512;
        self.set_state(m, st::ICON_EXPLOSION_1);
        self.shorten(m, 7);
    }

    fn spit_cube(&mut self, m: usize) {
        self.brain_easy ^= 1;
        if (self.skill <= 1 && self.brain_easy == 0) || self.braintargets.is_empty() {
            return;
        }
        let t = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.spawn_missile(m, t, mt::SPAWN_CUBE);
        self.mo[n].target = t;
        let my = self.mo[n].momy;
        let tics = self.pat.states[self.mo[n].state].tics;
        self.mo[n].reactiontime = if my != 0 && tics != 0 { (self.mo[t].y - self.mo[m].y) / my / tics } else { 0 };
        self.sound(Org::None, sfx::BOSPIT);
    }

    fn cube_flies(&mut self, m: usize) {
        self.mo[m].reactiontime -= 1;
        if self.mo[m].reactiontime != 0 {
            return;
        }
        let t = self.target_or_origin(self.mo[m].target);
        let f = self.spawn_mobj(t.x, t.y, t.z, mt::SPAWN_FIRE);
        self.sound(Org::Mobj(f), sfx::TELEPT);
        let r = self.rnd();
        let ty = match r {
            0..=49 => mt::IMP,
            50..=89 => mt::DEMON,
            90..=119 => mt::SPECTRE,
            120..=129 => mt::PAIN_ELEMENTAL,
            130..=159 => mt::CACODEMON,
            160..=161 => mt::ARCH_VILE,
            162..=171 => mt::REVENANT,
            172..=191 => mt::ARACHNOTRON,
            192..=221 => mt::MANCUBUS,
            222..=245 => mt::HELL_KNIGHT,
            _ => mt::BARON,
        };
        let n = self.spawn_mobj(t.x, t.y, t.z, ty);
        if self.look_for_players(n, true) {
            self.set_state(n, self.info[ty].see as usize);
        }
        let (x, y) = (self.mo[n].x, self.mo[n].y);
        self.teleport_move(n, x, y);
        self.remove_mobj(m);
    }

    // ---- which action name means which rule (§12) ----

    pub fn mobj_action(&mut self, m: usize, a: Act) {
        let me = Org::Mobj(m);
        let has_target = self.mo[m].target != NONE;
        match a {
            Act::LookForATarget => self.look(m),
            Act::Chase => self.chase(m),
            Act::ChaseWithHoofStep => {
                self.sound(me, sfx::HOOF);
                self.chase(m);
            }
            Act::ChaseWithMetalStep => {
                self.sound(me, sfx::METAL);
                self.chase(m);
            }
            Act::ChaseWithArachnotronStep => {
                self.sound(me, sfx::BSPWLK);
                self.chase(m);
            }
            Act::FaceTarget => self.face_target(m),
            Act::ZombiemanShot if has_target => {
                self.face_target(m);
                let an = self.mo[m].angle;
                let sl = self.aim_line_attack(m, an, GUN);
                self.sound(me, sfx::PISTOL);
                self.bullet(m, an, sl);
            }
            Act::ShotgunGuyShot | Act::ChaingunnerShot if has_target => {
                self.sound(me, sfx::SHOTGN);
                self.face_target(m);
                let an = self.mo[m].angle;
                let sl = self.aim_line_attack(m, an, GUN);
                for _ in 0..if a == Act::ShotgunGuyShot { 3 } else { 1 } {
                    self.bullet(m, an, sl);
                }
            }
            Act::ChaingunnerKeepsFiring => self.keeps_firing(m, 40),
            Act::MastermindKeepsFiring => self.keeps_firing(m, 10),
            Act::ImpAttack if has_target => {
                self.face_target(m);
                if self.melee_range(m) {
                    self.sound(me, sfx::CLAW);
                    let d = (self.rnd() % 8 + 1) * 3;
                    self.strike(m, d);
                } else {
                    self.spawn_missile(m, self.mo[m].target, mt::IMP_SHOT);
                }
            }
            Act::DemonBite if has_target => {
                self.face_target(m);
                if self.melee_range(m) {
                    let d = (self.rnd() % 10 + 1) * 4;
                    self.strike(m, d);
                }
            }
            Act::CacodemonAttack if has_target => {
                self.face_target(m);
                if self.melee_range(m) {
                    let d = (self.rnd() % 6 + 1) * 10;
                    self.strike(m, d);
                } else {
                    self.spawn_missile(m, self.mo[m].target, mt::CACODEMON_SHOT);
                }
            }
            Act::BaronAttack if has_target => {
                if self.melee_range(m) {
                    self.sound(me, sfx::CLAW);
                    let d = (self.rnd() % 8 + 1) * 10;
                    self.strike(m, d);
                } else {
                    self.spawn_missile(m, self.mo[m].target, mt::BARON_SHOT);
                }
            }
            Act::CyberdemonRocket if has_target => {
                self.face_target(m);
                self.spawn_missile(m, self.mo[m].target, mt::ROCKET);
            }
            Act::ArachnotronShot if has_target => {
                self.face_target(m);
                self.spawn_missile(m, self.mo[m].target, mt::ARACHNOTRON_SHOT);
            }
            Act::RevenantSwing if has_target => {
                self.face_target(m);
                self.sound(me, sfx::SKESWG);
            }
            Act::RevenantPunch if has_target => {
                self.face_target(m);
                if self.melee_range(m) {
                    let d = (self.rnd() % 10 + 1) * 6;
                    self.sound(me, sfx::SKEPCH);
                    self.strike(m, d);
                }
            }
            Act::RevenantLaunch if has_target => {
                self.face_target(m);
                let t = self.mo[m].target;
                self.mo[m].z += 16 * FU;
                let s = self.spawn_missile(m, t, mt::REVENANT_MISSILE);
                self.mo[m].z -= 16 * FU;
                let o = &mut self.mo[s];
                o.x += o.momx;
                o.y += o.momy;
                o.tracer = t;
            }
            Act::Homing => self.homing(m),
            Act::MancubusReady => {
                self.face_target(m);
                self.sound(me, sfx::MANATK);
            }
            Act::MancubusVolley1 => {
                self.face_target(m);
                self.mo[m].angle = self.mo[m].angle.wrapping_add(ANG90 / 8);
                self.spawn_missile(m, self.mo[m].target, mt::MANCUBUS_SHOT);
                let s = self.spawn_missile(m, self.mo[m].target, mt::MANCUBUS_SHOT);
                self.turn_missile(s, ANG90 / 8);
            }
            Act::MancubusVolley2 => {
                self.face_target(m);
                self.mo[m].angle = self.mo[m].angle.wrapping_sub(ANG90 / 8);
                self.spawn_missile(m, self.mo[m].target, mt::MANCUBUS_SHOT);
                let s = self.spawn_missile(m, self.mo[m].target, mt::MANCUBUS_SHOT);
                self.turn_missile(s, 0u32.wrapping_sub(ANG90 / 4));
            }
            Act::MancubusVolley3 => {
                self.face_target(m);
                let s = self.spawn_missile(m, self.mo[m].target, mt::MANCUBUS_SHOT);
                self.turn_missile(s, 0u32.wrapping_sub(ANG90 / 16));
                let s = self.spawn_missile(m, self.mo[m].target, mt::MANCUBUS_SHOT);
                self.turn_missile(s, ANG90 / 16);
            }
            Act::ArchVileChase => self.vile_chase(m),
            Act::ArchVileStart => self.sound(me, sfx::VILATK),
            Act::ArchVileMark if has_target => {
                self.face_target(m);
                let t = self.mo[m].target;
                let (x, z) = (self.mo[t].x, self.mo[t].z);
                let f = self.spawn_mobj(x, x, z, mt::ARCH_VILE_FIRE);
                self.mo[m].tracer = f;
                self.mo[f].target = m;
                self.mo[f].tracer = t;
                self.fire_follows(f);
            }
            Act::ArchVileBlast => self.vile_blast(m),
            Act::FireStarts => {
                self.sound(me, sfx::FLAMST);
                self.fire_follows(m);
            }
            Act::FireFollows => self.fire_follows(m),
            Act::FireFollowsWithCrackle => {
                self.sound(me, sfx::FLAME);
                self.fire_follows(m);
            }
            Act::LostSoulCharge => self.skull_attack(m),
            Act::PainElementalAttack if has_target => {
                self.face_target(m);
                self.shoot_skull(m, self.mo[m].angle);
            }
            Act::PainElementalDeath => {
                self.mo[m].flags &= !MF_SOLID;
                for i in 1..4 {
                    self.shoot_skull(m, self.mo[m].angle.wrapping_add(ANG90.wrapping_mul(i)));
                }
            }
            Act::PainSound => {
                let s = self.info[self.mo[m].ty].painsound;
                if s != 0 {
                    self.sound(me, s as i32);
                }
            }
            Act::BecomePassable => self.mo[m].flags &= !MF_SOLID,
            Act::DeathCry => {
                let ty = self.mo[m].ty;
                let s = self.info[ty].deathsound as i32;
                // monsters don't die: only barrels and the like come here
                if s != 0 && !self.is_monster_type(ty) {
                    self.sound(me, s);
                }
            }
            Act::GibSound => {}
            Act::PlayerDeathCry => {
                let s = if self.doom2() && self.mo[m].health < -50 { sfx::PDIEHI } else { sfx::PLDETH };
                self.sound(me, s);
            }
            Act::Explode => {
                let o = &self.mo[m];
                let (x, y, t, ty) = (o.x, o.y, o.target, o.ty);
                if ty == mt::BARREL {
                    let pl = if t != NONE { self.mo[t].player } else { -1 };
                    self.splat(x, y, 128, pl < 0, pl);
                }
                self.radius_attack(m, t, 128);
            }
            Act::LastBoss => self.last_boss(m),
            Act::LastKeen => self.last_keen(m),
            Act::IconWakes => {
                self.braintargets = self
                    .thinkers
                    .iter()
                    .filter_map(|t| match t {
                        Thinker::Mobj(i) if !self.mo[*i].removed && self.mo[*i].ty == mt::CUBE_TARGET => Some(*i),
                        _ => None,
                    })
                    .take(32)
                    .collect();
                self.braintargeton = 0;
                self.sound(Org::None, sfx::BOSSIT);
            }
            Act::IconPain => self.sound(Org::None, sfx::BOSPN),
            Act::IconDeathExplosions => {
                let (x, y) = (self.mo[m].x, self.mo[m].y - 320 * FU);
                for i in 0..65 {
                    let x = x - 196 * FU + i * 8 * FU;
                    if x < self.mo[m].x + 320 * FU {
                        self.icon_explosion(x, y);
                    }
                }
                self.sound(Org::None, sfx::BOSDTH);
            }
            Act::IconExplosionAgain => {
                let (x, y) = (self.mo[m].x, self.mo[m].y);
                let x = x + self.subrnd() * 2048;
                self.icon_explosion(x, y);
            }
            Act::IconEndsLevel => self.exit_level(),
            Act::SpitCube => self.spit_cube(m),
            Act::CubeFlies => self.cube_flies(m),
            Act::CubeFliesWithSound => {
                self.sound(me, sfx::BOSCUB);
                self.cube_flies(m);
            }
            Act::BfgRays => self.bfg_rays(m),
            _ => {}
        }
    }
}
