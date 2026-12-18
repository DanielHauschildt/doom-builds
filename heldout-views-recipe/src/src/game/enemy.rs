//! Monsters (chapter 06).
use super::level::{MAPBLOCKSHIFT, MAXRADIUS};
use super::map::MISSILERANGE;
use super::mobj::*;
use super::*;
use crate::data::*;
use crate::sound::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const FATSPREAD: Angle = ANG90 / 8;
const S_VILE_HEAL1: i32 = 266;
const S_BRAINEXPLODE1: i32 = 799;

impl Game {
    pub fn mobj_action(&mut self, a: Action, mo: MobjId) {
        use Action::*;
        match a {
            LookForATarget => self.a_look(mo),
            Chase => self.a_chase(mo),
            ChaseWithHoofStep => {
                self.start_sound_mobj(mo, SFX_HOOF);
                self.a_chase(mo)
            }
            ChaseWithMetalStep => {
                self.start_sound_mobj(mo, SFX_METAL);
                self.a_chase(mo)
            }
            ChaseWithArachnotronStep => {
                self.start_sound_mobj(mo, SFX_BSPWLK);
                self.a_chase(mo)
            }
            FaceTarget => self.a_face_target(mo),
            ZombiemanShot => self.a_pos_attack(mo),
            ShotgunGuyShot => self.a_spos_attack(mo),
            ChaingunnerShot => self.a_cpos_attack(mo),
            ChaingunnerKeepsFiring => self.a_refire(mo, 40),
            MastermindKeepsFiring => self.a_refire(mo, 10),
            ImpAttack => self.a_troop_attack(mo),
            DemonBite => self.a_sarg_attack(mo),
            CacodemonAttack => self.a_head_attack(mo),
            BaronAttack => self.a_bruis_attack(mo),
            CyberdemonRocket => {
                if self.mobjs[mo as usize].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let t = self.mobjs[mo as usize].target;
                self.spawn_missile(mo, t, MT_ROCKET);
            }
            ArachnotronShot => {
                if self.mobjs[mo as usize].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let t = self.mobjs[mo as usize].target;
                self.spawn_missile(mo, t, MT_ARACHPLAZ);
            }
            RevenantSwing => {
                if self.mobjs[mo as usize].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                self.start_sound_mobj(mo, SFX_SKESWG);
            }
            RevenantPunch => self.a_skel_fist(mo),
            RevenantLaunch => self.a_skel_missile(mo),
            Homing => self.a_tracer(mo),
            MancubusReady => {
                self.a_face_target(mo);
                self.start_sound_mobj(mo, SFX_MANATK);
            }
            MancubusVolley1 => self.a_fat_attack(mo, 1),
            MancubusVolley2 => self.a_fat_attack(mo, 2),
            MancubusVolley3 => self.a_fat_attack(mo, 3),
            ArchVileChase => self.a_vile_chase(mo),
            ArchVileStart => self.start_sound_mobj(mo, SFX_VILATK),
            ArchVileMark => self.a_vile_target(mo),
            ArchVileBlast => self.a_vile_attack(mo),
            FireFollows => self.a_fire(mo),
            FireFollowsWithCrackle => {
                self.start_sound_mobj(mo, SFX_FLAME);
                self.a_fire(mo)
            }
            FireStarts => {
                self.start_sound_mobj(mo, SFX_FLAMST);
                self.a_fire(mo)
            }
            LostSoulCharge => self.a_skull_attack(mo),
            PainElementalAttack => {
                if self.mobjs[mo as usize].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let a = self.mobjs[mo as usize].angle;
                self.a_pain_shoot_skull(mo, a);
            }
            PainElementalDeath => {
                self.mobjs[mo as usize].flags &= !MF_SOLID;
                let a = self.mobjs[mo as usize].angle;
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG270));
            }
            PainSound => {
                let s = self.d.mobjinfo[self.mobjs[mo as usize].type_].painsound;
                if s != 0 {
                    self.start_sound_mobj(mo, s);
                }
            }
            BecomePassable => self.mobjs[mo as usize].flags &= !MF_SOLID,
            DeathCry => self.a_scream(mo),
            GibSound => self.start_sound_mobj(mo, SFX_SLOP),
            PlayerDeathCry => {
                let s = if self.mode == Mode::Commercial && self.mobjs[mo as usize].health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.start_sound_mobj(mo, s);
            }
            Explode => {
                let t = self.mobjs[mo as usize].target;
                self.radius_attack(mo, t, 128);
            }
            LastBoss => self.a_boss_death(mo),
            LastKeen => self.a_keen_die(mo),
            IconWakes => self.a_brain_awake(mo),
            IconPain => self.start_sound_none(SFX_BOSPN),
            IconDeathExplosions => self.a_brain_scream(mo),
            IconExplosionAgain => self.a_brain_explode(mo),
            IconEndsLevel => self.exit_level(),
            SpitCube => self.a_brain_spit(mo),
            CubeFlies => self.a_spawn_fly(mo),
            CubeFliesWithSound => {
                self.start_sound_mobj(mo, SFX_BOSCUB);
                self.a_spawn_fly(mo)
            }
            BFGRays => self.a_bfg_spray(mo),
            _ => {}
        }
    }

    // --------------------------------------------------------- noise
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32, target: MobjId) {
        let s = &self.sectors[sec];
        if s.validcount == self.m.validcount && s.soundtraversed <= soundblocks + 1 {
            return;
        }
        let s = &mut self.sectors[sec];
        s.validcount = self.m.validcount;
        s.soundtraversed = soundblocks + 1;
        s.soundtarget = Some(target);
        let (start, count) = (s.line_start, s.linecount);
        for i in 0..count {
            let li = self.linebuffer[start + i];
            let check = &self.lines[li];
            if check.flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.line_opening(li);
            if self.m.openrange <= 0 {
                continue;
            }
            let check = &self.lines[li];
            let s0 = self.sides[check.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.sides[check.sidenum[1] as usize].sector } else { s0 };
            if check.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, soundblocks, target);
            }
        }
    }

    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.m.validcount = self.m.validcount.wrapping_add(1);
        let sec = self.subsectors[self.mobjs[emitter as usize].subsector].sector;
        self.recursive_sound(sec, 0, target);
    }

    // --------------------------------------------------------- checks
    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let a = &self.mobjs[actor as usize];
        let t = match a.target {
            Some(t) => t,
            None => return false,
        };
        let pl = &self.mobjs[t as usize];
        let dist = aprox_distance(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        let reach = if self.version < Version::V15 {
            64 * FRACUNIT
        } else {
            (64 - 20) * FRACUNIT + self.d.mobjinfo[pl.type_].radius
        };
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
        if a.flags & MF_JUSTHURT != 0 {
            a.flags &= !MF_JUSTHURT;
            return true;
        }
        if a.reactiontime != 0 {
            return false;
        }
        let tm = &self.mobjs[t as usize];
        let a = &self.mobjs[actor as usize];
        let mut dist = aprox_distance(a.x.wrapping_sub(tm.x), a.y.wrapping_sub(tm.y)).wrapping_sub(64 * FRACUNIT);
        if self.d.mobjinfo[a.type_].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == MT_UNDEAD {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == MT_CYBORG || ty == MT_SPIDER || ty == MT_SKULL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if ty == MT_CYBORG && dist > 160 {
            dist = 160;
        }
        if self.p_random() < dist {
            return false;
        }
        true
    }

    fn p_move(&mut self, actor: MobjId) -> bool {
        let a = &self.mobjs[actor as usize];
        if a.movedir == DI_NODIR {
            return false;
        }
        if a.movedir as u32 >= 8 {
            fatal("Weird actor->movedir!");
        }
        let speed = self.d.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[a.movedir as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[a.movedir as usize]));
        if !self.try_move(actor, tryx, tryy) {
            let a = &self.mobjs[actor as usize];
            if a.flags & MF_FLOATS != 0 && self.m.floatok {
                let tf = self.m.tmfloorz;
                let a = &mut self.mobjs[actor as usize];
                if a.z < tf {
                    a.z = a.z.wrapping_add(FLOATSPEED);
                } else {
                    a.z = a.z.wrapping_sub(FLOATSPEED);
                }
                a.flags |= MF_ADJUSTINGHEIGHT;
                return true;
            }
            if self.m.numspechit == 0 {
                return false;
            }
            self.mobjs[actor as usize].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.m.numspechit;
                self.m.numspechit = n - 1;
                if n == 0 {
                    break;
                }
                let idx = self.m.numspechit;
                if idx < 0 || idx as usize >= self.m.spechit.len() {
                    break;
                }
                let ld = self.m.spechit[idx as usize];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mobjs[actor as usize].flags &= !MF_ADJUSTINGHEIGHT;
        }
        let a = &mut self.mobjs[actor as usize];
        if a.flags & MF_FLOATS == 0 {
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

    pub fn new_chase_dir(&mut self, actor: MobjId) {
        let a = &self.mobjs[actor as usize];
        let t = match a.target {
            Some(t) => t,
            None => fatal("P_NewChaseDir: called with no target"),
        };
        let olddir = a.movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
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
            let dir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mobjs[actor as usize].movedir = dir;
            if dir != turnaround && self.try_walk(actor) {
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
                        if self.check_sight(actor, pmo) {
                            let mut ok = true;
                            if !allaround {
                                let a = &self.mobjs[actor as usize];
                                let pm = &self.mobjs[pmo as usize];
                                let an = point_to_angle2(a.x, a.y, pm.x, pm.y).wrapping_sub(a.angle);
                                if an > ANG90 && an < ANG270 {
                                    let dist = aprox_distance(pm.x.wrapping_sub(a.x), pm.y.wrapping_sub(a.y));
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
            let a = &mut self.mobjs[actor as usize];
            a.lastlook = (a.lastlook + 1) & 3;
        }
    }

    // --------------------------------------------------------- actions
    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor as usize].threshold = 0;
        let sec = self.subsectors[self.mobjs[actor as usize].subsector].sector;
        let targ = self.sectors[sec].soundtarget;
        let mut seen = false;
        if let Some(t) = targ {
            if self.mobjs[t as usize].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor as usize].target = Some(t);
                if self.mobjs[actor as usize].flags & MF_AMBUSH != 0 {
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
        let ty = self.mobjs[actor as usize].type_;
        let ss = self.d.mobjinfo[ty].seesound;
        if ss != 0 {
            let sound = match ss {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + self.p_random() % 3,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.p_random() % 2,
                _ => ss,
            };
            if ty == MT_SPIDER || ty == MT_CYBORG {
                self.start_sound_none(sound);
            } else {
                self.start_sound_mobj(actor, sound);
            }
        }
        let st = self.d.mobjinfo[ty].seestate;
        self.set_mobj_state(actor, st);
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
            if dead && self.version != Version::V12 {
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
        let t = self.mobjs[actor as usize].target;
        let ty = self.mobjs[actor as usize].type_;
        let info = self.d.mobjinfo[ty];
        if t.is_none() || self.mobjs[t.unwrap() as usize].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        let t = t.unwrap();
        if self.mobjs[actor as usize].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor as usize].flags &= !MF_JUSTATTACKED;
            if self.skill != 4 && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound_mobj(actor, info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut nomissile = false;
        if info.missilestate != 0 {
            if self.skill < 4 && !self.fastparm && self.mobjs[actor as usize].movecount != 0 {
                nomissile = true;
            } else if !self.check_missile_range(actor) {
                nomissile = true;
            }
            if !nomissile {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor as usize].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor as usize].threshold == 0 && !self.check_sight(actor, t) {
            if self.look_for_players(actor, true) {
                return;
            }
        }
        let mc = {
            let a = &mut self.mobjs[actor as usize];
            a.movecount -= 1;
            a.movecount
        };
        if mc < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound_mobj(actor, info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        let (tx, ty, tflags) = {
            let tm = &self.mobjs[t as usize];
            (tm.x, tm.y, tm.flags)
        };
        let a = &mut self.mobjs[actor as usize];
        a.flags &= !MF_AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tflags & MF_SHADOWED != 0 {
            let r1 = self.p_random();
            let r2 = self.p_random();
            let a = &mut self.mobjs[actor as usize];
            a.angle = a.angle.wrapping_add(((r1 - r2) << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound_mobj(actor, SFX_PISTOL);
        let a = self.p_random();
        let b = self.p_random();
        angle = angle.wrapping_add(((a - b) << 20) as u32);
        let damage = (self.p_random() % 5 + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.start_sound_mobj(actor, SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..3 {
            let a = self.p_random();
            let b = self.p_random();
            let angle = bangle.wrapping_add(((a - b) << 20) as u32);
            let damage = (self.p_random() % 5 + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.start_sound_mobj(actor, SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        let a = self.p_random();
        let b = self.p_random();
        let angle = bangle.wrapping_add(((a - b) << 20) as u32);
        let damage = (self.p_random() % 5 + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let t = self.mobjs[actor as usize].target;
        let lost = match t {
            None => true,
            Some(t) => self.mobjs[t as usize].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let st = self.d.mobjinfo[self.mobjs[actor as usize].type_].seestate;
            self.set_mobj_state(actor, st);
        }
    }

    fn a_troop_attack(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound_mobj(actor, SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_TROOPSHOT);
    }

    fn a_sarg_attack(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if self.version < Version::V15 {
            let damage = (self.p_random() % 10 + 1) * 4;
            if self.version == Version::V12 {
                let an = self.mobjs[actor as usize].angle;
                self.line_attack(actor, an, MELEERANGE, 0, damage);
            } else {
                self.damage_mobj(t, Some(actor), Some(actor), damage);
            }
            return;
        }
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 10 + 1) * 4;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_head_attack(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_HEADSHOT);
    }

    fn a_bruis_attack(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        if self.check_melee_range(actor) {
            self.start_sound_mobj(actor, SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_BRUISERSHOT);
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        self.mobjs[actor as usize].z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, Some(t), MT_TRACER);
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
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, MT_SMOKE);
        let r = self.p_random() & 3;
        {
            let m = &mut self.mobjs[th as usize];
            m.momz = FRACUNIT;
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        let dest = match self.mobjs[actor as usize].tracer {
            Some(d) => d,
            None => return,
        };
        if self.mobjs[dest as usize].health <= 0 {
            return;
        }
        let (dx, dy, dz) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z)
        };
        let speed = self.d.mobjinfo[self.mobjs[actor as usize].type_].speed;
        let a = &mut self.mobjs[actor as usize];
        let exact = point_to_angle2(a.x, a.y, dx, dy);
        const TRACEANGLE: u32 = 0xc000000;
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

    fn a_skel_fist(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 10 + 1) * 6;
            self.start_sound_mobj(actor, SFX_SKEPCH);
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_fat_attack(&mut self, actor: MobjId, which: i32) {
        self.a_face_target(actor);
        let target = self.mobjs[actor as usize].target;
        let speed = self.d.mobjinfo[MT_FATSHOT].speed;
        let turn = |g: &mut Game, mo: MobjId, d: Angle, add: bool| {
            let m = &mut g.mobjs[mo as usize];
            m.angle = if add { m.angle.wrapping_add(d) } else { m.angle.wrapping_sub(d) };
            m.momx = fixed_mul(speed, cos_a(m.angle));
            m.momy = fixed_mul(speed, sin_a(m.angle));
        };
        match which {
            1 => {
                let a = &mut self.mobjs[actor as usize];
                a.angle = a.angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, target, MT_FATSHOT);
                let mo = self.spawn_missile(actor, target, MT_FATSHOT);
                turn(self, mo, FATSPREAD, true);
            }
            2 => {
                let a = &mut self.mobjs[actor as usize];
                a.angle = a.angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, target, MT_FATSHOT);
                let mo = self.spawn_missile(actor, target, MT_FATSHOT);
                turn(self, mo, FATSPREAD * 2, false);
            }
            _ => {
                let mo = self.spawn_missile(actor, target, MT_FATSHOT);
                turn(self, mo, FATSPREAD / 2, false);
                let mo = self.spawn_missile(actor, target, MT_FATSHOT);
                turn(self, mo, FATSPREAD / 2, true);
            }
        }
    }

    fn pit_vile_check(g: &mut Game, th: MobjId) -> bool {
        let t = &g.mobjs[th as usize];
        if t.flags & MF_CORPSE == 0 {
            return true;
        }
        if t.tics != -1 {
            return true;
        }
        let info = g.d.mobjinfo[t.type_];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius.wrapping_add(g.d.mobjinfo[MT_VILE].radius);
        if t.x.wrapping_sub(g.m.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(g.m.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        g.m.corpsehit = th;
        let (x, y) = {
            let m = &mut g.mobjs[th as usize];
            m.momx = 0;
            m.momy = 0;
            m.height = m.height.wrapping_shl(2);
            (m.x, m.y)
        };
        let check = g.check_position(th, x, y);
        let m = &mut g.mobjs[th as usize];
        m.height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let a = &self.mobjs[actor as usize];
        if a.movedir != DI_NODIR {
            let speed = self.d.mobjinfo[a.type_].speed;
            self.m.viletryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[a.movedir as usize]));
            self.m.viletryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[a.movedir as usize]));
            let xl = self.m.viletryx.wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.m.viletryx.wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.m.viletryy.wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.m.viletryy.wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, Game::pit_vile_check) {
                        let ch = self.m.corpsehit;
                        let temp = self.mobjs[actor as usize].target;
                        self.mobjs[actor as usize].target = Some(ch);
                        self.a_face_target(actor);
                        self.mobjs[actor as usize].target = temp;
                        self.set_mobj_state(actor, S_VILE_HEAL1);
                        self.start_sound_mobj(ch, SFX_SLOP);
                        let info = self.d.mobjinfo[self.mobjs[ch as usize].type_];
                        self.set_mobj_state(ch, info.raisestate);
                        let c = &mut self.mobjs[ch as usize];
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
        let (dx, dy, dz, da) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.angle)
        };
        self.unset_thing_position(actor);
        {
            let a = &mut self.mobjs[actor as usize];
            a.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, cos_a(da)));
            a.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, sin_a(da)));
            a.z = dz;
        }
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mobjs[actor as usize].tracer = Some(fog);
        self.mobjs[fog as usize].target = Some(actor);
        self.mobjs[fog as usize].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound_mobj(actor, SFX_BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.d.mobjinfo[self.mobjs[t as usize].type_].mass;
        self.mobjs[t as usize].momz = if mass != 0 { 1000 * FRACUNIT / mass } else { 0 };
        let an = self.mobjs[actor as usize].angle;
        let fire = match self.mobjs[actor as usize].tracer {
            Some(f) => f,
            None => return,
        };
        let (tx, ty) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
        {
            let f = &mut self.mobjs[fire as usize];
            f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, cos_a(an)));
            f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, sin_a(an)));
        }
        self.radius_attack(fire, Some(actor), 70);
    }

    pub fn a_skull_attack(&mut self, actor: MobjId) {
        let dest = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.mobjs[actor as usize].flags |= MF_CHARGING;
        let s = self.d.mobjinfo[self.mobjs[actor as usize].type_].attacksound;
        self.start_sound_mobj(actor, s);
        self.a_face_target(actor);
        const SKULLSPEED: Fixed = 20 * FRACUNIT;
        let (dx, dy, dz, dh) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.height)
        };
        let a = &mut self.mobjs[actor as usize];
        a.momx = fixed_mul(SKULLSPEED, cos_a(a.angle));
        a.momy = fixed_mul(SKULLSPEED, sin_a(a.angle));
        let mut dist = aprox_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in &self.thinkers {
            if t.kind == ThinkerKind::Mobj {
                let m = &self.mobjs[t.idx as usize];
                if !m.removed && m.type_ == MT_SKULL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let a = &self.mobjs[actor as usize];
        let prestep = 4 * FRACUNIT + 3 * (self.d.mobjinfo[a.type_].radius + self.d.mobjinfo[MT_SKULL].radius) / 2;
        let x = a.x.wrapping_add(fixed_mul(prestep, cos_a(angle)));
        let y = a.y.wrapping_add(fixed_mul(prestep, sin_a(angle)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, MT_SKULL);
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
        let ds = self.d.mobjinfo[ty].deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + self.p_random() % 3,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.p_random() % 2,
            _ => ds,
        };
        if ty == MT_SPIDER || ty == MT_CYBORG {
            self.start_sound_none(sound);
        } else {
            self.start_sound_mobj(actor, sound);
        }
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let ty = self.mobjs[mo as usize].type_;
        if self.mode == Mode::Commercial {
            if self.map != 7 {
                return;
            }
            if ty != MT_FATSO && ty != MT_BABY {
                return;
            }
        } else if self.version >= Version::Ultimate {
            match self.episode {
                1 => {
                    if self.map != 8 || ty != MT_BRUISER {
                        return;
                    }
                }
                2 => {
                    if self.map != 8 || ty != MT_CYBORG {
                        return;
                    }
                }
                3 => {
                    if self.map != 8 || ty != MT_SPIDER {
                        return;
                    }
                }
                4 => match self.map {
                    6 => {
                        if ty != MT_CYBORG {
                            return;
                        }
                    }
                    8 => {
                        if ty != MT_SPIDER {
                            return;
                        }
                    }
                    _ => return,
                },
                _ => {
                    if self.map != 8 {
                        return;
                    }
                }
            }
        } else {
            if self.map != 8 {
                return;
            }
            if ty == MT_BRUISER && self.episode != 1 {
                return;
            }
        }
        let mut alive = false;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].health > 0 {
                alive = true;
                break;
            }
        }
        if !alive {
            return;
        }
        for t in &self.thinkers {
            if t.kind == ThinkerKind::Mobj && t.idx != mo {
                let m = &self.mobjs[t.idx as usize];
                if !m.removed && m.type_ == ty && m.health > 0 {
                    return;
                }
            }
        }
        if self.mode == Mode::Commercial {
            if self.map == 7 {
                if ty == MT_FATSO {
                    self.ev_do_floor(None, 666, 1);
                    return;
                }
                if ty == MT_BABY {
                    self.ev_do_floor(None, 667, 5);
                    return;
                }
            }
        } else {
            match self.episode {
                1 => {
                    self.ev_do_floor(None, 666, 1);
                    return;
                }
                4 => match self.map {
                    6 => {
                        self.ev_do_door_tag(666, 6);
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
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, mo: MobjId) {
        self.mobjs[mo as usize].flags &= !MF_SOLID;
        let ty = self.mobjs[mo as usize].type_;
        for t in &self.thinkers {
            if t.kind == ThinkerKind::Mobj && t.idx != mo {
                let m = &self.mobjs[t.idx as usize];
                if !m.removed && m.type_ == ty && m.health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door_tag(666, 3);
    }

    fn a_brain_awake(&mut self, _mo: MobjId) {
        self.braintargets.clear();
        self.braintargeton = 0;
        let ts: Vec<MobjId> = self
            .thinkers
            .iter()
            .filter(|t| t.kind == ThinkerKind::Mobj)
            .map(|t| t.idx)
            .filter(|&i| !self.mobjs[i as usize].removed && self.mobjs[i as usize].type_ == MT_BOSSTARGET)
            .collect();
        self.braintargets = ts;
        self.start_sound_none(SFX_BOSSIT);
    }

    fn brain_rocket(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.p_random().wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        let r = self.p_random();
        self.mobjs[th as usize].momz = r * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    fn a_brain_scream(&mut self, mo: MobjId) {
        let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_rocket(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound_none(SFX_BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: MobjId) {
        let a = self.p_random();
        let b = self.p_random();
        let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        let x = mx.wrapping_add((a - b) * 2048);
        self.brain_rocket(x, my);
    }

    fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain_easy = !self.brain_easy;
        if self.skill <= 1 && !self.brain_easy {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), MT_SPAWNSHOT);
        self.mobjs[newmobj as usize].target = Some(targ);
        let ty = self.mobjs[targ as usize].y;
        let my = self.mobjs[mo as usize].y;
        let n = &self.mobjs[newmobj as usize];
        let st_tics = self.d.states[n.state as usize].tics;
        let rt = if n.momy != 0 && st_tics != 0 { (ty.wrapping_sub(my) / n.momy) / st_tics } else { 0 };
        self.mobjs[newmobj as usize].reactiontime = rt;
        self.start_sound_none(SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: MobjId) {
        {
            let m = &mut self.mobjs[mo as usize];
            m.reactiontime -= 1;
            if m.reactiontime != 0 {
                return;
            }
        }
        let (tx, ty, tz) = match self.mobjs[mo as usize].target {
            Some(t) => {
                let t = &self.mobjs[t as usize];
                (t.x, t.y, t.z)
            }
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.start_sound_mobj(fog, SFX_TELEPT);
        let r = self.p_random();
        let type_ = if r < 50 {
            MT_TROOP
        } else if r < 90 {
            MT_SERGEANT
        } else if r < 120 {
            MT_SHADOWS
        } else if r < 130 {
            MT_PAIN
        } else if r < 160 {
            MT_HEAD
        } else if r < 162 {
            MT_VILE
        } else if r < 172 {
            MT_UNDEAD
        } else if r < 192 {
            MT_BABY
        } else if r < 222 {
            MT_FATSO
        } else if r < 246 {
            MT_KNIGHT
        } else {
            MT_BRUISER
        };
        let newmobj = self.spawn_mobj(tx, ty, tz, type_);
        if self.look_for_players(newmobj, true) {
            let ss = self.d.mobjinfo[type_].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    /// A_BFGSpray
    fn a_bfg_spray(&mut self, mo: MobjId) {
        let target = self.mobjs[mo as usize].target;
        let angle0 = self.mobjs[mo as usize].angle;
        for i in 0..40u32 {
            let an = angle0.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(target, an, 16 * 64 * FRACUNIT);
            let lt = match self.m.linetarget {
                Some(l) => l,
                None => continue,
            };
            let (x, y, z) = {
                let l = &self.mobjs[lt as usize];
                (l.x, l.y, l.z.wrapping_add(l.height >> 2))
            };
            self.spawn_mobj(x, y, z, MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, target, target, damage);
        }
    }
}
