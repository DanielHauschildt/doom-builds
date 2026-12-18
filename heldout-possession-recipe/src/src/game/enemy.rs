//! Monsters (chapter 06), with the host rules of VARIANT §5.
use super::*;
use super::map::*;
use super::mobj::*;
use crate::data::tables::*;
use crate::data::tables::Action as A;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
pub const S_VILE_HEAL1: usize = 266;
pub const S_BRAINEXPLODE1: usize = 799;
pub const S_BSPI_CHASE1: usize = 635;
pub const S_BSPI_SIGHT: usize = 634;
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0xc000000;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    #[inline]
    pub fn is_host(&self, id: Id) -> bool { self.mo(id).possessor.is_some() }

    /// Run the action of a state entered by an object.
    pub fn mobj_action(&mut self, id: Id, action: A) {
        let host = self.is_host(id);
        match action {
            A::LookForATarget => if !host { self.a_look(id) },
            A::Chase => if !host { self.a_chase(id) },
            A::ArchVileChase => if !host { self.a_vile_chase(id) },
            A::ChaseWithArachnotronStep => { self.start_sound(Some(id), SFX_BSPWLK); if !host { self.a_chase(id); } }
            A::ChaseWithHoofStep => { self.start_sound(Some(id), SFX_HOOF); if !host { self.a_chase(id); } }
            A::ChaseWithMetalStep => { self.start_sound(Some(id), SFX_METAL); if !host { self.a_chase(id); } }
            A::FaceTarget => self.a_face_target(id),
            A::ZombiemanShot => self.a_pos_attack(id),
            A::ShotgunGuyShot => self.a_spos_attack(id),
            A::ChaingunnerShot => self.a_cpos_attack(id),
            A::ChaingunnerKeepsFiring => self.a_refire(id, 40),
            A::MastermindKeepsFiring => self.a_refire(id, 10),
            A::ImpAttack => self.a_troop_attack(id),
            A::DemonBite => self.a_sarg_attack(id),
            A::CacodemonAttack => self.a_head_attack(id),
            A::BaronAttack => self.a_bruis_attack(id),
            A::CyberdemonRocket => self.a_simple_missile(id, MT_ROCKET),
            A::ArachnotronShot => self.a_simple_missile(id, MT_ARACHPLAZ),
            A::RevenantSwing => { if self.mo(id).target.is_none() { return; } self.a_face_target(id); self.start_sound(Some(id), SFX_SKESWG); }
            A::RevenantPunch => self.a_skel_fist(id),
            A::RevenantLaunch => self.a_skel_missile(id),
            A::Homing => self.a_tracer(id),
            A::MancubusReady => { self.a_face_target(id); self.start_sound(Some(id), SFX_MANATK); }
            A::MancubusVolley1 => self.a_fat_attack(id, 1),
            A::MancubusVolley2 => self.a_fat_attack(id, 2),
            A::MancubusVolley3 => self.a_fat_attack(id, 3),
            A::ArchVileStart => self.start_sound(Some(id), SFX_VILATK),
            A::ArchVileMark => self.a_vile_target(id),
            A::ArchVileBlast => self.a_vile_attack(id),
            A::FireFollows => self.a_fire(id),
            A::FireFollowsWithCrackle => { self.start_sound(Some(id), SFX_FLAME); self.a_fire(id); }
            A::FireStarts => { self.start_sound(Some(id), SFX_FLAMST); self.a_fire(id); }
            A::LostSoulCharge => self.a_skull_attack(id),
            A::PainElementalAttack => {
                if self.mo(id).target.is_none() { return; }
                self.a_face_target(id);
                let a = self.mo(id).angle;
                self.a_pain_shoot_skull(id, a);
            }
            A::PainElementalDeath => {
                self.mo_mut(id).flags &= !MF_SOLID;
                let a = self.mo(id).angle;
                self.a_pain_shoot_skull(id, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(id, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(id, a.wrapping_add(ANG270));
            }
            A::PainSound => { let s = self.info.things[self.mo(id).kind].painsound; if s != 0 { self.start_sound(Some(id), s); } }
            A::BecomePassable => self.mo_mut(id).flags &= !MF_SOLID,
            A::DeathCry => self.a_scream(id),
            A::GibSound => self.start_sound(Some(id), SFX_SLOP),
            A::PlayerDeathCry => {
                let s = if self.gamemode == GameMode::Commercial && self.mo(id).health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.start_sound(Some(id), s);
            }
            A::Explode => { let t = self.mo(id).target; self.radius_attack(id, t, 128); }
            A::LastBoss => self.a_boss_death(id),
            A::LastKeen => self.a_keen_die(id),
            A::IconWakes => self.a_brain_awake(),
            A::IconPain => self.start_sound(None, SFX_BOSPN),
            A::IconDeathExplosions => self.a_brain_scream(id),
            A::IconEndsLevel => self.exit_level(),
            A::IconExplosionAgain => self.a_brain_explode(id),
            A::SpitCube => self.a_brain_spit(id),
            A::CubeFlies => self.a_spawn_fly(id),
            A::CubeFliesWithSound => { self.start_sound(Some(id), SFX_BOSCUB); self.a_spawn_fly(id); }
            A::BfgRays => self.a_bfg_spray(id),
            _ => {}
        }
    }

    /// chapter 06 §1 hearing a shot.
    pub fn noise_alert(&mut self, target: Id, emitter: Id) {
        self.g.validcount = self.g.validcount.wrapping_add(1);
        let sec = self.level.m.subsectors[self.mo(emitter).subsector].sector;
        self.recursive_sound(sec, 0, target);
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32, target: Id) {
        let vc = self.g.validcount;
        {
            let s = &self.level.m.sectors[sec];
            if s.validcount == vc && s.soundtraversed <= soundblocks + 1 { return; }
        }
        {
            let s = &mut self.level.m.sectors[sec];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = Some(target);
        }
        let n = self.level.m.sectors[sec].linecount;
        let start = self.level.m.sectors[sec].lines_start;
        for i in 0..n {
            let li = self.level.m.linebuffer[start + i];
            let line = &self.level.m.lines[li];
            if line.flags & ML_TWOSIDED == 0 { continue; }
            let Some(b) = line.backsector else { continue };
            let fs = &self.level.m.sectors[line.frontsector];
            let bs = &self.level.m.sectors[b];
            let opentop = fs.ceilingheight.min(bs.ceilingheight);
            let openbottom = fs.floorheight.max(bs.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 { continue; }
            let s0 = self.level.m.sides[line.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.level.m.sides[line.sidenum[1] as usize].sector } else { s0 };
            if line.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 { self.recursive_sound(other, 1, target); }
            } else {
                self.recursive_sound(other, soundblocks, target);
            }
        }
    }

    /// §3.1
    pub fn check_melee_range(&mut self, actor: Id) -> bool {
        let Some(pl) = self.mo(actor).target else { return false };
        let a = self.mo(actor);
        let p = self.mo(pl);
        let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.info.things[p.kind].radius { return false; }
        self.check_sight(actor, pl)
    }

    /// §3.2
    fn check_missile_range(&mut self, actor: Id) -> bool {
        let t = self.mo(actor).target.unwrap();
        if !self.check_sight(actor, t) { return false; }
        if self.mo(actor).flags & MF_JUST_HURT != 0 {
            self.mo_mut(actor).flags &= !MF_JUST_HURT;
            return true;
        }
        if self.mo(actor).reactiontime != 0 { return false; }
        let a = self.mo(actor);
        let tm = self.mo(t);
        let mut dist = approx_distance(a.x.wrapping_sub(tm.x), a.y.wrapping_sub(tm.y)).wrapping_sub(64 * FRACUNIT);
        if self.info.things[a.kind].meleestate == 0 { dist = dist.wrapping_sub(128 * FRACUNIT); }
        dist >>= 16;
        let k = a.kind;
        if k == MT_VILE && dist > 14 * 64 { return false; }
        if k == MT_UNDEAD {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if k == MT_CYBORG || k == MT_SPIDER || k == MT_SKULL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if k == MT_CYBORG && dist > 160 { dist = 160; }
        self.rng.p() >= dist
    }

    /// §4.1
    fn p_move(&mut self, actor: Id) -> bool {
        let dir = self.mo(actor).movedir;
        if dir == DI_NODIR { return false; }
        if !(0..8).contains(&dir) { crate::fatal("Weird actor->movedir!"); }
        let speed = self.info.things[self.mo(actor).kind].speed;
        let tryx = self.mo(actor).x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = self.mo(actor).y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mo(actor).flags & MF_FLOATS != 0 && self.g.floatok {
                let fz = self.g.tmfloorz;
                let m = self.mo_mut(actor);
                if m.z < fz { m.z += 4 * FRACUNIT; } else { m.z -= 4 * FRACUNIT; }
                m.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.g.numspechit == 0 { return false; }
            self.mo_mut(actor).movedir = DI_NODIR;
            let mut good = false;
            while self.g.numspechit > 0 {
                self.g.numspechit -= 1;
                let ld = self.g.spechit[self.g.numspechit as usize];
                if self.use_special_line(actor, ld, 0) { good = true; }
            }
            self.g.numspechit -= 1;
            return good;
        }
        self.mo_mut(actor).flags &= !MF_ADJUSTING_HEIGHT;
        if self.mo(actor).flags & MF_FLOATS == 0 { let m = self.mo_mut(actor); m.z = m.floorz; }
        true
    }

    fn try_walk(&mut self, actor: Id) -> bool {
        if !self.p_move(actor) { return false; }
        self.mo_mut(actor).movecount = self.rng.p() & 15;
        true
    }

    /// §4.3
    fn new_chase_dir(&mut self, actor: Id) {
        let Some(t) = self.mo(actor).target else { crate::fatal("P_NewChaseDir: called with no target") };
        let olddir = self.mo(actor).movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mo(t).x.wrapping_sub(self.mo(actor).x);
        let deltay = self.mo(t).y.wrapping_sub(self.mo(actor).y);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT { 0 } else if deltax < -10 * FRACUNIT { 4 } else { DI_NODIR };
        d[2] = if deltay < -10 * FRACUNIT { 6 } else if deltay > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            let dir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mo_mut(actor).movedir = dir;
            if dir != turnaround && self.try_walk(actor) { return; }
        }
        if self.rng.p() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround { d[1] = DI_NODIR; }
        if d[2] == turnaround { d[2] = DI_NODIR; }
        if d[1] != DI_NODIR {
            self.mo_mut(actor).movedir = d[1];
            if self.try_walk(actor) { return; }
        }
        if d[2] != DI_NODIR {
            self.mo_mut(actor).movedir = d[2];
            if self.try_walk(actor) { return; }
        }
        if olddir != DI_NODIR {
            self.mo_mut(actor).movedir = olddir;
            if self.try_walk(actor) { return; }
        }
        if self.rng.p() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mo_mut(actor).movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mo_mut(actor).movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mo_mut(actor).movedir = turnaround;
            if self.try_walk(actor) { return; }
        }
        self.mo_mut(actor).movedir = DI_NODIR;
    }

    /// §2.1
    pub fn look_for_players(&mut self, actor: Id, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo(actor).lastlook - 1) & 3;
        loop {
            let ll = self.mo(actor).lastlook as usize;
            if self.playeringame[ll] {
                if c == 2 || ll as i32 == stop { return false; }
                c += 1;
                let pl = &self.players[ll];
                let health = pl.health;
                if let Some(pmo) = pl.mo {
                    if health > 0 && self.check_sight(actor, pmo) {
                        let mut ok = true;
                        if !allaround {
                            let a = self.mo(actor);
                            let p = self.mo(pmo);
                            let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                            if an > ANG90 && an < ANG270 {
                                let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                                if dist > MELEERANGE { ok = false; }
                            }
                        }
                        if ok {
                            self.mo_mut(actor).target = Some(pmo);
                            return true;
                        }
                    }
                }
            }
            let m = self.mo_mut(actor);
            m.lastlook = (m.lastlook + 1) & 3;
        }
    }

    fn a_look(&mut self, actor: Id) {
        self.mo_mut(actor).threshold = 0;
        let sec = self.level.m.subsectors[self.mo(actor).subsector].sector;
        let targ = self.level.m.sectors[sec].soundtarget;
        let mut seen = false;
        if let Some(t) = targ {
            if self.mo(t).flags & MF_SHOOTABLE != 0 {
                self.mo_mut(actor).target = Some(t);
                if self.mo(actor).flags & MF_AMBUSH != 0 {
                    if self.check_sight(actor, t) { seen = true; }
                } else { seen = true; }
            }
        }
        if !seen && !self.look_for_players(actor, false) { return; }
        let info = self.info.things[self.mo(actor).kind];
        if info.seesound != 0 {
            let sound = match info.seesound {
                s if s == SFX_POSIT1 || s == SFX_POSIT2 || s == SFX_POSIT3 => SFX_POSIT1 + self.rng.p() % 3,
                s if s == SFX_BGSIT1 || s == SFX_BGSIT2 => SFX_BGSIT1 + self.rng.p() % 2,
                s => s,
            };
            let k = self.mo(actor).kind;
            if k == MT_SPIDER || k == MT_CYBORG { self.start_sound(None, sound); } else { self.start_sound(Some(actor), sound); }
        }
        self.set_mobj_state(actor, info.seestate as usize);
    }

    pub fn a_chase(&mut self, actor: Id) {
        {
            let m = self.mo_mut(actor);
            if m.reactiontime != 0 { m.reactiontime -= 1; }
        }
        if self.mo(actor).threshold != 0 {
            let t = self.mo(actor).target;
            let dead = match t { None => true, Some(t) => self.mo(t).health <= 0 };
            if dead { self.mo_mut(actor).threshold = 0; } else { self.mo_mut(actor).threshold -= 1; }
        }
        {
            let m = self.mo_mut(actor);
            if m.movedir < 8 {
                m.angle &= 7 << 29;
                let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
                if delta > 0 { m.angle = m.angle.wrapping_sub(ANG90 / 2); }
                else if delta < 0 { m.angle = m.angle.wrapping_add(ANG90 / 2); }
            }
        }
        let t = self.mo(actor).target;
        if t.is_none() || self.mo(t.unwrap()).flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) { return; }
            let s = self.info.things[self.mo(actor).kind].spawnstate as usize;
            self.set_mobj_state(actor, s);
            return;
        }
        if self.mo(actor).flags & MF_JUST_ATTACKED != 0 {
            self.mo_mut(actor).flags &= !MF_JUST_ATTACKED;
            if self.skill != 4 && !self.fastparm { self.new_chase_dir(actor); }
            return;
        }
        let info = self.info.things[self.mo(actor).kind];
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 { self.start_sound(Some(actor), info.attacksound); }
            self.set_mobj_state(actor, info.meleestate as usize);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.skill < 4 && !self.fastparm && self.mo(actor).movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate as usize);
                self.mo_mut(actor).flags |= MF_JUST_ATTACKED;
                return;
            }
        }
        if self.netgame && self.mo(actor).threshold == 0 {
            let t = self.mo(actor).target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) { return; }
        }
        self.mo_mut(actor).movecount -= 1;
        if self.mo(actor).movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.rng.p() < 3 {
            self.start_sound(Some(actor), info.activesound);
        }
    }

    /// §6.1 facing; for a host only the ambush flag goes (VARIANT §5).
    pub fn a_face_target(&mut self, actor: Id) {
        let Some(t) = self.mo(actor).target else { return };
        self.mo_mut(actor).flags &= !MF_AMBUSH;
        if self.is_host(actor) { return; }
        let (ax, ay) = (self.mo(actor).x, self.mo(actor).y);
        let (tx, ty, shadow) = { let m = self.mo(t); (m.x, m.y, m.flags & MF_SHADOWED != 0) };
        let mut an = point_to_angle2(ax, ay, tx, ty);
        if shadow { an = an.wrapping_add((self.rng.spread(21)) as u32); }
        self.mo_mut(actor).angle = an;
    }

    fn bullet(&mut self, actor: Id, bangle: Angle, slope: Fixed) {
        let angle = bangle.wrapping_add(self.rng.spread(20) as u32);
        let damage = (self.rng.p() % 5 + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_pos_attack(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        let angle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound(Some(actor), SFX_PISTOL);
        self.bullet(actor, angle, slope);
    }

    fn a_spos_attack(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.start_sound(Some(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 { self.bullet(actor, bangle, slope); }
    }

    fn a_cpos_attack(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.start_sound(Some(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        self.bullet(actor, bangle, slope);
    }

    fn a_refire(&mut self, actor: Id, chance: i32) {
        if let Some(p) = self.mo(actor).possessor {
            // VARIANT §5: keeps firing while fire is pressed.
            self.mo_mut(actor).flags &= !MF_AMBUSH;
            if self.players[p].cmd.buttons & BT_ATTACK == 0 || self.players[p].cmd.buttons & BT_SPECIAL != 0 {
                let s = self.info.things[self.mo(actor).kind].seestate as usize;
                self.set_mobj_state(actor, s);
            }
            return;
        }
        self.a_face_target(actor);
        if self.rng.p() < chance { return; }
        let t = self.mo(actor).target;
        let lost = match t { None => true, Some(t) => self.mo(t).health <= 0 || !self.check_sight(actor, t) };
        if lost {
            let s = self.info.things[self.mo(actor).kind].seestate as usize;
            self.set_mobj_state(actor, s);
        }
    }

    /// Launch a missile at the target: by the monster rule, or for a host by the player rule (VARIANT §5).
    fn launch(&mut self, actor: Id, kind: usize) -> Id {
        if self.is_host(actor) {
            self.spawn_player_missile(actor, kind)
        } else {
            let t = self.mo(actor).target;
            self.spawn_missile(actor, t, kind)
        }
    }

    fn a_troop_attack(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound(Some(actor), SFX_CLAW);
            let damage = (self.rng.p() % 8 + 1) * 3;
            let t = self.mo(actor).target.unwrap();
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.launch(actor, MT_TROOPSHOT);
    }

    fn a_sarg_attack(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.rng.p() % 10 + 1) * 4;
            let t = self.mo(actor).target.unwrap();
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_head_attack(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.rng.p() % 6 + 1) * 10;
            let t = self.mo(actor).target.unwrap();
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.launch(actor, MT_HEADSHOT);
    }

    fn a_bruis_attack(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        if self.check_melee_range(actor) {
            self.start_sound(Some(actor), SFX_CLAW);
            let damage = (self.rng.p() % 8 + 1) * 10;
            let t = self.mo(actor).target.unwrap();
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.launch(actor, MT_BRUISERSHOT);
    }

    fn a_simple_missile(&mut self, actor: Id, kind: usize) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        self.launch(actor, kind);
    }

    fn a_skel_fist(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.rng.p() % 10 + 1) * 6;
            self.start_sound(Some(actor), SFX_SKEPCH);
            let t = self.mo(actor).target.unwrap();
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_skel_missile(&mut self, actor: Id) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        self.mo_mut(actor).z += 16 * FRACUNIT;
        let mo = self.launch(actor, MT_TRACER);
        self.mo_mut(actor).z -= 16 * FRACUNIT;
        let t = self.mo(actor).target;
        let m = self.mo_mut(mo);
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = t;
    }

    fn a_tracer(&mut self, actor: Id) {
        if self.gametic & 3 != 0 { return; }
        let (x, y, z, mx, my) = { let m = self.mo(actor); (m.x, m.y, m.z, m.momx, m.momy) };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mo_mut(th).momz = FRACUNIT;
        let r = self.rng.p() & 3;
        { let t = self.mo_mut(th); t.tics -= r; if t.tics < 1 { t.tics = 1; } }
        let Some(dest) = self.mo(actor).tracer else { return };
        if self.mo(dest).health <= 0 { return; }
        let (dx, dy, dz) = { let d = self.mo(dest); (d.x, d.y, d.z) };
        let exact = point_to_angle2(x, y, dx, dy);
        {
            let m = self.mo_mut(actor);
            if exact != m.angle {
                if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                    m.angle = m.angle.wrapping_sub(TRACEANGLE);
                    if exact.wrapping_sub(m.angle) < 0x8000_0000 { m.angle = exact; }
                } else {
                    m.angle = m.angle.wrapping_add(TRACEANGLE);
                    if exact.wrapping_sub(m.angle) > 0x8000_0000 { m.angle = exact; }
                }
            }
        }
        let speed = self.info.things[self.mo(actor).kind].speed;
        let f = fine(self.mo(actor).angle);
        let m = self.mo_mut(actor);
        m.momx = fmul(speed, finecosine(f));
        m.momy = fmul(speed, finesine(f));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= speed;
        if dist < 1 { dist = 1; }
        let slope = (dz.wrapping_add(40 * FRACUNIT).wrapping_sub(m.z)) / dist;
        if slope < m.momz { m.momz -= FRACUNIT / 8; } else { m.momz += FRACUNIT / 8; }
    }

    fn turn_shot(&mut self, mo: Id, delta: i32) {
        let speed = self.info.things[self.mo(mo).kind].speed;
        let m = self.mo_mut(mo);
        m.angle = m.angle.wrapping_add(delta as u32);
        let f = fine(m.angle);
        m.momx = fmul(speed, finecosine(f));
        m.momy = fmul(speed, finesine(f));
    }

    fn a_fat_attack(&mut self, actor: Id, volley: i32) {
        self.a_face_target(actor);
        let sp = FATSPREAD as i32;
        match volley {
            1 => {
                { let m = self.mo_mut(actor); m.angle = m.angle.wrapping_add(FATSPREAD); }
                self.launch(actor, MT_FATSHOT);
                let mo = self.launch(actor, MT_FATSHOT);
                self.turn_shot(mo, sp);
            }
            2 => {
                { let m = self.mo_mut(actor); m.angle = m.angle.wrapping_sub(FATSPREAD); }
                self.launch(actor, MT_FATSHOT);
                let mo = self.launch(actor, MT_FATSHOT);
                self.turn_shot(mo, -sp * 2);
            }
            _ => {
                let mo = self.launch(actor, MT_FATSHOT);
                self.turn_shot(mo, -sp / 2);
                let mo = self.launch(actor, MT_FATSHOT);
                self.turn_shot(mo, sp / 2);
            }
        }
    }

    fn a_vile_chase(&mut self, actor: Id) {
        let dir = self.mo(actor).movedir;
        if dir != DI_NODIR {
            let speed = self.info.things[self.mo(actor).kind].speed;
            let tryx = self.mo(actor).x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
            let tryy = self.mo(actor).y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
            let (ox, oy) = (self.level.m.bmaporgx, self.level.m.bmaporgy);
            let xl = (tryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2)) >> 23;
            let xh = (tryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2)) >> 23;
            let yl = (tryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2)) >> 23;
            let yh = (tryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2)) >> 23;
            for bx in xl..=xh {
                for by in yl..=yh {
                    let mut found = None;
                    self.block_things(bx, by, |g, t| {
                        if g.vile_check(t, tryx, tryy) { found = Some(t); false } else { true }
                    });
                    if let Some(corpse) = found {
                        let temp = self.mo(actor).target;
                        self.mo_mut(actor).target = Some(corpse);
                        self.a_face_target(actor);
                        self.mo_mut(actor).target = temp;
                        self.set_mobj_state(actor, S_VILE_HEAL1);
                        self.start_sound(Some(corpse), SFX_SLOP);
                        let info = self.info.things[self.mo(corpse).kind];
                        self.set_mobj_state(corpse, info.raisestate as usize);
                        let c = self.mo_mut(corpse);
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

    fn vile_check(&mut self, thing: Id, tryx: Fixed, tryy: Fixed) -> bool {
        let t = self.mo(thing);
        if t.flags & MF_CORPSE == 0 { return false; }
        if t.tics != -1 { return false; }
        let info = self.info.things[t.kind];
        if info.raisestate == 0 { return false; }
        let maxdist = info.radius + self.info.things[MT_VILE].radius;
        if (t.x.wrapping_sub(tryx)).wrapping_abs() > maxdist || (t.y.wrapping_sub(tryy)).wrapping_abs() > maxdist { return false; }
        { let m = self.mo_mut(thing); m.momx = 0; m.momy = 0; m.height = m.height.wrapping_shl(2); }
        let (x, y) = (self.mo(thing).x, self.mo(thing).y);
        let check = self.check_position(thing, x, y);
        { let m = self.mo_mut(thing); m.height >>= 2; }
        check
    }

    fn a_fire(&mut self, actor: Id) {
        let Some(dest) = self.mo(actor).tracer else { return };
        let Some(vile) = self.mo(actor).target else { return };
        if !self.check_sight(vile, dest) { return; }
        let (dx, dy, dz, da) = { let d = self.mo(dest); (d.x, d.y, d.z, d.angle) };
        let an = fine(da);
        self.unset_thing_position(actor);
        {
            let m = self.mo_mut(actor);
            m.x = dx.wrapping_add(fmul(24 * FRACUNIT, finecosine(an)));
            m.y = dy.wrapping_add(fmul(24 * FRACUNIT, finesine(an)));
            m.z = dz;
        }
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: Id) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mo(t).x, self.mo(t).z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mo_mut(actor).tracer = Some(fog);
        self.mo_mut(fog).target = Some(actor);
        self.mo_mut(fog).tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: Id) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) { return; }
        self.start_sound(Some(actor), SFX_BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.things[self.mo(t).kind].mass;
        self.mo_mut(t).momz = 1000 * FRACUNIT / mass;
        let an = fine(self.mo(actor).angle);
        let Some(fire) = self.mo(actor).tracer else { return };
        let (tx, ty) = (self.mo(t).x, self.mo(t).y);
        {
            let f = self.mo_mut(fire);
            f.x = tx.wrapping_sub(fmul(24 * FRACUNIT, finecosine(an)));
            f.y = ty.wrapping_sub(fmul(24 * FRACUNIT, finesine(an)));
        }
        self.radius_attack(fire, Some(actor), 70);
    }

    fn a_skull_attack(&mut self, actor: Id) {
        let Some(dest) = self.mo(actor).target else { return };
        self.mo_mut(actor).flags |= MF_CHARGING;
        let s = self.info.things[self.mo(actor).kind].attacksound;
        self.start_sound(Some(actor), s);
        self.a_face_target(actor);
        let an = fine(self.mo(actor).angle);
        let (dx, dy, dz, dh) = { let d = self.mo(dest); (d.x, d.y, d.z, d.height) };
        let m = self.mo_mut(actor);
        m.momx = fmul(SKULLSPEED, finecosine(an));
        m.momy = fmul(SKULLSPEED, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= SKULLSPEED;
        if dist < 1 { dist = 1; }
        m.momz = (dz.wrapping_add(dh >> 1).wrapping_sub(m.z)) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: Id, angle: Angle) {
        let mut count = 0;
        for t in self.level.thinkers.iter() {
            if let Thinker::Mobj(m) = t { if self.level.mobjs[*m].kind == MT_SKULL { count += 1; } }
        }
        if count > 20 { return; }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info.things[self.mo(actor).kind].radius + self.info.things[MT_SKULL].radius) / 2;
        let (ax, ay, az) = { let a = self.mo(actor); (a.x, a.y, a.z) };
        let x = ax.wrapping_add(fmul(prestep, finecosine(an)));
        let y = ay.wrapping_add(fmul(prestep, finesine(an)));
        let z = az.wrapping_add(8 * FRACUNIT);
        let n = self.spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mo(n).x, self.mo(n).y);
        if !self.try_move(n, nx, ny) {
            self.damage_mobj(n, Some(actor), Some(actor), 10000);
            return;
        }
        self.mo_mut(n).target = self.mo(actor).target;
        self.a_skull_attack(n);
    }

    fn a_scream(&mut self, actor: Id) {
        let ds = self.info.things[self.mo(actor).kind].deathsound;
        if ds == 0 { return; }
        let sound = if ds == SFX_PODTH1 || ds == SFX_PODTH2 || ds == SFX_PODTH3 { SFX_PODTH1 + self.rng.p() % 3 }
            else if ds == SFX_BGDTH1 || ds == SFX_BGDTH2 { SFX_BGDTH1 + self.rng.p() % 2 } else { ds };
        let k = self.mo(actor).kind;
        if k == MT_SPIDER || k == MT_CYBORG { self.start_sound(None, sound); } else { self.start_sound(Some(actor), sound); }
    }

    fn others_alive(&self, actor: Id) -> bool {
        let k = self.mo(actor).kind;
        self.level.thinkers.iter().any(|t| matches!(t, Thinker::Mobj(m) if *m != actor && self.level.mobjs[*m].kind == k && self.level.mobjs[*m].health > 0))
    }

    fn a_boss_death(&mut self, actor: Id) {
        let k = self.mo(actor).kind;
        if self.gamemode == GameMode::Commercial {
            if self.map != 7 { return; }
            if k != MT_FATSO && k != MT_BABY { return; }
        } else {
            let ultimate = self.version >= Version::Ultimate;
            if ultimate {
                match self.episode {
                    1 => if self.map != 8 || k != MT_BRUISER { return; },
                    2 => if self.map != 8 || k != MT_CYBORG { return; },
                    3 => if self.map != 8 || k != MT_SPIDER { return; },
                    4 => match self.map { 6 => if k != MT_CYBORG { return; }, 8 => if k != MT_SPIDER { return; }, _ => return },
                    _ => if self.map != 8 { return; },
                }
            } else {
                if self.map != 8 { return; }
                if k == MT_BRUISER && self.episode != 1 { return; }
            }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) { return; }
        if self.others_alive(actor) { return; }
        if self.gamemode == GameMode::Commercial {
            if self.map == 7 {
                if k == MT_FATSO { self.ev_do_floor_tag(666, floors::FloorType::LowerFloorToLowest); return; }
                if k == MT_BABY { self.ev_do_floor_tag(667, floors::FloorType::RaiseToTexture); return; }
            }
        } else {
            match self.episode {
                1 => { self.ev_do_floor_tag(666, floors::FloorType::LowerFloorToLowest); return; }
                4 => match self.map {
                    6 => { self.ev_do_door_tag(666, doors::DoorType::BlazeOpen); return; }
                    8 => { self.ev_do_floor_tag(666, floors::FloorType::LowerFloorToLowest); return; }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, actor: Id) {
        self.mo_mut(actor).flags &= !MF_SOLID;
        if self.others_alive(actor) { return; }
        self.ev_do_door_tag(666, doors::DoorType::Open);
    }

    fn a_brain_awake(&mut self) {
        self.level.braintargets.clear();
        self.level.braintargeton = 0;
        for t in self.level.thinkers.clone() {
            if let Thinker::Mobj(m) = t { if self.mo(m).kind == MT_BOSSTARGET { self.level.braintargets.push(m); } }
        }
        self.start_sound(None, SFX_BOSSIT);
    }

    fn brain_rocket(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.rng.p() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mo_mut(th).momz = self.rng.p() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.rng.p() & 7;
        let t = self.mo_mut(th);
        t.tics -= r;
        if t.tics < 1 { t.tics = 1; }
    }

    fn a_brain_scream(&mut self, mo: Id) {
        let (mx, my) = (self.mo(mo).x, self.mo(mo).y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            self.brain_rocket(x, my.wrapping_sub(320 * FRACUNIT));
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(None, SFX_BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: Id) {
        let s = self.rng.spread(11);
        let (mx, my) = (self.mo(mo).x, self.mo(mo).y);
        self.brain_rocket(mx.wrapping_add(s), my);
    }

    fn a_brain_spit(&mut self, mo: Id) {
        self.g.brain_easy = !self.g.brain_easy;
        if self.skill <= 1 && !self.g.brain_easy { return; }
        if self.level.braintargets.is_empty() { return; }
        let targ = self.level.braintargets[self.level.braintargeton];
        self.level.braintargeton = (self.level.braintargeton + 1) % self.level.braintargets.len();
        let n = self.spawn_missile(mo, Some(targ), MT_SPAWNSHOT);
        self.mo_mut(n).target = Some(targ);
        let dy = self.mo(targ).y.wrapping_sub(self.mo(mo).y);
        let my = self.mo(n).momy;
        let tics = self.info.states[self.mo(n).state].tics;
        if my != 0 && tics != 0 { self.mo_mut(n).reactiontime = (dy / my) / tics; }
        self.start_sound(None, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: Id) {
        self.mo_mut(mo).reactiontime -= 1;
        if self.mo(mo).reactiontime != 0 { return; }
        let (tx, ty, tz) = match self.mo(mo).target { Some(t) => { let m = self.mo(t); (m.x, m.y, m.z) } None => (0, 0, 0) };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.start_sound(Some(fog), SFX_TELEPT);
        let r = self.rng.p();
        let kind = if r < 50 { MT_TROOP } else if r < 90 { MT_SERGEANT } else if r < 120 { MT_SHADOWS } else if r < 130 { MT_PAIN }
            else if r < 160 { MT_HEAD } else if r < 162 { MT_VILE } else if r < 172 { MT_UNDEAD } else if r < 192 { MT_BABY }
            else if r < 222 { MT_FATSO } else if r < 246 { MT_KNIGHT } else { MT_BRUISER };
        let n = self.spawn_mobj(tx, ty, tz, kind);
        if self.look_for_players(n, true) {
            let s = self.info.things[kind].seestate as usize;
            self.set_mobj_state(n, s);
        }
        let (nx, ny) = (self.mo(n).x, self.mo(n).y);
        self.teleport_move(n, nx, ny);
        self.remove_mobj(mo);
    }

    /// chapter 07 §3.7 BFG rays (an object action).
    fn a_bfg_spray(&mut self, mo: Id) {
        let shooter = self.mo(mo).target;
        let mangle = self.mo(mo).angle;
        for i in 0..40u32 {
            let an = mangle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            let f = fine(an);
            match shooter {
                Some(s) => { self.aim_line_attack(s, an, 16 * 64 * FRACUNIT); }
                None => { self.aim_from(None, 0, 0, 0, 0, an, 16 * 64 * FRACUNIT, f); }
            }
            let Some(lt) = self.g.linetarget else { continue };
            let (x, y, z, h) = { let m = self.mo(lt); (m.x, m.y, m.z, m.height) };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 { damage += (self.rng.p() & 7) + 1; }
            self.damage_mobj(lt, shooter, shooter, damage);
        }
    }
}
