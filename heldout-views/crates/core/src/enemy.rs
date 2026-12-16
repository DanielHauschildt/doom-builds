//! Chapter 06: monsters, and the actions of objects.
use crate::math::*;
use crate::sound::Src;
use crate::tables::*;
use crate::*;

const DIAG: i32 = 47000;
const XS: [i32; 8] = [U, DIAG, 0, -DIAG, -U, -DIAG, 0, DIAG];
const YS: [i32; 8] = [0, DIAG, U, DIAG, 0, -DIAG, -U, -DIAG];
const NODIR: i32 = 8;
const OPP: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const SWING: u32 = 0x0800_0000;
const GUNRANGE: i32 = 2048 * U;

impl Game {
    // ---- §1 ----
    pub fn noise(&mut self, target: Id, from: Id) {
        self.valid = self.valid.wrapping_add(1);
        let s = self.obj[from].sector as usize;
        self.noise_spread(s, 0, target);
    }
    fn noise_spread(&mut self, s: usize, blocks: i32, target: Id) {
        let sec = &mut self.sectors[s];
        if sec.valid == self.valid && sec.noise <= blocks + 1 {
            return;
        }
        sec.valid = self.valid;
        sec.noise = blocks + 1;
        sec.heard = target;
        let (f, n) = (sec.first_line, sec.num_lines);
        for k in f..f + n {
            let li = self.seclines[k as usize] as usize;
            let l = self.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.opening(li);
            if self.tm.openrange <= 0 {
                continue;
            }
            let other = if l.front as usize == s { l.back } else { l.front } as usize;
            if l.flags & ML_SOUNDBLOCK != 0 {
                if blocks == 0 {
                    self.noise_spread(other, 1, target);
                }
            } else {
                self.noise_spread(other, blocks, target);
            }
        }
    }
    // ---- §2 ----
    fn see_sound(&mut self, m: Id) {
        let o = self.obj[m];
        let s = match self.info[o.typ as usize].seesound {
            0 => return,
            SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + self.draw() % 3,
            SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.draw() % 2,
            s => s,
        };
        self.sound(self.boss_src(m), s);
    }
    fn boss_src(&self, m: Id) -> Src {
        if matches!(self.obj[m].typ, MT_SPIDER_MASTERMIND | MT_CYBERDEMON) { Src::None } else { Src::Obj(m) }
    }
    fn look(&mut self, m: Id) {
        self.obj[m].threshold = 0;
        let h = self.sectors[self.obj[m].sector as usize].heard;
        let mut wake = false;
        if h != NIL && self.obj[h].flags & MF_SHOOTABLE != 0 {
            self.obj[m].target = h;
            wake = self.obj[m].flags & MF_AMBUSH == 0 || self.sight(m, h);
        }
        if !wake && !self.look_for_players(m, false) {
            return;
        }
        self.see_sound(m);
        let s = self.info[self.obj[m].typ as usize].see;
        self.set_state(m, s);
    }
    pub fn look_for_players(&mut self, m: Id, all: bool) -> bool {
        let mut c = 0;
        let stop = (self.obj[m].lastlook - 1) & 3;
        loop {
            let i = self.obj[m].lastlook;
            if self.ingame[i as usize] {
                if c == 2 || i == stop {
                    return false;
                }
                c += 1;
                let b = self.players[i as usize].mo;
                if self.players[i as usize].health > 0 && self.sight(m, b) {
                    let (o, p) = (self.obj[m], self.obj[b]);
                    let behind = !all && {
                        let a = point_to_angle(o.x, o.y, p.x, p.y).wrapping_sub(o.angle);
                        a > ANG90 && a < ANG270 && approx_dist(p.x.wrapping_sub(o.x), p.y.wrapping_sub(o.y)) > 64 * U
                    };
                    if !behind {
                        self.obj[m].target = b;
                        return true;
                    }
                }
            }
            self.obj[m].lastlook = (i + 1) & 3;
        }
    }
    fn dist_to(&self, a: Id, b: Id) -> i32 {
        let (o, t) = (&self.obj[a], &self.obj[b]);
        approx_dist(t.x.wrapping_sub(o.x), t.y.wrapping_sub(o.y))
    }
    // ---- §3 ----
    fn in_melee(&mut self, m: Id) -> bool {
        let t = self.obj[m].target;
        if t == NIL {
            return false;
        }
        let reach = if self.version < Version::V15 { 64 * U } else { 44 * U + self.info[self.obj[t].typ as usize].radius };
        self.dist_to(m, t) < reach && self.sight(m, t)
    }
    fn wants_to_shoot(&mut self, m: Id) -> bool {
        let t = self.obj[m].target;
        if !self.sight(m, t) {
            return false;
        }
        let o = &mut self.obj[m];
        if o.flags & MF_JUST_HURT != 0 {
            o.flags &= !MF_JUST_HURT;
            return true;
        }
        if o.reaction != 0 {
            return false;
        }
        let ty = o.typ;
        let mut d = self.dist_to(m, t).wrapping_sub(64 * U);
        if self.info[ty as usize].melee == 0 {
            d = d.wrapping_sub(128 * U);
        }
        d >>= 16;
        if ty == MT_ARCH_VILE && d > 896 {
            return false;
        }
        if ty == MT_REVENANT {
            if d < 196 {
                return false;
            }
            d >>= 1;
        }
        if matches!(ty, MT_CYBERDEMON | MT_SPIDER_MASTERMIND | MT_LOST_SOUL) {
            d >>= 1;
        }
        d = d.min(200);
        if ty == MT_CYBERDEMON {
            d = d.min(160);
        }
        self.draw() >= d
    }
    // ---- §4 ----
    fn step(&mut self, m: Id) -> bool {
        let o = self.obj[m];
        if o.movedir == NODIR {
            return false;
        }
        if !(0..8).contains(&o.movedir) {
            fatal("a monster walks in an impossible direction");
        }
        let sp = self.info[o.typ as usize].speed;
        let x = o.x.wrapping_add(sp.wrapping_mul(XS[o.movedir as usize]));
        let y = o.y.wrapping_add(sp.wrapping_mul(YS[o.movedir as usize]));
        if !self.try_move(m, x, y) {
            if self.obj[m].flags & MF_FLOATS != 0 && self.tm.floatok {
                let o = &mut self.obj[m];
                o.z = if o.z < self.tm.floorz { o.z.wrapping_add(4 * U) } else { o.z.wrapping_sub(4 * U) };
                o.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.tm.numspec <= 0 {
                return false;
            }
            self.obj[m].movedir = NODIR;
            let mut good = false;
            while self.tm.numspec > 0 {
                self.tm.numspec -= 1;
                let l = self.tm.spechit[self.tm.numspec as usize] as usize;
                if self.use_special_line(m, l, 0) {
                    good = true;
                }
            }
            self.tm.numspec = -1;
            return good;
        }
        let o = &mut self.obj[m];
        o.flags &= !MF_ADJUSTING_HEIGHT;
        if o.flags & MF_FLOATS == 0 {
            o.z = o.floorz;
        }
        true
    }
    fn try_walk(&mut self, m: Id, dir: i32) -> bool {
        self.obj[m].movedir = dir;
        if !self.step(m) {
            return false;
        }
        self.obj[m].movecount = self.draw() & 15;
        true
    }
    fn new_dir(&mut self, m: Id) {
        let o = self.obj[m];
        if o.target == NIL {
            fatal("a monster without a target looks for a direction");
        }
        let old = o.movedir;
        let back = OPP[old as usize];
        let t = self.obj[o.target];
        let dx = t.x.wrapping_sub(o.x);
        let dy = t.y.wrapping_sub(o.y);
        let mut d1 = if dx > 10 * U { 0 } else if dx < -10 * U { 4 } else { NODIR };
        let mut d2 = if dy < -10 * U { 6 } else if dy > 10 * U { 2 } else { NODIR };
        if d1 != NODIR && d2 != NODIR {
            let d = [3, 1, 5, 7][((dy < 0) as usize) * 2 + (dx > 0) as usize];
            if d != back && self.try_walk(m, d) {
                return;
            }
        }
        if self.draw() > 200 || dy.wrapping_abs() > dx.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        for d in [d1, d2] {
            if d != NODIR && d != back && self.try_walk(m, d) {
                return;
            }
        }
        if old != NODIR && self.try_walk(m, old) {
            return;
        }
        let up = self.draw() & 1 != 0;
        for k in 0..8 {
            let d = if up { k } else { 7 - k };
            if d != back && self.try_walk(m, d) {
                return;
            }
        }
        if back != NODIR && self.try_walk(m, back) {
            return;
        }
        self.obj[m].movedir = NODIR;
    }
    // ---- §5 ----
    fn chase(&mut self, m: Id) {
        let inf = self.info[self.obj[m].typ as usize];
        let v12 = self.version < Version::V15;
        let t = self.obj[m].target;
        let dead = t == NIL || self.obj[t].health <= 0;
        let o = &mut self.obj[m];
        if o.reaction != 0 {
            o.reaction -= 1;
        }
        if o.threshold != 0 {
            if !v12 && dead { o.threshold = 0 } else { o.threshold -= 1 }
        }
        if o.movedir < 8 {
            o.angle &= 7 << 29;
            let d = o.angle.wrapping_sub((o.movedir as u32) << 29) as i32;
            if d > 0 {
                o.angle = o.angle.wrapping_sub(ANG45);
            } else if d < 0 {
                o.angle = o.angle.wrapping_add(ANG45);
            }
        }
        if t == NIL || self.obj[t].flags & MF_SHOOTABLE == 0 {
            if !self.look_for_players(m, true) {
                self.set_state(m, inf.spawn);
            }
            return;
        }
        let quick = self.skill == 4 || self.opt.fast;
        if self.obj[m].flags & MF_JUST_ATTACKED != 0 {
            self.obj[m].flags &= !MF_JUST_ATTACKED;
            if !quick {
                self.new_dir(m);
            }
            return;
        }
        if inf.melee != 0 && self.in_melee(m) {
            if inf.attacksound != 0 {
                self.sound(Src::Obj(m), inf.attacksound);
            }
            self.set_state(m, inf.melee);
            return;
        }
        if inf.missile != 0 && (quick || self.obj[m].movecount == 0) && self.wants_to_shoot(m) {
            self.set_state(m, inf.missile);
            self.obj[m].flags |= MF_JUST_ATTACKED;
            return;
        }
        if self.netgame && self.obj[m].threshold == 0 && !self.sight(m, self.obj[m].target) && self.look_for_players(m, true) {
            return;
        }
        self.obj[m].movecount -= 1;
        if self.obj[m].movecount < 0 || !self.step(m) {
            self.new_dir(m);
        }
        if inf.activesound != 0 && self.draw() < 3 {
            self.sound(Src::Obj(m), inf.activesound);
        }
    }
    // ---- §6 ----
    fn face(&mut self, m: Id) {
        let t = self.obj[m].target;
        if t == NIL {
            return;
        }
        let t = self.obj[t];
        let o = &mut self.obj[m];
        o.flags &= !MF_AMBUSH;
        o.angle = point_to_angle(o.x, o.y, t.x, t.y);
        if t.flags & MF_SHADOWED != 0 {
            let s = self.spread(21) as u32;
            let o = &mut self.obj[m];
            o.angle = o.angle.wrapping_add(s);
        }
    }
    fn bullets(&mut self, m: Id, n: i32) {
        let a = self.obj[m].angle;
        let slope = self.aim(m, a, GUNRANGE);
        for _ in 0..n {
            let an = a.wrapping_add(self.spread(20) as u32);
            let d = self.roll(5, 3);
            self.shoot(m, an, GUNRANGE, slope, d);
        }
    }
    fn keep_firing(&mut self, m: Id, limit: i32) {
        self.face(m);
        if self.draw() < limit {
            return;
        }
        let t = self.obj[m].target;
        if t == NIL || self.obj[t].health <= 0 || !self.sight(m, t) {
            let s = self.info[self.obj[m].typ as usize].see;
            self.set_state(m, s);
        }
    }
    /// Claws, bites and simple missiles (§6.3).
    fn strike(&mut self, m: Id, snd: i32, s: i32, k: i32, missile: i32) {
        let t = self.obj[m].target;
        if t == NIL {
            return;
        }
        if s != 0 && self.in_melee(m) {
            if snd != 0 {
                self.sound(Src::Obj(m), snd);
            }
            let d = self.roll(s, k);
            self.damage(t, m, m, d);
        } else if missile != 0 {
            self.monster_missile(m, t, missile);
        }
    }
    fn fat_shot(&mut self, m: Id, turn: u32) {
        let t = self.obj[m].target;
        let th = self.monster_missile(m, t, MT_MANCUBUS_SHOT);
        if turn != 0 {
            let sp = self.info[MT_MANCUBUS_SHOT as usize].speed;
            let o = &mut self.obj[th];
            o.angle = o.angle.wrapping_add(turn);
            o.momx = fmul(sp, cosine(o.angle));
            o.momy = fmul(sp, sine(o.angle));
        }
    }
    fn homing(&mut self, m: Id) {
        if self.gametic & 3 != 0 {
            return;
        }
        let o = self.obj[m];
        self.puff(o.x, o.y, o.z);
        let s = self.spawn(o.x.wrapping_sub(o.momx), o.y.wrapping_sub(o.momy), o.z, MT_SMOKE);
        self.obj[s].momz = U;
        self.smoke_shorten(s, 3);
        let t = o.tracer;
        if t == NIL || self.obj[t].health <= 0 {
            return;
        }
        let t = self.obj[t];
        const TURN: u32 = 0x0C00_0000;
        let exact = point_to_angle(o.x, o.y, t.x, t.y);
        let mut a = o.angle;
        if exact != a {
            if exact.wrapping_sub(a) > ANG180 {
                a = a.wrapping_sub(TURN);
                if exact.wrapping_sub(a) < ANG180 {
                    a = exact;
                }
            } else {
                a = a.wrapping_add(TURN);
                if exact.wrapping_sub(a) > ANG180 {
                    a = exact;
                }
            }
        }
        let sp = self.info[o.typ as usize].speed;
        let dist = idiv(approx_dist(t.x.wrapping_sub(o.x), t.y.wrapping_sub(o.y)), sp).max(1);
        let climb = t.z.wrapping_add(40 * U).wrapping_sub(o.z) / dist;
        let q = &mut self.obj[m];
        q.angle = a;
        q.momx = fmul(sp, cosine(a));
        q.momy = fmul(sp, sine(a));
        q.momz = if climb < q.momz { q.momz.wrapping_sub(U / 8) } else { q.momz.wrapping_add(U / 8) };
    }
    fn vile_chase(&mut self, m: Id) {
        let o = self.obj[m];
        if o.movedir != NODIR {
            let sp = self.info[o.typ as usize].speed;
            let x = o.x.wrapping_add(sp.wrapping_mul(XS[o.movedir as usize]));
            let y = o.y.wrapping_add(sp.wrapping_mul(YS[o.movedir as usize]));
            let w = 64 * U;
            let (xl, xh) = (self.bx(x.wrapping_sub(w)), self.bx(x.wrapping_add(w)));
            let (yl, yh) = (self.by(y.wrapping_sub(w)), self.by(y.wrapping_add(w)));
            for bx in xl..=xh {
                for by in yl..=yh {
                    let mut c = self.cell(bx, by).and_then(|c| self.blocklinks.get(c).copied()).unwrap_or(NIL);
                    while c != NIL {
                        if self.raisable(c, x, y) {
                            let old = self.obj[m].target;
                            self.obj[m].target = c;
                            self.face(m);
                            self.obj[m].target = old;
                            self.set_state(m, S_ARCH_VILE_HEAL_1);
                            self.sound(Src::Obj(c), SFX_SLOP);
                            let inf = self.info[self.obj[c].typ as usize];
                            self.set_state(c, inf.raise);
                            let q = &mut self.obj[c];
                            q.height = q.height.wrapping_shl(2);
                            q.flags = inf.flags;
                            q.health = inf.health;
                            q.target = NIL;
                            return;
                        }
                        c = self.obj[c].bnext;
                    }
                }
            }
        }
        self.chase(m);
    }
    fn raisable(&mut self, c: Id, x: i32, y: i32) -> bool {
        let o = self.obj[c];
        let inf = self.info[o.typ as usize];
        if o.flags & MF_CORPSE == 0 || o.tics != -1 || inf.raise == 0 {
            return false;
        }
        let d = inf.radius + self.info[MT_ARCH_VILE as usize].radius;
        if o.x.wrapping_sub(x).wrapping_abs() > d || o.y.wrapping_sub(y).wrapping_abs() > d {
            return false;
        }
        let q = &mut self.obj[c];
        q.momx = 0;
        q.momy = 0;
        q.height = q.height.wrapping_shl(2);
        let ok = self.check_position(c, o.x, o.y);
        self.obj[c].height >>= 2;
        ok
    }
    fn fire_follow(&mut self, m: Id) {
        let o = self.obj[m];
        let d = o.tracer;
        if d == NIL || o.target == NIL {
            return;
        }
        if !self.sight(o.target, d) {
            return;
        }
        let t = self.obj[d];
        self.unlink(m);
        let q = &mut self.obj[m];
        q.x = t.x.wrapping_add(fmul(24 * U, cosine(t.angle)));
        q.y = t.y.wrapping_add(fmul(24 * U, sine(t.angle)));
        q.z = t.z;
        self.link(m);
    }
    fn vile_blast(&mut self, m: Id) {
        let t = self.obj[m].target;
        if t == NIL {
            return;
        }
        self.face(m);
        if !self.sight(m, t) {
            return;
        }
        self.sound(Src::Obj(m), SFX_BAREXP);
        self.damage(t, m, m, 20);
        let mass = self.info[self.obj[t].typ as usize].mass;
        self.obj[t].momz = idiv(1000 * U, mass);
        let f = self.obj[m].tracer;
        if f == NIL {
            return;
        }
        let a = self.obj[m].angle;
        let v = self.obj[t];
        let q = &mut self.obj[f];
        q.x = v.x.wrapping_sub(fmul(24 * U, cosine(a)));
        q.y = v.y.wrapping_sub(fmul(24 * U, sine(a)));
        self.blast(f, m, 70);
    }
    fn charge(&mut self, m: Id) {
        let t = self.obj[m].target;
        if t == NIL {
            return;
        }
        self.obj[m].flags |= MF_CHARGING;
        let s = self.info[self.obj[m].typ as usize].attacksound;
        if s != 0 {
            self.sound(Src::Obj(m), s);
        }
        self.face(m);
        let t = self.obj[t];
        let o = &mut self.obj[m];
        o.momx = fmul(20 * U, cosine(o.angle));
        o.momy = fmul(20 * U, sine(o.angle));
        let d = (approx_dist(t.x.wrapping_sub(o.x), t.y.wrapping_sub(o.y)) / (20 * U)).max(1);
        o.momz = t.z.wrapping_add(t.height >> 1).wrapping_sub(o.z) / d;
    }
    fn spit_soul(&mut self, m: Id, a: u32) {
        let n = self.turns.iter().filter(|t| matches!(t, Turn::Obj(i) if !self.obj[*i].removed && self.obj[*i].typ == MT_LOST_SOUL)).count();
        if n > 20 {
            return;
        }
        let o = self.obj[m];
        let pre = 4 * U + 3 * (self.info[o.typ as usize].radius + self.info[MT_LOST_SOUL as usize].radius) / 2;
        let x = o.x.wrapping_add(fmul(pre, cosine(a)));
        let y = o.y.wrapping_add(fmul(pre, sine(a)));
        let s = self.spawn(x, y, o.z.wrapping_add(8 * U), MT_LOST_SOUL);
        if !self.try_move(s, x, y) {
            self.damage(s, m, m, 10000);
            return;
        }
        self.obj[s].target = self.obj[m].target;
        self.charge(s);
    }
    // ---- §7 ----
    fn death_cry(&mut self, m: Id) {
        let s = match self.info[self.obj[m].typ as usize].deathsound {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + self.draw() % 3,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.draw() % 2,
            s => s,
        };
        self.sound(self.boss_src(m), s);
    }
    /// Whether no other living object of this type is left.
    fn last_of_kind(&self, m: Id) -> bool {
        let ty = self.obj[m].typ;
        !self.turns.iter().any(|t| matches!(t, Turn::Obj(i) if *i != m && !self.obj[*i].removed && self.obj[*i].typ == ty && self.obj[*i].health > 0))
    }
    fn last_boss(&mut self, m: Id) {
        let ty = self.obj[m].typ;
        let (e, map) = (self.episode, self.map);
        if self.doom2() {
            if map != 7 || (ty != MT_MANCUBUS && ty != MT_ARACHNOTRON) {
                return;
            }
        } else if self.version < Version::Ultimate {
            if map != 8 || (ty == MT_BARON && e != 1) {
                return;
            }
        } else {
            let ok = match e {
                1 => map == 8 && ty == MT_BARON,
                2 => map == 8 && ty == MT_CYBERDEMON,
                3 => map == 8 && ty == MT_SPIDER_MASTERMIND,
                4 => map == 6 && ty == MT_CYBERDEMON || map == 8 && ty == MT_SPIDER_MASTERMIND,
                _ => map == 8,
            };
            if !ok {
                return;
            }
        }
        if !(0..4).any(|i| self.ingame[i] && self.players[i].health > 0) || !self.last_of_kind(m) {
            return;
        }
        if self.doom2() {
            if ty == MT_MANCUBUS {
                self.do_floor(666, None, 1);
            } else {
                self.do_floor(667, None, 5);
            }
            return;
        }
        match (e, map) {
            (1, _) => {
                self.do_floor(666, None, 1);
            }
            (4, 6) => {
                self.do_door(666, 6);
            }
            (4, 8) => {
                self.do_floor(666, None, 1);
            }
            _ => self.exit_level(false),
        }
    }
    // ---- §8 ----
    fn icon_explosion(&mut self, x: i32, y: i32) {
        let z = 128i32.wrapping_add(self.draw().wrapping_mul(2 * U));
        let m = self.spawn(x, y, z, MT_ROCKET);
        let d = self.draw();
        self.obj[m].momz = d * 512;
        self.set_state(m, S_ICON_EXPLOSION_1);
        self.smoke_shorten(m, 7);
    }
    fn spit_cube(&mut self, m: Id) {
        self.brain_easy ^= 1;
        if self.skill <= 1 && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let t = self.braintargets[self.braintarget];
        self.braintarget = (self.braintarget + 1) % self.braintargets.len();
        let c = self.monster_missile(m, t, MT_SPAWN_CUBE);
        let (ty, my) = (self.obj[t].y, self.obj[m].y);
        let o = &mut self.obj[c];
        o.target = t;
        o.reaction = idiv(idiv(ty.wrapping_sub(my), o.momy), self.states[o.state as usize].tics);
        self.sound(Src::None, SFX_BOSPIT);
    }
    fn cube_fly(&mut self, m: Id) {
        self.obj[m].reaction = self.obj[m].reaction.wrapping_sub(1);
        if self.obj[m].reaction != 0 {
            return;
        }
        let t = self.obj[m].target;
        let (x, y, z) = if t == NIL { (0, 0, 0) } else { let t = &self.obj[t]; (t.x, t.y, t.z) };
        let f = self.spawn(x, y, z, MT_SPAWN_FIRE);
        self.sound(Src::Obj(f), SFX_TELEPT);
        let r = self.draw();
        let ty = match r {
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
        let n = self.spawn(x, y, z, ty);
        if self.look_for_players(n, true) {
            self.set_state(n, self.info[ty as usize].see);
        }
        let (nx, ny) = (self.obj[n].x, self.obj[n].y);
        self.teleport_move(n, nx, ny);
        self.remove(m);
    }

    pub fn object_action(&mut self, m: Id, a: Action) {
        let me = Src::Obj(m);
        let t = self.obj[m].target;
        match a {
            Action::LookForATarget => self.look(m),
            Action::Chase => self.chase(m),
            Action::ChaseWithHoofStep => {
                self.sound(me, SFX_HOOF);
                self.chase(m)
            }
            Action::ChaseWithMetalStep => {
                self.sound(me, SFX_METAL);
                self.chase(m)
            }
            Action::ChaseWithArachnotronStep => {
                self.sound(me, SFX_BSPWLK);
                self.chase(m)
            }
            Action::FaceTarget => self.face(m),
            Action::ZombiemanShot => {
                if t != NIL {
                    self.face(m);
                    let an = self.obj[m].angle;
                    let slope = self.aim(m, an, GUNRANGE);
                    self.sound(me, SFX_PISTOL);
                    let an = an.wrapping_add(self.spread(20) as u32);
                    let d = self.roll(5, 3);
                    self.shoot(m, an, GUNRANGE, slope, d);
                }
            }
            Action::ShotgunGuyShot | Action::ChaingunnerShot => {
                if t != NIL {
                    self.sound(me, SFX_SHOTGN);
                    self.face(m);
                    self.bullets(m, if a == Action::ShotgunGuyShot { 3 } else { 1 });
                }
            }
            Action::ChaingunnerKeepsFiring => self.keep_firing(m, 40),
            Action::MastermindKeepsFiring => self.keep_firing(m, 10),
            Action::ImpAttack => {
                self.face(m);
                self.strike(m, SFX_CLAW, 8, 3, MT_IMP_SHOT)
            }
            Action::DemonBite => {
                if t == NIL {
                    return;
                }
                self.face(m);
                if self.version < Version::V15 {
                    let d = self.roll(10, 4);
                    let an = self.obj[m].angle;
                    self.shoot(m, an, 64 * U, 0, d);
                } else {
                    self.strike(m, 0, 10, 4, 0)
                }
            }
            Action::CacodemonAttack => {
                self.face(m);
                self.strike(m, 0, 6, 10, MT_CACODEMON_SHOT)
            }
            Action::BaronAttack => self.strike(m, SFX_CLAW, 8, 10, MT_BARON_SHOT),
            Action::CyberdemonRocket => {
                self.face(m);
                self.strike(m, 0, 0, 0, MT_ROCKET)
            }
            Action::ArachnotronShot => {
                self.face(m);
                self.strike(m, 0, 0, 0, MT_ARACHNOTRON_SHOT)
            }
            Action::RevenantSwing => {
                if t != NIL {
                    self.face(m);
                    self.sound(me, SFX_SKESWG);
                }
            }
            Action::RevenantPunch => {
                if t == NIL {
                    return;
                }
                self.face(m);
                if self.in_melee(m) {
                    let d = self.roll(10, 6);
                    self.sound(me, SFX_SKEPCH);
                    self.damage(t, m, m, d);
                }
            }
            Action::RevenantLaunch => {
                if t == NIL {
                    return;
                }
                self.face(m);
                self.obj[m].z = self.obj[m].z.wrapping_add(16 * U);
                let th = self.monster_missile(m, t, MT_REVENANT_MISSILE);
                self.obj[m].z = self.obj[m].z.wrapping_sub(16 * U);
                let o = &mut self.obj[th];
                o.x = o.x.wrapping_add(o.momx);
                o.y = o.y.wrapping_add(o.momy);
                o.tracer = t;
            }
            Action::Homing => self.homing(m),
            Action::MancubusReady => {
                self.face(m);
                self.sound(me, SFX_MANATK);
            }
            Action::MancubusVolley1 => {
                self.face(m);
                self.obj[m].angle = self.obj[m].angle.wrapping_add(SWING);
                self.fat_shot(m, 0);
                self.fat_shot(m, SWING);
            }
            Action::MancubusVolley2 => {
                self.face(m);
                self.obj[m].angle = self.obj[m].angle.wrapping_sub(SWING);
                self.fat_shot(m, 0);
                self.fat_shot(m, (2 * SWING).wrapping_neg());
            }
            Action::MancubusVolley3 => {
                self.face(m);
                self.fat_shot(m, (SWING / 2).wrapping_neg());
                self.fat_shot(m, SWING / 2);
            }
            Action::ArchVileChase => self.vile_chase(m),
            Action::ArchVileStart => self.sound(me, SFX_VILATK),
            Action::ArchVileMark => {
                if t == NIL {
                    return;
                }
                self.face(m);
                let v = self.obj[t];
                let f = self.spawn(v.x, v.x, v.z, MT_ARCH_VILE_FIRE);
                self.obj[m].tracer = f;
                self.obj[f].target = m;
                self.obj[f].tracer = t;
                self.fire_follow(f);
            }
            Action::ArchVileBlast => self.vile_blast(m),
            Action::FireStarts => {
                self.sound(me, SFX_FLAMST);
                self.fire_follow(m);
            }
            Action::FireFollows => self.fire_follow(m),
            Action::FireFollowsWithCrackle => {
                self.sound(me, SFX_FLAME);
                self.fire_follow(m);
            }
            Action::LostSoulCharge => self.charge(m),
            Action::PainElementalAttack => {
                if t != NIL {
                    self.face(m);
                    self.spit_soul(m, self.obj[m].angle);
                }
            }
            Action::PainElementalDeath => {
                self.obj[m].flags &= !MF_SOLID;
                for d in [ANG90, ANG180, ANG270] {
                    self.spit_soul(m, self.obj[m].angle.wrapping_add(d));
                }
            }
            Action::PainSound => {
                let s = self.info[self.obj[m].typ as usize].painsound;
                if s != 0 {
                    self.sound(me, s);
                }
            }
            Action::BecomePassable => self.obj[m].flags &= !MF_SOLID,
            Action::DeathCry => self.death_cry(m),
            Action::GibSound => self.sound(me, SFX_SLOP),
            Action::PlayerDeathCry => {
                let s = if self.doom2() && self.obj[m].health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.sound(me, s);
            }
            Action::Explode => self.blast(m, t, 128),
            Action::BFGRays => self.bfg_rays(m),
            Action::LastBoss => self.last_boss(m),
            Action::LastKeen => {
                self.obj[m].flags &= !MF_SOLID;
                if self.last_of_kind(m) {
                    self.do_door(666, 3);
                }
            }
            Action::IconPain => self.sound(Src::None, SFX_BOSPN),
            Action::IconDeathExplosions => {
                let o = self.obj[m];
                let mut x = o.x.wrapping_sub(196 * U);
                while x < o.x.wrapping_add(320 * U) {
                    self.icon_explosion(x, o.y.wrapping_sub(320 * U));
                    x = x.wrapping_add(8 * U);
                }
                self.sound(Src::None, SFX_BOSDTH);
            }
            Action::IconExplosionAgain => {
                let d = self.spread(11);
                let o = self.obj[m];
                self.icon_explosion(o.x.wrapping_add(d), o.y);
            }
            Action::IconEndsLevel => self.exit_level(false),
            Action::IconWakes => {
                self.braintargets = self
                    .turns
                    .iter()
                    .filter_map(|t| match t {
                        Turn::Obj(i) if !self.obj[*i].removed && self.obj[*i].typ == MT_CUBE_TARGET => Some(*i),
                        _ => None,
                    })
                    .collect();
                self.braintarget = 0;
                self.sound(Src::None, SFX_BOSSIT);
            }
            Action::SpitCube => self.spit_cube(m),
            Action::CubeFlies => self.cube_fly(m),
            Action::CubeFliesWithSound => {
                self.sound(me, SFX_BOSCUB);
                self.cube_fly(m);
            }
            _ => {}
        }
    }
}
