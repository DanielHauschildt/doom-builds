//! Monster AI and mobj action functions (spec 06).
use crate::fatal;
use crate::fixed::*;
use crate::game::*;
use crate::pmap::{ThingFn, MELEERANGE, MISSILERANGE};
use crate::spec::{DoorKind, FloorKind};
use crate::tables::*;

const FLOATSPEED: i32 = 4 * FRACUNIT;
const SKULLSPEED: i32 = 20 * FRACUNIT;
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0x0C00_0000;
const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

impl Game {
    pub fn mobj_action(&mut self, act: Action, m: usize) {
        use Action::*;
        match act {
            A_BFGSpray => self.a_bfg_spray(m),
            A_BabyMetal => {
                self.sound(Org::Mo(m), sfx_bspwlk);
                self.a_chase(m)
            }
            A_Metal => {
                self.sound(Org::Mo(m), sfx_metal);
                self.a_chase(m)
            }
            A_Hoof => {
                self.sound(Org::Mo(m), sfx_hoof);
                self.a_chase(m)
            }
            A_Chase => self.a_chase(m),
            A_Look => self.a_look(m),
            A_BossDeath => self.a_boss_death(m),
            A_KeenDie => self.a_keen_die(m),
            A_BrainAwake => {
                self.braintargets = self.live_mobjs().filter(|&i| self.mo[i].typ == MT_BOSSTARGET).collect();
                self.braintargeton = 0;
                self.sound(Org::None, sfx_bossit);
            }
            A_BrainPain => self.sound(Org::None, sfx_bospn),
            A_BrainScream => {
                let (mx, my) = (self.mo[m].x, self.mo[m].y);
                let mut x = mx - 196 * FRACUNIT;
                while x < mx + 320 * FRACUNIT {
                    self.brain_rocket(x, my - 320 * FRACUNIT);
                    x += 8 * FRACUNIT;
                }
                self.sound(Org::None, sfx_bosdth);
            }
            A_BrainExplode => {
                let r = self.p_subrandom();
                let (x, y) = (self.mo[m].x + r * 2048, self.mo[m].y);
                self.brain_rocket(x, y);
            }
            A_BrainDie => self.g_exit_level(),
            A_BrainSpit => self.a_brain_spit(m),
            A_SpawnFly => self.a_spawn_fly(m),
            A_SpawnSound => {
                self.sound(Org::Mo(m), sfx_boscub);
                self.a_spawn_fly(m)
            }
            A_Explode => {
                let s = self.mo[m].target;
                self.p_radius_attack(m, s, 128)
            }
            A_FaceTarget => self.a_face_target(m),
            A_Fall => self.mo[m].flags &= !MF_SOLID,
            A_FatRaise => {
                self.a_face_target(m);
                self.sound(Org::Mo(m), sfx_manatk);
            }
            A_FatAttack1 => {
                self.a_face_target(m);
                self.mo[m].angle += FATSPREAD;
                self.fat_shot(m, 0);
                self.fat_shot(m, FATSPREAD);
            }
            A_FatAttack2 => {
                self.a_face_target(m);
                self.mo[m].angle -= FATSPREAD;
                self.fat_shot(m, 0);
                self.fat_shot(m, 0u32 - FATSPREAD * 2);
            }
            A_FatAttack3 => {
                self.a_face_target(m);
                self.fat_shot(m, 0u32 - FATSPREAD / 2);
                self.fat_shot(m, FATSPREAD / 2);
            }
            A_Fire => self.a_fire(m),
            A_StartFire => {
                self.sound(Org::Mo(m), sfx_flamst);
                self.a_fire(m)
            }
            A_FireCrackle => {
                self.sound(Org::Mo(m), sfx_flame);
                self.a_fire(m)
            }
            A_Pain => {
                let s = self.mobjinfo[self.mo[m].typ].painsound;
                if s != 0 {
                    self.sound(Org::Mo(m), s);
                }
            }
            A_PlayerScream => {
                let s = if self.commercial() && self.mo[m].health < -50 { sfx_pdiehi } else { sfx_pldeth };
                self.sound(Org::Mo(m), s);
            }
            A_Scream => {
                let o = &self.mo[m];
                let typ = o.typ;
                let ds = self.mobjinfo[typ].deathsound;
                let s = if ds == 0 {
                    return;
                } else if (sfx_podth1..=sfx_podth3).contains(&ds) {
                    sfx_podth1 + (self.p_random() % 3) as usize
                } else if ds == sfx_bgdth1 || ds == sfx_bgdth2 {
                    sfx_bgdth1 + (self.p_random() % 2) as usize
                } else {
                    ds
                };
                let org = if typ == MT_SPIDER || typ == MT_CYBORG { Org::None } else { Org::Mo(m) };
                self.sound(org, s);
            }
            A_XScream => self.sound(Org::Mo(m), sfx_slop),
            A_PosAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                let a = self.mo[m].angle;
                let slope = self.p_aim_line_attack(m, a, MISSILERANGE);
                self.sound(Org::Mo(m), sfx_pistol);
                self.hitscan(m, a, slope);
            }
            A_SPosAttack | A_CPosAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.sound(Org::Mo(m), sfx_shotgn);
                self.a_face_target(m);
                let a = self.mo[m].angle;
                let slope = self.p_aim_line_attack(m, a, MISSILERANGE);
                for _ in 0..if act == A_SPosAttack { 3 } else { 1 } {
                    self.hitscan(m, a, slope);
                }
            }
            A_CPosRefire => self.refire_check(m, 40),
            A_SpidRefire => self.refire_check(m, 10),
            A_BspiAttack => self.simple_missile(m, MT_ARACHPLAZ),
            A_CyberAttack => self.simple_missile(m, MT_ROCKET),
            A_TroopAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                if self.p_check_melee_range(m) {
                    self.sound(Org::Mo(m), sfx_claw);
                    let d = (self.p_random() % 8 + 1) * 3;
                    self.hurt_target(m, d);
                    return;
                }
                self.spawn_missile_at_target(m, MT_TROOPSHOT);
            }
            A_SargAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                if self.p_check_melee_range(m) {
                    let d = (self.p_random() % 10 + 1) * 4;
                    self.hurt_target(m, d);
                }
            }
            A_HeadAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                if self.p_check_melee_range(m) {
                    let d = (self.p_random() % 6 + 1) * 10;
                    self.hurt_target(m, d);
                    return;
                }
                self.spawn_missile_at_target(m, MT_HEADSHOT);
            }
            A_BruisAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                if self.p_check_melee_range(m) {
                    self.sound(Org::Mo(m), sfx_claw);
                    let d = (self.p_random() % 8 + 1) * 10;
                    self.hurt_target(m, d);
                    return;
                }
                self.spawn_missile_at_target(m, MT_BRUISERSHOT);
            }
            A_SkelMissile => {
                let t = self.mo[m].target;
                if t == NIL {
                    return;
                }
                self.a_face_target(m);
                self.mo[m].z += 16 * FRACUNIT;
                let mo = self.p_spawn_missile(m, t, MT_TRACER);
                self.mo[m].z -= 16 * FRACUNIT;
                let o = &mut self.mo[mo];
                o.x += o.momx;
                o.y += o.momy;
                o.tracer = t;
            }
            A_SkelWhoosh => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                self.sound(Org::Mo(m), sfx_skeswg);
            }
            A_SkelFist => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                if self.p_check_melee_range(m) {
                    let d = (self.p_random() % 10 + 1) * 6;
                    self.sound(Org::Mo(m), sfx_skepch);
                    self.hurt_target(m, d);
                }
            }
            A_Tracer => self.a_tracer(m),
            A_SkullAttack => self.a_skull_attack(m),
            A_PainAttack => {
                if self.mo[m].target == NIL {
                    return;
                }
                self.a_face_target(m);
                let a = self.mo[m].angle;
                self.pain_shoot_skull(m, a);
            }
            A_PainDie => {
                self.mo[m].flags &= !MF_SOLID;
                for k in [ANG90, ANG180, ANG270] {
                    let a = self.mo[m].angle + k;
                    self.pain_shoot_skull(m, a);
                }
            }
            A_VileChase => self.a_vile_chase(m),
            A_VileStart => self.sound(Org::Mo(m), sfx_vilatk),
            A_VileTarget => {
                let t = self.mo[m].target;
                if t == NIL {
                    return;
                }
                self.a_face_target(m);
                let (tx, tz) = (self.mo[t].x, self.mo[t].z);
                let fog = self.p_spawn_mobj(tx, tx, tz, MT_FIRE); // y := target.x, sic
                self.mo[m].tracer = fog;
                self.mo[fog].target = m;
                self.mo[fog].tracer = t;
                self.a_fire(fog);
            }
            A_VileAttack => self.a_vile_attack(m),
            // psprite actions never appear in mobj states of the shipped tables
            _ => {}
        }
    }

    /// Mobj thinkers in list order, without removed ones.
    fn live_mobjs(&self) -> impl Iterator<Item = usize> + '_ {
        self.thinkers.iter().filter_map(move |t| match *t {
            Th::Mobj(i) if !self.mo[i].removed => Some(i),
            _ => None,
        })
    }

    fn hitscan(&mut self, m: usize, bangle: u32, slope: i32) {
        let a = bangle + (self.p_subrandom() << 20) as u32;
        let d = (self.p_random() % 5 + 1) * 3;
        self.p_line_attack(m, a, MISSILERANGE, slope, d);
    }
    fn hurt_target(&mut self, m: usize, d: i32) {
        let t = self.mo[m].target;
        self.p_damage_mobj(t, m, m, d);
    }
    fn spawn_missile_at_target(&mut self, m: usize, typ: usize) -> usize {
        let t = self.mo[m].target;
        self.p_spawn_missile(m, t, typ)
    }
    fn simple_missile(&mut self, m: usize, typ: usize) {
        if self.mo[m].target == NIL {
            return;
        }
        self.a_face_target(m);
        self.spawn_missile_at_target(m, typ);
    }
    fn fat_shot(&mut self, m: usize, spread: u32) {
        if self.mo[m].target == NIL {
            return; // the original would crash
        }
        let mo = self.spawn_missile_at_target(m, MT_FATSHOT);
        if spread != 0 {
            let sp = self.mobjinfo[MT_FATSHOT].speed;
            let o = &mut self.mo[mo];
            o.angle += spread;
            o.momx = fmul(sp, finecosine(o.angle >> 19));
            o.momy = fmul(sp, finesine(o.angle >> 19));
        }
    }
    fn refire_check(&mut self, m: usize, limit: i32) {
        self.a_face_target(m);
        if self.p_random() < limit {
            return;
        }
        let t = self.mo[m].target;
        if t == NIL || self.mo[t].health <= 0 || !self.p_check_sight(m, t) {
            let s = self.mobjinfo[self.mo[m].typ].seestate;
            self.p_set_mobj_state(m, s);
        }
    }

    // ------------------------------------------------------------ sound flood

    pub fn p_noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = target;
        self.validcount += 1;
        let s = self.subsectors[self.mo[emitter].subsector].sector;
        self.recursive_sound(s, 0);
    }
    fn recursive_sound(&mut self, sec: usize, blocks: i32) {
        let s = &mut self.sectors[sec];
        if s.validcount == self.validcount && s.soundtraversed <= blocks + 1 {
            return;
        }
        s.validcount = self.validcount;
        s.soundtraversed = blocks + 1;
        s.soundtarget = self.soundtarget;
        for i in s.firstline..s.firstline + s.linecount {
            let li = self.linebuffer[i];
            let l = self.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.p_line_opening(li);
            if self.m.openrange <= 0 {
                continue;
            }
            let other = if l.front == sec { l.back } else { l.front };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if blocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, blocks);
            }
        }
    }

    // ------------------------------------------------------------ ranges

    fn p_check_melee_range(&mut self, m: usize) -> bool {
        let o = &self.mo[m];
        let t = o.target;
        if t == NIL {
            return false;
        }
        let p = &self.mo[t];
        let dist = aprox_distance(p.x - o.x, p.y - o.y);
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.typ].radius {
            return false;
        }
        self.p_check_sight(m, t)
    }

    fn p_check_missile_range(&mut self, m: usize) -> bool {
        let t = self.mo[m].target;
        if !self.p_check_sight(m, t) {
            return false;
        }
        let (tx, ty) = (self.mo[t].x, self.mo[t].y);
        let o = &mut self.mo[m];
        if o.flags & MF_JUSTHIT != 0 {
            o.flags &= !MF_JUSTHIT;
            return true;
        }
        if o.reactiontime != 0 {
            return false;
        }
        let mut dist = aprox_distance(o.x - tx, o.y - ty) - 64 * FRACUNIT;
        if self.mobjinfo[o.typ].meleestate == 0 {
            dist -= 128 * FRACUNIT;
        }
        dist >>= 16;
        let typ = o.typ;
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
        if dist > 200 {
            dist = 200;
        }
        if typ == MT_CYBORG && dist > 160 {
            dist = 160;
        }
        self.p_random() >= dist
    }

    // ------------------------------------------------------------ movement

    fn p_move(&mut self, m: usize) -> bool {
        let o = &self.mo[m];
        let dir = o.movedir;
        if dir == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&dir) {
            fatal("Weird actor->movedir!");
        }
        let sp = self.mobjinfo[o.typ].speed;
        let tx = o.x + sp * XSPEED[dir as usize];
        let ty = o.y + sp * YSPEED[dir as usize];
        if !self.p_try_move(m, tx, ty) {
            let o = &mut self.mo[m];
            if o.flags & MF_FLOAT != 0 && self.m.floatok {
                if o.z < self.m.tmfloorz {
                    o.z += FLOATSPEED;
                } else {
                    o.z -= FLOATSPEED;
                }
                o.flags |= MF_INFLOAT;
                return true;
            }
            if self.m.numspechit == 0 {
                return false;
            }
            o.movedir = DI_NODIR;
            let mut good = false;
            loop {
                let old = self.m.numspechit;
                self.m.numspechit -= 1;
                if old <= 0 {
                    break;
                }
                let li = self.m.spechit[old as usize - 1];
                if self.p_use_special_line(m, li, 0) {
                    good = true;
                }
            }
            return good;
        }
        let o = &mut self.mo[m];
        o.flags &= !MF_INFLOAT;
        if o.flags & MF_FLOAT == 0 {
            o.z = o.floorz;
        }
        true
    }

    fn p_try_walk(&mut self, m: usize, dir: i32) -> bool {
        self.mo[m].movedir = dir;
        if !self.p_move(m) {
            return false;
        }
        self.mo[m].movecount = self.p_random() & 15;
        true
    }

    fn p_new_chase_dir(&mut self, m: usize) {
        let o = &self.mo[m];
        if o.target == NIL {
            fatal("P_NewChaseDir: called with no target");
        }
        let olddir = o.movedir;
        let turn = OPPOSITE[olddir as usize];
        let dx = self.mo[o.target].x - o.x;
        let dy = self.mo[o.target].y - o.y;
        const T: i32 = 10 * FRACUNIT;
        let mut d1 = if dx > T {
            0
        } else if dx < -T {
            4
        } else {
            DI_NODIR
        };
        let mut d2 = if dy < -T {
            6
        } else if dy > T {
            2
        } else {
            DI_NODIR
        };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let d = DIAGS[(((dy < 0) as usize) << 1) + (dx > 0) as usize];
            self.mo[m].movedir = d;
            if d != turn && self.p_try_walk(m, d) {
                return;
            }
        }
        if self.p_random() > 200 || iabs(dy) > iabs(dx) {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turn {
            d1 = DI_NODIR;
        }
        if d2 == turn {
            d2 = DI_NODIR;
        }
        for d in [d1, d2, olddir] {
            if d != DI_NODIR && self.p_try_walk(m, d) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for d in 0..8 {
                if d != turn && self.p_try_walk(m, d) {
                    return;
                }
            }
        } else {
            for d in (0..8).rev() {
                if d != turn && self.p_try_walk(m, d) {
                    return;
                }
            }
        }
        if turn != DI_NODIR && self.p_try_walk(m, turn) {
            return;
        }
        self.mo[m].movedir = DI_NODIR;
    }

    fn p_look_for_players(&mut self, m: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo[m].lastlook - 1) & 3;
        loop {
            let ll = self.mo[m].lastlook;
            let pi = ll as usize;
            if self.playeringame[pi] {
                let e = c == 2;
                c += 1;
                if e || ll == stop {
                    return false;
                }
                let pm = self.players[pi].mo;
                if self.players[pi].health > 0 && self.p_check_sight(m, pm) {
                    let (o, p) = (&self.mo[m], &self.mo[pm]);
                    let mut ok = true;
                    if !allaround {
                        let an = point_to_angle2(o.x, o.y, p.x, p.y) - o.angle;
                        if an > ANG90 && an < ANG270 && aprox_distance(p.x - o.x, p.y - o.y) > MELEERANGE {
                            ok = false;
                        }
                    }
                    if ok {
                        self.mo[m].target = pm;
                        return true;
                    }
                }
            }
            self.mo[m].lastlook = (ll + 1) & 3;
        }
    }

    fn a_look(&mut self, m: usize) {
        self.mo[m].threshold = 0;
        let t = self.sectors[self.subsectors[self.mo[m].subsector].sector].soundtarget;
        let mut see = false;
        if t != NIL && self.mo[t].flags & MF_SHOOTABLE != 0 {
            self.mo[m].target = t;
            see = self.mo[m].flags & MF_AMBUSH == 0 || self.p_check_sight(m, t);
        }
        if !see && !self.p_look_for_players(m, false) {
            return;
        }
        let typ = self.mo[m].typ;
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            let s = if (sfx_posit1..=sfx_posit3).contains(&info.seesound) {
                sfx_posit1 + (self.p_random() % 3) as usize
            } else if info.seesound == sfx_bgsit1 || info.seesound == sfx_bgsit2 {
                sfx_bgsit1 + (self.p_random() % 2) as usize
            } else {
                info.seesound
            };
            let org = if typ == MT_SPIDER || typ == MT_CYBORG { Org::None } else { Org::Mo(m) };
            self.sound(org, s);
        }
        self.p_set_mobj_state(m, info.seestate);
    }

    fn a_chase(&mut self, m: usize) {
        let t = self.mo[m].target;
        let dead = t == NIL || self.mo[t].health <= 0;
        let shootable = t != NIL && self.mo[t].flags & MF_SHOOTABLE != 0;
        let o = &mut self.mo[m];
        let info = self.mobjinfo[o.typ];
        if o.reactiontime != 0 {
            o.reactiontime -= 1;
        }
        if o.threshold != 0 {
            if dead {
                o.threshold = 0;
            } else {
                o.threshold -= 1;
            }
        }
        if o.movedir < 8 {
            o.angle &= 0xE000_0000;
            let delta = (o.angle - ((o.movedir as u32) << 29)) as i32;
            if delta > 0 {
                o.angle -= ANG45;
            } else if delta < 0 {
                o.angle += ANG45;
            }
        }
        if !shootable {
            if self.p_look_for_players(m, true) {
                return;
            }
            self.p_set_mobj_state(m, info.spawnstate);
            return;
        }
        if o.flags & MF_JUSTATTACKED != 0 {
            o.flags &= !MF_JUSTATTACKED;
            if self.gameskill != SK_NIGHTMARE && !self.fastparm {
                self.p_new_chase_dir(m);
            }
            return;
        }
        if info.meleestate != 0 && self.p_check_melee_range(m) {
            if info.attacksound != 0 {
                self.sound(Org::Mo(m), info.attacksound);
            }
            self.p_set_mobj_state(m, info.meleestate);
            return;
        }
        if info.missilestate != 0
            && !(self.gameskill < SK_NIGHTMARE && !self.fastparm && self.mo[m].movecount != 0)
            && self.p_check_missile_range(m)
        {
            self.p_set_mobj_state(m, info.missilestate);
            self.mo[m].flags |= MF_JUSTATTACKED;
            return;
        }
        if self.netgame
            && self.mo[m].threshold == 0
            && !self.p_check_sight(m, t)
            && self.p_look_for_players(m, true)
        {
            return;
        }
        self.mo[m].movecount -= 1;
        if self.mo[m].movecount < 0 || !self.p_move(m) {
            self.p_new_chase_dir(m);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.sound(Org::Mo(m), info.activesound);
        }
    }

    fn a_face_target(&mut self, m: usize) {
        let t = self.mo[m].target;
        if t == NIL {
            return;
        }
        let (tx, ty, tf) = (self.mo[t].x, self.mo[t].y, self.mo[t].flags);
        let o = &mut self.mo[m];
        o.flags &= !MF_AMBUSH;
        o.angle = point_to_angle2(o.x, o.y, tx, ty);
        if tf & MF_SHADOW != 0 {
            let r = self.p_subrandom();
            self.mo[m].angle += (r << 21) as u32;
        }
    }

    // ------------------------------------------------------------ specific monsters

    fn a_tracer(&mut self, m: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, mx, my) = {
            let o = &self.mo[m];
            (o.x, o.y, o.z, o.momx, o.momy)
        };
        self.p_spawn_puff(x, y, z);
        let th = self.p_spawn_mobj(x - mx, y - my, z, MT_SMOKE);
        self.mo[th].momz = FRACUNIT;
        self.tics_minus(th, 3);
        let d = self.mo[m].tracer;
        if d == NIL || self.mo[d].health <= 0 {
            return;
        }
        let (dx, dy, dz) = (self.mo[d].x, self.mo[d].y, self.mo[d].z);
        let sp = self.mobjinfo[self.mo[m].typ].speed;
        let o = &mut self.mo[m];
        let exact = point_to_angle2(o.x, o.y, dx, dy);
        if exact != o.angle {
            if exact - o.angle > 0x8000_0000 {
                o.angle -= TRACEANGLE;
                if exact - o.angle < 0x8000_0000 {
                    o.angle = exact;
                }
            } else {
                o.angle += TRACEANGLE;
                if exact - o.angle > 0x8000_0000 {
                    o.angle = exact;
                }
            }
        }
        o.momx = fmul(sp, finecosine(o.angle >> 19));
        o.momy = fmul(sp, finesine(o.angle >> 19));
        let dist = (aprox_distance(dx - o.x, dy - o.y) / sp).max(1);
        let slope = (dz + 40 * FRACUNIT - o.z) / dist;
        if slope < o.momz {
            o.momz -= FRACUNIT / 8;
        } else {
            o.momz += FRACUNIT / 8;
        }
    }

    pub fn pit_vile_check(&mut self, t: usize) -> bool {
        let o = &self.mo[t];
        if o.flags & MF_CORPSE == 0 || o.tics != -1 {
            return true;
        }
        let info = &self.mobjinfo[o.typ];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius + self.mobjinfo[MT_VILE].radius;
        if iabs(o.x - self.viletryx) > maxdist || iabs(o.y - self.viletryy) > maxdist {
            return true;
        }
        self.corpsehit = t;
        let o = &mut self.mo[t];
        o.momx = 0;
        o.momy = 0;
        o.height <<= 2;
        let (x, y) = (o.x, o.y);
        let check = self.p_check_position(t, x, y);
        self.mo[t].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, m: usize) {
        let o = &self.mo[m];
        if o.movedir != DI_NODIR {
            let sp = self.mobjinfo[o.typ].speed;
            self.viletryx = o.x + sp * XSPEED[o.movedir as usize];
            self.viletryy = o.y + sp * YSPEED[o.movedir as usize];
            const R: i32 = 64 * FRACUNIT;
            let xl = (self.viletryx - self.bmaporgx - R) >> 23;
            let xh = (self.viletryx - self.bmaporgx + R) >> 23;
            let yl = (self.viletryy - self.bmaporgy - R) >> 23;
            let yh = (self.viletryy - self.bmaporgy + R) >> 23;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things(bx, by, ThingFn::VileCheck) {
                        let c = self.corpsehit;
                        let tmp = self.mo[m].target;
                        self.mo[m].target = c;
                        self.a_face_target(m);
                        self.mo[m].target = tmp;
                        self.p_set_mobj_state(m, S_VILE_HEAL1);
                        self.sound(Org::Mo(c), sfx_slop);
                        let info = self.mobjinfo[self.mo[c].typ];
                        self.p_set_mobj_state(c, info.raisestate);
                        let o = &mut self.mo[c];
                        o.height <<= 2;
                        o.flags = info.flags;
                        o.health = info.spawnhealth;
                        o.target = NIL;
                        return;
                    }
                }
            }
        }
        self.a_chase(m);
    }

    fn a_fire(&mut self, m: usize) {
        let d = self.mo[m].tracer;
        if d == NIL {
            return;
        }
        let v = self.mo[m].target;
        if !self.p_check_sight(v, d) {
            return;
        }
        self.p_unset_thing_position(m);
        let (dx, dy, dz, da) = (self.mo[d].x, self.mo[d].y, self.mo[d].z, self.mo[d].angle >> 19);
        let o = &mut self.mo[m];
        o.x = dx + fmul(24 * FRACUNIT, finecosine(da));
        o.y = dy + fmul(24 * FRACUNIT, finesine(da));
        o.z = dz;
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
        self.sound(Org::Mo(m), sfx_barexp);
        self.p_damage_mobj(t, m, m, 20);
        self.mo[t].momz = 1000 * FRACUNIT / self.mobjinfo[self.mo[t].typ].mass;
        let an = self.mo[m].angle >> 19;
        let f = self.mo[m].tracer;
        if f == NIL {
            return;
        }
        self.mo[f].x = self.mo[t].x - fmul(24 * FRACUNIT, finecosine(an));
        self.mo[f].y = self.mo[t].y - fmul(24 * FRACUNIT, finesine(an));
        self.p_radius_attack(f, m, 70);
    }

    fn a_skull_attack(&mut self, m: usize) {
        let d = self.mo[m].target;
        if d == NIL {
            return;
        }
        self.mo[m].flags |= MF_SKULLFLY;
        let s = self.mobjinfo[self.mo[m].typ].attacksound;
        self.sound(Org::Mo(m), s);
        self.a_face_target(m);
        let (dx, dy, dz, dh) = (self.mo[d].x, self.mo[d].y, self.mo[d].z, self.mo[d].height);
        let o = &mut self.mo[m];
        let an = o.angle >> 19;
        o.momx = fmul(SKULLSPEED, finecosine(an));
        o.momy = fmul(SKULLSPEED, finesine(an));
        let dist = (aprox_distance(dx - o.x, dy - o.y) / SKULLSPEED).max(1);
        o.momz = (dz + (dh >> 1) - o.z) / dist;
    }

    fn pain_shoot_skull(&mut self, m: usize, angle: u32) {
        if self.live_mobjs().filter(|&i| self.mo[i].typ == MT_SKULL).count() > 20 {
            return;
        }
        let an = angle >> 19;
        let o = &self.mo[m];
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[o.typ].radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let x = o.x + fmul(prestep, finecosine(an));
        let y = o.y + fmul(prestep, finesine(an));
        let z = o.z + 8 * FRACUNIT;
        let n = self.p_spawn_mobj(x, y, z, MT_SKULL);
        if !self.p_try_move(n, x, y) {
            self.p_damage_mobj(n, m, m, 10000);
            return;
        }
        self.mo[n].target = self.mo[m].target;
        self.a_skull_attack(n);
    }

    // ------------------------------------------------------------ bosses

    fn others_alive(&self, m: usize) -> bool {
        let typ = self.mo[m].typ;
        self.live_mobjs().any(|i| i != m && self.mo[i].typ == typ && self.mo[i].health > 0)
    }

    fn a_keen_die(&mut self, m: usize) {
        self.mo[m].flags &= !MF_SOLID;
        if self.others_alive(m) {
            return;
        }
        self.ev_do_door(666, DoorKind::Open);
    }

    fn a_boss_death(&mut self, m: usize) {
        let t = self.mo[m].typ;
        let com = self.commercial();
        let map = self.gamemap;
        let ep = self.gameepisode;
        if com {
            if map != 7 || (t != MT_FATSO && t != MT_BABY) {
                return;
            }
        } else if self.gameversion < EXE_ULTIMATE {
            if map != 8 || (t == MT_BRUISER && ep != 1) {
                return;
            }
        } else {
            let ok = match ep {
                1 => map == 8 && t == MT_BRUISER,
                2 => map == 8 && t == MT_CYBORG,
                3 => map == 8 && t == MT_SPIDER,
                4 => (map == 6 && t == MT_CYBORG) || (map == 8 && t == MT_SPIDER),
                _ => map == 8,
            };
            if !ok {
                return;
            }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        if self.others_alive(m) {
            return;
        }
        if com {
            if t == MT_FATSO {
                self.ev_do_floor(666, NIL, FloorKind::LowerFloorToLowest);
            } else {
                self.ev_do_floor(667, NIL, FloorKind::RaiseToTexture);
            }
            return;
        }
        match ep {
            1 => {
                self.ev_do_floor(666, NIL, FloorKind::LowerFloorToLowest);
                return;
            }
            4 if map == 6 => {
                self.ev_do_door(666, DoorKind::BlazeOpen);
                return;
            }
            4 if map == 8 => {
                self.ev_do_floor(666, NIL, FloorKind::LowerFloorToLowest);
                return;
            }
            _ => {}
        }
        self.g_exit_level();
    }

    fn brain_rocket(&mut self, x: i32, y: i32) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.p_spawn_mobj(x, y, z, MT_ROCKET);
        self.mo[th].momz = self.p_random() * 512;
        self.p_set_mobj_state(th, S_BRAINEXPLODE1);
        self.tics_minus(th, 7);
    }

    fn a_brain_spit(&mut self, m: usize) {
        self.brain_easy ^= 1;
        if self.gameskill <= 1 && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            fatal("A_BrainSpit: no targets");
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.p_spawn_missile(m, targ, MT_SPAWNSHOT);
        let dy = self.mo[targ].y - self.mo[m].y;
        let o = &mut self.mo[n];
        o.target = targ;
        if o.momy == 0 {
            fatal("A_BrainSpit: division by zero");
        }
        o.reactiontime = (dy / o.momy) / self.states[o.state].tics.max(1);
        self.sound(Org::None, sfx_bospit);
    }

    fn a_spawn_fly(&mut self, m: usize) {
        let o = &mut self.mo[m];
        o.reactiontime -= 1;
        if o.reactiontime != 0 {
            return;
        }
        let t = o.target;
        let (x, y, z) = (self.mo[t].x, self.mo[t].y, self.mo[t].z);
        let fog = self.p_spawn_mobj(x, y, z, MT_SPAWNFIRE);
        self.sound(Org::Mo(fog), sfx_telept);
        let r = self.p_random();
        let typ = match r {
            0..=49 => MT_TROOP,
            50..=89 => MT_SERGEANT,
            90..=119 => MT_SHADOWS,
            120..=129 => MT_PAIN,
            130..=159 => MT_HEAD,
            160..=161 => MT_VILE,
            162..=171 => MT_UNDEAD,
            172..=191 => MT_BABY,
            192..=221 => MT_FATSO,
            222..=245 => MT_KNIGHT,
            _ => MT_BRUISER,
        };
        let n = self.p_spawn_mobj(x, y, z, typ);
        if self.p_look_for_players(n, true) {
            let s = self.mobjinfo[typ].seestate;
            self.p_set_mobj_state(n, s);
        }
        let (x, y) = (self.mo[n].x, self.mo[n].y);
        self.p_teleport_move(n, x, y);
        self.p_remove_mobj(m);
    }
}
