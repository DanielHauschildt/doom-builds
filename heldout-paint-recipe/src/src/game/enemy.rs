//! Monsters (chapter 06) and the dispatcher of object actions.
use super::fixed::*;
use super::info::*;
use super::level::*;
use super::map::*;
use super::mobj::*;
use super::sound::Origin;
use super::*;

pub const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const FATSPREAD: Angle = ANG90 / 8;
const TRACEANGLE: Angle = 0xc000000;

impl Game {
    /// Paint: whether a monster may see a target (a diving player far away is hidden).
    pub fn monster_sees(&mut self, actor: MobjId, target: MobjId) -> bool {
        if self.variant_on && self.target_hidden(actor, target) {
            return false;
        }
        self.check_sight(actor, target)
    }

    pub fn target_hidden(&self, actor: MobjId, target: MobjId) -> bool {
        let t = &self.mobjs[target as usize];
        if let Some(p) = t.player {
            if self.players[p].mo == Some(target) && self.players[p].diving {
                let a = &self.mobjs[actor as usize];
                let d = approx_distance(t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y));
                return d >= 128 * FRACUNIT;
            }
        }
        false
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.level.sectors[sec];
            if s.validcount == self.g.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        let st = self.g.soundtarget;
        {
            let s = &mut self.level.sectors[sec];
            s.validcount = self.g.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let (ls, lc) = (self.level.sectors[sec].lines_start, self.level.sectors[sec].linecount);
        for i in 0..lc {
            let li = self.level.linebuffer[ls + i];
            let check = &self.level.lines[li];
            if check.flags & ML_TWOSIDED == 0 {
                continue;
            }
            // opening without touching the last opening
            if check.sidenum[1] == -1 {
                continue;
            }
            let Some(back) = check.backsector else { continue };
            let f = &self.level.sectors[check.frontsector];
            let b = &self.level.sectors[back];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let other = if self.level.sides[check.sidenum[0] as usize].sector == sec {
                self.level.sides[check.sidenum[1] as usize].sector
            } else {
                self.level.sides[check.sidenum[0] as usize].sector
            };
            if check.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.g.soundtarget = Some(target);
        self.g.validcount += 1;
        let sec = self.mobjs[emitter as usize].sector(&self.level);
        self.recursive_sound(sec, 0);
    }

    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let Some(pl) = self.mobjs[actor as usize].target else { return false };
        let a = &self.mobjs[actor as usize];
        let t = &self.mobjs[pl as usize];
        let dist = approx_distance(t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[t.ty].radius {
            return false;
        }
        self.monster_sees(actor, pl)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let Some(t) = self.mobjs[actor as usize].target else { return false };
        if !self.monster_sees(actor, t) {
            return false;
        }
        let a = &mut self.mobjs[actor as usize];
        if a.flags & mf::JUST_HURT != 0 {
            a.flags &= !mf::JUST_HURT;
            return true;
        }
        if a.reactiontime != 0 {
            return false;
        }
        let tm = &self.mobjs[t as usize];
        let a = &self.mobjs[actor as usize];
        let mut dist = approx_distance(a.x.wrapping_sub(tm.x), a.y.wrapping_sub(tm.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.ty].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.ty;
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
        if self.p_random() < dist {
            return false;
        }
        true
    }

    fn p_move(&mut self, actor: MobjId) -> bool {
        let md = self.mobjs[actor as usize].movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            fatal("Weird actor->movedir!");
        }
        let a = &self.mobjs[actor as usize];
        let mut speed = self.mobjinfo[a.ty].speed;
        if self.variant_on && a.flags & mf::FLOATS == 0 && self.paint_square_at(a.x, a.y) == paint::YOURS {
            self.pstats.entry("slow monster step").and_modify(|v| *v += 1).or_insert(1);
            speed = (speed / 2).max(1);
        }
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            let a = &mut self.mobjs[actor as usize];
            if a.flags & mf::FLOATS != 0 && self.g.floatok {
                if a.z < self.g.tmfloorz {
                    a.z += FLOATSPEED;
                } else {
                    a.z -= FLOATSPEED;
                }
                a.flags |= mf::ADJUSTING_HEIGHT;
                return true;
            }
            if self.g.numspechit == 0 {
                return false;
            }
            a.movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.g.numspechit;
                self.g.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let ld = self.g.spechit[self.g.numspechit as usize];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        }
        let a = &mut self.mobjs[actor as usize];
        a.flags &= !mf::ADJUSTING_HEIGHT;
        if a.flags & mf::FLOATS == 0 {
            a.z = a.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        let r = self.p_random() & 15;
        self.mobjs[actor as usize].movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor as usize].target else { fatal("P_NewChaseDir: called with no target") };
        let olddir = self.mobjs[actor as usize].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let a = &self.mobjs[actor as usize];
        let tm = &self.mobjs[t as usize];
        let deltax = tm.x.wrapping_sub(a.x);
        let deltay = tm.y.wrapping_sub(a.y);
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
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.mobjs[actor as usize].movedir = DIAGS[idx];
            if DIAGS[idx] != turnaround && self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround {
            d[1] = DI_NODIR;
        }
        if d[2] == turnaround {
            d[2] = DI_NODIR;
        }
        if d[1] != DI_NODIR {
            self.mobjs[actor as usize].movedir = d[1];
            if self.try_walk(actor) {
                return;
            }
        }
        if d[2] != DI_NODIR {
            self.mobjs[actor as usize].movedir = d[2];
            if self.try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor as usize].movedir = olddir;
            if self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mobjs[actor as usize].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mobjs[actor as usize].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[actor as usize].movedir = turnaround;
            if self.try_walk(actor) {
                return;
            }
        }
        self.mobjs[actor as usize].movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor as usize].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor as usize].lastlook;
            if self.playeringame[ll as usize] {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop {
                    return false;
                }
                let p = &self.players[ll as usize];
                if p.health > 0 {
                    if let Some(pmo) = p.mo {
                        if self.monster_sees(actor, pmo) {
                            let mut ok = true;
                            if !allaround {
                                let a = &self.mobjs[actor as usize];
                                let pm = &self.mobjs[pmo as usize];
                                let an = point_to_angle2(a.x, a.y, pm.x, pm.y).wrapping_sub(a.angle);
                                if an > ANG90 && an < ANG270 {
                                    let dist = approx_distance(pm.x.wrapping_sub(a.x), pm.y.wrapping_sub(a.y));
                                    if dist > MELEERANGE {
                                        ok = false;
                                    }
                                }
                            }
                            if ok {
                                self.mobjs[actor as usize].target = Some(pmo);
                                return true;
                            }
                        }
                    }
                }
            }
            let m = &mut self.mobjs[actor as usize];
            m.lastlook = (m.lastlook + 1) & 3;
        }
    }

    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor as usize].threshold = 0;
        let sec = self.mobjs[actor as usize].sector(&self.level);
        let targ = self.level.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.mobjs[t as usize].flags & mf::SHOOTABLE != 0 {
                self.mobjs[actor as usize].target = Some(t);
                if self.mobjs[actor as usize].flags & mf::AMBUSH != 0 {
                    if self.monster_sees(actor, t) {
                        seeyou = true;
                    }
                } else {
                    seeyou = true;
                }
            }
        }
        if !seeyou && !self.look_for_players(actor, false) {
            return;
        }
        let info = *self.info(actor);
        if info.seesound != 0 {
            let sound = match info.seesound {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + (self.p_random() % 3) as usize,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + (self.p_random() % 2) as usize,
                s => s,
            };
            let ty = self.mobjs[actor as usize].ty;
            if ty == mt::SPIDER_MASTERMIND || ty == mt::CYBERDEMON {
                self.start_sound(Origin::None, sound);
            } else {
                self.start_sound(Origin::Mobj(actor), sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    fn a_chase(&mut self, actor: MobjId) {
        {
            let a = &mut self.mobjs[actor as usize];
            if a.reactiontime != 0 {
                a.reactiontime -= 1;
            }
        }
        if self.mobjs[actor as usize].threshold != 0 {
            let t = self.mobjs[actor as usize].target;
            let dead = match t {
                None => true,
                Some(t) => self.mobjs[t as usize].health <= 0,
            };
            let a = &mut self.mobjs[actor as usize];
            if dead {
                a.threshold = 0;
            } else {
                a.threshold -= 1;
            }
        }
        {
            let a = &mut self.mobjs[actor as usize];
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
        let target = self.mobjs[actor as usize].target;
        let lost = match target {
            None => true,
            Some(t) => self.mobjs[t as usize].flags & mf::SHOOTABLE == 0,
        };
        let info = *self.info(actor);
        if lost {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        let target = target.unwrap();
        if self.mobjs[actor as usize].flags & mf::JUST_ATTACKED != 0 {
            self.mobjs[actor as usize].flags &= !mf::JUST_ATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound(Origin::Mobj(actor), info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut nomissile = false;
        if info.missilestate != 0 {
            if self.gameskill < 4 && !self.fastparm && self.mobjs[actor as usize].movecount != 0 {
                nomissile = true;
            } else if !self.check_missile_range(actor) {
                nomissile = true;
            }
            if !nomissile {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor as usize].flags |= mf::JUST_ATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor as usize].threshold == 0 && !self.monster_sees(actor, target) {
            if self.look_for_players(actor, true) {
                return;
            }
        }
        self.mobjs[actor as usize].movecount -= 1;
        if self.mobjs[actor as usize].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(Origin::Mobj(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor as usize].target else { return };
        let (tx, ty, tflags) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y, self.mobjs[t as usize].flags);
        let a = &mut self.mobjs[actor as usize];
        a.flags &= !mf::AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tflags & mf::SHADOWED != 0 {
            let r = self.p_subrandom();
            let a = &mut self.mobjs[actor as usize];
            a.angle = a.angle.wrapping_add((r << 21) as u32);
        }
    }

    fn monster_bullet(&mut self, actor: MobjId, angle: Angle, slope: Fixed) {
        let a2 = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.g.shot_paint = ShotPaint::MonsterBullet;
        self.line_attack(actor, a2, MISSILERANGE, slope, damage);
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let angle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound(Origin::Mobj(actor), sfx::PISTOL);
        self.monster_bullet(actor, angle, slope);
    }

    fn a_spos_attack(&mut self, actor: MobjId, n: i32) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.start_sound(Origin::Mobj(actor), sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..n {
            self.monster_bullet(actor, bangle, slope);
        }
    }

    fn a_monster_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let t = self.mobjs[actor as usize].target;
        let stop = match t {
            None => true,
            Some(t) => self.mobjs[t as usize].health <= 0 || !self.monster_sees(actor, t),
        };
        if stop {
            let s = self.info(actor).seestate;
            self.set_mobj_state(actor, s);
        }
    }

    fn melee_damage(&mut self, actor: MobjId, damage: i32) {
        let t = self.mobjs[actor as usize].target.unwrap();
        if self.variant_on {
            let (x, y) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
            self.splat(x, y, 32 * FRACUNIT, paint::THEIRS, None);
        }
        self.damage_mobj(t, Some(actor), Some(actor), damage);
    }

    fn a_missile_or_melee(&mut self, actor: MobjId, face: bool, sound: usize, sides: i32, mult: i32, missile: Option<usize>) {
        let Some(t) = self.mobjs[actor as usize].target else { return };
        if face {
            self.a_face_target(actor);
        }
        if self.check_melee_range(actor) {
            if sound != 0 {
                self.start_sound(Origin::Mobj(actor), sound);
            }
            let damage = (self.p_random() % sides + 1) * mult;
            self.melee_damage(actor, damage);
            return;
        }
        if let Some(m) = missile {
            self.spawn_missile(actor, Some(t), m);
        }
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor as usize].target else { return };
        self.a_face_target(actor);
        self.mobjs[actor as usize].z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, Some(t), mt::REVENANT_MISSILE);
        self.mobjs[actor as usize].z -= 16 * FRACUNIT;
        let m = &mut self.mobjs[mo as usize];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, momx, momy) = {
            let a = &self.mobjs[actor as usize];
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, mt::SMOKE);
        self.mobjs[th as usize].momz = FRACUNIT;
        self.shorten_tics(th);
        let Some(dest) = self.mobjs[actor as usize].tracer else { return };
        if self.mobjs[dest as usize].health <= 0 {
            return;
        }
        let (dx, dy, dz) = (self.mobjs[dest as usize].x, self.mobjs[dest as usize].y, self.mobjs[dest as usize].z);
        let speed = self.info(actor).speed;
        let a = &mut self.mobjs[actor as usize];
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
        a.momx = fixed_mul(speed, cos_a(a.angle));
        a.momy = fixed_mul(speed, sin_a(a.angle));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz {
            a.momz -= FRACUNIT / 8;
        } else {
            a.momz += FRACUNIT / 8;
        }
    }

    fn vile_check(&mut self, thing: MobjId) -> bool {
        let t = &self.mobjs[thing as usize];
        if t.flags & mf::CORPSE == 0 {
            return true;
        }
        if t.tics != -1 {
            return true;
        }
        let info = &self.mobjinfo[t.ty];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius + self.mobjinfo[mt::ARCH_VILE].radius;
        if t.x.wrapping_sub(self.g.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(self.g.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        self.g.corpsehit = Some(thing);
        {
            let m = &mut self.mobjs[thing as usize];
            m.momx = 0;
            m.momy = 0;
            m.height <<= 2;
        }
        let (x, y) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
        let check = self.check_position(thing, x, y);
        self.mobjs[thing as usize].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let md = self.mobjs[actor as usize].movedir;
        if md != DI_NODIR {
            let a = &self.mobjs[actor as usize];
            let speed = self.mobjinfo[a.ty].speed;
            self.g.viletryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.g.viletryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let (orgx, orgy) = (self.level.bmaporgx, self.level.bmaporgy);
            let xl = self.g.viletryx.wrapping_sub(orgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.g.viletryx.wrapping_sub(orgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.g.viletryy.wrapping_sub(orgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.g.viletryy.wrapping_sub(orgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.g.vileobj = Some(actor);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, &mut |g, t| g.vile_check(t)) {
                        let corpse = self.g.corpsehit.unwrap();
                        let temp = self.mobjs[actor as usize].target;
                        self.mobjs[actor as usize].target = Some(corpse);
                        self.a_face_target(actor);
                        self.mobjs[actor as usize].target = temp;
                        self.set_mobj_state(actor, st::ARCH_VILE_HEAL_1);
                        self.start_sound(Origin::Mobj(corpse), sfx::SLOP);
                        let info = *self.info(corpse);
                        self.set_mobj_state(corpse, info.raisestate);
                        let c = &mut self.mobjs[corpse as usize];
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
        let Some(dest) = self.mobjs[actor as usize].tracer else { return };
        let Some(vile) = self.mobjs[actor as usize].target else { return };
        if !self.monster_sees(vile, dest) {
            return;
        }
        let d = &self.mobjs[dest as usize];
        let (dx, dy, dz, da) = (d.x, d.y, d.z, d.angle);
        self.unset_thing_position(actor);
        let a = &mut self.mobjs[actor as usize];
        a.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, cos_a(da)));
        a.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, sin_a(da)));
        a.z = dz;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor as usize].target else { return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].z);
        let fog = self.spawn_mobj(tx, tx, tz, mt::ARCH_VILE_FIRE);
        self.mobjs[actor as usize].tracer = Some(fog);
        self.mobjs[fog as usize].target = Some(actor);
        self.mobjs[fog as usize].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor as usize].target else { return };
        self.a_face_target(actor);
        if !self.monster_sees(actor, t) {
            return;
        }
        self.start_sound(Origin::Mobj(actor), sfx::BAREXP);
        if self.variant_on {
            let (x, y) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
            self.splat(x, y, 96 * FRACUNIT, paint::THEIRS, None);
        }
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        if self.mobjs[actor as usize].flags & MF_SURRENDERED != 0 {
            return;
        }
        let mass = self.info(t).mass;
        self.mobjs[t as usize].momz = 1000 * FRACUNIT / mass;
        let an = self.mobjs[actor as usize].angle;
        let Some(fire) = self.mobjs[actor as usize].tracer else { return };
        let (tx, ty) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
        let f = &mut self.mobjs[fire as usize];
        f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, cos_a(an)));
        f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, sin_a(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    fn fat_shot(&mut self, actor: MobjId, turn: i64) {
        let t = self.mobjs[actor as usize].target;
        let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
        if turn != 0 {
            let speed = self.info(mo).speed;
            let m = &mut self.mobjs[mo as usize];
            m.angle = m.angle.wrapping_add(turn as u32);
            m.momx = fixed_mul(speed, cos_a(m.angle));
            m.momy = fixed_mul(speed, sin_a(m.angle));
        }
    }

    fn a_skull_attack(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor as usize].target else { return };
        self.mobjs[actor as usize].flags |= mf::CHARGING;
        let s = self.info(actor).attacksound;
        self.start_sound(Origin::Mobj(actor), s);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.height)
        };
        let a = &mut self.mobjs[actor as usize];
        a.momx = fixed_mul(SKULLSPEED, cos_a(a.angle));
        a.momy = fixed_mul(SKULLSPEED, sin_a(a.angle));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for th in &self.thinkers {
            if let Thinker::Mobj(m) = th {
                let mo = &self.mobjs[*m as usize];
                if !mo.removed && mo.ty == mt::LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let a = &self.mobjs[actor as usize];
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[a.ty].radius + self.mobjinfo[mt::LOST_SOUL].radius) / 2;
        let x = a.x.wrapping_add(fixed_mul(prestep, cos_a(angle)));
        let y = a.y.wrapping_add(fixed_mul(prestep, sin_a(angle)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, mt::LOST_SOUL);
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj as usize].target = self.mobjs[actor as usize].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: MobjId) {
        let ds = self.info(actor).deathsound;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + (self.p_random() % 3) as usize,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + (self.p_random() % 2) as usize,
            s => s,
        };
        let ty = self.mobjs[actor as usize].ty;
        if ty == mt::SPIDER_MASTERMIND || ty == mt::CYBERDEMON {
            self.start_sound(Origin::None, sound);
        } else {
            self.start_sound(Origin::Mobj(actor), sound);
        }
    }

    pub fn a_explode(&mut self, actor: MobjId) {
        if self.variant_on && self.mobjs[actor as usize].ty == mt::BARREL {
            self.paint_barrel(actor);
        }
        let t = self.mobjs[actor as usize].target;
        self.radius_attack(actor, t, 128);
    }

    pub fn a_boss_death(&mut self, mo: MobjId) {
        let ty = self.mobjs[mo as usize].ty;
        if self.commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != mt::MANCUBUS && ty != mt::ARACHNOTRON {
                return;
            }
        } else if self.ultimate {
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
        } else {
            if self.gamemap != 8 {
                return;
            }
            if ty == mt::BARON && self.gameepisode != 1 {
                return;
            }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        for th in &self.thinkers {
            if let Thinker::Mobj(m2) = *th {
                let o = &self.mobjs[m2 as usize];
                if !o.removed && m2 != mo && o.ty == ty && o.health > 0 {
                    return;
                }
            }
        }
        if self.commercial {
            if self.gamemap == 7 {
                if ty == mt::MANCUBUS {
                    self.ev_do_floor_tag(666, spec::FloorType::LowerFloorToLowest);
                    return;
                }
                if ty == mt::ARACHNOTRON {
                    self.ev_do_floor_tag(667, spec::FloorType::RaiseToTexture);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, spec::FloorType::LowerFloorToLowest);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, spec::DoorType::BlazeOpen);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, spec::FloorType::LowerFloorToLowest);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    pub fn a_keen_die(&mut self, mo: MobjId) {
        self.mobjs[mo as usize].flags &= !mf::SOLID;
        let ty = self.mobjs[mo as usize].ty;
        for th in &self.thinkers {
            if let Thinker::Mobj(m2) = *th {
                let o = &self.mobjs[m2 as usize];
                if !o.removed && m2 != mo && o.ty == ty && o.health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door_tag(666, spec::DoorType::Open);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        let r = self.p_random();
        self.mobjs[th as usize].momz = r * 512;
        self.set_mobj_state(th, st::ICON_EXPLOSION_1);
        let r = self.p_random() & 7;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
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
        self.mobjs[newmobj as usize].target = Some(targ);
        let n = &self.mobjs[newmobj as usize];
        let tics = self.states[n.state].tics;
        let ydiff = self.mobjs[targ as usize].y.wrapping_sub(self.mobjs[mo as usize].y);
        if n.momy != 0 && tics != 0 {
            self.mobjs[newmobj as usize].reactiontime = (ydiff / n.momy) / tics;
        }
        self.start_sound(Origin::None, sfx::BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: MobjId) {
        self.mobjs[mo as usize].reactiontime -= 1;
        if self.mobjs[mo as usize].reactiontime != 0 {
            return;
        }
        let (tx, ty, tz) = match self.mobjs[mo as usize].target {
            Some(t) => (self.mobjs[t as usize].x, self.mobjs[t as usize].y, self.mobjs[t as usize].z),
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty, tz, mt::SPAWN_FIRE);
        self.start_sound(Origin::Mobj(fog), sfx::TELEPT);
        let r = self.p_random();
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
            let s = self.info(newmobj).seestate;
            self.set_mobj_state(newmobj, s);
        }
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    /// Run the action of a state that an object enters.
    pub fn mobj_action(&mut self, id: MobjId, action: Action) {
        use Action as A;
        match action {
            A::None => {}
            A::LookForATarget => self.a_look(id),
            A::Chase => self.a_chase(id),
            A::ChaseWithHoofStep => {
                self.start_sound(Origin::Mobj(id), sfx::HOOF);
                self.a_chase(id)
            }
            A::ChaseWithMetalStep => {
                self.start_sound(Origin::Mobj(id), sfx::METAL);
                self.a_chase(id)
            }
            A::ChaseWithArachnotronStep => {
                self.start_sound(Origin::Mobj(id), sfx::BSPWLK);
                self.a_chase(id)
            }
            A::FaceTarget => self.a_face_target(id),
            A::ZombiemanShot => self.a_pos_attack(id),
            A::ShotgunGuyShot => self.a_spos_attack(id, 3),
            A::ChaingunnerShot => self.a_spos_attack(id, 1),
            A::ChaingunnerKeepsFiring => self.a_monster_refire(id, 40),
            A::MastermindKeepsFiring => self.a_monster_refire(id, 10),
            A::ImpAttack => self.a_missile_or_melee(id, true, sfx::CLAW, 8, 3, Some(mt::IMP_SHOT)),
            A::DemonBite => self.a_missile_or_melee(id, true, 0, 10, 4, None),
            A::CacodemonAttack => self.a_missile_or_melee(id, true, 0, 6, 10, Some(mt::CACODEMON_SHOT)),
            A::BaronAttack => self.a_missile_or_melee(id, false, sfx::CLAW, 8, 10, Some(mt::BARON_SHOT)),
            A::CyberdemonRocket => {
                let Some(t) = self.mobjs[id as usize].target else { return };
                self.a_face_target(id);
                self.spawn_missile(id, Some(t), mt::ROCKET);
            }
            A::ArachnotronShot => {
                let Some(t) = self.mobjs[id as usize].target else { return };
                self.a_face_target(id);
                self.spawn_missile(id, Some(t), mt::ARACHNOTRON_SHOT);
            }
            A::RevenantSwing => {
                if self.mobjs[id as usize].target.is_none() {
                    return;
                }
                self.a_face_target(id);
                self.start_sound(Origin::Mobj(id), sfx::SKESWG);
            }
            A::RevenantPunch => {
                if self.mobjs[id as usize].target.is_none() {
                    return;
                }
                self.a_face_target(id);
                if self.check_melee_range(id) {
                    let damage = ((self.p_random() % 10) + 1) * 6;
                    self.start_sound(Origin::Mobj(id), sfx::SKEPCH);
                    self.melee_damage(id, damage);
                }
            }
            A::RevenantLaunch => self.a_skel_missile(id),
            A::Homing => self.a_tracer(id),
            A::MancubusReady => {
                self.a_face_target(id);
                self.start_sound(Origin::Mobj(id), sfx::MANATK);
            }
            A::MancubusVolley1 => {
                self.a_face_target(id);
                let m = &mut self.mobjs[id as usize];
                m.angle = m.angle.wrapping_add(FATSPREAD);
                self.fat_shot(id, 0);
                self.fat_shot(id, FATSPREAD as i64);
            }
            A::MancubusVolley2 => {
                self.a_face_target(id);
                let m = &mut self.mobjs[id as usize];
                m.angle = m.angle.wrapping_sub(FATSPREAD);
                self.fat_shot(id, 0);
                self.fat_shot(id, (FATSPREAD.wrapping_mul(2)).wrapping_neg() as i64);
            }
            A::MancubusVolley3 => {
                self.a_face_target(id);
                self.fat_shot(id, (FATSPREAD / 2).wrapping_neg() as i64);
                self.fat_shot(id, (FATSPREAD / 2) as i64);
            }
            A::ArchVileChase => self.a_vile_chase(id),
            A::ArchVileStart => self.start_sound(Origin::Mobj(id), sfx::VILATK),
            A::ArchVileMark => self.a_vile_target(id),
            A::ArchVileBlast => self.a_vile_attack(id),
            A::FireFollows => self.a_fire(id),
            A::FireFollowsWithCrackle => {
                self.start_sound(Origin::Mobj(id), sfx::FLAME);
                self.a_fire(id)
            }
            A::FireStarts => {
                self.start_sound(Origin::Mobj(id), sfx::FLAMST);
                self.a_fire(id)
            }
            A::LostSoulCharge => self.a_skull_attack(id),
            A::PainElementalAttack => {
                if self.mobjs[id as usize].target.is_none() {
                    return;
                }
                self.a_face_target(id);
                let a = self.mobjs[id as usize].angle;
                self.pain_shoot_skull(id, a);
            }
            A::PainElementalDeath => {
                self.mobjs[id as usize].flags &= !mf::SOLID;
                let a = self.mobjs[id as usize].angle;
                self.pain_shoot_skull(id, a.wrapping_add(ANG90));
                self.pain_shoot_skull(id, a.wrapping_add(ANG180));
                self.pain_shoot_skull(id, a.wrapping_add(ANG270));
            }
            A::PainSound => {
                let s = self.info(id).painsound;
                if s != 0 {
                    self.start_sound(Origin::Mobj(id), s);
                }
            }
            A::BecomePassable => self.mobjs[id as usize].flags &= !mf::SOLID,
            A::DeathCry => self.a_scream(id),
            A::GibSound => self.start_sound(Origin::Mobj(id), sfx::SLOP),
            A::PlayerDeathCry => {
                let mut sound = sfx::PLDETH;
                if self.commercial && self.mobjs[id as usize].health < -50 {
                    sound = sfx::PDIEHI;
                }
                self.start_sound(Origin::Mobj(id), sound);
            }
            A::Explode => self.a_explode(id),
            A::LastBoss => self.a_boss_death(id),
            A::LastKeen => self.a_keen_die(id),
            A::IconWakes => {
                self.braintargets.clear();
                self.braintargeton = 0;
                for i in 0..self.thinkers.len() {
                    if let Thinker::Mobj(m) = self.thinkers[i] {
                        let o = &self.mobjs[m as usize];
                        if !o.removed && o.ty == mt::CUBE_TARGET {
                            self.braintargets.push(m);
                        }
                    }
                }
                self.start_sound(Origin::None, sfx::BOSSIT);
            }
            A::IconPain => self.start_sound(Origin::None, sfx::BOSPN),
            A::IconDeathExplosions => {
                let (mx, my) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
                let mut x = mx.wrapping_sub(196 * FRACUNIT);
                while x < mx.wrapping_add(320 * FRACUNIT) {
                    let y = my.wrapping_sub(320 * FRACUNIT);
                    self.brain_explosion(x, y);
                    x = x.wrapping_add(FRACUNIT * 8);
                }
                self.start_sound(Origin::None, sfx::BOSDTH);
            }
            A::IconExplosionAgain => {
                let (mx, my) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
                let x = mx.wrapping_add(self.p_subrandom().wrapping_mul(2048));
                self.brain_explosion(x, my);
            }
            A::IconEndsLevel => self.exit_level(),
            A::SpitCube => self.a_brain_spit(id),
            A::CubeFlies => self.a_spawn_fly(id),
            A::CubeFliesWithSound => {
                self.start_sound(Origin::Mobj(id), sfx::BOSCUB);
                self.a_spawn_fly(id)
            }
            A::BFGRays => self.a_bfg_spray(id),
            // weapon actions never run on objects
            _ => {}
        }
    }
}
