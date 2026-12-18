//! Monsters (chapter 06) and the variant's thrall search (VARIANT §3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::wad::fatal;

const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0xc000000;
const SKULLSPEED: Fixed = 20 * FRACUNIT;

impl Game {
    pub fn mobj_action(&mut self, mo: usize, a: Action) {
        use Action::*;
        match a {
            None => {}
            LookForATarget => self.a_look(mo),
            Chase => self.a_chase(mo),
            ChaseWithHoofStep => { self.start_sound(SoundOrigin::Mobj(mo), SFX_HOOF); self.a_chase(mo); }
            ChaseWithMetalStep => { self.start_sound(SoundOrigin::Mobj(mo), SFX_METAL); self.a_chase(mo); }
            ChaseWithArachnotronStep => { self.start_sound(SoundOrigin::Mobj(mo), SFX_BSPWLK); self.a_chase(mo); }
            FaceTarget => self.a_face_target(mo),
            ZombiemanShot => self.a_pos_attack(mo),
            ShotgunGuyShot => self.a_spos_attack(mo),
            ChaingunnerShot => self.a_cpos_attack(mo),
            ChaingunnerKeepsFiring => self.a_refire(mo, 40),
            MastermindKeepsFiring => self.a_refire(mo, 10),
            ImpAttack => self.a_troop_attack(mo),
            DemonBite => self.a_sarg_attack(mo),
            CacodemonAttack => self.a_head_attack(mo),
            BaronAttack => self.a_bruis_attack(mo),
            CyberdemonRocket => { if self.mobjs[mo].target.is_some() { self.a_face_target(mo); let t = self.mobjs[mo].target; self.spawn_missile(mo, t, MT_ROCKET); } }
            ArachnotronShot => { if self.mobjs[mo].target.is_some() { self.a_face_target(mo); let t = self.mobjs[mo].target; self.spawn_missile(mo, t, MT_ARACHNOTRONSHOT); } }
            RevenantSwing => { if self.mobjs[mo].target.is_some() { self.a_face_target(mo); self.start_sound(SoundOrigin::Mobj(mo), SFX_SKESWG); } }
            RevenantPunch => self.a_skel_fist(mo),
            RevenantLaunch => self.a_skel_missile(mo),
            Homing => self.a_tracer(mo),
            MancubusReady => { self.a_face_target(mo); self.start_sound(SoundOrigin::Mobj(mo), SFX_MANATK); }
            MancubusVolley1 => self.a_fat_attack(mo, 1),
            MancubusVolley2 => self.a_fat_attack(mo, 2),
            MancubusVolley3 => self.a_fat_attack(mo, 3),
            ArchVileChase => self.a_vile_chase(mo),
            ArchVileStart => self.start_sound(SoundOrigin::Mobj(mo), SFX_VILATK),
            ArchVileMark => self.a_vile_target(mo),
            ArchVileBlast => self.a_vile_attack(mo),
            FireFollows => self.a_fire(mo),
            FireFollowsWithCrackle => { self.start_sound(SoundOrigin::Mobj(mo), SFX_FLAME); self.a_fire(mo); }
            FireStarts => { self.start_sound(SoundOrigin::Mobj(mo), SFX_FLAMST); self.a_fire(mo); }
            LostSoulCharge => self.a_skull_attack(mo),
            PainElementalAttack => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    let an = self.mobjs[mo].angle;
                    self.a_pain_shoot_skull(mo, an);
                }
            }
            PainElementalDeath => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let an = self.mobjs[mo].angle;
                self.a_pain_shoot_skull(mo, an.wrapping_add(ANG90));
                self.a_pain_shoot_skull(mo, an.wrapping_add(ANG180));
                self.a_pain_shoot_skull(mo, an.wrapping_add(ANG270));
            }
            PainSound => { let s = self.info(mo).painsound; if s != 0 { self.start_sound(SoundOrigin::Mobj(mo), s); } }
            BecomePassable => self.mobjs[mo].flags &= !MF_SOLID,
            DeathCry => self.a_scream(mo),
            GibSound => self.start_sound(SoundOrigin::Mobj(mo), SFX_SLOP),
            PlayerDeathCry => {
                let s = if self.gamemode == GameMode::Commercial && self.mobjs[mo].health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.start_sound(SoundOrigin::Mobj(mo), s);
            }
            Explode => { let t = self.mobjs[mo].target; self.radius_attack(mo, t, 128); }
            LastBoss => self.a_boss_death(mo),
            LastKeen => self.a_keen_die(mo),
            IconWakes => self.a_brain_awake(),
            IconPain => self.start_sound(SoundOrigin::None, SFX_BOSPN),
            IconDeathExplosions => self.a_brain_scream(mo),
            IconEndsLevel => self.g_exit_level(),
            IconExplosionAgain => self.a_brain_explode(mo),
            SpitCube => self.a_brain_spit(mo),
            CubeFlies => self.a_spawn_fly(mo),
            CubeFliesWithSound => { self.start_sound(SoundOrigin::Mobj(mo), SFX_BOSCUB); self.a_spawn_fly(mo); }
            BfgRays => self.a_bfg_spray(mo),
            _ => {}
        }
    }

    // ---------- noise (§1) ----------
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let s = &self.level.sectors[sec];
        if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 { return; }
        self.level.sectors[sec].validcount = self.validcount;
        self.level.sectors[sec].soundtraversed = soundblocks + 1;
        self.level.sectors[sec].soundtarget = self.soundtarget_mo;
        let start = self.level.sectors[sec].lines_start;
        let count = self.level.sectors[sec].linecount;
        for i in 0..count {
            let ln = self.level.linebuffer[start + i];
            let l = &self.level.lines[ln];
            if l.flags & ML_TWOSIDED == 0 { continue; }
            // opening, without changing the last opening
            if l.sidenum[1] == -1 { continue; }
            let f = &self.level.sectors[l.frontsector.unwrap()];
            let b = &self.level.sectors[l.backsector.unwrap()];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 { continue; }
            let other = if l.frontsector == Some(sec) { l.backsector.unwrap() } else { l.frontsector.unwrap() };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 { self.recursive_sound(other, 1); }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    /// P_NoiseAlert
    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.soundtarget_mo = Some(target);
        self.validcount = self.validcount.wrapping_add(1);
        let sec = self.mo_sector(emitter);
        self.recursive_sound(sec, 0);
    }

    // ---------- looking (§2) ----------
    fn look_for_players(&mut self, actor: usize, allaround: bool) -> bool {
        if self.variant && self.mobjs[actor].flags & MF_THRALL != 0 { return self.thrall_look(actor); }
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook as usize;
            if self.playeringame[ll] {
                let was = c;
                c += 1;
                if was == 2 || ll as i32 == stop { return false; }
                let pl_health = self.players[ll].health;
                if pl_health > 0 {
                    if let Some(pmo) = self.players[ll].mo {
                        if self.check_sight(actor, pmo) {
                            let mut ok = true;
                            if !allaround {
                                let a = &self.mobjs[actor];
                                let p = &self.mobjs[pmo];
                                let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                                if an > ANG90 && an < ANG270 {
                                    let dist = aprox_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                                    if dist > MELEERANGE { ok = false; }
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

    /// VARIANT §3: the nearest visible ordinary monster within 1024 units.
    fn thrall_look(&mut self, actor: usize) -> bool {
        let mut best: Option<(usize, Fixed)> = None;
        let order = self.mobjs_in_order();
        for m in order {
            if m == actor { continue; }
            let o = &self.mobjs[m];
            if o.health <= 0 { continue; }
            if o.flags & MF_SHOOTABLE == 0 || o.flags & MF_COUNTKILL == 0 { continue; }
            if o.flags & MF_THRALL != 0 { continue; }
            let a = &self.mobjs[actor];
            let dist = aprox_distance(o.x.wrapping_sub(a.x), o.y.wrapping_sub(a.y));
            if dist >= 1024 * FRACUNIT { continue; }
            if let Some((_, bd)) = best { if dist >= bd { continue; } }
            let seen = self.check_sight(actor, m);
            if std::env::var("NECRO_VTRACE").map(|v| v == "2").unwrap_or(false) {
                self.vtrace(format_args!("  cand {} type {} dist {} sight {}", m, self.mobjs[m].type_, dist, seen));
            }
            if !seen { continue; }
            best = Some((m, dist));
        }
        if let Some((m, d)) = best {
            self.vtrace(format_args!("thrall-target {} -> {} type {} dist {}", actor, m, self.mobjs[m].type_, d >> 16));
            self.mobjs[actor].target = Some(m);
            return true;
        }
        self.vtrace(format_args!("thrall-search {} none, target stays {:?}", actor, self.mobjs[actor].target));
        false
    }

    fn a_look(&mut self, actor: usize) {
        self.mobjs[actor].threshold = 0;
        let mut seen = false;
        if self.variant && self.mobjs[actor].flags & MF_THRALL != 0 {
            if Game::vtrace_on() {
                let sec = self.mo_sector(actor);
                if let Some(st) = self.level.sectors[sec].soundtarget { self.vtrace(format_args!("thrall-idle {} ignores soundtarget {}", actor, st)); }
            }
            if !self.look_for_players(actor, false) { return; }
            seen = true;
        }
        if !seen {
            let sec = self.mo_sector(actor);
            let targ = self.level.sectors[sec].soundtarget;
            if let Some(t) = targ {
                if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                    self.mobjs[actor].target = Some(t);
                    if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                        if self.check_sight(actor, t) { seen = true; }
                    } else {
                        seen = true;
                    }
                }
            }
        }
        if !seen && !self.look_for_players(actor, false) { return; }
        // seeyou
        self.vtrace(format_args!("wake {} type {} target {:?}", actor, self.mobjs[actor].type_, self.mobjs[actor].target));
        let info = *self.info(actor);
        if info.seesound != 0 {
            let sound = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + (self.p_random() % 3) as usize,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + (self.p_random() % 2) as usize,
                s => s,
            };
            let t = self.mobjs[actor].type_;
            if t == MT_SPIDERMASTERMIND || t == MT_CYBERDEMON {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    // ---------- reach ----------
    fn check_melee_range(&mut self, actor: usize) -> bool {
        let Some(pl) = self.mobjs[actor].target else { return false; };
        let a = &self.mobjs[actor];
        let p = &self.mobjs[pl];
        let dist = aprox_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.type_].radius { return false; }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: usize) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) { return false; }
        if self.mobjs[actor].flags & MF_JUSTHIT != 0 {
            self.mobjs[actor].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mobjs[actor].reactiontime != 0 { return false; }
        let a = &self.mobjs[actor];
        let tt = &self.mobjs[t];
        let mut dist = aprox_distance(a.x.wrapping_sub(tt.x), a.y.wrapping_sub(tt.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.type_].meleestate == 0 { dist = dist.wrapping_sub(128 * FRACUNIT); }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_ARCHVILE && dist > 14 * 64 { return false; }
        if ty == MT_REVENANT {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if ty == MT_CYBERDEMON || ty == MT_SPIDERMASTERMIND || ty == MT_LOSTSOUL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if ty == MT_CYBERDEMON && dist > 160 { dist = 160; }
        if self.p_random() < dist { return false; }
        true
    }

    // ---------- walking (§4) ----------
    fn p_move(&mut self, actor: usize) -> bool {
        let md = self.mobjs[actor].movedir;
        if md == DI_NODIR { return false; }
        if !(0..8).contains(&md) { fatal("Weird actor->movedir!"); }
        let speed = self.info(actor).speed;
        let tryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.floatok {
                let m = &mut self.mobjs[actor];
                if m.z < self.tmfloorz { m.z = m.z.wrapping_add(FLOATSPEED); } else { m.z = m.z.wrapping_sub(FLOATSPEED); }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit <= 0 { return false; }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 { break; }
                let idx = self.numspechit as usize;
                let Some(&ld) = self.spechit.get(idx) else { continue; };
                if self.use_special_line(actor, ld, 0) { good = true; }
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

    fn try_walk(&mut self, actor: usize) -> bool {
        if !self.p_move(actor) { return false; }
        self.mobjs[actor].movecount = self.p_random() & 15;
        true
    }

    fn new_chase_dir(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { fatal("P_NewChaseDir: called with no target"); };
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[t].x.wrapping_sub(self.mobjs[actor].x);
        let deltay = self.mobjs[t].y.wrapping_sub(self.mobjs[actor].y);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT { 0 } else if deltax < -10 * FRACUNIT { 4 } else { DI_NODIR };
        d[2] = if deltay < -10 * FRACUNIT { 6 } else if deltay > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.mobjs[actor].movedir = DIAGS[idx];
            if self.mobjs[actor].movedir != turnaround && self.try_walk(actor) { return; }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround { d[1] = DI_NODIR; }
        if d[2] == turnaround { d[2] = DI_NODIR; }
        if d[1] != DI_NODIR {
            self.mobjs[actor].movedir = d[1];
            if self.try_walk(actor) { return; }
        }
        if d[2] != DI_NODIR {
            self.mobjs[actor].movedir = d[2];
            if self.try_walk(actor) { return; }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor].movedir = olddir;
            if self.try_walk(actor) { return; }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.try_walk(actor) { return; }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[actor].movedir = turnaround;
            if self.try_walk(actor) { return; }
        }
        self.mobjs[actor].movedir = DI_NODIR;
    }

    // ---------- chasing (§5) ----------
    fn a_chase(&mut self, actor: usize) {
        {
            let a = &mut self.mobjs[actor];
            if a.reactiontime != 0 { a.reactiontime -= 1; }
        }
        if self.mobjs[actor].threshold != 0 {
            let t = self.mobjs[actor].target;
            let dead = match t { None => true, Some(t) => self.mobjs[t].health <= 0 };
            if dead { self.mobjs[actor].threshold = 0; } else { self.mobjs[actor].threshold -= 1; }
        }
        {
            let a = &mut self.mobjs[actor];
            if a.movedir < 8 {
                a.angle &= 7 << 29;
                let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
                if delta > 0 { a.angle = a.angle.wrapping_sub(ANG90 / 2); }
                else if delta < 0 { a.angle = a.angle.wrapping_add(ANG90 / 2); }
            }
        }
        let tgt = self.mobjs[actor].target;
        if tgt.is_none() || self.mobjs[tgt.unwrap()].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) { return; }
            let ss = self.info(actor).spawnstate;
            self.set_mobj_state(actor, ss);
            return;
        }
        if self.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm { self.new_chase_dir(actor); }
            return;
        }
        let info = *self.info(actor);
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 { self.start_sound(SoundOrigin::Mobj(actor), info.attacksound); }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.fastparm && self.mobjs[actor].movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor].threshold == 0 {
            let t = self.mobjs[actor].target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) { return; }
        }
        self.mobjs[actor].movecount -= 1;
        if self.mobjs[actor].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(SoundOrigin::Mobj(actor), info.activesound);
        }
    }

    // ---------- attacks (§6) ----------
    pub fn a_face_target(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (ax, ay) = (self.mobjs[actor].x, self.mobjs[actor].y);
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[actor].angle = point_to_angle2(ax, ay, tx, ty);
        if self.mobjs[t].flags & MF_SHADOW != 0 {
            let r = self.p_subrandom();
            self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add((r << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        let angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound(SoundOrigin::Mobj(actor), SFX_PISTOL);
        let angle = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() { return; }
        self.start_sound(SoundOrigin::Mobj(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..3 {
            let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: usize) {
        if self.mobjs[actor].target.is_none() { return; }
        self.start_sound(SoundOrigin::Mobj(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_refire(&mut self, actor: usize, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance { return; }
        let t = self.mobjs[actor].target;
        let lost = match t { None => true, Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t) };
        if lost {
            let ss = self.info(actor).seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn a_troop_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_IMPSHOT);
    }

    fn a_sarg_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 4;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_head_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_CACODEMONSHOT);
    }

    fn a_bruis_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_BARONSHOT);
    }

    fn a_skel_fist(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.start_sound(SoundOrigin::Mobj(actor), SFX_SKEPCH);
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_skel_missile(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.a_face_target(actor);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_add(16 * FRACUNIT);
        let mo = self.spawn_missile(actor, Some(t), MT_REVENANTMISSILE);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_sub(16 * FRACUNIT);
        let t = self.mobjs[actor].target;
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = t;
    }

    fn a_tracer(&mut self, actor: usize) {
        if self.gametic & 3 != 0 { return; }
        let (x, y, z) = (self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[actor].z);
        self.spawn_puff(x, y, z);
        let (mx, my) = (self.mobjs[actor].momx, self.mobjs[actor].momy);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        let Some(dest) = self.mobjs[actor].tracer else { return; };
        if self.mobjs[dest].health <= 0 { return; }
        let d = self.mobjs[dest].clone();
        let a = &mut self.mobjs[actor];
        let exact = point_to_angle2(a.x, a.y, d.x, d.y);
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = a.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(a.angle) < 0x8000_0000 { a.angle = exact; }
            } else {
                a.angle = a.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(a.angle) > 0x8000_0000 { a.angle = exact; }
            }
        }
        let speed = self.mobjinfo[a.type_].speed;
        let fi = fineidx(a.angle);
        a.momx = fixed_mul(speed, finecosine(fi));
        a.momy = fixed_mul(speed, finesine(fi));
        let mut dist = aprox_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        let slope = d.z.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz { a.momz = a.momz.wrapping_sub(FRACUNIT / 8); } else { a.momz = a.momz.wrapping_add(FRACUNIT / 8); }
    }

    fn turn_missile(&mut self, mo: usize, delta: i64) {
        let m = &mut self.mobjs[mo];
        m.angle = (m.angle as i64 + delta) as u32;
        let speed = self.mobjinfo[m.type_].speed;
        let fi = fineidx(m.angle);
        m.momx = fixed_mul(speed, finecosine(fi));
        m.momy = fixed_mul(speed, finesine(fi));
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

    fn a_skull_attack(&mut self, actor: usize) {
        let Some(dest) = self.mobjs[actor].target else { return; };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let s = self.info(actor).attacksound;
        self.start_sound(SoundOrigin::Mobj(actor), s);
        self.a_face_target(actor);
        let d = self.mobjs[dest].clone();
        let a = &mut self.mobjs[actor];
        let fi = fineidx(a.angle);
        a.momx = fixed_mul(SKULLSPEED, finecosine(fi));
        a.momy = fixed_mul(SKULLSPEED, finesine(fi));
        let mut dist = aprox_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 { dist = 1; }
        a.momz = d.z.wrapping_add(d.height >> 1).wrapping_sub(a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: usize, angle: Angle) {
        let count = self.thinkers.iter().filter(|t| matches!(t, Some(Thinker::Mobj(m)) if self.mobjs[*m].type_ == MT_LOSTSOUL)).count();
        if count > 20 { return; }
        let an = fineidx(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info(actor).radius + self.mobjinfo[MT_LOSTSOUL].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = a.y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, MT_LOSTSOUL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        if self.variant && self.mobjs[actor].flags & MF_THRALL != 0 {
            self.mobjs[newmobj].flags |= MF_THRALL;
            self.vtrace(format_args!("pe-soul {} from thrall pe {} becomes thrall", newmobj, actor));
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: usize) {
        let ds = self.info(actor).deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + (self.p_random() % 3) as usize,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + (self.p_random() % 2) as usize,
            s => s,
        };
        let t = self.mobjs[actor].type_;
        if t == MT_SPIDERMASTERMIND || t == MT_CYBERDEMON {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(actor), sound);
        }
    }

    // ---------- arch-vile (§6.6) ----------
    fn a_vile_chase(&mut self, actor: usize) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR && (0..8).contains(&md) {
            let speed = self.info(actor).speed;
            self.viletryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
            let xl = self.viletryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = actor;
            if self.vile_search(xl, xh, yl, yh) {
                let corpse = self.corpsehit.unwrap();
                let temp = self.mobjs[actor].target;
                self.mobjs[actor].target = Some(corpse);
                self.a_face_target(actor);
                self.mobjs[actor].target = temp;
                self.set_mobj_state(actor, S_VILE_HEAL1);
                self.start_sound(SoundOrigin::Mobj(corpse), SFX_SLOP);
                let info = *self.info(corpse);
                self.set_mobj_state(corpse, info.raisestate);
                let c = &mut self.mobjs[corpse];
                c.height = c.height.wrapping_shl(2);
                c.flags = info.flags;
                c.health = info.spawnhealth;
                c.target = None;
                let (fl, ty) = (c.flags, c.type_);
                self.vtrace(format_args!("vile-raise {} type {} by {} thrall {} countkill {}", corpse, ty, actor, fl & MF_THRALL != 0, fl & MF_COUNTKILL != 0));
                return;
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: usize) {
        let Some(dest) = self.mobjs[actor].tracer else { return; };
        let Some(t) = self.mobjs[actor].target else { return; };
        if !self.check_sight(t, dest) { return; }
        let d = self.mobjs[dest].clone();
        let an = fineidx(d.angle);
        self.unset_thing_position(actor);
        let a = &mut self.mobjs[actor];
        a.x = d.x.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
        a.y = d.y.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
        a.z = d.z;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_ARCHVILEFIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: usize) {
        let Some(t) = self.mobjs[actor].target else { return; };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) { return; }
        self.start_sound(SoundOrigin::Mobj(actor), SFX_BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info(t).mass;
        self.mobjs[t].momz = if mass != 0 { 1000 * FRACUNIT / mass } else { 0 };
        let an = fineidx(self.mobjs[actor].angle);
        let Some(fire) = self.mobjs[actor].tracer else { return; };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.mobjs[fire].y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    // ---------- bosses (§7.1, §8) ----------
    fn a_boss_death(&mut self, mo: usize) {
        if self.variant && self.mobjs[mo].flags & MF_THRALL != 0 {
            self.vtrace(format_args!("bossdeath {} is thrall: nothing", mo));
            return;
        }
        let ty = self.mobjs[mo].type_;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap != 7 { return; }
            if ty != MT_MANCUBUS && ty != MT_ARACHNOTRON { return; }
        } else if self.gameversion < GameVersion::Ultimate {
            if self.gamemap != 8 { return; }
            if ty == MT_BARON && self.gameepisode != 1 { return; }
        } else {
            match self.gameepisode {
                1 => { if self.gamemap != 8 || ty != MT_BARON { return; } }
                2 => { if self.gamemap != 8 || ty != MT_CYBERDEMON { return; } }
                3 => { if self.gamemap != 8 || ty != MT_SPIDERMASTERMIND { return; } }
                4 => match self.gamemap {
                    6 => { if ty != MT_CYBERDEMON { return; } }
                    8 => { if ty != MT_SPIDERMASTERMIND { return; } }
                    _ => return,
                },
                _ => { if self.gamemap != 8 { return; } }
            }
        }
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) { return; }
        for m2 in self.mobjs_in_order() {
            if m2 != mo && self.mobjs[m2].type_ == ty && self.mobjs[m2].health > 0 {
                if self.variant && self.mobjs[m2].flags & MF_THRALL != 0 {
                    self.vtrace(format_args!("bossdeath {} skips living thrall {}", mo, m2));
                    continue;
                }
                return;
            }
        }
        self.vtrace(format_args!("bossdeath {} type {} triggers the level's action", mo, ty));
        if self.gamemode == GameMode::Commercial {
            if self.gamemap == 7 {
                if ty == MT_MANCUBUS { self.ev_do_floor_tag(666, 1); return; }
                if ty == MT_ARACHNOTRON { self.ev_do_floor_tag(667, 5); return; }
            }
        } else {
            match self.gameepisode {
                1 => { self.ev_do_floor_tag(666, 1); return; }
                4 => match self.gamemap {
                    6 => { self.ev_do_door_tag(666, 6); return; }
                    8 => { self.ev_do_floor_tag(666, 1); return; }
                    _ => {}
                },
                _ => {}
            }
        }
        self.g_exit_level();
    }

    fn a_keen_die(&mut self, mo: usize) {
        self.mobjs[mo].flags &= !MF_SOLID;
        let ty = self.mobjs[mo].type_;
        for m2 in self.mobjs_in_order() {
            if m2 != mo && self.mobjs[m2].type_ == ty && self.mobjs[m2].health > 0 { return; }
        }
        self.vtrace(format_args!("keen-death {}: all keens dead, door 666 opens", mo));
        self.ev_do_door_tag(666, 3);
    }

    fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for m in self.mobjs_in_order() {
            if self.mobjs[m].type_ == MT_CUBETARGET { self.braintargets.push(m); }
        }
        self.start_sound(SoundOrigin::None, SFX_BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.p_random().wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
    }

    fn a_brain_scream(&mut self, mo: usize) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(SoundOrigin::None, SFX_BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: usize) {
        let x = self.mobjs[mo].x.wrapping_add(self.p_subrandom().wrapping_mul(2048));
        let y = self.mobjs[mo].y;
        self.brain_explosion(x, y);
    }

    fn a_brain_spit(&mut self, mo: usize) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy { return; }
        if self.braintargets.is_empty() { return; }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), MT_SPAWNCUBE);
        self.mobjs[newmobj].target = Some(targ);
        let momy = self.mobjs[newmobj].momy;
        let tics = self.states[self.mobjs[newmobj].state as usize].tics;
        let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y);
        let rt = if momy != 0 && tics != 0 { (dy / momy) / tics } else { 0 };
        self.mobjs[newmobj].reactiontime = rt;
        self.start_sound(SoundOrigin::None, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: usize) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 { return; }
        let (tx, ty, tz) = match self.mobjs[mo].target { Some(t) => (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z), None => (0, 0, 0) };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
        let r = self.p_random();
        let ty_ = if r < 50 { MT_IMP } else if r < 90 { MT_DEMON } else if r < 120 { MT_SPECTRE } else if r < 130 { MT_PAINELEMENTAL }
            else if r < 160 { MT_CACODEMON } else if r < 162 { MT_ARCHVILE } else if r < 172 { MT_REVENANT } else if r < 192 { MT_ARACHNOTRON }
            else if r < 222 { MT_MANCUBUS } else if r < 246 { MT_HELLKNIGHT } else { MT_BARON };
        let newmobj = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(newmobj, true) {
            let ss = self.info(newmobj).seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }
}

pub fn _unused(_: &Sector) {}
