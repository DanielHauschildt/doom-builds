//! Monster behavior (chapter 06).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

impl Game {
    pub fn call_mobj_action(&mut self, a: A, mo: usize) {
        match a {
            A::LookForATarget => self.a_look(mo),
            A::Chase => self.a_chase(mo),
            A::ChaseWithHoofStep => { self.start_sound(SoundOrigin::Mobj(mo), SFX_HOOF); self.a_chase(mo) }
            A::ChaseWithMetalStep => { self.start_sound(SoundOrigin::Mobj(mo), SFX_METAL); self.a_chase(mo) }
            A::ChaseWithArachnotronStep => { self.start_sound(SoundOrigin::Mobj(mo), SFX_BSPWLK); self.a_chase(mo) }
            A::FaceTarget => self.a_face_target(mo),
            A::ZombiemanShot => self.a_pos_attack(mo),
            A::ShotgunGuyShot => self.a_spos_attack(mo, 3),
            A::ChaingunnerShot => self.a_spos_attack(mo, 1),
            A::ChaingunnerKeepsFiring => self.a_refire(mo, 40),
            A::MastermindKeepsFiring => self.a_refire(mo, 10),
            A::ImpAttack => self.a_troop_attack(mo),
            A::DemonBite => self.a_sarg_attack(mo),
            A::CacodemonAttack => self.a_head_attack(mo),
            A::BaronAttack => self.a_bruis_attack(mo),
            A::CyberdemonRocket => self.a_simple_missile(mo, MT_ROCKET),
            A::ArachnotronShot => self.a_simple_missile(mo, MT_ARACHNOTRON_SHOT),
            A::RevenantSwing => {
                if self.mobjs[mo].target.is_none() { return; }
                self.a_face_target(mo);
                self.start_sound(SoundOrigin::Mobj(mo), SFX_SKESWG);
            }
            A::RevenantPunch => self.a_skel_fist(mo),
            A::RevenantLaunch => self.a_skel_missile(mo),
            A::Homing => self.a_tracer(mo),
            A::MancubusReady => {
                self.a_face_target(mo);
                self.start_sound(SoundOrigin::Mobj(mo), SFX_MANATK);
            }
            A::MancubusVolley1 => self.a_fat_attack(mo, 1),
            A::MancubusVolley2 => self.a_fat_attack(mo, 2),
            A::MancubusVolley3 => self.a_fat_attack(mo, 3),
            A::ArchVileChase => self.a_vile_chase(mo),
            A::ArchVileStart => self.start_sound(SoundOrigin::Mobj(mo), SFX_VILATK),
            A::ArchVileMark => self.a_vile_target(mo),
            A::ArchVileBlast => self.a_vile_attack(mo),
            A::FireFollows => self.a_fire(mo),
            A::FireFollowsWithCrackle => { self.start_sound(SoundOrigin::Mobj(mo), SFX_FLAME); self.a_fire(mo) }
            A::FireStarts => { self.start_sound(SoundOrigin::Mobj(mo), SFX_FLAMST); self.a_fire(mo) }
            A::LostSoulCharge => self.a_skull_attack(mo),
            A::PainElementalAttack => {
                if self.mobjs[mo].target.is_none() { return; }
                self.a_face_target(mo);
                let a = self.mobjs[mo].angle;
                self.a_pain_shoot_skull(mo, a);
            }
            A::PainElementalDeath => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let a = self.mobjs[mo].angle;
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG270));
            }
            A::PainSound => {
                let ps = self.mobjinfo[self.mobjs[mo].type_ as usize].painsound;
                if ps != 0 { self.start_sound(SoundOrigin::Mobj(mo), ps); }
            }
            A::BecomePassable => self.mobjs[mo].flags &= !MF_SOLID,
            A::DeathCry => self.a_scream(mo),
            A::GibSound => self.start_sound(SoundOrigin::Mobj(mo), SFX_SLOP),
            A::PlayerDeathCry => {
                let s = if self.is_doom2() && self.mobjs[mo].health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.start_sound(SoundOrigin::Mobj(mo), s);
            }
            A::Explode => {
                let t = self.mobjs[mo].target;
                self.radius_attack(mo, t, 128);
            }
            A::LastBoss => self.a_boss_death(mo),
            A::LastKeen => self.a_keen_die(mo),
            A::IconWakes => self.a_brain_awake(),
            A::IconPain => self.start_sound(SoundOrigin::None, SFX_BOSPN),
            A::IconDeathExplosions => self.a_brain_scream(mo),
            A::IconEndsLevel => self.exit_level(),
            A::IconExplosionAgain => self.a_brain_explode(mo),
            A::SpitCube => self.a_brain_spit(mo),
            A::CubeFlies => self.a_spawn_fly(mo),
            A::CubeFliesWithSound => { self.start_sound(SoundOrigin::Mobj(mo), SFX_BOSCUB); self.a_spawn_fly(mo) }
            A::BFGRays => self.a_bfg_spray(mo),
            _ => {}
        }
    }

    /// Noise spreading (06 §1). Doesn't touch the last opening.
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 { return; }
        }
        let st = self.soundtarget;
        let vc = self.validcount;
        let s = &mut self.sectors[sec];
        s.validcount = vc;
        s.soundtraversed = soundblocks + 1;
        s.soundtarget = st;
        let (start, count) = (s.lines_start, s.linecount);
        for i in 0..count {
            let li = self.linebuffer[start + i];
            let l = &self.lines[li];
            if l.flags & ML_TWOSIDED == 0 { continue; }
            if l.sidenum[1] == -1 { continue; }
            let f = &self.sectors[l.frontsector];
            let b = &self.sectors[l.backsector.unwrap()];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 { continue; }
            let s0 = self.sides[l.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.sides[l.sidenum[1] as usize].sector } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 { self.recursive_sound(other, 1); }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.sector_of(emitter);
        self.recursive_sound(sec, 0);
    }

    fn check_melee_range(&mut self, actor: usize) -> bool {
        let pl = match self.mobjs[actor].target { Some(t) => t, None => return false };
        let a = &self.mobjs[actor];
        let p = &self.mobjs[pl];
        let dist = aprox_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        let range = if self.version <= GameVersion::V1_2 { MELEERANGE } else { MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.type_ as usize].radius };
        if dist >= range { return false; }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: usize) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) { return false; }
        if self.mobjs[actor].flags & MF_JUST_HURT != 0 {
            self.mobjs[actor].flags &= !MF_JUST_HURT;
            return true;
        }
        if self.mobjs[actor].reactiontime != 0 { return false; }
        let a = &self.mobjs[actor];
        let tm = &self.mobjs[t];
        let mut dist = aprox_distance(a.x.wrapping_sub(tm.x), a.y.wrapping_sub(tm.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.type_ as usize].meleestate == 0 { dist = dist.wrapping_sub(128 * FRACUNIT); }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_ARCH_VILE && dist > 14 * 64 { return false; }
        if ty == MT_REVENANT {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND || ty == MT_LOST_SOUL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if ty == MT_CYBERDEMON && dist > 160 { dist = 160; }
        if self.p_random() < dist { return false; }
        true
    }

    fn p_move(&mut self, actor: usize) -> bool {
        let md = self.mobjs[actor].movedir;
        if md == DI_NODIR { return false; }
        if !(0..8).contains(&md) { fatal("Weird actor->movedir!"); }
        let speed = self.mobjinfo[self.mobjs[actor].type_ as usize].speed;
        let tryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOATS != 0 && self.floatok {
                let m = &mut self.mobjs[actor];
                if m.z < self.tmfloorz { m.z += FLOATSPEED; } else { m.z -= FLOATSPEED; }
                m.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.numspechit <= 0 { return false; }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 { break; }
                let ld = self.spechit[self.numspechit as usize];
                if self.use_special_line(actor, ld, 0) { good = true; }
            }
            if self.numspechit < -1 { self.numspechit = -1; }
            return good;
        } else {
            self.mobjs[actor].flags &= !MF_ADJUSTING_HEIGHT;
        }
        if self.mobjs[actor].flags & MF_FLOATS == 0 {
            self.mobjs[actor].z = self.mobjs[actor].floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: usize) -> bool {
        if !self.p_move(actor) { return false; }
        self.mobjs[actor].movecount = self.p_random() & 15;
        true
    }

    fn new_chase_dir(&mut self, actor: usize) {
        let target = match self.mobjs[actor].target { Some(t) => t, None => fatal("P_NewChaseDir: called with no target") };
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[target].x.wrapping_sub(self.mobjs[actor].x);
        let deltay = self.mobjs[target].y.wrapping_sub(self.mobjs[actor].y);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT { 0 } else if deltax < -10 * FRACUNIT { 4 } else { DI_NODIR };
        d[2] = if deltay < -10 * FRACUNIT { 6 } else if deltay > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            let md = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mobjs[actor].movedir = md;
            if md != turnaround && self.try_walk(actor) { return; }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround { d[1] = DI_NODIR; }
        if d[2] == turnaround { d[2] = DI_NODIR; }
        if d[1] != DI_NODIR {
            self.mobjs[actor].movedir = d[1];
            if self.try_walk(actor) { return; }
        }
        if d[2] != DI_NODIR {
            self.mobjs[actor].movedir = d[2];
            if self.try_walk(actor) { return; }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor].movedir = olddir;
            if self.try_walk(actor) { return; }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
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
            if self.playeringame[ll as usize] {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop { return false; }
                let p = &self.players[ll as usize];
                if p.health > 0 {
                    if let Some(pmo) = p.mo {
                        if self.check_sight(actor, pmo) {
                            let mut ok = true;
                            if !allaround {
                                let a = &self.mobjs[actor];
                                let pm = &self.mobjs[pmo];
                                let an = point_to_angle2(a.x, a.y, pm.x, pm.y).wrapping_sub(a.angle);
                                if an > ANG90 && an < ANG270 {
                                    let dist = aprox_distance(pm.x.wrapping_sub(a.x), pm.y.wrapping_sub(a.y));
                                    if dist > MELEERANGE { ok = false; }
                                }
                            }
                            if ok {
                                self.mobjs[actor].target = Some(pmo);
                                return true;
                            }
                        }
                    }
                }
            }
            self.mobjs[actor].lastlook = (self.mobjs[actor].lastlook + 1) & 3;
        }
    }

    fn a_look(&mut self, actor: usize) {
        self.mobjs[actor].threshold = 0;
        let sec = self.sector_of(actor);
        let mut see = false;
        if let Some(targ) = self.sectors[sec].soundtarget {
            if self.mobjs[targ].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor].target = Some(targ);
                if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                    if self.check_sight(actor, targ) { see = true; }
                } else {
                    see = true;
                }
            }
        }
        if !see && !self.look_for_players(actor, false) { return; }
        let info = self.mobjinfo[self.mobjs[actor].type_ as usize];
        if info.seesound != 0 {
            let sound = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + self.p_random() % 3,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.p_random() % 2,
                s => s,
            };
            let ty = self.mobjs[actor].type_;
            if ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    pub fn a_chase(&mut self, actor: usize) {
        {
            let a = &mut self.mobjs[actor];
            if a.reactiontime != 0 { a.reactiontime -= 1; }
        }
        if self.mobjs[actor].threshold != 0 {
            let t = self.mobjs[actor].target;
            let dead = match t { None => true, Some(t) => self.mobjs[t].health <= 0 };
            if self.version > GameVersion::V1_2 && dead {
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
                if delta > 0 { a.angle = a.angle.wrapping_sub(ANG90 / 2); } else if delta < 0 { a.angle = a.angle.wrapping_add(ANG90 / 2); }
            }
        }
        let tgt = self.mobjs[actor].target;
        if tgt.is_none() || self.mobjs[tgt.unwrap()].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) { return; }
            let ss = self.mobjinfo[self.mobjs[actor].type_ as usize].spawnstate;
            self.set_mobj_state(actor, ss);
            return;
        }
        if self.mobjs[actor].flags & MF_JUST_ATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUST_ATTACKED;
            if self.gameskill != 4 && !self.opts.fastparm { self.new_chase_dir(actor); }
            return;
        }
        let info = self.mobjinfo[self.mobjs[actor].type_ as usize];
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 { self.start_sound(SoundOrigin::Mobj(actor), info.attacksound); }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.opts.fastparm && self.mobjs[actor].movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor].flags |= MF_JUST_ATTACKED;
                return;
            }
        }
        if self.opts.netgame && self.mobjs[actor].threshold == 0 {
            let t = self.mobjs[actor].target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) { return; }
        }
        self.mobjs[actor].movecount -= 1;
        if self.mobjs[actor].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(SoundOrigin::Mobj(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let a = &mut self.mobjs[actor];
        a.flags &= !MF_AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tf & MF_SHADOWED != 0 {
            let r = self.p_subrandom();
            self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add((r << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound(SoundOrigin::Mobj(actor), SFX_PISTOL);
        angle = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: usize, n: i32) {
        if self.mobjs[actor].target.is_none() { return; }
        self.start_sound(SoundOrigin::Mobj(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..n {
            let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_refire(&mut self, actor: usize, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance { return; }
        let t = self.mobjs[actor].target;
        let lost = match t {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let ss = self.mobjinfo[self.mobjs[actor].type_ as usize].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn a_simple_missile(&mut self, actor: usize, ty: i32) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        self.spawn_missile(actor, Some(t), ty);
    }

    fn a_troop_attack(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_IMP_SHOT);
    }

    fn a_sarg_attack(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.version > GameVersion::V1_2 && !self.check_melee_range(actor) { return; }
        let damage = ((self.p_random() % 10) + 1) * 4;
        if self.version <= GameVersion::V1_2 {
            let a = self.mobjs[actor].angle;
            self.line_attack(actor, a, MELEERANGE, 0, damage);
        } else {
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_head_attack(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_CACODEMON_SHOT);
    }

    fn a_bruis_attack(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_BARON_SHOT);
    }

    fn a_skel_missile(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        self.mobjs[actor].z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, Some(t), MT_REVENANT_MISSILE);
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
        let (mx, my) = (self.mobjs[actor].momx, self.mobjs[actor].momy);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        let dest = match self.mobjs[actor].tracer { Some(d) => d, None => return };
        if self.mobjs[dest].health <= 0 { return; }
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let a = &mut self.mobjs[actor];
        let exact = point_to_angle2(a.x, a.y, dx, dy);
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = a.angle.wrapping_sub(0x0C00_0000);
                if exact.wrapping_sub(a.angle) < 0x8000_0000 { a.angle = exact; }
            } else {
                a.angle = a.angle.wrapping_add(0x0C00_0000);
                if exact.wrapping_sub(a.angle) > 0x8000_0000 { a.angle = exact; }
            }
        }
        let speed = self.mobjinfo[a.type_ as usize].speed;
        let f = fine(a.angle);
        a.momx = fixed_mul(speed, finecosine(f));
        a.momy = fixed_mul(speed, finesine(f));
        let mut dist = aprox_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz { a.momz -= FRACUNIT / 8; } else { a.momz += FRACUNIT / 8; }
    }

    fn a_skel_fist(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.start_sound(SoundOrigin::Mobj(actor), SFX_SKEPCH);
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_fat_attack(&mut self, actor: usize, volley: i32) {
        const FATSPREAD: u32 = ANG90 / 8;
        self.a_face_target(actor);
        let target = self.mobjs[actor].target;
        let turn = |g: &mut Game, mo: usize, delta: u32| {
            let m = &mut g.mobjs[mo];
            m.angle = m.angle.wrapping_add(delta);
            let speed = g.mobjinfo[m.type_ as usize].speed;
            let f = fine(m.angle);
            m.momx = fixed_mul(speed, finecosine(f));
            m.momy = fixed_mul(speed, finesine(f));
        };
        match volley {
            1 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, target, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, target, MT_MANCUBUS_SHOT);
                turn(self, mo, FATSPREAD);
            }
            2 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, target, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, target, MT_MANCUBUS_SHOT);
                turn(self, mo, (FATSPREAD * 2).wrapping_neg());
            }
            _ => {
                let mo = self.spawn_missile(actor, target, MT_MANCUBUS_SHOT);
                turn(self, mo, (FATSPREAD / 2).wrapping_neg());
                let mo = self.spawn_missile(actor, target, MT_MANCUBUS_SHOT);
                turn(self, mo, FATSPREAD / 2);
            }
        }
    }

    fn pit_vile_check(g: &mut Game, thing: usize) -> bool {
        let t = &g.mobjs[thing];
        if t.flags & MF_CORPSE == 0 { return true; }
        if t.tics != -1 { return true; }
        let info = g.mobjinfo[t.type_ as usize];
        if info.raisestate == 0 { return true; }
        let maxdist = info.radius.wrapping_add(g.mobjinfo[MT_ARCH_VILE as usize].radius);
        if t.x.wrapping_sub(g.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(g.viletryy).wrapping_abs() > maxdist { return true; }
        g.corpsehit = thing;
        {
            let c = &mut g.mobjs[thing];
            c.momx = 0;
            c.momy = 0;
            c.height = c.height.wrapping_shl(2);
        }
        let (x, y) = (g.mobjs[thing].x, g.mobjs[thing].y);
        let check = g.check_position(thing, x, y);
        g.mobjs[thing].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: usize) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR {
            let speed = self.mobjinfo[self.mobjs[actor].type_ as usize].speed;
            let mdu = (md as usize).min(7);
            self.viletryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[mdu]));
            self.viletryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[mdu]));
            let xl = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = actor;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, Game::pit_vile_check) {
                        let ch = self.corpsehit;
                        let temp = self.mobjs[actor].target;
                        self.mobjs[actor].target = Some(ch);
                        self.a_face_target(actor);
                        self.mobjs[actor].target = temp;
                        self.set_mobj_state(actor, S_ARCH_VILE_HEAL_1);
                        self.start_sound(SoundOrigin::Mobj(ch), SFX_SLOP);
                        let info = self.mobjinfo[self.mobjs[ch].type_ as usize];
                        self.set_mobj_state(ch, info.raisestate);
                        let c = &mut self.mobjs[ch];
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

    fn a_fire(&mut self, actor: usize) {
        let dest = match self.mobjs[actor].tracer { Some(d) => d, None => return };
        let target = match self.mobjs[actor].target { Some(t) => t, None => return };
        if !self.check_sight(target, dest) { return; }
        let an = fine(self.mobjs[dest].angle);
        self.unset_thing_position(actor);
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let a = &mut self.mobjs[actor];
        a.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
        a.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
        a.z = dz;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_ARCH_VILE_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: usize) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) { return; }
        self.start_sound(SoundOrigin::Mobj(actor), SFX_BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.mobjinfo[self.mobjs[t].type_ as usize].mass;
        self.mobjs[t].momz = if mass != 0 { (1000 * FRACUNIT) / mass } else { 0 };
        let an = fine(self.mobjs[actor].angle);
        let fire = match self.mobjs[actor].tracer { Some(f) => f, None => return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        let f = &mut self.mobjs[fire];
        f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    fn a_skull_attack(&mut self, actor: usize) {
        let dest = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.mobjs[actor].flags |= MF_CHARGING;
        let s = self.mobjinfo[self.mobjs[actor].type_ as usize].attacksound;
        self.start_sound(SoundOrigin::Mobj(actor), s);
        self.a_face_target(actor);
        let an = fine(self.mobjs[actor].angle);
        let (dx, dy, dz, dh) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z, self.mobjs[dest].height);
        let a = &mut self.mobjs[actor];
        a.momx = fixed_mul(20 * FRACUNIT, finecosine(an));
        a.momy = fixed_mul(20 * FRACUNIT, finesine(an));
        let mut dist = aprox_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= 20 * FRACUNIT;
        if dist < 1 { dist = 1; }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: usize, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                if self.mobjs[m].type_ == MT_LOST_SOUL { count += 1; }
            }
        }
        if count > 20 { return; }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[self.mobjs[actor].type_ as usize].radius + self.mobjinfo[MT_LOST_SOUL as usize].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = a.y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, MT_LOST_SOUL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: usize) {
        let ds = self.mobjinfo[self.mobjs[actor].type_ as usize].deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + self.p_random() % 3,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.p_random() % 2,
            s => s,
        };
        let ty = self.mobjs[actor].type_;
        if ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(actor), sound);
        }
    }

    fn others_alive(&self, mo: usize) -> bool {
        let ty = self.mobjs[mo].type_;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                if m != mo && self.mobjs[m].type_ == ty && self.mobjs[m].health > 0 { return true; }
            }
        }
        false
    }

    fn a_boss_death(&mut self, mo: usize) {
        let ty = self.mobjs[mo].type_;
        if self.is_doom2() {
            if self.gamemap != 7 { return; }
            if ty != MT_MANCUBUS && ty != MT_ARACHNOTRON { return; }
        } else if self.version < GameVersion::Ultimate {
            if self.gamemap != 8 { return; }
            if ty == MT_BARON && self.gameepisode != 1 { return; }
        } else {
            match self.gameepisode {
                1 => { if self.gamemap != 8 || ty != MT_BARON { return; } }
                2 => { if self.gamemap != 8 || ty != MT_CYBERDEMON { return; } }
                3 => { if self.gamemap != 8 || ty != MT_SPIDER_MASTERMIND { return; } }
                4 => match self.gamemap {
                    6 => { if ty != MT_CYBERDEMON { return; } }
                    8 => { if ty != MT_SPIDER_MASTERMIND { return; } }
                    _ => return,
                },
                _ => { if self.gamemap != 8 { return; } }
            }
        }
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) { return; }
        if self.others_alive(mo) { return; }
        if self.is_doom2() {
            if self.gamemap == 7 {
                if ty == MT_MANCUBUS { self.ev_do_floor(None, 666, crate::spec::FloorType::LowerFloorToLowest); return; }
                if ty == MT_ARACHNOTRON { self.ev_do_floor(None, 667, crate::spec::FloorType::RaiseToTexture); return; }
            }
        } else {
            match self.gameepisode {
                1 => { self.ev_do_floor(None, 666, crate::spec::FloorType::LowerFloorToLowest); return; }
                4 => match self.gamemap {
                    6 => { self.ev_do_door(None, 666, crate::spec::DOOR_BLAZE_OPEN); return; }
                    8 => { self.ev_do_floor(None, 666, crate::spec::FloorType::LowerFloorToLowest); return; }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, mo: usize) {
        self.mobjs[mo].flags &= !MF_SOLID;
        if self.others_alive(mo) { return; }
        self.ev_do_door(None, 666, crate::spec::DOOR_OPEN);
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        let list: Vec<usize> = self.thinkers.iter().filter_map(|t| if let Thinker::Mobj(m) = *t { Some(m) } else { None }).collect();
        for m in list {
            if self.mobjs[m].type_ == MT_CUBE_TARGET { self.braintargets.push(m); }
        }
        self.start_sound(SoundOrigin::None, SFX_BOSSIT);
    }

    fn a_brain_scream(&mut self, mo: usize) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            let z = 128 + self.p_random() * 2 * FRACUNIT;
            let th = self.spawn_mobj(x, y, z, MT_ROCKET);
            self.mobjs[th].momz = self.p_random() * 512;
            self.set_mobj_state(th, S_ICON_EXPLOSION_1);
            let r = self.p_random() & 7;
            let t = &mut self.mobjs[th];
            t.tics -= r;
            if t.tics < 1 { t.tics = 1; }
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(SoundOrigin::None, SFX_BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: usize) {
        let x = self.mobjs[mo].x.wrapping_add(self.p_subrandom() * 2048);
        let y = self.mobjs[mo].y;
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_ICON_EXPLOSION_1);
        let r = self.p_random() & 7;
        let t = &mut self.mobjs[th];
        t.tics -= r;
        if t.tics < 1 { t.tics = 1; }
    }

    fn a_brain_spit(&mut self, mo: usize) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy { return; }
        if self.braintargets.is_empty() { return; }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), MT_SPAWN_CUBE);
        self.mobjs[newmobj].target = Some(targ);
        let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y);
        let momy = self.mobjs[newmobj].momy;
        let tics = self.states[self.mobjs[newmobj].state as usize].tics;
        let rt = if momy != 0 && tics != 0 { (dy / momy) / tics } else { 0 };
        self.mobjs[newmobj].reactiontime = rt;
        self.start_sound(SoundOrigin::None, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: usize) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 { return; }
        let (tx, ty, tz, _) = self.mobj_pos(self.mobjs[mo].target);
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWN_FIRE);
        self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
        let r = self.p_random();
        let ty2 = if r < 50 { MT_IMP } else if r < 90 { MT_DEMON } else if r < 120 { MT_SPECTRE } else if r < 130 { MT_PAIN_ELEMENTAL }
            else if r < 160 { MT_CACODEMON } else if r < 162 { MT_ARCH_VILE } else if r < 172 { MT_REVENANT } else if r < 192 { MT_ARACHNOTRON }
            else if r < 222 { MT_MANCUBUS } else if r < 246 { MT_HELL_KNIGHT } else { MT_BARON };
        let newmobj = self.spawn_mobj(tx, ty, tz, ty2);
        if self.look_for_players(newmobj, true) {
            let ss = self.mobjinfo[ty2 as usize].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    fn a_bfg_spray(&mut self, mo: usize) {
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            let tgt = self.mobjs[mo].target;
            self.aim_line_attack_opt(tgt, an, 16 * 64 * FRACUNIT);
            let lt = match self.linetarget { Some(l) => l, None => continue };
            let (x, y, z, h) = (self.mobjs[lt].x, self.mobjs[lt].y, self.mobjs[lt].z, self.mobjs[lt].height);
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 { damage += (self.p_random() & 7) + 1; }
            self.damage_mobj(lt, tgt, tgt, damage);
        }
    }
}
