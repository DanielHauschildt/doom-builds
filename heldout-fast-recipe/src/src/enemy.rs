// Monster behavior (chapter 06) and the action dispatcher for objects.
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::map::{MELEERANGE, MISSILERANGE};
use crate::sound::Origin;
use crate::specials::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, DI_NODIR];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const FATSPREAD: Angle = ANG90 / 8;
const TRACEANGLE: Angle = 0x0C000000;
const SKULLSPEED: Fixed = 20 * FRACUNIT;

impl G {
    pub fn mobj_action(&mut self, m: u32, a: Action) {
        use Action::*;
        match a {
            LookForATarget => self.a_look(m),
            Chase => self.a_chase(m),
            FaceTarget => self.a_face_target(m),
            ZombiemanShot => self.a_pos_attack(m),
            ShotgunGuyShot => self.a_spos_attack(m),
            ChaingunnerShot => self.a_cpos_attack(m),
            ChaingunnerKeepsFiring => self.a_refire(m, 40),
            MastermindKeepsFiring => self.a_refire(m, 10),
            ImpAttack => self.a_troop_attack(m),
            DemonBite => self.a_sarg_attack(m),
            CacodemonAttack => self.a_head_attack(m),
            BaronAttack => self.a_bruis_attack(m),
            CyberdemonRocket => self.a_simple_missile(m, MT_ROCKET),
            ArachnotronShot => self.a_simple_missile(m, MT_ARACHNOTRON_SHOT),
            RevenantSwing => self.a_skel_whoosh(m),
            RevenantPunch => self.a_skel_fist(m),
            RevenantLaunch => self.a_skel_missile(m),
            Homing => self.a_tracer(m),
            MancubusReady => {
                self.a_face_target(m);
                self.start_sound(Origin::Mobj(m), SFX_MANATK);
            }
            MancubusVolley1 => self.a_fat_attack(m, 1),
            MancubusVolley2 => self.a_fat_attack(m, 2),
            MancubusVolley3 => self.a_fat_attack(m, 3),
            ArchVileChase => self.a_vile_chase(m),
            ArchVileStart => self.start_sound(Origin::Mobj(m), SFX_VILATK),
            ArchVileMark => self.a_vile_target(m),
            ArchVileBlast => self.a_vile_attack(m),
            FireStarts => {
                self.start_sound(Origin::Mobj(m), SFX_FLAMST);
                self.a_fire(m);
            }
            FireFollows => self.a_fire(m),
            FireFollowsWithCrackle => {
                self.start_sound(Origin::Mobj(m), SFX_FLAME);
                self.a_fire(m);
            }
            LostSoulCharge => self.a_skull_attack(m),
            PainElementalAttack => {
                if self.mobjs[m as usize].target == NONE {
                    return;
                }
                self.a_face_target(m);
                let an = self.mobjs[m as usize].angle;
                self.pain_shoot_skull(m, an);
            }
            PainElementalDeath => {
                self.mobjs[m as usize].flags &= !MF_SOLID;
                let an = self.mobjs[m as usize].angle;
                self.pain_shoot_skull(m, an.wrapping_add(ANG90));
                self.pain_shoot_skull(m, an.wrapping_add(ANG180));
                self.pain_shoot_skull(m, an.wrapping_add(ANG270));
            }
            PainSound => {
                let s = self.t.mobjinfo[self.mobjs[m as usize].type_ as usize].painsound;
                if s != 0 {
                    self.start_sound(Origin::Mobj(m), s);
                }
            }
            BecomePassable => self.mobjs[m as usize].flags &= !MF_SOLID,
            DeathCry => self.a_scream(m),
            GibSound => self.start_sound(Origin::Mobj(m), SFX_SLOP),
            PlayerDeathCry => {
                let mut s = SFX_PLDETH;
                if self.commercial && self.mobjs[m as usize].health < -50 {
                    s = SFX_PDIEHI;
                }
                self.start_sound(Origin::Mobj(m), s);
            }
            Explode => {
                let t = self.mobjs[m as usize].target;
                self.radius_attack(m, t, 128);
            }
            LastBoss => self.a_boss_death(m),
            LastKeen => self.a_keen_die(m),
            ChaseWithHoofStep => {
                self.start_sound(Origin::Mobj(m), SFX_HOOF);
                self.a_chase(m);
            }
            ChaseWithMetalStep => {
                self.start_sound(Origin::Mobj(m), SFX_METAL);
                self.a_chase(m);
            }
            ChaseWithArachnotronStep => {
                self.start_sound(Origin::Mobj(m), SFX_BSPWLK);
                self.a_chase(m);
            }
            IconWakes => self.a_brain_awake(),
            IconPain => self.start_sound(Origin::None, SFX_BOSPN),
            IconDeathExplosions => self.a_brain_scream(m),
            IconEndsLevel => self.exit_level(),
            IconExplosionAgain => self.a_brain_explode(m),
            SpitCube => self.a_brain_spit(m),
            CubeFlies => self.a_spawn_fly(m),
            CubeFliesWithSound => {
                self.start_sound(Origin::Mobj(m), SFX_BOSCUB);
                self.a_spawn_fly(m);
            }
            BfgRays => self.a_bfg_spray(m),
            // weapon actions have no effect on objects
            _ => {}
        }
    }

    // ---------- noise ----------
    pub fn noise_alert(&mut self, target: u32, emitter: u32) {
        self.soundtarget = target;
        self.validcount += 1;
        let sec = self.subsectors[self.mobjs[emitter as usize].subsector as usize].sector;
        self.recursive_sound(sec, 0);
    }

    fn recursive_sound(&mut self, sec: u32, soundblocks: i32) {
        {
            let s = &mut self.sectors[sec as usize];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = self.soundtarget;
        }
        let (start, count) = (self.sectors[sec as usize].lines as usize, self.sectors[sec as usize].linecount as usize);
        for i in 0..count {
            let li = self.linebuffer[start + i] as usize;
            let line = &self.lines[li];
            if line.flags & ML_TWOSIDED == 0 {
                continue;
            }
            if line.sidenum[1] == -1 {
                continue; // opening height 0
            }
            let f = &self.sectors[line.frontsector as usize];
            let b = &self.sectors[line.backsector as usize];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let s0 = self.sides[line.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.sides[line.sidenum[1] as usize].sector } else { s0 };
            if line.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    // ---------- checks ----------
    fn check_melee_range(&mut self, m: u32) -> bool {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return false;
        }
        let (ax, ay) = (self.mobjs[m as usize].x, self.mobjs[m as usize].y);
        let pl = &self.mobjs[t as usize];
        let dist = approx_distance(pl.x.wrapping_sub(ax), pl.y.wrapping_sub(ay));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.t.mobjinfo[pl.type_ as usize].radius {
            return false;
        }
        self.check_sight(m, t)
    }

    fn check_missile_range(&mut self, m: u32) -> bool {
        let t = self.mobjs[m as usize].target;
        if !self.check_sight(m, t) {
            return false;
        }
        let a = &mut self.mobjs[m as usize];
        if a.flags & MF_JUST_HURT != 0 {
            a.flags &= !MF_JUST_HURT;
            return true;
        }
        if a.reactiontime != 0 {
            return false;
        }
        let tg = &self.mobjs[t as usize];
        let a = &self.mobjs[m as usize];
        let mut dist = approx_distance(a.x.wrapping_sub(tg.x), a.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.t.mobjinfo[a.type_ as usize].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_ARCH_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == MT_REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND || ty == MT_LOST_SOUL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if ty == MT_CYBERDEMON && dist > 160 {
            dist = 160;
        }
        self.rng.p_random() >= dist
    }

    fn p_move(&mut self, m: u32) -> bool {
        let dir = self.mobjs[m as usize].movedir;
        if dir == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&dir) {
            crate::fatal("Weird actor->movedir!");
        }
        let (x, y, ty) = {
            let a = &self.mobjs[m as usize];
            (a.x, a.y, a.type_)
        };
        let speed = self.t.mobjinfo[ty as usize].speed;
        let tryx = x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        if !self.try_move(m, tryx, tryy) {
            let a = &mut self.mobjs[m as usize];
            if a.flags & MF_FLOATS != 0 && self.floatok {
                if a.z < self.tmfloorz {
                    a.z = a.z.wrapping_add(4 * FRACUNIT);
                } else {
                    a.z = a.z.wrapping_sub(4 * FRACUNIT);
                }
                a.flags |= MF_ADJUSTING_HEIGHT;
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
                let idx = self.numspechit as usize;
                if idx >= self.spechit.len() {
                    continue;
                }
                let ld = self.spechit[idx];
                if self.use_special_line(m, ld, 0) {
                    good = true;
                }
            }
            if self.numspechit < -1 {
                self.numspechit = -1;
            }
            return good;
        }
        let a = &mut self.mobjs[m as usize];
        a.flags &= !MF_ADJUSTING_HEIGHT;
        if a.flags & MF_FLOATS == 0 {
            a.z = a.floorz;
        }
        true
    }

    fn try_walk(&mut self, m: u32) -> bool {
        if !self.p_move(m) {
            return false;
        }
        let r = self.rng.p_random() & 15;
        self.mobjs[m as usize].movecount = r;
        true
    }

    fn new_chase_dir(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            crate::fatal("P_NewChaseDir: called with no target");
        }
        let olddir = self.mobjs[m as usize].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[t as usize].x.wrapping_sub(self.mobjs[m as usize].x);
        let deltay = self.mobjs[t as usize].y.wrapping_sub(self.mobjs[m as usize].y);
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
            let dir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mobjs[m as usize].movedir = dir;
            if dir != turnaround && self.try_walk(m) {
                return;
            }
        }
        if self.rng.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turnaround {
            d1 = DI_NODIR;
        }
        if d2 == turnaround {
            d2 = DI_NODIR;
        }
        if d1 != DI_NODIR {
            self.mobjs[m as usize].movedir = d1;
            if self.try_walk(m) {
                return;
            }
        }
        if d2 != DI_NODIR {
            self.mobjs[m as usize].movedir = d2;
            if self.try_walk(m) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mobjs[m as usize].movedir = olddir;
            if self.try_walk(m) {
                return;
            }
        }
        if self.rng.p_random() & 1 != 0 {
            for tdir in 0..8 {
                if tdir != turnaround {
                    self.mobjs[m as usize].movedir = tdir;
                    if self.try_walk(m) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..8).rev() {
                if tdir != turnaround {
                    self.mobjs[m as usize].movedir = tdir;
                    if self.try_walk(m) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[m as usize].movedir = turnaround;
            if self.try_walk(m) {
                return;
            }
        }
        self.mobjs[m as usize].movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, m: u32, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[m as usize].lastlook - 1) & 3;
        if !self.playeringame.iter().any(|&b| b) {
            return false;
        }
        loop {
            let ll = self.mobjs[m as usize].lastlook;
            if self.playeringame[ll as usize] {
                if c == 2 || ll == stop {
                    return false;
                }
                c += 1;
                let pmo = self.players[ll as usize].mo;
                let ok = self.players[ll as usize].health > 0 && pmo != NONE && self.check_sight(m, pmo);
                if ok {
                    let mut pass = true;
                    if !allaround {
                        let a = &self.mobjs[m as usize];
                        let p = &self.mobjs[pmo as usize];
                        let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                        if an > ANG90 && an < ANG270 {
                            let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                            if dist > MELEERANGE {
                                pass = false;
                            }
                        }
                    }
                    if pass {
                        self.mobjs[m as usize].target = pmo;
                        return true;
                    }
                }
            }
            let a = &mut self.mobjs[m as usize];
            a.lastlook = (a.lastlook + 1) & 3;
        }
    }

    // ---------- actions ----------
    fn a_look(&mut self, m: u32) {
        self.mobjs[m as usize].threshold = 0;
        let sec = self.subsectors[self.mobjs[m as usize].subsector as usize].sector;
        let targ = self.sectors[sec as usize].soundtarget;
        let mut seeyou = false;
        if targ != NONE && self.mobjs[targ as usize].flags & MF_SHOOTABLE != 0 {
            self.mobjs[m as usize].target = targ;
            if self.mobjs[m as usize].flags & MF_AMBUSH != 0 {
                if self.check_sight(m, targ) {
                    seeyou = true;
                }
            } else {
                seeyou = true;
            }
        }
        if !seeyou && !self.look_for_players(m, false) {
            return;
        }
        let ty = self.mobjs[m as usize].type_;
        let info = self.t.mobjinfo[ty as usize];
        if info.seesound != 0 {
            let sound = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + self.rng.p_random() % 3,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.rng.p_random() % 2,
                s => s,
            };
            if ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON {
                self.start_sound(Origin::None, sound);
            } else {
                self.start_sound(Origin::Mobj(m), sound);
            }
        }
        self.set_mobj_state(m, info.seestate);
    }

    pub fn a_chase(&mut self, m: u32) {
        {
            let a = &mut self.mobjs[m as usize];
            if a.reactiontime != 0 {
                a.reactiontime -= 1;
            }
        }
        if self.mobjs[m as usize].threshold != 0 {
            let t = self.mobjs[m as usize].target;
            if t == NONE || self.mobjs[t as usize].health <= 0 {
                self.mobjs[m as usize].threshold = 0;
            } else {
                self.mobjs[m as usize].threshold -= 1;
            }
        }
        {
            let a = &mut self.mobjs[m as usize];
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
        let t = self.mobjs[m as usize].target;
        if t == NONE || self.mobjs[t as usize].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(m, true) {
                return;
            }
            let ss = self.t.mobjinfo[self.mobjs[m as usize].type_ as usize].spawnstate;
            self.set_mobj_state(m, ss);
            return;
        }
        let fast = self.gameskill >= 4 || self.fastparm;
        if self.mobjs[m as usize].flags & MF_JUST_ATTACKED != 0 {
            self.mobjs[m as usize].flags &= !MF_JUST_ATTACKED;
            if !fast {
                self.new_chase_dir(m);
            }
            return;
        }
        let info = self.t.mobjinfo[self.mobjs[m as usize].type_ as usize];
        if info.meleestate != 0 && self.check_melee_range(m) {
            if info.attacksound != 0 {
                self.start_sound(Origin::Mobj(m), info.attacksound);
            }
            self.set_mobj_state(m, info.meleestate);
            return;
        }
        if info.missilestate != 0 {
            if (fast || self.mobjs[m as usize].movecount == 0) && self.check_missile_range(m) {
                self.set_mobj_state(m, info.missilestate);
                self.mobjs[m as usize].flags |= MF_JUST_ATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[m as usize].threshold == 0 {
            let t = self.mobjs[m as usize].target;
            if !self.check_sight(m, t) && self.look_for_players(m, true) {
                return;
            }
        }
        self.mobjs[m as usize].movecount -= 1;
        if self.mobjs[m as usize].movecount < 0 || !self.p_move(m) {
            self.new_chase_dir(m);
        }
        if info.activesound != 0 && self.rng.p_random() < 3 {
            self.start_sound(Origin::Mobj(m), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        let (tx, ty, tflags) = {
            let tt = &self.mobjs[t as usize];
            (tt.x, tt.y, tt.flags)
        };
        let a = &mut self.mobjs[m as usize];
        a.flags &= !MF_AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tflags & MF_SHADOWED != 0 {
            let d = self.rng.p_subrandom();
            let a = &mut self.mobjs[m as usize];
            a.angle = a.angle.wrapping_add((d << 21) as u32);
        }
    }

    fn fire_bullet(&mut self, m: u32, slope: Fixed) {
        let d = self.rng.p_subrandom();
        let angle = self.mobjs[m as usize].angle.wrapping_add((d << 20) as u32);
        let damage = ((self.rng.p_random() % 5) + 1) * 3;
        self.line_attack(m, angle, MISSILERANGE, slope, damage);
    }

    fn a_pos_attack(&mut self, m: u32) {
        if self.mobjs[m as usize].target == NONE {
            return;
        }
        self.a_face_target(m);
        let angle = self.mobjs[m as usize].angle;
        let slope = self.aim_line_attack(m, angle, MISSILERANGE);
        self.start_sound(Origin::Mobj(m), SFX_PISTOL);
        self.fire_bullet(m, slope);
    }

    fn a_spos_attack(&mut self, m: u32) {
        if self.mobjs[m as usize].target == NONE {
            return;
        }
        self.start_sound(Origin::Mobj(m), SFX_SHOTGN);
        self.a_face_target(m);
        let angle = self.mobjs[m as usize].angle;
        let slope = self.aim_line_attack(m, angle, MISSILERANGE);
        for _ in 0..3 {
            self.fire_bullet(m, slope);
        }
    }

    fn a_cpos_attack(&mut self, m: u32) {
        if self.mobjs[m as usize].target == NONE {
            return;
        }
        self.start_sound(Origin::Mobj(m), SFX_SHOTGN);
        self.a_face_target(m);
        let angle = self.mobjs[m as usize].angle;
        let slope = self.aim_line_attack(m, angle, MISSILERANGE);
        self.fire_bullet(m, slope);
    }

    fn a_refire(&mut self, m: u32, chance: i32) {
        self.a_face_target(m);
        if self.rng.p_random() < chance {
            return;
        }
        let t = self.mobjs[m as usize].target;
        if t == NONE || self.mobjs[t as usize].health <= 0 || !self.check_sight(m, t) {
            let ss = self.t.mobjinfo[self.mobjs[m as usize].type_ as usize].seestate;
            self.set_mobj_state(m, ss);
        }
    }

    fn a_simple_missile(&mut self, m: u32, ty: i32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        self.spawn_missile(m, t, ty);
    }

    fn a_troop_attack(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        if self.check_melee_range(m) {
            self.start_sound(Origin::Mobj(m), SFX_CLAW);
            let damage = (self.rng.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, m, m, damage);
            return;
        }
        self.spawn_missile(m, t, MT_IMP_SHOT);
    }

    fn a_sarg_attack(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        if self.check_melee_range(m) {
            let damage = (self.rng.p_random() % 10 + 1) * 4;
            self.damage_mobj(t, m, m, damage);
        }
    }

    fn a_head_attack(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        if self.check_melee_range(m) {
            let damage = (self.rng.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, m, m, damage);
            return;
        }
        self.spawn_missile(m, t, MT_CACODEMON_SHOT);
    }

    fn a_bruis_attack(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        if self.check_melee_range(m) {
            self.start_sound(Origin::Mobj(m), SFX_CLAW);
            let damage = (self.rng.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, m, m, damage);
            return;
        }
        self.spawn_missile(m, t, MT_BARON_SHOT);
    }

    fn a_skel_whoosh(&mut self, m: u32) {
        if self.mobjs[m as usize].target == NONE {
            return;
        }
        self.a_face_target(m);
        self.start_sound(Origin::Mobj(m), SFX_SKESWG);
    }

    fn a_skel_fist(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        if self.check_melee_range(m) {
            let damage = (self.rng.p_random() % 10 + 1) * 6;
            self.start_sound(Origin::Mobj(m), SFX_SKEPCH);
            self.damage_mobj(t, m, m, damage);
        }
    }

    fn a_skel_missile(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        self.mobjs[m as usize].z = self.mobjs[m as usize].z.wrapping_add(16 * FRACUNIT);
        let mo = self.spawn_missile(m, t, MT_REVENANT_MISSILE);
        self.mobjs[m as usize].z = self.mobjs[m as usize].z.wrapping_sub(16 * FRACUNIT);
        let target = self.mobjs[m as usize].target;
        let x = &mut self.mobjs[mo as usize];
        x.x = x.x.wrapping_add(x.momx);
        x.y = x.y.wrapping_add(x.momy);
        x.tracer = target;
    }

    fn a_tracer(&mut self, m: u32) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, momx, momy) = {
            let a = &self.mobjs[m as usize];
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, MT_SMOKE);
        self.mobjs[th as usize].momz = FRACUNIT;
        let r = self.rng.p_random() & 3;
        {
            let s = &mut self.mobjs[th as usize];
            s.tics -= r;
            if s.tics < 1 {
                s.tics = 1;
            }
        }
        let dest = self.mobjs[m as usize].tracer;
        if dest == NONE || self.mobjs[dest as usize].health <= 0 {
            return;
        }
        let (dx, dy, dz) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z)
        };
        let speed = self.t.mobjinfo[self.mobjs[m as usize].type_ as usize].speed;
        let a = &mut self.mobjs[m as usize];
        let exact = point_to_angle2(a.x, a.y, dx, dy);
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x80000000 {
                a.angle = a.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(a.angle) < 0x80000000 {
                    a.angle = exact;
                }
            } else {
                a.angle = a.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(a.angle) > 0x80000000 {
                    a.angle = exact;
                }
            }
        }
        let an = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fmul(speed, finecosine(an));
        a.momy = fmul(speed, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist = if speed != 0 { dist / speed } else { 0 };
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

    fn turn_shot(&mut self, mo: u32, delta: i64) {
        let speed = self.t.mobjinfo[self.mobjs[mo as usize].type_ as usize].speed;
        let s = &mut self.mobjs[mo as usize];
        s.angle = (s.angle as i64 + delta) as u32;
        let an = (s.angle >> ANGLETOFINESHIFT) as usize;
        s.momx = fmul(speed, finecosine(an));
        s.momy = fmul(speed, finesine(an));
    }

    fn a_fat_attack(&mut self, m: u32, volley: i32) {
        self.a_face_target(m);
        let t = self.mobjs[m as usize].target;
        let fs = FATSPREAD as i64;
        match volley {
            1 => {
                let a = &mut self.mobjs[m as usize];
                a.angle = a.angle.wrapping_add(FATSPREAD);
                self.spawn_missile(m, t, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(m, t, MT_MANCUBUS_SHOT);
                self.turn_shot(mo, fs);
            }
            2 => {
                let a = &mut self.mobjs[m as usize];
                a.angle = a.angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(m, t, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(m, t, MT_MANCUBUS_SHOT);
                self.turn_shot(mo, -fs * 2);
            }
            _ => {
                let mo = self.spawn_missile(m, t, MT_MANCUBUS_SHOT);
                self.turn_shot(mo, -fs / 2);
                let mo = self.spawn_missile(m, t, MT_MANCUBUS_SHOT);
                self.turn_shot(mo, fs / 2);
            }
        }
    }

    fn a_vile_chase(&mut self, m: u32) {
        let dir = self.mobjs[m as usize].movedir;
        if dir != DI_NODIR && (0..8).contains(&dir) {
            let (x, y, ty) = {
                let a = &self.mobjs[m as usize];
                (a.x, a.y, a.type_)
            };
            let speed = self.t.mobjinfo[ty as usize].speed;
            let tx = x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
            let tyy = y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
            let corpse = self.vile_search(m, tx, tyy);
            if corpse != NONE {
                let temp = self.mobjs[m as usize].target;
                self.mobjs[m as usize].target = corpse;
                self.a_face_target(m);
                self.mobjs[m as usize].target = temp;
                self.set_mobj_state(m, S_ARCH_VILE_HEAL_1);
                self.start_sound(Origin::Mobj(corpse), SFX_SLOP);
                let info = self.t.mobjinfo[self.mobjs[corpse as usize].type_ as usize];
                self.set_mobj_state(corpse, info.raisestate);
                let c = &mut self.mobjs[corpse as usize];
                c.height = c.height.wrapping_shl(2);
                c.flags = info.flags as u32;
                c.health = info.spawnhealth;
                c.target = NONE;
                return;
            }
        }
        self.a_chase(m);
    }

    fn a_fire(&mut self, m: u32) {
        let dest = self.mobjs[m as usize].tracer;
        if dest == NONE {
            return;
        }
        let tgt = self.mobjs[m as usize].target;
        if tgt == NONE || !self.check_sight(tgt, dest) {
            return;
        }
        let (dx, dy, dz, dang) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.angle)
        };
        let an = (dang >> ANGLETOFINESHIFT) as usize;
        self.unset_thing_position(m);
        {
            let a = &mut self.mobjs[m as usize];
            a.x = dx.wrapping_add(fmul(24 * FRACUNIT, finecosine(an)));
            a.y = dy.wrapping_add(fmul(24 * FRACUNIT, finesine(an)));
            a.z = dz;
        }
        self.set_thing_position(m);
    }

    fn a_vile_target(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        let (tx, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_ARCH_VILE_FIRE);
        self.mobjs[m as usize].tracer = fog;
        self.mobjs[fog as usize].target = m;
        self.mobjs[fog as usize].tracer = t;
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.a_face_target(m);
        if !self.check_sight(m, t) {
            return;
        }
        self.start_sound(Origin::Mobj(m), SFX_BAREXP);
        self.damage_mobj(t, m, m, 20);
        let mass = self.t.mobjinfo[self.mobjs[t as usize].type_ as usize].mass;
        self.mobjs[t as usize].momz = if mass != 0 { 1000 * FRACUNIT / mass } else { 0 };
        let an = (self.mobjs[m as usize].angle >> ANGLETOFINESHIFT) as usize;
        let fire = self.mobjs[m as usize].tracer;
        if fire == NONE {
            return;
        }
        let (tx, ty) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
        {
            let f = &mut self.mobjs[fire as usize];
            f.x = tx.wrapping_sub(fmul(24 * FRACUNIT, finecosine(an)));
            f.y = ty.wrapping_sub(fmul(24 * FRACUNIT, finesine(an)));
        }
        self.radius_attack(fire, m, 70);
    }

    fn a_skull_attack(&mut self, m: u32) {
        let t = self.mobjs[m as usize].target;
        if t == NONE {
            return;
        }
        self.mobjs[m as usize].flags |= MF_CHARGING;
        let snd = self.t.mobjinfo[self.mobjs[m as usize].type_ as usize].attacksound;
        self.start_sound(Origin::Mobj(m), snd);
        self.a_face_target(m);
        let (dx, dy, dz, dh) = {
            let d = &self.mobjs[t as usize];
            (d.x, d.y, d.z, d.height)
        };
        let a = &mut self.mobjs[m as usize];
        let an = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fmul(SKULLSPEED, finecosine(an));
        a.momy = fmul(SKULLSPEED, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn pain_shoot_skull(&mut self, m: u32, angle: Angle) {
        let count = self.mobjs.iter().filter(|o| !o.removed && o.type_ == MT_LOST_SOUL).count();
        if count > 20 {
            return;
        }
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let ty = self.mobjs[m as usize].type_;
        let prestep = 4 * FRACUNIT
            + 3 * (self.t.mobjinfo[ty as usize].radius + self.t.mobjinfo[MT_LOST_SOUL as usize].radius) / 2;
        let (ax, ay, az) = {
            let a = &self.mobjs[m as usize];
            (a.x, a.y, a.z)
        };
        let x = ax.wrapping_add(fmul(prestep, finecosine(an)));
        let y = ay.wrapping_add(fmul(prestep, finesine(an)));
        let z = az.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, MT_LOST_SOUL);
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, m, m, 10000);
            return;
        }
        self.mobjs[newmobj as usize].target = self.mobjs[m as usize].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, m: u32) {
        let ty = self.mobjs[m as usize].type_;
        let ds = self.t.mobjinfo[ty as usize].deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + self.rng.p_random() % 3,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.rng.p_random() % 2,
            s => s,
        };
        if ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON {
            self.start_sound(Origin::None, sound);
        } else {
            self.start_sound(Origin::Mobj(m), sound);
        }
    }

    fn others_alive(&self, m: u32) -> bool {
        let ty = self.mobjs[m as usize].type_;
        for th in self.thinkers.iter() {
            if let Thinker::Mobj(o) = *th {
                if o != m && self.mobjs[o as usize].type_ == ty && self.mobjs[o as usize].health > 0 {
                    return true;
                }
            }
        }
        false
    }

    fn a_boss_death(&mut self, m: u32) {
        let ty = self.mobjs[m as usize].type_;
        if self.commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != MT_MANCUBUS && ty != MT_ARACHNOTRON {
                return;
            }
        } else {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || ty != MT_BARON {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || ty != MT_CYBERDEMON {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || ty != MT_SPIDER_MASTERMIND {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if ty != MT_CYBERDEMON {
                            return;
                        }
                    }
                    8 => {
                        if ty != MT_SPIDER_MASTERMIND {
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
        let mut any = false;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].health > 0 {
                any = true;
                break;
            }
        }
        if !any {
            return;
        }
        if self.others_alive(m) {
            return;
        }
        if self.commercial {
            if self.gamemap == 7 {
                if ty == MT_MANCUBUS {
                    self.ev_do_floor(NONE, 666, FloorType::LowerFloorToLowest);
                    return;
                }
                if ty == MT_ARACHNOTRON {
                    self.ev_do_floor(NONE, 667, FloorType::RaiseToTexture);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor(NONE, 666, FloorType::LowerFloorToLowest);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door(NONE, 666, DoorType::BlazeOpen);
                        return;
                    }
                    8 => {
                        self.ev_do_floor(NONE, 666, FloorType::LowerFloorToLowest);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, m: u32) {
        self.mobjs[m as usize].flags &= !MF_SOLID;
        if self.others_alive(m) {
            return;
        }
        self.ev_do_door(NONE, 666, DoorType::Open);
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for i in 0..self.thinkers.len() {
            if let Thinker::Mobj(o) = self.thinkers[i] {
                if self.mobjs[o as usize].type_ == MT_CUBE_TARGET {
                    self.braintargets.push(o);
                }
            }
        }
        self.start_sound(Origin::None, SFX_BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.rng.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th as usize].momz = self.rng.p_random() * 512;
        self.set_mobj_state(th, S_ICON_EXPLOSION_1);
        let r = self.rng.p_random() & 7;
        let t = &mut self.mobjs[th as usize];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
    }

    fn a_brain_scream(&mut self, m: u32) {
        let (mx, my) = (self.mobjs[m as usize].x, self.mobjs[m as usize].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(Origin::None, SFX_BOSDTH);
    }

    fn a_brain_explode(&mut self, m: u32) {
        let d = self.rng.p_subrandom();
        let x = self.mobjs[m as usize].x.wrapping_add(d.wrapping_mul(2048));
        let y = self.mobjs[m as usize].y;
        self.brain_explosion(x, y);
    }

    fn a_brain_spit(&mut self, m: u32) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(m, targ, MT_SPAWN_CUBE);
        self.mobjs[newmobj as usize].target = targ;
        let momy = self.mobjs[newmobj as usize].momy;
        let tics = self.t.states[self.mobjs[newmobj as usize].state as usize].tics;
        let dy = self.mobjs[targ as usize].y.wrapping_sub(self.mobjs[m as usize].y);
        let rt = if momy != 0 && tics != 0 { (dy / momy) / tics } else { 0 };
        self.mobjs[newmobj as usize].reactiontime = rt;
        self.start_sound(Origin::None, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, m: u32) {
        self.mobjs[m as usize].reactiontime -= 1;
        if self.mobjs[m as usize].reactiontime != 0 {
            return;
        }
        let targ = self.mobjs[m as usize].target;
        let (tx, ty, tz) = if targ != NONE {
            let t = &self.mobjs[targ as usize];
            (t.x, t.y, t.z)
        } else {
            (0, 0, 0)
        };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWN_FIRE);
        self.start_sound(Origin::Mobj(fog), SFX_TELEPT);
        let r = self.rng.p_random();
        let ty_ = if r < 50 {
            MT_IMP
        } else if r < 90 {
            MT_DEMON
        } else if r < 120 {
            MT_SPECTRE
        } else if r < 130 {
            MT_PAIN_ELEMENTAL
        } else if r < 160 {
            MT_CACODEMON
        } else if r < 162 {
            MT_ARCH_VILE
        } else if r < 172 {
            MT_REVENANT
        } else if r < 192 {
            MT_ARACHNOTRON
        } else if r < 222 {
            MT_MANCUBUS
        } else if r < 246 {
            MT_HELL_KNIGHT
        } else {
            MT_BARON
        };
        let newmobj = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(newmobj, true) {
            let ss = self.t.mobjinfo[ty_ as usize].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(m);
    }
}
