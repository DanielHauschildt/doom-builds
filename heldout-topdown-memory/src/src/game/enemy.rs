//! Monster behavior and the action functions of objects (p_enemy).

use super::*;

pub const DI_EAST: i32 = 0;
pub const DI_NORTHEAST: i32 = 1;
pub const DI_NORTH: i32 = 2;
pub const DI_NORTHWEST: i32 = 3;
pub const DI_WEST: i32 = 4;
pub const DI_SOUTHWEST: i32 = 5;
pub const DI_SOUTH: i32 = 6;
pub const DI_SOUTHEAST: i32 = 7;
pub const DI_NODIR: i32 = 8;

const OPPOSITE: [i32; 9] = [DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST, DI_EAST, DI_NORTHEAST, DI_NORTH, DI_NORTHWEST, DI_NODIR];
const DIAGS: [i32; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

const SKULLSPEED: Fixed = 20 * FRACUNIT;
const TRACEANGLE: Angle = 0xc00_0000;
const FATSPREAD: Angle = ANG90 / 8;

impl Game {
    pub fn mobj_action(&mut self, a: Action, mo: MobjId) {
        use Action::*;
        match a {
            None => {}
            BFGSpray => self.a_bfg_spray(mo),
            Explode => {
                let t = self.mo(mo).target;
                self.radius_attack(mo, t, 128)
            }
            Pain => {
                let s = self.info.mobjinfo[self.mo(mo).kind].painsound;
                if s != 0 {
                    self.mobj_sound(mo, s);
                }
            }
            PlayerScream => {
                let s = if self.is_commercial() && self.mo(mo).health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.mobj_sound(mo, s);
            }
            Fall => self.mo_mut(mo).flags &= !MF_SOLID,
            XScream => self.mobj_sound(mo, SFX_SLOP),
            Look => self.a_look(mo),
            Chase => self.a_chase(mo),
            FaceTarget => self.a_face_target(mo),
            PosAttack => self.a_pos_attack(mo),
            Scream => self.a_scream(mo),
            SPosAttack => self.a_spos_attack(mo),
            VileChase => self.a_vile_chase(mo),
            VileStart => self.mobj_sound(mo, SFX_VILATK),
            VileTarget => self.a_vile_target(mo),
            VileAttack => self.a_vile_attack(mo),
            StartFire => {
                self.mobj_sound(mo, SFX_FLAMST);
                self.a_fire(mo)
            }
            Fire => self.a_fire(mo),
            FireCrackle => {
                self.mobj_sound(mo, SFX_FLAME);
                self.a_fire(mo)
            }
            Tracer => self.a_tracer(mo),
            SkelWhoosh => {
                if self.mo(mo).target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                self.mobj_sound(mo, SFX_SKESWG);
            }
            SkelFist => self.a_skel_fist(mo),
            SkelMissile => self.a_skel_missile(mo),
            FatRaise => {
                self.a_face_target(mo);
                self.mobj_sound(mo, SFX_MANATK);
            }
            FatAttack1 => self.a_fat_attack(mo, 1),
            FatAttack2 => self.a_fat_attack(mo, 2),
            FatAttack3 => self.a_fat_attack(mo, 3),
            BossDeath => self.a_boss_death(mo),
            CPosAttack => self.a_cpos_attack(mo),
            CPosRefire => self.a_refire(mo, 40),
            SpidRefire => self.a_refire(mo, 10),
            TroopAttack => self.a_troop_attack(mo),
            SargAttack => self.a_sarg_attack(mo),
            HeadAttack => self.a_head_attack(mo),
            BruisAttack => self.a_bruis_attack(mo),
            SkullAttack => self.a_skull_attack(mo),
            Metal => {
                self.mobj_sound(mo, SFX_METAL);
                self.a_chase(mo)
            }
            BabyMetal => {
                self.mobj_sound(mo, SFX_BSPWLK);
                self.a_chase(mo)
            }
            Hoof => {
                self.mobj_sound(mo, SFX_HOOF);
                self.a_chase(mo)
            }
            BspiAttack => {
                let Some(t) = self.mo(mo).target else { return };
                self.a_face_target(mo);
                self.spawn_missile(mo, t, MT_ARACHPLAZ);
            }
            CyberAttack => {
                let Some(t) = self.mo(mo).target else { return };
                self.a_face_target(mo);
                self.spawn_missile(mo, t, MT_ROCKET);
            }
            PainAttack => {
                if self.mo(mo).target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                let an = self.mo(mo).angle;
                self.a_pain_shoot_skull(mo, an);
            }
            PainDie => {
                self.mo_mut(mo).flags &= !MF_SOLID;
                let an = self.mo(mo).angle;
                self.a_pain_shoot_skull(mo, an.wrapping_add(ANG90));
                self.a_pain_shoot_skull(mo, an.wrapping_add(ANG180));
                self.a_pain_shoot_skull(mo, an.wrapping_add(ANG270));
            }
            KeenDie => self.a_keen_die(mo),
            BrainPain => self.start_sound(SoundOrigin::None, SFX_BOSPN),
            BrainScream => self.a_brain_scream(mo),
            BrainDie => self.exit_level(),
            BrainAwake => self.a_brain_awake(),
            BrainSpit => self.a_brain_spit(mo),
            SpawnSound => {
                self.mobj_sound(mo, SFX_BOSCUB);
                self.a_spawn_fly(mo)
            }
            SpawnFly => self.a_spawn_fly(mo),
            BrainExplode => self.a_brain_explode(mo),
            // weapon actions do nothing for objects
            _ => {}
        }
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let s = &self.level.sectors[sec];
        if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
            return;
        }
        let vc = self.validcount;
        let st = self.soundtarget;
        let s = &mut self.level.sectors[sec];
        s.validcount = vc;
        s.soundtraversed = soundblocks + 1;
        s.soundtarget = st;
        let lines = s.lines.clone();
        for li in lines {
            let check = &self.level.lines[li];
            if check.flags & ML_TWOSIDED == 0 {
                continue;
            }
            let flags = check.flags;
            let (s0, s1) = (check.sidenum[0], check.sidenum[1]);
            self.line_opening(li);
            if self.opening.range <= 0 {
                continue;
            }
            let other = if self.level.sides[s0 as usize].sector == sec {
                self.level.sides[s1 as usize].sector
            } else {
                self.level.sides[s0 as usize].sector
            };
            if flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    /// P_NoiseAlert
    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.sector_of(emitter);
        self.recursive_sound(sec, 0);
    }

    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let Some(pl) = self.mo(actor).target else { return false };
        let a = self.mo(actor);
        let p = self.mo(pl);
        let dist = aprox_distance(p.x - a.x, p.y - a.y);
        if dist >= MELEERANGE - 20 * FRACUNIT + self.info.mobjinfo[p.kind].radius {
            return false;
        }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let Some(t) = self.mo(actor).target else { return false };
        if !self.check_sight(actor, t) {
            return false;
        }
        if self.mo(actor).flags & MF_JUSTHIT != 0 {
            self.mo_mut(actor).flags &= !MF_JUSTHIT;
            return true;
        }
        let a = self.mo(actor);
        if a.reactiontime != 0 {
            return false;
        }
        let tm = self.mo(t);
        let mut dist = aprox_distance(a.x - tm.x, a.y - tm.y) - 64 * FRACUNIT;
        if self.info.mobjinfo[a.kind].meleestate == 0 {
            dist -= 128 * FRACUNIT;
        }
        dist >>= 16;
        let k = a.kind;
        if k == MT_VILE && dist > 14 * 64 {
            return false;
        }
        if k == MT_UNDEAD {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if k == MT_CYBORG || k == MT_SPIDER || k == MT_SKULL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if k == MT_CYBORG && dist > 160 {
            dist = 160;
        }
        self.p_random() >= dist
    }

    /// P_Move
    fn p_move(&mut self, actor: MobjId) -> bool {
        let a = self.mo(actor);
        if a.movedir == DI_NODIR {
            return false;
        }
        let md = a.movedir as usize & 7;
        let speed = self.info.mobjinfo[a.kind].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mo(actor).flags & MF_FLOAT != 0 && self.floatok {
                let tf = self.tmfloorz;
                let m = self.mo_mut(actor);
                if m.z < tf {
                    m.z += FLOATSPEED;
                } else {
                    m.z -= FLOATSPEED;
                }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.spechit.is_empty() {
                return false;
            }
            self.mo_mut(actor).movedir = DI_NODIR;
            let mut good = false;
            while let Some(ld) = self.spechit.pop() {
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        }
        let m = self.mo_mut(actor);
        m.flags &= !MF_INFLOAT;
        if m.flags & MF_FLOAT == 0 {
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        let r = self.p_random() & 15;
        self.mo_mut(actor).movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        let olddir = self.mo(actor).movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mo(t).x.wrapping_sub(self.mo(actor).x);
        let deltay = self.mo(t).y.wrapping_sub(self.mo(actor).y);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT {
            DI_EAST
        } else if deltax < -10 * FRACUNIT {
            DI_WEST
        } else {
            DI_NODIR
        };
        d[2] = if deltay < -10 * FRACUNIT {
            DI_SOUTH
        } else if deltay > 10 * FRACUNIT {
            DI_NORTH
        } else {
            DI_NODIR
        };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.mo_mut(actor).movedir = DIAGS[idx];
            if self.mo(actor).movedir != turnaround && self.try_walk(actor) {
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
            for tdir in DI_EAST..=DI_SOUTHEAST {
                if tdir != turnaround {
                    self.mo_mut(actor).movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (DI_EAST..=DI_SOUTHEAST).rev() {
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

    /// P_LookForPlayers
    pub fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo(actor).lastlook - 1) & 3;
        loop {
            let ll = self.mo(actor).lastlook as usize;
            let mut skip = false;
            if !self.playeringame[ll] {
                skip = true;
            } else {
                let cc = c;
                c += 1;
                if cc == 2 || ll as i32 == stop {
                    return false;
                }
                let pl = &self.players[ll];
                if pl.health <= 0 {
                    skip = true;
                } else if let Some(pmo) = pl.mo {
                    if !self.check_sight(actor, pmo) {
                        skip = true;
                    } else {
                        if !allaround {
                            let a = self.mo(actor);
                            let p = self.mo(pmo);
                            let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                            if an > ANG90 && an < ANG270 {
                                let dist = aprox_distance(p.x - a.x, p.y - a.y);
                                if dist > MELEERANGE {
                                    skip = true;
                                }
                            }
                        }
                        if !skip {
                            self.mo_mut(actor).target = Some(pmo);
                            return true;
                        }
                    }
                } else {
                    skip = true;
                }
            }
            let _ = skip;
            let m = self.mo_mut(actor);
            m.lastlook = (m.lastlook + 1) & 3;
        }
    }

    fn a_keen_die(&mut self, mo: MobjId) {
        self.mo_mut(mo).flags &= !MF_SOLID;
        let kind = self.mo(mo).kind;
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = t {
                let m = &self.mobjs[*id as usize];
                if *id != mo && m.kind == kind && m.health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door_tag(666, DoorType::Open);
    }

    fn a_look(&mut self, actor: MobjId) {
        self.mo_mut(actor).threshold = 0;
        let sec = self.sector_of(actor);
        let targ = self.level.sectors[sec].soundtarget;
        let mut seen = false;
        if let Some(t) = targ {
            if self.mo(t).flags & MF_SHOOTABLE != 0 {
                self.mo_mut(actor).target = Some(t);
                if self.mo(actor).flags & MF_AMBUSH != 0 {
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
        let info = self.info.mobjinfo[self.mo(actor).kind];
        if info.seesound != 0 {
            let sound = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + (self.p_random() % 3) as usize,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + (self.p_random() % 2) as usize,
                s => s,
            };
            let k = self.mo(actor).kind;
            if k == MT_SPIDER || k == MT_CYBORG {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.mobj_sound(actor, sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    pub fn a_chase(&mut self, actor: MobjId) {
        {
            let m = self.mo_mut(actor);
            if m.reactiontime != 0 {
                m.reactiontime -= 1;
            }
        }
        if self.mo(actor).threshold != 0 {
            let t = self.mo(actor).target;
            let dead = match t {
                None => true,
                Some(t) => self.mo(t).health <= 0,
            };
            let m = self.mo_mut(actor);
            if dead {
                m.threshold = 0;
            } else {
                m.threshold -= 1;
            }
        }
        {
            let m = self.mo_mut(actor);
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
        let info = self.info.mobjinfo[self.mo(actor).kind];
        let target = self.mo(actor).target;
        let valid = match target {
            None => false,
            Some(t) => self.mo(t).flags & MF_SHOOTABLE != 0,
        };
        if !valid {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        let target = target.unwrap();
        if self.mo(actor).flags & MF_JUSTATTACKED != 0 {
            self.mo_mut(actor).flags &= !MF_JUSTATTACKED;
            if self.gameskill != Skill::Nightmare && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.mobj_sound(actor, info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut nomissile = false;
        if info.missilestate != 0 {
            if self.gameskill < Skill::Nightmare && !self.fastparm && self.mo(actor).movecount != 0 {
                nomissile = true;
            } else if !self.check_missile_range(actor) {
                nomissile = true;
            } else {
                self.set_mobj_state(actor, info.missilestate);
                self.mo_mut(actor).flags |= MF_JUSTATTACKED;
                return;
            }
        }
        let _ = nomissile;
        if self.netgame && self.mo(actor).threshold == 0 && !self.check_sight(actor, target) {
            if self.look_for_players(actor, true) {
                return;
            }
        }
        self.mo_mut(actor).movecount -= 1;
        if self.mo(actor).movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.mobj_sound(actor, info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        let tm = self.mo(t).clone();
        let m = self.mo_mut(actor);
        m.flags &= !MF_AMBUSH;
        m.angle = point_to_angle2(m.x, m.y, tm.x, tm.y);
        if tm.flags & MF_SHADOW != 0 {
            let a = self.p_random();
            let b = self.p_random();
            let m = self.mo_mut(actor);
            m.angle = m.angle.wrapping_add(((a - b) << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.mobj_sound(actor, SFX_PISTOL);
        let a = self.p_random();
        let b = self.p_random();
        angle = angle.wrapping_add(((a - b) << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target.is_none() {
            return;
        }
        self.mobj_sound(actor, SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 {
            let a = self.p_random();
            let b = self.p_random();
            let angle = bangle.wrapping_add(((a - b) << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target.is_none() {
            return;
        }
        self.mobj_sound(actor, SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        let a = self.p_random();
        let b = self.p_random();
        let angle = bangle.wrapping_add(((a - b) << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let t = self.mo(actor).target;
        let lost = match t {
            None => true,
            Some(t) => self.mo(t).health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let ss = self.info.mobjinfo[self.mo(actor).kind].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn a_troop_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.mobj_sound(actor, SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, t, MT_TROOPSHOT);
    }

    fn a_sarg_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 4;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_head_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, t, MT_HEADSHOT);
    }

    fn a_bruis_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        if self.check_melee_range(actor) {
            self.mobj_sound(actor, SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, t, MT_BRUISERSHOT);
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        self.mo_mut(actor).z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, t, MT_TRACER);
        self.mo_mut(actor).z -= 16 * FRACUNIT;
        let m = self.mo_mut(mo);
        m.x += m.momx;
        m.y += m.momy;
        m.tracer = Some(t);
    }

    fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let a = self.mo(actor).clone();
        self.spawn_puff(a.x, a.y, a.z);
        let th = self.spawn_mobj(a.x - a.momx, a.y - a.momy, a.z, MT_SMOKE);
        self.mo_mut(th).momz = FRACUNIT;
        let r = self.p_random() & 3;
        {
            let m = self.mo_mut(th);
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        let Some(dest) = a.tracer else { return };
        let d = self.mo(dest).clone();
        if d.health <= 0 {
            return;
        }
        let exact = point_to_angle2(a.x, a.y, d.x, d.y);
        let speed = self.info.mobjinfo[a.kind].speed;
        let m = self.mo_mut(actor);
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
        let an = fine(m.angle);
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
        let mut dist = aprox_distance(d.x - m.x, d.y - m.y);
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = (d.z + 40 * FRACUNIT - m.z) / dist;
        if slope < m.momz {
            m.momz -= FRACUNIT / 8;
        } else {
            m.momz += FRACUNIT / 8;
        }
    }

    fn a_skel_fist(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.mobj_sound(actor, SFX_SKEPCH);
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn pit_vile_check(&mut self, thing: MobjId) -> bool {
        let t = self.mo(thing);
        if t.flags & MF_CORPSE == 0 {
            return true;
        }
        if t.tics != -1 {
            return true;
        }
        let info = self.info.mobjinfo[t.kind];
        if info.raisestate == S_NULL {
            return true;
        }
        let maxdist = info.radius + self.info.mobjinfo[MT_VILE].radius;
        if (t.x - self.viletryx).abs() > maxdist || (t.y - self.viletryy).abs() > maxdist {
            return true;
        }
        self.corpsehit = Some(thing);
        {
            let m = self.mo_mut(thing);
            m.momx = 0;
            m.momy = 0;
            m.height <<= 2;
        }
        let (x, y) = (self.mo(thing).x, self.mo(thing).y);
        let check = self.check_position(thing, x, y);
        self.mo_mut(thing).height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let a = self.mo(actor).clone();
        if a.movedir != DI_NODIR {
            let speed = self.info.mobjinfo[a.kind].speed;
            let md = a.movedir as usize & 7;
            self.viletryx = a.x + speed * XSPEED[md];
            self.viletryy = a.y + speed * YSPEED[md];
            let lv = &self.level;
            let xl = (self.viletryx - lv.bmaporgx - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = (self.viletryx - lv.bmaporgx + MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = (self.viletryy - lv.bmaporgy - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = (self.viletryy - lv.bmaporgy + MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = actor;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_vile_check(t)) {
                        let corpse = self.corpsehit.unwrap();
                        let temp = self.mo(actor).target;
                        self.mo_mut(actor).target = Some(corpse);
                        self.a_face_target(actor);
                        self.mo_mut(actor).target = temp;
                        self.set_mobj_state(actor, S_VILE_HEAL1);
                        self.mobj_sound(corpse, SFX_SLOP);
                        let info = self.info.mobjinfo[self.mo(corpse).kind];
                        self.set_mobj_state(corpse, info.raisestate);
                        let m = self.mo_mut(corpse);
                        m.height <<= 2;
                        m.flags = info.flags;
                        m.health = info.spawnhealth;
                        m.target = None;
                        return;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: MobjId) {
        let Some(dest) = self.mo(actor).tracer else { return };
        let Some(tg) = self.mo(actor).target else { return };
        if !self.check_sight(tg, dest) {
            return;
        }
        let d = self.mo(dest).clone();
        let an = fine(d.angle);
        self.unset_thing_position(actor);
        {
            let m = self.mo_mut(actor);
            m.x = d.x + fixed_mul(24 * FRACUNIT, finecosine(an));
            m.y = d.y + fixed_mul(24 * FRACUNIT, finesine(an));
            m.z = d.z;
        }
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        let tm = self.mo(t).clone();
        // the original passes x twice
        let fog = self.spawn_mobj(tm.x, tm.x, tm.z, MT_FIRE);
        self.mo_mut(actor).tracer = Some(fog);
        self.mo_mut(fog).target = Some(actor);
        self.mo_mut(fog).tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.mobj_sound(actor, SFX_BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.mobjinfo[self.mo(t).kind].mass;
        self.mo_mut(t).momz = 1000 * FRACUNIT / mass.max(1);
        let an = fine(self.mo(actor).angle);
        let Some(fire) = self.mo(actor).tracer else { return };
        let tm = self.mo(t).clone();
        {
            let f = self.mo_mut(fire);
            f.x = tm.x - fixed_mul(24 * FRACUNIT, finecosine(an));
            f.y = tm.y - fixed_mul(24 * FRACUNIT, finesine(an));
        }
        self.radius_attack(fire, Some(actor), 70);
    }

    fn set_missile_angle(&mut self, mo: MobjId, angle: Angle) {
        let speed = self.info.mobjinfo[self.mo(mo).kind].speed;
        let m = self.mo_mut(mo);
        m.angle = angle;
        let an = fine(angle);
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    fn a_fat_attack(&mut self, actor: MobjId, which: i32) {
        self.a_face_target(actor);
        let Some(t) = self.mo(actor).target else { return };
        match which {
            1 => {
                let m = self.mo_mut(actor);
                m.angle = m.angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, MT_FATSHOT);
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                let a = self.mo(mo).angle.wrapping_add(FATSPREAD);
                self.set_missile_angle(mo, a);
            }
            2 => {
                let m = self.mo_mut(actor);
                m.angle = m.angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, MT_FATSHOT);
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                let a = self.mo(mo).angle.wrapping_sub(FATSPREAD * 2);
                self.set_missile_angle(mo, a);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                let a = self.mo(mo).angle.wrapping_sub(FATSPREAD / 2);
                self.set_missile_angle(mo, a);
                let mo = self.spawn_missile(actor, t, MT_FATSHOT);
                let a = self.mo(mo).angle.wrapping_add(FATSPREAD / 2);
                self.set_missile_angle(mo, a);
            }
        }
    }

    fn a_skull_attack(&mut self, actor: MobjId) {
        let Some(dest) = self.mo(actor).target else { return };
        self.mo_mut(actor).flags |= MF_SKULLFLY;
        let snd = self.info.mobjinfo[self.mo(actor).kind].attacksound;
        self.mobj_sound(actor, snd);
        self.a_face_target(actor);
        let d = self.mo(dest).clone();
        let m = self.mo_mut(actor);
        let an = fine(m.angle);
        m.momx = fixed_mul(SKULLSPEED, finecosine(an));
        m.momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = aprox_distance(d.x - m.x, d.y - m.y);
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        m.momz = (d.z + (d.height >> 1) - m.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = t {
                if self.mobjs[*id as usize].kind == MT_SKULL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let an = fine(angle);
        let a = self.mo(actor).clone();
        let prestep = 4 * FRACUNIT + 3 * (self.info.mobjinfo[a.kind].radius + self.info.mobjinfo[MT_SKULL].radius) / 2;
        let x = a.x + fixed_mul(prestep, finecosine(an));
        let y = a.y + fixed_mul(prestep, finesine(an));
        let z = a.z + 8 * FRACUNIT;
        let newmobj = self.spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mo(newmobj).x, self.mo(newmobj).y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mo_mut(newmobj).target = a.target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: MobjId) {
        let ds = self.info.mobjinfo[self.mo(actor).kind].deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + (self.p_random() % 3) as usize,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + (self.p_random() % 2) as usize,
            s => s,
        };
        let k = self.mo(actor).kind;
        if k == MT_SPIDER || k == MT_CYBORG {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.mobj_sound(actor, sound);
        }
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let kind = self.mo(mo).kind;
        if self.is_commercial() {
            if self.gamemap != 7 {
                return;
            }
            if kind != MT_FATSO && kind != MT_BABY {
                return;
            }
        } else {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || kind != MT_BRUISER {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || kind != MT_CYBORG {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || kind != MT_SPIDER {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if kind != MT_CYBORG {
                            return;
                        }
                    }
                    8 => {
                        if kind != MT_SPIDER {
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
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = t {
                let m2 = &self.mobjs[*id as usize];
                if *id != mo && m2.kind == kind && m2.health > 0 {
                    return;
                }
            }
        }
        if self.is_commercial() {
            if self.gamemap == 7 {
                if kind == MT_FATSO {
                    self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest);
                    return;
                }
                if kind == MT_BABY {
                    self.ev_do_floor_tag(667, FloorType::RaiseToTexture);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, DoorType::BlazeOpen);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = t {
                if self.mobjs[*id as usize].kind == MT_BOSSTARGET {
                    self.braintargets.push(*id);
                }
            }
        }
        self.start_sound(SoundOrigin::None, SFX_BOSSIT);
    }

    fn brain_rocket(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        let r = self.p_random();
        self.mo_mut(th).momz = r * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let m = self.mo_mut(th);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    fn a_brain_scream(&mut self, mo: MobjId) {
        let (mx, my) = (self.mo(mo).x, self.mo(mo).y);
        let mut x = mx - 196 * FRACUNIT;
        while x < mx + 320 * FRACUNIT {
            self.brain_rocket(x, my - 320 * FRACUNIT);
            x += FRACUNIT * 8;
        }
        self.start_sound(SoundOrigin::None, SFX_BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: MobjId) {
        let a = self.p_random();
        let b = self.p_random();
        let x = self.mo(mo).x + (a - b) * 2048;
        let y = self.mo(mo).y;
        self.brain_rocket(x, y);
    }

    fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain_easy ^= 1;
        if self.gameskill <= Skill::Easy && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, targ, MT_SPAWNSHOT);
        self.mo_mut(newmobj).target = Some(targ);
        let n = self.mo(newmobj).clone();
        let tics = self.info.states[n.state].tics;
        if n.momy != 0 && tics != 0 {
            self.mo_mut(newmobj).reactiontime = ((self.mo(targ).y - self.mo(mo).y) / n.momy) / tics;
        }
        self.start_sound(SoundOrigin::None, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: MobjId) {
        self.mo_mut(mo).reactiontime -= 1;
        if self.mo(mo).reactiontime != 0 {
            return;
        }
        let Some(targ) = self.mo(mo).target else { return };
        let t = self.mo(targ).clone();
        let fog = self.spawn_mobj(t.x, t.y, t.z, MT_SPAWNFIRE);
        self.mobj_sound(fog, SFX_TELEPT);
        let r = self.p_random();
        let kind = if r < 50 {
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
        let newmobj = self.spawn_mobj(t.x, t.y, t.z, kind);
        if self.look_for_players(newmobj, true) {
            let ss = self.info.mobjinfo[kind].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        if !self.mo(newmobj).removed {
            let (x, y) = (self.mo(newmobj).x, self.mo(newmobj).y);
            self.teleport_move(newmobj, x, y);
        }
        self.remove_mobj(mo);
    }

    fn a_bfg_spray(&mut self, mo: MobjId) {
        let Some(src) = self.mo(mo).target else { return };
        for i in 0..40u32 {
            let an = self.mo(mo).angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.linetarget else { continue };
            let l = self.mo(lt).clone();
            self.spawn_mobj(l.x, l.y, l.z + (l.height >> 2), MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, Some(src), Some(src), damage);
        }
    }
}
