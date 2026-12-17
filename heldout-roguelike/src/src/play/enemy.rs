//! Monster behavior and object actions (chapter 06).
use super::map::sfx;
use super::world::*;
use crate::data::Action;
use crate::fixed::*;
use crate::info::*;
use crate::level::*;

const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

impl World {
    pub fn call_mobj_action(&mut self, a: MobjId, act: Action) {
        use Action::*;
        match act {
            LookForATarget => self.a_look(a),
            Chase => self.a_chase(a),
            ChaseWithHoofStep => {
                self.start_sound(SoundOrigin::Mobj(a), sfx::HOOF);
                self.a_chase(a)
            }
            ChaseWithMetalStep => {
                self.start_sound(SoundOrigin::Mobj(a), sfx::METAL);
                self.a_chase(a)
            }
            ChaseWithArachnotronStep => {
                self.start_sound(SoundOrigin::Mobj(a), sfx::BSPWLK);
                self.a_chase(a)
            }
            FaceTarget => self.a_face_target(a),
            ZombiemanShot => self.a_pos_attack(a),
            ShotgunGuyShot => self.a_spos_attack(a),
            ChaingunnerShot => self.a_cpos_attack(a),
            ChaingunnerKeepsFiring => self.a_refire_monster(a, 40),
            MastermindKeepsFiring => self.a_refire_monster(a, 10),
            ImpAttack => self.a_troop_attack(a),
            DemonBite => self.a_sarg_attack(a),
            CacodemonAttack => self.a_head_attack(a),
            BaronAttack => self.a_bruis_attack(a),
            CyberdemonRocket => self.a_cyber_attack(a),
            ArachnotronShot => self.a_bspi_attack(a),
            RevenantSwing => self.a_skel_whoosh(a),
            RevenantPunch => self.a_skel_fist(a),
            RevenantLaunch => self.a_skel_missile(a),
            Homing => self.a_tracer(a),
            MancubusReady => self.a_fat_raise(a),
            MancubusVolley1 => self.a_fat_attack(a, 1),
            MancubusVolley2 => self.a_fat_attack(a, 2),
            MancubusVolley3 => self.a_fat_attack(a, 3),
            ArchVileChase => self.a_vile_chase(a),
            ArchVileStart => self.start_sound(SoundOrigin::Mobj(a), sfx::VILATK),
            ArchVileMark => self.a_vile_target(a),
            ArchVileBlast => self.a_vile_attack(a),
            FireFollows => self.a_fire(a),
            FireFollowsWithCrackle => {
                self.start_sound(SoundOrigin::Mobj(a), sfx::FLAME);
                self.a_fire(a)
            }
            FireStarts => {
                self.start_sound(SoundOrigin::Mobj(a), sfx::FLAMST);
                self.a_fire(a)
            }
            LostSoulCharge => self.a_skull_attack(a),
            PainElementalAttack => self.a_pain_attack(a),
            PainElementalDeath => self.a_pain_die(a),
            PainSound => {
                let s = self.info.mobjinfo[self.mo(a).ty].painsound;
                if s != 0 {
                    self.start_sound(SoundOrigin::Mobj(a), s);
                }
            }
            BecomePassable => self.mom(a).flags &= !MF_SOLID,
            DeathCry => self.a_scream(a),
            GibSound => self.start_sound(SoundOrigin::Mobj(a), sfx::SLOP),
            PlayerDeathCry => {
                let s = if self.commercial && self.mo(a).health < -50 { sfx::PDIEHI } else { sfx::PLDETH };
                self.start_sound(SoundOrigin::Mobj(a), s);
            }
            Explode => {
                let t = self.mo(a).target;
                self.radius_attack(a, t, 128);
            }
            LastBoss => self.a_boss_death(a),
            LastKeen => self.a_keen_die(a),
            IconWakes => self.a_brain_awake(a),
            IconPain => self.start_sound(SoundOrigin::None, sfx::BOSPN),
            IconDeathExplosions => self.a_brain_scream(a),
            IconEndsLevel => self.exit_level(),
            IconExplosionAgain => self.a_brain_explode(a),
            SpitCube => self.a_brain_spit(a),
            CubeFlies => self.a_spawn_fly(a),
            CubeFliesWithSound => {
                self.start_sound(SoundOrigin::Mobj(a), sfx::BOSCUB);
                self.a_spawn_fly(a)
            }
            BfgRays => self.a_bfg_spray(a),
            None => {}
            _ => {} // weapon actions on objects do nothing
        }
    }

    fn check_meleerange(&mut self, a: MobjId) -> bool {
        let Some(t) = self.mo(a).target else { return false };
        let pl = self.mo(t).clone();
        let actor = self.mo(a);
        let dist = approx_distance(pl.x.wrapping_sub(actor.x), pl.y.wrapping_sub(actor.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.info.mobjinfo[pl.ty].radius {
            return false;
        }
        self.check_sight(a, t)
    }

    fn check_missilerange(&mut self, a: MobjId) -> bool {
        let t = self.mo(a).target.unwrap();
        if !self.check_sight(a, t) {
            return false;
        }
        if self.mo(a).flags & MF_JUSTHIT != 0 {
            self.mom(a).flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mo(a).reactiontime != 0 {
            return false;
        }
        let actor = self.mo(a).clone();
        let tg = self.mo(t);
        let mut dist = approx_distance(actor.x.wrapping_sub(tg.x), actor.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.info.mobjinfo[actor.ty].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        if actor.ty == mt::VILE && dist > 14 * 64 {
            return false;
        }
        if actor.ty == mt::UNDEAD {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if actor.ty == mt::CYBORG || actor.ty == mt::SPIDER || actor.ty == mt::SKULL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if actor.ty == mt::CYBORG && dist > 160 {
            dist = 160;
        }
        if self.p_random() < dist {
            return false;
        }
        true
    }

    fn p_move(&mut self, a: MobjId) -> bool {
        let actor = self.mo(a).clone();
        if actor.movedir == DI_NODIR {
            return false;
        }
        if actor.movedir as u32 >= 8 {
            crate::fatal("Weird actor->movedir!");
        }
        let speed = self.info.mobjinfo[actor.ty].speed;
        let tryx = actor.x.wrapping_add(speed.wrapping_mul(XSPEED[actor.movedir as usize]));
        let tryy = actor.y.wrapping_add(speed.wrapping_mul(YSPEED[actor.movedir as usize]));
        if !self.try_move(a, tryx, tryy) {
            if self.mo(a).flags & MF_FLOAT != 0 && self.floatok {
                let tmfloorz = self.tmfloorz;
                let m = self.mom(a);
                if m.z < tmfloorz {
                    m.z += FLOATSPEED;
                } else {
                    m.z -= FLOATSPEED;
                }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 {
                return false;
            }
            self.mom(a).movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                if self.use_special_line(a, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mom(a).flags &= !MF_INFLOAT;
        }
        if self.mo(a).flags & MF_FLOAT == 0 {
            let m = self.mom(a);
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, a: MobjId) -> bool {
        if !self.p_move(a) {
            return false;
        }
        let r = self.p_random() & 15;
        self.mom(a).movecount = r;
        true
    }

    fn new_chase_dir(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else {
            crate::fatal("P_NewChaseDir: called with no target");
        };
        let actor = self.mo(a).clone();
        let olddir = actor.movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let tg = self.mo(t);
        let deltax = tg.x.wrapping_sub(actor.x);
        let deltay = tg.y.wrapping_sub(actor.y);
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
            self.mom(a).movedir = DIAGS[idx];
            if self.mo(a).movedir != turnaround && self.try_walk(a) {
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
            self.mom(a).movedir = d[1];
            if self.try_walk(a) {
                return;
            }
        }
        if d[2] != DI_NODIR {
            self.mom(a).movedir = d[2];
            if self.try_walk(a) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mom(a).movedir = olddir;
            if self.try_walk(a) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mom(a).movedir = tdir;
                    if self.try_walk(a) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mom(a).movedir = tdir;
                    if self.try_walk(a) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mom(a).movedir = turnaround;
            if self.try_walk(a) {
                return;
            }
        }
        self.mom(a).movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, a: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo(a).lastlook - 1) & 3;
        loop {
            let ll = self.mo(a).lastlook;
            if !self.playeringame[ll as usize] {
                self.mom(a).lastlook = (ll + 1) & 3;
                continue;
            }
            let cnt = c;
            c += 1;
            if cnt == 2 || ll == stop {
                return false;
            }
            let p = ll as usize;
            if self.players[p].health <= 0 {
                self.mom(a).lastlook = (ll + 1) & 3;
                continue;
            }
            let Some(pmo) = self.players[p].mo else {
                self.mom(a).lastlook = (ll + 1) & 3;
                continue;
            };
            if !self.check_sight(a, pmo) {
                self.mom(a).lastlook = (ll + 1) & 3;
                continue;
            }
            if !allaround {
                let actor = self.mo(a).clone();
                let pm = self.mo(pmo).clone();
                let an = point_to_angle2(actor.x, actor.y, pm.x, pm.y).wrapping_sub(actor.angle);
                if an > ANG90 && an < ANG270 {
                    let dist = approx_distance(pm.x.wrapping_sub(actor.x), pm.y.wrapping_sub(actor.y));
                    if dist > MELEERANGE {
                        self.mom(a).lastlook = (ll + 1) & 3;
                        continue;
                    }
                }
            }
            self.mom(a).target = Some(pmo);
            return true;
        }
    }

    fn a_look(&mut self, a: MobjId) {
        self.mom(a).threshold = 0;
        let sec = self.mobj_sector(a);
        let targ = self.level.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.mo(t).flags & MF_SHOOTABLE != 0 {
                self.mom(a).target = Some(t);
                if self.mo(a).flags & MF_AMBUSH != 0 {
                    if self.check_sight(a, t) {
                        seeyou = true;
                    }
                } else {
                    seeyou = true;
                }
            }
        }
        if !seeyou && !self.look_for_players(a, false) {
            return;
        }
        let info = self.info.mobjinfo[self.mo(a).ty];
        if info.seesound != 0 {
            let sound = match info.seesound {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + self.p_random() % 3,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + self.p_random() % 2,
                s => s,
            };
            let ty = self.mo(a).ty;
            if ty == mt::SPIDER || ty == mt::CYBORG {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound(SoundOrigin::Mobj(a), sound);
            }
        }
        self.set_mobj_state(a, info.seestate);
    }

    fn a_chase(&mut self, a: MobjId) {
        {
            let m = self.mom(a);
            if m.reactiontime != 0 {
                m.reactiontime -= 1;
            }
        }
        if self.mo(a).threshold != 0 {
            let t = self.mo(a).target;
            if t.is_none() || self.mo(t.unwrap()).health <= 0 {
                self.mom(a).threshold = 0;
            } else {
                self.mom(a).threshold -= 1;
            }
        }
        if self.mo(a).movedir < 8 {
            let m = self.mom(a);
            m.angle &= 7 << 29;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 {
                m.angle = m.angle.wrapping_sub(ANG90 / 2);
            } else if delta < 0 {
                m.angle = m.angle.wrapping_add(ANG90 / 2);
            }
        }
        let t = self.mo(a).target;
        if t.is_none() || self.mo(t.unwrap()).flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(a, true) {
                return;
            }
            let ss = self.info.mobjinfo[self.mo(a).ty].spawnstate;
            self.set_mobj_state(a, ss);
            return;
        }
        let info = self.info.mobjinfo[self.mo(a).ty];
        if self.mo(a).flags & MF_JUSTATTACKED != 0 {
            self.mom(a).flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(a);
            }
            return;
        }
        if info.meleestate != 0 && self.check_meleerange(a) {
            if info.attacksound != 0 {
                self.start_sound(SoundOrigin::Mobj(a), info.attacksound);
            }
            self.set_mobj_state(a, info.meleestate);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.fastparm && self.mo(a).movecount != 0;
            if !skip && self.check_missilerange(a) {
                self.set_mobj_state(a, info.missilestate);
                self.mom(a).flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mo(a).threshold == 0 {
            let t = self.mo(a).target.unwrap();
            if !self.check_sight(a, t) && self.look_for_players(a, true) {
                return;
            }
        }
        self.mom(a).movecount -= 1;
        if self.mo(a).movecount < 0 || !self.p_move(a) {
            self.new_chase_dir(a);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(SoundOrigin::Mobj(a), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.mom(a).flags &= !MF_AMBUSH;
        let tg = self.mo(t).clone();
        let m = self.mo(a);
        let mut an = point_to_angle2(m.x, m.y, tg.x, tg.y);
        if tg.flags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.rng.p_subrandom() << 21) as u32);
        }
        self.mom(a).angle = an;
    }

    fn a_pos_attack(&mut self, a: MobjId) {
        if self.mo(a).target.is_none() {
            return;
        }
        self.a_face_target(a);
        let angle = self.mo(a).angle;
        let slope = self.aim_line_attack(a, angle, MISSILERANGE);
        self.start_sound(SoundOrigin::Mobj(a), sfx::PISTOL);
        let angle = angle.wrapping_add((self.rng.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(a, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, a: MobjId) {
        if self.mo(a).target.is_none() {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(a), sfx::SHOTGN);
        self.a_face_target(a);
        let bangle = self.mo(a).angle;
        let slope = self.aim_line_attack(a, bangle, MISSILERANGE);
        for _ in 0..3 {
            let angle = bangle.wrapping_add((self.rng.p_subrandom() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(a, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, a: MobjId) {
        if self.mo(a).target.is_none() {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(a), sfx::SHOTGN);
        self.a_face_target(a);
        let bangle = self.mo(a).angle;
        let slope = self.aim_line_attack(a, bangle, MISSILERANGE);
        let angle = bangle.wrapping_add((self.rng.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(a, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire_monster(&mut self, a: MobjId, chance: i32) {
        self.a_face_target(a);
        if self.p_random() < chance {
            return;
        }
        let t = self.mo(a).target;
        let lost = match t {
            None => true,
            Some(t) => self.mo(t).health <= 0 || !self.check_sight(a, t),
        };
        if lost {
            let ss = self.info.mobjinfo[self.mo(a).ty].seestate;
            self.set_mobj_state(a, ss);
        }
    }

    fn a_troop_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        if self.check_meleerange(a) {
            self.start_sound(SoundOrigin::Mobj(a), sfx::CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, Some(a), Some(a), damage);
            return;
        }
        self.spawn_missile(a, Some(t), mt::TROOPSHOT);
    }

    fn a_sarg_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        if self.check_meleerange(a) {
            let damage = ((self.p_random() % 10) + 1) * 4;
            self.damage_mobj(t, Some(a), Some(a), damage);
        }
    }

    fn a_head_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        if self.check_meleerange(a) {
            let damage = (self.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(a), Some(a), damage);
            return;
        }
        self.spawn_missile(a, Some(t), mt::HEADSHOT);
    }

    fn a_cyber_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        self.spawn_missile(a, Some(t), mt::ROCKET);
    }

    fn a_bruis_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        if self.check_meleerange(a) {
            self.start_sound(SoundOrigin::Mobj(a), sfx::CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(a), Some(a), damage);
            return;
        }
        self.spawn_missile(a, Some(t), mt::BRUISERSHOT);
    }

    fn a_bspi_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        self.spawn_missile(a, Some(t), mt::ARACHPLAZ);
    }

    fn a_skel_whoosh(&mut self, a: MobjId) {
        if self.mo(a).target.is_none() {
            return;
        }
        self.a_face_target(a);
        self.start_sound(SoundOrigin::Mobj(a), sfx::SKESWG);
    }

    fn a_skel_fist(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        if self.check_meleerange(a) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.start_sound(SoundOrigin::Mobj(a), sfx::SKEPCH);
            self.damage_mobj(t, Some(a), Some(a), damage);
        }
    }

    fn a_skel_missile(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        self.mom(a).z += 16 * FRACUNIT;
        let mo = self.spawn_missile(a, Some(t), mt::TRACER);
        self.mom(a).z -= 16 * FRACUNIT;
        let m = self.mom(mo);
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    fn a_tracer(&mut self, a: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let m = self.mo(a).clone();
        self.spawn_puff(m.x, m.y, m.z);
        let th = self.spawn_mobj(m.x.wrapping_sub(m.momx), m.y.wrapping_sub(m.momy), m.z, mt::SMOKE);
        self.mom(th).momz = FRACUNIT;
        let r = self.p_random() & 3;
        {
            let t = self.mom(th);
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        let Some(dest) = m.tracer else { return };
        if self.mo(dest).health <= 0 {
            return;
        }
        let d = self.mo(dest).clone();
        let exact = point_to_angle2(m.x, m.y, d.x, d.y);
        let mut angle = m.angle;
        if exact != angle {
            if exact.wrapping_sub(angle) > 0x8000_0000 {
                angle = angle.wrapping_sub(0x0C00_0000);
                if exact.wrapping_sub(angle) < 0x8000_0000 {
                    angle = exact;
                }
            } else {
                angle = angle.wrapping_add(0x0C00_0000);
                if exact.wrapping_sub(angle) > 0x8000_0000 {
                    angle = exact;
                }
            }
        }
        let speed = self.info.mobjinfo[m.ty].speed;
        let mut dist = approx_distance(d.x.wrapping_sub(m.x), d.y.wrapping_sub(m.y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = (d.z.wrapping_add(40 * FRACUNIT).wrapping_sub(m.z)) / dist;
        let mm = self.mom(a);
        mm.angle = angle;
        mm.momx = fixed_mul(speed, finecosine(fine(angle)));
        mm.momy = fixed_mul(speed, finesine(fine(angle)));
        if slope < mm.momz {
            mm.momz -= FRACUNIT / 8;
        } else {
            mm.momz += FRACUNIT / 8;
        }
    }

    fn a_fat_raise(&mut self, a: MobjId) {
        self.a_face_target(a);
        self.start_sound(SoundOrigin::Mobj(a), sfx::MANATK);
    }

    fn fat_turn(&mut self, mo: MobjId, delta: i64) {
        let speed = self.info.mobjinfo[self.mo(mo).ty].speed;
        let m = self.mom(mo);
        m.angle = (m.angle as i64 + delta) as u32;
        m.momx = fixed_mul(speed, finecosine(fine(m.angle)));
        m.momy = fixed_mul(speed, finesine(fine(m.angle)));
    }

    fn a_fat_attack(&mut self, a: MobjId, volley: i32) {
        const FATSPREAD: i64 = (ANG90 / 8) as i64;
        self.a_face_target(a);
        let t = self.mo(a).target;
        match volley {
            1 => {
                self.mom(a).angle = self.mo(a).angle.wrapping_add(FATSPREAD as u32);
                self.spawn_missile(a, t, mt::FATSHOT);
                let mo = self.spawn_missile(a, t, mt::FATSHOT);
                self.fat_turn(mo, FATSPREAD);
            }
            2 => {
                self.mom(a).angle = self.mo(a).angle.wrapping_sub(FATSPREAD as u32);
                self.spawn_missile(a, t, mt::FATSHOT);
                let mo = self.spawn_missile(a, t, mt::FATSHOT);
                self.fat_turn(mo, -FATSPREAD * 2);
            }
            _ => {
                let mo = self.spawn_missile(a, t, mt::FATSHOT);
                self.fat_turn(mo, -FATSPREAD / 2);
                let mo = self.spawn_missile(a, t, mt::FATSHOT);
                self.fat_turn(mo, FATSPREAD / 2);
            }
        }
    }

    fn a_vile_chase(&mut self, a: MobjId) {
        let actor = self.mo(a).clone();
        if actor.movedir != DI_NODIR {
            let speed = self.info.mobjinfo[actor.ty].speed;
            let viletryx = actor.x.wrapping_add(speed.wrapping_mul(XSPEED[actor.movedir as usize]));
            let viletryy = actor.y.wrapping_add(speed.wrapping_mul(YSPEED[actor.movedir as usize]));
            let ox = self.level.bmaporgx;
            let oy = self.level.bmaporgy;
            let xl = viletryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = viletryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = viletryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = viletryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            for bx in xl..=xh {
                for by in yl..=yh {
                    let mut found: Option<MobjId> = None;
                    self.block_things_iterator(bx, by, &mut |w, th| {
                        let t = w.mo(th).clone();
                        if t.flags & MF_CORPSE == 0 {
                            return true;
                        }
                        if t.tics != -1 {
                            return true;
                        }
                        if w.info.mobjinfo[t.ty].raisestate == 0 {
                            return true;
                        }
                        let maxdist = w.info.mobjinfo[t.ty].radius + w.info.mobjinfo[mt::VILE].radius;
                        if t.x.wrapping_sub(viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(viletryy).wrapping_abs() > maxdist {
                            return true;
                        }
                        {
                            let m = w.mom(th);
                            m.momx = 0;
                            m.momy = 0;
                            m.height <<= 2;
                        }
                        let check = w.check_position(th, t.x, t.y);
                        w.mom(th).height >>= 2;
                        if !check {
                            return true;
                        }
                        found = Some(th);
                        false
                    });
                    if let Some(corpse) = found {
                        let temp = self.mo(a).target;
                        self.mom(a).target = Some(corpse);
                        self.a_face_target(a);
                        self.mom(a).target = temp;
                        self.set_mobj_state(a, 266);
                        self.start_sound(SoundOrigin::Mobj(corpse), sfx::SLOP);
                        let info = self.info.mobjinfo[self.mo(corpse).ty];
                        self.set_mobj_state(corpse, info.raisestate);
                        let c = self.mom(corpse);
                        c.height <<= 2;
                        c.flags = info.flags;
                        c.health = info.spawnhealth;
                        c.target = None;
                        return;
                    }
                }
            }
        }
        self.a_chase(a);
    }

    fn a_fire(&mut self, a: MobjId) {
        let Some(dest) = self.mo(a).tracer else { return };
        let Some(t) = self.mo(a).target else { return };
        if !self.check_sight(t, dest) {
            return;
        }
        let d = self.mo(dest).clone();
        let an = fine(d.angle);
        self.unset_thing_position(a);
        {
            let m = self.mom(a);
            m.x = d.x.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
            m.y = d.y.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
            m.z = d.z;
        }
        self.set_thing_position(a);
    }

    fn a_vile_target(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        let tg = self.mo(t).clone();
        let fog = self.spawn_mobj(tg.x, tg.x, tg.z, mt::FIRE);
        self.mom(a).tracer = Some(fog);
        self.mom(fog).target = Some(a);
        self.mom(fog).tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.a_face_target(a);
        if !self.check_sight(a, t) {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(a), sfx::BAREXP);
        self.damage_mobj(t, Some(a), Some(a), 20);
        let mass = self.info.mobjinfo[self.mo(t).ty].mass;
        self.mom(t).momz = 1000 * FRACUNIT / mass;
        let an = fine(self.mo(a).angle);
        let Some(fire) = self.mo(a).tracer else { return };
        let tg = self.mo(t).clone();
        {
            let f = self.mom(fire);
            f.x = tg.x.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
            f.y = tg.y.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        }
        self.radius_attack(fire, Some(a), 70);
    }

    fn a_skull_attack(&mut self, a: MobjId) {
        let Some(t) = self.mo(a).target else { return };
        self.mom(a).flags |= MF_SKULLFLY;
        let s = self.info.mobjinfo[self.mo(a).ty].attacksound;
        self.start_sound(SoundOrigin::Mobj(a), s);
        self.a_face_target(a);
        let tg = self.mo(t).clone();
        let m = self.mom(a);
        let an = fine(m.angle);
        m.momx = fixed_mul(20 * FRACUNIT, finecosine(an));
        m.momy = fixed_mul(20 * FRACUNIT, finesine(an));
        let mut dist = approx_distance(tg.x.wrapping_sub(m.x), tg.y.wrapping_sub(m.y));
        dist /= 20 * FRACUNIT;
        if dist < 1 {
            dist = 1;
        }
        m.momz = (tg.z.wrapping_add(tg.height >> 1).wrapping_sub(m.z)) / dist;
    }

    fn pain_shoot_skull(&mut self, a: MobjId, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                let mo = &self.mobjs[m as usize];
                if !mo.removed && mo.ty == mt::SKULL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info.mobjinfo[self.mo(a).ty].radius + self.info.mobjinfo[mt::SKULL].radius) / 2;
        let m = self.mo(a).clone();
        let x = m.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = m.y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = m.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, mt::SKULL);
        let (nx, ny) = (self.mo(newmobj).x, self.mo(newmobj).y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(a), Some(a), 10000);
            return;
        }
        self.mom(newmobj).target = self.mo(a).target;
        self.a_skull_attack(newmobj);
    }

    fn a_pain_attack(&mut self, a: MobjId) {
        if self.mo(a).target.is_none() {
            return;
        }
        self.a_face_target(a);
        let an = self.mo(a).angle;
        self.pain_shoot_skull(a, an);
    }

    fn a_pain_die(&mut self, a: MobjId) {
        self.mom(a).flags &= !MF_SOLID;
        let an = self.mo(a).angle;
        self.pain_shoot_skull(a, an.wrapping_add(ANG90));
        self.pain_shoot_skull(a, an.wrapping_add(ANG180));
        self.pain_shoot_skull(a, an.wrapping_add(ANG270));
    }

    fn a_scream(&mut self, a: MobjId) {
        let ds = self.info.mobjinfo[self.mo(a).ty].deathsound;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + self.p_random() % 3,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + self.p_random() % 2,
            s => s,
        };
        let ty = self.mo(a).ty;
        if ty == mt::SPIDER || ty == mt::CYBORG {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(a), sound);
        }
    }

    fn a_boss_death(&mut self, a: MobjId) {
        let ty = self.mo(a).ty;
        if self.commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != mt::FATSO && ty != mt::BABY {
                return;
            }
        } else if self.is_ultimate_or_later() {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || ty != mt::BRUISER {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || ty != mt::CYBORG {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || ty != mt::SPIDER {
                        return;
                    }
                }
                4 => match self.gamemap {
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
                    if self.gamemap != 8 {
                        return;
                    }
                }
            }
        } else {
            if self.gamemap != 8 {
                return;
            }
            if ty == mt::BRUISER && self.gameepisode != 1 {
                return;
            }
        }
        let anyalive = (0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0);
        if !anyalive {
            return;
        }
        for t in self.thinkers.clone() {
            if let Thinker::Mobj(m) = t {
                let mo = &self.mobjs[m as usize];
                if !mo.removed && m != a && mo.ty == ty && mo.health > 0 {
                    return;
                }
            }
        }
        if self.commercial {
            if self.gamemap == 7 {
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
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, 1);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, 6);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, 1);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, a: MobjId) {
        self.mom(a).flags &= !MF_SOLID;
        let ty = self.mo(a).ty;
        for t in self.thinkers.clone() {
            if let Thinker::Mobj(m) = t {
                let mo = &self.mobjs[m as usize];
                if !mo.removed && m != a && mo.ty == ty && mo.health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door_tag(666, 3);
    }

    fn a_brain_awake(&mut self, _a: MobjId) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for t in self.thinkers.clone() {
            if let Thinker::Mobj(m) = t {
                let mo = &self.mobjs[m as usize];
                if !mo.removed && mo.ty == mt::BOSSTARGET {
                    self.braintargets.push(m);
                }
            }
        }
        self.start_sound(SoundOrigin::None, sfx::BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        let r = self.p_random();
        self.mom(th).momz = r * 512;
        self.set_mobj_state(th, 799);
        let r = self.p_random() & 7;
        let t = self.mom(th);
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
    }

    fn a_brain_scream(&mut self, a: MobjId) {
        let m = self.mo(a).clone();
        let mut x = m.x.wrapping_sub(196 * FRACUNIT);
        while x < m.x.wrapping_add(320 * FRACUNIT) {
            let y = m.y.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x += FRACUNIT * 8;
        }
        self.start_sound(SoundOrigin::None, sfx::BOSDTH);
    }

    fn a_brain_explode(&mut self, a: MobjId) {
        let m = self.mo(a).clone();
        let x = m.x.wrapping_add(self.rng.p_subrandom() * 2048);
        self.brain_explosion(x, m.y);
    }

    fn a_brain_spit(&mut self, a: MobjId) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(a, Some(targ), mt::SPAWNSHOT);
        self.mom(newmobj).target = Some(targ);
        let n = self.mo(newmobj).clone();
        let tg = self.mo(targ).clone();
        let st_tics = self.info.states[n.state as usize].tics;
        let rt = if n.momy == 0 || st_tics == 0 {
            0
        } else {
            (tg.y.wrapping_sub(self.mo(a).y) / n.momy) / st_tics
        };
        self.mom(newmobj).reactiontime = rt;
        self.start_sound(SoundOrigin::None, sfx::BOSPIT);
    }

    fn a_spawn_fly(&mut self, a: MobjId) {
        self.mom(a).reactiontime -= 1;
        if self.mo(a).reactiontime != 0 {
            return;
        }
        let (tx, ty_, tz) = match self.mo(a).target {
            Some(t) => {
                let t = self.mo(t);
                (t.x, t.y, t.z)
            }
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty_, tz, mt::SPAWNFIRE);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let r = self.p_random();
        let ty = if r < 50 {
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
        let newmobj = self.spawn_mobj(tx, ty_, tz, ty);
        if self.look_for_players(newmobj, true) {
            let ss = self.info.mobjinfo[ty].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mo(newmobj).x, self.mo(newmobj).y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(a);
    }

    fn a_bfg_spray(&mut self, a: MobjId) {
        let m = self.mo(a).clone();
        for i in 0..40u32 {
            let an = m.angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            let Some(src) = m.target else { return };
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.linetarget else { continue };
            let t = self.mo(lt).clone();
            self.spawn_mobj(t.x, t.y, t.z.wrapping_add(t.height >> 2), mt::EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, m.target, m.target, damage);
        }
    }
}
