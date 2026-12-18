// Monsters (chapter 06).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::math::*;
use crate::tables::{mt, sfx, st, Action};

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0x0c00_0000;
const SKULLSPEED: Fixed = 20 * FRACUNIT;

impl Game {
    // ---------------- noise ----------------
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.level.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        let st_ = self.soundtarget;
        {
            let s = &mut self.level.sectors[sec];
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st_;
        }
        let n = self.level.sectors[sec].linecount;
        let start = self.level.sectors[sec].lines_start;
        for i in 0..n {
            let li = self.level.sector_lines[start + i];
            let l = self.level.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            // opening, without changing the last opening
            let back = match l.backsector {
                Some(b) => b,
                None => continue,
            };
            let f = &self.level.sectors[l.frontsector];
            let b = &self.level.sectors[back];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let other = if self.level.sides[l.sidenum[0] as usize].sector == sec {
                self.level.sides[l.sidenum[1] as usize].sector
            } else {
                self.level.sides[l.sidenum[0] as usize].sector
            };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.mobjs[emitter as usize].sector;
        self.recursive_sound(sec, 0);
    }

    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return false,
        };
        let a = &self.mobjs[actor as usize];
        let pl = &self.mobjs[t as usize];
        let dist = aprox_distance(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        let reach = if self.version == GameVersion::V1_2 { MELEERANGE } else { MELEERANGE - 20 * FRACUNIT + self.mobjinfo[pl.type_].radius };
        if dist >= reach {
            return false;
        }
        self.check_sight(actor, t)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let t = self.mobjs[actor as usize].target.unwrap();
        if !self.check_sight(actor, t) {
            return false;
        }
        let a = &mut self.mobjs[actor as usize];
        if a.flags & MF_JUSTHIT != 0 {
            a.flags &= !MF_JUSTHIT;
            return true;
        }
        if a.reactiontime != 0 {
            return false;
        }
        let tm = &self.mobjs[t as usize];
        let a = &self.mobjs[actor as usize];
        let mut dist = aprox_distance(a.x.wrapping_sub(tm.x), a.y.wrapping_sub(tm.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.type_].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == mt::MT_ARCH_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == mt::MT_REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == mt::MT_CYBERDEMON || ty == mt::MT_SPIDER_MASTERMIND || ty == mt::MT_LOST_SOUL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if ty == mt::MT_CYBERDEMON && dist > 160 {
            dist = 160;
        }
        self.p_random() >= dist
    }

    fn p_move(&mut self, actor: MobjId) -> bool {
        let md = self.mobjs[actor as usize].movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            crate::fatal("Weird actor->movedir!");
        }
        let a = &self.mobjs[actor as usize];
        let speed = self.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            let a = &mut self.mobjs[actor as usize];
            if a.flags & MF_FLOAT != 0 && self.floatok {
                if a.z < self.tmfloorz {
                    a.z += 4 * FRACUNIT;
                } else {
                    a.z -= 4 * FRACUNIT;
                }
                a.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit <= 0 {
                return false;
            }
            a.movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        }
        let a = &mut self.mobjs[actor as usize];
        a.flags &= !MF_INFLOAT;
        if a.flags & MF_FLOAT == 0 {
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
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => crate::fatal("P_NewChaseDir: called with no target"),
        };
        let olddir = self.mobjs[actor as usize].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[t as usize].x.wrapping_sub(self.mobjs[actor as usize].x);
        let deltay = self.mobjs[t as usize].y.wrapping_sub(self.mobjs[actor as usize].y);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT { 0 } else if deltax < -10 * FRACUNIT { 4 } else { DI_NODIR };
        d[2] = if deltay < -10 * FRACUNIT { 6 } else if deltay > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            let md = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mobjs[actor as usize].movedir = md;
            if md != turnaround && self.try_walk(actor) {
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
            let mut skip = false;
            if !self.playeringame[ll as usize] {
                skip = true;
            } else {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop {
                    return false;
                }
                let pmo = self.players[ll as usize].mo;
                if self.players[ll as usize].health <= 0 || pmo.is_none() {
                    skip = true;
                } else {
                    let pmo = pmo.unwrap();
                    if !self.check_sight(actor, pmo) {
                        skip = true;
                    } else if !allaround {
                        let a = &self.mobjs[actor as usize];
                        let p = &self.mobjs[pmo as usize];
                        let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                        if an > ANG90 && an < ANG270 {
                            let dist = aprox_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                            if dist > MELEERANGE {
                                skip = true;
                            }
                        }
                    }
                    if !skip {
                        self.mobjs[actor as usize].target = Some(pmo);
                        return true;
                    }
                }
            }
            let _ = skip;
            let a = &mut self.mobjs[actor as usize];
            a.lastlook = (a.lastlook + 1) & 3;
        }
    }

    fn face_target(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        let (tx, ty, tf) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y, self.mobjs[t as usize].flags);
        let a = &mut self.mobjs[actor as usize];
        a.flags &= !MF_AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tf & MF_SHADOW != 0 {
            let r = self.p_subrandom();
            let a = &mut self.mobjs[actor as usize];
            a.angle = a.angle.wrapping_add((r << 21) as u32);
        }
    }

    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor as usize].threshold = 0;
        let sec = self.mobjs[actor as usize].sector;
        let targ = self.level.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.mobjs[t as usize].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor as usize].target = Some(t);
                if self.mobjs[actor as usize].flags & MF_AMBUSH != 0 {
                    if self.check_sight(actor, t) {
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
        let ty = self.mobjs[actor as usize].type_;
        let info = self.mobjinfo[ty];
        if info.seesound != 0 {
            let sound = match info.seesound {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + self.p_random() % 3,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + self.p_random() % 2,
                s => s,
            };
            if ty == mt::MT_SPIDER_MASTERMIND || ty == mt::MT_CYBERDEMON {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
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
            if self.version == GameVersion::V1_2 {
                a.threshold -= 1;
            } else if dead {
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
        let ty = self.mobjs[actor as usize].type_;
        let info = self.mobjinfo[ty];
        let tok = match target {
            None => false,
            Some(t) => self.mobjs[t as usize].flags & MF_SHOOTABLE != 0,
        };
        if !tok {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        if self.mobjs[actor as usize].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor as usize].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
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
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.fastparm && self.mobjs[actor as usize].movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor as usize].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor as usize].threshold == 0 {
            let t = self.mobjs[actor as usize].target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) {
                return;
            }
        }
        let a = &mut self.mobjs[actor as usize];
        a.movecount -= 1;
        if a.movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(SoundOrigin::Mobj(actor), info.activesound);
        }
    }

    fn target_of(&self, actor: MobjId) -> Option<MobjId> {
        self.mobjs[actor as usize].target
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.target_of(actor).is_none() {
            return;
        }
        self.face_target(actor);
        let angle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound(SoundOrigin::Mobj(actor), sfx::PISTOL);
        let angle = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId, n: i32) {
        if self.target_of(actor).is_none() {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::SHOTGN);
        self.face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..n {
            let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_refire_monster(&mut self, actor: MobjId, chance: i32) {
        self.face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let t = self.target_of(actor);
        let lost = match t {
            None => true,
            Some(t) => self.mobjs[t as usize].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let ss = self.mobjinfo[self.mobjs[actor as usize].type_].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn melee_or_missile(&mut self, actor: MobjId, sound: i32, dmg_mod: i32, dmg_mul: i32, missile: Option<usize>, face: bool) {
        let t = match self.target_of(actor) {
            Some(t) => t,
            None => return,
        };
        if face {
            self.face_target(actor);
        }
        if self.check_melee_range(actor) {
            if sound != 0 {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
            let damage = (self.p_random() % dmg_mod + 1) * dmg_mul;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        if let Some(m) = missile {
            let t = self.target_of(actor);
            self.spawn_missile(actor, t, m);
        }
    }

    fn set_missile_angle(&mut self, mo: MobjId, angle: u32) {
        let speed = self.mobjinfo[self.mobjs[mo as usize].type_].speed;
        let m = &mut self.mobjs[mo as usize];
        m.angle = angle;
        let an = fine(angle);
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    fn a_fire(&mut self, actor: MobjId) {
        let dest = match self.mobjs[actor as usize].tracer {
            Some(d) => d,
            None => return,
        };
        let vile = match self.mobjs[actor as usize].target {
            Some(v) => v,
            None => return,
        };
        if !self.check_sight(vile, dest) {
            return;
        }
        let (dx, dy, dz, dang) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.angle)
        };
        let an = fine(dang);
        self.unset_thing_position(actor);
        {
            let a = &mut self.mobjs[actor as usize];
            a.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
            a.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
            a.z = dz;
        }
        self.set_thing_position(actor);
    }

    fn pit_vile_check(&mut self, thing: MobjId) -> bool {
        let t = &self.mobjs[thing as usize];
        if t.flags & MF_CORPSE == 0 {
            return true;
        }
        if t.tics != -1 {
            return true;
        }
        let info = self.mobjinfo[t.type_];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius.wrapping_add(self.mobjinfo[mt::MT_ARCH_VILE].radius);
        if t.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        self.corpsehit = Some(thing);
        let (x, y) = {
            let c = &mut self.mobjs[thing as usize];
            c.momx = 0;
            c.momy = 0;
            c.height = c.height.wrapping_shl(2);
            (c.x, c.y)
        };
        let check = self.check_position(thing, x, y);
        self.mobjs[thing as usize].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let md = self.mobjs[actor as usize].movedir;
        if md != DI_NODIR {
            let a = &self.mobjs[actor as usize];
            let speed = self.mobjinfo[a.type_].speed;
            self.viletryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let ox = self.level.bmaporgx;
            let oy = self.level.bmaporgy;
            let xl = self.viletryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = Some(actor);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, &mut |g: &mut Game, t| g.pit_vile_check(t)) {
                        let corpse = self.corpsehit.unwrap();
                        let temp = self.mobjs[actor as usize].target;
                        self.mobjs[actor as usize].target = Some(corpse);
                        self.face_target(actor);
                        self.mobjs[actor as usize].target = temp;
                        self.set_mobj_state(actor, st::S_ARCH_VILE_HEAL_1);
                        self.start_sound(SoundOrigin::Mobj(corpse), sfx::SLOP);
                        let info = self.mobjinfo[self.mobjs[corpse as usize].type_];
                        self.set_mobj_state(corpse, info.raisestate);
                        let c = &mut self.mobjs[corpse as usize];
                        c.height = c.height.wrapping_shl(2);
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

    fn a_skull_attack(&mut self, actor: MobjId) {
        let dest = match self.target_of(actor) {
            Some(t) => t,
            None => return,
        };
        self.mobjs[actor as usize].flags |= MF_SKULLFLY;
        let snd = self.mobjinfo[self.mobjs[actor as usize].type_].attacksound;
        self.start_sound(SoundOrigin::Mobj(actor), snd);
        self.face_target(actor);
        let (dx, dy, dz, dh) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.height)
        };
        let a = &mut self.mobjs[actor as usize];
        let an = fine(a.angle);
        a.momx = fixed_mul(SKULLSPEED, finecosine(an));
        a.momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = aprox_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(id) = *t {
                let m = &self.mobjs[id as usize];
                if !m.removed && m.type_ == mt::MT_LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let an = fine(angle);
        let a = &self.mobjs[actor as usize];
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[a.type_].radius + self.mobjinfo[mt::MT_LOST_SOUL].radius) / 2;
        let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = a.y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, mt::MT_LOST_SOUL);
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj as usize].target = self.mobjs[actor as usize].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: MobjId) {
        let ty = self.mobjs[actor as usize].type_;
        let ds = self.mobjinfo[ty].deathsound;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + self.p_random() % 3,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + self.p_random() % 2,
            s => s,
        };
        if ty == mt::MT_SPIDER_MASTERMIND || ty == mt::MT_CYBERDEMON {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(actor), sound);
        }
    }

    fn all_others_dead(&self, mo: MobjId) -> bool {
        let ty = self.mobjs[mo as usize].type_;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(id) = *t {
                let m = &self.mobjs[id as usize];
                if !m.removed && id != mo && m.type_ == ty && m.health > 0 {
                    return false;
                }
            }
        }
        true
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let ty = self.mobjs[mo as usize].type_;
        let ultimate = self.version >= GameVersion::Ultimate && self.version != GameVersion::Hacx;
        if self.is_commercial() {
            if self.gamemap != 7 {
                return;
            }
            if ty != mt::MT_MANCUBUS && ty != mt::MT_ARACHNOTRON {
                return;
            }
        } else if ultimate {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || ty != mt::MT_BARON {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || ty != mt::MT_CYBERDEMON {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || ty != mt::MT_SPIDER_MASTERMIND {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if ty != mt::MT_CYBERDEMON {
                            return;
                        }
                    }
                    8 => {
                        if ty != mt::MT_SPIDER_MASTERMIND {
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
            if ty == mt::MT_BARON && self.gameepisode != 1 {
                return;
            }
        }
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        if !self.all_others_dead(mo) {
            return;
        }
        if self.is_commercial() {
            if self.gamemap == 7 {
                if ty == mt::MT_MANCUBUS {
                    self.ev_do_floor(None, 666, 1);
                    return;
                }
                if ty == mt::MT_ARACHNOTRON {
                    self.ev_do_floor(None, 667, 5);
                    return;
                }
            }
        } else if ultimate {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor(None, 666, 1);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door(None, 666, 6);
                        return;
                    }
                    8 => {
                        self.ev_do_floor(None, 666, 1);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        } else if self.gameepisode == 1 {
            self.ev_do_floor(None, 666, 1);
            return;
        }
        self.exit_level();
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, mt::MT_ROCKET);
        let r = self.p_random();
        self.mobjs[th as usize].momz = r * 512;
        self.set_mobj_state(th, st::S_ICON_EXPLOSION_1);
        let r = self.p_random() & 7;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    pub fn mobj_action(&mut self, action: Action, actor: MobjId) {
        match action {
            Action::LookForATarget => self.a_look(actor),
            Action::Chase => self.a_chase(actor),
            Action::ChaseWithHoofStep => {
                self.start_sound(SoundOrigin::Mobj(actor), sfx::HOOF);
                self.a_chase(actor);
            }
            Action::ChaseWithMetalStep => {
                self.start_sound(SoundOrigin::Mobj(actor), sfx::METAL);
                self.a_chase(actor);
            }
            Action::ChaseWithArachnotronStep => {
                self.start_sound(SoundOrigin::Mobj(actor), sfx::BSPWLK);
                self.a_chase(actor);
            }
            Action::FaceTarget => self.face_target(actor),
            Action::ZombiemanShot => self.a_pos_attack(actor),
            Action::ShotgunGuyShot => self.a_spos_attack(actor, 3),
            Action::ChaingunnerShot => self.a_spos_attack(actor, 1),
            Action::ChaingunnerKeepsFiring => self.a_refire_monster(actor, 40),
            Action::MastermindKeepsFiring => self.a_refire_monster(actor, 10),
            Action::ImpAttack => self.melee_or_missile(actor, sfx::CLAW, 8, 3, Some(mt::MT_IMP_SHOT), true),
            Action::DemonBite => {
                if self.target_of(actor).is_none() {
                    return;
                }
                self.face_target(actor);
                if self.version == GameVersion::V1_2 {
                    let damage = ((self.p_random() % 10) + 1) * 4;
                    let ang = self.mobjs[actor as usize].angle;
                    self.line_attack(actor, ang, MELEERANGE, 0, damage);
                } else if self.check_melee_range(actor) {
                    let damage = ((self.p_random() % 10) + 1) * 4;
                    let t = self.target_of(actor).unwrap();
                    self.damage_mobj(t, Some(actor), Some(actor), damage);
                }
            }
            Action::CacodemonAttack => self.melee_or_missile(actor, 0, 6, 10, Some(mt::MT_CACODEMON_SHOT), true),
            Action::BaronAttack => self.melee_or_missile(actor, sfx::CLAW, 8, 10, Some(mt::MT_BARON_SHOT), false),
            Action::CyberdemonRocket => {
                if self.target_of(actor).is_none() {
                    return;
                }
                self.face_target(actor);
                let t = self.target_of(actor);
                self.spawn_missile(actor, t, mt::MT_ROCKET);
            }
            Action::ArachnotronShot => {
                if self.target_of(actor).is_none() {
                    return;
                }
                self.face_target(actor);
                let t = self.target_of(actor);
                self.spawn_missile(actor, t, mt::MT_ARACHNOTRON_SHOT);
            }
            Action::RevenantSwing => {
                if self.target_of(actor).is_none() {
                    return;
                }
                self.face_target(actor);
                self.start_sound(SoundOrigin::Mobj(actor), sfx::SKESWG);
            }
            Action::RevenantPunch => {
                let t = match self.target_of(actor) {
                    Some(t) => t,
                    None => return,
                };
                self.face_target(actor);
                if self.check_melee_range(actor) {
                    let damage = ((self.p_random() % 10) + 1) * 6;
                    self.start_sound(SoundOrigin::Mobj(actor), sfx::SKEPCH);
                    self.damage_mobj(t, Some(actor), Some(actor), damage);
                }
            }
            Action::RevenantLaunch => {
                if self.target_of(actor).is_none() {
                    return;
                }
                self.face_target(actor);
                self.mobjs[actor as usize].z += 16 * FRACUNIT;
                let t = self.target_of(actor);
                let mo = self.spawn_missile(actor, t, mt::MT_REVENANT_MISSILE);
                self.mobjs[actor as usize].z -= 16 * FRACUNIT;
                let m = &mut self.mobjs[mo as usize];
                m.x = m.x.wrapping_add(m.momx);
                m.y = m.y.wrapping_add(m.momy);
                m.tracer = t;
            }
            Action::Homing => {
                if self.gametic & 3 != 0 {
                    return;
                }
                let (x, y, z, mx, my) = {
                    let a = &self.mobjs[actor as usize];
                    (a.x, a.y, a.z, a.momx, a.momy)
                };
                self.spawn_puff(x, y, z);
                let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, mt::MT_SMOKE);
                self.mobjs[th as usize].momz = FRACUNIT;
                let r = self.p_random() & 3;
                let m = &mut self.mobjs[th as usize];
                m.tics -= r;
                if m.tics < 1 {
                    m.tics = 1;
                }
                let dest = match self.mobjs[actor as usize].tracer {
                    Some(d) => d,
                    None => return,
                };
                if self.mobjs[dest as usize].health <= 0 {
                    return;
                }
                let (dx, dy, dz) = (self.mobjs[dest as usize].x, self.mobjs[dest as usize].y, self.mobjs[dest as usize].z);
                let speed = self.mobjinfo[self.mobjs[actor as usize].type_].speed;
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
                let ex = fine(a.angle);
                a.momx = fixed_mul(speed, finecosine(ex));
                a.momy = fixed_mul(speed, finesine(ex));
                let mut dist = aprox_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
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
            Action::MancubusReady => {
                self.face_target(actor);
                self.start_sound(SoundOrigin::Mobj(actor), sfx::MANATK);
            }
            Action::MancubusVolley1 | Action::MancubusVolley2 | Action::MancubusVolley3 => {
                self.face_target(actor);
                let t = self.target_of(actor);
                match action {
                    Action::MancubusVolley1 => {
                        let a = &mut self.mobjs[actor as usize];
                        a.angle = a.angle.wrapping_add(FATSPREAD);
                        self.spawn_missile(actor, t, mt::MT_MANCUBUS_SHOT);
                        let mo = self.spawn_missile(actor, t, mt::MT_MANCUBUS_SHOT);
                        let an = self.mobjs[mo as usize].angle.wrapping_add(FATSPREAD);
                        self.set_missile_angle(mo, an);
                    }
                    Action::MancubusVolley2 => {
                        let a = &mut self.mobjs[actor as usize];
                        a.angle = a.angle.wrapping_sub(FATSPREAD);
                        self.spawn_missile(actor, t, mt::MT_MANCUBUS_SHOT);
                        let mo = self.spawn_missile(actor, t, mt::MT_MANCUBUS_SHOT);
                        let an = self.mobjs[mo as usize].angle.wrapping_sub(FATSPREAD * 2);
                        self.set_missile_angle(mo, an);
                    }
                    _ => {
                        let mo = self.spawn_missile(actor, t, mt::MT_MANCUBUS_SHOT);
                        let an = self.mobjs[mo as usize].angle.wrapping_sub(FATSPREAD / 2);
                        self.set_missile_angle(mo, an);
                        let mo = self.spawn_missile(actor, t, mt::MT_MANCUBUS_SHOT);
                        let an = self.mobjs[mo as usize].angle.wrapping_add(FATSPREAD / 2);
                        self.set_missile_angle(mo, an);
                    }
                }
            }
            Action::ArchVileChase => self.a_vile_chase(actor),
            Action::ArchVileStart => self.start_sound(SoundOrigin::Mobj(actor), sfx::VILATK),
            Action::ArchVileMark => {
                let t = match self.target_of(actor) {
                    Some(t) => t,
                    None => return,
                };
                self.face_target(actor);
                let (tx, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].z);
                let fog = self.spawn_mobj(tx, tx, tz, mt::MT_ARCH_VILE_FIRE);
                self.mobjs[actor as usize].tracer = Some(fog);
                self.mobjs[fog as usize].target = Some(actor);
                self.mobjs[fog as usize].tracer = Some(t);
                self.a_fire(fog);
            }
            Action::ArchVileBlast => {
                let t = match self.target_of(actor) {
                    Some(t) => t,
                    None => return,
                };
                self.face_target(actor);
                if !self.check_sight(actor, t) {
                    return;
                }
                self.start_sound(SoundOrigin::Mobj(actor), sfx::BAREXP);
                self.damage_mobj(t, Some(actor), Some(actor), 20);
                let mass = self.mobjinfo[self.mobjs[t as usize].type_].mass;
                self.mobjs[t as usize].momz = if mass != 0 { 1000 * FRACUNIT / mass } else { 0 };
                let an = fine(self.mobjs[actor as usize].angle);
                let fire = match self.mobjs[actor as usize].tracer {
                    Some(f) => f,
                    None => return,
                };
                let (tx, ty) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
                let f = &mut self.mobjs[fire as usize];
                f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
                f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
                self.radius_attack(fire, Some(actor), 70);
            }
            Action::FireFollows => self.a_fire(actor),
            Action::FireFollowsWithCrackle => {
                self.start_sound(SoundOrigin::Mobj(actor), sfx::FLAME);
                self.a_fire(actor);
            }
            Action::FireStarts => {
                self.start_sound(SoundOrigin::Mobj(actor), sfx::FLAMST);
                self.a_fire(actor);
            }
            Action::LostSoulCharge => self.a_skull_attack(actor),
            Action::PainElementalAttack => {
                if self.target_of(actor).is_none() {
                    return;
                }
                self.face_target(actor);
                let a = self.mobjs[actor as usize].angle;
                self.a_pain_shoot_skull(actor, a);
            }
            Action::PainElementalDeath => {
                self.mobjs[actor as usize].flags &= !MF_SOLID;
                let a = self.mobjs[actor as usize].angle;
                self.a_pain_shoot_skull(actor, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(actor, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(actor, a.wrapping_add(ANG270));
            }
            Action::PainSound => {
                let ps = self.mobjinfo[self.mobjs[actor as usize].type_].painsound;
                if ps != 0 {
                    self.start_sound(SoundOrigin::Mobj(actor), ps);
                }
            }
            Action::BecomePassable => self.mobjs[actor as usize].flags &= !MF_SOLID,
            Action::DeathCry => self.a_scream(actor),
            Action::GibSound => self.start_sound(SoundOrigin::Mobj(actor), sfx::SLOP),
            Action::PlayerDeathCry => {
                let s = if self.is_commercial() && self.mobjs[actor as usize].health < -50 { sfx::PDIEHI } else { sfx::PLDETH };
                self.start_sound(SoundOrigin::Mobj(actor), s);
            }
            Action::Explode => {
                let t = self.mobjs[actor as usize].target;
                self.radius_attack(actor, t, 128);
            }
            Action::LastBoss => self.a_boss_death(actor),
            Action::LastKeen => {
                self.mobjs[actor as usize].flags &= !MF_SOLID;
                if !self.all_others_dead(actor) {
                    return;
                }
                self.ev_do_door(None, 666, 3);
            }
            Action::IconWakes => {
                self.braintargets.clear();
                self.braintargeton = 0;
                for i in 0..self.thinkers.len() {
                    if let Thinker::Mobj(id) = self.thinkers[i] {
                        let m = &self.mobjs[id as usize];
                        if !m.removed && m.type_ == mt::MT_CUBE_TARGET {
                            self.braintargets.push(id);
                        }
                    }
                }
                self.start_sound(SoundOrigin::None, sfx::BOSSIT);
            }
            Action::IconPain => self.start_sound(SoundOrigin::None, sfx::BOSPN),
            Action::IconDeathExplosions => {
                let (mx, my) = (self.mobjs[actor as usize].x, self.mobjs[actor as usize].y);
                let mut x = mx.wrapping_sub(196 * FRACUNIT);
                while x < mx.wrapping_add(320 * FRACUNIT) {
                    let y = my.wrapping_sub(320 * FRACUNIT);
                    self.brain_explosion(x, y);
                    x = x.wrapping_add(FRACUNIT * 8);
                }
                self.start_sound(SoundOrigin::None, sfx::BOSDTH);
            }
            Action::IconExplosionAgain => {
                let r = self.p_subrandom();
                let x = self.mobjs[actor as usize].x.wrapping_add(r.wrapping_mul(2048));
                let y = self.mobjs[actor as usize].y;
                self.brain_explosion(x, y);
            }
            Action::IconEndsLevel => self.exit_level(),
            Action::SpitCube => {
                self.brain_easy = !self.brain_easy;
                if self.gameskill <= 1 && !self.brain_easy {
                    return;
                }
                if self.braintargets.is_empty() {
                    return;
                }
                let targ = self.braintargets[self.braintargeton];
                self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
                let newmobj = self.spawn_missile(actor, Some(targ), mt::MT_SPAWN_CUBE);
                self.mobjs[newmobj as usize].target = Some(targ);
                let (ty, my) = (self.mobjs[targ as usize].y, self.mobjs[actor as usize].y);
                let nm = &self.mobjs[newmobj as usize];
                let tics = self.states[nm.state as usize].tics;
                let rt = if nm.momy != 0 && tics != 0 { (ty.wrapping_sub(my) / nm.momy) / tics } else { 0 };
                self.mobjs[newmobj as usize].reactiontime = rt;
                self.start_sound(SoundOrigin::None, sfx::BOSPIT);
            }
            Action::CubeFlies | Action::CubeFliesWithSound => {
                if action == Action::CubeFliesWithSound {
                    self.start_sound(SoundOrigin::Mobj(actor), sfx::BOSCUB);
                }
                let m = &mut self.mobjs[actor as usize];
                m.reactiontime -= 1;
                if m.reactiontime != 0 {
                    return;
                }
                let (tx, ty, tz) = match m.target {
                    Some(t) => (self.mobjs[t as usize].x, self.mobjs[t as usize].y, self.mobjs[t as usize].z),
                    None => (0, 0, 0),
                };
                let fog = self.spawn_mobj(tx, ty, tz, mt::MT_SPAWN_FIRE);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let r = self.p_random();
                let ty_ = if r < 50 {
                    mt::MT_IMP
                } else if r < 90 {
                    mt::MT_DEMON
                } else if r < 120 {
                    mt::MT_SPECTRE
                } else if r < 130 {
                    mt::MT_PAIN_ELEMENTAL
                } else if r < 160 {
                    mt::MT_CACODEMON
                } else if r < 162 {
                    mt::MT_ARCH_VILE
                } else if r < 172 {
                    mt::MT_REVENANT
                } else if r < 192 {
                    mt::MT_ARACHNOTRON
                } else if r < 222 {
                    mt::MT_MANCUBUS
                } else if r < 246 {
                    mt::MT_HELL_KNIGHT
                } else {
                    mt::MT_BARON
                };
                let newmobj = self.spawn_mobj(tx, ty, tz, ty_);
                if self.look_for_players(newmobj, true) {
                    let ss = self.mobjinfo[ty_].seestate;
                    self.set_mobj_state(newmobj, ss);
                }
                let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
                self.teleport_move(newmobj, nx, ny);
                self.remove_mobj(actor);
            }
            Action::BfgRays => self.a_bfg_spray(actor),
            _ => {}
        }
    }
}
