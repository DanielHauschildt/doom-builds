//! Monster AI and mobj action routines (p_enemy.c).
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::p_mobj::*;
use crate::tables::*;

const DI_NODIR: i32 = 8;
static OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
static DIAGS: [i32; 4] = [3, 1, 5, 7];
static XSPEED: [i32; 8] = [FU, 47000, 0, -47000, -FU, -47000, 0, 47000];
static YSPEED: [i32; 8] = [0, 47000, FU, 47000, 0, -47000, -FU, -47000];
pub const MISSILERANGE: i32 = 32 * 64 * FU;
const SKULLSPEED: i32 = 20 * FU;
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0xc00_0000;

impl Game {
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let s = &mut self.sectors[sec];
        if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
            return; // already flooded
        }
        s.validcount = self.validcount;
        s.soundtraversed = soundblocks + 1;
        s.soundtarget = self.soundtarget;
        let (start, n) = (s.linestart, s.linecount);
        for i in start..start + n {
            let l = self.linebuffer[i];
            let flags = self.lines[l].flags;
            if flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.line_opening(l);
            if self.openrange <= 0 {
                continue; // closed door
            }
            let sn = self.lines[l].sidenum;
            let s0 = self.sides[sn[0] as u16 as usize].sector;
            let other = if s0 == sec { self.sides[sn[1] as u16 as usize].sector } else { s0 };
            if flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = target;
        self.validcount += 1;
        let s = self.subsectors[self.m[emitter].subsector].sector;
        self.recursive_sound(s, 0);
    }

    fn dist_to(&self, a: usize, b: usize) -> i32 {
        let (a, b) = (&self.m[a], &self.m[b]);
        aprox_distance(b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y))
    }
    fn angle_to(&self, a: usize, b: usize) -> u32 {
        let (a, b) = (&self.m[a], &self.m[b]);
        point_to_angle2(a.x, a.y, b.x, b.y)
    }

    fn check_melee_range(&mut self, a: usize) -> bool {
        let t = self.m[a].target;
        if t == NIL {
            return false;
        }
        let r = self.res.mobjinfo[self.m[t].typ as usize].radius;
        self.dist_to(a, t) < MELEERANGE - 20 * FU + r && self.check_sight(a, t)
    }

    fn check_missile_range(&mut self, a: usize) -> bool {
        let t = self.m[a].target;
        if !self.check_sight(a, t) {
            return false;
        }
        if self.m[a].flags & MF_JUSTHIT != 0 {
            // the target just hit the enemy, so fight back!
            self.m[a].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.m[a].reactiontime != 0 {
            return false; // do not attack yet
        }
        let typ = self.m[a].typ;
        let mut dist = self.dist_to(a, t) - 64 * FU;
        if self.res.mobjinfo[typ as usize].meleestate == 0 {
            dist -= 128 * FU; // no melee attack, so fire more
        }
        dist >>= 16;
        if typ == MT_VILE && dist > 14 * 64 {
            return false; // too far away
        }
        if typ == MT_UNDEAD {
            if dist < 196 {
                return false; // close for fist attack
            }
            dist >>= 1;
        }
        if typ == MT_CYBORG || typ == MT_SPIDER || typ == MT_SKULL {
            dist >>= 1;
        }
        dist = dist.min(200);
        if typ == MT_CYBORG {
            dist = dist.min(160);
        }
        self.random() >= dist
    }

    /// Moves in the current direction; returns false if the move is blocked.
    fn p_move(&mut self, a: usize) -> bool {
        let dir = self.m[a].movedir;
        if dir == DI_NODIR {
            return false;
        }
        let speed = self.res.mobjinfo[self.m[a].typ as usize].speed;
        let x = self.m[a].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let y = self.m[a].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        if !self.try_move(a, x, y) {
            // open any specials
            if self.m[a].flags & MF_FLOAT != 0 && self.floatok {
                // must adjust height
                if self.m[a].z < self.tmfloorz {
                    self.m[a].z += FLOATSPEED;
                } else {
                    self.m[a].z -= FLOATSPEED;
                }
                self.m[a].flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 {
                return false;
            }
            self.m[a].movedir = DI_NODIR;
            let mut good = false;
            while self.next_spechit() {
                let l = self.spechit[self.numspechit as usize];
                // if the special is not a door that can be opened, return false
                if self.use_special_line(a, l, 0) {
                    good = true;
                }
            }
            return good;
        }
        self.m[a].flags &= !MF_INFLOAT;
        if self.m[a].flags & MF_FLOAT == 0 {
            self.m[a].z = self.m[a].floorz;
        }
        true
    }

    fn try_walk(&mut self, a: usize, dir: i32) -> bool {
        self.m[a].movedir = dir;
        if !self.p_move(a) {
            return false;
        }
        self.m[a].movecount = self.random() & 15;
        true
    }

    fn new_chase_dir(&mut self, a: usize) {
        let t = self.m[a].target;
        if t == NIL {
            panic!("P_NewChaseDir: called with no target");
        }
        let olddir = self.m[a].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.m[t].x.wrapping_sub(self.m[a].x);
        let deltay = self.m[t].y.wrapping_sub(self.m[a].y);
        let mut d1 = if deltax > 10 * FU { 0 } else if deltax < -10 * FU { 4 } else { DI_NODIR };
        let mut d2 = if deltay < -10 * FU { 6 } else if deltay > 10 * FU { 2 } else { DI_NODIR };
        // try direct route
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let dir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.m[a].movedir = dir;
            if dir != turnaround && self.try_walk(a, dir) {
                return;
            }
        }
        // try other directions
        if self.random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turnaround {
            d1 = DI_NODIR;
        }
        if d2 == turnaround {
            d2 = DI_NODIR;
        }
        if d1 != DI_NODIR && self.try_walk(a, d1) {
            return; // either moved forward or attacked
        }
        if d2 != DI_NODIR && self.try_walk(a, d2) {
            return;
        }
        // there is no direct path to the player, so pick another direction
        if olddir != DI_NODIR && self.try_walk(a, olddir) {
            return;
        }
        // randomly determine direction of search
        if self.random() & 1 != 0 {
            for dir in 0..8 {
                if dir != turnaround && self.try_walk(a, dir) {
                    return;
                }
            }
        } else {
            for dir in (0..8).rev() {
                if dir != turnaround && self.try_walk(a, dir) {
                    return;
                }
            }
        }
        if turnaround != DI_NODIR && self.try_walk(a, turnaround) {
            return;
        }
        self.m[a].movedir = DI_NODIR; // can not move
    }

    fn look_for_players(&mut self, a: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.m[a].lastlook - 1) & 3;
        loop {
            let ll = self.m[a].lastlook;
            'next: {
                if !self.playeringame[ll as usize] {
                    break 'next;
                }
                let first2 = c != 2;
                c += 1;
                if !first2 || ll == stop {
                    return false; // done looking
                }
                let (health, mo) = (self.players[ll as usize].health, self.players[ll as usize].mo);
                if health <= 0 || !self.check_sight(a, mo) {
                    break 'next; // dead or out of sight
                }
                if !allaround {
                    let an = self.angle_to(a, mo).wrapping_sub(self.m[a].angle);
                    // if real close, react anyway
                    if an > ANG90 && an < ANG270 && self.dist_to(a, mo) > MELEERANGE {
                        break 'next; // behind back
                    }
                }
                self.m[a].target = mo;
                return true;
            }
            self.m[a].lastlook = (ll + 1) & 3;
        }
    }

    fn a_look(&mut self, a: usize) {
        self.m[a].threshold = 0; // any shot will wake up
        let targ = self.sectors[self.subsectors[self.m[a].subsector].sector].soundtarget;
        let mut see = false;
        if targ != NIL && self.m[targ].flags & MF_SHOOTABLE != 0 {
            self.m[a].target = targ;
            see = self.m[a].flags & MF_AMBUSH == 0 || self.check_sight(a, targ);
        }
        if !see && !self.look_for_players(a, false) {
            return;
        }
        // go into chase state
        let info = self.res.mobjinfo[self.m[a].typ as usize];
        if info.seesound != 0 {
            let s = match info.seesound {
                sfx_posit1 | sfx_posit2 | sfx_posit3 => sfx_posit1 + self.random() % 3,
                sfx_bgsit1 | sfx_bgsit2 => sfx_bgsit1 + self.random() % 2,
                s => s,
            };
            self.boss_sound(a, s);
        }
        self.set_mobj_state(a, info.seestate);
    }

    /// Bosses are heard at full volume.
    fn boss_sound(&mut self, a: usize, s: i32) {
        let t = self.m[a].typ;
        self.sound(if t == MT_SPIDER || t == MT_CYBORG { Org::None } else { Org::Mo(a) }, s);
    }

    fn a_chase(&mut self, a: usize) {
        let info = self.res.mobjinfo[self.m[a].typ as usize];
        if self.m[a].reactiontime != 0 {
            self.m[a].reactiontime -= 1;
        }
        // modify target threshold
        if self.m[a].threshold != 0 {
            let t = self.m[a].target;
            if t == NIL || self.m[t].health <= 0 {
                self.m[a].threshold = 0;
            } else {
                self.m[a].threshold -= 1;
            }
        }
        // turn towards movement direction if not there yet
        let m = &mut self.m[a];
        if m.movedir < 8 {
            m.angle &= 7 << 29;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 {
                m.angle = m.angle.wrapping_sub(ANG90 / 2);
            } else if delta < 0 {
                m.angle = m.angle.wrapping_add(ANG90 / 2);
            }
        }
        let t = m.target;
        if t == NIL || self.m[t].flags & MF_SHOOTABLE == 0 {
            // look for a new target
            if !self.look_for_players(a, true) {
                self.set_mobj_state(a, info.spawnstate);
            }
            return;
        }
        // do not attack twice in a row
        if self.m[a].flags & MF_JUSTATTACKED != 0 {
            self.m[a].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(a);
            }
            return;
        }
        // check for melee attack
        if info.meleestate != 0 && self.check_melee_range(a) {
            if info.attacksound != 0 {
                self.sound_mo(a, info.attacksound);
            }
            self.set_mobj_state(a, info.meleestate);
            return;
        }
        // check for missile attack
        if info.missilestate != 0
            && !(self.gameskill < 4 && !self.fastparm && self.m[a].movecount != 0)
            && self.check_missile_range(a)
        {
            self.set_mobj_state(a, info.missilestate);
            self.m[a].flags |= MF_JUSTATTACKED;
            return;
        }
        // possibly choose another target
        if self.netgame && self.m[a].threshold == 0 {
            let t = self.m[a].target;
            if !self.check_sight(a, t) && self.look_for_players(a, true) {
                return; // got a new target
            }
        }
        // chase towards player
        self.m[a].movecount -= 1;
        if self.m[a].movecount < 0 || !self.p_move(a) {
            self.new_chase_dir(a);
        }
        // make active sound
        if info.activesound != 0 && self.random() < 3 {
            self.sound_mo(a, info.activesound);
        }
    }

    fn a_face_target(&mut self, a: usize) {
        let t = self.m[a].target;
        if t == NIL {
            return;
        }
        self.m[a].flags &= !MF_AMBUSH;
        self.m[a].angle = self.angle_to(a, t);
        if self.m[t].flags & MF_SHADOW != 0 {
            let r = self.subrandom();
            self.m[a].angle = self.m[a].angle.wrapping_add((r << 21) as u32);
        }
    }

    /// Fires `n` bullets in the direction the actor faces.
    fn bullets(&mut self, a: usize, n: i32, sound_first: bool, sfx: i32) {
        if self.m[a].target == NIL {
            return;
        }
        if sound_first {
            self.sound_mo(a, sfx);
        }
        self.a_face_target(a);
        let bangle = self.m[a].angle;
        let slope = self.aim_line_attack(a, bangle, MISSILERANGE);
        if !sound_first {
            self.sound_mo(a, sfx);
        }
        for _ in 0..n {
            let angle = bangle.wrapping_add((self.subrandom() << 20) as u32);
            let damage = (self.random() % 5 + 1) * 3;
            self.line_attack(a, angle, MISSILERANGE, slope, damage);
        }
    }

    fn refire_check(&mut self, a: usize, chance: i32) {
        // keep firing unless target got out of sight
        self.a_face_target(a);
        if self.random() < chance {
            return;
        }
        let t = self.m[a].target;
        if t == NIL || self.m[t].health <= 0 || !self.check_sight(a, t) {
            let s = self.res.mobjinfo[self.m[a].typ as usize].seestate;
            self.set_mobj_state(a, s);
        }
    }

    /// Claw when close (damage = (P_Random()%modulo+1)*mult), else launch a missile (if any).
    fn melee_or_missile(&mut self, a: usize, face: bool, modulo: i32, mult: i32, sfx: i32, missile: i32) {
        let t = self.m[a].target;
        if t == NIL {
            return;
        }
        if face {
            self.a_face_target(a);
        }
        if self.check_melee_range(a) {
            if sfx != 0 {
                self.sound_mo(a, sfx);
            }
            let damage = (self.random() % modulo + 1) * mult;
            self.damage_mobj(t, a, a, damage);
            return;
        }
        if missile >= 0 {
            self.spawn_missile(a, t, missile);
        }
    }

    fn a_skel_missile(&mut self, a: usize) {
        let t = self.m[a].target;
        if t == NIL {
            return;
        }
        self.a_face_target(a);
        self.m[a].z += 16 * FU; // so missile spawns higher
        let mo = self.spawn_missile(a, t, MT_TRACER);
        self.m[a].z -= 16 * FU; // back to normal
        let m = &mut self.m[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = t;
    }

    fn a_tracer(&mut self, a: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        // spawn a puff of smoke behind the rocket
        let (x, y, z) = (self.m[a].x, self.m[a].y, self.m[a].z);
        self.spawn_puff(x, y, z);
        let (mx, my) = (self.m[a].momx, self.m[a].momy);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.m[th].momz = FU;
        self.shorten_tics(th, 3);
        // adjust direction
        let dest = self.m[a].tracer;
        if dest == NIL || self.m[dest].health <= 0 {
            return;
        }
        let exact = self.angle_to(a, dest);
        let dist = self.dist_to(a, dest);
        let dz = self.m[dest].z;
        let speed = self.res.mobjinfo[self.m[a].typ as usize].speed;
        let m = &mut self.m[a];
        if exact != m.angle {
            if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                m.angle = m.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(m.angle) < 0x8000_0000 {
                    m.angle = exact;
                }
            } else {
                m.angle = m.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                    m.angle = exact;
                }
            }
        }
        m.momx = fmul(speed, fcos(fa(m.angle)));
        m.momy = fmul(speed, fsin(fa(m.angle)));
        // change slope
        let dist = (dist / speed).max(1);
        let slope = dz.wrapping_add(40 * FU).wrapping_sub(m.z) / dist;
        if slope < m.momz {
            m.momz -= FU / 8;
        } else {
            m.momz += FU / 8;
        }
    }

    /// Looks for a corpse to raise at the position the vile is about to enter.
    fn vile_check(&mut self, t: usize) -> bool {
        let m = &self.m[t];
        let info = &self.res.mobjinfo[m.typ as usize];
        if m.flags & MF_CORPSE == 0 || m.tics != -1 || info.raisestate == S_NULL {
            return true;
        }
        let maxdist = info.radius + self.res.mobjinfo[MT_VILE as usize].radius;
        if (m.x - self.viletryx).abs() > maxdist || (m.y - self.viletryy).abs() > maxdist {
            return true; // not actually touching
        }
        self.corpsehit = t;
        let m = &mut self.m[t];
        m.momx = 0;
        m.momy = 0;
        m.height <<= 2;
        let (x, y) = (m.x, m.y);
        let check = self.check_position(t, x, y);
        self.m[t].height >>= 2;
        !check // got one, so stop checking
    }

    fn a_vile_chase(&mut self, a: usize) {
        let dir = self.m[a].movedir;
        if dir != DI_NODIR {
            // check for corpses to raise
            let speed = self.res.mobjinfo[self.m[a].typ as usize].speed;
            self.viletryx = self.m[a].x.wrapping_add(speed * XSPEED[dir as usize]);
            self.viletryy = self.m[a].y.wrapping_add(speed * YSPEED[dir as usize]);
            let b = |v: i32, o: i32, r: i32| v.wrapping_sub(o).wrapping_add(r) >> 23;
            let r = 64 * FU;
            let (xl, xh) = (b(self.viletryx, self.bmaporgx, -r), b(self.viletryx, self.bmaporgx, r));
            let (yl, yh) = (b(self.viletryy, self.bmaporgy, -r), b(self.viletryy, self.bmaporgy, r));
            for bx in xl..=xh {
                for by in yl..=yh {
                    if self.block_things(bx, by, Game::vile_check) {
                        continue;
                    }
                    // got one!
                    let c = self.corpsehit;
                    let temp = self.m[a].target;
                    self.m[a].target = c;
                    self.a_face_target(a);
                    self.m[a].target = temp;
                    self.set_mobj_state(a, S_VILE_HEAL1);
                    self.sound_mo(c, sfx_slop);
                    let info = self.res.mobjinfo[self.m[c].typ as usize];
                    self.set_mobj_state(c, info.raisestate);
                    let m = &mut self.m[c];
                    m.height <<= 2;
                    m.flags = info.flags;
                    m.health = info.spawnhealth;
                    m.target = NIL;
                    return;
                }
            }
        }
        self.a_chase(a);
    }

    /// Keep fire in front of player unless out of sight.
    fn a_fire(&mut self, a: usize) {
        let dest = self.m[a].tracer;
        if dest == NIL {
            return;
        }
        let t = self.m[a].target;
        let t = if t == NIL { 0 } else { t };
        // don't move it if the vile lost sight
        if !self.check_sight(t, dest) {
            return;
        }
        let an = fa(self.m[dest].angle);
        self.unset_thing_position(a);
        let (x, y, z) = (self.m[dest].x, self.m[dest].y, self.m[dest].z);
        let m = &mut self.m[a];
        m.x = x.wrapping_add(fmul(24 * FU, fcos(an)));
        m.y = y.wrapping_add(fmul(24 * FU, fsin(an)));
        m.z = z;
        self.set_thing_position(a);
    }

    fn a_vile_target(&mut self, a: usize) {
        let t = self.m[a].target;
        if t == NIL {
            return;
        }
        self.a_face_target(a);
        let (x, z) = (self.m[t].x, self.m[t].z);
        let fog = self.spawn_mobj(x, x, z, MT_FIRE); // sic: x is used for y
        self.m[a].tracer = fog;
        self.m[fog].target = a;
        self.m[fog].tracer = t;
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, a: usize) {
        let t = self.m[a].target;
        if t == NIL {
            return;
        }
        self.a_face_target(a);
        if !self.check_sight(a, t) {
            return;
        }
        self.sound_mo(a, sfx_barexp);
        self.damage_mobj(t, a, a, 20);
        let mass = self.res.mobjinfo[self.m[t].typ as usize].mass;
        self.m[t].momz = 1000 * FU / mass;
        let an = fa(self.m[a].angle);
        let fire = self.m[a].tracer;
        if fire == NIL {
            return;
        }
        // move the fire between the vile and the player
        self.m[fire].x = self.m[t].x.wrapping_sub(fmul(24 * FU, fcos(an)));
        self.m[fire].y = self.m[t].y.wrapping_sub(fmul(24 * FU, fsin(an)));
        self.radius_attack(fire, a, 70);
    }

    fn fat_shot(&mut self, a: usize, spread: u32) {
        let t = self.m[a].target;
        let t = if t == NIL { 0 } else { t };
        let mo = self.spawn_missile(a, t, MT_FATSHOT);
        if spread != 0 {
            let speed = self.res.mobjinfo[MT_FATSHOT as usize].speed;
            let m = &mut self.m[mo];
            m.angle = m.angle.wrapping_add(spread);
            m.momx = fmul(speed, fcos(fa(m.angle)));
            m.momy = fmul(speed, fsin(fa(m.angle)));
        }
    }

    fn a_skull_attack(&mut self, a: usize) {
        let d = self.m[a].target;
        if d == NIL {
            return;
        }
        self.m[a].flags |= MF_SKULLFLY;
        let s = self.res.mobjinfo[self.m[a].typ as usize].attacksound;
        self.sound_mo(a, s);
        self.a_face_target(a);
        let an = fa(self.m[a].angle);
        let dist = (self.dist_to(a, d) / SKULLSPEED).max(1);
        let dz = self.m[d].z.wrapping_add(self.m[d].height >> 1);
        let m = &mut self.m[a];
        m.momx = fmul(SKULLSPEED, fcos(an));
        m.momy = fmul(SKULLSPEED, fsin(an));
        m.momz = dz.wrapping_sub(m.z) / dist;
    }

    fn pain_shoot_skull(&mut self, a: usize, angle: u32) {
        // if there are already 20 skulls on the level, don't spit another one
        if self.live_mobjs().iter().filter(|&&i| self.m[i].typ == MT_SKULL).count() > 20 {
            return;
        }
        let an = fa(angle);
        let r = self.res.mobjinfo[self.m[a].typ as usize].radius + self.res.mobjinfo[MT_SKULL as usize].radius;
        let prestep = 4 * FU + 3 * r / 2;
        let x = self.m[a].x.wrapping_add(fmul(prestep, fcos(an)));
        let y = self.m[a].y.wrapping_add(fmul(prestep, fsin(an)));
        let z = self.m[a].z.wrapping_add(8 * FU);
        let n = self.spawn_mobj(x, y, z, MT_SKULL);
        if !self.try_move(n, x, y) {
            self.damage_mobj(n, a, a, 10000); // kill it immediately
            return;
        }
        self.m[n].target = self.m[a].target;
        self.a_skull_attack(n);
    }

    fn a_boss_death(&mut self, a: usize) {
        let typ = self.m[a].typ;
        let (ep, map) = (self.gameepisode, self.gamemap);
        if self.res.commercial {
            if map != 7 || (typ != MT_FATSO && typ != MT_BABY) {
                return;
            }
        } else if self.res.ultimate {
            let ok = match ep {
                1 => map == 8 && typ == MT_BRUISER,
                2 => map == 8 && typ == MT_CYBORG,
                3 => map == 8 && typ == MT_SPIDER,
                4 => (map == 6 && typ == MT_CYBORG) || (map == 8 && typ == MT_SPIDER),
                _ => map == 8,
            };
            if !ok {
                return;
            }
        } else if map != 8 || (typ == MT_BRUISER && ep != 1) {
            return;
        }
        // make sure there is a player alive for victory
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        // see if all bosses are dead
        if self.live_mobjs().iter().any(|&i| i != a && self.m[i].typ == typ && self.m[i].health > 0) {
            return;
        }
        // victory!
        if self.res.commercial {
            if typ == MT_FATSO {
                self.do_floor_tag(666, NIL, crate::p_spec::FL_LOWER_TO_LOWEST);
            } else {
                self.do_floor_tag(667, NIL, crate::p_spec::FL_RAISE_TO_TEXTURE);
            }
            return;
        }
        match (ep, map) {
            (1, _) | (4, 8) => {
                self.do_floor_tag(666, NIL, crate::p_spec::FL_LOWER_TO_LOWEST);
            }
            (4, 6) => {
                self.do_door_tag(666, crate::p_spec::DR_BLAZE_OPEN);
            }
            _ => self.exit_level(false),
        }
    }

    fn a_keen_die(&mut self, a: usize) {
        self.m[a].flags &= !MF_SOLID;
        let typ = self.m[a].typ;
        if self.live_mobjs().iter().any(|&i| i != a && self.m[i].typ == typ && self.m[i].health > 0) {
            return; // other Keen not dead
        }
        self.do_door_tag(666, crate::p_spec::DR_OPEN);
    }

    fn brain_rocket(&mut self, x: i32, y: i32) {
        let z = 128 + self.random() * 2 * FU;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.m[th].momz = self.random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        self.shorten_tics(th, 7);
    }

    fn a_brain_spit(&mut self, a: usize) {
        self.braineasy = !self.braineasy;
        if self.gameskill <= 1 && !self.braineasy {
            return;
        }
        if self.braintargets.is_empty() {
            panic!("A_BrainSpit: numbraintargets was 0 (vanilla crashes here)");
        }
        // shoot a cube at current target
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.spawn_missile(a, targ, MT_SPAWNSHOT);
        self.m[n].target = targ;
        let tics = self.res.states[self.m[n].state as usize].tics;
        self.m[n].reactiontime = (self.m[targ].y.wrapping_sub(self.m[a].y) / self.m[n].momy) / tics;
        self.sound(Org::None, sfx_bospit);
    }

    fn a_spawn_fly(&mut self, a: usize) {
        self.m[a].reactiontime -= 1;
        if self.m[a].reactiontime != 0 {
            return; // still flying
        }
        let t = self.m[a].target;
        let t = if t == NIL { 0 } else { t };
        let (x, y, z) = (self.m[t].x, self.m[t].y, self.m[t].z);
        // first spawn teleport fog
        let fog = self.spawn_mobj(x, y, z, MT_SPAWNFIRE);
        self.sound_mo(fog, sfx_telept);
        // randomly select monster to spawn
        let typ = match self.random() {
            0..=49 => MT_TROOP,
            50..=89 => MT_SERGEANT,
            90..=119 => MT_SHADOWS,
            120..=129 => MT_PAIN,
            130..=159 => MT_HEAD,
            160..=161 => MT_VILE,
            162..=171 => MT_UNDEAD,
            172..=191 => MT_BABY,
            192..=221 => MT_FATSO,
            222..=245 => MT_KNIGHT,
            _ => MT_BRUISER,
        };
        let n = self.spawn_mobj(x, y, z, typ);
        if self.look_for_players(n, true) {
            let s = self.res.mobjinfo[typ as usize].seestate;
            self.set_mobj_state(n, s);
        }
        // telefrag anything in this spot
        let (x, y) = (self.m[n].x, self.m[n].y);
        self.teleport_move(n, x, y);
        self.remove_mobj(a); // remove self (i.e., cube)
    }

    pub fn mobj_action(&mut self, a: usize, act: A) {
        let t = self.m[a].target;
        match act {
            A::Look => self.a_look(a),
            A::Chase => self.a_chase(a),
            A::FaceTarget => self.a_face_target(a),
            A::PosAttack => self.bullets(a, 1, false, sfx_pistol),
            A::SPosAttack => self.bullets(a, 3, true, sfx_shotgn),
            A::CPosAttack => self.bullets(a, 1, true, sfx_shotgn),
            A::CPosRefire => self.refire_check(a, 40),
            A::SpidRefire => self.refire_check(a, 10),
            A::BspiAttack | A::CyberAttack => {
                if t != NIL {
                    self.a_face_target(a);
                    self.spawn_missile(a, t, if act == A::BspiAttack { MT_ARACHPLAZ } else { MT_ROCKET });
                }
            }
            A::TroopAttack => self.melee_or_missile(a, true, 8, 3, sfx_claw, MT_TROOPSHOT),
            A::SargAttack => self.melee_or_missile(a, true, 10, 4, 0, -1),
            A::HeadAttack => self.melee_or_missile(a, true, 6, 10, 0, MT_HEADSHOT),
            A::BruisAttack => self.melee_or_missile(a, false, 8, 10, sfx_claw, MT_BRUISERSHOT),
            A::SkelMissile => self.a_skel_missile(a),
            A::Tracer => self.a_tracer(a),
            A::SkelWhoosh => {
                if t != NIL {
                    self.a_face_target(a);
                    self.sound_mo(a, sfx_skeswg);
                }
            }
            A::SkelFist => {
                if t != NIL {
                    self.a_face_target(a);
                    if self.check_melee_range(a) {
                        let damage = (self.random() % 10 + 1) * 6;
                        self.sound_mo(a, sfx_skepch);
                        self.damage_mobj(t, a, a, damage);
                    }
                }
            }
            A::VileChase => self.a_vile_chase(a),
            A::VileStart => self.sound_mo(a, sfx_vilatk),
            A::StartFire => {
                self.sound_mo(a, sfx_flamst);
                self.a_fire(a);
            }
            A::FireCrackle => {
                self.sound_mo(a, sfx_flame);
                self.a_fire(a);
            }
            A::Fire => self.a_fire(a),
            A::VileTarget => self.a_vile_target(a),
            A::VileAttack => self.a_vile_attack(a),
            A::FatRaise => {
                self.a_face_target(a);
                self.sound_mo(a, sfx_manatk);
            }
            A::FatAttack1 => {
                self.a_face_target(a);
                // change direction to ...
                self.m[a].angle = self.m[a].angle.wrapping_add(FATSPREAD);
                self.fat_shot(a, 0);
                self.fat_shot(a, FATSPREAD);
            }
            A::FatAttack2 => {
                self.a_face_target(a);
                // now here choose opposite deviation
                self.m[a].angle = self.m[a].angle.wrapping_sub(FATSPREAD);
                self.fat_shot(a, 0);
                self.fat_shot(a, (FATSPREAD * 2).wrapping_neg());
            }
            A::FatAttack3 => {
                self.a_face_target(a);
                self.fat_shot(a, (FATSPREAD / 2).wrapping_neg());
                self.fat_shot(a, FATSPREAD / 2);
            }
            A::SkullAttack => self.a_skull_attack(a),
            A::PainAttack => {
                if t != NIL {
                    self.a_face_target(a);
                    let an = self.m[a].angle;
                    self.pain_shoot_skull(a, an);
                }
            }
            A::PainDie => {
                self.m[a].flags &= !MF_SOLID;
                let an = self.m[a].angle;
                self.pain_shoot_skull(a, an.wrapping_add(ANG90));
                self.pain_shoot_skull(a, an.wrapping_add(ANG180));
                self.pain_shoot_skull(a, an.wrapping_add(ANG270));
            }
            A::Scream => {
                let s = match self.res.mobjinfo[self.m[a].typ as usize].deathsound {
                    0 => return,
                    sfx_podth1 | sfx_podth2 | sfx_podth3 => sfx_podth1 + self.random() % 3,
                    sfx_bgdth1 | sfx_bgdth2 => sfx_bgdth1 + self.random() % 2,
                    s => s,
                };
                self.boss_sound(a, s);
            }
            A::XScream => self.sound_mo(a, sfx_slop),
            A::Pain => {
                let s = self.res.mobjinfo[self.m[a].typ as usize].painsound;
                if s != 0 {
                    self.sound_mo(a, s);
                }
            }
            A::Fall => self.m[a].flags &= !MF_SOLID, // can be walked over
            A::Explode => self.radius_attack(a, t, 128),
            A::BossDeath => self.a_boss_death(a),
            A::KeenDie => self.a_keen_die(a),
            A::Hoof => {
                self.sound_mo(a, sfx_hoof);
                self.a_chase(a);
            }
            A::Metal => {
                self.sound_mo(a, sfx_metal);
                self.a_chase(a);
            }
            A::BabyMetal => {
                self.sound_mo(a, sfx_bspwlk);
                self.a_chase(a);
            }
            A::BrainAwake => {
                // find all the target spots
                self.braintargets =
                    self.live_mobjs().into_iter().filter(|&i| self.m[i].typ == MT_BOSSTARGET).collect();
                self.braintargeton = 0;
                self.sound(Org::None, sfx_bossit);
            }
            A::BrainPain => self.sound(Org::None, sfx_bospn),
            A::BrainScream => {
                let (bx, by) = (self.m[a].x, self.m[a].y);
                let mut x = bx.wrapping_sub(196 * FU);
                while x < bx.wrapping_add(320 * FU) {
                    self.brain_rocket(x, by.wrapping_sub(320 * FU));
                    x += 8 * FU;
                }
                self.sound(Org::None, sfx_bosdth);
            }
            A::BrainExplode => {
                let x = self.m[a].x.wrapping_add(self.subrandom() * 2048);
                let y = self.m[a].y;
                self.brain_rocket(x, y);
            }
            A::BrainDie => self.exit_level(false),
            A::BrainSpit => self.a_brain_spit(a),
            A::SpawnSound => {
                self.sound_mo(a, sfx_boscub);
                self.a_spawn_fly(a);
            }
            A::SpawnFly => self.a_spawn_fly(a),
            A::PlayerScream => {
                // if the player dies less than -50% without gibbing
                let gib = self.res.commercial && self.m[a].health < -50;
                self.sound_mo(a, if gib { sfx_pdiehi } else { sfx_pldeth });
            }
            A::BFGSpray => self.a_bfg_spray(a),
            // weapon actions are only valid in player sprite states
            _ => eprintln!("mobj state {} has a weapon action", self.m[a].state),
        }
    }
}
