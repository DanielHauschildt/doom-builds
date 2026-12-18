//! Monsters (chapter 06).

use super::data::{mt, Action};
use super::fixed::*;
use super::level::*;
use super::map::ThingFunc;
use super::maputl::MAPBLOCKSHIFT;
use super::mobj::*;
use super::movers::{DoorType, FloorType};
use super::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const S_VILE_HEAL1: i32 = 266;
const S_BRAINEXPLODE1: i32 = 799;
const TRACEANGLE: u32 = 0x0c00_0000;
const FATSPREAD: u32 = ANG90 / 8;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32, target: Option<MobjId>) {
        {
            let s = &self.level.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        {
            let vc = self.validcount;
            let s = &mut self.level.sectors[sec];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = target;
        }
        let n = self.level.sectors[sec].linecount;
        for i in 0..n {
            let li = self.level.sector_line(sec, i);
            let l = &self.level.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            if l.sidenum[1] == -1 {
                continue;
            }
            let front = &self.level.sectors[l.frontsector];
            let back = &self.level.sectors[l.backsector.unwrap()];
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let s0 = self.level.sides[l.sidenum[0] as u16 as usize].sector;
            let other = if s0 == sec { self.level.sides[l.sidenum[1] as u16 as usize].sector } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, soundblocks, target);
            }
        }
    }

    /// Hearing a shot (chapter 06 §1).
    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.validcount += 1;
        let sec = self.mo_sector(emitter);
        self.recursive_sound(sec, 0, Some(target));
    }

    pub fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let pl = match self.mobjs[actor].target {
            Some(t) => t,
            None => return false,
        };
        let a = &self.mobjs[actor];
        let p = &self.mobjs[pl];
        let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.info.mobjinfo[p.type_].radius {
            return false;
        }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) {
            return false;
        }
        if self.mobjs[actor].flags & MF_JUSTHIT != 0 {
            self.mobjs[actor].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mobjs[actor].reactiontime != 0 {
            return false;
        }
        let a = &self.mobjs[actor];
        let tm = &self.mobjs[t];
        let mut dist = approx_distance(a.x.wrapping_sub(tm.x), a.y.wrapping_sub(tm.y)).wrapping_sub(64 * FRACUNIT);
        if self.info.mobjinfo[a.type_].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == mt::ARCH_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == mt::REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == mt::CYBERDEMON || ty == mt::SPIDER_MASTERMIND || ty == mt::LOST_SOUL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if ty == mt::CYBERDEMON && dist > 160 {
            dist = 160;
        }
        if self.rng.p_random() < dist {
            return false;
        }
        true
    }

    /// Taking a step (chapter 06 §4.1).
    fn p_move(&mut self, actor: MobjId) -> bool {
        let md = self.mobjs[actor].movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            fatal("Weird actor->movedir!");
        }
        let a = &self.mobjs[actor];
        let speed = self.info.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.floatok {
                let m = &mut self.mobjs[actor];
                if m.z < self.tmfloorz {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                } else {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 {
                return false;
            }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let ld = match self.spechit_at(self.numspechit) {
                    Some(l) => l,
                    None => break,
                };
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mobjs[actor].flags &= !MF_INFLOAT;
        }
        let m = &mut self.mobjs[actor];
        if m.flags & MF_FLOAT == 0 {
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        self.mobjs[actor].movecount = self.rng.p_random() & 15;
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let target = match self.mobjs[actor].target {
            Some(t) => t,
            None => fatal("P_NewChaseDir: called with no target"),
        };
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[target].x.wrapping_sub(self.mobjs[actor].x);
        let deltay = self.mobjs[target].y.wrapping_sub(self.mobjs[actor].y);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT {
            0
        } else if deltax < -10 * FRACUNIT {
            4
        } else {
            DI_NODIR
        };
        d[2] = if deltay < -10 * FRACUNIT {
            6
        } else if deltay > 10 * FRACUNIT {
            2
        } else {
            DI_NODIR
        };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            self.mobjs[actor].movedir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            if self.mobjs[actor].movedir != turnaround && self.try_walk(actor) {
                return;
            }
        }
        if self.rng.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround {
            d[1] = DI_NODIR;
        }
        if d[2] == turnaround {
            d[2] = DI_NODIR;
        }
        if d[1] != DI_NODIR {
            self.mobjs[actor].movedir = d[1];
            if self.try_walk(actor) {
                return;
            }
        }
        if d[2] != DI_NODIR {
            self.mobjs[actor].movedir = d[2];
            if self.try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor].movedir = olddir;
            if self.try_walk(actor) {
                return;
            }
        }
        if self.rng.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[actor].movedir = turnaround;
            if self.try_walk(actor) {
                return;
            }
        }
        self.mobjs[actor].movedir = DI_NODIR;
    }

    /// Looking for a player (chapter 06 §2.1).
    pub fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        if !self.playeringame.iter().any(|&b| b) {
            return false;
        }
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook;
            let advance = |g: &mut Game| {
                g.mobjs[actor].lastlook = (g.mobjs[actor].lastlook + 1) & 3;
            };
            if !self.playeringame[ll as usize] {
                advance(self);
                continue;
            }
            let cc = c;
            c += 1;
            if cc == 2 || ll == stop {
                return false;
            }
            let p = &self.players[ll as usize];
            if p.health <= 0 {
                advance(self);
                continue;
            }
            let pmo = match p.mo {
                Some(m) => m,
                None => {
                    advance(self);
                    continue;
                }
            };
            if !self.check_sight(actor, pmo) {
                advance(self);
                continue;
            }
            if !allaround {
                let a = &self.mobjs[actor];
                let pm = &self.mobjs[pmo];
                let an = point_to_angle2(a.x, a.y, pm.x, pm.y).wrapping_sub(a.angle);
                if an > ANG90 && an < ANG270 {
                    let dist = approx_distance(pm.x.wrapping_sub(a.x), pm.y.wrapping_sub(a.y));
                    if dist > MELEERANGE {
                        advance(self);
                        continue;
                    }
                }
            }
            self.mobjs[actor].target = Some(pmo);
            return true;
        }
    }

    fn see_sound(&mut self, actor: MobjId) {
        let ty = self.mobjs[actor].type_;
        let ss = self.info.mobjinfo[ty].seesound;
        if ss == 0 {
            return;
        }
        let sound = match ss {
            sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + self.rng.p_random() % 3,
            sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + self.rng.p_random() % 2,
            s => s,
        };
        if ty == mt::SPIDER_MASTERMIND || ty == mt::CYBERDEMON {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(actor), sound);
        }
    }

    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor].threshold = 0;
        let sec = self.mo_sector(actor);
        let targ = self.level.sectors[sec].soundtarget;
        let mut seen = false;
        if let Some(t) = targ {
            if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor].target = Some(t);
                if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                    if self.check_sight(actor, t) {
                        seen = true;
                    }
                } else {
                    seen = true;
                }
            }
        }
        if !seen && !self.look_for_players(actor, false) {
            return;
        }
        self.see_sound(actor);
        let s = self.info.mobjinfo[self.mobjs[actor].type_].seestate;
        self.set_mobj_state(actor, s);
    }

    fn a_chase(&mut self, actor: MobjId) {
        {
            let a = &mut self.mobjs[actor];
            if a.reactiontime != 0 {
                a.reactiontime -= 1;
            }
        }
        if self.mobjs[actor].threshold != 0 {
            let t = self.mobjs[actor].target;
            let dead = match t {
                None => true,
                Some(t) => self.mobjs[t].health <= 0,
            };
            if dead {
                self.mobjs[actor].threshold = 0;
            } else {
                self.mobjs[actor].threshold -= 1;
            }
        }
        {
            let a = &mut self.mobjs[actor];
            if a.movedir < 8 {
                a.angle &= 7 << 29;
                let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
                if delta > 0 {
                    a.angle = a.angle.wrapping_sub(ANG90 / 2);
                } else if delta < 0 {
                    a.angle = a.angle.wrapping_add(ANG90 / 2);
                }
            }
        }
        let ty = self.mobjs[actor].type_;
        let info = self.info.mobjinfo[ty];
        let target = self.mobjs[actor].target;
        let shootable = match target {
            Some(t) => self.mobjs[t].flags & MF_SHOOTABLE != 0,
            None => false,
        };
        if !shootable {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        if self.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUSTATTACKED;
            if self.gameskill != SK_NIGHTMARE && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound(SoundOrigin::Mobj(actor), info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut nomissile = info.missilestate == 0;
        if !nomissile {
            if self.gameskill < SK_NIGHTMARE && !self.fastparm && self.mobjs[actor].movecount != 0 {
                nomissile = true;
            } else if !self.check_missile_range(actor) {
                nomissile = true;
            } else {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        let _ = nomissile;
        if self.netgame && self.mobjs[actor].threshold == 0 {
            let t = self.mobjs[actor].target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) {
                return;
            }
        }
        self.mobjs[actor].movecount -= 1;
        if self.mobjs[actor].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.rng.p_random() < 3 {
            self.start_sound(SoundOrigin::Mobj(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor].target {
            Some(t) => t,
            None => return,
        };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let a = &mut self.mobjs[actor];
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tf & MF_SHADOW != 0 {
            let r = self.rng.p_sub_random();
            self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add((r << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound(SoundOrigin::Mobj(actor), sfx::PISTOL);
        angle = angle.wrapping_add((self.rng.p_sub_random() << 20) as u32);
        let damage = ((self.rng.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId, count: i32) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..count {
            let angle = bangle.wrapping_add((self.rng.p_sub_random() << 20) as u32);
            let damage = ((self.rng.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_monster_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p_random() < chance {
            return;
        }
        let t = self.mobjs[actor].target;
        let lost = match t {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let s = self.info.mobjinfo[self.mobjs[actor].type_].seestate;
            self.set_mobj_state(actor, s);
        }
    }

    fn melee_or_missile(&mut self, actor: MobjId, face: bool, sound: i32, roll: (i32, i32), missile: Option<usize>) {
        let t = match self.mobjs[actor].target {
            Some(t) => t,
            None => return,
        };
        if face {
            self.a_face_target(actor);
        }
        if self.check_melee_range(actor) {
            if sound != 0 {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
            let damage = (self.rng.p_random() % roll.0 + 1) * roll.1;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        if let Some(m) = missile {
            let t = self.mobjs[actor].target;
            self.spawn_missile(actor, t, m);
        }
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_add(16 * FRACUNIT);
        let t = self.mobjs[actor].target;
        let mo = self.spawn_missile(actor, t, mt::REVENANT_MISSILE);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_sub(16 * FRACUNIT);
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = t;
    }

    fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, mx, my) = {
            let a = &self.mobjs[actor];
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, mt::SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.rng.p_random() & 3;
        let t = &mut self.mobjs[th];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
        let dest = match self.mobjs[actor].tracer {
            Some(d) => d,
            None => return,
        };
        if self.mobjs[dest].health <= 0 {
            return;
        }
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let speed = self.info.mobjinfo[self.mobjs[actor].type_].speed;
        let a = &mut self.mobjs[actor];
        let exact = point_to_angle2(a.x, a.y, dx, dy);
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = a.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(a.angle) < 0x8000_0000 {
                    a.angle = exact;
                }
            } else {
                a.angle = a.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                    a.angle = exact;
                }
            }
        }
        let e = fine(a.angle);
        a.momx = fixed_mul(speed, finecosine(e));
        a.momy = fixed_mul(speed, finesine(e));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = (dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z)) / dist;
        if slope < a.momz {
            a.momz -= FRACUNIT / 8;
        } else {
            a.momz += FRACUNIT / 8;
        }
    }

    pub fn pit_vile_check(&mut self, thing: MobjId) -> bool {
        let t = &self.mobjs[thing];
        if t.flags & MF_CORPSE == 0 {
            return true;
        }
        if t.tics != -1 {
            return true;
        }
        let info = self.info.mobjinfo[t.type_];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius.wrapping_add(self.info.mobjinfo[mt::ARCH_VILE].radius);
        if t.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        self.corpsehit = Some(thing);
        {
            let c = &mut self.mobjs[thing];
            c.momx = 0;
            c.momy = 0;
            c.height <<= 2;
        }
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        let check = self.check_position(thing, x, y);
        self.mobjs[thing].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR {
            let a = &self.mobjs[actor];
            let speed = self.info.mobjinfo[a.type_].speed;
            self.viletryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let lv = &self.level;
            let xl = self.viletryx.wrapping_sub(lv.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(lv.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(lv.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(lv.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = Some(actor);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, ThingFunc::VileCheck) {
                        let corpse = self.corpsehit.unwrap();
                        let temp = self.mobjs[actor].target;
                        self.mobjs[actor].target = Some(corpse);
                        self.a_face_target(actor);
                        self.mobjs[actor].target = temp;
                        self.set_mobj_state(actor, S_VILE_HEAL1);
                        self.start_sound(SoundOrigin::Mobj(corpse), sfx::SLOP);
                        let info = self.info.mobjinfo[self.mobjs[corpse].type_];
                        self.set_mobj_state(corpse, info.raisestate);
                        let c = &mut self.mobjs[corpse];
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

    fn a_fire(&mut self, actor: MobjId) {
        let dest = match self.mobjs[actor].tracer {
            Some(d) => d,
            None => return,
        };
        let target = match self.mobjs[actor].target {
            Some(t) => t,
            None => return,
        };
        if !self.check_sight(target, dest) {
            return;
        }
        let d = &self.mobjs[dest];
        let an = fine(d.angle);
        let (nx, ny, nz) = (d.x.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an))), d.y.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an))), d.z);
        self.unset_thing_position(actor);
        let a = &mut self.mobjs[actor];
        a.x = nx;
        a.y = ny;
        a.z = nz;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, mt::ARCH_VILE_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.mobjinfo[self.mobjs[t].type_].mass;
        self.mobjs[t].momz = 1000 * FRACUNIT / mass;
        let an = fine(self.mobjs[actor].angle);
        let fire = match self.mobjs[actor].tracer {
            Some(f) => f,
            None => return,
        };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        let f = &mut self.mobjs[fire];
        f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    fn turn_missile(&mut self, mo: MobjId, delta: i64) {
        let speed = self.info.mobjinfo[self.mobjs[mo].type_].speed;
        let m = &mut self.mobjs[mo];
        m.angle = m.angle.wrapping_add(delta as u32);
        let an = fine(m.angle);
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    fn a_fat_attack(&mut self, actor: MobjId, n: i32) {
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        match n {
            1 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD as i64);
            }
            2 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, -(FATSPREAD as i64) * 2);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, -(FATSPREAD as i64) / 2);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, (FATSPREAD as i64) / 2);
            }
        }
    }

    pub fn a_skull_attack(&mut self, actor: MobjId) {
        let dest = match self.mobjs[actor].target {
            Some(t) => t,
            None => return,
        };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let snd = self.info.mobjinfo[self.mobjs[actor].type_].attacksound;
        self.start_sound(SoundOrigin::Mobj(actor), snd);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z, self.mobjs[dest].height);
        let a = &mut self.mobjs[actor];
        let an = fine(a.angle);
        a.momx = fixed_mul(SKULLSPEED, finecosine(an));
        a.momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = (dz.wrapping_add(dh >> 1).wrapping_sub(a.z)) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = t {
                if self.mobjs[*m].type_ == mt::LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info.mobjinfo[self.mobjs[actor].type_].radius + self.info.mobjinfo[mt::LOST_SOUL].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = a.y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, mt::LOST_SOUL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: MobjId) {
        let ty = self.mobjs[actor].type_;
        let ds = self.info.mobjinfo[ty].deathsound;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + self.rng.p_random() % 3,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + self.rng.p_random() % 2,
            s => s,
        };
        if ty == mt::SPIDER_MASTERMIND || ty == mt::CYBERDEMON {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(actor), sound);
        }
    }

    fn others_alive(&self, mo: MobjId) -> bool {
        let ty = self.mobjs[mo].type_;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                if m != mo && self.mobjs[m].type_ == ty && self.mobjs[m].health > 0 {
                    return true;
                }
            }
        }
        false
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let ty = self.mobjs[mo].type_;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != mt::MANCUBUS && ty != mt::ARACHNOTRON {
                return;
            }
        } else if self.gameversion < GameVersion::Ultimate {
            if self.gamemap != 8 {
                return;
            }
            if ty == mt::BARON && self.gameepisode != 1 {
                return;
            }
        } else {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || ty != mt::BARON {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || ty != mt::CYBERDEMON {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || ty != mt::SPIDER_MASTERMIND {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if ty != mt::CYBERDEMON {
                            return;
                        }
                    }
                    8 => {
                        if ty != mt::SPIDER_MASTERMIND {
                            return;
                        }
                    }
                    _ => return,
                },
                _ => {
                    if self.gamemap != 8 {
                        return;
                    }
                }
            }
        }
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        if self.others_alive(mo) {
            return;
        }
        if self.gamemode == GameMode::Commercial {
            if self.gamemap == 7 {
                if ty == mt::MANCUBUS {
                    self.ev_do_floor(666, None, FloorType::LowerFloorToLowest);
                    return;
                }
                if ty == mt::ARACHNOTRON {
                    self.ev_do_floor(667, None, FloorType::RaiseToTexture);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor(666, None, FloorType::LowerFloorToLowest);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door(666, None, DoorType::BlazeOpen);
                        return;
                    }
                    8 => {
                        self.ev_do_floor(666, None, FloorType::LowerFloorToLowest);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, mo: MobjId) {
        self.mobjs[mo].flags &= !MF_SOLID;
        if self.others_alive(mo) {
            return;
        }
        self.ev_do_door(666, None, DoorType::Open);
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                if self.mobjs[m].type_ == mt::CUBE_TARGET {
                    self.braintargets.push(m);
                }
            }
        }
        self.start_sound(SoundOrigin::None, sfx::BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.rng.p_random().wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        self.mobjs[th].momz = self.rng.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.rng.p_random() & 7;
        let t = &mut self.mobjs[th];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
    }

    fn a_brain_scream(&mut self, mo: MobjId) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(SoundOrigin::None, sfx::BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: MobjId) {
        let r = self.rng.p_sub_random();
        let x = self.mobjs[mo].x.wrapping_add(r.wrapping_mul(2048));
        let y = self.mobjs[mo].y;
        self.brain_explosion(x, y);
    }

    fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), mt::SPAWN_CUBE);
        self.mobjs[newmobj].target = Some(targ);
        let momy = self.mobjs[newmobj].momy;
        let tics = self.info.states[self.mobjs[newmobj].state as usize].tics;
        if momy != 0 && tics != 0 {
            let d = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y) / momy;
            self.mobjs[newmobj].reactiontime = d / tics;
        }
        self.start_sound(SoundOrigin::None, sfx::BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: MobjId) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 {
            return;
        }
        let (tx, ty, tz) = match self.mobjs[mo].target {
            Some(t) => (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z),
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty, tz, mt::SPAWN_FIRE);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let r = self.rng.p_random();
        let ty_ = if r < 50 {
            mt::IMP
        } else if r < 90 {
            mt::DEMON
        } else if r < 120 {
            mt::SPECTRE
        } else if r < 130 {
            mt::PAIN_ELEMENTAL
        } else if r < 160 {
            mt::CACODEMON
        } else if r < 162 {
            mt::ARCH_VILE
        } else if r < 172 {
            mt::REVENANT
        } else if r < 192 {
            mt::ARACHNOTRON
        } else if r < 222 {
            mt::MANCUBUS
        } else if r < 246 {
            mt::HELL_KNIGHT
        } else {
            mt::BARON
        };
        let newmobj = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(newmobj, true) {
            let s = self.info.mobjinfo[ty_].seestate;
            self.set_mobj_state(newmobj, s);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    /// Runs the action of a state entered by an object.
    pub fn mobj_action(&mut self, mo: MobjId, action: Action) {
        use Action::*;
        use std::option::Option::None;
        match action {
            LookForATarget => self.a_look(mo),
            Chase => self.a_chase(mo),
            ChaseWithHoofStep => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::HOOF);
                self.a_chase(mo);
            }
            ChaseWithMetalStep => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::METAL);
                self.a_chase(mo);
            }
            ChaseWithArachnotronStep => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::BSPWLK);
                self.a_chase(mo);
            }
            FaceTarget => self.a_face_target(mo),
            ZombiemanShot => self.a_pos_attack(mo),
            ShotgunGuyShot => self.a_spos_attack(mo, 3),
            ChaingunnerShot => self.a_spos_attack(mo, 1),
            ChaingunnerKeepsFiring => self.a_monster_refire(mo, 40),
            MastermindKeepsFiring => self.a_monster_refire(mo, 10),
            ImpAttack => self.melee_or_missile(mo, true, sfx::CLAW, (8, 3), Some(mt::IMP_SHOT)),
            DemonBite => self.melee_or_missile(mo, true, 0, (10, 4), None),
            CacodemonAttack => self.melee_or_missile(mo, true, 0, (6, 10), Some(mt::CACODEMON_SHOT)),
            BaronAttack => self.melee_or_missile(mo, false, sfx::CLAW, (8, 10), Some(mt::BARON_SHOT)),
            CyberdemonRocket => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let t = self.mobjs[mo].target;
                self.spawn_missile(mo, t, mt::ROCKET);
            }
            ArachnotronShot => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let t = self.mobjs[mo].target;
                self.spawn_missile(mo, t, mt::ARACHNOTRON_SHOT);
            }
            RevenantSwing => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                self.start_sound(SoundOrigin::Mobj(mo), sfx::SKESWG);
            }
            RevenantPunch => {
                let t = match self.mobjs[mo].target {
                    Some(t) => t,
                    None => return,
                };
                self.a_face_target(mo);
                if self.check_melee_range(mo) {
                    let damage = ((self.rng.p_random() % 10) + 1) * 6;
                    self.start_sound(SoundOrigin::Mobj(mo), sfx::SKEPCH);
                    self.damage_mobj(t, Some(mo), Some(mo), damage);
                }
            }
            RevenantLaunch => self.a_skel_missile(mo),
            Homing => self.a_tracer(mo),
            MancubusReady => {
                self.a_face_target(mo);
                self.start_sound(SoundOrigin::Mobj(mo), sfx::MANATK);
            }
            MancubusVolley1 => self.a_fat_attack(mo, 1),
            MancubusVolley2 => self.a_fat_attack(mo, 2),
            MancubusVolley3 => self.a_fat_attack(mo, 3),
            ArchVileChase => self.a_vile_chase(mo),
            ArchVileStart => self.start_sound(SoundOrigin::Mobj(mo), sfx::VILATK),
            ArchVileMark => self.a_vile_target(mo),
            ArchVileBlast => self.a_vile_attack(mo),
            FireFollows => self.a_fire(mo),
            FireFollowsWithCrackle => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::FLAME);
                self.a_fire(mo);
            }
            FireStarts => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::FLAMST);
                self.a_fire(mo);
            }
            LostSoulCharge => self.a_skull_attack(mo),
            PainElementalAttack => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let a = self.mobjs[mo].angle;
                self.a_pain_shoot_skull(mo, a);
            }
            PainElementalDeath => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let a = self.mobjs[mo].angle;
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG270));
            }
            PainSound => {
                let ps = self.info.mobjinfo[self.mobjs[mo].type_].painsound;
                if ps != 0 {
                    self.start_sound(SoundOrigin::Mobj(mo), ps);
                }
            }
            BecomePassable => self.mobjs[mo].flags &= !MF_SOLID,
            DeathCry => self.a_scream(mo),
            GibSound => self.start_sound(SoundOrigin::Mobj(mo), sfx::SLOP),
            PlayerDeathCry => {
                let mut sound = sfx::PLDETH;
                if self.gamemode == GameMode::Commercial && self.mobjs[mo].health < -50 {
                    sound = sfx::PDIEHI;
                }
                self.start_sound(SoundOrigin::Mobj(mo), sound);
            }
            Explode => {
                let t = self.mobjs[mo].target;
                self.radius_attack(mo, t, 128);
            }
            LastBoss => self.a_boss_death(mo),
            LastKeen => self.a_keen_die(mo),
            IconWakes => self.a_brain_awake(),
            IconPain => self.start_sound(SoundOrigin::None, sfx::BOSPN),
            IconDeathExplosions => self.a_brain_scream(mo),
            IconExplosionAgain => self.a_brain_explode(mo),
            IconEndsLevel => self.exit_level(),
            SpitCube => self.a_brain_spit(mo),
            CubeFlies => self.a_spawn_fly(mo),
            CubeFliesWithSound => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::BOSCUB);
                self.a_spawn_fly(mo);
            }
            BFGRays => self.a_bfg_spray(mo),
            _ => {}
        }
    }
}
