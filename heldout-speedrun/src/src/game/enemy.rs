//! Monsters (chapter 06): hearing, waking, chasing, attacks, pain and death,
//! the last-boss rules and the Icon of Sin. Also the dispatcher for every
//! action that an object (not a weapon picture) runs when it enters a state.
use super::defs::*;
use super::fixed::*;
use super::info::Action;
use super::level::*;
use super::map::{MAXRADIUS, MELEERANGE, MISSILERANGE};
use super::mobj::*;
use super::sound::sfx;
use super::tables::*;
use super::Game;

const DI_NODIR: i32 = 8;
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, DI_NODIR];
const DIAGS: [i32; 4] = [3, 1, 5, 7];

const FLOATSPEED: Fixed = 4 * FRACUNIT;
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const TRACEANGLE: Angle = 0x0c00_0000;
const FATSPREAD: Angle = ANG90 / 8;
const S_VILE_HEAL1: i32 = 266;
const S_BRAINEXPLODE1: i32 = 799;

impl Game {
    /// Runs the action of a state that object `mo` has entered (chapter 04 §2).
    pub fn mobj_action(&mut self, action: Action, mo: MobjId) {
        use Action as A;
        match action {
            A::None => {}
            A::LookForATarget => self.a_look(mo),
            A::Chase => self.a_chase(mo),
            A::ChaseWithHoofStep => {
                self.start_sound(Some(mo), sfx("hoof"));
                self.a_chase(mo);
            }
            A::ChaseWithMetalStep => {
                self.start_sound(Some(mo), sfx("metal"));
                self.a_chase(mo);
            }
            A::ChaseWithArachnotronStep => {
                self.start_sound(Some(mo), sfx("bspwlk"));
                self.a_chase(mo);
            }
            A::FaceTarget => self.a_face_target(mo),
            A::ZombiemanShot => self.a_pos_attack(mo),
            A::ShotgunGuyShot => self.a_spos_attack(mo),
            A::ChaingunnerShot => self.a_cpos_attack(mo),
            A::ChaingunnerKeepsFiring => self.a_monster_refire(mo, 40),
            A::MastermindKeepsFiring => self.a_monster_refire(mo, 10),
            A::ImpAttack => self.a_troop_attack(mo),
            A::DemonBite => self.a_sarg_attack(mo),
            A::CacodemonAttack => self.a_head_attack(mo),
            A::BaronAttack => self.a_bruis_attack(mo),
            A::CyberdemonRocket => self.a_simple_missile(mo, MT_ROCKET),
            A::ArachnotronShot => self.a_simple_missile(mo, MT_ARACHPLAZ),
            A::RevenantSwing => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                self.start_sound(Some(mo), sfx("skeswg"));
            }
            A::RevenantPunch => self.a_skel_fist(mo),
            A::RevenantLaunch => self.a_skel_missile(mo),
            A::Homing => self.a_tracer(mo),
            A::MancubusReady => {
                self.a_face_target(mo);
                self.start_sound(Some(mo), sfx("manatk"));
            }
            A::MancubusVolley1 => self.a_fat_attack(mo, 1),
            A::MancubusVolley2 => self.a_fat_attack(mo, 2),
            A::MancubusVolley3 => self.a_fat_attack(mo, 3),
            A::ArchVileChase => self.a_vile_chase(mo),
            A::ArchVileStart => self.start_sound(Some(mo), sfx("vilatk")),
            A::ArchVileMark => self.a_vile_target(mo),
            A::ArchVileBlast => self.a_vile_attack(mo),
            A::FireFollows => self.a_fire(mo),
            A::FireFollowsWithCrackle => {
                self.start_sound(Some(mo), sfx("flame"));
                self.a_fire(mo);
            }
            A::FireStarts => {
                self.start_sound(Some(mo), sfx("flamst"));
                self.a_fire(mo);
            }
            A::LostSoulCharge => self.a_skull_attack(mo),
            A::PainElementalAttack => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let an = self.mobjs[mo].angle;
                self.pain_shoot_skull(mo, an);
            }
            A::PainElementalDeath => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let an = self.mobjs[mo].angle;
                self.pain_shoot_skull(mo, an.wrapping_add(ANG90));
                self.pain_shoot_skull(mo, an.wrapping_add(ANG180));
                self.pain_shoot_skull(mo, an.wrapping_add(ANG270));
            }
            A::PainSound => {
                let s = self.info.mobjinfo[self.mobjs[mo].ty].painsound;
                if s != 0 {
                    self.start_sound(Some(mo), s);
                }
            }
            A::BecomePassable => self.mobjs[mo].flags &= !MF_SOLID,
            A::DeathCry => self.a_scream(mo),
            A::GibSound => self.start_sound(Some(mo), sfx("slop")),
            A::PlayerDeathCry => {
                let mut s = sfx("pldeth");
                if self.mode == GameMode::Commercial && self.mobjs[mo].health < -50 {
                    s = sfx("pdiehi");
                }
                self.start_sound(Some(mo), s);
            }
            A::Explode => {
                let t = self.mobjs[mo].target;
                self.radius_attack(mo, t, 128);
            }
            A::LastBoss => self.a_boss_death(mo),
            A::LastKeen => self.a_keen_die(mo),
            A::IconWakes => self.a_brain_awake(),
            A::IconPain => self.start_sound(None, sfx("bospn")),
            A::IconDeathExplosions => self.a_brain_scream(mo),
            A::IconEndsLevel => self.exit_level(),
            A::IconExplosionAgain => self.a_brain_explode(mo),
            A::SpitCube => self.a_brain_spit(mo),
            A::CubeFlies => self.a_spawn_fly(mo),
            A::CubeFliesWithSound => {
                self.start_sound(Some(mo), sfx("boscub"));
                self.a_spawn_fly(mo);
            }
            A::BFGRays => self.a_bfg_rays(mo),
            // Weapon-picture actions (chapter 07) reached through an object's
            // state: only a patch can do that; they do nothing here.
            A::BFGChargeSound
            | A::CheckReload
            | A::CloseSuperShotgun
            | A::FireBFG
            | A::FireChaingun
            | A::FirePistol
            | A::FirePlasma
            | A::FireRocket
            | A::FireShotgun
            | A::FireSuperShotgun
            | A::GunFlash
            | A::Light1
            | A::Light2
            | A::LightOff
            | A::LoadSuperShotgun
            | A::LowerWeapon
            | A::OpenSuperShotgun
            | A::Punch
            | A::RaiseWeapon
            | A::Refire
            | A::Saw
            | A::WeaponReady => {}
        }
    }

    // ---------------------------------------------------------------- §1

    /// A player's weapon makes a noise (§1).
    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.validcount = self.validcount.wrapping_add(1);
        let sec = self.lvl.subsectors[self.mobjs[emitter].subsector].sector;
        self.recursive_sound(sec, 0, target);
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32, target: MobjId) {
        {
            let s = &mut self.lvl.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = Some(target);
        }
        let start = self.lvl.sectors[sec].lines_start;
        let count = self.lvl.sectors[sec].linecount;
        for i in 0..count {
            let li = self.lvl.sector_lines[start + i];
            let flags = self.lvl.lines[li].flags;
            if flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.line_opening(li);
            if self.ms.openrange <= 0 {
                continue;
            }
            let sn = self.lvl.lines[li].sidenum;
            let front = self.lvl.sides[sn[0] as usize].sector;
            let other = if front == sec {
                if sn[1] < 0 {
                    continue;
                }
                self.lvl.sides[sn[1] as usize].sector
            } else {
                front
            };
            if flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, soundblocks, target);
            }
        }
    }

    // ---------------------------------------------------------------- §3

    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let Some(pl) = self.mobjs[actor].target else { return false };
        let (a, p) = (&self.mobjs[actor], &self.mobjs[pl]);
        let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        let range = if self.version < GameVersion::V15 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.info.mobjinfo[p.ty].radius
        };
        if dist >= range {
            return false;
        }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let Some(t) = self.mobjs[actor].target else { return false };
        if !self.check_sight(actor, t) {
            return false;
        }
        if self.mobjs[actor].flags & MF_JUST_HURT != 0 {
            self.mobjs[actor].flags &= !MF_JUST_HURT;
            return true;
        }
        if self.mobjs[actor].reactiontime != 0 {
            return false;
        }
        let (a, tg) = (&self.mobjs[actor], &self.mobjs[t]);
        let ty = a.ty;
        let mut dist = approx_distance(a.x.wrapping_sub(tg.x), a.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.info.mobjinfo[ty].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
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
        self.p_random() >= dist
    }

    // ---------------------------------------------------------------- §4

    /// One step in the walking direction (§4.1).
    fn p_move(&mut self, actor: MobjId) -> bool {
        let dir = self.mobjs[actor].movedir;
        if dir == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&dir) {
            crate::fatal("Weird actor->movedir!");
        }
        let speed = self.info.mobjinfo[self.mobjs[actor].ty].speed;
        let a = &self.mobjs[actor];
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        let ok = self.try_move(actor, tryx, tryy);
        if !ok {
            if self.mobjs[actor].flags & MF_FLOATS != 0 && self.ms.floatok {
                let tmfloorz = self.ms.tmfloorz;
                let m = &mut self.mobjs[actor];
                if m.z < tmfloorz {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                } else {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                }
                m.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.ms.numspechit == 0 {
                return false;
            }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.ms.numspechit;
                self.ms.numspechit = n - 1;
                if n == 0 {
                    break;
                }
                let idx = (n - 1) as usize;
                if n < 0 || idx >= self.ms.spechit.len() {
                    // only reachable through a broken count; nothing to use
                    if n < 0 {
                        break;
                    }
                    continue;
                }
                let ld = self.ms.spechit[idx];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        }
        let m = &mut self.mobjs[actor];
        m.flags &= !MF_ADJUSTING_HEIGHT;
        if m.flags & MF_FLOATS == 0 {
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        let r = self.p_random() & 15;
        self.mobjs[actor].movecount = r;
        true
    }

    /// Choosing a new direction (§4.3).
    fn new_chase_dir(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else {
            crate::fatal("P_NewChaseDir: called with no target");
        };
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[t].x.wrapping_sub(self.mobjs[actor].x);
        let deltay = self.mobjs[t].y.wrapping_sub(self.mobjs[actor].y);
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
            self.mobjs[actor].movedir = DIAGS[idx];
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
            self.mobjs[actor].movedir = d1;
            if self.try_walk(actor) {
                return;
            }
        }
        if d2 != DI_NODIR {
            self.mobjs[actor].movedir = d2;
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
        if self.p_random() & 1 != 0 {
            for tdir in 0..8 {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..8).rev() {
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

    // ---------------------------------------------------------------- §2

    /// Looking for a player (§2.1).
    fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        if !self.playeringame.iter().any(|&b| b) {
            return false;
        }
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook;
            let next = |g: &mut Game| g.mobjs[actor].lastlook = (ll + 1) & 3;
            if !self.playeringame[ll as usize] {
                next(self);
                continue;
            }
            let cc = c;
            c += 1;
            if cc == 2 || ll == stop {
                return false;
            }
            let p = &self.players[ll as usize];
            let Some(pmo) = p.mo else {
                next(self);
                continue;
            };
            if p.health <= 0 {
                next(self);
                continue;
            }
            if !self.check_sight(actor, pmo) {
                next(self);
                continue;
            }
            if !allaround {
                let (a, m) = (&self.mobjs[actor], &self.mobjs[pmo]);
                let an = point_to_angle2(a.x, a.y, m.x, m.y).wrapping_sub(a.angle);
                if an > ANG90 && an < ANG270 {
                    let dist = approx_distance(m.x.wrapping_sub(a.x), m.y.wrapping_sub(a.y));
                    if dist > MELEERANGE {
                        next(self);
                        continue;
                    }
                }
            }
            self.mobjs[actor].target = Some(pmo);
            return true;
        }
    }

    /// Waking up (§2).
    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor].threshold = 0;
        let sec = self.lvl.subsectors[self.mobjs[actor].subsector].sector;
        let targ = self.lvl.sectors[sec].soundtarget;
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
        let ty = self.mobjs[actor].ty;
        let ss = self.info.mobjinfo[ty].seesound;
        if ss != 0 {
            let p1 = sfx("posit1");
            let b1 = sfx("bgsit1");
            let sound = if ss == p1 || ss == sfx("posit2") || ss == sfx("posit3") {
                p1 + self.p_random() % 3
            } else if ss == b1 || ss == sfx("bgsit2") {
                b1 + self.p_random() % 2
            } else {
                ss
            };
            if ty == MT_SPIDER || ty == MT_CYBORG {
                self.start_sound(None, sound);
            } else {
                self.start_sound(Some(actor), sound);
            }
        }
        let st = self.info.mobjinfo[ty].seestate;
        self.set_mobj_state(actor, st);
    }

    // ---------------------------------------------------------------- §5

    fn a_chase(&mut self, actor: MobjId) {
        {
            let m = &mut self.mobjs[actor];
            if m.reactiontime != 0 {
                m.reactiontime -= 1;
            }
        }
        if self.mobjs[actor].threshold != 0 {
            let t = self.mobjs[actor].target;
            let dead = match t {
                None => true,
                Some(t) => self.mobjs[t].health <= 0,
            };
            if self.version > GameVersion::V12 && dead {
                self.mobjs[actor].threshold = 0;
            } else {
                self.mobjs[actor].threshold -= 1;
            }
        }
        {
            let m = &mut self.mobjs[actor];
            if m.movedir < 8 {
                m.angle &= 7 << 29;
                let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
                if delta > 0 {
                    m.angle = m.angle.wrapping_sub(ANG90 / 2);
                } else if delta < 0 {
                    m.angle = m.angle.wrapping_add(ANG90 / 2);
                }
            }
        }
        let ty = self.mobjs[actor].ty;
        let info = self.info.mobjinfo[ty];
        let target = self.mobjs[actor].target;
        let lost = match target {
            None => true,
            Some(t) => self.mobjs[t].flags & MF_SHOOTABLE == 0,
        };
        if lost {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        if self.mobjs[actor].flags & MF_JUST_ATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUST_ATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound(Some(actor), info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut try_missile = info.missilestate != 0;
        if try_missile && self.gameskill < 4 && !self.fastparm && self.mobjs[actor].movecount != 0 {
            try_missile = false;
        }
        if try_missile && self.check_missile_range(actor) {
            self.set_mobj_state(actor, info.missilestate);
            self.mobjs[actor].flags |= MF_JUST_ATTACKED;
            return;
        }
        // nomissile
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
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(Some(actor), info.activesound);
        }
    }

    // ---------------------------------------------------------------- §6

    fn a_face_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (a, tg) = (&self.mobjs[actor], &self.mobjs[t]);
        let mut an = point_to_angle2(a.x, a.y, tg.x, tg.y);
        if tg.flags & MF_SHADOWED != 0 {
            an = an.wrapping_add((self.p_subrandom() << 21) as u32);
        }
        self.mobjs[actor].angle = an;
    }

    fn bullet(&mut self, actor: MobjId, bangle: Angle, slope: Fixed) {
        let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = (self.p_random() % 5 + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound(Some(actor), sfx("pistol"));
        self.bullet(actor, angle, slope);
    }

    fn a_spos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound(Some(actor), sfx("shotgn"));
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..3 {
            self.bullet(actor, bangle, slope);
        }
    }

    fn a_cpos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound(Some(actor), sfx("shotgn"));
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        self.bullet(actor, bangle, slope);
    }

    fn a_monster_refire(&mut self, actor: MobjId, limit: i32) {
        self.a_face_target(actor);
        if self.p_random() < limit {
            return;
        }
        let stop = match self.mobjs[actor].target {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if stop {
            let st = self.info.mobjinfo[self.mobjs[actor].ty].seestate;
            self.set_mobj_state(actor, st);
        }
    }

    fn a_simple_missile(&mut self, actor: MobjId, ty: usize) {
        let Some(_) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        self.spawn_missile(actor, t, ty);
    }

    fn melee_strike(&mut self, actor: MobjId, sound: Option<&str>, s: i32, k: i32) {
        if let Some(snd) = sound {
            self.start_sound(Some(actor), sfx(snd));
        }
        let damage = (self.p_random() % s + 1) * k;
        let t = self.mobjs[actor].target.unwrap();
        self.damage_mobj(t, Some(actor), Some(actor), damage);
    }

    fn a_troop_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.melee_strike(actor, Some("claw"), 8, 3);
            return;
        }
        let t = self.mobjs[actor].target;
        self.spawn_missile(actor, t, MT_TROOPSHOT);
    }

    fn a_sarg_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.version > GameVersion::V12 {
            if self.check_melee_range(actor) {
                self.melee_strike(actor, None, 10, 4);
            }
        } else {
            let damage = (self.p_random() % 10 + 1) * 4;
            let angle = self.mobjs[actor].angle;
            self.line_attack(actor, angle, MELEERANGE, 0, damage);
        }
    }

    fn a_head_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.melee_strike(actor, None, 6, 10);
            return;
        }
        let t = self.mobjs[actor].target;
        self.spawn_missile(actor, t, MT_HEADSHOT);
    }

    fn a_bruis_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        if self.check_melee_range(actor) {
            self.melee_strike(actor, Some("claw"), 8, 10);
            return;
        }
        let t = self.mobjs[actor].target;
        self.spawn_missile(actor, t, MT_BRUISERSHOT);
    }

    fn a_skel_fist(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 10 + 1) * 6;
            self.start_sound(Some(actor), sfx("skepch"));
            let t = self.mobjs[actor].target.unwrap();
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_add(16 * FRACUNIT);
        let t = self.mobjs[actor].target;
        let mo = self.spawn_missile(actor, t, MT_TRACER);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_sub(16 * FRACUNIT);
        let target = self.mobjs[actor].target;
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = target;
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
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        {
            let t = &mut self.mobjs[th];
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        let Some(dest) = self.mobjs[actor].tracer else { return };
        if self.mobjs[dest].health <= 0 {
            return;
        }
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let speed = self.info.mobjinfo[self.mobjs[actor].ty].speed;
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
        let f = fine(a.angle);
        a.momx = fixed_mul(speed, finecosine(f));
        a.momy = fixed_mul(speed, finesine(f));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist = if speed != 0 { dist / speed } else { 1 };
        if dist < 1 {
            dist = 1;
        }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz {
            a.momz = a.momz.wrapping_sub(FRACUNIT / 8);
        } else {
            a.momz = a.momz.wrapping_add(FRACUNIT / 8);
        }
    }

    fn turn_shot(&mut self, mo: MobjId, delta: Angle, add: bool) {
        let speed = self.info.mobjinfo[self.mobjs[mo].ty].speed;
        let m = &mut self.mobjs[mo];
        m.angle = if add { m.angle.wrapping_add(delta) } else { m.angle.wrapping_sub(delta) };
        let f = fine(m.angle);
        m.momx = fixed_mul(speed, finecosine(f));
        m.momy = fixed_mul(speed, finesine(f));
    }

    fn a_fat_attack(&mut self, actor: MobjId, volley: i32) {
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        match volley {
            1 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, MT_FATSHOT);
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                self.turn_shot(mo, FATSPREAD, true);
            }
            2 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, MT_FATSHOT);
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                self.turn_shot(mo, FATSPREAD * 2, false);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                self.turn_shot(mo, FATSPREAD / 2, false);
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                self.turn_shot(mo, FATSPREAD / 2, true);
            }
        }
    }

    /// §6.6 raising the dead, then chasing.
    fn a_vile_chase(&mut self, actor: MobjId) {
        let dir = self.mobjs[actor].movedir;
        if dir != DI_NODIR && (0..8).contains(&dir) {
            let speed = self.info.mobjinfo[self.mobjs[actor].ty].speed;
            let tryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
            let tryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
            let (ox, oy) = (self.lvl.bmaporgx, self.lvl.bmaporgy);
            let xl = tryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = tryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = tryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = tryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let vile_radius = self.info.mobjinfo[MT_VILE].radius;
            let mut corpsehit: Option<MobjId> = None;
            'outer: for bx in xl..=xh {
                for by in yl..=yh {
                    let mut f = |g: &mut Game, thing: MobjId| -> bool {
                        let m = &g.mobjs[thing];
                        if m.flags & MF_CORPSE == 0 {
                            return true;
                        }
                        if m.tics != -1 {
                            return true;
                        }
                        let info = g.info.mobjinfo[m.ty];
                        if info.raisestate == 0 {
                            return true;
                        }
                        let maxdist = info.radius.wrapping_add(vile_radius);
                        if m.x.wrapping_sub(tryx).wrapping_abs() > maxdist || m.y.wrapping_sub(tryy).wrapping_abs() > maxdist
                        {
                            return true;
                        }
                        corpsehit = Some(thing);
                        let m = &mut g.mobjs[thing];
                        m.momx = 0;
                        m.momy = 0;
                        m.height = m.height.wrapping_shl(2);
                        let (x, y) = (m.x, m.y);
                        let check = g.check_position(thing, x, y);
                        let m = &mut g.mobjs[thing];
                        m.height >>= 2;
                        !check
                    };
                    if !self.block_things_iterator(bx, by, &mut f) {
                        break 'outer;
                    }
                    corpsehit = None;
                }
            }
            if let Some(c) = corpsehit {
                let temp = self.mobjs[actor].target;
                self.mobjs[actor].target = Some(c);
                self.a_face_target(actor);
                self.mobjs[actor].target = temp;
                self.set_mobj_state(actor, S_VILE_HEAL1);
                self.start_sound(Some(c), sfx("slop"));
                let info = self.info.mobjinfo[self.mobjs[c].ty];
                self.set_mobj_state(c, info.raisestate);
                let m = &mut self.mobjs[c];
                m.height = m.height.wrapping_shl(2);
                m.flags = info.flags;
                m.health = info.spawnhealth;
                m.target = None;
                return;
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].tracer else { return };
        let Some(target) = self.mobjs[actor].target else { return };
        if !self.check_sight(target, dest) {
            return;
        }
        let (dx, dy, dz, da) = {
            let d = &self.mobjs[dest];
            (d.x, d.y, d.z, d.angle)
        };
        let f = fine(da);
        self.unset_thing_position(actor);
        {
            let m = &mut self.mobjs[actor];
            m.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(f)));
            m.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(f)));
            m.z = dz;
        }
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let t = self.mobjs[actor].target.unwrap();
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        // y = target x: an original mistake that must be kept
        let fog = self.spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound(Some(actor), sfx("barexp"));
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.mobjinfo[self.mobjs[t].ty].mass;
        if mass != 0 {
            self.mobjs[t].momz = (1000 * FRACUNIT) / mass;
        }
        let f = fine(self.mobjs[actor].angle);
        let Some(fire) = self.mobjs[actor].tracer else { return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        {
            let m = &mut self.mobjs[fire];
            m.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(f)));
            m.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(f)));
        }
        self.radius_attack(fire, Some(actor), 70);
    }

    /// §6.7
    fn a_skull_attack(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags |= MF_CHARGING;
        let snd = self.info.mobjinfo[self.mobjs[actor].ty].attacksound;
        if snd != 0 {
            self.start_sound(Some(actor), snd);
        }
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = {
            let d = &self.mobjs[dest];
            (d.x, d.y, d.z, d.height)
        };
        let a = &mut self.mobjs[actor];
        let f = fine(a.angle);
        a.momx = fixed_mul(SKULLSPEED, finecosine(f));
        a.momy = fixed_mul(SKULLSPEED, finesine(f));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    /// §6.8 spitting one lost soul.
    fn pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in &self.thinkers {
            if let super::defs::Thinker::Mobj(id) = t {
                let m = &self.mobjs[*id];
                if !m.removed && m.ty == MT_SKULL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let f = fine(angle);
        let prestep = 4 * FRACUNIT
            + 3 * (self.info.mobjinfo[self.mobjs[actor].ty].radius + self.info.mobjinfo[MT_SKULL].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(f)));
        let y = a.y.wrapping_add(fixed_mul(prestep, finesine(f)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    // ---------------------------------------------------------------- §7

    fn a_scream(&mut self, actor: MobjId) {
        let ty = self.mobjs[actor].ty;
        let ds = self.info.mobjinfo[ty].deathsound;
        if ds == 0 {
            return;
        }
        let p1 = sfx("podth1");
        let b1 = sfx("bgdth1");
        let sound = if ds == p1 || ds == sfx("podth2") || ds == sfx("podth3") {
            p1 + self.p_random() % 3
        } else if ds == b1 || ds == sfx("bgdth2") {
            b1 + self.p_random() % 2
        } else {
            ds
        };
        if ty == MT_SPIDER || ty == MT_CYBORG {
            self.start_sound(None, sound);
        } else {
            self.start_sound(Some(actor), sound);
        }
    }

    fn other_of_type_alive(&self, mo: MobjId) -> bool {
        let ty = self.mobjs[mo].ty;
        for t in &self.thinkers {
            if let super::defs::Thinker::Mobj(id) = t {
                let m = &self.mobjs[*id];
                if *id != mo && !m.removed && m.ty == ty && m.health > 0 {
                    return true;
                }
            }
        }
        false
    }

    /// §7.1 and chapter 16 §16.5.2.
    fn a_boss_death(&mut self, mo: MobjId) {
        let ty = self.mobjs[mo].ty;
        let (ep, map) = (self.gameepisode, self.gamemap);
        if self.mode == GameMode::Commercial {
            if map != 7 || (ty != MT_FATSO && ty != MT_BABY) {
                return;
            }
        } else if self.version < GameVersion::Ultimate {
            if map != 8 {
                return;
            }
            if ty == MT_BRUISER && ep != 1 {
                return;
            }
        } else {
            match ep {
                1 => {
                    if map != 8 || ty != MT_BRUISER {
                        return;
                    }
                }
                2 => {
                    if map != 8 || ty != MT_CYBORG {
                        return;
                    }
                }
                3 => {
                    if map != 8 || ty != MT_SPIDER {
                        return;
                    }
                }
                4 => match map {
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
                    if map != 8 {
                        return;
                    }
                }
            }
        }
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        if self.other_of_type_alive(mo) {
            return;
        }
        if self.mode == GameMode::Commercial {
            if map == 7 {
                if ty == MT_FATSO {
                    self.ev_do_floor(None, 666, floor::LOWER_FLOOR_TO_LOWEST);
                    return;
                }
                if ty == MT_BABY {
                    self.ev_do_floor(None, 667, floor::RAISE_TO_TEXTURE);
                    return;
                }
            }
        } else {
            match ep {
                1 => {
                    self.ev_do_floor(None, 666, floor::LOWER_FLOOR_TO_LOWEST);
                    return;
                }
                4 => match map {
                    6 => {
                        self.ev_do_door(None, 666, door::BLAZE_OPEN);
                        return;
                    }
                    8 => {
                        self.ev_do_floor(None, 666, floor::LOWER_FLOOR_TO_LOWEST);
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
        if self.other_of_type_alive(mo) {
            return;
        }
        self.ev_do_door(None, 666, door::OPEN);
    }

    // ---------------------------------------------------------------- §8

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for t in &self.thinkers {
            if let super::defs::Thinker::Mobj(id) = t {
                if !self.mobjs[*id].removed && self.mobjs[*id].ty == MT_BOSSTARGET {
                    self.braintargets.push(*id);
                }
            }
        }
        self.start_sound(None, sfx("bossit"));
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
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
        self.start_sound(None, sfx("bosdth"));
    }

    fn a_brain_explode(&mut self, mo: MobjId) {
        let x = self.mobjs[mo].x.wrapping_add(self.p_subrandom().wrapping_mul(2048));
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
        let newmobj = self.spawn_missile(mo, Some(targ), MT_SPAWNSHOT);
        self.mobjs[newmobj].target = Some(targ);
        let momy = self.mobjs[newmobj].momy;
        let tics = self.info.states[self.mobjs[newmobj].state as usize].tics;
        let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y);
        self.mobjs[newmobj].reactiontime = if momy != 0 && tics != 0 { (dy / momy) / tics } else { 0 };
        self.start_sound(None, sfx("bospit"));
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
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.start_sound(Some(fog), sfx("telept"));
        let r = self.p_random();
        let ty_ = if r < 50 {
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
        let newmobj = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(newmobj, true) {
            let st = self.info.mobjinfo[ty_].seestate;
            self.set_mobj_state(newmobj, st);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    /// Chapter 07 §3.7: the BFG shot's rays (an object action of the shot).
    fn a_bfg_rays(&mut self, mo: MobjId) {
        let shooter = self.mobjs[mo].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(shooter, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.ms.linetarget else { continue };
            let (x, y, z, h) = {
                let m = &self.mobjs[lt];
                (m.x, m.y, m.z, m.height)
            };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, shooter, shooter, damage);
        }
    }
}
