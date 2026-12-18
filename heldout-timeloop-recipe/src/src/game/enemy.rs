//! Monsters (chapter 06) and the dispatch of object actions.
use super::mobj::*;
use super::setup::{MAPBLOCKSHIFT, MAXRADIUS};
use super::*;
use crate::tables::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const FATSPREAD: u32 = ANG90 / 8;
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const TRACEANGLE: u32 = 0xc000000;

impl Game {
    pub fn mobj_action(&mut self, i: usize, a: Action) {
        use Action::*;
        match a {
            LookForATarget => self.a_look(i),
            Chase => self.a_chase(i),
            ChaseWithHoofStep => {
                self.start_sound(sound::Origin::Mobj(i), SFX_HOOF);
                self.a_chase(i)
            }
            ChaseWithMetalStep => {
                self.start_sound(sound::Origin::Mobj(i), SFX_METAL);
                self.a_chase(i)
            }
            ChaseWithArachnotronStep => {
                self.start_sound(sound::Origin::Mobj(i), SFX_BSPWLK);
                self.a_chase(i)
            }
            FaceTarget => self.a_face_target(i),
            ZombiemanShot => self.a_pos_attack(i),
            ShotgunGuyShot => self.a_spos_attack(i),
            ChaingunnerShot => self.a_cpos_attack(i),
            ChaingunnerKeepsFiring => self.a_refire(i, 40),
            MastermindKeepsFiring => self.a_refire(i, 10),
            ImpAttack => self.a_troop_attack(i),
            DemonBite => self.a_sarg_attack(i),
            CacodemonAttack => self.a_head_attack(i),
            BaronAttack => self.a_bruis_attack(i),
            CyberdemonRocket => self.a_cyber_attack(i),
            ArachnotronShot => self.a_bspi_attack(i),
            RevenantSwing => self.a_skel_whoosh(i),
            RevenantPunch => self.a_skel_fist(i),
            RevenantLaunch => self.a_skel_missile(i),
            Homing => self.a_tracer(i),
            MancubusReady => self.a_fat_raise(i),
            MancubusVolley1 => self.a_fat_attack(i, 1),
            MancubusVolley2 => self.a_fat_attack(i, 2),
            MancubusVolley3 => self.a_fat_attack(i, 3),
            ArchVileChase => self.a_vile_chase(i),
            ArchVileStart => self.start_sound(sound::Origin::Mobj(i), SFX_VILATK),
            ArchVileMark => self.a_vile_target(i),
            ArchVileBlast => self.a_vile_attack(i),
            FireFollows => self.a_fire(i),
            FireFollowsWithCrackle => {
                self.start_sound(sound::Origin::Mobj(i), SFX_FLAME);
                self.a_fire(i)
            }
            FireStarts => {
                self.start_sound(sound::Origin::Mobj(i), SFX_FLAMST);
                self.a_fire(i)
            }
            LostSoulCharge => self.a_skull_attack(i),
            PainElementalAttack => {
                if self.mobjs[i].target.is_none() {
                    return;
                }
                self.a_face_target(i);
                let a = self.mobjs[i].angle;
                self.a_pain_shoot_skull(i, a);
            }
            PainElementalDeath => {
                self.mobjs[i].flags &= !MF_SOLID;
                let a = self.mobjs[i].angle;
                self.a_pain_shoot_skull(i, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(i, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(i, a.wrapping_add(ANG270));
            }
            PainSound => {
                let s = self.info.mobjinfo[self.mobjs[i].type_].painsound;
                if s != 0 {
                    self.start_sound(sound::Origin::Mobj(i), s);
                }
            }
            BecomePassable => self.mobjs[i].flags &= !MF_SOLID,
            DeathCry => self.a_scream(i),
            GibSound => self.start_sound(sound::Origin::Mobj(i), SFX_SLOP),
            PlayerDeathCry => {
                let s = if self.mode == Mode::Commercial && self.mobjs[i].health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.start_sound(sound::Origin::Mobj(i), s);
            }
            Explode => {
                let t = self.mobjs[i].target;
                self.radius_attack(i, t, 128);
            }
            LastBoss => self.a_boss_death(i),
            LastKeen => self.a_keen_die(i),
            IconWakes => self.a_brain_awake(),
            IconPain => self.start_sound(sound::Origin::None, SFX_BOSPN),
            IconDeathExplosions => self.a_brain_scream(i),
            IconExplosionAgain => self.a_brain_explode(i),
            IconEndsLevel => self.exit_level(),
            SpitCube => self.a_brain_spit(i),
            CubeFlies => self.a_spawn_fly(i),
            CubeFliesWithSound => {
                self.start_sound(sound::Origin::Mobj(i), SFX_BOSCUB);
                self.a_spawn_fly(i)
            }
            BFGRays => self.a_bfg_spray(i),
            _ => {} // weapon actions do nothing on objects
        }
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.lev.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        let vc = self.validcount;
        let st = self.soundtarget;
        {
            let s = &mut self.lev.sectors[sec];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let (start, count) = (self.lev.sectors[sec].lines_start, self.lev.sectors[sec].linecount);
        for k in 0..count {
            let li = self.lev.sector_lines[start + k];
            let l = self.lev.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            if l.sidenum[1] == -1 {
                continue;
            }
            let f = &self.lev.sectors[l.frontsector];
            let b = &self.lev.sectors[l.backsector.unwrap()];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let s0 = self.lev.sides[l.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.lev.sides[l.sidenum[1] as usize].sector } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.lev.subsectors[self.mobjs[emitter].subsector].sector;
        self.recursive_sound(sec, 0);
    }

    fn check_melee_range(&mut self, actor: usize) -> bool {
        let Some(pl) = self.mobjs[actor].target else { return false };
        let dist = approx_distance(self.mobjs[pl].x.wrapping_sub(self.mobjs[actor].x), self.mobjs[pl].y.wrapping_sub(self.mobjs[actor].y));
        let range = if self.version == Version::V12 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.info.mobjinfo[self.mobjs[pl].type_].radius
        };
        if dist >= range {
            return false;
        }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: usize) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) {
            return false;
        }
        if self.mobjs[actor].flags & MF_JUSTHURT != 0 {
            self.mobjs[actor].flags &= !MF_JUSTHURT;
            return true;
        }
        if self.mobjs[actor].reactiontime != 0 {
            return false;
        }
        let a = &self.mobjs[actor];
        let tt = &self.mobjs[t];
        let mut dist = approx_distance(a.x.wrapping_sub(tt.x), a.y.wrapping_sub(tt.y)).wrapping_sub(64 * FRACUNIT);
        if self.info.mobjinfo[a.type_].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_ARCHVILE && dist > 14 * 64 {
            return false;
        }
        if ty == MT_REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == MT_CYBERDEMON || ty == MT_SPIDERMASTERMIND || ty == MT_LOSTSOUL {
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

    fn p_move(&mut self, actor: usize) -> bool {
        let md = self.mobjs[actor].movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            crate::fatal("Weird actor->movedir!");
        }
        let speed = self.info.mobjinfo[self.mobjs[actor].type_].speed;
        let tryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOATS != 0 && self.floatok {
                if self.mobjs[actor].z < self.tmfloorz {
                    self.mobjs[actor].z += FLOATSPEED;
                } else {
                    self.mobjs[actor].z -= FLOATSPEED;
                }
                self.mobjs[actor].flags |= MF_ADJUSTINGHEIGHT;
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
                if n <= 0 {
                    break;
                }
                let idx = self.numspechit as usize;
                if idx >= self.spechit.len() {
                    break;
                }
                let ld = self.spechit[idx];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        }
        self.mobjs[actor].flags &= !MF_ADJUSTINGHEIGHT;
        if self.mobjs[actor].flags & MF_FLOATS == 0 {
            self.mobjs[actor].z = self.mobjs[actor].floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: usize) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        self.mobjs[actor].movecount = self.rng.p_random() & 15;
        true
    }

    fn new_chase_dir(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { crate::fatal("P_NewChaseDir: called with no target") };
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
            self.mobjs[actor].movedir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            if self.mobjs[actor].movedir != turnaround && self.try_walk(actor) {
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

    pub fn look_for_players(&mut self, actor: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook as usize;
            if self.playeringame[ll] {
                if c == 2 || ll as i32 == stop {
                    return false;
                }
                c += 1;
                let pl = &self.players[ll];
                if pl.health > 0 {
                    if let Some(pmo) = pl.mo {
                        if self.check_sight(actor, pmo) {
                            let mut ok = true;
                            if !allaround {
                                let a = &self.mobjs[actor];
                                let p = &self.mobjs[pmo];
                                let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                                if an > ANG90 && an < ANG270 {
                                    let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                                    if dist > MELEERANGE {
                                        ok = false;
                                    }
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
        let sec = self.lev.subsectors[self.mobjs[actor].subsector].sector;
        let targ = self.lev.sectors[sec].soundtarget;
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
        let info = self.info.mobjinfo[self.mobjs[actor].type_];
        if info.seesound != 0 {
            let sound = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + self.rng.p_random() % 3,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.rng.p_random() % 2,
                s => s,
            };
            let ty = self.mobjs[actor].type_;
            if ty == MT_SPIDERMASTERMIND || ty == MT_CYBERDEMON {
                self.start_sound(sound::Origin::None, sound);
            } else {
                self.start_sound(sound::Origin::Mobj(actor), sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    fn a_chase(&mut self, actor: usize) {
        if self.mobjs[actor].reactiontime != 0 {
            self.mobjs[actor].reactiontime -= 1;
        }
        if self.mobjs[actor].threshold != 0 {
            let gone = match self.mobjs[actor].target {
                None => true,
                Some(t) => self.mobjs[t].health <= 0,
            };
            if gone && self.version != Version::V12 {
                self.mobjs[actor].threshold = 0;
            } else {
                self.mobjs[actor].threshold -= 1;
            }
        }
        if self.mobjs[actor].movedir < 8 {
            let m = &mut self.mobjs[actor];
            m.angle &= 7 << 29;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 {
                m.angle = m.angle.wrapping_sub(ANG90 / 2);
            } else if delta < 0 {
                m.angle = m.angle.wrapping_add(ANG90 / 2);
            }
        }
        let info = self.info.mobjinfo[self.mobjs[actor].type_];
        let has_target = match self.mobjs[actor].target {
            Some(t) => self.mobjs[t].flags & MF_SHOOTABLE != 0,
            None => false,
        };
        if !has_target {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        if self.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound(sound::Origin::Mobj(actor), info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut nomissile = false;
        if info.missilestate != 0 {
            if self.gameskill < 4 && !self.fastparm && self.mobjs[actor].movecount != 0 {
                nomissile = true;
            } else if !self.check_missile_range(actor) {
                nomissile = true;
            }
            if !nomissile {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor].flags |= MF_JUSTATTACKED;
                return;
            }
        }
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
            self.start_sound(sound::Origin::Mobj(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let a = point_to_angle2(self.mobjs[actor].x, self.mobjs[actor].y, tx, ty);
        self.mobjs[actor].angle = a;
        if tf & MF_SHADOWED != 0 {
            let r1 = self.rng.p_random();
            let r2 = self.rng.p_random();
            self.mobjs[actor].angle = a.wrapping_add(((r1 - r2) << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound(sound::Origin::Mobj(actor), SFX_PISTOL);
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        angle = angle.wrapping_add(((a - b) << 20) as u32);
        let damage = ((self.rng.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound(sound::Origin::Mobj(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..3 {
            let a = self.rng.p_random();
            let b = self.rng.p_random();
            let angle = bangle.wrapping_add(((a - b) << 20) as u32);
            let damage = ((self.rng.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound(sound::Origin::Mobj(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let angle = bangle.wrapping_add(((a - b) << 20) as u32);
        let damage = ((self.rng.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire(&mut self, actor: usize, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p_random() < chance {
            return;
        }
        let lost = match self.mobjs[actor].target {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let ss = self.info.mobjinfo[self.mobjs[actor].type_].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn a_bspi_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        self.spawn_missile(actor, t, MT_ARACHNOTRONSHOT);
    }

    fn a_troop_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound(sound::Origin::Mobj(actor), SFX_CLAW);
            let damage = (self.rng.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_IMPSHOT);
    }

    fn a_sarg_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.version < Version::V15 {
            let damage = ((self.rng.p_random() % 10) + 1) * 4;
            if self.version == Version::V12 {
                let a = self.mobjs[actor].angle;
                self.line_attack(actor, a, MELEERANGE, 0, damage);
            } else {
                self.damage_mobj(t, Some(actor), Some(actor), damage);
            }
            return;
        }
        if self.check_melee_range(actor) {
            let damage = ((self.rng.p_random() % 10) + 1) * 4;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_head_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.rng.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_CACODEMONSHOT);
    }

    fn a_cyber_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.spawn_missile(actor, Some(t), MT_ROCKET);
    }

    fn a_bruis_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        if self.check_melee_range(actor) {
            self.start_sound(sound::Origin::Mobj(actor), SFX_CLAW);
            let damage = (self.rng.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_BARONSHOT);
    }

    fn a_skel_missile(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.mobjs[actor].z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, Some(t), MT_REVENANTMISSILE);
        self.mobjs[actor].z -= 16 * FRACUNIT;
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    fn a_tracer(&mut self, actor: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z) = (self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[actor].z);
        self.spawn_puff(x, y, z);
        let (mx, my) = (self.mobjs[actor].momx, self.mobjs[actor].momy);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.rng.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
        let Some(dest) = self.mobjs[actor].tracer else { return };
        if self.mobjs[dest].health <= 0 {
            return;
        }
        let exact = point_to_angle2(self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[dest].x, self.mobjs[dest].y);
        let m = &mut self.mobjs[actor];
        if exact != m.angle {
            if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                m.angle = m.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(m.angle) < 0x8000_0000 {
                    m.angle = exact;
                }
            } else {
                m.angle = m.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                    m.angle = exact;
                }
            }
        }
        let speed = self.info.mobjinfo[m.type_].speed;
        m.momx = fixed_mul(speed, cos_a(m.angle));
        m.momy = fixed_mul(speed, sin_a(m.angle));
        let d = &self.mobjs[dest];
        let mut dist = approx_distance(d.x.wrapping_sub(self.mobjs[actor].x), d.y.wrapping_sub(self.mobjs[actor].y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = d.z.wrapping_add(40 * FRACUNIT).wrapping_sub(self.mobjs[actor].z) / dist;
        let m = &mut self.mobjs[actor];
        if slope < m.momz {
            m.momz -= FRACUNIT / 8;
        } else {
            m.momz += FRACUNIT / 8;
        }
    }

    fn a_skel_whoosh(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.start_sound(sound::Origin::Mobj(actor), SFX_SKESWG);
    }

    fn a_skel_fist(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.rng.p_random() % 10) + 1) * 6;
            self.start_sound(sound::Origin::Mobj(actor), SFX_SKEPCH);
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn pit_vile_check(&mut self, thing: usize) -> bool {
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
        let maxdist = info.radius + self.info.mobjinfo[MT_ARCHVILE].radius;
        if t.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        self.corpsehit = Some(thing);
        let m = &mut self.mobjs[thing];
        m.momx = 0;
        m.momy = 0;
        m.height = m.height.wrapping_shl(2);
        let (x, y) = (m.x, m.y);
        let check = self.check_position(thing, x, y);
        self.mobjs[thing].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: usize) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR {
            let speed = self.info.mobjinfo[self.mobjs[actor].type_].speed;
            self.viletryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let xl = self.viletryx.wrapping_sub(self.lev.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(self.lev.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(self.lev.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(self.lev.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = Some(actor);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_vile_check(t)) {
                        let corpse = self.corpsehit.unwrap();
                        let temp = self.mobjs[actor].target;
                        self.mobjs[actor].target = Some(corpse);
                        self.a_face_target(actor);
                        self.mobjs[actor].target = temp;
                        self.set_mobj_state(actor, S_ARCHVILEHEAL1);
                        self.start_sound(sound::Origin::Mobj(corpse), SFX_SLOP);
                        let info = self.info.mobjinfo[self.mobjs[corpse].type_];
                        self.set_mobj_state(corpse, info.raisestate);
                        let c = &mut self.mobjs[corpse];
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
        let Some(dest) = self.mobjs[actor].tracer else { return };
        let Some(src) = self.mobjs[actor].target else { return };
        if !self.check_sight(src, dest) {
            return;
        }
        let an = self.mobjs[dest].angle;
        self.unset_thing_position(actor);
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let m = &mut self.mobjs[actor];
        m.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, cos_a(an)));
        m.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, sin_a(an)));
        m.z = dz;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_ARCHVILEFIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound(sound::Origin::Mobj(actor), SFX_BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.mobjinfo[self.mobjs[t].type_].mass;
        self.mobjs[t].momz = 1000 * FRACUNIT / mass;
        let an = self.mobjs[actor].angle;
        let Some(fire) = self.mobjs[actor].tracer else { return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, cos_a(an)));
        self.mobjs[fire].y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, sin_a(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    fn a_fat_raise(&mut self, actor: usize) {
        self.a_face_target(actor);
        self.start_sound(sound::Origin::Mobj(actor), SFX_MANATK);
    }

    fn turn_missile(&mut self, mo: usize, delta: i64) {
        let m = &mut self.mobjs[mo];
        m.angle = (m.angle as i64 + delta) as u32;
        let speed = self.info.mobjinfo[m.type_].speed;
        m.momx = fixed_mul(speed, cos_a(m.angle));
        m.momy = fixed_mul(speed, sin_a(m.angle));
    }

    fn a_fat_attack(&mut self, actor: usize, volley: i32) {
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        let fs = FATSPREAD as i64;
        match volley {
            1 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, MT_MANCUBUSSHOT);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUSSHOT);
                self.turn_missile(mo, fs);
            }
            2 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, MT_MANCUBUSSHOT);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUSSHOT);
                self.turn_missile(mo, -fs * 2);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, MT_MANCUBUSSHOT);
                self.turn_missile(mo, -fs / 2);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUSSHOT);
                self.turn_missile(mo, fs / 2);
            }
        }
    }

    pub fn a_skull_attack(&mut self, actor: usize) {
        let Some(dest) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags |= MF_CHARGING;
        let s = self.info.mobjinfo[self.mobjs[actor].type_].attacksound;
        self.start_sound(sound::Origin::Mobj(actor), s);
        self.a_face_target(actor);
        let an = self.mobjs[actor].angle;
        let d = &self.mobjs[dest];
        let (dx, dy, dz, dh) = (d.x, d.y, d.z, d.height);
        let m = &mut self.mobjs[actor];
        m.momx = fixed_mul(SKULLSPEED, cos_a(an));
        m.momy = fixed_mul(SKULLSPEED, sin_a(an));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_add(dh >> 1).wrapping_sub(m.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: usize, angle: Angle) {
        let mut count = 0;
        for t in &self.thinkers {
            if let Thinker::Mobj(i) = t {
                if self.mobjs[*i].type_ == MT_LOSTSOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let prestep = 4 * FRACUNIT + 3 * (self.info.mobjinfo[self.mobjs[actor].type_].radius + self.info.mobjinfo[MT_LOSTSOUL].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fixed_mul(prestep, cos_a(angle)));
        let y = a.y.wrapping_add(fixed_mul(prestep, sin_a(angle)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, MT_LOSTSOUL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: usize) {
        let ds = self.info.mobjinfo[self.mobjs[actor].type_].deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + self.rng.p_random() % 3,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.rng.p_random() % 2,
            s => s,
        };
        let ty = self.mobjs[actor].type_;
        if ty == MT_SPIDERMASTERMIND || ty == MT_CYBERDEMON {
            self.start_sound(sound::Origin::None, sound);
        } else {
            self.start_sound(sound::Origin::Mobj(actor), sound);
        }
    }

    fn a_boss_death(&mut self, mo: usize) {
        let ty = self.mobjs[mo].type_;
        if self.mode == Mode::Commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != MT_MANCUBUS && ty != MT_ARACHNOTRON {
                return;
            }
        } else if self.version >= Version::Ultimate {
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
                    if self.gamemap != 8 || ty != MT_SPIDERMASTERMIND {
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
                        if ty != MT_SPIDERMASTERMIND {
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
            if ty == MT_BARON && self.gameepisode != 1 {
                return;
            }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        for t in &self.thinkers {
            if let Thinker::Mobj(i) = t {
                let m2 = &self.mobjs[*i];
                if *i != mo && m2.type_ == ty && m2.health > 0 {
                    return;
                }
            }
        }
        if self.mode == Mode::Commercial {
            if self.gamemap == 7 {
                if ty == MT_MANCUBUS {
                    self.ev_do_floor_tag(666, movers::FloorType::LowerFloorToLowest);
                    return;
                }
                if ty == MT_ARACHNOTRON {
                    self.ev_do_floor_tag(667, movers::FloorType::RaiseToTexture);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, movers::FloorType::LowerFloorToLowest);
                    return;
                }
                4 if self.version >= Version::Ultimate => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, movers::DoorType::BlazeOpen);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, movers::FloorType::LowerFloorToLowest);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, mo: usize) {
        self.mobjs[mo].flags &= !MF_SOLID;
        let ty = self.mobjs[mo].type_;
        for t in &self.thinkers {
            if let Thinker::Mobj(i) = t {
                let m2 = &self.mobjs[*i];
                if *i != mo && m2.type_ == ty && m2.health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door_tag(666, movers::DoorType::Open);
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for t in &self.thinkers {
            if let Thinker::Mobj(i) = t {
                if self.mobjs[*i].type_ == MT_CUBETARGET {
                    self.braintargets.push(*i);
                }
            }
        }
        self.start_sound(sound::Origin::None, SFX_BOSSIT);
    }

    fn brain_rocket(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.rng.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.rng.p_random() * 512;
        self.set_mobj_state(th, S_ICONEXPLOSION1);
        let r = self.rng.p_random() & 7;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
    }

    fn a_brain_scream(&mut self, mo: usize) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_rocket(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(sound::Origin::None, SFX_BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: usize) {
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let x = self.mobjs[mo].x.wrapping_add((a - b).wrapping_mul(2048));
        let y = self.mobjs[mo].y;
        self.brain_rocket(x, y);
    }

    fn a_brain_spit(&mut self, mo: usize) {
        self.brain_easy_toggle = !self.brain_easy_toggle;
        if self.gameskill <= 1 && !self.brain_easy_toggle {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), MT_SPAWNCUBE);
        self.mobjs[newmobj].target = Some(targ);
        let momy = self.mobjs[newmobj].momy;
        let tics = self.info.states[self.mobjs[newmobj].state as usize].tics;
        let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y);
        self.mobjs[newmobj].reactiontime = if momy == 0 || tics == 0 { 0 } else { (dy / momy) / tics };
        self.start_sound(sound::Origin::None, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: usize) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 {
            return;
        }
        let (tx, ty, tz) = match self.mobjs[mo].target {
            Some(t) => (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z),
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.start_sound(sound::Origin::Mobj(fog), SFX_TELEPT);
        let r = self.rng.p_random();
        let type_ = if r < 50 {
            MT_IMP
        } else if r < 90 {
            MT_DEMON
        } else if r < 120 {
            MT_SPECTRE
        } else if r < 130 {
            MT_PAINELEMENTAL
        } else if r < 160 {
            MT_CACODEMON
        } else if r < 162 {
            MT_ARCHVILE
        } else if r < 172 {
            MT_REVENANT
        } else if r < 192 {
            MT_ARACHNOTRON
        } else if r < 222 {
            MT_MANCUBUS
        } else if r < 246 {
            MT_HELLKNIGHT
        } else {
            MT_BARON
        };
        let newmobj = self.spawn_mobj(tx, ty, tz, type_);
        if self.look_for_players(newmobj, true) {
            let ss = self.info.mobjinfo[type_].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    fn a_bfg_spray(&mut self, mo: usize) {
        let src = self.mobjs[mo].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.linetarget else { continue };
            let (x, y, z) = (self.mobjs[lt].x, self.mobjs[lt].y, self.mobjs[lt].z.wrapping_add(self.mobjs[lt].height >> 2));
            self.spawn_mobj(x, y, z, MT_BFGHIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.rng.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, src, src, damage);
        }
    }
}
