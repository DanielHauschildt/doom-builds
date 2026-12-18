//! Monster behavior and the actions of objects (chapter 06).
use super::types::*;
use super::Game;
use crate::data::*;
use crate::fixed::*;
use crate::level::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
const FATSPREAD: u32 = ANG90 / 8;
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const TRACEANGLE: u32 = 0x0c00_0000;

impl Game {
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let s = &self.level.sectors[sec];
        if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
            return;
        }
        let st = self.soundtarget;
        {
            let s = &mut self.level.sectors[sec];
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let n = self.level.sectors[sec].line_count;
        for k in 0..n {
            let li = self.level.sector_line(sec, k);
            let l = self.level.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            if l.sidenum[1] == -1 {
                continue;
            }
            let f = &self.level.sectors[l.frontsector.unwrap()];
            let b = &self.level.sectors[l.backsector.unwrap()];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let s0 = self.level.sides[l.sidenum[0] as u16 as usize].sector;
            let other = if s0 == sec { self.level.sides[l.sidenum[1] as u16 as usize].sector } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.soundtarget = target;
        self.validcount += 1;
        let sec = self.level.subsectors[self.mobjs[emitter as usize].subsector].sector;
        self.recursive_sound(sec, 0);
    }

    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let t = self.mobjs[actor as usize].target;
        if t == NOMOBJ {
            return false;
        }
        let (a, pl) = (&self.mobjs[actor as usize], &self.mobjs[t as usize]);
        let dist = approx_distance(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        let reach = if self.version == 1 { MELEERANGE } else { MELEERANGE - 20 * FRACUNIT + self.defs.mobjinfo[pl.type_].radius };
        if dist >= reach {
            return false;
        }
        self.check_sight(actor, t)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let t = self.mobjs[actor as usize].target;
        if !self.check_sight(actor, t) {
            return false;
        }
        if self.mobjs[actor as usize].flags & MF_JUST_HURT != 0 {
            self.mobjs[actor as usize].flags &= !MF_JUST_HURT;
            return true;
        }
        let a = &self.mobjs[actor as usize];
        if a.reactiontime != 0 {
            return false;
        }
        let tg = &self.mobjs[t as usize];
        let mut dist = approx_distance(a.x.wrapping_sub(tg.x), a.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.defs.mobjinfo[a.type_].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_ARCH_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == MT_REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND || ty == MT_LOST_SOUL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if ty == MT_CYBERDEMON && dist > 160 {
            dist = 160;
        }
        if self.p_random() < dist {
            return false;
        }
        true
    }

    fn p_move(&mut self, actor: MobjId) -> bool {
        let a = &self.mobjs[actor as usize];
        if a.movedir == DI_NODIR {
            return false;
        }
        if a.movedir as u32 >= 8 {
            crate::fatal("Weird actor->movedir!");
        }
        let speed = self.defs.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[a.movedir as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[a.movedir as usize]));
        if !self.try_move(actor, tryx, tryy) {
            let flags = self.mobjs[actor as usize].flags;
            if flags & MF_FLOATS != 0 && self.floatok {
                let tf = self.tmfloorz;
                let m = &mut self.mobjs[actor as usize];
                if m.z < tf {
                    m.z += 4 * FRACUNIT;
                } else {
                    m.z -= 4 * FRACUNIT;
                }
                m.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.numspechit <= 0 {
                return false;
            }
            self.mobjs[actor as usize].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mobjs[actor as usize].flags &= !MF_ADJUSTING_HEIGHT;
        }
        let m = &mut self.mobjs[actor as usize];
        if m.flags & MF_FLOATS == 0 {
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        let r = self.p_random() & 15;
        self.mobjs[actor as usize].movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let t = self.mobjs[actor as usize].target;
        if t == NOMOBJ {
            crate::fatal("P_NewChaseDir: called with no target");
        }
        let olddir = self.mobjs[actor as usize].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[t as usize].x.wrapping_sub(self.mobjs[actor as usize].x);
        let deltay = self.mobjs[t as usize].y.wrapping_sub(self.mobjs[actor as usize].y);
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
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.mobjs[actor as usize].movedir = DIAGS[idx];
            if DIAGS[idx] != turnaround && self.try_walk(actor) {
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
            self.mobjs[actor as usize].movedir = d1;
            if self.try_walk(actor) {
                return;
            }
        }
        if d2 != DI_NODIR {
            self.mobjs[actor as usize].movedir = d2;
            if self.try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor as usize].movedir = olddir;
            if self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mobjs[actor as usize].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mobjs[actor as usize].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[actor as usize].movedir = turnaround;
            if self.try_walk(actor) {
                return;
            }
        }
        self.mobjs[actor as usize].movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor as usize].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor as usize].lastlook as usize;
            if self.playeringame[ll] {
                let cc = c;
                c += 1;
                if cc == 2 || ll as i32 == stop {
                    return false;
                }
                let pmo = self.players[ll].mo;
                let ok = 'check: {
                    if self.players[ll].health <= 0 {
                        break 'check false;
                    }
                    if pmo == NOMOBJ || !self.check_sight(actor, pmo) {
                        break 'check false;
                    }
                    if !allaround {
                        let a = &self.mobjs[actor as usize];
                        let p = &self.mobjs[pmo as usize];
                        let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                        if an > ANG90 && an < ANG270 {
                            let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                            if dist > MELEERANGE {
                                break 'check false;
                            }
                        }
                    }
                    true
                };
                if ok {
                    self.mobjs[actor as usize].target = pmo;
                    return true;
                }
            }
            let m = &mut self.mobjs[actor as usize];
            m.lastlook = (m.lastlook + 1) & 3;
        }
    }

    fn face_target(&mut self, actor: MobjId) {
        let t = self.mobjs[actor as usize].target;
        if t == NOMOBJ {
            return;
        }
        self.mobjs[actor as usize].flags &= !MF_AMBUSH;
        let (tx, ty, tflags) = {
            let tg = &self.mobjs[t as usize];
            (tg.x, tg.y, tg.flags)
        };
        let a = &self.mobjs[actor as usize];
        let mut ang = point_to_angle2(a.x, a.y, tx, ty);
        if tflags & MF_SHADOWED != 0 {
            ang = ang.wrapping_add((self.p_subrandom() << 21) as u32);
        }
        self.mobjs[actor as usize].angle = ang;
    }

    fn sound_with_variants(&mut self, snd: i32) -> i32 {
        if snd >= SFX_POSIT1 && snd <= SFX_POSIT3 {
            SFX_POSIT1 + self.p_random() % 3
        } else if snd == SFX_BGSIT1 || snd == SFX_BGSIT2 {
            SFX_BGSIT1 + self.p_random() % 2
        } else {
            snd
        }
    }

    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor as usize].threshold = 0;
        let sec = self.level.subsectors[self.mobjs[actor as usize].subsector].sector;
        let targ = self.level.sectors[sec].soundtarget;
        let mut seen = false;
        if targ != NOMOBJ && self.mobjs[targ as usize].flags & MF_SHOOTABLE != 0 {
            self.mobjs[actor as usize].target = targ;
            if self.mobjs[actor as usize].flags & MF_AMBUSH != 0 {
                if self.check_sight(actor, targ) {
                    seen = true;
                }
            } else {
                seen = true;
            }
        }
        if !seen && !self.look_for_players(actor, false) {
            return;
        }
        let t = self.mobjs[actor as usize].type_;
        let info = self.defs.mobjinfo[t];
        if info.seesound != 0 {
            let sound = self.sound_with_variants(info.seesound);
            if t == MT_SPIDER_MASTERMIND || t == MT_CYBERDEMON {
                self.start_sound(SoundOrigin::None, sound);
            } else {
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    fn a_chase(&mut self, actor: MobjId) {
        {
            let a = &mut self.mobjs[actor as usize];
            if a.reactiontime != 0 {
                a.reactiontime -= 1;
            }
        }
        if self.mobjs[actor as usize].threshold != 0 {
            let t = self.mobjs[actor as usize].target;
            if self.version > 1 && (t == NOMOBJ || self.mobjs[t as usize].health <= 0) {
                self.mobjs[actor as usize].threshold = 0;
            } else {
                self.mobjs[actor as usize].threshold -= 1;
            }
        }
        {
            let a = &mut self.mobjs[actor as usize];
            if a.movedir < 8 {
                a.angle &= 7 << 29;
                let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
                if delta > 0 {
                    a.angle = a.angle.wrapping_sub(ANG90 / 2);
                } else if delta < 0 {
                    a.angle = a.angle.wrapping_add(ANG90 / 2);
                }
            }
        }
        let t = self.mobjs[actor as usize].target;
        let ty = self.mobjs[actor as usize].type_;
        let info = self.defs.mobjinfo[ty];
        if t == NOMOBJ || self.mobjs[t as usize].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        if self.mobjs[actor as usize].flags & MF_JUST_ATTACKED != 0 {
            self.mobjs[actor as usize].flags &= !MF_JUST_ATTACKED;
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
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.fastparm && self.mobjs[actor as usize].movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[actor as usize].flags |= MF_JUST_ATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor as usize].threshold == 0 {
            let t = self.mobjs[actor as usize].target;
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) {
                return;
            }
        }
        self.mobjs[actor as usize].movecount -= 1;
        if self.mobjs[actor as usize].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.start_sound(SoundOrigin::Mobj(actor), info.activesound);
        }
    }

    fn bullet_attack_monster(&mut self, actor: MobjId, bangle: Angle, slope: Fixed) {
        let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_bfg_spray(&mut self, mo: MobjId) {
        let target = self.mobjs[mo as usize].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo as usize].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(target, an, 16 * 64 * FRACUNIT);
            let lt = self.linetarget;
            if lt == NOMOBJ {
                continue;
            }
            let (x, y, z) = {
                let l = &self.mobjs[lt as usize];
                (l.x, l.y, l.z.wrapping_add(l.height >> 2))
            };
            self.spawn_mobj(x, y, z, MT_BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, target, target, damage);
        }
    }

    fn pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(id) = t {
                if self.mobjs[*id as usize].type_ == MT_LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let a = self.mobjs[actor as usize].clone();
        let prestep = 4 * FRACUNIT + 3 * (self.defs.mobjinfo[a.type_].radius + self.defs.mobjinfo[MT_LOST_SOUL].radius) / 2;
        let x = a.x.wrapping_add(fixed_mul(prestep, cos_ang(angle)));
        let y = a.y.wrapping_add(fixed_mul(prestep, sin_ang(angle)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let nm = self.spawn_mobj(x, y, z, MT_LOST_SOUL);
        let (nx, ny) = (self.mobjs[nm as usize].x, self.mobjs[nm as usize].y);
        if !self.try_move(nm, nx, ny) {
            self.damage_mobj(nm, actor, actor, 10000);
            return;
        }
        self.mobjs[nm as usize].target = self.mobjs[actor as usize].target;
        self.a_skull_attack(nm);
    }

    fn a_skull_attack(&mut self, actor: MobjId) {
        let dest = self.mobjs[actor as usize].target;
        if dest == NOMOBJ {
            return;
        }
        self.mobjs[actor as usize].flags |= MF_CHARGING;
        let snd = self.defs.mobjinfo[self.mobjs[actor as usize].type_].attacksound;
        self.start_sound(SoundOrigin::Mobj(actor), snd);
        self.face_target(actor);
        let d = self.mobjs[dest as usize].clone();
        let a = &mut self.mobjs[actor as usize];
        let an = a.angle;
        a.momx = fixed_mul(SKULLSPEED, cos_ang(an));
        a.momy = fixed_mul(SKULLSPEED, sin_ang(an));
        let mut dist = approx_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = d.z.wrapping_add(d.height >> 1).wrapping_sub(a.z) / dist;
    }

    fn a_fire(&mut self, actor: MobjId) {
        let dest = self.mobjs[actor as usize].tracer;
        if dest == NOMOBJ {
            return;
        }
        let vile = self.mobjs[actor as usize].target;
        if vile == NOMOBJ || !self.check_sight(vile, dest) {
            return;
        }
        let d = self.mobjs[dest as usize].clone();
        self.unset_thing_position(actor);
        {
            let a = &mut self.mobjs[actor as usize];
            a.x = d.x.wrapping_add(fixed_mul(24 * FRACUNIT, cos_ang(d.angle)));
            a.y = d.y.wrapping_add(fixed_mul(24 * FRACUNIT, sin_ang(d.angle)));
            a.z = d.z;
        }
        self.set_thing_position(actor);
    }

    fn fat_turn(&mut self, mo: MobjId, delta: i64) {
        let m = &mut self.mobjs[mo as usize];
        m.angle = (m.angle as i64 + delta) as u32;
        let speed = self.defs.mobjinfo[m.type_].speed;
        m.momx = fixed_mul(speed, cos_ang(m.angle));
        m.momy = fixed_mul(speed, sin_ang(m.angle));
    }

    fn boss_death(&mut self, mo: MobjId) {
        let ty = self.mobjs[mo as usize].type_;
        if self.commercial() {
            if self.gamemap != 7 {
                return;
            }
            if ty != MT_MANCUBUS && ty != MT_ARACHNOTRON {
                return;
            }
        } else if self.version >= 8 {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || ty != MT_BARON {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || ty != MT_CYBERDEMON {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || ty != MT_SPIDER_MASTERMIND {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if ty != MT_CYBERDEMON {
                            return;
                        }
                    }
                    8 => {
                        if ty != MT_SPIDER_MASTERMIND {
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
            if ty == MT_BARON && self.gameepisode != 1 {
                return;
            }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        for t in 0..self.thinkers.len() {
            if let Thinker::Mobj(id) = self.thinkers[t] {
                if id != mo && self.mobjs[id as usize].type_ == ty && self.mobjs[id as usize].health > 0 {
                    return;
                }
            }
        }
        if self.commercial() {
            if self.gamemap == 7 {
                if ty == MT_MANCUBUS {
                    self.ev_do_floor(666, None, FLOOR_LOWERTOLOWEST);
                    return;
                }
                if ty == MT_ARACHNOTRON {
                    self.ev_do_floor(667, None, FLOOR_RAISETOTEXTURE);
                    return;
                }
            }
        } else if self.version >= 8 {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor(666, None, FLOOR_LOWERTOLOWEST);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door(666, None, DOOR_BLAZEOPEN);
                        return;
                    }
                    8 => {
                        self.ev_do_floor(666, None, FLOOR_LOWERTOLOWEST);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        } else if self.gameepisode == 1 {
            self.ev_do_floor(666, None, FLOOR_LOWERTOLOWEST);
            return;
        }
        self.exit_level();
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        let r = self.p_random();
        self.mobjs[th as usize].momz = r * 512;
        self.set_mobj_state(th, S_ICON_EXPLOSION_1_799);
        let r = self.p_random() & 7;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    pub fn mobj_action(&mut self, action: Action, actor: MobjId) {
        use Action::*;
        match action {
            LookForATarget => self.a_look(actor),
            Chase => self.a_chase(actor),
            ChaseWithHoofStep => {
                self.start_sound(SoundOrigin::Mobj(actor), SFX_HOOF);
                self.a_chase(actor);
            }
            ChaseWithMetalStep => {
                self.start_sound(SoundOrigin::Mobj(actor), SFX_METAL);
                self.a_chase(actor);
            }
            ChaseWithArachnotronStep => {
                self.start_sound(SoundOrigin::Mobj(actor), SFX_BSPWLK);
                self.a_chase(actor);
            }
            FaceTarget => self.face_target(actor),
            ZombiemanShot => {
                if self.mobjs[actor as usize].target == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                let angle = self.mobjs[actor as usize].angle;
                let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
                self.start_sound(SoundOrigin::Mobj(actor), SFX_PISTOL);
                self.bullet_attack_monster(actor, angle, slope);
            }
            ShotgunGuyShot | ChaingunnerShot => {
                if self.mobjs[actor as usize].target == NOMOBJ {
                    return;
                }
                self.start_sound(SoundOrigin::Mobj(actor), SFX_SHOTGN);
                self.face_target(actor);
                let bangle = self.mobjs[actor as usize].angle;
                let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
                let n = if action == ShotgunGuyShot { 3 } else { 1 };
                for _ in 0..n {
                    self.bullet_attack_monster(actor, bangle, slope);
                }
            }
            ChaingunnerKeepsFiring | MastermindKeepsFiring => {
                self.face_target(actor);
                let lim = if action == ChaingunnerKeepsFiring { 40 } else { 10 };
                if self.p_random() < lim {
                    return;
                }
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ || self.mobjs[t as usize].health <= 0 || !self.check_sight(actor, t) {
                    let ss = self.defs.mobjinfo[self.mobjs[actor as usize].type_].seestate;
                    self.set_mobj_state(actor, ss);
                }
            }
            ArachnotronShot => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                self.spawn_missile(actor, t, MT_ARACHNOTRON_SHOT);
            }
            ImpAttack => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                if self.check_melee_range(actor) {
                    self.start_sound(SoundOrigin::Mobj(actor), SFX_CLAW);
                    let damage = (self.p_random() % 8 + 1) * 3;
                    self.damage_mobj(t, actor, actor, damage);
                    return;
                }
                self.spawn_missile(actor, t, MT_IMP_SHOT);
            }
            DemonBite => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                if self.check_melee_range(actor) {
                    let damage = ((self.p_random() % 10) + 1) * 4;
                    self.damage_mobj(t, actor, actor, damage);
                }
            }
            CacodemonAttack => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                if self.check_melee_range(actor) {
                    let damage = (self.p_random() % 6 + 1) * 10;
                    self.damage_mobj(t, actor, actor, damage);
                    return;
                }
                self.spawn_missile(actor, t, MT_CACODEMON_SHOT);
            }
            CyberdemonRocket => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                self.spawn_missile(actor, t, MT_ROCKET);
            }
            BaronAttack => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                if self.check_melee_range(actor) {
                    self.start_sound(SoundOrigin::Mobj(actor), SFX_CLAW);
                    let damage = (self.p_random() % 8 + 1) * 10;
                    self.damage_mobj(t, actor, actor, damage);
                    return;
                }
                self.spawn_missile(actor, t, MT_BARON_SHOT);
            }
            RevenantLaunch => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                self.mobjs[actor as usize].z += 16 * FRACUNIT;
                let mo = self.spawn_missile(actor, t, MT_REVENANT_MISSILE);
                self.mobjs[actor as usize].z -= 16 * FRACUNIT;
                let m = &mut self.mobjs[mo as usize];
                m.x = m.x.wrapping_add(m.momx);
                m.y = m.y.wrapping_add(m.momy);
                m.tracer = t;
            }
            Homing => {
                if self.gametic & 3 != 0 {
                    return;
                }
                let (x, y, z, momx, momy) = {
                    let a = &self.mobjs[actor as usize];
                    (a.x, a.y, a.z, a.momx, a.momy)
                };
                self.spawn_puff(x, y, z);
                let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, MT_SMOKE);
                self.mobjs[th as usize].momz = FRACUNIT;
                let r = self.p_random() & 3;
                {
                    let t = &mut self.mobjs[th as usize];
                    t.tics -= r;
                    if t.tics < 1 {
                        t.tics = 1;
                    }
                }
                let dest = self.mobjs[actor as usize].tracer;
                if dest == NOMOBJ || self.mobjs[dest as usize].health <= 0 {
                    return;
                }
                let d = self.mobjs[dest as usize].clone();
                let speed = self.defs.mobjinfo[self.mobjs[actor as usize].type_].speed;
                let a = &mut self.mobjs[actor as usize];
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
                a.momx = fixed_mul(speed, cos_ang(a.angle));
                a.momy = fixed_mul(speed, sin_ang(a.angle));
                let mut dist = approx_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
                dist /= speed;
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
            RevenantSwing => {
                if self.mobjs[actor as usize].target == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                self.start_sound(SoundOrigin::Mobj(actor), SFX_SKESWG);
            }
            RevenantPunch => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                if self.check_melee_range(actor) {
                    let damage = ((self.p_random() % 10) + 1) * 6;
                    self.start_sound(SoundOrigin::Mobj(actor), SFX_SKEPCH);
                    self.damage_mobj(t, actor, actor, damage);
                }
            }
            MancubusReady => {
                self.face_target(actor);
                self.start_sound(SoundOrigin::Mobj(actor), SFX_MANATK);
            }
            MancubusVolley1 | MancubusVolley2 | MancubusVolley3 => {
                self.face_target(actor);
                let t = self.mobjs[actor as usize].target;
                match action {
                    MancubusVolley1 => {
                        let m = &mut self.mobjs[actor as usize];
                        m.angle = m.angle.wrapping_add(FATSPREAD);
                        self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                        let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                        self.fat_turn(mo, FATSPREAD as i64);
                    }
                    MancubusVolley2 => {
                        let m = &mut self.mobjs[actor as usize];
                        m.angle = m.angle.wrapping_sub(FATSPREAD);
                        self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                        let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                        self.fat_turn(mo, -(FATSPREAD as i64) * 2);
                    }
                    _ => {
                        let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                        self.fat_turn(mo, -(FATSPREAD as i64) / 2);
                        let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                        self.fat_turn(mo, (FATSPREAD as i64) / 2);
                    }
                }
            }
            ArchVileChase => {
                let md = self.mobjs[actor as usize].movedir;
                if md != DI_NODIR {
                    let a = &self.mobjs[actor as usize];
                    let speed = self.defs.mobjinfo[a.type_].speed;
                    let tx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
                    let ty = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
                    if let Some(corpse) = self.vile_search(tx, ty) {
                        let temp = self.mobjs[actor as usize].target;
                        self.mobjs[actor as usize].target = corpse;
                        self.face_target(actor);
                        self.mobjs[actor as usize].target = temp;
                        self.set_mobj_state(actor, S_ARCH_VILE_HEAL_1_266);
                        self.start_sound(SoundOrigin::Mobj(corpse), SFX_SLOP);
                        let info = self.defs.mobjinfo[self.mobjs[corpse as usize].type_];
                        self.set_mobj_state(corpse, info.raisestate);
                        let c = &mut self.mobjs[corpse as usize];
                        c.height <<= 2;
                        c.flags = info.flags;
                        c.health = info.spawnhealth;
                        c.target = NOMOBJ;
                        return;
                    }
                }
                self.a_chase(actor);
            }
            ArchVileStart => self.start_sound(SoundOrigin::Mobj(actor), SFX_VILATK),
            FireStarts => {
                self.start_sound(SoundOrigin::Mobj(actor), SFX_FLAMST);
                self.a_fire(actor);
            }
            FireFollowsWithCrackle => {
                self.start_sound(SoundOrigin::Mobj(actor), SFX_FLAME);
                self.a_fire(actor);
            }
            FireFollows => self.a_fire(actor),
            ArchVileMark => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                let (tx, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].z);
                let fog = self.spawn_mobj(tx, tx, tz, MT_ARCH_VILE_FIRE);
                self.mobjs[actor as usize].tracer = fog;
                self.mobjs[fog as usize].target = actor;
                self.mobjs[fog as usize].tracer = t;
                self.a_fire(fog);
            }
            ArchVileBlast => {
                let t = self.mobjs[actor as usize].target;
                if t == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                if !self.check_sight(actor, t) {
                    return;
                }
                self.start_sound(SoundOrigin::Mobj(actor), SFX_BAREXP);
                self.damage_mobj(t, actor, actor, 20);
                let mass = self.defs.mobjinfo[self.mobjs[t as usize].type_].mass;
                self.mobjs[t as usize].momz = 1000 * FRACUNIT / mass;
                let an = self.mobjs[actor as usize].angle;
                let fire = self.mobjs[actor as usize].tracer;
                if fire == NOMOBJ {
                    return;
                }
                let (tx, ty) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
                {
                    let f = &mut self.mobjs[fire as usize];
                    f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, cos_ang(an)));
                    f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, sin_ang(an)));
                }
                self.radius_attack(fire, actor, 70);
            }
            LostSoulCharge => self.a_skull_attack(actor),
            PainElementalAttack => {
                if self.mobjs[actor as usize].target == NOMOBJ {
                    return;
                }
                self.face_target(actor);
                let an = self.mobjs[actor as usize].angle;
                self.pain_shoot_skull(actor, an);
            }
            PainElementalDeath => {
                self.mobjs[actor as usize].flags &= !MF_SOLID;
                let an = self.mobjs[actor as usize].angle;
                self.pain_shoot_skull(actor, an.wrapping_add(ANG90));
                self.pain_shoot_skull(actor, an.wrapping_add(ANG180));
                self.pain_shoot_skull(actor, an.wrapping_add(ANG270));
            }
            PainSound => {
                let s = self.defs.mobjinfo[self.mobjs[actor as usize].type_].painsound;
                if s != 0 {
                    self.start_sound(SoundOrigin::Mobj(actor), s);
                }
            }
            BecomePassable => self.mobjs[actor as usize].flags &= !MF_SOLID,
            DeathCry => {
                let t = self.mobjs[actor as usize].type_;
                let ds = self.defs.mobjinfo[t].deathsound;
                if ds == 0 {
                    return;
                }
                let sound = if (SFX_PODTH1..=SFX_PODTH3).contains(&ds) {
                    SFX_PODTH1 + self.p_random() % 3
                } else if ds == SFX_BGDTH1 || ds == SFX_BGDTH2 {
                    SFX_BGDTH1 + self.p_random() % 2
                } else {
                    ds
                };
                if t == MT_SPIDER_MASTERMIND || t == MT_CYBERDEMON {
                    self.start_sound(SoundOrigin::None, sound);
                } else {
                    self.start_sound(SoundOrigin::Mobj(actor), sound);
                }
            }
            GibSound => self.start_sound(SoundOrigin::Mobj(actor), SFX_SLOP),
            PlayerDeathCry => {
                let sound = if self.commercial() && self.mobjs[actor as usize].health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.start_sound(SoundOrigin::Mobj(actor), sound);
            }
            Explode => {
                let t = self.mobjs[actor as usize].target;
                self.radius_attack(actor, t, 128);
            }
            LastBoss => self.boss_death(actor),
            LastKeen => {
                self.mobjs[actor as usize].flags &= !MF_SOLID;
                let ty = self.mobjs[actor as usize].type_;
                for t in 0..self.thinkers.len() {
                    if let Thinker::Mobj(id) = self.thinkers[t] {
                        if id != actor && self.mobjs[id as usize].type_ == ty && self.mobjs[id as usize].health > 0 {
                            return;
                        }
                    }
                }
                self.ev_do_door(666, Option::None, DOOR_OPEN);
            }
            IconWakes => {
                self.braintargets.clear();
                self.braintargeton = 0;
                for t in 0..self.thinkers.len() {
                    if let Thinker::Mobj(id) = self.thinkers[t] {
                        if self.mobjs[id as usize].type_ == MT_CUBE_TARGET {
                            self.braintargets.push(id);
                        }
                    }
                }
                self.start_sound(SoundOrigin::None, SFX_BOSSIT);
            }
            IconPain => self.start_sound(SoundOrigin::None, SFX_BOSPN),
            IconDeathExplosions => {
                let (mx, my) = (self.mobjs[actor as usize].x, self.mobjs[actor as usize].y);
                let mut x = mx.wrapping_sub(196 * FRACUNIT);
                while x < mx.wrapping_add(320 * FRACUNIT) {
                    self.brain_explosion(x, my.wrapping_sub(320 * FRACUNIT));
                    x += FRACUNIT * 8;
                }
                self.start_sound(SoundOrigin::None, SFX_BOSDTH);
            }
            IconExplosionAgain => {
                let (mx, my) = (self.mobjs[actor as usize].x, self.mobjs[actor as usize].y);
                let x = mx.wrapping_add(self.p_subrandom() * 2048);
                self.brain_explosion(x, my);
            }
            IconEndsLevel => self.exit_level(),
            SpitCube => {
                self.brain_easy ^= true;
                if self.gameskill <= 1 && !self.brain_easy {
                    return;
                }
                if self.braintargets.is_empty() {
                    return;
                }
                let targ = self.braintargets[self.braintargeton];
                self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
                let nm = self.spawn_missile(actor, targ, MT_SPAWN_CUBE);
                self.mobjs[nm as usize].target = targ;
                let ty = self.mobjs[targ as usize].y.wrapping_sub(self.mobjs[actor as usize].y);
                let momy = self.mobjs[nm as usize].momy;
                let st = self.mobjs[nm as usize].state;
                let tics = self.defs.states[st as usize].tics;
                if momy != 0 && tics != 0 {
                    self.mobjs[nm as usize].reactiontime = (ty / momy) / tics;
                }
                self.start_sound(SoundOrigin::None, SFX_BOSPIT);
            }
            CubeFliesWithSound => {
                self.start_sound(SoundOrigin::Mobj(actor), SFX_BOSCUB);
                self.spawn_fly(actor);
            }
            CubeFlies => self.spawn_fly(actor),
            BFGRays => self.a_bfg_spray(actor),
            _ => {}
        }
    }

    fn spawn_fly(&mut self, mo: MobjId) {
        self.mobjs[mo as usize].reactiontime -= 1;
        if self.mobjs[mo as usize].reactiontime != 0 {
            return;
        }
        let targ = self.mobjs[mo as usize].target;
        let (tx, ty, tz) = if targ == NOMOBJ {
            (0, 0, 0)
        } else {
            let t = &self.mobjs[targ as usize];
            (t.x, t.y, t.z)
        };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWN_FIRE);
        self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
        let r = self.p_random();
        let ty_ = if r < 50 {
            MT_IMP
        } else if r < 90 {
            MT_DEMON
        } else if r < 120 {
            MT_SPECTRE
        } else if r < 130 {
            MT_PAIN_ELEMENTAL
        } else if r < 160 {
            MT_CACODEMON
        } else if r < 162 {
            MT_ARCH_VILE
        } else if r < 172 {
            MT_REVENANT
        } else if r < 192 {
            MT_ARACHNOTRON
        } else if r < 222 {
            MT_MANCUBUS
        } else if r < 246 {
            MT_HELL_KNIGHT
        } else {
            MT_BARON
        };
        let nm = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(nm, true) {
            let ss = self.defs.mobjinfo[ty_].seestate;
            self.set_mobj_state(nm, ss);
        }
        let (nx, ny) = (self.mobjs[nm as usize].x, self.mobjs[nm as usize].y);
        self.teleport_move(nm, nx, ny);
        self.remove_mobj(mo);
    }
}
