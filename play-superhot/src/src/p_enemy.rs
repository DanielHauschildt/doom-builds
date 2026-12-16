//! Chapter 06: monster AI and mobj action functions.
use crate::data::*;
use crate::game::*;
use crate::info::Action;
use crate::math::*;
use crate::sound::Origin;

const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0x0C00_0000;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    pub fn mobj_action(&mut self, a: Action, m: usize) {
        use Action::*;
        match a {
            None => {}
            BFGSpray => self.a_bfg_spray(m),
            BabyMetal => { self.snd_at(m, sfx_bspwlk); self.a_chase(m); }
            Hoof => { self.snd_at(m, sfx_hoof); self.a_chase(m); }
            Metal => { self.snd_at(m, sfx_metal); self.a_chase(m); }
            BossDeath => self.a_boss_death(m),
            BrainAwake => {
                self.braintargets = self.live_mobjs().into_iter().filter(|&t| self.mobjs[t].typ == MT_BOSSTARGET).collect();
                self.braintargeton = 0;
                self.start_sound(Origin::None, sfx_bossit);
            }
            BrainPain => self.start_sound(Origin::None, sfx_bospn),
            BrainScream => self.a_brain_scream(m),
            BrainExplode => {
                let mo = self.mobjs[m];
                let x = mo.x + self.p_subrandom() * 2048;
                self.brain_rocket(x, mo.y);
            }
            BrainDie => self.exit_level(),
            BrainSpit => self.a_brain_spit(m),
            SpawnSound => { self.snd_at(m, sfx_boscub); self.a_spawn_fly(m); }
            SpawnFly => self.a_spawn_fly(m),
            BruisAttack => {
                let t = self.mobjs[m].target;
                if t == NIL { return; }
                if self.check_melee_range(m) {
                    self.snd_at(m, sfx_claw);
                    let d = (self.p_random() % 8 + 1) * 10;
                    self.damage_mobj(t, m, m, d);
                    return;
                }
                self.spawn_missile(m, t, MT_BRUISERSHOT);
            }
            BspiAttack => self.simple_missile(m, MT_ARACHPLAZ),
            CyberAttack => self.simple_missile(m, MT_ROCKET),
            PosAttack => {
                if self.mobjs[m].target == NIL { return; }
                self.a_face_target(m);
                let angle = self.mobjs[m].angle;
                let slope = self.aim_line_attack(m, angle, MISSILERANGE);
                self.snd_at(m, sfx_pistol);
                self.bullet(m, angle, slope);
            }
            SPosAttack | CPosAttack => {
                if self.mobjs[m].target == NIL { return; }
                self.snd_at(m, sfx_shotgn);
                self.a_face_target(m);
                let angle = self.mobjs[m].angle;
                let slope = self.aim_line_attack(m, angle, MISSILERANGE);
                for _ in 0..(if a == SPosAttack { 3 } else { 1 }) { self.bullet(m, angle, slope); }
            }
            CPosRefire => self.refire(m, 40),
            SpidRefire => self.refire(m, 10),
            Chase => self.a_chase(m),
            Explode => { let t = self.mobjs[m].target; self.radius_attack(m, t, 128); }
            FaceTarget => self.a_face_target(m),
            Fall => self.mobjs[m].flags &= !MF_SOLID,
            FatRaise => { self.a_face_target(m); self.snd_at(m, sfx_manatk); }
            FatAttack1 => {
                self.a_face_target(m);
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_add(FATSPREAD);
                let t = self.need_target(m);
                self.spawn_missile(m, t, MT_FATSHOT);
                self.fat_shot(m, t, FATSPREAD);
            }
            FatAttack2 => {
                self.a_face_target(m);
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_sub(FATSPREAD);
                let t = self.need_target(m);
                self.spawn_missile(m, t, MT_FATSHOT);
                self.fat_shot(m, t, (FATSPREAD * 2).wrapping_neg());
            }
            FatAttack3 => {
                self.a_face_target(m);
                let t = self.need_target(m);
                self.fat_shot(m, t, (FATSPREAD / 2).wrapping_neg());
                self.fat_shot(m, t, FATSPREAD / 2);
            }
            StartFire => { self.snd_at(m, sfx_flamst); self.a_fire(m); }
            FireCrackle => { self.snd_at(m, sfx_flame); self.a_fire(m); }
            Fire => self.a_fire(m),
            HeadAttack => {
                let t = self.mobjs[m].target;
                if t == NIL { return; }
                self.a_face_target(m);
                if self.check_melee_range(m) {
                    let d = (self.p_random() % 6 + 1) * 10;
                    self.damage_mobj(t, m, m, d);
                    return;
                }
                self.spawn_missile(m, t, MT_HEADSHOT);
            }
            TroopAttack => {
                let t = self.mobjs[m].target;
                if t == NIL { return; }
                self.a_face_target(m);
                if self.check_melee_range(m) {
                    self.snd_at(m, sfx_claw);
                    let d = (self.p_random() % 8 + 1) * 3;
                    self.damage_mobj(t, m, m, d);
                    return;
                }
                self.spawn_missile(m, t, MT_TROOPSHOT);
            }
            SargAttack => {
                let t = self.mobjs[m].target;
                if t == NIL { return; }
                self.a_face_target(m);
                if self.version >= Version::V1_5 && !self.check_melee_range(m) { return; }
                let d = (self.p_random() % 10 + 1) * 4;
                if self.version <= Version::V1_2 {
                    let an = self.mobjs[m].angle;
                    self.line_attack(m, an, MELEERANGE, 0, d);
                } else { self.damage_mobj(t, m, m, d); }
            }
            KeenDie => {
                self.mobjs[m].flags &= !MF_SOLID;
                let typ = self.mobjs[m].typ;
                if self.live_mobjs().iter().any(|&o| o != m && self.mobjs[o].typ == typ && self.mobjs[o].health > 0) { return; }
                self.ev_do_door(666, crate::p_spec::D_OPEN);
            }
            Look => self.a_look(m),
            Pain => { let s = self.mobjinfo[self.mobjs[m].typ].painsound; if s != 0 { self.snd_at(m, s); } }
            PainAttack => {
                if self.mobjs[m].target == NIL { return; }
                self.a_face_target(m);
                let an = self.mobjs[m].angle;
                self.pain_shoot_skull(m, an);
            }
            PainDie => {
                self.mobjs[m].flags &= !MF_SOLID;
                for q in [ANG90, ANG180, ANG270] { let an = self.mobjs[m].angle.wrapping_add(q); self.pain_shoot_skull(m, an); }
            }
            PlayerScream => {
                let s = if self.commercial() && self.mobjs[m].health < -50 { sfx_pdiehi } else { sfx_pldeth };
                self.snd_at(m, s);
            }
            Scream => {
                let typ = self.mobjs[m].typ;
                let s = match self.mobjinfo[typ].deathsound {
                    0 => return,
                    s if s == sfx_podth1 || s == sfx_podth2 || s == sfx_podth3 => sfx_podth1 + (self.p_random() % 3) as usize,
                    s if s == sfx_bgdth1 || s == sfx_bgdth2 => sfx_bgdth1 + (self.p_random() % 2) as usize,
                    s => s,
                };
                self.boss_snd(m, s);
            }
            XScream => self.snd_at(m, sfx_slop),
            SkelFist => {
                let t = self.mobjs[m].target;
                if t == NIL { return; }
                self.a_face_target(m);
                if self.check_melee_range(m) {
                    let d = (self.p_random() % 10 + 1) * 6;
                    self.snd_at(m, sfx_skepch);
                    self.damage_mobj(t, m, m, d);
                }
            }
            SkelWhoosh => { if self.mobjs[m].target != NIL { self.a_face_target(m); self.snd_at(m, sfx_skeswg); } }
            SkelMissile => {
                let t = self.mobjs[m].target;
                if t == NIL { return; }
                self.a_face_target(m);
                self.mobjs[m].z += 16 * FRACUNIT;
                let th = self.spawn_missile(m, t, MT_TRACER);
                self.mobjs[m].z -= 16 * FRACUNIT;
                let mo = &mut self.mobjs[th];
                mo.x += mo.momx; mo.y += mo.momy; mo.tracer = t;
            }
            SkullAttack => self.a_skull_attack(m),
            Tracer => self.a_tracer(m),
            VileStart => self.snd_at(m, sfx_vilatk),
            VileChase => self.a_vile_chase(m),
            VileTarget => {
                let t = self.mobjs[m].target;
                if t == NIL { return; }
                self.a_face_target(m);
                let d = self.mobjs[t];
                let fog = self.spawn_mobj(d.x, d.x, d.z, MT_FIRE); // sic: y := target.x
                self.mobjs[m].tracer = fog;
                self.mobjs[fog].target = m;
                self.mobjs[fog].tracer = t;
                self.a_fire(fog);
            }
            VileAttack => self.a_vile_attack(m),
            // weapon (psprite) actions never appear in mobj states
            _ => {}
        }
    }
    fn need_target(&self, m: usize) -> usize {
        let t = self.mobjs[m].target;
        if t == NIL { fatal("A_FatAttack: no target"); }
        t
    }
    fn snd_at(&mut self, m: usize, s: usize) { self.start_sound(Origin::Mobj(m), s); }
    fn boss_snd(&mut self, m: usize, s: usize) {
        let typ = self.mobjs[m].typ;
        self.start_sound(if typ == MT_SPIDER || typ == MT_CYBORG { Origin::None } else { Origin::Mobj(m) }, s);
    }
    fn simple_missile(&mut self, m: usize, typ: usize) {
        let t = self.mobjs[m].target;
        if t == NIL { return; }
        self.a_face_target(m);
        self.spawn_missile(m, t, typ);
    }
    fn bullet(&mut self, m: usize, angle: u32, slope: i32) {
        let an = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let d = (self.p_random() % 5 + 1) * 3;
        self.line_attack(m, an, MISSILERANGE, slope, d);
    }
    fn fat_shot(&mut self, m: usize, t: usize, da: u32) {
        let th = self.spawn_missile(m, t, MT_FATSHOT);
        let speed = self.mobjinfo[MT_FATSHOT].speed;
        let mo = &mut self.mobjs[th];
        mo.angle = mo.angle.wrapping_add(da);
        mo.momx = fixed_mul(speed, acos(mo.angle));
        mo.momy = fixed_mul(speed, asin(mo.angle));
    }
    fn refire(&mut self, m: usize, chance: i32) {
        self.a_face_target(m);
        if self.p_random() < chance { return; }
        let t = self.mobjs[m].target;
        if t == NIL || self.mobjs[t].health <= 0 || !self.check_sight(m, t) {
            let s = self.mobjinfo[self.mobjs[m].typ].seestate;
            self.set_mobj_state(m, s);
        }
    }

    // ---- sound propagation
    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = target;
        self.validcount += 1;
        let s = self.mobj_sector(emitter);
        self.recursive_sound(s, 0);
    }
    fn recursive_sound(&mut self, s: usize, blocks: i32) {
        let sec = &mut self.sectors[s];
        if sec.validcount == self.validcount && sec.soundtraversed <= blocks + 1 { return; }
        sec.validcount = self.validcount;
        sec.soundtraversed = blocks + 1;
        sec.soundtarget = self.soundtarget;
        let (first, n) = (sec.firstline, sec.linecount);
        for i in first..first + n {
            let l = self.linebuf[i];
            let (fl, sn) = (self.lines[l].flags, self.lines[l].sidenum);
            if fl & ML_TWOSIDED == 0 { continue; }
            self.line_opening(l);
            if self.openrange <= 0 { continue; }
            let o = if self.sides[sn[0] as usize].sector == s { sn[1] } else { sn[0] };
            let other = self.sides[o as usize].sector;
            if fl & ML_SOUNDBLOCK != 0 { if blocks == 0 { self.recursive_sound(other, 1); } } else { self.recursive_sound(other, blocks); }
        }
    }

    // ---- range checks
    fn check_melee_range(&mut self, m: usize) -> bool {
        let a = &self.mobjs[m];
        if a.target == NIL { return false; }
        let t = a.target;
        let p = &self.mobjs[t];
        let dist = aprox_distance(p.x - a.x, p.y - a.y);
        let range = if self.version < Version::V1_5 { MELEERANGE } else { MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.typ].radius };
        dist < range && self.check_sight(m, t)
    }
    fn check_missile_range(&mut self, m: usize) -> bool {
        let t = self.mobjs[m].target;
        if !self.check_sight(m, t) { return false; }
        let a = &mut self.mobjs[m];
        if a.flags & MF_JUSTHIT != 0 { a.flags &= !MF_JUSTHIT; return true; }
        if a.reactiontime != 0 { return false; }
        let a = self.mobjs[m];
        let tm = &self.mobjs[t];
        let mut dist = aprox_distance(a.x - tm.x, a.y - tm.y) - 64 * FRACUNIT;
        if self.mobjinfo[a.typ].meleestate == S_NULL { dist -= 128 * FRACUNIT; }
        dist >>= 16;
        if a.typ == MT_VILE && dist > 14 * 64 { return false; }
        if a.typ == MT_UNDEAD {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if matches!(a.typ, MT_CYBORG | MT_SPIDER | MT_SKULL) { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if a.typ == MT_CYBORG && dist > 160 { dist = 160; }
        self.p_random() >= dist
    }

    // ---- movement
    fn p_move(&mut self, m: usize) -> bool {
        let a = &self.mobjs[m];
        if a.movedir == DI_NODIR { return false; }
        if !(0..8).contains(&a.movedir) { fatal("Weird actor->movedir!"); }
        let sp = self.mobjinfo[a.typ].speed;
        let (tx, ty) = (a.x + sp * XSPEED[a.movedir as usize], a.y + sp * YSPEED[a.movedir as usize]);
        if !self.try_move(m, tx, ty) {
            let a = &mut self.mobjs[m];
            if a.flags & MF_FLOAT != 0 && self.floatok {
                if a.z < self.tmfloorz { a.z += 4 * FRACUNIT; } else { a.z -= 4 * FRACUNIT; }
                a.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 { return false; }
            a.movedir = DI_NODIR;
            let mut good = false;
            loop {
                let old = self.numspechit;
                self.numspechit = old - 1;
                if old == 0 { break; }
                let Some(&l) = self.spechit.get(self.numspechit as usize) else { break };
                if self.use_special_line(m, l, 0) { good = true; }
            }
            return good;
        }
        let a = &mut self.mobjs[m];
        a.flags &= !MF_INFLOAT;
        if a.flags & MF_FLOAT == 0 { a.z = a.floorz; }
        true
    }
    fn try_walk(&mut self, m: usize, dir: i32) -> bool {
        self.mobjs[m].movedir = dir;
        if !self.p_move(m) { return false; }
        self.mobjs[m].movecount = self.p_random() & 15;
        true
    }
    fn new_chase_dir(&mut self, m: usize) {
        let a = self.mobjs[m];
        if a.target == NIL { fatal("P_NewChaseDir: called with no target"); }
        let olddir = a.movedir;
        let turn = OPPOSITE[olddir as usize];
        let t = &self.mobjs[a.target];
        let (dx, dy) = (t.x - a.x, t.y - a.y);
        let q = 10 * FRACUNIT;
        let mut d1 = if dx > q { 0 } else if dx < -q { 4 } else { DI_NODIR };
        let mut d2 = if dy < -q { 6 } else if dy > q { 2 } else { DI_NODIR };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let d = DIAGS[(((dy < 0) as usize) << 1) + (dx > 0) as usize];
            self.mobjs[m].movedir = d;
            if d != turn && self.try_walk(m, d) { return; }
        }
        if self.p_random() > 200 || abs32(dy) > abs32(dx) { std::mem::swap(&mut d1, &mut d2); }
        if d1 == turn { d1 = DI_NODIR; }
        if d2 == turn { d2 = DI_NODIR; }
        if d1 != DI_NODIR && self.try_walk(m, d1) { return; }
        if d2 != DI_NODIR && self.try_walk(m, d2) { return; }
        if olddir != DI_NODIR && self.try_walk(m, olddir) { return; }
        if self.p_random() & 1 != 0 {
            for d in 0..8 { if d != turn && self.try_walk(m, d) { return; } }
        } else {
            for d in (0..8).rev() { if d != turn && self.try_walk(m, d) { return; } }
        }
        if turn != DI_NODIR && self.try_walk(m, turn) { return; }
        self.mobjs[m].movedir = DI_NODIR;
    }

    // ---- target acquisition
    fn look_for_players(&mut self, m: usize, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[m].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[m].lastlook;
            'next: {
                if !self.playeringame[ll as usize] { break 'next; }
                let old = c;
                c += 1;
                if old == 2 || ll == stop { return false; }
                let p = &self.players[ll as usize];
                let pm = p.mo;
                if p.health <= 0 || !self.check_sight(m, pm) { break 'next; }
                if !allaround {
                    let (a, b) = (&self.mobjs[m], &self.mobjs[pm]);
                    let an = point_to_angle(a.x, a.y, b.x, b.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 && aprox_distance(b.x - a.x, b.y - a.y) > MELEERANGE { break 'next; }
                }
                self.mobjs[m].target = pm;
                return true;
            }
            self.mobjs[m].lastlook = (ll + 1) & 3;
        }
    }
    fn a_look(&mut self, m: usize) {
        self.mobjs[m].threshold = 0;
        let targ = self.sectors[self.mobj_sector(m)].soundtarget;
        let mut see = false;
        if targ != NIL && self.mobjs[targ].flags & MF_SHOOTABLE != 0 {
            self.mobjs[m].target = targ;
            see = self.mobjs[m].flags & MF_AMBUSH == 0 || self.check_sight(m, targ);
        }
        if !see && !self.look_for_players(m, false) { return; }
        let info = self.mobjinfo[self.mobjs[m].typ];
        if info.seesound != 0 {
            let s = match info.seesound {
                s if s == sfx_posit1 || s == sfx_posit2 || s == sfx_posit3 => sfx_posit1 + (self.p_random() % 3) as usize,
                s if s == sfx_bgsit1 || s == sfx_bgsit2 => sfx_bgsit1 + (self.p_random() % 2) as usize,
                s => s,
            };
            self.boss_snd(m, s);
        }
        self.set_mobj_state(m, info.seestate);
    }
    fn a_chase(&mut self, m: usize) {
        let info = self.mobjinfo[self.mobjs[m].typ];
        let t = self.mobjs[m].target;
        let tgone = t == NIL || self.mobjs[t].health <= 0;
        let a = &mut self.mobjs[m];
        if a.reactiontime != 0 { a.reactiontime -= 1; }
        if a.threshold != 0 {
            if self.version > Version::V1_2 && tgone { a.threshold = 0; } else { a.threshold -= 1; }
        }
        if a.movedir < 8 {
            a.angle &= 0xE000_0000;
            let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
            if delta > 0 { a.angle = a.angle.wrapping_sub(ANG45); } else if delta < 0 { a.angle = a.angle.wrapping_add(ANG45); }
        }
        if t == NIL || self.mobjs[t].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(m, true) { return; }
            self.set_mobj_state(m, info.spawnstate);
            return;
        }
        let slow = self.gameskill != 4 && !self.fastparm;
        let a = &mut self.mobjs[m];
        if a.flags & MF_JUSTATTACKED != 0 {
            a.flags &= !MF_JUSTATTACKED;
            if slow { self.new_chase_dir(m); }
            return;
        }
        if info.meleestate != S_NULL && self.check_melee_range(m) {
            if info.attacksound != 0 { self.snd_at(m, info.attacksound); }
            self.set_mobj_state(m, info.meleestate);
            return;
        }
        if info.missilestate != S_NULL && !(slow && self.mobjs[m].movecount != 0) && self.check_missile_range(m) {
            self.set_mobj_state(m, info.missilestate);
            self.mobjs[m].flags |= MF_JUSTATTACKED;
            return;
        }
        if self.netgame && self.mobjs[m].threshold == 0 && !self.check_sight(m, t) && self.look_for_players(m, true) { return; }
        self.mobjs[m].movecount -= 1;
        if self.mobjs[m].movecount < 0 || !self.p_move(m) { self.new_chase_dir(m); }
        if info.activesound != 0 && self.p_random() < 3 { self.snd_at(m, info.activesound); }
    }
    pub fn a_face_target(&mut self, m: usize) {
        let a = &mut self.mobjs[m];
        if a.target == NIL { return; }
        a.flags &= !MF_AMBUSH;
        let t = self.mobjs[self.mobjs[m].target];
        let a = &mut self.mobjs[m];
        a.angle = point_to_angle(a.x, a.y, t.x, t.y);
        if t.flags & MF_SHADOW != 0 {
            let r = (self.p_subrandom() << 21) as u32;
            let a = &mut self.mobjs[m];
            a.angle = a.angle.wrapping_add(r);
        }
    }
    fn a_tracer(&mut self, m: usize) {
        if self.gametic & 3 != 0 { return; }
        let a = self.mobjs[m];
        self.spawn_puff(a.x, a.y, a.z);
        let th = self.spawn_mobj(a.x - a.momx, a.y - a.momy, a.z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        self.random_tics(th, 3);
        if a.tracer == NIL || self.mobjs[a.tracer].health <= 0 { return; }
        let dest = self.mobjs[a.tracer];
        let speed = self.mobjinfo[a.typ].speed;
        let a = &mut self.mobjs[m];
        let exact = point_to_angle(a.x, a.y, dest.x, dest.y);
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = a.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(a.angle) < 0x8000_0000 { a.angle = exact; }
            } else {
                a.angle = a.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(a.angle) > 0x8000_0000 { a.angle = exact; }
            }
        }
        a.momx = fixed_mul(speed, acos(a.angle));
        a.momy = fixed_mul(speed, asin(a.angle));
        let dist = (aprox_distance(dest.x - a.x, dest.y - a.y) / speed).max(1);
        let slope = (dest.z + 40 * FRACUNIT - a.z) / dist;
        if slope < a.momz { a.momz -= FRACUNIT / 8; } else { a.momz += FRACUNIT / 8; }
    }

    // ---- arch-vile
    fn pit_vile_check(&mut self, t: usize) -> bool {
        let th = self.mobjs[t];
        let info = self.mobjinfo[th.typ];
        if th.flags & MF_CORPSE == 0 || th.tics != -1 || info.raisestate == S_NULL { return true; }
        let maxdist = info.radius + self.mobjinfo[MT_VILE].radius;
        if abs32(th.x - self.viletryx) > maxdist || abs32(th.y - self.viletryy) > maxdist { return true; }
        self.corpsehit = t;
        let c = &mut self.mobjs[t];
        c.momx = 0; c.momy = 0;
        c.height <<= 2;
        let ok = self.check_position(t, th.x, th.y);
        self.mobjs[t].height >>= 2;
        !ok
    }
    fn a_vile_chase(&mut self, m: usize) {
        let a = self.mobjs[m];
        if a.movedir != DI_NODIR {
            let sp = self.mobjinfo[a.typ].speed;
            self.viletryx = a.x + sp * XSPEED[a.movedir as usize];
            self.viletryy = a.y + sp * YSPEED[a.movedir as usize];
            let xl = (self.viletryx - self.bmaporgx - MAXRADIUS * 2) >> 23;
            let xh = (self.viletryx - self.bmaporgx + MAXRADIUS * 2) >> 23;
            let yl = (self.viletryy - self.bmaporgy - MAXRADIUS * 2) >> 23;
            let yh = (self.viletryy - self.bmaporgy + MAXRADIUS * 2) >> 23;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if self.block_things(bx, by, Game::pit_vile_check) { continue; }
                    let c = self.corpsehit;
                    let temp = self.mobjs[m].target;
                    self.mobjs[m].target = c;
                    self.a_face_target(m);
                    self.mobjs[m].target = temp;
                    self.set_mobj_state(m, S_VILE_HEAL1);
                    self.snd_at(c, sfx_slop);
                    let info = self.mobjinfo[self.mobjs[c].typ];
                    self.set_mobj_state(c, info.raisestate);
                    let co = &mut self.mobjs[c];
                    co.height <<= 2; co.flags = info.flags; co.health = info.spawnhealth; co.target = NIL;
                    return;
                }
            }
        }
        self.a_chase(m);
    }
    fn a_fire(&mut self, m: usize) {
        let a = self.mobjs[m];
        if a.tracer == NIL { return; }
        if a.target == NIL || !self.check_sight(a.target, a.tracer) { return; }
        let d = self.mobjs[a.tracer];
        self.unset_thing_position(m);
        let mo = &mut self.mobjs[m];
        mo.x = d.x + fixed_mul(24 * FRACUNIT, acos(d.angle));
        mo.y = d.y + fixed_mul(24 * FRACUNIT, asin(d.angle));
        mo.z = d.z;
        self.set_thing_position(m);
    }
    fn a_vile_attack(&mut self, m: usize) {
        let t = self.mobjs[m].target;
        if t == NIL { return; }
        self.a_face_target(m);
        if !self.check_sight(m, t) { return; }
        self.snd_at(m, sfx_barexp);
        self.damage_mobj(t, m, m, 20);
        self.mobjs[t].momz = 1000 * FRACUNIT / self.mobjinfo[self.mobjs[t].typ].mass;
        let a = self.mobjs[m];
        if a.tracer == NIL { return; }
        let d = self.mobjs[t];
        let f = &mut self.mobjs[a.tracer];
        f.x = d.x - fixed_mul(24 * FRACUNIT, acos(a.angle));
        f.y = d.y - fixed_mul(24 * FRACUNIT, asin(a.angle));
        self.radius_attack(a.tracer, m, 70);
    }

    // ---- lost soul / pain elemental
    fn a_skull_attack(&mut self, m: usize) {
        let t = self.mobjs[m].target;
        if t == NIL { return; }
        self.mobjs[m].flags |= MF_SKULLFLY;
        let s = self.mobjinfo[self.mobjs[m].typ].attacksound;
        self.snd_at(m, s);
        self.a_face_target(m);
        let d = self.mobjs[t];
        let a = &mut self.mobjs[m];
        a.momx = fixed_mul(SKULLSPEED, acos(a.angle));
        a.momy = fixed_mul(SKULLSPEED, asin(a.angle));
        let dist = (aprox_distance(d.x - a.x, d.y - a.y) / SKULLSPEED).max(1);
        a.momz = (d.z + (d.height >> 1) - a.z) / dist;
    }
    fn pain_shoot_skull(&mut self, m: usize, angle: u32) {
        if self.live_mobjs().iter().filter(|&&t| self.mobjs[t].typ == MT_SKULL).count() > 20 { return; }
        let a = self.mobjs[m];
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[a.typ].radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let x = a.x + fixed_mul(prestep, acos(angle));
        let y = a.y + fixed_mul(prestep, asin(angle));
        let n = self.spawn_mobj(x, y, a.z + 8 * FRACUNIT, MT_SKULL);
        if !self.try_move(n, x, y) { self.damage_mobj(n, m, m, 10000); return; }
        self.mobjs[n].target = self.mobjs[m].target;
        self.a_skull_attack(n);
    }

    // ---- bosses
    fn a_boss_death(&mut self, m: usize) {
        let typ = self.mobjs[m].typ;
        let (ep, map) = (self.gameepisode, self.gamemap);
        if self.commercial() {
            if map != 7 || (typ != MT_FATSO && typ != MT_BABY) { return; }
        } else if self.version < Version::Ultimate {
            if map != 8 || (typ == MT_BRUISER && ep != 1) { return; }
        } else {
            let ok = match ep {
                1 => map == 8 && typ == MT_BRUISER,
                2 => map == 8 && typ == MT_CYBORG,
                3 => map == 8 && typ == MT_SPIDER,
                4 => (map == 6 && typ == MT_CYBORG) || (map == 8 && typ == MT_SPIDER),
                _ => map == 8,
            };
            if !ok { return; }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) { return; }
        if self.live_mobjs().iter().any(|&o| o != m && self.mobjs[o].typ == typ && self.mobjs[o].health > 0) { return; }
        use crate::p_spec::*;
        if self.commercial() {
            if typ == MT_FATSO { self.ev_do_floor(666, NIL, F_LOWERTOLOWEST); return; }
            if typ == MT_BABY { self.ev_do_floor(667, NIL, F_RAISETOTEXTURE); return; }
        } else {
            match (ep, map) {
                (1, _) => { self.ev_do_floor(666, NIL, F_LOWERTOLOWEST); return; }
                (4, 6) => { self.ev_do_door(666, D_BLAZEOPEN); return; }
                (4, 8) => { self.ev_do_floor(666, NIL, F_LOWERTOLOWEST); return; }
                _ => {}
            }
        }
        self.exit_level();
    }
    /// The shared tail of A_BrainScream's loop body and A_BrainExplode.
    fn brain_rocket(&mut self, x: i32, y: i32) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        self.random_tics(th, 7);
    }
    fn a_brain_scream(&mut self, m: usize) {
        let a = self.mobjs[m];
        let mut x = a.x - 196 * FRACUNIT;
        while x < a.x + 320 * FRACUNIT {
            self.brain_rocket(x, a.y - 320 * FRACUNIT);
            x += 8 * FRACUNIT;
        }
        self.start_sound(Origin::None, sfx_bosdth);
    }
    fn a_brain_spit(&mut self, m: usize) {
        self.brain_easy ^= 1;
        if self.gameskill <= 1 && self.brain_easy == 0 { return; }
        if self.braintargets.is_empty() { return; } // ch13 #24
        let t = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.spawn_missile(m, t, MT_SPAWNSHOT);
        let (ty, my) = (self.mobjs[t].y, self.mobjs[m].y);
        let tics = self.states[self.mobjs[n].state].tics;
        let mo = &mut self.mobjs[n];
        mo.target = t;
        if mo.momy == 0 || tics == 0 { fatal("A_BrainSpit: division by zero"); }
        mo.reactiontime = ((ty - my) / mo.momy) / tics;
        self.start_sound(Origin::None, sfx_bospit);
    }
    fn a_spawn_fly(&mut self, m: usize) {
        let mo = &mut self.mobjs[m];
        mo.reactiontime -= 1;
        if mo.reactiontime != 0 { return; }
        let Some(t) = self.mobjs.get(self.mobjs[m].target).copied() else { return };
        let fog = self.spawn_mobj(t.x, t.y, t.z, MT_SPAWNFIRE);
        self.snd_at(fog, sfx_telept);
        let typ = match self.p_random() {
            0..=49 => MT_TROOP, 50..=89 => MT_SERGEANT, 90..=119 => MT_SHADOWS, 120..=129 => MT_PAIN, 130..=159 => MT_HEAD,
            160..=161 => MT_VILE, 162..=171 => MT_UNDEAD, 172..=191 => MT_BABY, 192..=221 => MT_FATSO, 222..=245 => MT_KNIGHT,
            _ => MT_BRUISER,
        };
        let n = self.spawn_mobj(t.x, t.y, t.z, typ);
        if self.look_for_players(n, true) { let s = self.mobjinfo[typ].seestate; self.set_mobj_state(n, s); }
        let (x, y) = (self.mobjs[n].x, self.mobjs[n].y);
        self.teleport_move(n, x, y);
        self.remove_mobj(m);
    }
}
