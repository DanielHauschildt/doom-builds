// Monsters (chapter 06) and the dispatch of object actions.
use crate::defs::*;
use crate::fixed::*;
use crate::game::{Game, Version};
use crate::map::MAPBLOCKSIZE;
use crate::tables::{mf, mt, sfx, Action};

const DI_NODIR: i32 = 8;
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const FATSPREAD: Angle = ANG90 / 8;
const TRACEANGLE: Angle = 0x0c00_0000;
const SKULLSPEED: Fixed = 20 * FRACUNIT;
pub const S_VILE_HEAL1: usize = 266;
pub const S_BRAINEXPLODE1: usize = 799;

impl Game {
    pub fn mobj_action(&mut self, id: MobjId, a: Action) {
        let _prof = crate::prof::Scope::new(8);
        match a {
            Action::LookForATarget => self.a_look(id),
            Action::Chase => self.a_chase(id),
            Action::ChaseWithHoofStep => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::HOOF);
                self.a_chase(id)
            }
            Action::ChaseWithMetalStep => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::METAL);
                self.a_chase(id)
            }
            Action::ChaseWithArachnotronStep => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::BSPWLK);
                self.a_chase(id)
            }
            Action::FaceTarget => self.a_face_target(id),
            Action::ZombiemanShot => self.a_pos_attack(id),
            Action::ShotgunGuyShot => self.a_spos_attack(id),
            Action::ChaingunnerShot => self.a_cpos_attack(id),
            Action::ChaingunnerKeepsFiring => self.a_refire(id, 40),
            Action::MastermindKeepsFiring => self.a_refire(id, 10),
            Action::ImpAttack => self.a_troop_attack(id),
            Action::DemonBite => self.a_sarg_attack(id),
            Action::CacodemonAttack => self.a_head_attack(id),
            Action::BaronAttack => self.a_bruis_attack(id),
            Action::CyberdemonRocket => {
                if self.mo(id).target != NONE {
                    self.a_face_target(id);
                    let t = self.mo(id).target;
                    self.spawn_missile(id, t, mt::ROCKET);
                }
            }
            Action::ArachnotronShot => {
                if self.mo(id).target != NONE {
                    self.a_face_target(id);
                    let t = self.mo(id).target;
                    self.spawn_missile(id, t, mt::ARACHNOTRON_SHOT);
                }
            }
            Action::RevenantSwing => {
                if self.mo(id).target != NONE {
                    self.a_face_target(id);
                    self.start_sound(SoundOrigin::Mobj(id), sfx::SKESWG);
                }
            }
            Action::RevenantPunch => self.a_skel_fist(id),
            Action::RevenantLaunch => self.a_skel_missile(id),
            Action::Homing => self.a_tracer(id),
            Action::MancubusReady => {
                self.a_face_target(id);
                self.start_sound(SoundOrigin::Mobj(id), sfx::MANATK);
            }
            Action::MancubusVolley1 => self.a_fat_attack(id, 1),
            Action::MancubusVolley2 => self.a_fat_attack(id, 2),
            Action::MancubusVolley3 => self.a_fat_attack(id, 3),
            Action::ArchVileChase => self.a_vile_chase(id),
            Action::ArchVileStart => self.start_sound(SoundOrigin::Mobj(id), sfx::VILATK),
            Action::ArchVileMark => self.a_vile_target(id),
            Action::ArchVileBlast => self.a_vile_attack(id),
            Action::FireFollows => self.a_fire(id),
            Action::FireFollowsWithCrackle => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::FLAME);
                self.a_fire(id)
            }
            Action::FireStarts => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::FLAMST);
                self.a_fire(id)
            }
            Action::LostSoulCharge => self.a_skull_attack(id),
            Action::PainElementalAttack => {
                if self.mo(id).target != NONE {
                    self.a_face_target(id);
                    let a = self.mo(id).angle;
                    self.a_pain_shoot_skull(id, a);
                }
            }
            Action::PainElementalDeath => {
                self.mo_mut(id).flags &= !mf::SOLID;
                let a = self.mo(id).angle;
                self.a_pain_shoot_skull(id, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(id, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(id, a.wrapping_add(ANG270));
            }
            Action::PainSound => {
                let s = self.mobjinfo[self.mo(id).type_].painsound;
                if s != 0 {
                    self.start_sound(SoundOrigin::Mobj(id), s);
                }
            }
            Action::BecomePassable => self.mo_mut(id).flags &= !mf::SOLID,
            Action::DeathCry => self.a_scream(id),
            Action::GibSound => self.start_sound(SoundOrigin::Mobj(id), sfx::SLOP),
            Action::PlayerDeathCry => {
                let s = if self.commercial && self.mo(id).health < -50 { sfx::PDIEHI } else { sfx::PLDETH };
                self.start_sound(SoundOrigin::Mobj(id), s);
            }
            Action::Explode => {
                let t = self.mo(id).target;
                self.radius_attack(id, t, 128);
            }
            Action::LastBoss => self.a_boss_death(id),
            Action::LastKeen => self.a_keen_die(id),
            Action::IconWakes => self.a_brain_awake(),
            Action::IconPain => self.start_sound(SoundOrigin::None, sfx::BOSPN),
            Action::IconDeathExplosions => self.a_brain_scream(id),
            Action::IconExplosionAgain => self.a_brain_explode(id),
            Action::IconEndsLevel => self.exit_level(),
            Action::SpitCube => self.a_brain_spit(id),
            Action::CubeFlies => self.a_spawn_fly(id),
            Action::CubeFliesWithSound => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::BOSCUB);
                self.a_spawn_fly(id)
            }
            Action::BFGRays => self.a_bfg_spray(id),
            // weapon actions don't run on objects
            _ => {}
        }
    }

    // ---------------- noise (chapter 06 §1) ----------------

    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.soundtarget_cur = target;
        self.validcount += 1;
        let sec = self.subsectors[self.mo(emitter).subsector].sector;
        self.recursive_sound(sec, 0);
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        {
            let vc = self.validcount;
            let st = self.soundtarget_cur;
            let s = &mut self.sectors[sec];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let n = self.sectors[sec].linecount;
        for i in 0..n {
            let li = self.sector_line(sec, i);
            let check = &self.lines[li];
            if check.flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.line_opening(li);
            if self.openrange <= 0 {
                continue;
            }
            let check = &self.lines[li];
            let s0 = self.sides[check.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.sides[check.sidenum[1] as usize].sector } else { s0 };
            if check.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    // ---------------- reach (chapter 06 §3) ----------------

    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let target = self.mo(actor).target;
        if target == NONE {
            return false;
        }
        let a = self.mo(actor);
        let t = self.mo(target);
        let dist = approx_distance(t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[t.type_].radius {
            return false;
        }
        self.check_sight(actor, target)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let _prof = crate::prof::Scope::new(24);
        let target = self.mo(actor).target;
        if !self.check_sight(actor, target) {
            return false;
        }
        if self.mo(actor).flags & mf::JUST_HURT != 0 {
            self.mo_mut(actor).flags &= !mf::JUST_HURT;
            return true;
        }
        let a = self.mo(actor);
        if a.reactiontime != 0 {
            return false;
        }
        let t = self.mo(target);
        let mut dist = approx_distance(a.x.wrapping_sub(t.x), a.y.wrapping_sub(t.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.type_].meleestate == 0 {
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
        if self.p_random() < dist {
            return false;
        }
        true
    }

    // ---------------- walking (chapter 06 §4) ----------------

    fn p_move(&mut self, actor: MobjId) -> bool {
        let _prof = crate::prof::Scope::new(25);
        let md = self.mo(actor).movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            crate::fatal("Weird actor->movedir!");
        }
        let a = self.mo(actor);
        let speed = self.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            let a = self.mo(actor);
            if a.flags & mf::FLOATS != 0 && self.floatok {
                let fz = self.tmfloorz;
                let a = self.mo_mut(actor);
                if a.z < fz {
                    a.z = a.z.wrapping_add(FLOATSPEED);
                } else {
                    a.z = a.z.wrapping_sub(FLOATSPEED);
                }
                a.flags |= mf::ADJUSTING_HEIGHT;
                return true;
            }
            if self.numspechit <= 0 {
                return false;
            }
            self.mo_mut(actor).movedir = DI_NODIR;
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
        } else {
            self.mo_mut(actor).flags &= !mf::ADJUSTING_HEIGHT;
        }
        let a = self.mo_mut(actor);
        if a.flags & mf::FLOATS == 0 {
            a.z = a.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        let _prof = crate::prof::Scope::new(26);
        if !self.p_move(actor) {
            return false;
        }
        let r = self.p_random() & 15;
        self.mo_mut(actor).movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let _prof = crate::prof::Scope::new(27);
        let target = self.mo(actor).target;
        if target == NONE {
            crate::fatal("P_NewChaseDir: called with no target");
        }
        let olddir = self.mo(actor).movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let (deltax, deltay) = {
            let a = self.mo(actor);
            let t = self.mo(target);
            (t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y))
        };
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
            let md = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mo_mut(actor).movedir = md;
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
            self.mo_mut(actor).movedir = d[1];
            if self.try_walk(actor) {
                return;
            }
        }
        if d[2] != DI_NODIR {
            self.mo_mut(actor).movedir = d[2];
            if self.try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mo_mut(actor).movedir = olddir;
            if self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mo_mut(actor).movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mo_mut(actor).movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mo_mut(actor).movedir = turnaround;
            if self.try_walk(actor) {
                return;
            }
        }
        self.mo_mut(actor).movedir = DI_NODIR;
    }

    /// Chapter 06 §2.1.
    pub fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let _prof = crate::prof::Scope::new(28);
        let mut c = 0;
        let stop = (self.mo(actor).lastlook - 1) & 3;
        loop {
            let ll = self.mo(actor).lastlook;
            let cont = 'body: {
                if !self.playeringame[(ll & 3) as usize] {
                    break 'body true;
                }
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop {
                    return false;
                }
                let p = (ll & 3) as usize;
                if self.players[p].health <= 0 {
                    break 'body true;
                }
                let pmo = self.players[p].mo;
                if pmo == NONE || !self.check_sight(actor, pmo) {
                    break 'body true;
                }
                if !allaround {
                    let a = self.mo(actor);
                    let pm = self.mo(pmo);
                    let an = point_to_angle2(a.x, a.y, pm.x, pm.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 {
                        let dist = approx_distance(pm.x.wrapping_sub(a.x), pm.y.wrapping_sub(a.y));
                        if dist > MELEERANGE {
                            break 'body true;
                        }
                    }
                }
                self.mo_mut(actor).target = pmo;
                return true;
            };
            let _ = cont;
            let m = self.mo_mut(actor);
            m.lastlook = (m.lastlook + 1) & 3;
        }
    }

    fn a_look(&mut self, actor: MobjId) {
        let _prof = crate::prof::Scope::new(29);
        self.mo_mut(actor).threshold = 0;
        let sec = self.subsectors[self.mo(actor).subsector].sector;
        let targ = self.sectors[sec].soundtarget;
        let mut see = false;
        if targ != NONE && self.mo(targ).flags & mf::SHOOTABLE != 0 {
            self.mo_mut(actor).target = targ;
            if self.mo(actor).flags & mf::AMBUSH != 0 {
                if self.check_sight(actor, targ) {
                    see = true;
                }
            } else {
                see = true;
            }
        }
        if !see && !self.look_for_players(actor, false) {
            return;
        }
        let info = self.mobjinfo[self.mo(actor).type_];
        if info.seesound != 0 {
            let sound = match info.seesound {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + self.p_random() % 3,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + self.p_random() % 2,
                s => s,
            };
            let ty = self.mo(actor).type_;
            if ty == mt::SPIDER_MASTERMIND || ty == mt::CYBERDEMON {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    fn a_chase(&mut self, actor: MobjId) {
        let _prof = crate::prof::Scope::new(30);
        {
            let a = self.mo_mut(actor);
            if a.reactiontime != 0 {
                a.reactiontime -= 1;
            }
        }
        if self.mo(actor).threshold != 0 {
            let t = self.mo(actor).target;
            if t == NONE || self.mo(t).health <= 0 {
                self.mo_mut(actor).threshold = 0;
            } else {
                self.mo_mut(actor).threshold -= 1;
            }
        }
        {
            let a = self.mo_mut(actor);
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
        let target = self.mo(actor).target;
        if target == NONE || self.mo(target).flags & mf::SHOOTABLE == 0 {
            if self.look_for_players(actor, true) {
                return;
            }
            let ss = self.mobjinfo[self.mo(actor).type_].spawnstate;
            self.set_mobj_state(actor, ss);
            return;
        }
        if self.mo(actor).flags & mf::JUST_ATTACKED != 0 {
            self.mo_mut(actor).flags &= !mf::JUST_ATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        let info = self.mobjinfo[self.mo(actor).type_];
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound(SoundOrigin::Mobj(actor), info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.fastparm && self.mo(actor).movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate);
                self.mo_mut(actor).flags |= mf::JUST_ATTACKED;
                return;
            }
        }
        if self.netgame && self.mo(actor).threshold == 0 {
            let t = self.mo(actor).target;
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) {
                return;
            }
        }
        let mc = {
            let a = self.mo_mut(actor);
            a.movecount -= 1;
            a.movecount
        };
        if mc < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(SoundOrigin::Mobj(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let t = self.mo(actor).target;
        if t == NONE {
            return;
        }
        let (tx, ty, tflags) = {
            let tt = self.mo(t);
            (tt.x, tt.y, tt.flags)
        };
        let a = self.mo_mut(actor);
        a.flags &= !mf::AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tflags & mf::SHADOWED != 0 {
            let r = self.p_subrandom();
            let a = self.mo_mut(actor);
            a.angle = a.angle.wrapping_add((r << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound(SoundOrigin::Mobj(actor), sfx::PISTOL);
        angle = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 {
            let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let t = self.mo(actor).target;
        if t == NONE || self.mo(t).health <= 0 || !self.check_sight(actor, t) {
            let ss = self.mobjinfo[self.mo(actor).type_].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn a_troop_attack(&mut self, actor: MobjId) {
        let t = self.mo(actor).target;
        if t == NONE {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), sfx::CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            let t = self.mo(actor).target;
            self.damage_mobj(t, actor, actor, damage);
            return;
        }
        let t = self.mo(actor).target;
        self.spawn_missile(actor, t, mt::IMP_SHOT);
    }

    fn a_sarg_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 4;
            let t = self.mo(actor).target;
            self.damage_mobj(t, actor, actor, damage);
        }
    }

    fn a_head_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            let t = self.mo(actor).target;
            self.damage_mobj(t, actor, actor, damage);
            return;
        }
        let t = self.mo(actor).target;
        self.spawn_missile(actor, t, mt::CACODEMON_SHOT);
    }

    fn a_bruis_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), sfx::CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            let t = self.mo(actor).target;
            self.damage_mobj(t, actor, actor, damage);
            return;
        }
        let t = self.mo(actor).target;
        self.spawn_missile(actor, t, mt::BARON_SHOT);
    }

    fn a_skel_fist(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.start_sound(SoundOrigin::Mobj(actor), sfx::SKEPCH);
            let t = self.mo(actor).target;
            self.damage_mobj(t, actor, actor, damage);
        }
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        if self.mo(actor).target == NONE {
            return;
        }
        self.a_face_target(actor);
        self.mo_mut(actor).z += 16 * FRACUNIT;
        let t = self.mo(actor).target;
        let mo = self.spawn_missile(actor, t, mt::REVENANT_MISSILE);
        self.mo_mut(actor).z -= 16 * FRACUNIT;
        let m = self.mo_mut(mo);
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = t;
    }

    fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, momx, momy) = {
            let a = self.mo(actor);
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, mt::SMOKE);
        let r = self.p_random() & 3;
        {
            let t = self.mo_mut(th);
            t.momz = FRACUNIT;
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        let dest = self.mo(actor).tracer;
        if dest == NONE || self.mo(dest).health <= 0 {
            return;
        }
        let (dx, dy, dz) = {
            let d = self.mo(dest);
            (d.x, d.y, d.z)
        };
        let speed = self.mobjinfo[self.mo(actor).type_].speed;
        let a = self.mo_mut(actor);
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
        let dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        let mut dist = dist / speed;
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

    fn a_fat_attack(&mut self, actor: MobjId, volley: i32) {
        self.a_face_target(actor);
        let t = self.mo(actor).target;
        let speed = self.mobjinfo[mt::MANCUBUS_SHOT].speed;
        let turn = |g: &mut Game, mo: MobjId, d: Angle| {
            let m = g.mo_mut(mo);
            m.angle = m.angle.wrapping_add(d);
            let an = fine(m.angle);
            m.momx = fixed_mul(speed, finecosine(an));
            m.momy = fixed_mul(speed, finesine(an));
        };
        match volley {
            1 => {
                let a = self.mo_mut(actor);
                a.angle = a.angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                turn(self, mo, FATSPREAD);
            }
            2 => {
                let a = self.mo_mut(actor);
                a.angle = a.angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                turn(self, mo, (FATSPREAD * 2).wrapping_neg());
            }
            _ => {
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                turn(self, mo, (FATSPREAD / 2).wrapping_neg());
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                turn(self, mo, FATSPREAD / 2);
            }
        }
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let md = self.mo(actor).movedir;
        if md != DI_NODIR && (0..8).contains(&md) {
            let (ax, ay, at) = {
                let a = self.mo(actor);
                (a.x, a.y, a.type_)
            };
            let speed = self.mobjinfo[at].speed;
            self.viletryx = ax.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = ay.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let xl = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let _ = MAPBLOCKSIZE;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight {
                        continue;
                    }
                    let ci = (by * self.bmapwidth + bx) as usize;
                    if ci >= self.blocklinks.len() {
                        continue;
                    }
                    let mut m = self.blocklinks[ci];
                    while m != NONE {
                        if self.pit_vile_check(m) {
                            // got one
                            let corpse = self.corpsehit;
                            let temp = self.mo(actor).target;
                            self.mo_mut(actor).target = corpse;
                            self.a_face_target(actor);
                            self.mo_mut(actor).target = temp;
                            self.set_mobj_state(actor, S_VILE_HEAL1);
                            self.start_sound(SoundOrigin::Mobj(corpse), sfx::SLOP);
                            let info = self.mobjinfo[self.mo(corpse).type_];
                            self.set_mobj_state(corpse, info.raisestate);
                            let c = self.mo_mut(corpse);
                            c.height <<= 2;
                            c.flags = info.flags;
                            c.health = info.spawnhealth;
                            c.target = NONE;
                            return;
                        }
                        m = self.mobjs[m as usize].bnext;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    /// Returns true when a corpse that fits was found.
    fn pit_vile_check(&mut self, thing: MobjId) -> bool {
        let t = self.mo(thing);
        if t.flags & mf::CORPSE == 0 {
            return false;
        }
        if t.tics != -1 {
            return false;
        }
        let info = self.mobjinfo[t.type_];
        if info.raisestate == 0 {
            return false;
        }
        let maxdist = info.radius.wrapping_add(self.mobjinfo[mt::ARCH_VILE].radius);
        if t.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist {
            return false;
        }
        self.corpsehit = thing;
        let (x, y) = {
            let c = self.mo_mut(thing);
            c.momx = 0;
            c.momy = 0;
            c.height <<= 2;
            (c.x, c.y)
        };
        let check = self.check_position(thing, x, y);
        self.mo_mut(thing).height >>= 2;
        check
    }

    fn a_fire(&mut self, actor: MobjId) {
        let dest = self.mo(actor).tracer;
        if dest == NONE {
            return;
        }
        let vile = self.mo(actor).target;
        if vile == NONE || !self.check_sight(vile, dest) {
            return;
        }
        let (dx, dy, dz, dangle) = {
            let d = self.mo(dest);
            (d.x, d.y, d.z, d.angle)
        };
        let an = fine(dangle);
        self.unset_thing_position(actor);
        {
            let a = self.mo_mut(actor);
            a.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
            a.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
            a.z = dz;
        }
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        let t = self.mo(actor).target;
        if t == NONE {
            return;
        }
        self.a_face_target(actor);
        let (tx, tz) = {
            let tt = self.mo(t);
            (tt.x, tt.z)
        };
        let fog = self.spawn_mobj(tx, tx, tz, mt::ARCH_VILE_FIRE);
        self.mo_mut(actor).tracer = fog;
        let f = self.mo_mut(fog);
        f.target = actor;
        f.tracer = t;
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let t = self.mo(actor).target;
        if t == NONE {
            return;
        }
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::BAREXP);
        self.damage_mobj(t, actor, actor, 20);
        let mass = self.mobjinfo[self.mo(t).type_].mass;
        self.mo_mut(t).momz = if mass != 0 { (1000 * FRACUNIT) / mass } else { 0 };
        let an = fine(self.mo(actor).angle);
        let fire = self.mo(actor).tracer;
        if fire == NONE {
            return;
        }
        let (tx, ty) = {
            let tt = self.mo(t);
            (tt.x, tt.y)
        };
        {
            let f = self.mo_mut(fire);
            f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
            f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        }
        self.radius_attack(fire, actor, 70);
    }

    fn a_skull_attack(&mut self, actor: MobjId) {
        let dest = self.mo(actor).target;
        if dest == NONE {
            return;
        }
        self.mo_mut(actor).flags |= mf::CHARGING;
        let s = self.mobjinfo[self.mo(actor).type_].attacksound;
        self.start_sound(SoundOrigin::Mobj(actor), s);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = {
            let d = self.mo(dest);
            (d.x, d.y, d.z, d.height)
        };
        let a = self.mo_mut(actor);
        let an = fine(a.angle);
        a.momx = fixed_mul(SKULLSPEED, finecosine(an));
        a.momy = fixed_mul(SKULLSPEED, finesine(an));
        let dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        let mut dist = dist / SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if t.kind == ThinkerKind::Mobj {
                let m = &self.mobjs[t.idx as usize];
                if !m.removed && m.type_ == mt::LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT
            + 3 * (self.mobjinfo[self.mo(actor).type_].radius + self.mobjinfo[mt::LOST_SOUL].radius) / 2;
        let (x, y, z) = {
            let a = self.mo(actor);
            (
                a.x.wrapping_add(fixed_mul(prestep, finecosine(an))),
                a.y.wrapping_add(fixed_mul(prestep, finesine(an))),
                a.z.wrapping_add(8 * FRACUNIT),
            )
        };
        let newmobj = self.spawn_mobj(x, y, z, mt::LOST_SOUL);
        let (nx, ny) = {
            let n = self.mo(newmobj);
            (n.x, n.y)
        };
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, actor, actor, 10000);
            return;
        }
        let t = self.mo(actor).target;
        self.mo_mut(newmobj).target = t;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: MobjId) {
        let ds = self.mobjinfo[self.mo(actor).type_].deathsound;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + self.p_random() % 3,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + self.p_random() % 2,
            s => s,
        };
        let ty = self.mo(actor).type_;
        if ty == mt::SPIDER_MASTERMIND || ty == mt::CYBERDEMON {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(actor), sound);
        }
    }

    fn others_alive(&self, mo: MobjId) -> bool {
        let ty = self.mo(mo).type_;
        for t in self.thinkers.iter() {
            if t.kind != ThinkerKind::Mobj {
                continue;
            }
            let id = t.idx;
            let m = &self.mobjs[id as usize];
            if m.removed {
                continue;
            }
            if id != mo && m.type_ == ty && m.health > 0 {
                return true;
            }
        }
        false
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let ty = self.mo(mo).type_;
        if self.commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != mt::MANCUBUS && ty != mt::ARACHNOTRON {
                return;
            }
        } else if self.version >= Version::Ultimate {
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
        let mut alive = false;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].health > 0 {
                alive = true;
                break;
            }
        }
        if !alive {
            return;
        }
        if self.others_alive(mo) {
            return;
        }
        if self.commercial {
            if self.gamemap == 7 {
                if ty == mt::MANCUBUS {
                    self.ev_do_floor_tag(666, 1);
                    return;
                }
                if ty == mt::ARACHNOTRON {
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

    fn a_keen_die(&mut self, mo: MobjId) {
        self.mo_mut(mo).flags &= !mf::SOLID;
        if self.others_alive(mo) {
            return;
        }
        self.ev_do_door_tag(666, 3);
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for i in 0..self.thinkers.len() {
            let t = self.thinkers[i];
            if t.kind != ThinkerKind::Mobj {
                continue;
            }
            let m = &self.mobjs[t.idx as usize];
            if !m.removed && m.type_ == mt::CUBE_TARGET {
                self.braintargets.push(t.idx);
            }
        }
        self.start_sound(SoundOrigin::None, sfx::BOSSIT);
    }

    fn a_brain_scream(&mut self, mo: MobjId) {
        let (mx, my) = {
            let m = self.mo(mo);
            (m.x, m.y)
        };
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            let z = 128 + self.p_random() * 2 * FRACUNIT;
            let th = self.spawn_mobj(x, y, z, mt::ROCKET);
            let r = self.p_random() * 512;
            self.mo_mut(th).momz = r;
            self.set_mobj_state(th, S_BRAINEXPLODE1);
            let r = self.p_random() & 7;
            let t = self.mo_mut(th);
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(SoundOrigin::None, sfx::BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: MobjId) {
        let (mx, my) = {
            let m = self.mo(mo);
            (m.x, m.y)
        };
        let x = mx.wrapping_add(self.p_subrandom().wrapping_mul(2048));
        let y = my;
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        let r = self.p_random() * 512;
        self.mo_mut(th).momz = r;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let t = self.mo_mut(th);
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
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
        let newmobj = self.spawn_missile(mo, targ, mt::SPAWN_CUBE);
        self.mo_mut(newmobj).target = targ;
        let ty = self.mo(targ).y;
        let my = self.mo(mo).y;
        let n = self.mo(newmobj);
        let tics = self.states[n.state].tics;
        let rt = if n.momy != 0 && tics != 0 { (ty.wrapping_sub(my) / n.momy) / tics } else { 0 };
        self.mo_mut(newmobj).reactiontime = rt;
        self.start_sound(SoundOrigin::None, sfx::BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: MobjId) {
        {
            let m = self.mo_mut(mo);
            m.reactiontime -= 1;
            if m.reactiontime != 0 {
                return;
            }
        }
        let targ = self.mo(mo).target;
        let (tx, ty, tz) = if targ != NONE {
            let t = self.mo(targ);
            (t.x, t.y, t.z)
        } else {
            (0, 0, 0)
        };
        let fog = self.spawn_mobj(tx, ty, tz, mt::SPAWN_FIRE);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let r = self.p_random();
        let type_ = if r < 50 {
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
        let newmobj = self.spawn_mobj(tx, ty, tz, type_);
        if self.look_for_players(newmobj, true) {
            let ss = self.mobjinfo[type_].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = {
            let n = self.mo(newmobj);
            (n.x, n.y)
        };
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }
}
