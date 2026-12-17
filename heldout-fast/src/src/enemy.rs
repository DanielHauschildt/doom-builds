// Monster behaviour (spec chapter 06)
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::spec::{FloorType, DoorType};
use crate::tables::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const MELEERANGE: Fixed = 64 * FRACUNIT;
const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
const FATSPREAD: u32 = ANG90 / 8;
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const TRACEANGLE: u32 = 0x0c00_0000;

impl Game {
    pub fn mobj_action(&mut self, a: Action, t: u32) {
        use Action::*;
        match a {
            LookForATarget => self.a_look(t),
            Chase => self.a_chase(t),
            ChaseWithHoofStep => { self.start_sound_mobj(t, sfx::HOOF); self.a_chase(t) }
            ChaseWithMetalStep => { self.start_sound_mobj(t, sfx::METAL); self.a_chase(t) }
            ChaseWithArachnotronStep => { self.start_sound_mobj(t, sfx::BSPWLK); self.a_chase(t) }
            FaceTarget => self.a_face_target(t),
            ZombiemanShot => self.a_pos_attack(t),
            ShotgunGuyShot => self.a_spos_attack(t),
            ChaingunnerShot => self.a_cpos_attack(t),
            ChaingunnerKeepsFiring => self.a_refire(t, 40),
            MastermindKeepsFiring => self.a_refire(t, 10),
            ImpAttack => self.a_troop_attack(t),
            DemonBite => self.a_sarg_attack(t),
            CacodemonAttack => self.a_head_attack(t),
            BaronAttack => self.a_bruis_attack(t),
            CyberdemonRocket => self.a_simple_missile(t, mt::MT_ROCKET),
            ArachnotronShot => self.a_simple_missile(t, mt::MT_ARACHNOTRON_SHOT),
            RevenantSwing => {
                if self.mobjs[t as usize].target == NIL { return; }
                self.a_face_target(t);
                self.start_sound_mobj(t, sfx::SKESWG);
            }
            RevenantPunch => self.a_skel_fist(t),
            RevenantLaunch => self.a_skel_missile(t),
            Homing => self.a_tracer(t),
            MancubusReady => { self.a_face_target(t); self.start_sound_mobj(t, sfx::MANATK); }
            MancubusVolley1 => self.a_fat_attack(t, 1),
            MancubusVolley2 => self.a_fat_attack(t, 2),
            MancubusVolley3 => self.a_fat_attack(t, 3),
            ArchVileChase => self.a_vile_chase(t),
            ArchVileStart => self.start_sound_mobj(t, sfx::VILATK),
            ArchVileMark => self.a_vile_target(t),
            ArchVileBlast => self.a_vile_attack(t),
            FireFollows => self.a_fire(t),
            FireFollowsWithCrackle => { self.start_sound_mobj(t, sfx::FLAME); self.a_fire(t) }
            FireStarts => { self.start_sound_mobj(t, sfx::FLAMST); self.a_fire(t) }
            LostSoulCharge => self.a_skull_attack(t),
            PainElementalAttack => {
                if self.mobjs[t as usize].target == NIL { return; }
                self.a_face_target(t);
                let an = self.mobjs[t as usize].angle;
                self.pain_shoot_skull(t, an);
            }
            PainElementalDeath => {
                self.mobjs[t as usize].flags &= !MF_SOLID;
                let an = self.mobjs[t as usize].angle;
                self.pain_shoot_skull(t, an.wrapping_add(ANG90));
                self.pain_shoot_skull(t, an.wrapping_add(ANG180));
                self.pain_shoot_skull(t, an.wrapping_add(ANG270));
            }
            PainSound => {
                let ps = self.mobjinfo[self.mobjs[t as usize].typ].painsound;
                if ps != 0 { self.start_sound_mobj(t, ps); }
            }
            BecomePassable => self.mobjs[t as usize].flags &= !MF_SOLID,
            DeathCry => self.a_scream(t),
            GibSound => self.start_sound_mobj(t, sfx::SLOP),
            PlayerDeathCry => {
                let snd = if self.commercial && self.mobjs[t as usize].health < -50 { sfx::PDIEHI } else { sfx::PLDETH };
                self.start_sound_mobj(t, snd);
            }
            Explode => { let tg = self.mobjs[t as usize].target; self.radius_attack(t, tg, 128); }
            LastBoss => self.a_boss_death(t),
            LastKeen => self.a_keen_die(t),
            BFGRays => self.a_bfg_spray(t),
            IconWakes => self.a_brain_awake(),
            IconPain => self.start_sound_global(sfx::BOSPN),
            IconDeathExplosions => self.a_brain_scream(t),
            IconEndsLevel => self.exit_level(),
            IconExplosionAgain => self.a_brain_explode(t),
            SpitCube => self.a_brain_spit(t),
            CubeFlies => self.a_spawn_fly(t),
            CubeFliesWithSound => { self.start_sound_mobj(t, sfx::BOSCUB); self.a_spawn_fly(t) }
            None => {}
            _ => {} // weapon actions do nothing on objects
        }
    }

    // ---------- noise ----------
    pub fn noise_alert(&mut self, target: u32, emitter: u32) {
        self.soundtarget = target;
        self.validcount += 1;
        let sec = self.mobj_sector(emitter);
        self.recursive_sound(sec, 0);
    }

    fn recursive_sound(&mut self, sec: u32, soundblocks: i32) {
        {
            let s = &mut self.sectors[sec as usize];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 { return; }
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = self.soundtarget;
        }
        let (start, count) = (self.sectors[sec as usize].lines, self.sectors[sec as usize].linecount);
        for i in 0..count {
            let li = self.linebuffer[start + i] as usize;
            let l = &self.lines[li];
            if l.flags & ML_TWOSIDED == 0 { continue; }
            if l.sidenum[1] == -1 { continue; }
            let f = &self.sectors[l.frontsector as usize];
            let b = &self.sectors[l.backsector as usize];
            let top = f.ceilingheight.min(b.ceilingheight);
            let bot = f.floorheight.max(b.floorheight);
            if top.wrapping_sub(bot) <= 0 { continue; }
            let s0 = self.sides[l.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.sides[l.sidenum[1] as usize].sector } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 { self.recursive_sound(other, 1); }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    // ---------- checks ----------
    fn check_melee_range(&mut self, actor: u32) -> bool {
        let tg = self.mobjs[actor as usize].target;
        if tg == NIL { return false; }
        let (a, p) = (&self.mobjs[actor as usize], &self.mobjs[tg as usize]);
        let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.typ].radius { return false; }
        self.check_sight(actor, tg)
    }

    fn check_missile_range(&mut self, actor: u32) -> bool {
        let tg = self.mobjs[actor as usize].target;
        if !self.check_sight(actor, tg) { return false; }
        let ai = actor as usize;
        if self.mobjs[ai].flags & MF_JUSTHIT != 0 {
            self.mobjs[ai].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mobjs[ai].reactiontime != 0 { return false; }
        let (a, t) = (&self.mobjs[ai], &self.mobjs[tg as usize]);
        let mut dist = approx_distance(a.x.wrapping_sub(t.x), a.y.wrapping_sub(t.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.typ].meleestate == 0 { dist = dist.wrapping_sub(128 * FRACUNIT); }
        dist >>= FRACBITS;
        let typ = a.typ;
        if typ == mt::MT_ARCH_VILE && dist > 14 * 64 { return false; }
        if typ == mt::MT_REVENANT {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if typ == mt::MT_CYBERDEMON || typ == mt::MT_SPIDER_MASTERMIND || typ == mt::MT_LOST_SOUL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if typ == mt::MT_CYBERDEMON && dist > 160 { dist = 160; }
        if self.p_random() < dist { return false; }
        true
    }

    fn p_move(&mut self, actor: u32) -> bool {
        let ai = actor as usize;
        let md = self.mobjs[ai].movedir;
        if md == DI_NODIR { return false; }
        if !(0..8).contains(&md) { crate::fatal("Weird actor->movedir!"); }
        let speed = self.mobjinfo[self.mobjs[ai].typ].speed;
        let tryx = self.mobjs[ai].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = self.mobjs[ai].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[ai].flags & MF_FLOAT != 0 && self.floatok {
                if self.mobjs[ai].z < self.tmfloorz { self.mobjs[ai].z += 4 * FRACUNIT; } else { self.mobjs[ai].z -= 4 * FRACUNIT; }
                self.mobjs[ai].flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 { return false; }
            self.mobjs[ai].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 { self.numspechit = -1; break; }
                let ld = self.spechit[(n - 1) as usize];
                if self.use_special_line(actor, ld, 0) { good = true; }
            }
            return good;
        }
        self.mobjs[ai].flags &= !MF_INFLOAT;
        if self.mobjs[ai].flags & MF_FLOAT == 0 { self.mobjs[ai].z = self.mobjs[ai].floorz; }
        true
    }

    fn try_walk(&mut self, actor: u32) -> bool {
        if !self.p_move(actor) { return false; }
        let r = self.p_random() & 15;
        self.mobjs[actor as usize].movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: u32) {
        let ai = actor as usize;
        let tg = self.mobjs[ai].target;
        if tg == NIL { crate::fatal("P_NewChaseDir: called with no target"); }
        let olddir = self.mobjs[ai].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.mobjs[tg as usize].x.wrapping_sub(self.mobjs[ai].x);
        let deltay = self.mobjs[tg as usize].y.wrapping_sub(self.mobjs[ai].y);
        let mut d1 = if deltax > 10 * FRACUNIT { 0 } else if deltax < -10 * FRACUNIT { 4 } else { DI_NODIR };
        let mut d2 = if deltay < -10 * FRACUNIT { 6 } else if deltay > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.mobjs[ai].movedir = DIAGS[idx];
            if self.mobjs[ai].movedir != turnaround && self.try_walk(actor) { return; }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turnaround { d1 = DI_NODIR; }
        if d2 == turnaround { d2 = DI_NODIR; }
        if d1 != DI_NODIR {
            self.mobjs[ai].movedir = d1;
            if self.try_walk(actor) { return; }
        }
        if d2 != DI_NODIR {
            self.mobjs[ai].movedir = d2;
            if self.try_walk(actor) { return; }
        }
        if olddir != DI_NODIR {
            self.mobjs[ai].movedir = olddir;
            if self.try_walk(actor) { return; }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..8 {
                if tdir != turnaround {
                    self.mobjs[ai].movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        } else {
            for tdir in (0..8).rev() {
                if tdir != turnaround {
                    self.mobjs[ai].movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[ai].movedir = turnaround;
            if self.try_walk(actor) { return; }
        }
        self.mobjs[ai].movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, actor: u32, allaround: bool) -> bool {
        let ai = actor as usize;
        let mut c = 0;
        let stop = (self.mobjs[ai].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[ai].lastlook;
            let mut skip = false;
            if !self.playeringame[ll as usize] {
                skip = true;
            } else {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop { return false; }
                let p = &self.players[ll as usize];
                if p.health <= 0 { skip = true; }
                else {
                    let pmo = p.mo;
                    if !self.check_sight(actor, pmo) { skip = true; }
                    else {
                        if !allaround {
                            let (a, m) = (&self.mobjs[ai], &self.mobjs[pmo as usize]);
                            let an = point_to_angle2(a.x, a.y, m.x, m.y).wrapping_sub(a.angle);
                            if an > ANG90 && an < ANG270 {
                                let dist = approx_distance(m.x.wrapping_sub(a.x), m.y.wrapping_sub(a.y));
                                if dist > MELEERANGE { skip = true; }
                            }
                        }
                        if !skip {
                            self.mobjs[ai].target = pmo;
                            return true;
                        }
                    }
                }
            }
            let _ = skip;
            self.mobjs[ai].lastlook = (ll + 1) & 3;
        }
    }

    // ---------- actions ----------
    fn a_look(&mut self, actor: u32) {
        let ai = actor as usize;
        self.mobjs[ai].threshold = 0;
        let sec = self.mobj_sector(actor);
        let targ = self.sectors[sec as usize].soundtarget;
        let mut seeyou = false;
        if targ != NIL && self.mobjs[targ as usize].flags & MF_SHOOTABLE != 0 {
            self.mobjs[ai].target = targ;
            if self.mobjs[ai].flags & MF_AMBUSH != 0 {
                if self.check_sight(actor, targ) { seeyou = true; }
            } else {
                seeyou = true;
            }
        }
        if !seeyou && !self.look_for_players(actor, false) { return; }
        let typ = self.mobjs[ai].typ;
        let ss = self.mobjinfo[typ].seesound;
        if ss != 0 {
            let sound = match ss {
                sfx::POSIT1 | 37 | 38 => sfx::POSIT1 + self.p_random() % 3,
                sfx::BGSIT1 | 40 => sfx::BGSIT1 + self.p_random() % 2,
                _ => ss,
            };
            if typ == mt::MT_SPIDER_MASTERMIND || typ == mt::MT_CYBERDEMON { self.start_sound_global(sound); }
            else { self.start_sound_mobj(actor, sound); }
        }
        let st = self.mobjinfo[typ].seestate;
        self.set_mobj_state(actor, st);
    }

    fn a_chase(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.mobjs[ai].reactiontime != 0 { self.mobjs[ai].reactiontime -= 1; }
        if self.mobjs[ai].threshold != 0 {
            let tg = self.mobjs[ai].target;
            if tg == NIL || self.mobjs[tg as usize].health <= 0 { self.mobjs[ai].threshold = 0; }
            else { self.mobjs[ai].threshold -= 1; }
        }
        if self.mobjs[ai].movedir < 8 {
            let m = &mut self.mobjs[ai];
            m.angle &= 7 << 29;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 { m.angle = m.angle.wrapping_sub(ANG90 / 2); }
            else if delta < 0 { m.angle = m.angle.wrapping_add(ANG90 / 2); }
        }
        let tg = self.mobjs[ai].target;
        let typ = self.mobjs[ai].typ;
        if tg == NIL || self.mobjs[tg as usize].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) { return; }
            self.set_mobj_state(actor, self.mobjinfo[typ].spawnstate);
            return;
        }
        if self.mobjs[ai].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[ai].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm { self.new_chase_dir(actor); }
            return;
        }
        let info = self.mobjinfo[typ];
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 { self.start_sound_mobj(actor, info.attacksound); }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.fastparm && self.mobjs[ai].movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[ai].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[ai].threshold == 0 {
            let tg = self.mobjs[ai].target;
            if !self.check_sight(actor, tg) && self.look_for_players(actor, true) { return; }
        }
        self.mobjs[ai].movecount -= 1;
        if self.mobjs[ai].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound_mobj(actor, info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: u32) {
        let ai = actor as usize;
        let tg = self.mobjs[ai].target;
        if tg == NIL { return; }
        self.mobjs[ai].flags &= !MF_AMBUSH;
        let (tx, ty, tflags) = { let t = &self.mobjs[tg as usize]; (t.x, t.y, t.flags) };
        let a = &mut self.mobjs[ai];
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tflags & MF_SHADOW != 0 {
            let r1 = self.p_random();
            let r2 = self.p_random();
            let a = &mut self.mobjs[ai];
            a.angle = a.angle.wrapping_add(((r1 - r2) << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound_mobj(actor, sfx::PISTOL);
        let r1 = self.p_random(); let r2 = self.p_random();
        angle = angle.wrapping_add(((r1 - r2) << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.start_sound_mobj(actor, sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 {
            let r1 = self.p_random(); let r2 = self.p_random();
            let angle = bangle.wrapping_add(((r1 - r2) << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.start_sound_mobj(actor, sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        let r1 = self.p_random(); let r2 = self.p_random();
        let angle = bangle.wrapping_add(((r1 - r2) << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire(&mut self, actor: u32, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance { return; }
        let tg = self.mobjs[actor as usize].target;
        if tg == NIL || self.mobjs[tg as usize].health <= 0 || !self.check_sight(actor, tg) {
            let ss = self.mobjinfo[self.mobjs[actor as usize].typ].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn a_simple_missile(&mut self, actor: u32, typ: usize) {
        let tg = self.mobjs[actor as usize].target;
        if tg == NIL { return; }
        self.a_face_target(actor);
        let tg = self.mobjs[actor as usize].target;
        self.spawn_missile(actor, tg, typ);
    }

    fn a_troop_attack(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound_mobj(actor, sfx::CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            let tg = self.mobjs[actor as usize].target;
            self.damage_mobj(tg, actor, actor, damage);
            return;
        }
        let tg = self.mobjs[actor as usize].target;
        self.spawn_missile(actor, tg, mt::MT_IMP_SHOT);
    }

    fn a_sarg_attack(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 4;
            let tg = self.mobjs[actor as usize].target;
            self.damage_mobj(tg, actor, actor, damage);
        }
    }

    fn a_head_attack(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            let tg = self.mobjs[actor as usize].target;
            self.damage_mobj(tg, actor, actor, damage);
            return;
        }
        let tg = self.mobjs[actor as usize].target;
        self.spawn_missile(actor, tg, mt::MT_CACODEMON_SHOT);
    }

    fn a_bruis_attack(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        if self.check_melee_range(actor) {
            self.start_sound_mobj(actor, sfx::CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            let tg = self.mobjs[actor as usize].target;
            self.damage_mobj(tg, actor, actor, damage);
            return;
        }
        let tg = self.mobjs[actor as usize].target;
        self.spawn_missile(actor, tg, mt::MT_BARON_SHOT);
    }

    fn a_skel_fist(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.start_sound_mobj(actor, sfx::SKEPCH);
            let tg = self.mobjs[actor as usize].target;
            self.damage_mobj(tg, actor, actor, damage);
        }
    }

    fn a_skel_missile(&mut self, actor: u32) {
        if self.mobjs[actor as usize].target == NIL { return; }
        self.a_face_target(actor);
        self.mobjs[actor as usize].z += 16 * FRACUNIT;
        let tg = self.mobjs[actor as usize].target;
        let mo = self.spawn_missile(actor, tg, mt::MT_REVENANT_MISSILE);
        self.mobjs[actor as usize].z -= 16 * FRACUNIT;
        let m = &mut self.mobjs[mo as usize];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = tg;
    }

    fn a_tracer(&mut self, actor: u32) {
        if self.gametic & 3 != 0 { return; }
        let (x, y, z, momx, momy) = { let a = &self.mobjs[actor as usize]; (a.x, a.y, a.z, a.momx, a.momy) };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, mt::MT_SMOKE);
        self.mobjs[th as usize].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let t = &mut self.mobjs[th as usize];
        t.tics -= r;
        if t.tics < 1 { t.tics = 1; }
        let dest = self.mobjs[actor as usize].tracer;
        if dest == NIL || self.mobjs[dest as usize].health <= 0 { return; }
        let (dx, dy, dz) = { let d = &self.mobjs[dest as usize]; (d.x, d.y, d.z) };
        let speed = self.mobjinfo[self.mobjs[actor as usize].typ].speed;
        let a = &mut self.mobjs[actor as usize];
        let exact = point_to_angle2(a.x, a.y, dx, dy);
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = a.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(a.angle) < 0x8000_0000 { a.angle = exact; }
            } else {
                a.angle = a.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(a.angle) > 0x8000_0000 { a.angle = exact; }
            }
        }
        let fa = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fmul(speed, finecosine(fa));
        a.momy = fmul(speed, finesine(fa));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= speed;
        if dist < 1 { dist = 1; }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz { a.momz -= FRACUNIT / 8; } else { a.momz += FRACUNIT / 8; }
    }

    fn turn_missile(&mut self, mo: u32, delta: i64) {
        let speed = self.mobjinfo[self.mobjs[mo as usize].typ].speed;
        let m = &mut self.mobjs[mo as usize];
        m.angle = (m.angle as i64 + delta) as u32;
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        m.momx = fmul(speed, finecosine(an));
        m.momy = fmul(speed, finesine(an));
    }

    fn a_fat_attack(&mut self, actor: u32, which: i32) {
        self.a_face_target(actor);
        let tg = self.mobjs[actor as usize].target;
        match which {
            1 => {
                let a = &mut self.mobjs[actor as usize];
                a.angle = a.angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, tg, mt::MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, tg, mt::MT_MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD as i64);
            }
            2 => {
                let a = &mut self.mobjs[actor as usize];
                a.angle = a.angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, tg, mt::MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, tg, mt::MT_MANCUBUS_SHOT);
                self.turn_missile(mo, -(FATSPREAD as i64) * 2);
            }
            _ => {
                let mo = self.spawn_missile(actor, tg, mt::MT_MANCUBUS_SHOT);
                self.turn_missile(mo, -(FATSPREAD as i64) / 2);
                let mo = self.spawn_missile(actor, tg, mt::MT_MANCUBUS_SHOT);
                self.turn_missile(mo, (FATSPREAD as i64) / 2);
            }
        }
    }

    fn a_vile_chase(&mut self, actor: u32) {
        let ai = actor as usize;
        let md = self.mobjs[ai].movedir;
        if md != DI_NODIR {
            let speed = self.mobjinfo[self.mobjs[ai].typ].speed;
            self.viletryx = self.mobjs[ai].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = self.mobjs[ai].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let xl = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, pit_vile_check) {
                        let ch = self.corpsehit;
                        let temp = self.mobjs[ai].target;
                        self.mobjs[ai].target = ch;
                        self.a_face_target(actor);
                        self.mobjs[ai].target = temp;
                        self.set_mobj_state(actor, s::S_ARCH_VILE_HEAL_1);
                        self.start_sound_mobj(ch, sfx::SLOP);
                        let info = self.mobjinfo[self.mobjs[ch as usize].typ];
                        self.set_mobj_state(ch, info.raisestate);
                        let c = &mut self.mobjs[ch as usize];
                        c.height = c.height.wrapping_shl(2);
                        c.flags = info.flags;
                        c.health = info.spawnhealth;
                        c.target = NIL;
                        return;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: u32) {
        let dest = self.mobjs[actor as usize].tracer;
        if dest == NIL { return; }
        let tg = self.mobjs[actor as usize].target;
        if tg == NIL || !self.check_sight(tg, dest) { return; }
        let (dx, dy, dz, dang) = { let d = &self.mobjs[dest as usize]; (d.x, d.y, d.z, d.angle) };
        let an = (dang >> ANGLETOFINESHIFT) as usize;
        self.unset_thing_position(actor);
        let a = &mut self.mobjs[actor as usize];
        a.x = dx.wrapping_add(fmul(24 * FRACUNIT, finecosine(an)));
        a.y = dy.wrapping_add(fmul(24 * FRACUNIT, finesine(an)));
        a.z = dz;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: u32) {
        let tg = self.mobjs[actor as usize].target;
        if tg == NIL { return; }
        self.a_face_target(actor);
        let tg = self.mobjs[actor as usize].target;
        let (tx, tz) = (self.mobjs[tg as usize].x, self.mobjs[tg as usize].z);
        let fog = self.spawn_mobj(tx, tx, tz, mt::MT_ARCH_VILE_FIRE);
        self.mobjs[actor as usize].tracer = fog;
        self.mobjs[fog as usize].target = actor;
        self.mobjs[fog as usize].tracer = tg;
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: u32) {
        let tg = self.mobjs[actor as usize].target;
        if tg == NIL { return; }
        self.a_face_target(actor);
        let tg = self.mobjs[actor as usize].target;
        if !self.check_sight(actor, tg) { return; }
        self.start_sound_mobj(actor, sfx::BAREXP);
        self.damage_mobj(tg, actor, actor, 20);
        let mass = self.mobjinfo[self.mobjs[tg as usize].typ].mass;
        self.mobjs[tg as usize].momz = (1000 * FRACUNIT) / mass;
        let an = (self.mobjs[actor as usize].angle >> ANGLETOFINESHIFT) as usize;
        let fire = self.mobjs[actor as usize].tracer;
        if fire == NIL { return; }
        let (tx, ty) = (self.mobjs[tg as usize].x, self.mobjs[tg as usize].y);
        let f = &mut self.mobjs[fire as usize];
        f.x = tx.wrapping_sub(fmul(24 * FRACUNIT, finecosine(an)));
        f.y = ty.wrapping_sub(fmul(24 * FRACUNIT, finesine(an)));
        self.radius_attack(fire, actor, 70);
    }

    fn a_skull_attack(&mut self, actor: u32) {
        let tg = self.mobjs[actor as usize].target;
        if tg == NIL { return; }
        self.mobjs[actor as usize].flags |= MF_SKULLFLY;
        let snd = self.mobjinfo[self.mobjs[actor as usize].typ].attacksound;
        self.start_sound_mobj(actor, snd);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = { let d = &self.mobjs[tg as usize]; (d.x, d.y, d.z, d.height) };
        let a = &mut self.mobjs[actor as usize];
        let an = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fmul(SKULLSPEED, finecosine(an));
        a.momy = fmul(SKULLSPEED, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 { dist = 1; }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: u32, angle: u32) {
        let mut count = 0;
        for th in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *th {
                if self.mobjs[m as usize].typ == mt::MT_LOST_SOUL { count += 1; }
            }
        }
        if count > 20 { return; }
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[self.mobjs[actor as usize].typ].radius + self.mobjinfo[mt::MT_LOST_SOUL].radius) / 2;
        let (ax, ay, az) = { let a = &self.mobjs[actor as usize]; (a.x, a.y, a.z) };
        let x = ax.wrapping_add(fmul(prestep, finecosine(an)));
        let y = ay.wrapping_add(fmul(prestep, finesine(an)));
        let z = az.wrapping_add(8 * FRACUNIT);
        let nm = self.spawn_mobj(x, y, z, mt::MT_LOST_SOUL);
        let (nx, ny) = (self.mobjs[nm as usize].x, self.mobjs[nm as usize].y);
        if !self.try_move(nm, nx, ny) {
            self.damage_mobj(nm, actor, actor, 10000);
            return;
        }
        self.mobjs[nm as usize].target = self.mobjs[actor as usize].target;
        self.a_skull_attack(nm);
    }

    fn a_scream(&mut self, actor: u32) {
        let typ = self.mobjs[actor as usize].typ;
        let ds = self.mobjinfo[typ].deathsound;
        if ds == 0 { return; }
        let sound = match ds {
            sfx::PODTH1 | 60 | 61 => sfx::PODTH1 + self.p_random() % 3,
            sfx::BGDTH1 | 63 => sfx::BGDTH1 + self.p_random() % 2,
            _ => ds,
        };
        if typ == mt::MT_SPIDER_MASTERMIND || typ == mt::MT_CYBERDEMON { self.start_sound_global(sound); }
        else { self.start_sound_mobj(actor, sound); }
    }

    fn other_alive_of_type(&self, mo: u32) -> bool {
        let typ = self.mobjs[mo as usize].typ;
        for th in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *th {
                if m != mo {
                    let o = &self.mobjs[m as usize];
                    if o.typ == typ && o.health > 0 { return true; }
                }
            }
        }
        false
    }

    fn a_boss_death(&mut self, mo: u32) {
        let typ = self.mobjs[mo as usize].typ;
        if self.commercial {
            if self.gamemap != 7 { return; }
            if typ != mt::MT_MANCUBUS && typ != mt::MT_ARACHNOTRON { return; }
        } else {
            match self.gameepisode {
                1 => { if self.gamemap != 8 || typ != mt::MT_BARON { return; } }
                2 => { if self.gamemap != 8 || typ != mt::MT_CYBERDEMON { return; } }
                3 => { if self.gamemap != 8 || typ != mt::MT_SPIDER_MASTERMIND { return; } }
                4 => match self.gamemap {
                    6 => { if typ != mt::MT_CYBERDEMON { return; } }
                    8 => { if typ != mt::MT_SPIDER_MASTERMIND { return; } }
                    _ => return,
                },
                _ => { if self.gamemap != 8 { return; } }
            }
        }
        let mut alive = false;
        for i in 0..4 { if self.playeringame[i] && self.players[i].health > 0 { alive = true; break; } }
        if !alive { return; }
        if self.other_alive_of_type(mo) { return; }
        if self.commercial {
            if self.gamemap == 7 {
                if typ == mt::MT_MANCUBUS { self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest); return; }
                if typ == mt::MT_ARACHNOTRON { self.ev_do_floor_tag(667, FloorType::RaiseToTexture); return; }
            }
        } else {
            match self.gameepisode {
                1 => { self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest); return; }
                4 => match self.gamemap {
                    6 => { self.ev_do_door_tag(666, DoorType::BlazeOpen); return; }
                    8 => { self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest); return; }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, mo: u32) {
        self.mobjs[mo as usize].flags &= !MF_SOLID;
        if self.other_alive_of_type(mo) { return; }
        self.ev_do_door_tag(666, DoorType::Open);
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for th in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *th {
                if self.mobjs[m as usize].typ == mt::MT_CUBE_TARGET { self.braintargets.push(m); }
            }
        }
        self.start_sound_global(sfx::BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, mt::MT_ROCKET);
        let r = self.p_random();
        self.mobjs[th as usize].momz = r * 512;
        self.set_mobj_state(th, s::S_ICON_EXPLOSION_1);
        let r = self.p_random() & 7;
        let t = &mut self.mobjs[th as usize];
        t.tics -= r;
        if t.tics < 1 { t.tics = 1; }
    }

    fn a_brain_scream(&mut self, mo: u32) {
        let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound_global(sfx::BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: u32) {
        let r1 = self.p_random();
        let r2 = self.p_random();
        let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        let x = mx.wrapping_add((r1 - r2) * 2048);
        self.brain_explosion(x, my);
    }

    fn a_brain_spit(&mut self, mo: u32) {
        self.brain_easy ^= 1;
        if self.gameskill <= 1 && self.brain_easy == 0 { return; }
        if self.braintargets.is_empty() { return; }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let nm = self.spawn_missile(mo, targ, mt::MT_SPAWN_CUBE);
        self.mobjs[nm as usize].target = targ;
        let ty = self.mobjs[targ as usize].y;
        let my = self.mobjs[mo as usize].y;
        let n = &self.mobjs[nm as usize];
        let tics = self.states[n.state as usize].tics;
        let rt = if n.momy != 0 && tics != 0 { (ty.wrapping_sub(my) / n.momy) / tics } else { 0 };
        self.mobjs[nm as usize].reactiontime = rt;
        self.start_sound_global(sfx::BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: u32) {
        self.mobjs[mo as usize].reactiontime -= 1;
        if self.mobjs[mo as usize].reactiontime != 0 { return; }
        let targ = self.mobjs[mo as usize].target;
        let (tx, ty, tz) = if targ != NIL { let t = &self.mobjs[targ as usize]; (t.x, t.y, t.z) } else { (0, 0, 0) };
        let fog = self.spawn_mobj(tx, ty, tz, mt::MT_SPAWN_FIRE);
        self.start_sound_mobj(fog, sfx::TELEPT);
        let r = self.p_random();
        let typ = if r < 50 { mt::MT_IMP } else if r < 90 { mt::MT_DEMON } else if r < 120 { mt::MT_SPECTRE }
            else if r < 130 { mt::MT_PAIN_ELEMENTAL } else if r < 160 { mt::MT_CACODEMON } else if r < 162 { mt::MT_ARCH_VILE }
            else if r < 172 { mt::MT_REVENANT } else if r < 192 { mt::MT_ARACHNOTRON } else if r < 222 { mt::MT_MANCUBUS }
            else if r < 246 { mt::MT_HELL_KNIGHT } else { mt::MT_BARON };
        let nm = self.spawn_mobj(tx, ty, tz, typ);
        if self.look_for_players(nm, true) {
            let ss = self.mobjinfo[typ].seestate;
            self.set_mobj_state(nm, ss);
        }
        let (nx, ny) = (self.mobjs[nm as usize].x, self.mobjs[nm as usize].y);
        self.teleport_move(nm, nx, ny);
        self.remove_mobj(mo);
    }
}

fn pit_vile_check(g: &mut Game, thing: u32) -> bool {
    let t = &g.mobjs[thing as usize];
    if t.flags & MF_CORPSE == 0 { return true; }
    if t.tics != -1 { return true; }
    let info = &g.mobjinfo[t.typ];
    if info.raisestate == 0 { return true; }
    let maxdist = info.radius + g.mobjinfo[mt::MT_ARCH_VILE].radius;
    if t.x.wrapping_sub(g.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(g.viletryy).wrapping_abs() > maxdist { return true; }
    g.corpsehit = thing;
    let c = &mut g.mobjs[thing as usize];
    c.momx = 0;
    c.momy = 0;
    c.height = c.height.wrapping_shl(2);
    let (x, y) = (c.x, c.y);
    let check = g.check_position(thing, x, y);
    let c = &mut g.mobjs[thing as usize];
    c.height >>= 2;
    !check
}
