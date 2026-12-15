//! Monster AI and action functions (spec 06, override 17.3-17.5).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const FATSPREAD: u32 = ANG90 / 8;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    pub fn mobj_action(&mut self, a: Act, mo: usize) {
        use Act::*;
        match a {
            A_BFGSpray => self.a_bfgspray(mo),
            A_BabyMetal => { self.start_sound(Origin::Mobj(mo), sfx_bspwlk); self.a_chase(mo) }
            A_Hoof => { self.start_sound(Origin::Mobj(mo), sfx_hoof); self.a_chase(mo) }
            A_Metal => { self.start_sound(Origin::Mobj(mo), sfx_metal); self.a_chase(mo) }
            A_BossDeath => self.a_bossdeath(mo),
            A_BrainAwake => {
                self.braintargets = self.mobj_list().into_iter().filter(|&m| self.mobjs[m].ty == MT_BOSSTARGET).collect();
                self.braintargeton = 0;
                self.start_sound(Origin::None, sfx_bossit);
            }
            A_BrainDie => self.exit_level(),
            A_BrainExplode => {
                let x = self.mobjs[mo].x + self.p_subrandom() * 2048;
                let y = self.mobjs[mo].y;
                self.brain_rocket(x, y);
            }
            A_BrainPain => self.start_sound(Origin::None, sfx_bospn),
            A_BrainScream => {
                let m = self.mobjs[mo];
                let mut x = m.x - 196 * FRACUNIT;
                while x < m.x + 320 * FRACUNIT {
                    self.brain_rocket(x, m.y - 320 * FRACUNIT);
                    x += 8 * FRACUNIT;
                }
                self.start_sound(Origin::None, sfx_bosdth);
            }
            A_BrainSpit => self.a_brainspit(mo),
            A_BruisAttack => {
                if self.mobjs[mo].target == NIL { return; }
                if self.check_melee_range(mo) {
                    self.start_sound(Origin::Mobj(mo), sfx_claw);
                    let d = (self.p_random() % 8 + 1) * 10;
                    let t = self.mobjs[mo].target;
                    self.damage_mobj(t, mo, mo, d);
                } else {
                    self.missile_at_target(mo, MT_BRUISERSHOT);
                }
            }
            A_BspiAttack => self.face_and_fire(mo, MT_ARACHPLAZ),
            A_CyberAttack => self.face_and_fire(mo, MT_ROCKET),
            A_CPosAttack => {
                if self.mobjs[mo].target == NIL { return; }
                self.start_sound(Origin::Mobj(mo), sfx_shotgn);
                self.a_facetarget(mo);
                self.monster_bullets(mo, 1);
            }
            A_SPosAttack => {
                if self.mobjs[mo].target == NIL { return; }
                self.start_sound(Origin::Mobj(mo), sfx_shotgn);
                self.a_facetarget(mo);
                self.monster_bullets(mo, 3);
            }
            A_PosAttack => {
                if self.mobjs[mo].target == NIL { return; }
                self.a_facetarget(mo);
                let angle = self.mobjs[mo].angle;
                let slope = self.aim_line_attack(mo, angle, MISSILERANGE);
                self.start_sound(Origin::Mobj(mo), sfx_pistol);
                let angle = angle.wrapping_add((self.p_subrandom() << 20) as u32);
                let d = ((self.p_random() % 5) + 1) * 3;
                self.line_attack(mo, angle, MISSILERANGE, slope, d);
            }
            A_CPosRefire => self.refire(mo, 40),
            A_SpidRefire => self.refire(mo, 10),
            A_Chase => self.a_chase(mo),
            A_Explode => { let t = self.mobjs[mo].target; self.radius_attack(mo, t, 128) }
            A_FaceTarget => self.a_facetarget(mo),
            A_Fall => self.mobjs[mo].flags &= !MF_SOLID,
            A_FatRaise => { self.a_facetarget(mo); self.start_sound(Origin::Mobj(mo), sfx_manatk) }
            A_FatAttack1 => {
                self.a_facetarget(mo);
                self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(FATSPREAD);
                self.missile_at_target(mo, MT_FATSHOT);
                self.fat_shot(mo, FATSPREAD);
            }
            A_FatAttack2 => {
                self.a_facetarget(mo);
                self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_sub(FATSPREAD);
                self.missile_at_target(mo, MT_FATSHOT);
                self.fat_shot(mo, (FATSPREAD * 2).wrapping_neg());
            }
            A_FatAttack3 => {
                self.a_facetarget(mo);
                self.fat_shot(mo, (FATSPREAD / 2).wrapping_neg());
                self.fat_shot(mo, FATSPREAD / 2);
            }
            A_Fire => self.a_fire(mo),
            A_FireCrackle => { self.start_sound(Origin::Mobj(mo), sfx_flame); self.a_fire(mo) }
            A_StartFire => { self.start_sound(Origin::Mobj(mo), sfx_flamst); self.a_fire(mo) }
            A_HeadAttack => self.melee_or_missile(mo, 0, 6, 10, MT_HEADSHOT),
            A_TroopAttack => self.melee_or_missile(mo, sfx_claw, 8, 3, MT_TROOPSHOT),
            A_KeenDie => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let ty = self.mobjs[mo].ty;
                if self.mobj_list().iter().any(|&m| m != mo && self.mobjs[m].ty == ty && self.mobjs[m].health > 0) { return; }
                self.ev_do_door(666, 3);
            }
            A_Look => self.a_look(mo),
            A_Pain => { let s = self.minfo(mo).painsound; if s != 0 { self.start_sound(Origin::Mobj(mo), s) } }
            A_PainAttack => {
                if self.mobjs[mo].target == NIL { return; }
                self.a_facetarget(mo);
                let a = self.mobjs[mo].angle;
                self.pain_shoot_skull(mo, a);
            }
            A_PainDie => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let a = self.mobjs[mo].angle;
                self.pain_shoot_skull(mo, a.wrapping_add(ANG90));
                let a = self.mobjs[mo].angle;
                self.pain_shoot_skull(mo, a.wrapping_add(ANG180));
                let a = self.mobjs[mo].angle;
                self.pain_shoot_skull(mo, a.wrapping_add(ANG270));
            }
            A_PlayerScream => {
                let s = if self.gamemode == COMMERCIAL && self.mobjs[mo].health < -50 { sfx_pdiehi } else { sfx_pldeth };
                self.start_sound(Origin::Mobj(mo), s);
            }
            A_SargAttack => {
                if self.mobjs[mo].target == NIL { return; }
                self.a_facetarget(mo);
                if self.gameversion >= EXE_DOOM_1_5 && !self.check_melee_range(mo) { return; }
                let d = ((self.p_random() % 10) + 1) * 4;
                if self.gameversion <= EXE_DOOM_1_2 {
                    let a = self.mobjs[mo].angle;
                    self.line_attack(mo, a, MELEERANGE, 0, d);
                } else {
                    let t = self.mobjs[mo].target;
                    self.damage_mobj(t, mo, mo, d);
                }
            }
            A_Scream => {
                let s = match self.minfo(mo).deathsound {
                    0 => return,
                    s if (sfx_podth1..=sfx_podth3).contains(&s) => sfx_podth1 + self.p_random() % 3,
                    s if (sfx_bgdth1..=sfx_bgdth2).contains(&s) => sfx_bgdth1 + self.p_random() % 2,
                    s => s,
                };
                let o = self.loud_origin(mo);
                self.start_sound(o, s);
            }
            A_SkelFist => {
                if self.mobjs[mo].target == NIL { return; }
                self.a_facetarget(mo);
                if self.check_melee_range(mo) {
                    let d = ((self.p_random() % 10) + 1) * 6;
                    self.start_sound(Origin::Mobj(mo), sfx_skepch);
                    let t = self.mobjs[mo].target;
                    self.damage_mobj(t, mo, mo, d);
                }
            }
            A_SkelMissile => {
                if self.mobjs[mo].target == NIL { return; }
                self.a_facetarget(mo);
                self.mobjs[mo].z += 16 * FRACUNIT;
                let t = self.mobjs[mo].target;
                let th = self.spawn_missile(mo, t, MT_TRACER);
                self.mobjs[mo].z -= 16 * FRACUNIT;
                let m = &mut self.mobjs[th];
                m.x += m.momx;
                m.y += m.momy;
                m.tracer = t;
            }
            A_SkelWhoosh => {
                if self.mobjs[mo].target == NIL { return; }
                self.a_facetarget(mo);
                self.start_sound(Origin::Mobj(mo), sfx_skeswg);
            }
            A_SkullAttack => self.a_skullattack(mo),
            A_SpawnFly => self.a_spawnfly(mo),
            A_SpawnSound => { self.start_sound(Origin::Mobj(mo), sfx_boscub); self.a_spawnfly(mo) }
            A_Tracer => self.a_tracer(mo),
            A_VileAttack => self.a_vileattack(mo),
            A_VileChase => self.a_vilechase(mo),
            A_VileStart => self.start_sound(Origin::Mobj(mo), sfx_vilatk),
            A_VileTarget => {
                if self.mobjs[mo].target == NIL { return; }
                self.a_facetarget(mo);
                let tid = self.mobjs[mo].target;
                let t = self.mobjs[tid];
                let fog = self.spawn_mobj(t.x, t.x, t.z, MT_FIRE); // y := target.x, original bug
                self.mobjs[mo].tracer = fog;
                self.mobjs[fog].target = mo;
                self.mobjs[fog].tracer = tid;
                self.a_fire(fog);
            }
            A_XScream => self.start_sound(Origin::Mobj(mo), sfx_slop),
            other => panic!("psprite action {:?} on a mobj", other),
        }
    }

    fn loud_origin(&self, mo: usize) -> Origin {
        let t = self.mobjs[mo].ty;
        if t == MT_SPIDER || t == MT_CYBORG { Origin::None } else { Origin::Mobj(mo) }
    }
    fn missile_at_target(&mut self, mo: usize, ty: i32) -> usize {
        let t = self.mobjs[mo].target;
        self.spawn_missile(mo, t, ty)
    }
    fn face_and_fire(&mut self, mo: usize, ty: i32) {
        if self.mobjs[mo].target == NIL { return; }
        self.a_facetarget(mo);
        self.missile_at_target(mo, ty);
    }
    fn melee_or_missile(&mut self, mo: usize, snd: i32, m: i32, k: i32, ty: i32) {
        if self.mobjs[mo].target == NIL { return; }
        self.a_facetarget(mo);
        if self.check_melee_range(mo) {
            if snd != 0 { self.start_sound(Origin::Mobj(mo), snd); }
            let d = (self.p_random() % m + 1) * k;
            let t = self.mobjs[mo].target;
            self.damage_mobj(t, mo, mo, d);
            return;
        }
        self.missile_at_target(mo, ty);
    }
    fn monster_bullets(&mut self, mo: usize, n: i32) {
        let bangle = self.mobjs[mo].angle;
        let slope = self.aim_line_attack(mo, bangle, MISSILERANGE);
        for _ in 0..n {
            let a = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
            let d = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(mo, a, MISSILERANGE, slope, d);
        }
    }
    fn refire(&mut self, mo: usize, chance: i32) {
        self.a_facetarget(mo);
        if self.p_random() < chance { return; }
        let t = self.mobjs[mo].target;
        if t == NIL || self.mobjs[t].health <= 0 || !self.check_sight(mo, t) {
            let s = self.minfo(mo).seestate;
            self.set_mobj_state(mo, s);
        }
    }
    fn fat_shot(&mut self, mo: usize, spread: u32) {
        let th = self.missile_at_target(mo, MT_FATSHOT);
        let sp = self.minfo(th).speed;
        let m = &mut self.mobjs[th];
        m.angle = m.angle.wrapping_add(spread);
        m.momx = fmul(sp, fcos(m.angle));
        m.momy = fmul(sp, fsin(m.angle));
    }
    fn brain_rocket(&mut self, x: i32, y: i32) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
    }

    // ---- sound propagation
    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget = target;
        self.validcount += 1;
        let s = self.sector_of(emitter);
        self.recursive_sound(s, 0);
    }
    fn recursive_sound(&mut self, sec: usize, blocks: i32) {
        let vc = self.validcount;
        let s = &mut self.sectors[sec];
        if s.validcount == vc && s.soundtraversed <= blocks + 1 { return; }
        s.validcount = vc;
        s.soundtraversed = blocks + 1;
        s.soundtarget = self.soundtarget;
        let (first, n) = (s.firstline, s.linecount);
        for i in first..first + n {
            let ln = self.linebuffer[i];
            let fl = self.lines[ln].flags;
            if fl & ML_TWOSIDED == 0 { continue; }
            self.line_opening(ln);
            if self.openrange <= 0 { continue; }
            let sn = self.lines[ln].sidenum;
            let other = if self.sides[sn[0]].sector == sec { self.sides[sn[1]].sector } else { self.sides[sn[0]].sector };
            if fl & ML_SOUNDBLOCK != 0 {
                if blocks == 0 { self.recursive_sound(other, 1); }
            } else {
                self.recursive_sound(other, blocks);
            }
        }
    }

    // ---- ranges and movement
    fn check_melee_range(&mut self, mo: usize) -> bool {
        let t = self.mobjs[mo].target;
        if t == NIL { return false; }
        let (a, b) = (&self.mobjs[mo], &self.mobjs[t]);
        let dist = aprox_distance(b.x - a.x, b.y - a.y);
        let range = if self.gameversion < EXE_DOOM_1_5 { MELEERANGE } else { MELEERANGE - 20 * FRACUNIT + self.minfo(t).radius };
        if dist >= range { return false; }
        self.check_sight(mo, t)
    }
    fn check_missile_range(&mut self, mo: usize) -> bool {
        let t = self.mobjs[mo].target;
        if !self.check_sight(mo, t) { return false; }
        if self.mobjs[mo].flags & MF_JUSTHIT != 0 {
            self.mobjs[mo].flags &= !MF_JUSTHIT;
            return true;
        }
        let a = &self.mobjs[mo];
        if a.reactiontime != 0 { return false; }
        let b = &self.mobjs[t];
        let mut dist = aprox_distance(a.x - b.x, a.y - b.y) - 64 * FRACUNIT;
        if self.minfo(mo).meleestate == S_NULL { dist -= 128 * FRACUNIT; }
        dist >>= 16;
        let ty = a.ty;
        if ty == MT_VILE && dist > 14 * 64 { return false; }
        if ty == MT_UNDEAD {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if ty == MT_CYBORG || ty == MT_SPIDER || ty == MT_SKULL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if ty == MT_CYBORG && dist > 160 { dist = 160; }
        self.p_random() >= dist
    }
    fn p_move(&mut self, mo: usize) -> bool {
        let m = &self.mobjs[mo];
        if m.movedir == DI_NODIR { return false; }
        if m.movedir as u32 >= 8 { panic!("Weird actor->movedir!"); }
        let sp = self.minfo(mo).speed;
        let tx = m.x + sp * XSPEED[m.movedir as usize];
        let ty = m.y + sp * YSPEED[m.movedir as usize];
        if !self.try_move(mo, tx, ty) {
            if self.mobjs[mo].flags & MF_FLOAT != 0 && self.floatok {
                let fz = self.tmfloorz;
                let m = &mut self.mobjs[mo];
                if m.z < fz { m.z += 4 * FRACUNIT; } else { m.z -= 4 * FRACUNIT; }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 { return false; }
            self.mobjs[mo].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let old = self.numspechit;
                self.numspechit = old - 1;
                if old == 0 { break; }
                let ld = self.spechit[self.numspechit as usize];
                if self.use_special_line(mo, ld, 0) { good = true; }
            }
            return good;
        }
        let m = &mut self.mobjs[mo];
        m.flags &= !MF_INFLOAT;
        if m.flags & MF_FLOAT == 0 { m.z = m.floorz; }
        true
    }
    fn try_walk(&mut self, mo: usize, dir: i32) -> bool {
        self.mobjs[mo].movedir = dir;
        if !self.p_move(mo) { return false; }
        self.mobjs[mo].movecount = self.p_random() & 15;
        true
    }
    fn new_chase_dir(&mut self, mo: usize) {
        let a = self.mobjs[mo];
        if a.target == NIL { panic!("P_NewChaseDir: called with no target"); }
        let olddir = a.movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let t = &self.mobjs[a.target];
        let dx = t.x - a.x;
        let dy = t.y - a.y;
        let mut d1 = if dx > 10 * FRACUNIT { 0 } else if dx < -10 * FRACUNIT { 4 } else { DI_NODIR };
        let mut d2 = if dy < -10 * FRACUNIT { 6 } else if dy > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let d = DIAGS[(((dy < 0) as usize) << 1) + (dx > 0) as usize];
            self.mobjs[mo].movedir = d;
            if d != turnaround && self.try_walk(mo, d) { return; }
        }
        if self.p_random() > 200 || abs32(dy) > abs32(dx) { std::mem::swap(&mut d1, &mut d2); }
        if d1 == turnaround { d1 = DI_NODIR; }
        if d2 == turnaround { d2 = DI_NODIR; }
        if d1 != DI_NODIR && self.try_walk(mo, d1) { return; }
        if d2 != DI_NODIR && self.try_walk(mo, d2) { return; }
        if olddir != DI_NODIR && self.try_walk(mo, olddir) { return; }
        if self.p_random() & 1 != 0 {
            for d in 0..8 { if d != turnaround && self.try_walk(mo, d) { return; } }
        } else {
            for d in (0..8).rev() { if d != turnaround && self.try_walk(mo, d) { return; } }
        }
        if turnaround != DI_NODIR && self.try_walk(mo, turnaround) { return; }
        self.mobjs[mo].movedir = DI_NODIR;
    }

    // ---- targets
    pub fn look_for_players(&mut self, mo: usize, allaround: bool) -> bool {
        // Override 17.3: thralls hunt monsters.
        if self.is_thrall(mo) {
            let mut best = NIL;
            let mut bestdist = 1024 * FRACUNIT;
            for th in self.mobj_list() {
                let t = &self.mobjs[th];
                if th == mo || t.health <= 0 { continue; }
                if t.flags & MF_SHOOTABLE == 0 || t.flags & MF_COUNTKILL == 0 || t.flags & MF_THRALL != 0 { continue; }
                let dist = aprox_distance(t.x - self.mobjs[mo].x, t.y - self.mobjs[mo].y);
                if dist >= bestdist { continue; }
                if !self.check_sight(mo, th) { continue; }
                best = th;
                bestdist = dist;
            }
            if best == NIL { return false; }
            self.mobjs[mo].target = best;
            return true;
        }
        let mut c = 0;
        let stop = (self.mobjs[mo].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[mo].lastlook;
            'next: {
                if !self.playeringame[ll as usize] { break 'next; }
                let full = c == 2;
                c += 1;
                if full || ll == stop { return false; }
                let pmo = self.players[ll as usize].mo;
                if self.players[ll as usize].health <= 0 { break 'next; }
                if !self.check_sight(mo, pmo) { break 'next; }
                if !allaround {
                    let (a, p) = (&self.mobjs[mo], &self.mobjs[pmo]);
                    let an = point_to_angle(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 && aprox_distance(p.x - a.x, p.y - a.y) > MELEERANGE { break 'next; }
                }
                self.mobjs[mo].target = pmo;
                return true;
            }
            self.mobjs[mo].lastlook = (ll + 1) & 3;
        }
    }
    fn a_look(&mut self, mo: usize) {
        self.mobjs[mo].threshold = 0;
        let targ = if self.is_thrall(mo) { NIL } else { self.sectors[self.sector_of(mo)].soundtarget };
        let mut see = false;
        if targ != NIL && self.mobjs[targ].flags & MF_SHOOTABLE != 0 {
            self.mobjs[mo].target = targ;
            see = if self.mobjs[mo].flags & MF_AMBUSH != 0 { self.check_sight(mo, targ) } else { true };
        }
        if !see && !self.look_for_players(mo, false) { return; }
        let ss = self.minfo(mo).seesound;
        if ss != 0 {
            let s = match ss {
                s if (sfx_posit1..=sfx_posit3).contains(&s) => sfx_posit1 + self.p_random() % 3,
                s if (sfx_bgsit1..=sfx_bgsit2).contains(&s) => sfx_bgsit1 + self.p_random() % 2,
                s => s,
            };
            let o = self.loud_origin(mo);
            self.start_sound(o, s);
        }
        let s = self.minfo(mo).seestate;
        self.set_mobj_state(mo, s);
    }

    fn a_chase(&mut self, mo: usize) {
        let info = *self.minfo(mo);
        let tid = self.mobjs[mo].target;
        let tdead = tid == NIL || self.mobjs[tid].health <= 0;
        let m = &mut self.mobjs[mo];
        if m.reactiontime != 0 { m.reactiontime -= 1; }
        if m.threshold != 0 {
            if self.gameversion > EXE_DOOM_1_2 && tdead { m.threshold = 0; } else { m.threshold -= 1; }
        }
        if m.movedir < 8 {
            m.angle &= 0xE000_0000;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 { m.angle = m.angle.wrapping_sub(ANG45); } else if delta < 0 { m.angle = m.angle.wrapping_add(ANG45); }
        }
        if tid == NIL || self.mobjs[tid].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(mo, true) { return; }
            self.set_mobj_state(mo, info.spawnstate);
            return;
        }
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm { self.new_chase_dir(mo); }
            return;
        }
        if info.meleestate != S_NULL && self.check_melee_range(mo) {
            if info.attacksound != 0 { self.start_sound(Origin::Mobj(mo), info.attacksound); }
            self.set_mobj_state(mo, info.meleestate);
            return;
        }
        if info.missilestate != S_NULL {
            let hold = self.gameskill < 4 && !self.fastparm && self.mobjs[mo].movecount != 0;
            if !hold && self.check_missile_range(mo) {
                self.set_mobj_state(mo, info.missilestate);
                self.mobjs[mo].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[mo].threshold == 0 {
            let t = self.mobjs[mo].target;
            if !self.check_sight(mo, t) && self.look_for_players(mo, true) { return; }
        }
        self.mobjs[mo].movecount -= 1;
        if self.mobjs[mo].movecount < 0 || !self.p_move(mo) { self.new_chase_dir(mo); }
        if info.activesound != 0 && self.p_random() < 3 { self.start_sound(Origin::Mobj(mo), info.activesound); }
    }
    pub fn a_facetarget(&mut self, mo: usize) {
        let t = self.mobjs[mo].target;
        if t == NIL { return; }
        let t = self.mobjs[t];
        let m = &mut self.mobjs[mo];
        m.flags &= !MF_AMBUSH;
        m.angle = point_to_angle(m.x, m.y, t.x, t.y);
        if t.flags & MF_SHADOW != 0 {
            let r = self.p_subrandom() << 21;
            let m = &mut self.mobjs[mo];
            m.angle = m.angle.wrapping_add(r as u32);
        }
    }

    // ---- special attacks
    fn a_tracer(&mut self, mo: usize) {
        if self.gametic & 3 != 0 { return; }
        let a = self.mobjs[mo];
        self.spawn_puff(a.x, a.y, a.z);
        let th = self.spawn_mobj(a.x - a.momx, a.y - a.momy, a.z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        self.shorten_tics(th);
        if a.tracer == NIL || self.mobjs[a.tracer].health <= 0 { return; }
        let d = self.mobjs[a.tracer];
        let sp = self.minfo(mo).speed;
        let m = &mut self.mobjs[mo];
        let exact = point_to_angle(m.x, m.y, d.x, d.y);
        const TRACEANGLE: u32 = 0x0C00_0000;
        if exact != m.angle {
            if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                m.angle = m.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(m.angle) < 0x8000_0000 { m.angle = exact; }
            } else {
                m.angle = m.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(m.angle) > 0x8000_0000 { m.angle = exact; }
            }
        }
        m.momx = fmul(sp, fcos(m.angle));
        m.momy = fmul(sp, fsin(m.angle));
        let dist = (aprox_distance(d.x - m.x, d.y - m.y) / sp).max(1);
        let slope = (d.z + 40 * FRACUNIT - m.z) / dist;
        if slope < m.momz { m.momz -= FRACUNIT / 8; } else { m.momz += FRACUNIT / 8; }
    }

    fn pit_vile_check(&mut self, th: usize) -> bool {
        let t = self.mobjs[th];
        if t.flags & MF_CORPSE == 0 || t.tics != -1 || self.minfo(th).raisestate == S_NULL { return true; }
        let maxdist = self.minfo(th).radius + self.info[MT_VILE as usize].radius;
        if abs32(t.x - self.viletryx) > maxdist || abs32(t.y - self.viletryy) > maxdist { return true; }
        self.corpsehit = th;
        let m = &mut self.mobjs[th];
        m.momx = 0;
        m.momy = 0;
        m.height <<= 2;
        let check = self.check_position(th, t.x, t.y);
        self.mobjs[th].height >>= 2;
        !check
    }
    fn a_vilechase(&mut self, mo: usize) {
        let m = self.mobjs[mo];
        if m.movedir != DI_NODIR {
            let sp = self.minfo(mo).speed;
            self.viletryx = m.x + sp * XSPEED[m.movedir as usize];
            self.viletryy = m.y + sp * YSPEED[m.movedir as usize];
            let r = MAXRADIUS * 2;
            let (xl, xh) = ((self.viletryx - self.bmaporgx - r) >> 23, (self.viletryx - self.bmaporgx + r) >> 23);
            let (yl, yh) = ((self.viletryy - self.bmaporgy - r) >> 23, (self.viletryy - self.bmaporgy + r) >> 23);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things(bx, by, Game::pit_vile_check) {
                        let c = self.corpsehit;
                        let temp = self.mobjs[mo].target;
                        self.mobjs[mo].target = c;
                        self.a_facetarget(mo);
                        self.mobjs[mo].target = temp;
                        self.set_mobj_state(mo, S_VILE_HEAL1);
                        self.start_sound(Origin::Mobj(c), sfx_slop);
                        let info = *self.minfo(c);
                        self.set_mobj_state(c, info.raisestate);
                        let m = &mut self.mobjs[c];
                        m.height <<= 2;
                        m.flags = info.flags;
                        m.health = info.spawnhealth;
                        m.target = NIL;
                        return;
                    }
                }
            }
        }
        self.a_chase(mo);
    }
    fn a_fire(&mut self, mo: usize) {
        let dest = self.mobjs[mo].tracer;
        if dest == NIL { return; }
        let vile = self.mobjs[mo].target;
        if !self.check_sight(vile, dest) { return; }
        let d = self.mobjs[dest];
        self.unset_thing_position(mo);
        let m = &mut self.mobjs[mo];
        m.x = d.x + fmul(24 * FRACUNIT, fcos(d.angle));
        m.y = d.y + fmul(24 * FRACUNIT, fsin(d.angle));
        m.z = d.z;
        self.set_thing_position(mo);
    }
    fn a_vileattack(&mut self, mo: usize) {
        let t = self.mobjs[mo].target;
        if t == NIL { return; }
        self.a_facetarget(mo);
        if !self.check_sight(mo, t) { return; }
        self.start_sound(Origin::Mobj(mo), sfx_barexp);
        self.damage_mobj(t, mo, mo, 20);
        // The target pointer is re-read: damage may have changed nothing on the vile itself.
        let t = self.mobjs[mo].target;
        self.mobjs[t].momz = 1000 * FRACUNIT / self.minfo(t).mass;
        let an = self.mobjs[mo].angle;
        let fire = self.mobjs[mo].tracer;
        if fire == NIL { return; }
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx - fmul(24 * FRACUNIT, fcos(an));
        self.mobjs[fire].y = ty - fmul(24 * FRACUNIT, fsin(an));
        self.radius_attack(fire, mo, 70);
    }
    fn a_skullattack(&mut self, mo: usize) {
        let t = self.mobjs[mo].target;
        if t == NIL { return; }
        self.mobjs[mo].flags |= MF_SKULLFLY;
        let s = self.minfo(mo).attacksound;
        self.start_sound(Origin::Mobj(mo), s);
        self.a_facetarget(mo);
        let d = self.mobjs[t];
        let m = &mut self.mobjs[mo];
        m.momx = fmul(SKULLSPEED, fcos(m.angle));
        m.momy = fmul(SKULLSPEED, fsin(m.angle));
        let dist = (aprox_distance(d.x - m.x, d.y - m.y) / SKULLSPEED).max(1);
        m.momz = (d.z + (d.height >> 1) - m.z) / dist;
    }
    fn pain_shoot_skull(&mut self, mo: usize, angle: u32) {
        let count = self.mobj_list().iter().filter(|&&m| self.mobjs[m].ty == MT_SKULL).count();
        if count > 20 { return; }
        let prestep = 4 * FRACUNIT + 3 * (self.minfo(mo).radius + self.info[MT_SKULL as usize].radius) / 2;
        let a = self.mobjs[mo];
        let n = self.spawn_mobj(a.x + fmul(prestep, fcos(angle)), a.y + fmul(prestep, fsin(angle)), a.z + 8 * FRACUNIT, MT_SKULL);
        let (x, y) = (self.mobjs[n].x, self.mobjs[n].y);
        if !self.try_move(n, x, y) {
            self.damage_mobj(n, mo, mo, 10000);
            return;
        }
        if self.is_thrall(mo) { self.mobjs[n].flags |= MF_THRALL; } // override 17.5
        self.mobjs[n].target = self.mobjs[mo].target;
        self.a_skullattack(n);
    }

    // ---- bosses
    fn a_bossdeath(&mut self, mo: usize) {
        if self.is_thrall(mo) { return; } // override 17.5
        let ty = self.mobjs[mo].ty;
        let (ep, map) = (self.gameepisode, self.gamemap);
        if self.gamemode == COMMERCIAL {
            if map != 7 || (ty != MT_FATSO && ty != MT_BABY) { return; }
        } else if self.gameversion < EXE_ULTIMATE {
            if map != 8 || (ty == MT_BRUISER && ep != 1) { return; }
        } else {
            let ok = match ep {
                1 => map == 8 && ty == MT_BRUISER,
                2 => map == 8 && ty == MT_CYBORG,
                3 => map == 8 && ty == MT_SPIDER,
                4 => (map == 6 && ty == MT_CYBORG) || (map == 8 && ty == MT_SPIDER),
                _ => map == 8,
            };
            if !ok { return; }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) { return; }
        if self.mobj_list().iter().any(|&m| m != mo && self.mobjs[m].ty == ty && self.mobjs[m].health > 0 && !self.is_thrall(m)) { return; }
        if self.gamemode == COMMERCIAL {
            if map == 7 {
                if ty == MT_FATSO { self.ev_do_floor_tag(666, 1); return; }
                if ty == MT_BABY { self.ev_do_floor_tag(667, 5); return; }
            }
        } else {
            match ep {
                1 => { self.ev_do_floor_tag(666, 1); return; }
                4 if map == 6 => { self.ev_do_door(666, 6); return; }
                4 if map == 8 => { self.ev_do_floor_tag(666, 1); return; }
                _ => {}
            }
        }
        self.exit_level();
    }
    fn a_brainspit(&mut self, mo: usize) {
        self.brainspit_easy ^= 1;
        if self.gameskill <= 1 && self.brainspit_easy == 0 { return; }
        if self.braintargets.is_empty() { return; }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.spawn_missile(mo, targ, MT_SPAWNSHOT);
        let dy = self.mobjs[targ].y - self.mobjs[mo].y;
        let st = self.states[self.mobjs[n].state as usize].tics;
        let m = &mut self.mobjs[n];
        m.target = targ;
        m.reactiontime = (dy / m.momy) / st;
        self.start_sound(Origin::None, sfx_bospit);
    }
    fn a_spawnfly(&mut self, mo: usize) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 { return; }
        let t = self.mobjs[self.mobjs[mo].target];
        let fog = self.spawn_mobj(t.x, t.y, t.z, MT_SPAWNFIRE);
        self.start_sound(Origin::Mobj(fog), sfx_telept);
        let r = self.p_random();
        let ty = match r {
            _ if r < 50 => MT_TROOP,
            _ if r < 90 => MT_SERGEANT,
            _ if r < 120 => MT_SHADOWS,
            _ if r < 130 => MT_PAIN,
            _ if r < 160 => MT_HEAD,
            _ if r < 162 => MT_VILE,
            _ if r < 172 => MT_UNDEAD,
            _ if r < 192 => MT_BABY,
            _ if r < 222 => MT_FATSO,
            _ if r < 246 => MT_KNIGHT,
            _ => MT_BRUISER,
        };
        let n = self.spawn_mobj(t.x, t.y, t.z, ty);
        if self.look_for_players(n, true) {
            let s = self.minfo(n).seestate;
            self.set_mobj_state(n, s);
        }
        let (x, y) = (self.mobjs[n].x, self.mobjs[n].y);
        self.teleport_move(n, x, y);
        self.remove_mobj(mo);
    }
}
