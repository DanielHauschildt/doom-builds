//! Monster behaviour (spec/06). Function names follow the action names of states.json.
use crate::fixed::*;
use crate::game::*;
use crate::mobj::*;
use crate::sound::Origin;
use crate::spec::{DoorType, FloorType};
use crate::tables::*;

const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const FATSPREAD: u32 = ANG90 / 8;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    pub fn mobj_action(&mut self, mo: Mo, a: Action) {
        use Action::*;
        match a {
            A_Look => self.a_look(mo),
            A_Chase => self.a_chase(mo),
            A_Hoof => self.sound_chase(mo, SFX_HOOF),
            A_Metal => self.sound_chase(mo, SFX_METAL),
            A_BabyMetal => self.sound_chase(mo, SFX_BSPWLK),
            A_FaceTarget => self.a_face_target(mo),
            A_PosAttack => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    let an = self.mobjs[mo].angle;
                    let slope = self.p_aim_line_attack(mo, an, MISSILERANGE);
                    self.sound_mo(mo, SFX_PISTOL);
                    self.monster_bullet(mo, an, slope);
                }
            }
            A_SPosAttack => self.shotgun_attack(mo, 3),
            A_CPosAttack => self.shotgun_attack(mo, 1),
            A_CPosRefire => self.a_refire_check(mo, 40),
            A_SpidRefire => self.a_refire_check(mo, 10),
            A_TroopAttack => self.claw_or_missile(mo, true, Some((SFX_CLAW, 8, 3)), MT_TROOPSHOT),
            A_SargAttack => self.a_sarg_attack(mo),
            A_HeadAttack => self.claw_or_missile(mo, true, Some((SFX_NONE, 6, 10)), MT_HEADSHOT),
            A_BruisAttack => self.claw_or_missile(mo, false, Some((SFX_CLAW, 8, 10)), MT_BRUISERSHOT),
            A_CyberAttack => self.claw_or_missile(mo, true, Option::None, MT_ROCKET),
            A_BspiAttack => self.claw_or_missile(mo, true, Option::None, MT_ARACHPLAZ),
            A_SkelWhoosh => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    self.sound_mo(mo, SFX_SKESWG);
                }
            }
            A_SkelFist => {
                if let Some(t) = self.mobjs[mo].target {
                    self.a_face_target(mo);
                    if self.p_check_melee_range(mo) {
                        let damage = (self.p_random() % 10 + 1) * 6;
                        self.sound_mo(mo, SFX_SKEPCH);
                        self.p_damage_mobj(t, Some(mo), Some(mo), damage);
                    }
                }
            }
            A_SkelMissile => self.a_skel_missile(mo),
            A_Tracer => self.a_tracer(mo),
            A_FatRaise => {
                self.a_face_target(mo);
                self.sound_mo(mo, SFX_MANATK);
            }
            A_FatAttack1 => self.fat_volley(mo, FATSPREAD, 0, FATSPREAD),
            A_FatAttack2 => self.fat_volley(mo, FATSPREAD.wrapping_neg(), 0, (FATSPREAD * 2).wrapping_neg()),
            A_FatAttack3 => self.fat_volley(mo, 0, (FATSPREAD / 2).wrapping_neg(), FATSPREAD / 2),
            A_VileChase => self.a_vile_chase(mo),
            A_VileStart => self.sound_mo(mo, SFX_VILATK),
            A_VileTarget => self.a_vile_target(mo),
            A_VileAttack => self.a_vile_attack(mo),
            A_Fire => self.a_fire(mo),
            A_FireCrackle => {
                self.sound_mo(mo, SFX_FLAME);
                self.a_fire(mo);
            }
            A_StartFire => {
                self.sound_mo(mo, SFX_FLAMST);
                self.a_fire(mo);
            }
            A_SkullAttack => self.a_skull_attack(mo),
            A_PainAttack => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    let an = self.mobjs[mo].angle;
                    self.a_pain_shoot_skull(mo, an);
                }
            }
            A_PainDie => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let an = self.mobjs[mo].angle;
                for d in [ANG90, ANG180, ANG270] {
                    self.a_pain_shoot_skull(mo, an.wrapping_add(d));
                }
            }
            A_Pain => {
                let s = self.info[self.mobjs[mo].typ as usize].painsound;
                if s != 0 {
                    self.sound_mo(mo, s);
                }
            }
            A_Fall => self.mobjs[mo].flags &= !MF_SOLID,
            A_Scream => self.a_scream(mo),
            A_XScream => self.sound_mo(mo, SFX_SLOP),
            A_PlayerScream => {
                let hi = self.commercial() && self.mobjs[mo].health < -50;
                self.sound_mo(mo, if hi { SFX_PDIEHI } else { SFX_PLDETH });
            }
            A_Explode => {
                let t = self.mobjs[mo].target;
                self.p_radius_attack(mo, t, 128);
            }
            A_BossDeath => self.a_boss_death(mo),
            A_KeenDie => self.a_keen_die(mo),
            A_BrainAwake => {
                self.braintargets = self.live_mobjs().filter(|&m| self.mobjs[m].typ == MT_BOSSTARGET).collect();
                self.braintargeton = 0;
                self.s_start_sound(Origin::None, SFX_BOSSIT);
            }
            A_BrainPain => self.s_start_sound(Origin::None, SFX_BOSPN),
            A_BrainScream => self.a_brain_scream(mo),
            A_BrainDie => self.g_exit_level(),
            A_BrainExplode => {
                let x = self.mobjs[mo].x + self.p_subrandom() * 2048;
                let y = self.mobjs[mo].y;
                self.brain_explosion(x, y);
            }
            A_BrainSpit => self.a_brain_spit(mo),
            A_SpawnFly => self.a_spawn_fly(mo),
            A_SpawnSound => {
                self.sound_mo(mo, SFX_BOSCUB);
                self.a_spawn_fly(mo);
            }
            A_BFGSpray => self.a_bfg_spray(mo),
            // Player weapon actions never appear in mobj states.
            _ => {}
        }
    }

    pub fn live_mobjs(&self) -> impl Iterator<Item = Mo> + '_ {
        self.thinkers.iter().filter_map(|t| match *t {
            Thinker::Mobj(m) if !self.mobjs[m].removed => Some(m),
            _ => None,
        })
    }

    // ------------------------------------------------------------ noise
    pub fn p_noise_alert(&mut self, target: Mo, emitter: Mo) {
        self.validcount += 1;
        self.recursive_sound(self.mo_sector(emitter), 0, target);
    }
    fn recursive_sound(&mut self, s: usize, blocks: i32, target: Mo) {
        let sec = &mut self.sectors[s];
        if sec.validcount == self.validcount && sec.soundtraversed <= blocks + 1 {
            return;
        }
        sec.validcount = self.validcount;
        sec.soundtraversed = blocks + 1;
        sec.soundtarget = Some(target);
        let (first, n) = (sec.firstline, sec.linecount);
        for i in first..first + n {
            let l = self.sec_lines[i];
            let flags = self.lines[l].flags;
            if flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.p_line_opening(l);
            if self.tm.openrange <= 0 {
                continue;
            }
            let (f, b) = (self.lines[l].front.unwrap(), self.lines[l].back.unwrap());
            let other = if f == s { b } else { f };
            if flags & ML_SOUNDBLOCK != 0 {
                if blocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, blocks, target);
            }
        }
    }

    // ------------------------------------------------------------ checks
    fn dist_to(&self, a: Mo, b: Mo) -> i32 {
        aprox_distance(self.mobjs[b].x - self.mobjs[a].x, self.mobjs[b].y - self.mobjs[a].y)
    }
    fn angle_to(&self, a: Mo, b: Mo) -> u32 {
        point_to_angle(self.mobjs[a].x, self.mobjs[a].y, self.mobjs[b].x, self.mobjs[b].y)
    }
    fn p_check_melee_range(&mut self, mo: Mo) -> bool {
        let Some(t) = self.mobjs[mo].target else { return false };
        let range = if self.version < Version::V15 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.info[self.mobjs[t].typ as usize].radius
        };
        self.dist_to(mo, t) < range && self.p_check_sight(mo, t)
    }
    fn p_check_missile_range(&mut self, mo: Mo) -> bool {
        let t = self.mobjs[mo].target.unwrap();
        if !self.p_check_sight(mo, t) {
            return false;
        }
        let m = &mut self.mobjs[mo];
        if m.flags & MF_JUSTHIT != 0 {
            m.flags &= !MF_JUSTHIT;
            return true;
        }
        if m.reactiontime != 0 {
            return false;
        }
        let typ = m.typ;
        let mut dist = self.dist_to(mo, t) - 64 * FRACUNIT;
        if self.info[typ as usize].meleestate == 0 {
            dist -= 128 * FRACUNIT;
        }
        dist >>= 16;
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
        dist = dist.min(if typ == MT_CYBORG { 160 } else { 200 });
        self.p_random() >= dist
    }

    // ------------------------------------------------------------ walking
    fn p_move(&mut self, mo: Mo) -> bool {
        let m = &self.mobjs[mo];
        if m.movedir == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&m.movedir) {
            fatal("Weird actor->movedir!");
        }
        let (speed, d) = (self.info[m.typ as usize].speed, m.movedir as usize);
        let (x, y) = (m.x + speed * XSPEED[d], m.y + speed * YSPEED[d]);
        if self.p_try_move(mo, x, y) {
            let m = &mut self.mobjs[mo];
            m.flags &= !MF_INFLOAT;
            if m.flags & MF_FLOAT == 0 {
                m.z = m.floorz;
            }
            return true;
        }
        let m = &mut self.mobjs[mo];
        if m.flags & MF_FLOAT != 0 && self.tm.floatok {
            if m.z < self.tm.floorz {
                m.z += 4 * FRACUNIT;
            } else {
                m.z -= 4 * FRACUNIT;
            }
            m.flags |= MF_INFLOAT;
            return true;
        }
        if self.tm.numspechit == 0 {
            return false;
        }
        m.movedir = DI_NODIR;
        let mut good = false;
        loop {
            let old = self.tm.numspechit;
            self.tm.numspechit = old - 1;
            if old <= 0 {
                break;
            }
            let l = self.tm.spechit[old as usize - 1];
            if self.p_use_special_line(mo, l, 0) {
                good = true;
            }
        }
        good
    }
    fn p_try_walk(&mut self, mo: Mo, dir: i32) -> bool {
        self.mobjs[mo].movedir = dir;
        if !self.p_move(mo) {
            return false;
        }
        self.mobjs[mo].movecount = self.p_random() & 15;
        true
    }
    fn p_new_chase_dir(&mut self, mo: Mo) {
        let Some(t) = self.mobjs[mo].target else { fatal("P_NewChaseDir: called with no target") };
        let olddir = self.mobjs[mo].movedir;
        let back = OPPOSITE[olddir as usize];
        let dx = self.mobjs[t].x - self.mobjs[mo].x;
        let dy = self.mobjs[t].y - self.mobjs[mo].y;
        let wish = |d: i32, pos: i32, neg: i32| {
            if d > 10 * FRACUNIT {
                pos
            } else if d < -10 * FRACUNIT {
                neg
            } else {
                DI_NODIR
            }
        };
        let (mut a, mut b) = (wish(dx, 0, 4), wish(dy, 2, 6));
        if a != DI_NODIR && b != DI_NODIR {
            let diag = match (dy < 0, dx > 0) {
                (false, false) => 3,
                (false, true) => 1,
                (true, false) => 5,
                (true, true) => 7,
            };
            if diag != back && self.p_try_walk(mo, diag) {
                return;
            }
        }
        if self.p_random() > 200 || abs32(dy) > abs32(dx) {
            std::mem::swap(&mut a, &mut b);
        }
        for d in [a, b] {
            if d != DI_NODIR && d != back && self.p_try_walk(mo, d) {
                return;
            }
        }
        if olddir != DI_NODIR && self.p_try_walk(mo, olddir) {
            return;
        }
        let up = self.p_random() & 1 != 0;
        for i in 0..8 {
            let d = if up { i } else { 7 - i };
            if d != back && self.p_try_walk(mo, d) {
                return;
            }
        }
        if back != DI_NODIR && self.p_try_walk(mo, back) {
            return;
        }
        self.mobjs[mo].movedir = DI_NODIR;
    }
    fn p_look_for_players(&mut self, mo: Mo, allaround: bool) -> bool {
        let stop = (self.mobjs[mo].lastlook - 1) & 3;
        let mut c = 0;
        loop {
            let ll = self.mobjs[mo].lastlook;
            if self.playeringame[ll as usize] {
                if c == 2 || ll == stop {
                    return false;
                }
                c += 1;
                let pmo = self.players[ll as usize].mo.unwrap();
                if self.players[ll as usize].health > 0 && self.p_check_sight(mo, pmo) {
                    let behind = !allaround && {
                        let an = self.angle_to(mo, pmo).wrapping_sub(self.mobjs[mo].angle);
                        an > ANG90 && an < ANG270 && self.dist_to(mo, pmo) > MELEERANGE
                    };
                    if !behind {
                        self.mobjs[mo].target = Some(pmo);
                        return true;
                    }
                }
            }
            self.mobjs[mo].lastlook = (ll + 1) & 3;
        }
    }

    // ------------------------------------------------------------ look / chase
    fn a_look(&mut self, mo: Mo) {
        self.mobjs[mo].threshold = 0;
        let targ = self.sectors[self.mo_sector(mo)].soundtarget;
        let mut seen = false;
        if let Some(t) = targ {
            if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                self.mobjs[mo].target = Some(t);
                seen = self.mobjs[mo].flags & MF_AMBUSH == 0 || self.p_check_sight(mo, t);
            }
        }
        if !seen && !self.p_look_for_players(mo, false) {
            return;
        }
        let typ = self.mobjs[mo].typ;
        let info = self.info[typ as usize];
        if info.seesound != 0 {
            let s = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + self.p_random() % 3,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.p_random() % 2,
                s => s,
            };
            self.boss_sound(mo, s);
        }
        self.p_set_mobj_state(mo, info.seestate);
    }
    /// Spider mastermind and cyberdemon are heard everywhere.
    fn boss_sound(&mut self, mo: Mo, s: i32) {
        let typ = self.mobjs[mo].typ;
        let o = if typ == MT_SPIDER || typ == MT_CYBORG { Origin::None } else { Origin::Mobj(mo) };
        self.s_start_sound(o, s);
    }
    fn sound_chase(&mut self, mo: Mo, s: i32) {
        self.sound_mo(mo, s);
        self.a_chase(mo);
    }
    fn a_chase(&mut self, mo: Mo) {
        let fast = self.gameskill == SK_NIGHTMARE || self.fastparm;
        let target = self.mobjs[mo].target;
        let thealth = target.map_or(0, |t| self.mobjs[t].health);
        let keep = self.version > Version::V12;
        let m = &mut self.mobjs[mo];
        let info = self.info[m.typ as usize];
        if m.reactiontime != 0 {
            m.reactiontime -= 1;
        }
        if m.threshold != 0 {
            if keep && (target.is_none() || thealth <= 0) {
                m.threshold = 0;
            } else {
                m.threshold -= 1;
            }
        }
        if m.movedir < 8 {
            m.angle &= 7 << 29;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 {
                m.angle = m.angle.wrapping_sub(ANG45);
            } else if delta < 0 {
                m.angle = m.angle.wrapping_add(ANG45);
            }
        }
        let Some(t) = target.filter(|&t| self.mobjs[t].flags & MF_SHOOTABLE != 0) else {
            if !self.p_look_for_players(mo, true) {
                self.p_set_mobj_state(mo, info.spawnstate);
            }
            return;
        };
        let m = &mut self.mobjs[mo];
        if m.flags & MF_JUSTATTACKED != 0 {
            m.flags &= !MF_JUSTATTACKED;
            if !fast {
                self.p_new_chase_dir(mo);
            }
            return;
        }
        if info.meleestate != 0 && self.p_check_melee_range(mo) {
            if info.attacksound != 0 {
                self.sound_mo(mo, info.attacksound);
            }
            self.p_set_mobj_state(mo, info.meleestate);
            return;
        }
        if info.missilestate != 0 && (fast || self.mobjs[mo].movecount == 0) && self.p_check_missile_range(mo) {
            self.p_set_mobj_state(mo, info.missilestate);
            self.mobjs[mo].flags |= MF_JUSTATTACKED;
            return;
        }
        if self.netgame && self.mobjs[mo].threshold == 0 && !self.p_check_sight(mo, t) && self.p_look_for_players(mo, true) {
            return;
        }
        self.mobjs[mo].movecount -= 1;
        if self.mobjs[mo].movecount < 0 || !self.p_move(mo) {
            self.p_new_chase_dir(mo);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.sound_mo(mo, info.activesound);
        }
    }

    // ------------------------------------------------------------ attacks
    fn a_face_target(&mut self, mo: Mo) {
        let Some(t) = self.mobjs[mo].target else { return };
        self.mobjs[mo].flags &= !MF_AMBUSH;
        self.mobjs[mo].angle = self.angle_to(mo, t);
        if self.mobjs[t].flags & MF_SHADOW != 0 {
            let r = self.p_subrandom() << 21;
            let m = &mut self.mobjs[mo];
            m.angle = m.angle.wrapping_add(r as u32);
        }
    }
    fn monster_bullet(&mut self, mo: Mo, angle: u32, slope: i32) {
        let an = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = (self.p_random() % 5 + 1) * 3;
        self.p_line_attack(mo, an, MISSILERANGE, slope, damage);
    }
    fn shotgun_attack(&mut self, mo: Mo, n: i32) {
        if self.mobjs[mo].target.is_none() {
            return;
        }
        self.sound_mo(mo, SFX_SHOTGN);
        self.a_face_target(mo);
        let an = self.mobjs[mo].angle;
        let slope = self.p_aim_line_attack(mo, an, MISSILERANGE);
        for _ in 0..n {
            self.monster_bullet(mo, an, slope);
        }
    }
    fn a_refire_check(&mut self, mo: Mo, chance: i32) {
        self.a_face_target(mo);
        if self.p_random() < chance {
            return;
        }
        let keep = match self.mobjs[mo].target {
            Some(t) => self.mobjs[t].health > 0 && self.p_check_sight(mo, t),
            None => false,
        };
        if !keep {
            let s = self.info[self.mobjs[mo].typ as usize].seestate;
            self.p_set_mobj_state(mo, s);
        }
    }
    fn claw_or_missile(&mut self, mo: Mo, face: bool, claw: Option<(i32, i32, i32)>, missile: i32) {
        let Some(t) = self.mobjs[mo].target else { return };
        if face {
            self.a_face_target(mo);
        }
        if let Some((sound, sides, mult)) = claw {
            if self.p_check_melee_range(mo) {
                if sound != 0 {
                    self.sound_mo(mo, sound);
                }
                let damage = (self.p_random() % sides + 1) * mult;
                self.p_damage_mobj(t, Some(mo), Some(mo), damage);
                return;
            }
        }
        self.p_spawn_missile(mo, Some(t), missile);
    }
    fn a_sarg_attack(&mut self, mo: Mo) {
        let Some(t) = self.mobjs[mo].target else { return };
        self.a_face_target(mo);
        if self.version >= Version::V15 && !self.p_check_melee_range(mo) {
            return;
        }
        let damage = (self.p_random() % 10 + 1) * 4;
        if self.version <= Version::V12 {
            let an = self.mobjs[mo].angle;
            self.p_line_attack(mo, an, MELEERANGE, 0, damage);
        } else {
            self.p_damage_mobj(t, Some(mo), Some(mo), damage);
        }
    }
    fn a_skel_missile(&mut self, mo: Mo) {
        let Some(t) = self.mobjs[mo].target else { return };
        self.a_face_target(mo);
        self.mobjs[mo].z += 16 * FRACUNIT;
        let th = self.p_spawn_missile(mo, Some(t), MT_TRACER);
        self.mobjs[mo].z -= 16 * FRACUNIT;
        let m = &mut self.mobjs[th];
        m.x += m.momx;
        m.y += m.momy;
        m.tracer = Some(t);
    }
    fn a_tracer(&mut self, mo: Mo) {
        const TRACEANGLE: u32 = 0x0c00_0000;
        if self.gametic & 3 != 0 {
            return;
        }
        let m = &self.mobjs[mo];
        let (x, y, z, momx, momy) = (m.x, m.y, m.z, m.momx, m.momy);
        self.p_spawn_puff(x, y, z);
        let th = self.p_spawn_mobj(x - momx, y - momy, z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        self.shorten_tics(th, 3);
        let Some(d) = self.mobjs[mo].tracer.filter(|&d| self.mobjs[d].health > 0) else { return };
        let exact = self.angle_to(mo, d);
        let dist = self.dist_to(mo, d);
        let dz = self.mobjs[d].z;
        let m = &mut self.mobjs[mo];
        if exact != m.angle {
            if exact.wrapping_sub(m.angle) > ANG180 {
                m.angle = m.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(m.angle) < ANG180 {
                    m.angle = exact;
                }
            } else {
                m.angle = m.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(m.angle) > ANG180 {
                    m.angle = exact;
                }
            }
        }
        let speed = self.info[m.typ as usize].speed;
        m.momx = fixed_mul(speed, cos(m.angle));
        m.momy = fixed_mul(speed, sin(m.angle));
        let dist = (dist / speed).max(1);
        let slope = (dz + 40 * FRACUNIT - m.z) / dist;
        if slope < m.momz {
            m.momz -= FRACUNIT / 8;
        } else {
            m.momz += FRACUNIT / 8;
        }
    }
    /// turn: added to the monster's own angle; a1/a2: turns of the two shots (0 = straight).
    fn fat_volley(&mut self, mo: Mo, turn: u32, a1: u32, a2: u32) {
        self.a_face_target(mo);
        let m = &mut self.mobjs[mo];
        m.angle = m.angle.wrapping_add(turn);
        let t = m.target;
        for a in [a1, a2] {
            let th = self.p_spawn_missile(mo, t, MT_FATSHOT);
            if a != 0 {
                let m = &mut self.mobjs[th];
                let speed = self.info[m.typ as usize].speed;
                m.angle = m.angle.wrapping_add(a);
                m.momx = fixed_mul(speed, cos(m.angle));
                m.momy = fixed_mul(speed, sin(m.angle));
            }
        }
    }

    // ------------------------------------------------------------ arch-vile
    fn pit_vile_check(&mut self, th: Mo) -> bool {
        let m = &self.mobjs[th];
        if m.flags & MF_CORPSE == 0 || m.tics != -1 {
            return true;
        }
        let info = self.info[m.typ as usize];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius + self.info[MT_VILE as usize].radius;
        let (tx, ty, _) = self.corpse_try;
        if abs32(m.x - tx) > maxdist || abs32(m.y - ty) > maxdist {
            return true;
        }
        self.corpsehit = Some(th);
        let m = &mut self.mobjs[th];
        m.momx = 0;
        m.momy = 0;
        m.height <<= 2;
        let (x, y) = (m.x, m.y);
        let check = self.p_check_position(th, x, y);
        self.mobjs[th].height >>= 2;
        !check
    }
    fn a_vile_chase(&mut self, mo: Mo) {
        let m = &self.mobjs[mo];
        if m.movedir != DI_NODIR {
            let sp = self.info[m.typ as usize].speed;
            let (x, y) = (m.x + sp * XSPEED[m.movedir as usize], m.y + sp * YSPEED[m.movedir as usize]);
            self.corpse_try = (x, y, 0);
            const R: i32 = 64 * FRACUNIT;
            let (ox, oy) = (self.bmaporgx, self.bmaporgy);
            for bx in (x - ox - R) >> 23..=(x - ox + R) >> 23 {
                for by in (y - oy - R) >> 23..=(y - oy + R) >> 23 {
                    if self.p_block_things_iterator(bx, by, Self::pit_vile_check) {
                        continue;
                    }
                    let c = self.corpsehit.unwrap();
                    let temp = self.mobjs[mo].target;
                    self.mobjs[mo].target = Some(c);
                    self.a_face_target(mo);
                    self.mobjs[mo].target = temp;
                    self.p_set_mobj_state(mo, S_VILE_HEAL1);
                    self.sound_mo(c, SFX_SLOP);
                    let info = self.info[self.mobjs[c].typ as usize];
                    self.p_set_mobj_state(c, info.raisestate);
                    let m = &mut self.mobjs[c];
                    m.height <<= 2;
                    m.flags = info.flags;
                    m.health = info.spawnhealth;
                    m.target = None;
                    return;
                }
            }
        }
        self.a_chase(mo);
    }
    fn a_fire(&mut self, mo: Mo) {
        let Some(d) = self.mobjs[mo].tracer else { return };
        if let Some(v) = self.mobjs[mo].target {
            if !self.p_check_sight(v, d) {
                return;
            }
        }
        let m = &self.mobjs[d];
        let an = m.angle;
        let (x, y, z) = (m.x + fixed_mul(24 * FRACUNIT, cos(an)), m.y + fixed_mul(24 * FRACUNIT, sin(an)), m.z);
        self.p_unset_thing_position(mo);
        let m = &mut self.mobjs[mo];
        m.x = x;
        m.y = y;
        m.z = z;
        self.p_set_thing_position(mo);
    }
    fn a_vile_target(&mut self, mo: Mo) {
        let Some(t) = self.mobjs[mo].target else { return };
        self.a_face_target(mo);
        let (x, z) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.p_spawn_mobj(x, x, z, MT_FIRE);
        self.mobjs[mo].tracer = Some(fog);
        self.mobjs[fog].target = Some(mo);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }
    fn a_vile_attack(&mut self, mo: Mo) {
        let Some(t) = self.mobjs[mo].target else { return };
        self.a_face_target(mo);
        if !self.p_check_sight(mo, t) {
            return;
        }
        self.sound_mo(mo, SFX_BAREXP);
        self.p_damage_mobj(t, Some(mo), Some(mo), 20);
        self.mobjs[t].momz = 1000 * FRACUNIT / self.info[self.mobjs[t].typ as usize].mass;
        let an = self.mobjs[mo].angle;
        let Some(fire) = self.mobjs[mo].tracer else { return };
        let (x, y) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = x - fixed_mul(24 * FRACUNIT, cos(an));
        self.mobjs[fire].y = y - fixed_mul(24 * FRACUNIT, sin(an));
        self.p_radius_attack(fire, Some(mo), 70);
    }

    // ------------------------------------------------------------ skulls
    fn a_skull_attack(&mut self, mo: Mo) {
        let Some(t) = self.mobjs[mo].target else { return };
        self.mobjs[mo].flags |= MF_SKULLFLY;
        let s = self.info[self.mobjs[mo].typ as usize].attacksound;
        if s != 0 {
            self.sound_mo(mo, s);
        }
        self.a_face_target(mo);
        let dist = (self.dist_to(mo, t) / SKULLSPEED).max(1);
        let mid = self.mobjs[t].z + (self.mobjs[t].height >> 1);
        let m = &mut self.mobjs[mo];
        m.momx = fixed_mul(SKULLSPEED, cos(m.angle));
        m.momy = fixed_mul(SKULLSPEED, sin(m.angle));
        m.momz = (mid - m.z) / dist;
    }
    fn a_pain_shoot_skull(&mut self, mo: Mo, angle: u32) {
        if self.live_mobjs().filter(|&m| self.mobjs[m].typ == MT_SKULL).count() > 20 {
            return;
        }
        let m = &self.mobjs[mo];
        let prestep =
            4 * FRACUNIT + 3 * (self.info[m.typ as usize].radius + self.info[MT_SKULL as usize].radius) / 2;
        let (x, y, z) = (m.x + fixed_mul(prestep, cos(angle)), m.y + fixed_mul(prestep, sin(angle)), m.z + 8 * FRACUNIT);
        let n = self.p_spawn_mobj(x, y, z, MT_SKULL);
        if !self.p_try_move(n, x, y) {
            self.p_damage_mobj(n, Some(mo), Some(mo), 10000);
            return;
        }
        self.mobjs[n].target = self.mobjs[mo].target;
        self.a_skull_attack(n);
    }

    // ------------------------------------------------------------ death
    fn a_scream(&mut self, mo: Mo) {
        let s = match self.info[self.mobjs[mo].typ as usize].deathsound {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + self.p_random() % 3,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.p_random() % 2,
            s => s,
        };
        self.boss_sound(mo, s);
    }
    fn others_alive(&self, mo: Mo) -> bool {
        let typ = self.mobjs[mo].typ;
        self.live_mobjs().any(|m| m != mo && self.mobjs[m].typ == typ && self.mobjs[m].health > 0)
    }
    fn a_boss_death(&mut self, mo: Mo) {
        let typ = self.mobjs[mo].typ;
        let (ep, map) = (self.gameepisode, self.gamemap);
        if self.commercial() {
            if map != 7 || (typ != MT_FATSO && typ != MT_BABY) {
                return;
            }
        } else if self.version >= Version::Ultimate {
            let ok = match ep {
                1 => map == 8 && typ == MT_BRUISER,
                2 => map == 8 && typ == MT_CYBORG,
                3 => map == 8 && typ == MT_SPIDER,
                4 => (map == 6 && typ == MT_CYBORG) || (map == 8 && typ == MT_SPIDER),
                _ => map == 8,
            };
            if !ok {
                return;
            }
        } else if map != 8 || (typ == MT_BRUISER && ep != 1) {
            return;
        }
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) || self.others_alive(mo) {
            return;
        }
        if self.commercial() {
            if typ == MT_FATSO {
                self.ev_do_floor_tag(666, None, FloorType::LowerFloorToLowest);
            } else {
                self.ev_do_floor_tag(667, None, FloorType::RaiseToTexture);
            }
            return;
        }
        match (ep, map) {
            (1, _) | (4, 8) => {
                self.ev_do_floor_tag(666, None, FloorType::LowerFloorToLowest);
            }
            (4, 6) => {
                self.ev_do_door_tag(666, DoorType::BlazeOpen);
            }
            _ => self.g_exit_level(),
        }
    }
    fn a_keen_die(&mut self, mo: Mo) {
        self.mobjs[mo].flags &= !MF_SOLID;
        if !self.others_alive(mo) {
            self.ev_do_door_tag(666, DoorType::Open);
        }
    }

    // ------------------------------------------------------------ icon of sin
    fn brain_explosion(&mut self, x: i32, y: i32) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.p_spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.p_set_mobj_state(th, S_BRAINEXPLODE1);
        self.shorten_tics(th, 7);
    }
    fn a_brain_scream(&mut self, mo: Mo) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx - 196 * FRACUNIT;
        while x < mx + 320 * FRACUNIT {
            self.brain_explosion(x, my - 320 * FRACUNIT);
            x += 8 * FRACUNIT;
        }
        self.s_start_sound(Origin::None, SFX_BOSDTH);
    }
    fn a_brain_spit(&mut self, mo: Mo) {
        self.brain_easy ^= 1;
        if self.gameskill <= SK_EASY && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let t = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.p_spawn_missile(mo, Some(t), MT_SPAWNSHOT);
        let dy = self.mobjs[t].y - self.mobjs[mo].y;
        let m = &mut self.mobjs[n];
        m.target = Some(t);
        let tics = self.states[m.state as usize].tics;
        m.reactiontime = if m.momy != 0 && tics != 0 { dy / m.momy / tics } else { 0 };
        self.s_start_sound(Origin::None, SFX_BOSPIT);
    }
    fn a_spawn_fly(&mut self, mo: Mo) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 {
            return;
        }
        let (x, y, z) = self.mobjs[mo].target.map_or((0, 0, 0), |t| (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z));
        let fog = self.p_spawn_mobj(x, y, z, MT_SPAWNFIRE);
        self.sound_mo(fog, SFX_TELEPT);
        let typ = match self.p_random() {
            ..=49 => MT_TROOP,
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
            let s = self.info[typ as usize].seestate;
            self.p_set_mobj_state(n, s);
        }
        let (nx, ny) = (self.mobjs[n].x, self.mobjs[n].y);
        self.p_teleport_move(n, nx, ny);
        self.p_remove_mobj(mo);
    }
}
