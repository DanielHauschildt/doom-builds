//! Monster AI and mobj action functions (spec/06).
use crate::game::Game;
use crate::math::*;
use crate::mobj::*;
use crate::tables::*;
use crate::types::*;

const DI_EAST: i32 = 0;
const DI_NORTH: i32 = 2;
const DI_WEST: i32 = 4;
const DI_SOUTH: i32 = 6;
const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0xC000000;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    pub fn mobj_action(&mut self, a: A, m: usize) {
        match a {
            A::None => {}
            A::BFGSpray => self.a_bfg_spray(m),
            A::BabyMetal => {
                self.s_start(Origin::Mobj(m), sfx_bspwlk);
                self.a_chase(m)
            }
            A::Hoof => {
                self.s_start(Origin::Mobj(m), sfx_hoof);
                self.a_chase(m)
            }
            A::Metal => {
                self.s_start(Origin::Mobj(m), sfx_metal);
                self.a_chase(m)
            }
            A::BossDeath => self.a_boss_death(m),
            A::BrainAwake => {
                self.braintargets.clear();
                self.braintargeton = 0;
                for i in 0..self.thinkers.len() {
                    if let Th::M(t) = self.thinkers[i] {
                        if !self.mo[t].removed && self.mo[t].typ == MT_BOSSTARGET {
                            self.braintargets.push(t);
                        }
                    }
                }
                self.s_start(Origin::None, sfx_bossit);
            }
            A::BrainDie => self.g_exit_level(),
            A::BrainExplode => {
                let x = self.mo[m].x + self.p_random_diff() * 2048;
                let y = self.mo[m].y;
                self.brain_rocket(x, y);
            }
            A::BrainPain => self.s_start(Origin::None, sfx_bospn),
            A::BrainScream => {
                let (mx, my) = (self.mo[m].x, self.mo[m].y);
                let mut x = mx - 196 * FRACUNIT;
                while x < mx + 320 * FRACUNIT {
                    self.brain_rocket(x, my - 320 * FRACUNIT);
                    x += 8 * FRACUNIT;
                }
                self.s_start(Origin::None, sfx_bosdth);
            }
            A::BrainSpit => self.a_brain_spit(m),
            A::SpawnSound => {
                self.s_start(Origin::Mobj(m), sfx_boscub);
                self.a_spawn_fly(m);
            }
            A::SpawnFly => self.a_spawn_fly(m),
            A::BruisAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                if self.p_check_melee_range(m) {
                    self.s_start(Origin::Mobj(m), sfx_claw);
                    let d = (self.p_random() % 8 + 1) * 10;
                    self.p_damage_mobj(self.mo[m].target, m, m, d);
                    return;
                }
                self.p_spawn_missile(m, self.mo[m].target, MT_BRUISERSHOT);
            }
            A::BspiAttack => self.face_and_shoot(m, MT_ARACHPLAZ),
            A::CyberAttack => self.face_and_shoot(m, MT_ROCKET),
            A::PosAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                let angle = self.mo[m].angle;
                let slope = self.p_aim_line_attack(m, angle, MISSILERANGE);
                self.s_start(Origin::Mobj(m), sfx_pistol);
                self.hitscan(m, angle, slope);
            }
            A::SPosAttack | A::CPosAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.s_start(Origin::Mobj(m), sfx_shotgn);
                self.a_face_target(m);
                let angle = self.mo[m].angle;
                let slope = self.p_aim_line_attack(m, angle, MISSILERANGE);
                for _ in 0..if a == A::SPosAttack { 3 } else { 1 } {
                    self.hitscan(m, angle, slope);
                }
            }
            A::CPosRefire => self.refire(m, 40),
            A::SpidRefire => self.refire(m, 10),
            A::Chase => self.a_chase(m),
            A::Explode => self.p_radius_attack(m, self.mo[m].target, 128),
            A::FaceTarget => self.a_face_target(m),
            A::Fall => self.mo[m].flags &= !MF_SOLID,
            A::FatRaise => {
                self.a_face_target(m);
                self.s_start(Origin::Mobj(m), sfx_manatk);
            }
            A::FatAttack1 => {
                self.a_face_target(m);
                self.mo[m].angle = self.mo[m].angle.wrapping_add(FATSPREAD);
                self.p_spawn_missile(m, self.mo[m].target, MT_FATSHOT);
                self.fat_shot(m, FATSPREAD);
            }
            A::FatAttack2 => {
                self.a_face_target(m);
                self.mo[m].angle = self.mo[m].angle.wrapping_sub(FATSPREAD);
                self.p_spawn_missile(m, self.mo[m].target, MT_FATSHOT);
                self.fat_shot(m, 0u32.wrapping_sub(FATSPREAD * 2));
            }
            A::FatAttack3 => {
                self.a_face_target(m);
                self.fat_shot(m, 0u32.wrapping_sub(FATSPREAD / 2));
                self.fat_shot(m, FATSPREAD / 2);
            }
            A::Fire => self.a_fire(m),
            A::StartFire => {
                self.s_start(Origin::Mobj(m), sfx_flamst);
                self.a_fire(m);
            }
            A::FireCrackle => {
                self.s_start(Origin::Mobj(m), sfx_flame);
                self.a_fire(m);
            }
            A::TroopAttack | A::HeadAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                let troop = a == A::TroopAttack;
                if self.p_check_melee_range(m) {
                    let d = if troop {
                        self.s_start(Origin::Mobj(m), sfx_claw);
                        (self.p_random() % 8 + 1) * 3
                    } else {
                        (self.p_random() % 6 + 1) * 10
                    };
                    self.p_damage_mobj(self.mo[m].target, m, m, d);
                    return;
                }
                self.p_spawn_missile(m, self.mo[m].target, if troop { MT_TROOPSHOT } else { MT_HEADSHOT });
            }
            A::SargAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                if self.ver >= Ver::V15 && !self.p_check_melee_range(m) {
                    return;
                }
                let d = (self.p_random() % 10 + 1) * 4;
                if self.ver <= Ver::V12 {
                    self.p_line_attack(m, self.mo[m].angle, MELEERANGE, 0, d);
                } else {
                    self.p_damage_mobj(self.mo[m].target, m, m, d);
                }
            }
            A::KeenDie => {
                self.mo[m].flags &= !MF_SOLID;
                if self.others_alive(m) {
                    return;
                }
                self.ev_do_door_tag(666, D_OPEN);
            }
            A::Look => self.a_look(m),
            A::Pain => {
                let s = self.mobjinfo[self.mo[m].typ].painsound;
                if s != 0 {
                    self.s_start(Origin::Mobj(m), s);
                }
            }
            A::PainAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                self.a_pain_shoot_skull(m, self.mo[m].angle);
            }
            A::PainDie => {
                self.mo[m].flags &= !MF_SOLID;
                for a in [ANG90, ANG180, ANG270] {
                    self.a_pain_shoot_skull(m, self.mo[m].angle.wrapping_add(a));
                }
            }
            A::PlayerScream => {
                let s = if self.mode == GameMode::Commercial && self.mo[m].health < -50 { sfx_pdiehi } else { sfx_pldeth };
                self.s_start(Origin::Mobj(m), s);
            }
            A::Scream => self.a_scream(m),
            A::XScream => self.s_start(Origin::Mobj(m), sfx_slop),
            A::SkelFist => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                if self.p_check_melee_range(m) {
                    let d = (self.p_random() % 10 + 1) * 6;
                    self.s_start(Origin::Mobj(m), sfx_skepch);
                    self.p_damage_mobj(self.mo[m].target, m, m, d);
                }
            }
            A::SkelMissile => {
                let t = self.mo[m].target;
                if t == NIL {
                    return;
                }
                self.a_face_target(m);
                self.mo[m].z += 16 * FRACUNIT;
                let n = self.p_spawn_missile(m, t, MT_TRACER);
                self.mo[m].z -= 16 * FRACUNIT;
                let mo = &mut self.mo[n];
                mo.x += mo.momx;
                mo.y += mo.momy;
                mo.tracer = t;
            }
            A::SkelWhoosh => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                self.s_start(Origin::Mobj(m), sfx_skeswg);
            }
            A::SkullAttack => self.a_skull_attack(m),
            A::Tracer => self.a_tracer(m),
            A::VileAttack => self.a_vile_attack(m),
            A::VileChase => self.a_vile_chase(m),
            A::VileStart => self.s_start(Origin::Mobj(m), sfx_vilatk),
            A::VileTarget => {
                let t = self.mo[m].target;
                if t == NIL {
                    return;
                }
                self.a_face_target(m);
                // y := target.x is the original's bug
                let (x, z) = (self.mo[t].x, self.mo[t].z);
                let f = self.p_spawn_mobj(x, x, z, MT_FIRE);
                self.mo[m].tracer = f;
                self.mo[f].target = m;
                self.mo[f].tracer = t;
                self.a_fire(f);
            }
            // weapon actions never appear in mobj states
            _ => {}
        }
    }

    fn brain_rocket(&mut self, x: i32, y: i32) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let t = self.p_spawn_mobj(x, y, z, MT_ROCKET);
        self.mo[t].momz = self.p_random() * 512;
        self.p_set_mobj_state(t, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        self.mo[t].tics = (self.mo[t].tics - r).max(1);
    }

    fn face_and_shoot(&mut self, m: usize, typ: usize) {
        if self.mo[m].target == NIL {
            return;
        }
        self.a_face_target(m);
        self.p_spawn_missile(m, self.mo[m].target, typ);
    }

    fn hitscan(&mut self, m: usize, base: u32, slope: i32) {
        let angle = base.wrapping_add((self.p_random_diff() << 20) as u32);
        let damage = (self.p_random() % 5 + 1) * 3;
        self.p_line_attack(m, angle, MISSILERANGE, slope, damage);
    }

    fn fat_shot(&mut self, m: usize, spread: u32) {
        let n = self.p_spawn_missile(m, self.mo[m].target, MT_FATSHOT);
        let speed = self.mobjinfo[MT_FATSHOT].speed;
        let mo = &mut self.mo[n];
        mo.angle = mo.angle.wrapping_add(spread);
        let an = (mo.angle >> 19) as usize;
        mo.momx = fixed_mul(speed, finecosine(an));
        mo.momy = fixed_mul(speed, finesine(an));
    }

    fn refire(&mut self, m: usize, chance: i32) {
        self.a_face_target(m);
        if self.p_random() < chance {
            return;
        }
        let t = self.mo[m].target;
        if t == NIL || self.mo[t].health <= 0 || !self.p_check_sight(m, t) {
            self.p_set_mobj_state(m, self.mobjinfo[self.mo[m].typ].seestate);
        }
    }

    /// any other living mobj of the same type?
    fn others_alive(&self, m: usize) -> bool {
        let typ = self.mo[m].typ;
        self.thinkers.iter().any(|t| match *t {
            Th::M(o) => o != m && !self.mo[o].removed && self.mo[o].typ == typ && self.mo[o].health > 0,
            _ => false,
        })
    }

    // ---- sound propagation ---------------------------------------------------

    pub fn p_noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = target;
        self.validcount += 1;
        self.p_recursive_sound(self.mo_sector(emitter), 0);
    }

    fn p_recursive_sound(&mut self, s: usize, blocks: i32) {
        let vc = self.validcount;
        let sec = &mut self.sectors[s];
        if sec.validcount == vc && sec.soundtraversed <= blocks + 1 {
            return;
        }
        sec.validcount = vc;
        sec.soundtraversed = blocks + 1;
        sec.soundtarget = self.soundtarget;
        let (first, n) = (sec.firstline, sec.linecount);
        for i in first..first + n {
            let l = self.linebuf[i];
            let flags = self.lines[l].flags;
            if flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.p_line_opening(l);
            if self.openrange <= 0 {
                continue;
            }
            let sn = self.lines[l].sidenum;
            let s0 = self.sides[sn[0] as usize].sector;
            let other = if s0 == s { self.sides[sn[1] as usize].sector } else { s0 };
            if flags & ML_SOUNDBLOCK != 0 {
                if blocks == 0 {
                    self.p_recursive_sound(other, 1);
                }
            } else {
                self.p_recursive_sound(other, blocks);
            }
        }
    }

    // ---- range checks ----------------------------------------------------------

    fn p_check_melee_range(&mut self, m: usize) -> bool {
        let t = self.mo[m].target;
        if t == NIL {
            return false;
        }
        let (a, p) = (&self.mo[m], &self.mo[t]);
        let dist = aprox_distance(p.x - a.x, p.y - a.y);
        let range = if self.ver < Ver::V15 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.typ].radius
        };
        dist < range && self.p_check_sight(m, t)
    }

    fn p_check_missile_range(&mut self, m: usize) -> bool {
        let t = self.mo[m].target;
        if !self.p_check_sight(m, t) {
            return false;
        }
        let a = &mut self.mo[m];
        if a.flags & MF_JUSTHIT != 0 {
            a.flags &= !MF_JUSTHIT;
            return true;
        }
        if a.reactiontime != 0 {
            return false;
        }
        let (a, p) = (&self.mo[m], &self.mo[t]);
        let mut dist = aprox_distance(a.x - p.x, a.y - p.y) - 64 * FRACUNIT;
        if self.mobjinfo[a.typ].meleestate == S_NULL {
            dist -= 128 * FRACUNIT;
        }
        dist >>= 16;
        let typ = a.typ;
        if typ == MT_VILE && dist > 14 * 64 {
            return false;
        }
        if typ == MT_UNDEAD {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if typ == MT_CYBORG || typ == MT_SPIDER || typ == MT_SKULL {
            dist >>= 1;
        }
        dist = dist.min(200);
        if typ == MT_CYBORG {
            dist = dist.min(160);
        }
        self.p_random() >= dist
    }

    // ---- movement ----------------------------------------------------------------

    fn p_move(&mut self, m: usize) -> bool {
        let dir = self.mo[m].movedir;
        if dir == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&dir) {
            panic!("Weird actor->movedir!");
        }
        let speed = self.mobjinfo[self.mo[m].typ].speed;
        let x = self.mo[m].x + speed * XSPEED[dir as usize];
        let y = self.mo[m].y + speed * YSPEED[dir as usize];
        if !self.p_try_move(m, x, y) {
            if self.mo[m].flags & MF_FLOAT != 0 && self.floatok {
                let mo = &mut self.mo[m];
                if mo.z < self.tmfloorz {
                    mo.z += 4 * FRACUNIT;
                } else {
                    mo.z -= 4 * FRACUNIT;
                }
                mo.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 {
                return false;
            }
            self.mo[m].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let old = self.numspechit;
                self.numspechit = old - 1;
                if old == 0 {
                    break;
                }
                let l = self.spechit[self.numspechit as usize];
                if self.p_use_special_line(m, l, 0) {
                    good = true;
                }
            }
            return good;
        }
        let mo = &mut self.mo[m];
        mo.flags &= !MF_INFLOAT;
        if mo.flags & MF_FLOAT == 0 {
            mo.z = mo.floorz;
        }
        true
    }

    fn p_try_walk(&mut self, m: usize) -> bool {
        if !self.p_move(m) {
            return false;
        }
        self.mo[m].movecount = self.p_random() & 15;
        true
    }

    fn p_new_chase_dir(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NIL {
            panic!("P_NewChaseDir: called with no target");
        }
        let olddir = self.mo[m].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let dx = self.mo[t].x - self.mo[m].x;
        let dy = self.mo[t].y - self.mo[m].y;
        const T: i32 = 10 * FRACUNIT;
        let mut d1 = if dx > T {
            DI_EAST
        } else if dx < -T {
            DI_WEST
        } else {
            DI_NODIR
        };
        let mut d2 = if dy < -T {
            DI_SOUTH
        } else if dy > T {
            DI_NORTH
        } else {
            DI_NODIR
        };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            self.mo[m].movedir = DIAGS[(((dy < 0) as usize) << 1) + (dx > 0) as usize];
            if self.mo[m].movedir != turnaround && self.p_try_walk(m) {
                return;
            }
        }
        if self.p_random() > 200 || iabs(dy) > iabs(dx) {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turnaround {
            d1 = DI_NODIR;
        }
        if d2 == turnaround {
            d2 = DI_NODIR;
        }
        for d in [d1, d2, olddir] {
            if d != DI_NODIR {
                self.mo[m].movedir = d;
                if self.p_try_walk(m) {
                    return;
                }
            }
        }
        let up = self.p_random() & 1 != 0;
        for i in 0..8 {
            let d = if up { i } else { 7 - i };
            if d != turnaround {
                self.mo[m].movedir = d;
                if self.p_try_walk(m) {
                    return;
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mo[m].movedir = turnaround;
            if self.p_try_walk(m) {
                return;
            }
        }
        self.mo[m].movedir = DI_NODIR;
    }

    // ---- targets -------------------------------------------------------------------

    fn p_look_for_players(&mut self, m: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo[m].lastlook - 1) & 3;
        loop {
            let ll = self.mo[m].lastlook;
            'next: {
                if !self.playeringame[ll as usize] {
                    break 'next;
                }
                let c0 = c;
                c += 1;
                if c0 == 2 || ll == stop {
                    return false;
                }
                let p = &self.players[ll as usize];
                let pm = p.mo;
                if p.health <= 0 || !self.p_check_sight(m, pm) {
                    break 'next;
                }
                if !allaround {
                    let (a, b) = (&self.mo[m], &self.mo[pm]);
                    let an = point_to_angle2(a.x, a.y, b.x, b.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 && aprox_distance(b.x - a.x, b.y - a.y) > MELEERANGE {
                        break 'next;
                    }
                }
                self.mo[m].target = pm;
                return true;
            }
            self.mo[m].lastlook = (ll + 1) & 3;
        }
    }

    fn a_look(&mut self, m: usize) {
        self.mo[m].threshold = 0;
        let targ = self.sectors[self.mo_sector(m)].soundtarget;
        let mut see = false;
        if targ != NIL && self.mo[targ].flags & MF_SHOOTABLE != 0 {
            self.mo[m].target = targ;
            see = self.mo[m].flags & MF_AMBUSH == 0 || self.p_check_sight(m, targ);
        }
        if !see && !self.p_look_for_players(m, false) {
            return;
        }
        let typ = self.mo[m].typ;
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            let s = match info.seesound {
                sfx_posit1 | sfx_posit2 | sfx_posit3 => sfx_posit1 + self.p_random() as usize % 3,
                sfx_bgsit1 | sfx_bgsit2 => sfx_bgsit1 + self.p_random() as usize % 2,
                s => s,
            };
            let o = if typ == MT_SPIDER || typ == MT_CYBORG { Origin::None } else { Origin::Mobj(m) };
            self.s_start(o, s);
        }
        self.p_set_mobj_state(m, info.seestate);
    }

    fn a_chase(&mut self, m: usize) {
        let t = self.mo[m].target;
        let tdead = t == NIL || self.mo[t].health <= 0;
        let mo = &mut self.mo[m];
        if mo.reactiontime != 0 {
            mo.reactiontime -= 1;
        }
        if mo.threshold != 0 {
            if self.ver > Ver::V12 && tdead {
                mo.threshold = 0;
            } else {
                mo.threshold -= 1;
            }
        }
        if mo.movedir < 8 {
            mo.angle &= 7 << 29;
            let delta = mo.angle.wrapping_sub((mo.movedir as u32) << 29) as i32;
            if delta > 0 {
                mo.angle = mo.angle.wrapping_sub(ANG45);
            } else if delta < 0 {
                mo.angle = mo.angle.wrapping_add(ANG45);
            }
        }
        let info = self.mobjinfo[self.mo[m].typ];
        if t == NIL || self.mo[t].flags & MF_SHOOTABLE == 0 {
            if self.p_look_for_players(m, true) {
                return;
            }
            self.p_set_mobj_state(m, info.spawnstate);
            return;
        }
        if self.mo[m].flags & MF_JUSTATTACKED != 0 {
            self.mo[m].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.p_new_chase_dir(m);
            }
            return;
        }
        if info.meleestate != S_NULL && self.p_check_melee_range(m) {
            if info.attacksound != 0 {
                self.s_start(Origin::Mobj(m), info.attacksound);
            }
            self.p_set_mobj_state(m, info.meleestate);
            return;
        }
        if info.missilestate != S_NULL
            && !(self.gameskill < 4 && !self.fastparm && self.mo[m].movecount != 0)
            && self.p_check_missile_range(m)
        {
            self.p_set_mobj_state(m, info.missilestate);
            self.mo[m].flags |= MF_JUSTATTACKED;
            return;
        }
        if self.netgame
            && self.mo[m].threshold == 0
            && !self.p_check_sight(m, self.mo[m].target)
            && self.p_look_for_players(m, true)
        {
            return;
        }
        self.mo[m].movecount -= 1;
        if self.mo[m].movecount < 0 || !self.p_move(m) {
            self.p_new_chase_dir(m);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.s_start(Origin::Mobj(m), info.activesound);
        }
    }

    fn a_face_target(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NIL {
            return;
        }
        let (tx, ty, tf) = (self.mo[t].x, self.mo[t].y, self.mo[t].flags);
        let mo = &mut self.mo[m];
        mo.flags &= !MF_AMBUSH;
        mo.angle = point_to_angle2(mo.x, mo.y, tx, ty);
        if tf & MF_SHADOW != 0 {
            let d = self.p_random_diff() << 21;
            self.mo[m].angle = self.mo[m].angle.wrapping_add(d as u32);
        }
    }

    // ---- attacks ------------------------------------------------------------------

    fn a_tracer(&mut self, m: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z) = (self.mo[m].x, self.mo[m].y, self.mo[m].z);
        self.p_spawn_puff(x, y, z);
        let (mx, my) = (self.mo[m].momx, self.mo[m].momy);
        let t = self.p_spawn_mobj(x - mx, y - my, z, MT_SMOKE);
        self.mo[t].momz = FRACUNIT;
        let r = self.p_random() & 3;
        self.mo[t].tics = (self.mo[t].tics - r).max(1);

        let d = self.mo[m].tracer;
        if d == NIL || self.mo[d].health <= 0 {
            return;
        }
        let (dx, dy, dz) = (self.mo[d].x, self.mo[d].y, self.mo[d].z);
        let speed = self.mobjinfo[self.mo[m].typ].speed;
        let a = &mut self.mo[m];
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
        let f = (a.angle >> 19) as usize;
        a.momx = fixed_mul(speed, finecosine(f));
        a.momy = fixed_mul(speed, finesine(f));
        let dist = (aprox_distance(dx - a.x, dy - a.y) / speed).max(1);
        let slope = (dz + 40 * FRACUNIT - a.z) / dist;
        if slope < a.momz {
            a.momz -= FRACUNIT / 8;
        } else {
            a.momz += FRACUNIT / 8;
        }
    }

    fn pit_vile_check(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        if th.flags & MF_CORPSE == 0 || th.tics != -1 || self.mobjinfo[th.typ].raisestate == S_NULL {
            return true;
        }
        let maxdist = self.mobjinfo[th.typ].radius + self.mobjinfo[MT_VILE].radius;
        if iabs(th.x - self.viletryx) > maxdist || iabs(th.y - self.viletryy) > maxdist {
            return true;
        }
        self.corpsehit = t;
        let th = &mut self.mo[t];
        th.momx = 0;
        th.momy = 0;
        th.height <<= 2;
        let (x, y) = (th.x, th.y);
        let check = self.p_check_position(t, x, y);
        self.mo[t].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, m: usize) {
        let d = self.mo[m].movedir;
        if d != DI_NODIR {
            let speed = self.mobjinfo[self.mo[m].typ].speed;
            self.viletryx = self.mo[m].x + speed * XSPEED[d as usize];
            self.viletryy = self.mo[m].y + speed * YSPEED[d as usize];
            const R: i32 = 64 * FRACUNIT;
            let xl = (self.viletryx - self.bmaporgx - R) >> 23;
            let xh = (self.viletryx - self.bmaporgx + R) >> 23;
            let yl = (self.viletryy - self.bmaporgy - R) >> 23;
            let yh = (self.viletryy - self.bmaporgy + R) >> 23;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.p_block_things_iterator(bx, by, Game::pit_vile_check) {
                        let c = self.corpsehit;
                        let temp = self.mo[m].target;
                        self.mo[m].target = c;
                        self.a_face_target(m);
                        self.mo[m].target = temp;
                        self.p_set_mobj_state(m, S_VILE_HEAL1);
                        self.s_start(Origin::Mobj(c), sfx_slop);
                        let info = self.mobjinfo[self.mo[c].typ];
                        self.p_set_mobj_state(c, info.raisestate);
                        let co = &mut self.mo[c];
                        co.height <<= 2;
                        co.flags = info.flags;
                        co.health = info.spawnhealth;
                        co.target = NIL;
                        return;
                    }
                }
            }
        }
        self.a_chase(m);
    }

    fn a_fire(&mut self, m: usize) {
        let dest = self.mo[m].tracer;
        if dest == NIL {
            return;
        }
        if !self.p_check_sight(self.mo[m].target, dest) {
            return;
        }
        let an = (self.mo[dest].angle >> 19) as usize;
        self.p_unset_thing_position(m);
        let (x, y, z) = (self.mo[dest].x, self.mo[dest].y, self.mo[dest].z);
        let mo = &mut self.mo[m];
        mo.x = x + fixed_mul(24 * FRACUNIT, finecosine(an));
        mo.y = y + fixed_mul(24 * FRACUNIT, finesine(an));
        mo.z = z;
        self.p_set_thing_position(m);
    }

    fn a_vile_attack(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NIL {
            return;
        }
        self.a_face_target(m);
        if !self.p_check_sight(m, t) {
            return;
        }
        self.s_start(Origin::Mobj(m), sfx_barexp);
        self.p_damage_mobj(t, m, m, 20);
        self.mo[t].momz = 1000 * FRACUNIT / self.mobjinfo[self.mo[t].typ].mass;
        let an = (self.mo[m].angle >> 19) as usize;
        let fire = self.mo[m].tracer;
        if fire == NIL {
            return;
        }
        self.mo[fire].x = self.mo[t].x - fixed_mul(24 * FRACUNIT, finecosine(an));
        self.mo[fire].y = self.mo[t].y - fixed_mul(24 * FRACUNIT, finesine(an));
        self.p_radius_attack(fire, m, 70);
    }

    fn a_skull_attack(&mut self, m: usize) {
        let d = self.mo[m].target;
        if d == NIL {
            return;
        }
        self.mo[m].flags |= MF_SKULLFLY;
        self.s_start(Origin::Mobj(m), self.mobjinfo[self.mo[m].typ].attacksound);
        self.a_face_target(m);
        let (dx, dy, dz, dh) = (self.mo[d].x, self.mo[d].y, self.mo[d].z, self.mo[d].height);
        let a = &mut self.mo[m];
        let an = (a.angle >> 19) as usize;
        a.momx = fixed_mul(SKULLSPEED, finecosine(an));
        a.momy = fixed_mul(SKULLSPEED, finesine(an));
        let dist = (aprox_distance(dx - a.x, dy - a.y) / SKULLSPEED).max(1);
        a.momz = (dz + (dh >> 1) - a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, m: usize, angle: u32) {
        let count = self
            .thinkers
            .iter()
            .filter(|t| matches!(**t, Th::M(o) if !self.mo[o].removed && self.mo[o].typ == MT_SKULL))
            .count();
        if count > 20 {
            return;
        }
        let an = (angle >> 19) as usize;
        let a = &self.mo[m];
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[a.typ].radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let x = a.x + fixed_mul(prestep, finecosine(an));
        let y = a.y + fixed_mul(prestep, finesine(an));
        let z = a.z + 8 * FRACUNIT;
        let n = self.p_spawn_mobj(x, y, z, MT_SKULL);
        if !self.p_try_move(n, x, y) {
            self.p_damage_mobj(n, m, m, 10000);
            return;
        }
        self.mo[n].target = self.mo[m].target;
        self.a_skull_attack(n);
    }

    fn a_scream(&mut self, m: usize) {
        let typ = self.mo[m].typ;
        let s = match self.mobjinfo[typ].deathsound {
            0 => return,
            sfx_podth1 | sfx_podth2 | sfx_podth3 => sfx_podth1 + self.p_random() as usize % 3,
            sfx_bgdth1 | sfx_bgdth2 => sfx_bgdth1 + self.p_random() as usize % 2,
            s => s,
        };
        let o = if typ == MT_SPIDER || typ == MT_CYBORG { Origin::None } else { Origin::Mobj(m) };
        self.s_start(o, s);
    }

    fn a_boss_death(&mut self, m: usize) {
        let typ = self.mo[m].typ;
        let (ep, map) = (self.gameepisode, self.gamemap);
        let commercial = self.mode == GameMode::Commercial;
        let ok = if commercial {
            map == 7 && (typ == MT_FATSO || typ == MT_BABY)
        } else if self.ver < Ver::Ultimate {
            map == 8 && !(typ == MT_BRUISER && ep != 1)
        } else {
            match ep {
                1 => map == 8 && typ == MT_BRUISER,
                2 => map == 8 && typ == MT_CYBORG,
                3 => map == 8 && typ == MT_SPIDER,
                4 => (map == 6 && typ == MT_CYBORG) || (map == 8 && typ == MT_SPIDER),
                _ => map == 8,
            }
        };
        if !ok || !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) || self.others_alive(m) {
            return;
        }
        if commercial {
            if typ == MT_FATSO {
                self.ev_do_floor_tag(666, F_LOWERTOLOWEST);
            } else {
                self.ev_do_floor_tag(667, F_RAISETOTEXTURE);
            }
            return;
        }
        match (ep, map) {
            (1, _) => return self.ev_do_floor_tag(666, F_LOWERTOLOWEST),
            (4, 6) => return self.ev_do_door_tag(666, D_BLAZEOPEN),
            (4, 8) => return self.ev_do_floor_tag(666, F_LOWERTOLOWEST),
            _ => {}
        }
        self.g_exit_level();
    }

    fn a_brain_spit(&mut self, m: usize) {
        self.brain_easy ^= 1;
        if self.gameskill <= 1 && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return; // spec/13 #24
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.p_spawn_missile(m, targ, MT_SPAWNSHOT);
        let dy = self.mo[targ].y - self.mo[m].y;
        let tics = self.states[self.mo[n].state].tics;
        let mo = &mut self.mo[n];
        mo.target = targ;
        mo.reactiontime = dy / mo.momy / tics;
        self.s_start(Origin::None, sfx_bospit);
    }

    fn a_spawn_fly(&mut self, m: usize) {
        self.mo[m].reactiontime -= 1;
        if self.mo[m].reactiontime != 0 {
            return;
        }
        let t = self.mo[m].target;
        let (x, y, z) = (self.mo[t].x, self.mo[t].y, self.mo[t].z);
        let f = self.p_spawn_mobj(x, y, z, MT_SPAWNFIRE);
        self.s_start(Origin::Mobj(f), sfx_telept);
        let typ = match self.p_random() {
            r if r < 50 => MT_TROOP,
            r if r < 90 => MT_SERGEANT,
            r if r < 120 => MT_SHADOWS,
            r if r < 130 => MT_PAIN,
            r if r < 160 => MT_HEAD,
            r if r < 162 => MT_VILE,
            r if r < 172 => MT_UNDEAD,
            r if r < 192 => MT_BABY,
            r if r < 222 => MT_FATSO,
            r if r < 246 => MT_KNIGHT,
            _ => MT_BRUISER,
        };
        let n = self.p_spawn_mobj(x, y, z, typ);
        if self.p_look_for_players(n, true) {
            self.p_set_mobj_state(n, self.mobjinfo[typ].seestate);
        }
        let (x, y) = (self.mo[n].x, self.mo[n].y);
        self.p_teleport_move(n, x, y);
        self.p_remove_mobj(m);
    }
}
