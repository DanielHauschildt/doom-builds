//! Monsters (chapter 06).
use super::fixed::*;
use super::info::{mf, mt};
use super::level::*;
use super::map::{MELEERANGE, MISSILERANGE};
use super::maputl::{MAPBLOCKSHIFT, MAXRADIUS};
use super::mobj::FLOATSPEED;
use super::*;

pub const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
pub const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
pub const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const FATSPREAD: Angle = ANG90 / 8;
const TRACEANGLE: Angle = 0x0c00_0000;
const S_VILE_HEAL1: i32 = 266;
const S_BRAINEXPLODE1: i32 = 799;

impl Game {
    fn snd(&mut self, mo: usize, name: &str) {
        let s = self.info.sfx_num(name) as i32;
        self.s_start_sound(SndOrigin::Mobj(mo), s);
    }
    fn snd_global(&mut self, name: &str) {
        let s = self.info.sfx_num(name) as i32;
        self.s_start_sound(SndOrigin::None, s);
    }

    // ---- noise (§1)
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32, target: usize) {
        {
            let s = &self.lvl.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        {
            let s = &mut self.lvl.sectors[sec];
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = Some(target);
        }
        let lines: Vec<usize> = self.lvl.sector_lines(sec).to_vec();
        for li in lines {
            let l = &self.lvl.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            if l.sidenum[1] == -1 {
                continue;
            }
            let Some(b) = l.backsector else { continue };
            let f = &self.lvl.sectors[l.frontsector];
            let bk = &self.lvl.sectors[b];
            let opentop = f.ceilingheight.min(bk.ceilingheight);
            let openbottom = f.floorheight.max(bk.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let s0 = self.lvl.sides[l.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.lvl.sides[l.sidenum[1] as usize].sector } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, soundblocks, target);
            }
        }
    }

    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.validcount += 1;
        let sec = self.lvl.subsectors[self.lvl.mobjs[emitter].subsector].sector;
        self.recursive_sound(sec, 0, target);
    }

    // ---- reach (§3)
    pub fn check_melee_range(&mut self, actor: usize) -> bool {
        let Some(t) = self.lvl.mobjs[actor].target else { return false };
        let (a, pl) = (&self.lvl.mobjs[actor], &self.lvl.mobjs[t]);
        let dist = approx_dist(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        let reach = if self.version == Version::V12 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.info.mobjinfo[pl.type_].radius
        };
        if dist >= reach {
            return false;
        }
        self.check_sight(actor, t)
    }

    fn check_missile_range(&mut self, actor: usize) -> bool {
        let Some(t) = self.lvl.mobjs[actor].target else { return false };
        if !self.check_sight(actor, t) {
            return false;
        }
        if self.lvl.mobjs[actor].flags & mf::JUSTHIT != 0 {
            self.lvl.mobjs[actor].flags &= !mf::JUSTHIT;
            return true;
        }
        let a = &self.lvl.mobjs[actor];
        if a.reactiontime != 0 {
            return false;
        }
        let tg = &self.lvl.mobjs[t];
        let mut dist = approx_dist(a.x.wrapping_sub(tg.x), a.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.info.mobjinfo[a.type_].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == mt::VILE && dist > 14 * 64 {
            return false;
        }
        if ty == mt::UNDEAD {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == mt::CYBORG || ty == mt::SPIDER || ty == mt::SKULL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if ty == mt::CYBORG && dist > 160 {
            dist = 160;
        }
        self.p_random() >= dist
    }

    // ---- walking (§4)
    fn p_move(&mut self, actor: usize) -> bool {
        let md = self.lvl.mobjs[actor].movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            self.fatal("Weird actor->movedir!");
        }
        let a = &self.lvl.mobjs[actor];
        let speed = self.info.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.lvl.mobjs[actor].flags & mf::FLOAT != 0 && self.tm.floatok {
                let fz = self.tm.floorz;
                let m = &mut self.lvl.mobjs[actor];
                if m.z < fz {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                } else {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                }
                m.flags |= mf::INFLOAT;
                return true;
            }
            if self.tm.numspechit <= 0 {
                return false;
            }
            self.lvl.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.tm.numspechit;
                self.tm.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let Some(&ld) = self.tm.spechit.get((n - 1) as usize) else { continue };
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.lvl.mobjs[actor].flags &= !mf::INFLOAT;
        }
        let m = &mut self.lvl.mobjs[actor];
        if m.flags & mf::FLOAT == 0 {
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: usize) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        let r = self.p_random() & 15;
        self.lvl.mobjs[actor].movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { self.fatal("P_NewChaseDir: called with no target") };
        let olddir = self.lvl.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let (a, tg) = (&self.lvl.mobjs[actor], &self.lvl.mobjs[t]);
        let deltax = tg.x.wrapping_sub(a.x);
        let deltay = tg.y.wrapping_sub(a.y);
        let mut d1 = if deltax > 10 * FRACUNIT {
            0
        } else if deltax < -10 * FRACUNIT {
            4
        } else {
            DI_NODIR
        };
        let mut d2 = if deltay < -10 * FRACUNIT {
            6
        } else if deltay > 10 * FRACUNIT {
            2
        } else {
            DI_NODIR
        };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.lvl.mobjs[actor].movedir = DIAGS[idx];
            if DIAGS[idx] != turnaround && self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turnaround {
            d1 = DI_NODIR;
        }
        if d2 == turnaround {
            d2 = DI_NODIR;
        }
        if d1 != DI_NODIR {
            self.lvl.mobjs[actor].movedir = d1;
            if self.try_walk(actor) {
                return;
            }
        }
        if d2 != DI_NODIR {
            self.lvl.mobjs[actor].movedir = d2;
            if self.try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.lvl.mobjs[actor].movedir = olddir;
            if self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.lvl.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.lvl.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.lvl.mobjs[actor].movedir = turnaround;
            if self.try_walk(actor) {
                return;
            }
        }
        self.lvl.mobjs[actor].movedir = DI_NODIR;
    }

    /// §2.1
    pub fn look_for_players(&mut self, actor: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.lvl.mobjs[actor].lastlook - 1) & 3;
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > 64 {
                return false;
            }
            let ll = self.lvl.mobjs[actor].lastlook;
            if !self.playeringame[ll as usize] {
                self.lvl.mobjs[actor].lastlook = (ll + 1) & 3;
                continue;
            }
            let cc = c;
            c += 1;
            if cc == 2 || ll == stop {
                return false;
            }
            let p = &self.players[ll as usize];
            let ok = 'chk: {
                if p.health <= 0 {
                    break 'chk false;
                }
                let Some(pmo) = p.mo else { break 'chk false };
                if !self.check_sight(actor, pmo) {
                    break 'chk false;
                }
                if !allaround {
                    let (a, pm) = (&self.lvl.mobjs[actor], &self.lvl.mobjs[pmo]);
                    let an = point_to_angle2(a.x, a.y, pm.x, pm.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 {
                        let dist = approx_dist(pm.x.wrapping_sub(a.x), pm.y.wrapping_sub(a.y));
                        if dist > MELEERANGE {
                            break 'chk false;
                        }
                    }
                }
                self.lvl.mobjs[actor].target = Some(pmo);
                true
            };
            if ok {
                return true;
            }
            self.lvl.mobjs[actor].lastlook = (ll + 1) & 3;
        }
    }

    pub fn a_look(&mut self, actor: usize) {
        self.lvl.mobjs[actor].threshold = 0;
        let sec = self.lvl.subsectors[self.lvl.mobjs[actor].subsector].sector;
        let targ = self.lvl.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.lvl.mobjs[t].flags & mf::SHOOTABLE != 0 {
                self.lvl.mobjs[actor].target = Some(t);
                if self.lvl.mobjs[actor].flags & mf::AMBUSH != 0 {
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
        let ty = self.lvl.mobjs[actor].type_;
        let ss = self.info.mobjinfo[ty].seesound;
        if ss != 0 {
            let name = self.info.sfx[ss as usize].name.clone();
            let sound = match name.as_str() {
                "posit1" | "posit2" | "posit3" => self.info.sfx_num("posit1") as i32 + self.p_random() % 3,
                "bgsit1" | "bgsit2" => self.info.sfx_num("bgsit1") as i32 + self.p_random() % 2,
                _ => ss,
            };
            if ty == mt::SPIDER || ty == mt::CYBORG {
                self.s_start_sound(SndOrigin::None, sound);
            } else {
                self.s_start_sound(SndOrigin::Mobj(actor), sound);
            }
        }
        let see = self.info.mobjinfo[ty].seestate;
        self.set_mobj_state(actor, see);
    }

    pub fn a_chase(&mut self, actor: usize) {
        {
            let a = &mut self.lvl.mobjs[actor];
            if a.reactiontime != 0 {
                a.reactiontime -= 1;
            }
        }
        if self.lvl.mobjs[actor].threshold != 0 {
            let t = self.lvl.mobjs[actor].target;
            let dead = match t {
                None => true,
                Some(t) => self.lvl.mobjs[t].health <= 0,
            };
            if self.version != Version::V12 && dead {
                self.lvl.mobjs[actor].threshold = 0;
            } else {
                self.lvl.mobjs[actor].threshold -= 1;
            }
        }
        {
            let a = &mut self.lvl.mobjs[actor];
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
        let ty = self.lvl.mobjs[actor].type_;
        let target_ok = match self.lvl.mobjs[actor].target {
            None => false,
            Some(t) => self.lvl.mobjs[t].flags & mf::SHOOTABLE != 0,
        };
        if !target_ok {
            if self.look_for_players(actor, true) {
                return;
            }
            let s = self.info.mobjinfo[ty].spawnstate;
            self.set_mobj_state(actor, s);
            return;
        }
        if self.lvl.mobjs[actor].flags & mf::JUSTATTACKED != 0 {
            self.lvl.mobjs[actor].flags &= !mf::JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        let melee = self.info.mobjinfo[ty].meleestate;
        if melee != 0 && self.check_melee_range(actor) {
            let s = self.info.mobjinfo[ty].attacksound;
            if s != 0 {
                self.s_start_sound(SndOrigin::Mobj(actor), s);
            }
            self.set_mobj_state(actor, melee);
            return;
        }
        let missile = self.info.mobjinfo[ty].missilestate;
        'nomissile: {
            if missile != 0 {
                if self.gameskill < 4 && !self.fastparm && self.lvl.mobjs[actor].movecount != 0 {
                    break 'nomissile;
                }
                if !self.check_missile_range(actor) {
                    break 'nomissile;
                }
                self.set_mobj_state(actor, missile);
                self.lvl.mobjs[actor].flags |= mf::JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.lvl.mobjs[actor].threshold == 0 {
            let t = self.lvl.mobjs[actor].target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) {
                return;
            }
        }
        self.lvl.mobjs[actor].movecount -= 1;
        if self.lvl.mobjs[actor].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        let act = self.info.mobjinfo[ty].activesound;
        if act != 0 && self.p_random() < 3 {
            self.s_start_sound(SndOrigin::Mobj(actor), act);
        }
    }

    pub fn a_face_target(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.lvl.mobjs[actor].flags &= !mf::AMBUSH;
        let (a, tg) = (&self.lvl.mobjs[actor], &self.lvl.mobjs[t]);
        let mut an = point_to_angle2(a.x, a.y, tg.x, tg.y);
        if tg.flags & mf::SHADOW != 0 {
            an = an.wrapping_add((self.rng.sub() << 21) as u32);
        }
        self.lvl.mobjs[actor].angle = an;
    }

    pub fn a_pos_attack(&mut self, actor: usize) {
        if self.lvl.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.lvl.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.snd(actor, "pistol");
        angle = angle.wrapping_add((self.rng.sub() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    pub fn a_spos_attack(&mut self, actor: usize) {
        if self.lvl.mobjs[actor].target.is_none() {
            return;
        }
        self.snd(actor, "shotgn");
        self.a_face_target(actor);
        let bangle = self.lvl.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 {
            let angle = bangle.wrapping_add((self.rng.sub() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    pub fn a_cpos_attack(&mut self, actor: usize) {
        if self.lvl.mobjs[actor].target.is_none() {
            return;
        }
        self.snd(actor, "shotgn");
        self.a_face_target(actor);
        let bangle = self.lvl.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        let angle = bangle.wrapping_add((self.rng.sub() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn refire_common(&mut self, actor: usize, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let lost = match self.lvl.mobjs[actor].target {
            None => true,
            Some(t) => self.lvl.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let s = self.info.mobjinfo[self.lvl.mobjs[actor].type_].seestate;
            self.set_mobj_state(actor, s);
        }
    }
    pub fn a_cpos_refire(&mut self, actor: usize) {
        self.refire_common(actor, 40);
    }
    pub fn a_spid_refire(&mut self, actor: usize) {
        self.refire_common(actor, 10);
    }

    pub fn a_bspi_attack(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.spawn_missile(actor, Some(t), mt::ARACHPLAZ);
    }

    pub fn a_troop_attack(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.snd(actor, "claw");
            let damage = (self.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), mt::TROOPSHOT);
    }

    pub fn a_sarg_attack(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.version <= Version::V12 {
            let damage = ((self.p_random() % 10) + 1) * 4;
            let an = self.lvl.mobjs[actor].angle;
            self.line_attack(actor, an, MELEERANGE, 0, damage);
            return;
        }
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 4;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    pub fn a_head_attack(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), mt::HEADSHOT);
    }

    pub fn a_cyber_attack(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.spawn_missile(actor, Some(t), mt::ROCKET);
    }

    pub fn a_bruis_attack(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        if self.check_melee_range(actor) {
            self.snd(actor, "claw");
            let damage = (self.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), mt::BRUISERSHOT);
    }

    pub fn a_skel_missile(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.lvl.mobjs[actor].z = self.lvl.mobjs[actor].z.wrapping_add(16 * FRACUNIT);
        let mo = self.spawn_missile(actor, Some(t), mt::TRACER);
        self.lvl.mobjs[actor].z = self.lvl.mobjs[actor].z.wrapping_sub(16 * FRACUNIT);
        let m = &mut self.lvl.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    pub fn a_tracer(&mut self, actor: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, mx, my) = {
            let a = &self.lvl.mobjs[actor];
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, mt::SMOKE);
        self.lvl.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        {
            let t = &mut self.lvl.mobjs[th];
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        let Some(dest) = self.lvl.mobjs[actor].tracer else { return };
        if self.lvl.mobjs[dest].health <= 0 {
            return;
        }
        let d = self.lvl.mobjs[dest].clone();
        let speed = self.info.mobjinfo[self.lvl.mobjs[actor].type_].speed;
        let a = &mut self.lvl.mobjs[actor];
        let exact = point_to_angle2(a.x, a.y, d.x, d.y);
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
        let f = fine(a.angle);
        a.momx = fmul(speed, finecosine(f));
        a.momy = fmul(speed, finesine(f));
        let mut dist = approx_dist(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = d.z.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz {
            a.momz = a.momz.wrapping_sub(FRACUNIT / 8);
        } else {
            a.momz = a.momz.wrapping_add(FRACUNIT / 8);
        }
    }

    pub fn a_skel_whoosh(&mut self, actor: usize) {
        if self.lvl.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.snd(actor, "skeswg");
    }

    pub fn a_skel_fist(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.snd(actor, "skepch");
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    pub fn a_fat_raise(&mut self, actor: usize) {
        self.a_face_target(actor);
        self.snd(actor, "manatk");
    }

    fn turn_missile(&mut self, mo: usize, delta: i64) {
        let m = &mut self.lvl.mobjs[mo];
        m.angle = (m.angle as i64 + delta) as u32;
        let f = fine(m.angle);
        let speed = self.info.mobjinfo[m.type_].speed;
        m.momx = fmul(speed, finecosine(f));
        m.momy = fmul(speed, finesine(f));
    }

    pub fn a_fat_attack(&mut self, actor: usize, which: i32) {
        self.a_face_target(actor);
        let t = self.lvl.mobjs[actor].target;
        let sp = FATSPREAD as i64;
        match which {
            1 => {
                self.lvl.mobjs[actor].angle = self.lvl.mobjs[actor].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, mt::FATSHOT);
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.turn_missile(mo, sp);
            }
            2 => {
                self.lvl.mobjs[actor].angle = self.lvl.mobjs[actor].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, mt::FATSHOT);
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.turn_missile(mo, -sp * 2);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.turn_missile(mo, -sp / 2);
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.turn_missile(mo, sp / 2);
            }
        }
    }

    // ---- arch-vile (§6.6)
    pub fn a_vile_chase(&mut self, actor: usize) {
        let md = self.lvl.mobjs[actor].movedir;
        if md != DI_NODIR && (0..8).contains(&md) {
            let a = &self.lvl.mobjs[actor];
            let speed = self.info.mobjinfo[a.type_].speed;
            let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let (ox, oy) = (self.lvl.bmaporgx, self.lvl.bmaporgy);
            let xl = tryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = tryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = tryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = tryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let mut corpsehit = None;
            'outer: for bx in xl..=xh {
                for by in yl..=yh {
                    let mut found = None;
                    let r = self.block_things_iterator(bx, by, &mut |g, th| {
                        let t = &g.lvl.mobjs[th];
                        if t.flags & mf::CORPSE == 0 {
                            return true;
                        }
                        if t.tics != -1 {
                            return true;
                        }
                        if g.info.mobjinfo[t.type_].raisestate == 0 {
                            return true;
                        }
                        let maxdist = g.info.mobjinfo[t.type_].radius.wrapping_add(g.info.mobjinfo[mt::VILE].radius);
                        if t.x.wrapping_sub(tryx).wrapping_abs() > maxdist || t.y.wrapping_sub(tryy).wrapping_abs() > maxdist {
                            return true;
                        }
                        {
                            let t = &mut g.lvl.mobjs[th];
                            t.momx = 0;
                            t.momy = 0;
                            t.height <<= 2;
                        }
                        let (x, y) = (g.lvl.mobjs[th].x, g.lvl.mobjs[th].y);
                        let check = g.check_position(th, x, y);
                        g.lvl.mobjs[th].height >>= 2;
                        if !check {
                            return true;
                        }
                        found = Some(th);
                        false
                    });
                    if !r {
                        corpsehit = found;
                        break 'outer;
                    }
                }
            }
            if let Some(c) = corpsehit {
                let temp = self.lvl.mobjs[actor].target;
                self.lvl.mobjs[actor].target = Some(c);
                self.a_face_target(actor);
                self.lvl.mobjs[actor].target = temp;
                self.set_mobj_state(actor, S_VILE_HEAL1);
                self.snd(c, "slop");
                let ty = self.lvl.mobjs[c].type_;
                let rs = self.info.mobjinfo[ty].raisestate;
                self.set_mobj_state(c, rs);
                let (fl, hp) = (self.info.mobjinfo[ty].flags, self.info.mobjinfo[ty].spawnhealth);
                let m = &mut self.lvl.mobjs[c];
                m.height <<= 2;
                m.flags = fl;
                m.health = hp;
                m.target = None;
                return;
            }
        }
        self.a_chase(actor);
    }

    pub fn a_vile_start(&mut self, actor: usize) {
        self.snd(actor, "vilatk");
    }

    pub fn a_start_fire(&mut self, actor: usize) {
        self.snd(actor, "flamst");
        self.a_fire(actor);
    }

    pub fn a_fire_crackle(&mut self, actor: usize) {
        self.snd(actor, "flame");
        self.a_fire(actor);
    }

    pub fn a_fire(&mut self, actor: usize) {
        let Some(dest) = self.lvl.mobjs[actor].tracer else { return };
        let Some(vile) = self.lvl.mobjs[actor].target else { return };
        if !self.check_sight(vile, dest) {
            return;
        }
        let d = self.lvl.mobjs[dest].clone();
        let f = fine(d.angle);
        self.unset_thing_position(actor);
        {
            let a = &mut self.lvl.mobjs[actor];
            a.x = d.x.wrapping_add(fmul(24 * FRACUNIT, finecosine(f)));
            a.y = d.y.wrapping_add(fmul(24 * FRACUNIT, finesine(f)));
            a.z = d.z;
        }
        self.set_thing_position(actor);
    }

    pub fn a_vile_target(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let tg = self.lvl.mobjs[t].clone();
        let fog = self.spawn_mobj(tg.x, tg.x, tg.z, mt::FIRE);
        self.lvl.mobjs[actor].tracer = Some(fog);
        self.lvl.mobjs[fog].target = Some(actor);
        self.lvl.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    pub fn a_vile_attack(&mut self, actor: usize) {
        let Some(t) = self.lvl.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.snd(actor, "barexp");
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.mobjinfo[self.lvl.mobjs[t].type_].mass;
        self.lvl.mobjs[t].momz = (1000 * FRACUNIT) / mass;
        let f = fine(self.lvl.mobjs[actor].angle);
        let Some(fire) = self.lvl.mobjs[actor].tracer else { return };
        let (tx, ty) = (self.lvl.mobjs[t].x, self.lvl.mobjs[t].y);
        {
            let fm = &mut self.lvl.mobjs[fire];
            fm.x = tx.wrapping_sub(fmul(24 * FRACUNIT, finecosine(f)));
            fm.y = ty.wrapping_sub(fmul(24 * FRACUNIT, finesine(f)));
        }
        self.radius_attack(fire, Some(actor), 70);
    }

    // ---- lost soul and pain elemental
    pub fn a_skull_attack(&mut self, actor: usize) {
        let Some(dest) = self.lvl.mobjs[actor].target else { return };
        self.lvl.mobjs[actor].flags |= mf::SKULLFLY;
        let s = self.info.mobjinfo[self.lvl.mobjs[actor].type_].attacksound;
        self.s_start_sound(SndOrigin::Mobj(actor), s);
        self.a_face_target(actor);
        let d = self.lvl.mobjs[dest].clone();
        let a = &mut self.lvl.mobjs[actor];
        let f = fine(a.angle);
        a.momx = fmul(SKULLSPEED, finecosine(f));
        a.momy = fmul(SKULLSPEED, finesine(f));
        let mut dist = approx_dist(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = d.z.wrapping_add(d.height >> 1).wrapping_sub(a.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: usize, angle: Angle) {
        let mut count = 0;
        for th in self.lvl.thinkers.iter() {
            if let Thinker::Mobj(m) = *th {
                let mo = &self.lvl.mobjs[m];
                if !mo.removed && mo.type_ == mt::SKULL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let f = fine(angle);
        let a = self.lvl.mobjs[actor].clone();
        let prestep = 4 * FRACUNIT + 3 * (self.info.mobjinfo[a.type_].radius + self.info.mobjinfo[mt::SKULL].radius) / 2;
        let x = a.x.wrapping_add(fmul(prestep, finecosine(f)));
        let y = a.y.wrapping_add(fmul(prestep, finesine(f)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let n = self.spawn_mobj(x, y, z, mt::SKULL);
        let (nx, ny) = (self.lvl.mobjs[n].x, self.lvl.mobjs[n].y);
        if !self.try_move(n, nx, ny) {
            self.damage_mobj(n, Some(actor), Some(actor), 10000);
            return;
        }
        self.lvl.mobjs[n].target = self.lvl.mobjs[actor].target;
        self.a_skull_attack(n);
    }

    pub fn a_pain_attack(&mut self, actor: usize) {
        if self.lvl.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let an = self.lvl.mobjs[actor].angle;
        self.pain_shoot_skull(actor, an);
    }

    pub fn a_pain_die(&mut self, actor: usize) {
        self.a_fall(actor);
        let an = self.lvl.mobjs[actor].angle;
        self.pain_shoot_skull(actor, an.wrapping_add(ANG90));
        self.pain_shoot_skull(actor, an.wrapping_add(ANG180));
        self.pain_shoot_skull(actor, an.wrapping_add(ANG270));
    }

    // ---- pain and death (§7)
    pub fn a_scream(&mut self, actor: usize) {
        let ty = self.lvl.mobjs[actor].type_;
        let ds = self.info.mobjinfo[ty].deathsound;
        if ds == 0 {
            return;
        }
        let name = self.info.sfx[ds as usize].name.clone();
        let sound = match name.as_str() {
            "podth1" | "podth2" | "podth3" => self.info.sfx_num("podth1") as i32 + self.p_random() % 3,
            "bgdth1" | "bgdth2" => self.info.sfx_num("bgdth1") as i32 + self.p_random() % 2,
            _ => ds,
        };
        if ty == mt::SPIDER || ty == mt::CYBORG {
            self.s_start_sound(SndOrigin::None, sound);
        } else {
            self.s_start_sound(SndOrigin::Mobj(actor), sound);
        }
    }
    pub fn a_xscream(&mut self, actor: usize) {
        self.snd(actor, "slop");
    }
    pub fn a_pain(&mut self, actor: usize) {
        let s = self.info.mobjinfo[self.lvl.mobjs[actor].type_].painsound;
        if s != 0 {
            self.s_start_sound(SndOrigin::Mobj(actor), s);
        }
    }
    pub fn a_fall(&mut self, actor: usize) {
        self.lvl.mobjs[actor].flags &= !mf::SOLID;
    }
    pub fn a_explode(&mut self, actor: usize) {
        let t = self.lvl.mobjs[actor].target;
        self.radius_attack(actor, t, 128);
    }
    pub fn a_player_scream(&mut self, actor: usize) {
        let s = if self.is_doom2() && self.lvl.mobjs[actor].health < -50 { "pdiehi" } else { "pldeth" };
        self.snd(actor, s);
    }

    /// §7.1
    pub fn a_boss_death(&mut self, mo: usize) {
        let ty = self.lvl.mobjs[mo].type_;
        let (ep, map) = (self.gameepisode, self.gamemap);
        if self.is_doom2() {
            if map != 7 {
                return;
            }
            if ty != mt::FATSO && ty != mt::BABY {
                return;
            }
        } else if self.version >= Version::Ultimate {
            match ep {
                1 => {
                    if map != 8 || ty != mt::BRUISER {
                        return;
                    }
                }
                2 => {
                    if map != 8 || ty != mt::CYBORG {
                        return;
                    }
                }
                3 => {
                    if map != 8 || ty != mt::SPIDER {
                        return;
                    }
                }
                4 => match map {
                    6 => {
                        if ty != mt::CYBORG {
                            return;
                        }
                    }
                    8 => {
                        if ty != mt::SPIDER {
                            return;
                        }
                    }
                    _ => return,
                },
                _ => {
                    if map != 8 {
                        return;
                    }
                }
            }
        } else {
            if map != 8 {
                return;
            }
            if ty == mt::BRUISER && ep != 1 {
                return;
            }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        for th in self.lvl.thinkers.clone() {
            if let Thinker::Mobj(m2) = th {
                let o = &self.lvl.mobjs[m2];
                if !o.removed && m2 != mo && o.type_ == ty && o.health > 0 {
                    return;
                }
            }
        }
        if self.is_doom2() {
            if map == 7 {
                if ty == mt::FATSO {
                    self.ev_do_floor_tag(666, 1);
                    return;
                }
                if ty == mt::BABY {
                    self.ev_do_floor_tag(667, 5);
                    return;
                }
            }
        } else {
            match ep {
                1 => {
                    self.ev_do_floor_tag(666, 1);
                    return;
                }
                4 => {
                    if map == 6 {
                        self.ev_do_door_tag(666, 6);
                        return;
                    }
                    if map == 8 {
                        self.ev_do_floor_tag(666, 1);
                        return;
                    }
                }
                _ => {}
            }
        }
        self.exit_level_by_rule(false);
    }

    pub fn a_keen_die(&mut self, mo: usize) {
        self.a_fall(mo);
        let ty = self.lvl.mobjs[mo].type_;
        for th in self.lvl.thinkers.clone() {
            if let Thinker::Mobj(m2) = th {
                let o = &self.lvl.mobjs[m2];
                if !o.removed && m2 != mo && o.type_ == ty && o.health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door_tag(666, 3);
    }

    pub fn a_hoof(&mut self, mo: usize) {
        self.snd(mo, "hoof");
        self.a_chase(mo);
    }
    pub fn a_metal(&mut self, mo: usize) {
        self.snd(mo, "metal");
        self.a_chase(mo);
    }
    pub fn a_baby_metal(&mut self, mo: usize) {
        self.snd(mo, "bspwlk");
        self.a_chase(mo);
    }

    // ---- Icon of Sin (§8)
    pub fn a_brain_awake(&mut self, _mo: usize) {
        self.lvl.brain_targets.clear();
        self.lvl.brain_targeton = 0;
        for th in self.lvl.thinkers.clone() {
            if let Thinker::Mobj(m) = th {
                let o = &self.lvl.mobjs[m];
                if !o.removed && o.type_ == mt::BOSSTARGET {
                    self.lvl.brain_targets.push(m);
                }
            }
        }
        self.snd_global("bossit");
    }
    pub fn a_brain_pain(&mut self, _mo: usize) {
        self.snd_global("bospn");
    }
    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.p_random() * 2 * FRACUNIT);
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        self.lvl.mobjs[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let t = &mut self.lvl.mobjs[th];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
    }
    pub fn a_brain_scream(&mut self, mo: usize) {
        let (mx, my) = (self.lvl.mobjs[mo].x, self.lvl.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.snd_global("bosdth");
    }
    pub fn a_brain_explode(&mut self, mo: usize) {
        let (mx, my) = (self.lvl.mobjs[mo].x, self.lvl.mobjs[mo].y);
        let x = mx.wrapping_add(self.rng.sub().wrapping_mul(2048));
        self.brain_explosion(x, my);
    }
    pub fn a_brain_die(&mut self, _mo: usize) {
        // The Icon's death completes the level directly (Horde §1).
        self.g_exit_level();
    }
    pub fn a_brain_spit(&mut self, mo: usize) {
        self.brain_flip = !self.brain_flip;
        if self.gameskill <= 1 && !self.brain_flip {
            return;
        }
        if self.lvl.brain_targets.is_empty() {
            return;
        }
        let targ = self.lvl.brain_targets[self.lvl.brain_targeton];
        self.lvl.brain_targeton = (self.lvl.brain_targeton + 1) % self.lvl.brain_targets.len();
        let n = self.spawn_missile(mo, Some(targ), mt::SPAWNSHOT);
        self.lvl.mobjs[n].target = Some(targ);
        let (ty, my) = (self.lvl.mobjs[targ].y, self.lvl.mobjs[mo].y);
        let momy = self.lvl.mobjs[n].momy;
        let st_tics = self.info.states[self.lvl.mobjs[n].state as usize].tics;
        if momy != 0 && st_tics != 0 {
            self.lvl.mobjs[n].reactiontime = (ty.wrapping_sub(my) / momy) / st_tics;
        }
        self.snd_global("bospit");
    }
    pub fn a_spawn_sound(&mut self, mo: usize) {
        self.snd(mo, "boscub");
        self.a_spawn_fly(mo);
    }
    pub fn a_spawn_fly(&mut self, mo: usize) {
        self.lvl.mobjs[mo].reactiontime -= 1;
        if self.lvl.mobjs[mo].reactiontime != 0 {
            return;
        }
        let (tx, ty, tz) = match self.lvl.mobjs[mo].target {
            Some(t) => {
                let m = &self.lvl.mobjs[t];
                (m.x, m.y, m.z)
            }
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty, tz, mt::SPAWNFIRE);
        self.snd(fog, "telept");
        let r = self.p_random();
        let ty_ = if r < 50 {
            mt::TROOP
        } else if r < 90 {
            mt::SERGEANT
        } else if r < 120 {
            mt::SHADOWS
        } else if r < 130 {
            mt::PAIN
        } else if r < 160 {
            mt::HEAD
        } else if r < 162 {
            mt::VILE
        } else if r < 172 {
            mt::UNDEAD
        } else if r < 192 {
            mt::BABY
        } else if r < 222 {
            mt::FATSO
        } else if r < 246 {
            mt::KNIGHT
        } else {
            mt::BRUISER
        };
        let n = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(n, true) {
            let s = self.info.mobjinfo[ty_].seestate;
            self.set_mobj_state(n, s);
        }
        let (nx, ny) = (self.lvl.mobjs[n].x, self.lvl.mobjs[n].y);
        self.teleport_move(n, nx, ny);
        self.remove_mobj(mo);
    }

    /// Chapter 07 §3.7
    pub fn a_bfg_spray(&mut self, mo: usize) {
        let src = self.lvl.mobjs[mo].target;
        let ang = self.lvl.mobjs[mo].angle;
        for i in 0..40u32 {
            let an = ang.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack_opt(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.tm.linetarget else { continue };
            let t = self.lvl.mobjs[lt].clone();
            self.spawn_mobj(t.x, t.y, t.z.wrapping_add(t.height >> 2), mt::EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, src, src, damage);
        }
    }
}
