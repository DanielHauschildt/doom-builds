//! Monster AI and action functions (spec chapter 06).
use crate::fixed::*;
use crate::game::*;
use crate::level::*;
use crate::maputl::ThingFn;
use crate::mobj::*;
use crate::tables::*;

pub const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const SKULLSPEED: i32 = 20 * FRACUNIT;
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0x0C00_0000;

impl Game {
    pub fn call_mobj_action(&mut self, a: Action, mo: usize) {
        use Action::*;
        match a {
            A_Look => self.a_look(mo),
            A_Chase => self.a_chase(mo),
            A_FaceTarget => self.a_face_target(mo),
            A_PosAttack => self.a_pos_attack(mo),
            A_SPosAttack => self.a_spos_attack(mo),
            A_CPosAttack => self.a_cpos_attack(mo),
            A_CPosRefire => self.a_refire_mon(mo, 40),
            A_SpidRefire => self.a_refire_mon(mo, 10),
            A_BspiAttack => {
                if let Some(t) = self.mobjs[mo].target {
                    self.a_face_target(mo);
                    self.p_spawn_missile(mo, t, MT_ARACHPLAZ);
                }
            }
            A_TroopAttack => self.a_melee_or_missile(mo, Some(sfx_claw), 8, 3, MT_TROOPSHOT, true),
            A_HeadAttack => self.a_melee_or_missile(mo, Option::None, 6, 10, MT_HEADSHOT, true),
            A_BruisAttack => self.a_melee_or_missile(mo, Some(sfx_claw), 8, 10, MT_BRUISERSHOT, false),
            A_SargAttack => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                if self.p_check_melee_range(mo) {
                    let d = ((self.p_random() % 10) + 1) * 4;
                    let t = self.mobjs[mo].target.unwrap();
                    self.p_damage_mobj(t, Some(mo), Some(mo), d);
                }
            }
            A_CyberAttack => {
                if let Some(t) = self.mobjs[mo].target {
                    self.a_face_target(mo);
                    self.p_spawn_missile(mo, t, MT_ROCKET);
                }
            }
            A_SkelMissile => self.a_skel_missile(mo),
            A_Tracer => self.a_tracer(mo),
            A_SkelWhoosh => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    self.start_sound_mo(mo, sfx_skeswg);
                }
            }
            A_SkelFist => {
                if self.mobjs[mo].target.is_none() {
                    return;
                }
                self.a_face_target(mo);
                if self.p_check_melee_range(mo) {
                    let d = ((self.p_random() % 10) + 1) * 6;
                    self.start_sound_mo(mo, sfx_skepch);
                    let t = self.mobjs[mo].target.unwrap();
                    self.p_damage_mobj(t, Some(mo), Some(mo), d);
                }
            }
            A_VileChase => self.a_vile_chase(mo),
            A_VileStart => self.start_sound_mo(mo, sfx_vilatk),
            A_VileTarget => self.a_vile_target(mo),
            A_VileAttack => self.a_vile_attack(mo),
            A_StartFire => {
                self.start_sound_mo(mo, sfx_flamst);
                self.a_fire(mo);
            }
            A_Fire => self.a_fire(mo),
            A_FireCrackle => {
                self.start_sound_mo(mo, sfx_flame);
                self.a_fire(mo);
            }
            A_FatRaise => {
                self.a_face_target(mo);
                self.start_sound_mo(mo, sfx_manatk);
            }
            A_FatAttack1 => self.a_fat_attack(mo, 1),
            A_FatAttack2 => self.a_fat_attack(mo, 2),
            A_FatAttack3 => self.a_fat_attack(mo, 3),
            A_SkullAttack => self.a_skull_attack(mo),
            A_PainAttack => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    let a = self.mobjs[mo].angle;
                    self.a_pain_shoot_skull(mo, a);
                }
            }
            A_PainDie => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let a = self.mobjs[mo].angle;
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG90));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG180));
                self.a_pain_shoot_skull(mo, a.wrapping_add(ANG270));
            }
            A_Scream => self.a_scream(mo),
            A_XScream => self.start_sound_mo(mo, sfx_slop),
            A_Pain => {
                let s = self.mobjinfo[self.mobjs[mo].type_].painsound;
                if s != 0 {
                    self.start_sound_mo(mo, s);
                }
            }
            A_Fall => self.mobjs[mo].flags &= !MF_SOLID,
            A_Explode => {
                let t = self.mobjs[mo].target;
                self.p_radius_attack(mo, t, 128);
            }
            A_PlayerScream => {
                let mut s = sfx_pldeth;
                if self.gamemode == GameMode::Commercial && self.mobjs[mo].health < -50 {
                    s = sfx_pdiehi;
                }
                self.start_sound_mo(mo, s);
            }
            A_BossDeath => self.a_boss_death(mo),
            A_KeenDie => self.a_keen_die(mo),
            A_Hoof => {
                self.start_sound_mo(mo, sfx_hoof);
                self.a_chase(mo);
            }
            A_Metal => {
                self.start_sound_mo(mo, sfx_metal);
                self.a_chase(mo);
            }
            A_BabyMetal => {
                self.start_sound_mo(mo, sfx_bspwlk);
                self.a_chase(mo);
            }
            A_BrainAwake => {
                self.braintargets.clear();
                self.braintargeton = 0;
                let mut t = self.thinkers[0].next;
                while t != 0 {
                    if self.thinkers[t].func == ThinkFn::Active {
                        if let TData::Mobj(m) = self.thinkers[t].data {
                            if self.mobjs[m].type_ == MT_BOSSTARGET {
                                self.braintargets.push(m);
                            }
                        }
                    }
                    t = self.thinkers[t].next;
                }
                self.start_sound(SoundOrigin::None, sfx_bossit);
            }
            A_BrainPain => self.start_sound(SoundOrigin::None, sfx_bospn),
            A_BrainScream => self.a_brain_scream(mo),
            A_BrainExplode => self.a_brain_explode(mo),
            A_BrainDie => self.g_exit_level(),
            A_BrainSpit => self.a_brain_spit(mo),
            A_SpawnSound => {
                self.start_sound_mo(mo, sfx_boscub);
                self.a_spawn_fly(mo);
            }
            A_SpawnFly => self.a_spawn_fly(mo),
            A_BFGSpray => self.a_bfg_spray(mo),
            _ => {} // psprite actions are not called on mobjs
        }
    }

    pub fn p_noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.mo_sector(emitter);
        self.p_recursive_sound(sec, 0);
    }

    fn p_recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let s = &self.lv.sectors[sec];
        if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
            return;
        }
        let s = &mut self.lv.sectors[sec];
        s.validcount = self.validcount;
        s.soundtraversed = soundblocks + 1;
        s.soundtarget = self.soundtarget;
        let n = self.lv.sectors[sec].lines.len();
        for i in 0..n {
            let li = self.lv.sectors[sec].lines[i];
            let check = self.lv.lines[li];
            if check.flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.p_line_opening(li);
            if self.openrange <= 0 {
                continue;
            }
            let other = if self.lv.sides[check.sidenum[0] as usize].sector == sec {
                self.lv.sides[check.sidenum[1] as usize].sector
            } else {
                self.lv.sides[check.sidenum[0] as usize].sector
            };
            if check.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.p_recursive_sound(other, 1);
                }
            } else {
                self.p_recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn p_check_melee_range(&mut self, actor: usize) -> bool {
        let Some(pl) = self.mobjs[actor].target else { return false };
        let a = &self.mobjs[actor];
        let p = &self.mobjs[pl];
        let dist = aprox_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.type_].radius {
            return false;
        }
        self.p_check_sight(actor, pl)
    }

    fn p_check_missile_range(&mut self, actor: usize) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.p_check_sight(actor, t) {
            return false;
        }
        if self.mobjs[actor].flags & MF_JUSTHIT != 0 {
            self.mobjs[actor].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mobjs[actor].reactiontime != 0 {
            return false;
        }
        let a = &self.mobjs[actor];
        let tm = &self.mobjs[t];
        let mut dist = aprox_distance(a.x.wrapping_sub(tm.x), a.y.wrapping_sub(tm.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.type_].meleestate == 0 {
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

    fn p_move(&mut self, actor: usize) -> bool {
        let md = self.mobjs[actor].movedir;
        if md == DI_NODIR {
            return false;
        }
        if md as u32 >= 8 {
            panic!("Weird actor->movedir!");
        }
        let a = &self.mobjs[actor];
        let speed = self.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.p_try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.floatok {
                let m = &mut self.mobjs[actor];
                if m.z < self.tmfloorz {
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
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let old = self.numspechit;
                self.numspechit -= 1;
                if old == 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                if self.p_use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mobjs[actor].flags &= !MF_INFLOAT;
        }
        if self.mobjs[actor].flags & MF_FLOAT == 0 {
            self.mobjs[actor].z = self.mobjs[actor].floorz;
        }
        true
    }

    fn p_try_walk(&mut self, actor: usize) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        self.mobjs[actor].movecount = self.p_random() & 15;
        true
    }

    fn p_new_chase_dir(&mut self, actor: usize) {
        let target = self.mobjs[actor].target.expect("P_NewChaseDir: called with no target");
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.mobjs[target].x.wrapping_sub(self.mobjs[actor].x);
        let deltay = self.mobjs[target].y.wrapping_sub(self.mobjs[actor].y);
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
            if self.mobjs[actor].movedir != turnaround && self.p_try_walk(actor) {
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
            if self.p_try_walk(actor) {
                return;
            }
        }
        if d2 != DI_NODIR {
            self.mobjs[actor].movedir = d2;
            if self.p_try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor].movedir = olddir;
            if self.p_try_walk(actor) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.p_try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.p_try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[actor].movedir = turnaround;
            if self.p_try_walk(actor) {
                return;
            }
        }
        self.mobjs[actor].movedir = DI_NODIR;
    }

    pub fn p_look_for_players(&mut self, actor: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook as usize;
            'next: {
                if !self.playeringame[ll] {
                    break 'next;
                }
                let cc = c;
                c += 1;
                if cc == 2 || ll as i32 == stop {
                    return false;
                }
                if self.players[ll].health <= 0 {
                    break 'next;
                }
                let pmo = self.players[ll].mo.unwrap();
                if !self.p_check_sight(actor, pmo) {
                    break 'next;
                }
                if !allaround {
                    let a = &self.mobjs[actor];
                    let p = &self.mobjs[pmo];
                    let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 {
                        let dist = aprox_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                        if dist > MELEERANGE {
                            break 'next;
                        }
                    }
                }
                self.mobjs[actor].target = Some(pmo);
                return true;
            }
            self.mobjs[actor].lastlook = (self.mobjs[actor].lastlook + 1) & 3;
        }
    }

    fn a_keen_die(&mut self, mo: usize) {
        self.mobjs[mo].flags &= !MF_SOLID;
        let ty = self.mobjs[mo].type_;
        let mut t = self.thinkers[0].next;
        while t != 0 {
            if self.thinkers[t].func == ThinkFn::Active {
                if let TData::Mobj(m) = self.thinkers[t].data {
                    if m != mo && self.mobjs[m].type_ == ty && self.mobjs[m].health > 0 {
                        return;
                    }
                }
            }
            t = self.thinkers[t].next;
        }
        self.ev_do_door_tag(666, crate::spec::DOOR_OPEN);
    }

    fn a_look(&mut self, actor: usize) {
        self.mobjs[actor].threshold = 0;
        let sec = self.mo_sector(actor);
        let targ = self.lv.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor].target = Some(t);
                if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                    if self.p_check_sight(actor, t) {
                        seeyou = true;
                    }
                } else {
                    seeyou = true;
                }
            }
        }
        if !seeyou && !self.p_look_for_players(actor, false) {
            return;
        }
        let info = self.mobjinfo[self.mobjs[actor].type_];
        if info.seesound != 0 {
            let sound = match info.seesound {
                s if s == sfx_posit1 || s == sfx_posit2 || s == sfx_posit3 => sfx_posit1 + self.p_random() % 3,
                s if s == sfx_bgsit1 || s == sfx_bgsit2 => sfx_bgsit1 + self.p_random() % 2,
                s => s,
            };
            let ty = self.mobjs[actor].type_;
            if ty == MT_SPIDER || ty == MT_CYBORG {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound_mo(actor, sound);
            }
        }
        self.p_set_mobj_state(actor, info.seestate as usize);
    }

    pub fn a_chase(&mut self, actor: usize) {
        {
            let a = &mut self.mobjs[actor];
            if a.reactiontime != 0 {
                a.reactiontime -= 1;
            }
        }
        if self.mobjs[actor].threshold != 0 {
            let dead = match self.mobjs[actor].target {
                None => true,
                Some(t) => self.mobjs[t].health <= 0,
            };
            if dead {
                self.mobjs[actor].threshold = 0;
            } else {
                self.mobjs[actor].threshold -= 1;
            }
        }
        {
            let a = &mut self.mobjs[actor];
            if a.movedir < 8 {
                a.angle &= 0xE000_0000;
                let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
                if delta > 0 {
                    a.angle = a.angle.wrapping_sub(ANG45);
                } else if delta < 0 {
                    a.angle = a.angle.wrapping_add(ANG45);
                }
            }
        }
        let info = self.mobjinfo[self.mobjs[actor].type_];
        let tgt_ok = match self.mobjs[actor].target {
            None => false,
            Some(t) => self.mobjs[t].flags & MF_SHOOTABLE != 0,
        };
        if !tgt_ok {
            if self.p_look_for_players(actor, true) {
                return;
            }
            self.p_set_mobj_state(actor, info.spawnstate as usize);
            return;
        }
        if self.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUSTATTACKED;
            if self.gameskill != SK_NIGHTMARE && !self.fastparm {
                self.p_new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.p_check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound_mo(actor, info.attacksound);
            }
            self.p_set_mobj_state(actor, info.meleestate as usize);
            return;
        }
        'nomissile: {
            if info.missilestate != 0 {
                if self.gameskill < SK_NIGHTMARE && !self.fastparm && self.mobjs[actor].movecount != 0 {
                    break 'nomissile;
                }
                if !self.p_check_missile_range(actor) {
                    break 'nomissile;
                }
                self.p_set_mobj_state(actor, info.missilestate as usize);
                self.mobjs[actor].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor].threshold == 0 {
            let t = self.mobjs[actor].target.unwrap();
            if !self.p_check_sight(actor, t) && self.p_look_for_players(actor, true) {
                return;
            }
        }
        self.mobjs[actor].movecount -= 1;
        if self.mobjs[actor].movecount < 0 || !self.p_move(actor) {
            self.p_new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound_mo(actor, info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (ax, ay) = (self.mobjs[actor].x, self.mobjs[actor].y);
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        self.mobjs[actor].angle = point_to_angle2(ax, ay, tx, ty);
        if tf & MF_SHADOW != 0 {
            let d = self.p_random_diff() << 21;
            self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(d as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor].angle;
        let slope = self.p_aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound_mo(actor, sfx_pistol);
        angle = angle.wrapping_add((self.p_random_diff() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound_mo(actor, sfx_shotgn);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.p_aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 {
            let angle = bangle.wrapping_add((self.p_random_diff() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound_mo(actor, sfx_shotgn);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.p_aim_line_attack(actor, bangle, MISSILERANGE);
        let angle = bangle.wrapping_add((self.p_random_diff() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire_mon(&mut self, actor: usize, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let bad = match self.mobjs[actor].target {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.p_check_sight(actor, t),
        };
        if bad {
            let ss = self.mobjinfo[self.mobjs[actor].type_].seestate as usize;
            self.p_set_mobj_state(actor, ss);
        }
    }

    fn a_melee_or_missile(&mut self, actor: usize, snd: Option<i32>, modv: i32, mul: i32, missile: usize, face: bool) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        if face {
            self.a_face_target(actor);
        }
        if self.p_check_melee_range(actor) {
            if let Some(s) = snd {
                self.start_sound_mo(actor, s);
            }
            let d = (self.p_random() % modv + 1) * mul;
            let t = self.mobjs[actor].target.unwrap();
            self.p_damage_mobj(t, Some(actor), Some(actor), d);
            return;
        }
        let t = self.mobjs[actor].target.unwrap();
        self.p_spawn_missile(actor, t, missile);
    }

    fn a_skel_missile(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.mobjs[actor].z += 16 * FRACUNIT;
        let t = self.mobjs[actor].target.unwrap();
        let mo = self.p_spawn_missile(actor, t, MT_TRACER);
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
        let (x, y, z, mx, my) = {
            let a = &self.mobjs[actor];
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.p_spawn_puff(x, y, z);
        let th = self.p_spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
        let Some(dest) = self.mobjs[actor].tracer else { return };
        if self.mobjs[dest].health <= 0 {
            return;
        }
        let d = self.mobjs[dest].clone();
        let speed = self.mobjinfo[self.mobjs[actor].type_].speed;
        let a = &mut self.mobjs[actor];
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
        let f = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fixed_mul(speed, finecosine(f));
        a.momy = fixed_mul(speed, finesine(f));
        let mut dist = aprox_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y)) / speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = d.z.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz {
            a.momz -= FRACUNIT / 8;
        } else {
            a.momz += FRACUNIT / 8;
        }
    }

    pub fn pit_vile_check(&mut self, thing: usize) -> bool {
        let t = &self.mobjs[thing];
        if t.flags & MF_CORPSE == 0 {
            return true;
        }
        if t.tics != -1 {
            return true;
        }
        let info = self.mobjinfo[t.type_];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius + self.mobjinfo[MT_VILE].radius;
        if t.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        self.corpsehit = Some(thing);
        let m = &mut self.mobjs[thing];
        m.momx = 0;
        m.momy = 0;
        m.height <<= 2;
        let (x, y) = (m.x, m.y);
        let check = self.p_check_position(thing, x, y);
        self.mobjs[thing].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: usize) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR {
            let a = &self.mobjs[actor];
            let speed = self.mobjinfo[a.type_].speed;
            self.viletryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
            let xl = self.viletryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = actor;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.p_block_things_iterator(bx, by, ThingFn::VileCheck) {
                        let corpse = self.corpsehit.unwrap();
                        let temp = self.mobjs[actor].target;
                        self.mobjs[actor].target = Some(corpse);
                        self.a_face_target(actor);
                        self.mobjs[actor].target = temp;
                        self.p_set_mobj_state(actor, S_VILE_HEAL1);
                        self.start_sound_mo(corpse, sfx_slop);
                        let info = self.mobjinfo[self.mobjs[corpse].type_];
                        self.p_set_mobj_state(corpse, info.raisestate as usize);
                        let c = &mut self.mobjs[corpse];
                        c.height <<= 2;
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

    fn a_vile_target(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.p_spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_fire(&mut self, actor: usize) {
        let Some(dest) = self.mobjs[actor].tracer else { return };
        let Some(vile) = self.mobjs[actor].target else { return };
        if !self.p_check_sight(vile, dest) {
            return;
        }
        let d = self.mobjs[dest].clone();
        let an = (d.angle >> ANGLETOFINESHIFT) as usize;
        self.p_unset_thing_position(actor);
        let a = &mut self.mobjs[actor];
        a.x = d.x.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
        a.y = d.y.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
        a.z = d.z;
        self.p_set_thing_position(actor);
    }

    fn a_vile_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if !self.p_check_sight(actor, t) {
            return;
        }
        self.start_sound_mo(actor, sfx_barexp);
        self.p_damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.mobjinfo[self.mobjs[t].type_].mass;
        self.mobjs[t].momz = 1000 * FRACUNIT / mass;
        let an = (self.mobjs[actor].angle >> ANGLETOFINESHIFT) as usize;
        let Some(fire) = self.mobjs[actor].tracer else { return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.mobjs[fire].y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.p_radius_attack(fire, Some(actor), 70);
    }

    fn set_missile_angle(&mut self, mo: usize, delta: i64) {
        let speed = self.mobjinfo[self.mobjs[mo].type_].speed;
        let m = &mut self.mobjs[mo];
        m.angle = (m.angle as i64 + delta) as u32;
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    fn a_fat_attack(&mut self, actor: usize, which: i32) {
        self.a_face_target(actor);
        let t = self.mobjs[actor].target.unwrap();
        match which {
            1 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
                self.p_spawn_missile(actor, t, MT_FATSHOT);
                let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
                self.set_missile_angle(mo, FATSPREAD as i64);
            }
            2 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
                self.p_spawn_missile(actor, t, MT_FATSHOT);
                let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
                self.set_missile_angle(mo, -(FATSPREAD as i64) * 2);
            }
            _ => {
                let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
                self.set_missile_angle(mo, -(FATSPREAD as i64) / 2);
                let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
                self.set_missile_angle(mo, (FATSPREAD as i64) / 2);
            }
        }
    }

    fn a_skull_attack(&mut self, actor: usize) {
        let Some(dest) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let s = self.mobjinfo[self.mobjs[actor].type_].attacksound;
        self.start_sound_mo(actor, s);
        self.a_face_target(actor);
        let d = self.mobjs[dest].clone();
        let a = &mut self.mobjs[actor];
        let an = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fixed_mul(SKULLSPEED, finecosine(an));
        a.momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = aprox_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y)) / SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = d.z.wrapping_add(d.height >> 1).wrapping_sub(a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: usize, angle: u32) {
        let mut count = 0;
        let mut t = self.thinkers[0].next;
        while t != 0 {
            if self.thinkers[t].func == ThinkFn::Active {
                if let TData::Mobj(m) = self.thinkers[t].data {
                    if self.mobjs[m].type_ == MT_SKULL {
                        count += 1;
                    }
                }
            }
            t = self.thinkers[t].next;
        }
        if count > 20 {
            return;
        }
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[self.mobjs[actor].type_].radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = a.y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.p_spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.p_try_move(newmobj, nx, ny) {
            self.p_damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: usize) {
        let ds = self.mobjinfo[self.mobjs[actor].type_].deathsound;
        let sound = if ds == 0 {
            return;
        } else if ds == sfx_podth1 || ds == sfx_podth2 || ds == sfx_podth3 {
            sfx_podth1 + self.p_random() % 3
        } else if ds == sfx_bgdth1 || ds == sfx_bgdth2 {
            sfx_bgdth1 + self.p_random() % 2
        } else {
            ds
        };
        let ty = self.mobjs[actor].type_;
        if ty == MT_SPIDER || ty == MT_CYBORG {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound_mo(actor, sound);
        }
    }

    fn a_boss_death(&mut self, mo: usize) {
        let ty = self.mobjs[mo].type_;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != MT_FATSO && ty != MT_BABY {
                return;
            }
        } else {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || ty != MT_BRUISER {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || ty != MT_CYBORG {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || ty != MT_SPIDER {
                        return;
                    }
                }
                4 => {
                    if self.gamemap == 6 {
                        if ty != MT_CYBORG {
                            return;
                        }
                    } else if self.gamemap == 8 {
                        if ty != MT_SPIDER {
                            return;
                        }
                    } else {
                        return;
                    }
                }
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
        let mut t = self.thinkers[0].next;
        while t != 0 {
            if self.thinkers[t].func == ThinkFn::Active {
                if let TData::Mobj(m2) = self.thinkers[t].data {
                    if m2 != mo && self.mobjs[m2].type_ == ty && self.mobjs[m2].health > 0 {
                        return;
                    }
                }
            }
            t = self.thinkers[t].next;
        }
        use crate::spec::*;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap == 7 {
                if ty == MT_FATSO {
                    self.ev_do_floor_tag(666, FLOOR_LOWER_TO_LOWEST);
                    return;
                }
                if ty == MT_BABY {
                    self.ev_do_floor_tag(667, FLOOR_RAISE_TO_TEXTURE);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, FLOOR_LOWER_TO_LOWEST);
                    return;
                }
                4 => {
                    if self.gamemap == 6 {
                        self.ev_do_door_tag(666, DOOR_BLAZE_OPEN);
                        return;
                    }
                    if self.gamemap == 8 {
                        self.ev_do_floor_tag(666, FLOOR_LOWER_TO_LOWEST);
                        return;
                    }
                }
                _ => {}
            }
        }
        self.g_exit_level();
    }

    fn a_brain_scream(&mut self, mo: usize) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            let z = 128 + self.p_random() * 2 * FRACUNIT;
            let th = self.p_spawn_mobj(x, y, z, MT_ROCKET);
            self.mobjs[th].momz = self.p_random() * 512;
            self.p_set_mobj_state(th, S_BRAINEXPLODE1);
            let r = self.p_random() & 7;
            self.mobjs[th].tics -= r;
            if self.mobjs[th].tics < 1 {
                self.mobjs[th].tics = 1;
            }
            x += 8 * FRACUNIT;
        }
        self.start_sound(SoundOrigin::None, sfx_bosdth);
    }

    fn a_brain_explode(&mut self, mo: usize) {
        let x = self.mobjs[mo].x.wrapping_add(self.p_random_diff() * 2048);
        let y = self.mobjs[mo].y;
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.p_spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.p_set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
    }

    fn a_brain_spit(&mut self, mo: usize) {
        self.brain_easy ^= 1;
        if self.gameskill <= SK_EASY && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.p_spawn_missile(mo, targ, MT_SPAWNSHOT);
        self.mobjs[newmobj].target = Some(targ);
        let st_tics = self.states[self.mobjs[newmobj].state].tics;
        let momy = self.mobjs[newmobj].momy;
        let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y);
        self.mobjs[newmobj].reactiontime = if momy != 0 && st_tics != 0 { (dy / momy) / st_tics } else { 0 };
        self.start_sound(SoundOrigin::None, sfx_bospit);
    }

    fn a_spawn_fly(&mut self, mo: usize) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 {
            return;
        }
        let targ = self.mobjs[mo].target.unwrap();
        let (tx, ty, tz) = (self.mobjs[targ].x, self.mobjs[targ].y, self.mobjs[targ].z);
        let fog = self.p_spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.start_sound_mo(fog, sfx_telept);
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
        let newmobj = self.p_spawn_mobj(tx, ty, tz, type_);
        if self.p_look_for_players(newmobj, true) {
            let ss = self.mobjinfo[type_].seestate as usize;
            self.p_set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.p_teleport_move(newmobj, nx, ny);
        self.p_remove_mobj(mo);
    }
}
