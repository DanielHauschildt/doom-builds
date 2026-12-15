// Monster AI (p_enemy.c)
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::maputl::ThingFunc;

pub const DI_EAST: i32 = 0;
pub const DI_NORTHEAST: i32 = 1;
pub const DI_NORTH: i32 = 2;
pub const DI_NORTHWEST: i32 = 3;
pub const DI_WEST: i32 = 4;
pub const DI_SOUTHWEST: i32 = 5;
pub const DI_SOUTH: i32 = 6;
pub const DI_SOUTHEAST: i32 = 7;
pub const DI_NODIR: i32 = 8;

const OPPOSITE: [i32; 9] = [DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST, DI_EAST, DI_NORTHEAST, DI_NORTH, DI_NORTHWEST, DI_NODIR];
const DIAGS: [i32; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];
pub const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
pub const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

const SKULLSPEED: Fixed = 20 * FRACUNIT;
const FATSPREAD: Angle = ANG90 / 8;
const TRACEANGLE: Angle = 0x0C000000;

// floor / door type constants used here
use crate::spec::{FLOOR_LOWER_TO_LOWEST, FLOOR_RAISE_TO_TEXTURE, DOOR_OPEN, DOOR_BLAZE_OPEN};

impl Game {
    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.sector_of(emitter);
        self.recursive_sound(sec, 0);
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        if self.sectors[sec].validcount == self.validcount && self.sectors[sec].soundtraversed <= soundblocks + 1 {
            return;
        }
        self.sectors[sec].validcount = self.validcount;
        self.sectors[sec].soundtraversed = soundblocks + 1;
        self.sectors[sec].soundtarget = self.soundtarget;
        for i in 0..self.sectors[sec].linecount {
            let check = self.sector_line(sec, i);
            if self.lines[check].flags & ML_TWOSIDED == 0 { continue; }
            self.line_opening(check);
            if self.openrange <= 0 { continue; }
            let s0 = self.lines[check].sidenum[0] as usize;
            let s1 = self.lines[check].sidenum[1] as usize;
            let other = if self.sides[s0].sector == sec { self.sides[s1].sector } else { self.sides[s0].sector };
            if self.lines[check].flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 { self.recursive_sound(other, 1); }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn check_melee_range(&mut self, actor: usize) -> bool {
        let pl = match self.mobjs[actor].target { Some(t) => t, None => return false };
        let dist = aprox_distance(self.mobjs[pl].x.wrapping_sub(self.mobjs[actor].x), self.mobjs[pl].y.wrapping_sub(self.mobjs[actor].y));
        let range = if self.gameversion < EXE_DOOM_1_5 { MELEERANGE } else { MELEERANGE - 20 * FRACUNIT + self.info(pl).radius };
        if dist >= range { return false; }
        if !self.check_sight(actor, pl) { return false; }
        true
    }

    fn check_missile_range(&mut self, actor: usize) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) { return false; }
        if self.mobjs[actor].flags & MF_JUSTHIT != 0 {
            self.mobjs[actor].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mobjs[actor].reactiontime != 0 { return false; }
        let mut dist = aprox_distance(self.mobjs[actor].x.wrapping_sub(self.mobjs[t].x), self.mobjs[actor].y.wrapping_sub(self.mobjs[t].y)).wrapping_sub(64 * FRACUNIT);
        if self.info(actor).meleestate == S_NULL { dist = dist.wrapping_sub(128 * FRACUNIT); }
        dist >>= 16;
        let ty = self.mobjs[actor].type_;
        if ty == MT_VILE && dist > 14 * 64 { return false; }
        if ty == MT_UNDEAD {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if ty == MT_CYBORG || ty == MT_SPIDER || ty == MT_SKULL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if ty == MT_CYBORG && dist > 160 { dist = 160; }
        if self.p_random() < dist { return false; }
        true
    }

    fn p_move(&mut self, actor: usize) -> bool {
        let md = self.mobjs[actor].movedir;
        if md == DI_NODIR { return false; }
        if md as u32 >= 8 { crate::fatal("Weird actor->movedir!"); }
        let speed = self.info(actor).speed;
        let tryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        let ok = self.try_move(actor, tryx, tryy);
        if !ok {
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.floatok {
                if self.mobjs[actor].z < self.tmfloorz { self.mobjs[actor].z += FLOATSPEED; }
                else { self.mobjs[actor].z -= FLOATSPEED; }
                self.mobjs[actor].flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 { return false; }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let old = self.numspechit;
                self.numspechit -= 1;
                if old <= 0 { break; }
                let ld = self.spechit[self.numspechit as usize];
                if self.use_special_line(actor, ld, 0) { good = true; }
            }
            return good;
        } else {
            self.mobjs[actor].flags &= !MF_INFLOAT;
        }
        if self.mobjs[actor].flags & MF_FLOAT == 0 { self.mobjs[actor].z = self.mobjs[actor].floorz; }
        true
    }

    fn try_walk(&mut self, actor: usize) -> bool {
        if !self.p_move(actor) { return false; }
        self.mobjs[actor].movecount = self.p_random() & 15;
        true
    }

    fn new_chase_dir(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => crate::fatal("P_NewChaseDir: called with no target") };
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.mobjs[t].x.wrapping_sub(self.mobjs[actor].x);
        let deltay = self.mobjs[t].y.wrapping_sub(self.mobjs[actor].y);
        let mut d1 = if deltax > 10 * FRACUNIT { DI_EAST } else if deltax < -10 * FRACUNIT { DI_WEST } else { DI_NODIR };
        let mut d2 = if deltay < -10 * FRACUNIT { DI_SOUTH } else if deltay > 10 * FRACUNIT { DI_NORTH } else { DI_NODIR };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.mobjs[actor].movedir = DIAGS[idx];
            if self.mobjs[actor].movedir != turnaround && self.try_walk(actor) { return; }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turnaround { d1 = DI_NODIR; }
        if d2 == turnaround { d2 = DI_NODIR; }
        if d1 != DI_NODIR {
            self.mobjs[actor].movedir = d1;
            if self.try_walk(actor) { return; }
        }
        if d2 != DI_NODIR {
            self.mobjs[actor].movedir = d2;
            if self.try_walk(actor) { return; }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor].movedir = olddir;
            if self.try_walk(actor) { return; }
        }
        if self.p_random() & 1 != 0 {
            for tdir in DI_EAST..=DI_SOUTHEAST {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        } else {
            for tdir in (DI_EAST..=DI_SOUTHEAST).rev() {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[actor].movedir = turnaround;
            if self.try_walk(actor) { return; }
        }
        self.mobjs[actor].movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, actor: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook;
            'next: {
                if !self.playeringame[ll as usize] { break 'next; }
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop { return false; }
                let pn = ll as usize;
                if self.players[pn].health <= 0 { break 'next; }
                let pmo = match self.players[pn].mo { Some(m) => m, None => break 'next };
                if !self.check_sight(actor, pmo) { break 'next; }
                if !allaround {
                    let an = point_to_angle2(self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[pmo].x, self.mobjs[pmo].y).wrapping_sub(self.mobjs[actor].angle);
                    if an > ANG90 && an < ANG270 {
                        let dist = aprox_distance(self.mobjs[pmo].x.wrapping_sub(self.mobjs[actor].x), self.mobjs[pmo].y.wrapping_sub(self.mobjs[actor].y));
                        if dist > MELEERANGE { break 'next; }
                    }
                }
                self.mobjs[actor].target = Some(pmo);
                return true;
            }
            self.mobjs[actor].lastlook = (self.mobjs[actor].lastlook + 1) & 3;
        }
    }

    fn a_look(&mut self, actor: usize) {
        self.mobjs[actor].threshold = 0;
        let sec = self.sector_of(actor);
        let targ = self.sectors[sec].soundtarget;
        let mut see = false;
        if let Some(t) = targ {
            if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor].target = Some(t);
                if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                    if self.check_sight(actor, t) { see = true; }
                } else {
                    see = true;
                }
            }
        }
        if !see && !self.look_for_players(actor, false) { return; }
        let info = *self.info(actor);
        if info.seesound != 0 {
            let sound = match info.seesound {
                x if x == sfx_posit1 || x == sfx_posit2 || x == sfx_posit3 => sfx_posit1 + self.p_random() % 3,
                x if x == sfx_bgsit1 || x == sfx_bgsit2 => sfx_bgsit1 + self.p_random() % 2,
                x => x,
            };
            let ty = self.mobjs[actor].type_;
            if ty == MT_SPIDER || ty == MT_CYBORG { self.start_sound(SoundOrigin::None, sound); }
            else { self.mobj_sound(actor, sound); }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    fn a_chase(&mut self, actor: usize) {
        if self.mobjs[actor].reactiontime != 0 { self.mobjs[actor].reactiontime -= 1; }
        if self.mobjs[actor].threshold != 0 {
            let gone = match self.mobjs[actor].target { None => true, Some(t) => self.mobjs[t].health <= 0 };
            if self.gameversion > EXE_DOOM_1_2 && gone { self.mobjs[actor].threshold = 0; }
            else { self.mobjs[actor].threshold -= 1; }
        }
        if self.mobjs[actor].movedir < 8 {
            let m = &mut self.mobjs[actor];
            m.angle &= 0xE0000000;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 { m.angle = m.angle.wrapping_sub(ANG45); }
            else if delta < 0 { m.angle = m.angle.wrapping_add(ANG45); }
        }
        let tgt_ok = match self.mobjs[actor].target { None => false, Some(t) => self.mobjs[t].flags & MF_SHOOTABLE != 0 };
        if !tgt_ok {
            if self.look_for_players(actor, true) { return; }
            let ss = self.info(actor).spawnstate;
            self.set_mobj_state(actor, ss);
            return;
        }
        if self.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUSTATTACKED;
            if self.gameskill != SK_NIGHTMARE && !self.fastparm { self.new_chase_dir(actor); }
            return;
        }
        let info = *self.info(actor);
        if info.meleestate != S_NULL && self.check_melee_range(actor) {
            if info.attacksound != 0 { self.mobj_sound(actor, info.attacksound); }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        'nomissile: {
            if info.missilestate != S_NULL {
                if self.gameskill < SK_NIGHTMARE && !self.fastparm && self.mobjs[actor].movecount != 0 { break 'nomissile; }
                if !self.check_missile_range(actor) { break 'nomissile; }
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor].threshold == 0 {
            let t = self.mobjs[actor].target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) { return; }
        }
        self.mobjs[actor].movecount -= 1;
        if self.mobjs[actor].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.mobj_sound(actor, info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        self.mobjs[actor].angle = point_to_angle2(self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[t].x, self.mobjs[t].y);
        if self.mobjs[t].flags & MF_SHADOW != 0 {
            let r = self.p_subrandom();
            self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add((r << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.mobj_sound(actor, sfx_pistol);
        angle = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: usize, n: i32) {
        if self.mobjs[actor].target.is_none() { return; }
        self.mobj_sound(actor, sfx_shotgn);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..n {
            let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_refire_generic(&mut self, actor: usize, thresh: i32) {
        self.a_face_target(actor);
        if self.p_random() < thresh { return; }
        let lose = match self.mobjs[actor].target {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if lose {
            let ss = self.info(actor).seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn melee_or_missile(&mut self, actor: usize, sound: Option<i32>, modn: i32, mult: i32, missile: i32, face: bool) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        if face { self.a_face_target(actor); }
        if self.check_melee_range(actor) {
            if let Some(s) = sound { self.mobj_sound(actor, s); }
            let damage = (self.p_random() % modn + 1) * mult;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, t, missile);
    }

    fn a_sarg_attack(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.gameversion >= EXE_DOOM_1_5 {
            if !self.check_melee_range(actor) { return; }
        }
        let damage = ((self.p_random() % 10) + 1) * 4;
        if self.gameversion <= EXE_DOOM_1_2 {
            let a = self.mobjs[actor].angle;
            self.line_attack(actor, a, MELEERANGE, 0, damage);
        } else {
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_skel_missile(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        self.mobjs[actor].z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, t, MT_TRACER);
        self.mobjs[actor].z -= 16 * FRACUNIT;
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    fn a_tracer(&mut self, actor: usize) {
        if self.gametic & 3 != 0 { return; }
        let (x, y, z) = (self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[actor].z);
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(self.mobjs[actor].momx), y.wrapping_sub(self.mobjs[actor].momy), z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        let dest = match self.mobjs[actor].tracer { Some(d) => d, None => return };
        if self.mobjs[dest].health <= 0 { return; }
        let exact = point_to_angle2(self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[dest].x, self.mobjs[dest].y);
        let m = &mut self.mobjs[actor];
        if exact != m.angle {
            if exact.wrapping_sub(m.angle) > 0x80000000 {
                m.angle = m.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(m.angle) < 0x80000000 { m.angle = exact; }
            } else {
                m.angle = m.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(m.angle) > 0x80000000 { m.angle = exact; }
            }
        }
        let f = fine(self.mobjs[actor].angle);
        let speed = self.info(actor).speed;
        self.mobjs[actor].momx = fixed_mul(speed, finecosine(f));
        self.mobjs[actor].momy = fixed_mul(speed, finesine(f));
        let mut dist = aprox_distance(self.mobjs[dest].x.wrapping_sub(self.mobjs[actor].x), self.mobjs[dest].y.wrapping_sub(self.mobjs[actor].y)) / speed;
        if dist < 1 { dist = 1; }
        let slope = self.mobjs[dest].z.wrapping_add(40 * FRACUNIT).wrapping_sub(self.mobjs[actor].z) / dist;
        if slope < self.mobjs[actor].momz { self.mobjs[actor].momz -= FRACUNIT / 8; }
        else { self.mobjs[actor].momz += FRACUNIT / 8; }
    }

    pub fn pit_vile_check(&mut self, thing: usize) -> bool {
        if self.mobjs[thing].flags & MF_CORPSE == 0 { return true; }
        if self.mobjs[thing].tics != -1 { return true; }
        let info = *self.info(thing);
        if info.raisestate == S_NULL { return true; }
        let maxdist = info.radius + self.mobjinfo[MT_VILE as usize].radius;
        if self.mobjs[thing].x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist
            || self.mobjs[thing].y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist { return true; }
        self.corpsehit = thing;
        self.mobjs[thing].momx = 0;
        self.mobjs[thing].momy = 0;
        self.mobjs[thing].height <<= 2;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        let check = self.check_position(thing, x, y);
        self.mobjs[thing].height >>= 2;
        if !check { return true; }
        false
    }

    fn a_vile_chase(&mut self, actor: usize) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR {
            let speed = self.info(actor).speed;
            self.viletryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let xl = (self.viletryx.wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let xh = (self.viletryx.wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yl = (self.viletryy.wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yh = (self.viletryy.wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            self.vileobj = actor;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, ThingFunc::VileCheck) {
                        let ch = self.corpsehit;
                        let temp = self.mobjs[actor].target;
                        self.mobjs[actor].target = Some(ch);
                        self.a_face_target(actor);
                        self.mobjs[actor].target = temp;
                        self.set_mobj_state(actor, S_VILE_HEAL1);
                        self.mobj_sound(ch, sfx_slop);
                        let info = *self.info(ch);
                        self.set_mobj_state(ch, info.raisestate);
                        let c = &mut self.mobjs[ch];
                        c.height <<= 2;
                        c.flags = info.flags;
                        c.health = info.spawnhealth;
                        c.target = None;
                        return;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    fn a_vile_target(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_fire(&mut self, actor: usize) {
        let dest = match self.mobjs[actor].tracer { Some(d) => d, None => return };
        let vile = match self.mobjs[actor].target { Some(v) => v, None => return };
        if !self.check_sight(vile, dest) { return; }
        let an = fine(self.mobjs[dest].angle);
        self.unset_thing_position(actor);
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        self.mobjs[actor].x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.mobjs[actor].y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.mobjs[actor].z = dz;
        self.set_thing_position(actor);
    }

    fn a_vile_attack(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) { return; }
        self.mobj_sound(actor, sfx_barexp);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info(t).mass;
        self.mobjs[t].momz = 1000 * FRACUNIT / mass;
        let an = fine(self.mobjs[actor].angle);
        let fire = match self.mobjs[actor].tracer { Some(f) => f, None => return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.mobjs[fire].y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    fn fat_shot(&mut self, actor: usize, delta: i64) {
        let t = self.mobjs[actor].target.unwrap_or(actor);
        let mo = self.spawn_missile(actor, t, MT_FATSHOT);
        let m = &mut self.mobjs[mo];
        m.angle = m.angle.wrapping_add(delta as i32 as u32);
        let an = fine(m.angle);
        let speed = self.mobjinfo[m.type_ as usize].speed;
        let m = &mut self.mobjs[mo];
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    fn a_skull_attack(&mut self, actor: usize) {
        let dest = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let snd = self.info(actor).attacksound;
        self.mobj_sound(actor, snd);
        self.a_face_target(actor);
        let an = fine(self.mobjs[actor].angle);
        self.mobjs[actor].momx = fixed_mul(SKULLSPEED, finecosine(an));
        self.mobjs[actor].momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = aprox_distance(self.mobjs[dest].x.wrapping_sub(self.mobjs[actor].x), self.mobjs[dest].y.wrapping_sub(self.mobjs[actor].y)) / SKULLSPEED;
        if dist < 1 { dist = 1; }
        self.mobjs[actor].momz = self.mobjs[dest].z.wrapping_add(self.mobjs[dest].height >> 1).wrapping_sub(self.mobjs[actor].z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: usize, angle: Angle) {
        let mut count = 0;
        for m in self.mobj_list() {
            if self.mobjs[m].type_ == MT_SKULL { count += 1; }
        }
        if count > 20 { return; }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info(actor).radius + self.mobjinfo[MT_SKULL as usize].radius) / 2;
        let x = self.mobjs[actor].x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = self.mobjs[actor].y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = self.mobjs[actor].z.wrapping_add(8 * FRACUNIT);
        let nm = self.spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mobjs[nm].x, self.mobjs[nm].y);
        if !self.try_move(nm, nx, ny) {
            self.damage_mobj(nm, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[nm].target = self.mobjs[actor].target;
        self.a_skull_attack(nm);
    }

    fn a_scream(&mut self, actor: usize) {
        let ds = self.info(actor).deathsound;
        let sound = match ds {
            0 => return,
            x if x == sfx_podth1 || x == sfx_podth2 || x == sfx_podth3 => sfx_podth1 + self.p_random() % 3,
            x if x == sfx_bgdth1 || x == sfx_bgdth2 => sfx_bgdth1 + self.p_random() % 2,
            x => x,
        };
        let ty = self.mobjs[actor].type_;
        if ty == MT_SPIDER || ty == MT_CYBORG { self.start_sound(SoundOrigin::None, sound); }
        else { self.mobj_sound(actor, sound); }
    }

    fn check_boss_end(&self, ty: i32) -> bool {
        let (ep, map) = (self.gameepisode, self.gamemap);
        if self.gameversion < EXE_ULTIMATE {
            if map != 8 { return false; }
            if ty == MT_BRUISER && ep != 1 { return false; }
            true
        } else {
            match ep {
                1 => map == 8 && ty == MT_BRUISER,
                2 => map == 8 && ty == MT_CYBORG,
                3 => map == 8 && ty == MT_SPIDER,
                4 => (map == 6 && ty == MT_CYBORG) || (map == 8 && ty == MT_SPIDER),
                _ => map == 8,
            }
        }
    }

    fn a_boss_death(&mut self, mo: usize) {
        let ty = self.mobjs[mo].type_;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap != 7 { return; }
            if ty != MT_FATSO && ty != MT_BABY { return; }
        } else if !self.check_boss_end(ty) {
            return;
        }
        let mut alive = false;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].health > 0 { alive = true; break; }
        }
        if !alive { return; }
        for m2 in self.mobj_list() {
            if m2 != mo && self.mobjs[m2].type_ == ty && self.mobjs[m2].health > 0 { return; }
        }
        if self.gamemode == GameMode::Commercial {
            if self.gamemap == 7 {
                if ty == MT_FATSO { self.ev_do_floor(None, 666, FLOOR_LOWER_TO_LOWEST); return; }
                if ty == MT_BABY { self.ev_do_floor(None, 667, FLOOR_RAISE_TO_TEXTURE); return; }
            }
        } else {
            match self.gameepisode {
                1 => { self.ev_do_floor(None, 666, FLOOR_LOWER_TO_LOWEST); return; }
                4 => {
                    if self.gamemap == 6 { self.ev_do_door(666, DOOR_BLAZE_OPEN); return; }
                    if self.gamemap == 8 { self.ev_do_floor(None, 666, FLOOR_LOWER_TO_LOWEST); return; }
                }
                _ => {}
            }
        }
        self.g_exit_level();
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for m in self.mobj_list() {
            if self.mobjs[m].type_ == MT_BOSSTARGET { self.braintargets.push(m); }
        }
        self.start_sound(SoundOrigin::None, sfx_bossit);
    }

    fn brain_rocket(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.p_random().wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
    }

    fn a_brain_scream(&mut self, mo: usize) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_rocket(x, y);
            x += 8 * FRACUNIT;
        }
        self.start_sound(SoundOrigin::None, sfx_bosdth);
    }

    fn a_brain_explode(&mut self, mo: usize) {
        let x = self.mobjs[mo].x.wrapping_add(self.p_subrandom().wrapping_mul(2048));
        let y = self.mobjs[mo].y;
        self.brain_rocket(x, y);
    }

    fn a_brain_spit(&mut self, mo: usize) {
        self.brain_easy ^= 1;
        if self.gameskill <= SK_EASY && self.brain_easy == 0 { return; }
        if self.braintargets.is_empty() { return; } // ch13 #24
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let nm = self.spawn_missile(mo, targ, MT_SPAWNSHOT);
        self.mobjs[nm].target = Some(targ);
        let momy = self.mobjs[nm].momy;
        if momy == 0 { crate::fatal("A_BrainSpit: division by zero"); }
        let sttics = self.states[self.mobjs[nm].state as usize].tics;
        self.mobjs[nm].reactiontime = (self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y) / momy) / sttics;
        self.start_sound(SoundOrigin::None, sfx_bospit);
    }

    fn a_spawn_fly(&mut self, mo: usize) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 { return; }
        let targ = match self.mobjs[mo].target { Some(t) => t, None => return };
        let (tx, ty, tz) = (self.mobjs[targ].x, self.mobjs[targ].y, self.mobjs[targ].z);
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.mobj_sound(fog, sfx_telept);
        let r = self.p_random();
        let ty_ = if r < 50 { MT_TROOP } else if r < 90 { MT_SERGEANT } else if r < 120 { MT_SHADOWS }
            else if r < 130 { MT_PAIN } else if r < 160 { MT_HEAD } else if r < 162 { MT_VILE }
            else if r < 172 { MT_UNDEAD } else if r < 192 { MT_BABY } else if r < 222 { MT_FATSO }
            else if r < 246 { MT_KNIGHT } else { MT_BRUISER };
        let nm = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(nm, true) {
            let ss = self.info(nm).seestate;
            self.set_mobj_state(nm, ss);
        }
        let (nx, ny) = (self.mobjs[nm].x, self.mobjs[nm].y);
        self.teleport_move(nm, nx, ny);
        self.remove_mobj(mo);
    }

    fn a_keen_die(&mut self, mo: usize) {
        self.mobjs[mo].flags &= !MF_SOLID;
        let ty = self.mobjs[mo].type_;
        for m in self.mobj_list() {
            if m != mo && self.mobjs[m].type_ == ty && self.mobjs[m].health > 0 { return; }
        }
        self.ev_do_door(666, DOOR_OPEN);
    }

    pub fn call_mobj_action(&mut self, a: Action, m: usize) {
        match a {
            Action::A_Look => self.a_look(m),
            Action::A_Chase => self.a_chase(m),
            Action::A_FaceTarget => self.a_face_target(m),
            Action::A_PosAttack => self.a_pos_attack(m),
            Action::A_Scream => self.a_scream(m),
            Action::A_SPosAttack => self.a_spos_attack(m, 3),
            Action::A_CPosAttack => self.a_spos_attack(m, 1),
            Action::A_CPosRefire => self.a_refire_generic(m, 40),
            Action::A_SpidRefire => self.a_refire_generic(m, 10),
            Action::A_VileChase => self.a_vile_chase(m),
            Action::A_VileStart => self.mobj_sound(m, sfx_vilatk),
            Action::A_VileTarget => self.a_vile_target(m),
            Action::A_VileAttack => self.a_vile_attack(m),
            Action::A_StartFire => { self.mobj_sound(m, sfx_flamst); self.a_fire(m); }
            Action::A_Fire => self.a_fire(m),
            Action::A_FireCrackle => { self.mobj_sound(m, sfx_flame); self.a_fire(m); }
            Action::A_Tracer => self.a_tracer(m),
            Action::A_SkelWhoosh => {
                if self.mobjs[m].target.is_none() { return; }
                self.a_face_target(m);
                self.mobj_sound(m, sfx_skeswg);
            }
            Action::A_SkelFist => {
                let t = match self.mobjs[m].target { Some(t) => t, None => return };
                self.a_face_target(m);
                if self.check_melee_range(m) {
                    let damage = ((self.p_random() % 10) + 1) * 6;
                    self.mobj_sound(m, sfx_skepch);
                    self.damage_mobj(t, Some(m), Some(m), damage);
                }
            }
            Action::A_SkelMissile => self.a_skel_missile(m),
            Action::A_FatRaise => { self.a_face_target(m); self.mobj_sound(m, sfx_manatk); }
            Action::A_FatAttack1 => {
                self.a_face_target(m);
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_add(FATSPREAD);
                let t = self.mobjs[m].target.unwrap_or(m);
                self.spawn_missile(m, t, MT_FATSHOT);
                self.fat_shot(m, FATSPREAD as i64);
            }
            Action::A_FatAttack2 => {
                self.a_face_target(m);
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_sub(FATSPREAD);
                let t = self.mobjs[m].target.unwrap_or(m);
                self.spawn_missile(m, t, MT_FATSHOT);
                self.fat_shot(m, -(FATSPREAD as i64 * 2));
            }
            Action::A_FatAttack3 => {
                self.a_face_target(m);
                self.fat_shot(m, -(FATSPREAD as i64 / 2));
                self.fat_shot(m, FATSPREAD as i64 / 2);
            }
            Action::A_BossDeath => self.a_boss_death(m),
            Action::A_SkullAttack => self.a_skull_attack(m),
            Action::A_Metal => { self.mobj_sound(m, sfx_metal); self.a_chase(m); }
            Action::A_BabyMetal => { self.mobj_sound(m, sfx_bspwlk); self.a_chase(m); }
            Action::A_Hoof => { self.mobj_sound(m, sfx_hoof); self.a_chase(m); }
            Action::A_SpawnSound => { self.mobj_sound(m, sfx_boscub); self.a_spawn_fly(m); }
            Action::A_SpawnFly => self.a_spawn_fly(m),
            Action::A_BrainAwake => self.a_brain_awake(),
            Action::A_BrainPain => self.start_sound(SoundOrigin::None, sfx_bospn),
            Action::A_BrainScream => self.a_brain_scream(m),
            Action::A_BrainExplode => self.a_brain_explode(m),
            Action::A_BrainDie => self.g_exit_level(),
            Action::A_BrainSpit => self.a_brain_spit(m),
            Action::A_BspiAttack => {
                let t = match self.mobjs[m].target { Some(t) => t, None => return };
                self.a_face_target(m);
                self.spawn_missile(m, t, MT_ARACHPLAZ);
            }
            Action::A_CyberAttack => {
                let t = match self.mobjs[m].target { Some(t) => t, None => return };
                self.a_face_target(m);
                self.spawn_missile(m, t, MT_ROCKET);
            }
            Action::A_TroopAttack => self.melee_or_missile(m, Some(sfx_claw), 8, 3, MT_TROOPSHOT, true),
            Action::A_HeadAttack => self.melee_or_missile(m, None, 6, 10, MT_HEADSHOT, true),
            Action::A_BruisAttack => self.melee_or_missile(m, Some(sfx_claw), 8, 10, MT_BRUISERSHOT, false),
            Action::A_SargAttack => self.a_sarg_attack(m),
            Action::A_PainAttack => {
                if self.mobjs[m].target.is_none() { return; }
                self.a_face_target(m);
                let a = self.mobjs[m].angle;
                self.a_pain_shoot_skull(m, a);
            }
            Action::A_PainDie => {
                self.mobjs[m].flags &= !MF_SOLID;
                let a = self.mobjs[m].angle;
                self.a_pain_shoot_skull(m, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(m, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(m, a.wrapping_add(ANG270));
            }
            Action::A_XScream => self.mobj_sound(m, sfx_slop),
            Action::A_Pain => {
                let ps = self.info(m).painsound;
                if ps != 0 { self.mobj_sound(m, ps); }
            }
            Action::A_Fall => self.mobjs[m].flags &= !MF_SOLID,
            Action::A_Explode => {
                let t = self.mobjs[m].target;
                self.radius_attack(m, t, 128);
            }
            Action::A_PlayerScream => {
                let mut sound = sfx_pldeth;
                if self.gamemode == GameMode::Commercial && self.mobjs[m].health < -50 { sound = sfx_pdiehi; }
                self.mobj_sound(m, sound);
            }
            Action::A_KeenDie => self.a_keen_die(m),
            Action::A_BFGSpray => self.a_bfg_spray(m),
            _ => {}
        }
    }
}
