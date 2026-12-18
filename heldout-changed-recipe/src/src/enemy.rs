// Monsters (chapter 06) and the action dispatcher.
use crate::fixed::*;
use crate::game::*;
use crate::setup::{MAPBLOCKSHIFT, MAXRADIUS};
use crate::tables::{mt, sfx, Action};

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7]; // NW NE SW SE
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
const SKULLSPEED: i32 = 20 * FRACUNIT;
const TRACEANGLE: u32 = 0x0C00_0000;
const FATSPREAD: u32 = ANG90 / 8;

impl Game {
    pub fn mobj_action(&mut self, id: MobjId, a: Action) {
        use Action::*;
        match a {
            LookForATarget => self.a_look(id),
            Chase => self.a_chase(id),
            ChaseWithHoofStep => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::HOOF);
                self.a_chase(id)
            }
            ChaseWithMetalStep => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::METAL);
                self.a_chase(id)
            }
            ChaseWithArachnotronStep => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::BSPWLK);
                self.a_chase(id)
            }
            FaceTarget => self.a_face_target(id),
            ZombiemanShot => self.a_pos_attack(id),
            ShotgunGuyShot => self.a_spos_attack(id),
            ChaingunnerShot => self.a_cpos_attack(id),
            ChaingunnerKeepsFiring => self.a_refire(id, 40),
            MastermindKeepsFiring => self.a_refire(id, 10),
            ImpAttack => self.a_troop_attack(id),
            DemonBite => self.a_sarg_attack(id),
            CacodemonAttack => self.a_head_attack(id),
            BaronAttack => self.a_bruis_attack(id),
            CyberdemonRocket => self.a_simple_missile(id, mt::ROCKET),
            ArachnotronShot => self.a_simple_missile(id, mt::ARACHNOTRON_SHOT),
            RevenantSwing => {
                if self.mobjs[id].target.is_none() {
                    return;
                }
                self.a_face_target(id);
                self.start_sound(SoundOrigin::Mobj(id), sfx::SKESWG);
            }
            RevenantPunch => self.a_skel_fist(id),
            RevenantLaunch => self.a_skel_missile(id),
            Homing => self.a_tracer(id),
            MancubusReady => {
                self.a_face_target(id);
                self.start_sound(SoundOrigin::Mobj(id), sfx::MANATK);
            }
            MancubusVolley1 => self.a_fat_attack(id, 1),
            MancubusVolley2 => self.a_fat_attack(id, 2),
            MancubusVolley3 => self.a_fat_attack(id, 3),
            ArchVileChase => self.a_vile_chase(id),
            ArchVileStart => self.start_sound(SoundOrigin::Mobj(id), sfx::VILATK),
            ArchVileMark => self.a_vile_target(id),
            ArchVileBlast => self.a_vile_attack(id),
            FireFollows => self.a_fire(id),
            FireFollowsWithCrackle => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::FLAME);
                self.a_fire(id)
            }
            FireStarts => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::FLAMST);
                self.a_fire(id)
            }
            LostSoulCharge => self.a_skull_attack(id),
            PainElementalAttack => {
                if self.mobjs[id].target.is_none() {
                    return;
                }
                self.a_face_target(id);
                let a = self.mobjs[id].angle;
                self.pain_shoot_skull(id, a);
            }
            PainElementalDeath => {
                self.mobjs[id].flags &= !MF_SOLID;
                let a = self.mobjs[id].angle;
                self.pain_shoot_skull(id, a.wrapping_add(ANG90));
                self.pain_shoot_skull(id, a.wrapping_add(ANG180));
                self.pain_shoot_skull(id, a.wrapping_add(ANG270));
            }
            PainSound => {
                let s = self.info.mobjinfo[self.mobjs[id].type_].painsound;
                if s != 0 {
                    self.start_sound(SoundOrigin::Mobj(id), s);
                }
            }
            BecomePassable => self.mobjs[id].flags &= !MF_SOLID,
            DeathCry => self.a_scream(id),
            GibSound => self.start_sound(SoundOrigin::Mobj(id), sfx::SLOP),
            PlayerDeathCry => {
                let mut s = sfx::PLDETH;
                if self.is_commercial() && self.mobjs[id].health < -50 {
                    s = sfx::PDIEHI;
                }
                self.start_sound(SoundOrigin::Mobj(id), s);
            }
            Explode => {
                let t = self.mobjs[id].target;
                self.radius_attack(id, t, if crate::vanilla() { 128 } else { 112 });
            }
            LastBoss => self.a_boss_death(id),
            LastKeen => self.a_keen_die(id),
            IconWakes => self.a_brain_awake(id),
            IconPain => self.start_sound(SoundOrigin::None, sfx::BOSPN),
            IconDeathExplosions => self.a_brain_scream(id),
            IconEndsLevel => self.exit_level(),
            IconExplosionAgain => self.a_brain_explode(id),
            SpitCube => self.a_brain_spit(id),
            CubeFlies => self.a_spawn_fly(id),
            CubeFliesWithSound => {
                self.start_sound(SoundOrigin::Mobj(id), sfx::BOSCUB);
                self.a_spawn_fly(id)
            }
            BfgRays => self.a_bfg_spray(id),
            _ => {
                // weapon actions on objects do nothing
            }
        }
    }

    // ---- noise ----
    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.mobj_sector(emitter);
        self.recursive_sound(sec, 0);
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.lvl.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        let vc = self.validcount;
        let st = self.soundtarget;
        {
            let s = &mut self.lvl.sectors[sec];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let start = self.lvl.sectors[sec].lines_start;
        let count = self.lvl.sectors[sec].linecount;
        for i in 0..count {
            let li = self.lvl.linebuffer[start + i];
            let check = self.lvl.lines[li];
            if check.flags & ML_TWOSIDED == 0 {
                continue;
            }
            // opening without touching the last opening
            if check.sidenum[1] == -1 {
                continue;
            }
            let f = &self.lvl.sectors[check.frontsector];
            let b = &self.lvl.sectors[check.backsector.unwrap()];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let other = if self.lvl.sides[check.sidenum[0] as usize].sector == sec {
                self.lvl.sides[check.sidenum[1] as usize].sector
            } else {
                self.lvl.sides[check.sidenum[0] as usize].sector
            };
            if check.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    // ---- looking ----
    fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook;
            if self.playeringame[ll as usize] {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop {
                    return false;
                }
                let p = &self.players[ll as usize];
                let ok = 'chk: {
                    if p.health <= 0 {
                        break 'chk false;
                    }
                    let Some(pmo) = p.mo else { break 'chk false };
                    if !self.check_sight(actor, pmo) {
                        break 'chk false;
                    }
                    if !allaround {
                        let a = &self.mobjs[actor];
                        let pm = &self.mobjs[pmo];
                        let an = point_to_angle2(a.x, a.y, pm.x, pm.y).wrapping_sub(a.angle);
                        if an > ANG90 && an < ANG270 {
                            let dist = approx_distance(pm.x.wrapping_sub(a.x), pm.y.wrapping_sub(a.y));
                            if dist > MELEERANGE {
                                break 'chk false;
                            }
                        }
                    }
                    self.mobjs[actor].target = Some(pmo);
                    true
                };
                if ok {
                    return true;
                }
            }
            self.mobjs[actor].lastlook = (self.mobjs[actor].lastlook + 1) & 3;
        }
    }

    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor].threshold = 0;
        let sec = self.mobj_sector(actor);
        let targ = self.lvl.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor].target = Some(t);
                if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                    if self.check_sight(actor, t) {
                        seeyou = true;
                    }
                } else {
                    seeyou = true;
                }
            }
        }
        if !seeyou && !self.look_for_players(actor, false) {
            return;
        }
        let t = self.mobjs[actor].type_;
        let see = self.info.mobjinfo[t].seesound;
        if see != 0 {
            let sound = match see {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + self.rng.p_random() % 3,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + self.rng.p_random() % 2,
                s => s,
            };
            if t == mt::SPIDER_MASTERMIND || t == mt::CYBERDEMON {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
        }
        let ss = self.info.mobjinfo[t].seestate;
        self.set_mobj_state(actor, ss);
    }

    // ---- ranges ----
    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let Some(pl) = self.mobjs[actor].target else { return false };
        let dist = approx_distance(self.mobjs[pl].x.wrapping_sub(self.mobjs[actor].x), self.mobjs[pl].y.wrapping_sub(self.mobjs[actor].y));
        let r = self.info.mobjinfo[self.mobjs[pl].type_].radius;
        if dist >= MELEERANGE - 20 * FRACUNIT + r {
            return false;
        }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) {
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
        let mut dist = approx_distance(a.x.wrapping_sub(self.mobjs[t].x), a.y.wrapping_sub(self.mobjs[t].y)).wrapping_sub(64 * FRACUNIT);
        let ty = a.type_;
        if self.info.mobjinfo[ty].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        if ty == mt::ARCH_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == mt::REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == mt::CYBERDEMON || ty == mt::SPIDER_MASTERMIND || ty == mt::LOST_SOUL {
            dist >>= 1;
        }
        let cap = if crate::vanilla() { 200 } else { 170 };
        if dist > cap {
            dist = cap;
        }
        if ty == mt::CYBERDEMON && dist > 160 {
            dist = 160;
        }
        if self.rng.p_random() < dist {
            return false;
        }
        true
    }

    // ---- walking ----
    fn p_move(&mut self, actor: MobjId) -> bool {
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
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.floatok {
                let m = &mut self.mobjs[actor];
                if m.z < self.tmfloorz {
                    m.z = m.z.wrapping_add(4 * FRACUNIT);
                } else {
                    m.z = m.z.wrapping_sub(4 * FRACUNIT);
                }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit <= 0 {
                return false;
            }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit = n - 1;
                if n <= 0 {
                    break;
                }
                let idx = (n - 1) as usize;
                if idx >= self.spechit.len() {
                    continue;
                }
                let ld = self.spechit[idx];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            self.numspechit = -1;
            return good;
        } else {
            self.mobjs[actor].flags &= !MF_INFLOAT;
        }
        if self.mobjs[actor].flags & MF_FLOAT == 0 {
            self.mobjs[actor].z = self.mobjs[actor].floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        self.mobjs[actor].movecount = if crate::vanilla() { self.rng.p_random() & 15 } else { self.rng.p_random() % 12 };
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else {
            crate::fatal("P_NewChaseDir: called with no target");
        };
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
            if self.mobjs[actor].movedir != turnaround && self.try_walk(actor) {
                return;
            }
        }
        if self.rng.p_random() > if crate::vanilla() { 200 } else { 150 } || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround {
            d[1] = DI_NODIR;
        }
        if d[2] == turnaround {
            d[2] = DI_NODIR;
        }
        if d[1] != DI_NODIR {
            self.mobjs[actor].movedir = d[1];
            if self.try_walk(actor) {
                return;
            }
        }
        if d[2] != DI_NODIR {
            self.mobjs[actor].movedir = d[2];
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

    pub fn a_chase(&mut self, actor: MobjId) {
        if self.mobjs[actor].reactiontime != 0 {
            self.mobjs[actor].reactiontime -= 1;
        }
        if self.mobjs[actor].threshold != 0 {
            let tgt = self.mobjs[actor].target;
            let dead = match tgt {
                None => true,
                Some(t) => self.mobjs[t].health <= 0,
            };
            if self.version > Version::V12 && dead {
                self.mobjs[actor].threshold = 0;
            } else {
                self.mobjs[actor].threshold -= 1;
            }
        }
        let md = self.mobjs[actor].movedir;
        if md < 8 {
            let m = &mut self.mobjs[actor];
            m.angle &= 7 << 29;
            let delta = m.angle.wrapping_sub((md as u32) << 29) as i32;
            if delta > 0 {
                m.angle = m.angle.wrapping_sub(ANG90 / 2);
            } else if delta < 0 {
                m.angle = m.angle.wrapping_add(ANG90 / 2);
            }
        }
        let ty = self.mobjs[actor].type_;
        let info = self.info.mobjinfo[ty];
        let tgt = self.mobjs[actor].target;
        if tgt.is_none() || self.mobjs[tgt.unwrap()].flags & MF_SHOOTABLE == 0 {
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
                self.start_sound(SoundOrigin::Mobj(actor), info.attacksound);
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
            self.start_sound(SoundOrigin::Mobj(actor), info.activesound);
        }
    }

    // ---- attacks ----
    pub fn a_face_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let a = point_to_angle2(self.mobjs[actor].x, self.mobjs[actor].y, tx, ty);
        self.mobjs[actor].angle = a;
        if tf & MF_SHADOW != 0 {
            let s = self.rng.p_subrandom() << 21;
            self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(s as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound(SoundOrigin::Mobj(actor), sfx::PISTOL);
        let a = angle.wrapping_add((self.rng.p_subrandom() << 20) as u32);
        let damage = if crate::vanilla() { ((self.rng.p_random() % 5) + 1) * 3 } else { ((self.rng.p_random() % 4) + 1) * 4 };
        self.line_attack(actor, a, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        let n = if self.mobjs[actor].type_ == mt::SHOTGUN_GUY && !crate::vanilla() { 4 } else { 3 };
        for _ in 0..n {
            let a = bangle.wrapping_add((self.rng.p_subrandom() << 20) as u32);
            let damage = ((self.rng.p_random() % 5) + 1) * 3;
            self.line_attack(actor, a, MISSILERANGE, slope, damage);
        }
    }

    fn a_cpos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        let a = bangle.wrapping_add((self.rng.p_subrandom() << 20) as u32);
        let damage = ((self.rng.p_random() % 5) + 1) * 3;
        self.line_attack(actor, a, MISSILERANGE, slope, damage);
    }

    fn a_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p_random() < chance {
            return;
        }
        let back = match self.mobjs[actor].target {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if back {
            let ss = self.info.mobjinfo[self.mobjs[actor].type_].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn a_troop_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), sfx::CLAW);
            let damage = if crate::vanilla() { (self.rng.p_random() % 8 + 1) * 3 } else { (self.rng.p_random() % 6 + 1) * 5 };
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), mt::IMP_SHOT);
    }

    fn a_sarg_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.rng.p_random() % 10) + 1) * 4;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_head_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.rng.p_random() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), mt::CACODEMON_SHOT);
    }

    fn a_bruis_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        if self.check_melee_range(actor) {
            self.start_sound(SoundOrigin::Mobj(actor), sfx::CLAW);
            let damage = (self.rng.p_random() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), mt::BARON_SHOT);
    }

    fn a_simple_missile(&mut self, actor: MobjId, ty: usize) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let t = self.mobjs[actor].target.unwrap_or(t);
        self.spawn_missile(actor, Some(t), ty);
    }

    fn a_skel_fist(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.rng.p_random() % 10) + 1) * 6;
            self.start_sound(SoundOrigin::Mobj(actor), sfx::SKEPCH);
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_add(16 * FRACUNIT);
        let mo = self.spawn_missile(actor, Some(t), mt::REVENANT_MISSILE);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_sub(16 * FRACUNIT);
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, momx, momy) = {
            let m = &self.mobjs[actor];
            (m.x, m.y, m.z, m.momx, m.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, mt::SMOKE);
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
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let exact = point_to_angle2(self.mobjs[actor].x, self.mobjs[actor].y, dx, dy);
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
        let an = fine(m.angle);
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 {
            dist = 1;
        }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(m.z) / dist;
        if slope < m.momz {
            m.momz -= FRACUNIT / 8;
        } else {
            m.momz += FRACUNIT / 8;
        }
    }

    fn turn_missile(&mut self, mo: MobjId, delta: u32, add: bool) {
        let m = &mut self.mobjs[mo];
        m.angle = if add { m.angle.wrapping_add(delta) } else { m.angle.wrapping_sub(delta) };
        let an = fine(m.angle);
        let speed = self.info.mobjinfo[m.type_].speed;
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    fn a_fat_attack(&mut self, actor: MobjId, volley: i32) {
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        match volley {
            1 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD, true);
            }
            2 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD * 2, false);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD / 2, false);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD / 2, true);
            }
        }
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR {
            let speed = self.info.mobjinfo[self.mobjs[actor].type_].speed;
            self.viletryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let ox = self.lvl.bmaporgx;
            let oy = self.lvl.bmaporgy;
            let xl = (self.viletryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let xh = (self.viletryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yl = (self.viletryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yh = (self.viletryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            self.vileobj = Some(actor);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, pit_vile_check) {
                        let corpse = self.corpsehit.unwrap();
                        let temp = self.mobjs[actor].target;
                        self.mobjs[actor].target = Some(corpse);
                        self.a_face_target(actor);
                        self.mobjs[actor].target = temp;
                        self.set_mobj_state(actor, crate::tables::st::ARCH_VILE_HEAL_1);
                        self.start_sound(SoundOrigin::Mobj(corpse), sfx::SLOP);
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

    fn a_vile_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let t = self.mobjs[actor].target.unwrap_or(t);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, mt::ARCH_VILE_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_fire(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].tracer else { return };
        let Some(vile) = self.mobjs[actor].target else { return };
        if !self.check_sight(vile, dest) {
            return;
        }
        let an = fine(self.mobjs[dest].angle);
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        self.unset_thing_position(actor);
        {
            let m = &mut self.mobjs[actor];
            m.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
            m.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
            m.z = dz;
        }
        self.set_thing_position(actor);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let t = self.mobjs[actor].target.unwrap_or(t);
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound(SoundOrigin::Mobj(actor), sfx::BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.mobjinfo[self.mobjs[t].type_].mass;
        self.mobjs[t].momz = if mass != 0 { (1000 * FRACUNIT) / mass } else { 0 };
        let an = fine(self.mobjs[actor].angle);
        let Some(fire) = self.mobjs[actor].tracer else { return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.mobjs[fire].y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    pub fn a_skull_attack(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let s = self.info.mobjinfo[self.mobjs[actor].type_].attacksound;
        self.start_sound(SoundOrigin::Mobj(actor), s);
        self.a_face_target(actor);
        let an = fine(self.mobjs[actor].angle);
        let (dx, dy, dz, dh) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z, self.mobjs[dest].height);
        let m = &mut self.mobjs[actor];
        m.momx = fixed_mul(SKULLSPEED, finecosine(an));
        m.momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        m.momz = (dz.wrapping_add(dh >> 1).wrapping_sub(m.z)) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for th in self.thinkers.iter() {
            if let Thinker::Mobj(m) = th {
                if self.mobjs[*m].type_ == mt::LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info.mobjinfo[self.mobjs[actor].type_].radius + self.info.mobjinfo[mt::LOST_SOUL].radius) / 2;
        let x = self.mobjs[actor].x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = self.mobjs[actor].y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = self.mobjs[actor].z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, mt::LOST_SOUL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: MobjId) {
        let t = self.mobjs[actor].type_;
        let ds = self.info.mobjinfo[t].deathsound;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + self.rng.p_random() % 3,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + self.rng.p_random() % 2,
            s => s,
        };
        if t == mt::SPIDER_MASTERMIND || t == mt::CYBERDEMON {
            self.start_sound(SoundOrigin::None, sound);
        } else {
            self.start_sound(SoundOrigin::Mobj(actor), sound);
        }
    }

    fn others_alive(&self, mo: MobjId) -> bool {
        let t = self.mobjs[mo].type_;
        for th in self.thinkers.iter() {
            if let Thinker::Mobj(m) = th {
                let m = *m;
                if m != mo && self.mobjs[m].type_ == t && self.mobjs[m].health > 0 {
                    return true;
                }
            }
        }
        false
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let t = self.mobjs[mo].type_;
        if self.is_commercial() {
            if self.gamemap != 7 {
                return;
            }
            if t != mt::MANCUBUS && t != mt::ARACHNOTRON {
                return;
            }
        } else if self.version >= Version::Ultimate {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || t != mt::BARON {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || t != mt::CYBERDEMON {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || t != mt::SPIDER_MASTERMIND {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if t != mt::CYBERDEMON {
                            return;
                        }
                    }
                    8 => {
                        if t != mt::SPIDER_MASTERMIND {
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
            if t == mt::BARON && self.gameepisode != 1 {
                return;
            }
        }
        let mut alive = false;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].health > 0 {
                alive = true;
                break;
            }
        }
        if !alive {
            return;
        }
        if self.others_alive(mo) {
            return;
        }
        if self.is_commercial() {
            if self.gamemap == 7 {
                if t == mt::MANCUBUS {
                    self.ev_do_floor_tag(666, 1);
                    return;
                }
                if t == mt::ARACHNOTRON {
                    self.ev_do_floor_tag(667, 5);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, 1);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, 6);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, 1);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, mo: MobjId) {
        self.mobjs[mo].flags &= !MF_SOLID;
        if self.others_alive(mo) {
            return;
        }
        self.ev_do_door_tag(666, 3);
    }

    fn a_brain_awake(&mut self, _mo: MobjId) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for i in 0..self.thinkers.len() {
            if let Thinker::Mobj(m) = self.thinkers[i] {
                if self.mobjs[m].type_ == mt::CUBE_TARGET {
                    self.braintargets.push(m);
                }
            }
        }
        self.start_sound(SoundOrigin::None, sfx::BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.rng.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        self.mobjs[th].momz = self.rng.p_random() * 512;
        self.set_mobj_state(th, crate::tables::st::ICON_EXPLOSION_1);
        let r = self.rng.p_random() & 7;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
    }

    fn a_brain_scream(&mut self, mo: MobjId) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(SoundOrigin::None, sfx::BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: MobjId) {
        let d = self.rng.p_subrandom();
        let x = self.mobjs[mo].x.wrapping_add(d.wrapping_mul(2048));
        let y = self.mobjs[mo].y;
        self.brain_explosion(x, y);
    }

    fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), mt::SPAWN_CUBE);
        self.mobjs[newmobj].target = Some(targ);
        let momy = self.mobjs[newmobj].momy;
        let tics = self.info.states[self.mobjs[newmobj].state as usize].tics;
        let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y);
        self.mobjs[newmobj].reactiontime = if momy != 0 && tics != 0 { (dy / momy) / tics } else { 0 };
        self.start_sound(SoundOrigin::None, sfx::BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: MobjId) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 {
            return;
        }
        let (tx, ty, tz) = match self.mobjs[mo].target {
            Some(t) => (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z),
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty, tz, mt::SPAWN_FIRE);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let r = self.rng.p_random();
        let ty_ = if r < 50 {
            mt::IMP
        } else if r < 90 {
            mt::DEMON
        } else if r < 120 {
            mt::SPECTRE
        } else if r < 130 {
            mt::PAIN_ELEMENTAL
        } else if r < 160 {
            mt::CACODEMON
        } else if r < 162 {
            mt::ARCH_VILE
        } else if r < 172 {
            mt::REVENANT
        } else if r < 192 {
            mt::ARACHNOTRON
        } else if r < 222 {
            mt::MANCUBUS
        } else if r < 246 {
            mt::HELL_KNIGHT
        } else {
            mt::BARON
        };
        let newmobj = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(newmobj, true) {
            let ss = self.info.mobjinfo[ty_].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }
}

fn pit_vile_check(g: &mut Game, thing: MobjId) -> bool {
    let m = &g.mobjs[thing];
    if m.flags & MF_CORPSE == 0 {
        return true;
    }
    if m.tics != -1 {
        return true;
    }
    let info = g.info.mobjinfo[m.type_];
    if info.raisestate == 0 {
        return true;
    }
    let maxdist = info.radius + g.info.mobjinfo[mt::ARCH_VILE].radius;
    if (m.x.wrapping_sub(g.viletryx)).wrapping_abs() > maxdist || (m.y.wrapping_sub(g.viletryy)).wrapping_abs() > maxdist {
        return true;
    }
    g.corpsehit = Some(thing);
    {
        let c = &mut g.mobjs[thing];
        c.momx = 0;
        c.momy = 0;
        c.height = c.height.wrapping_shl(2);
    }
    let (x, y) = (g.mobjs[thing].x, g.mobjs[thing].y);
    let check = g.check_position(thing, x, y);
    g.mobjs[thing].height >>= 2;
    if !check {
        return true;
    }
    false
}
