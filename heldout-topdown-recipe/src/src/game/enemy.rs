//! Monsters (chapter 06): noticing, chasing, attacks, deaths, and the object actions.
use super::data::{mt, sfx, st, Action};
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::sound::Origin;
use super::Game;

pub const DI_NODIR: i32 = 8;
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];

#[derive(Clone, Debug, Default)]
pub struct BrainState {
    pub targets: Vec<MobjId>,
    pub targeton: usize,
    /// the switch of the cube spitter; never reset
    pub easy: i32,
}

impl Game {
    // ---------------------------------------------------------------- noise
    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.validcount += 1;
        let sec = self.mo_sector(emitter);
        self.recursive_sound(sec, 0, target);
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32, target: MobjId) {
        {
            let s = &self.map.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        {
            let s = &mut self.map.sectors[sec];
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = Some(target);
        }
        let count = self.map.sectors[sec].linecount;
        for i in 0..count {
            let li = self.map.sector_line(sec, i);
            let l = &self.map.lines[li];
            if l.flags as i32 & ML_TWOSIDED == 0 {
                continue;
            }
            // the opening, without changing the last opening
            if l.sidenum[1] == -1 {
                continue;
            }
            let front = &self.map.sectors[l.frontsector];
            let back = &self.map.sectors[l.backsector.unwrap()];
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let s0 = self.map.sides[l.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.map.sides[l.sidenum[1] as usize].sector } else { s0 };
            if l.flags as i32 & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, soundblocks, target);
            }
        }
    }

    // ---------------------------------------------------------------- reach
    pub fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let Some(pl) = self.mobjs[actor].target else { return false };
        let a = &self.mobjs[actor];
        let p = &self.mobjs[pl];
        let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
        let reach = if self.gameversion == GameVersion::V1_2 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.kind].radius
        };
        if dist >= reach {
            return false;
        }
        self.check_sight(actor, pl)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let tgt = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, tgt) {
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
        let t = &self.mobjs[tgt];
        let mut dist = approx_distance(a.x.wrapping_sub(t.x), a.y.wrapping_sub(t.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.kind].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let k = a.kind;
        if k == mt::ARCH_VILE && dist > 14 * 64 {
            return false;
        }
        if k == mt::REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if k == mt::CYBERDEMON || k == mt::SPIDER_MASTERMIND || k == mt::LOST_SOUL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if k == mt::CYBERDEMON && dist > 160 {
            dist = 160;
        }
        self.rng.p_random() >= dist
    }

    // ---------------------------------------------------------------- walking
    fn p_move(&mut self, actor: MobjId) -> bool {
        let dir = self.mobjs[actor].movedir;
        if dir == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&dir) {
            super::mobj::fatal_error("Weird actor->movedir!".into());
        }
        let speed = self.mobjinfo[self.mobjs[actor].kind].speed;
        let tryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.tm.floatok {
                let m = &mut self.mobjs[actor];
                if m.z < self.tm.floorz {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                } else {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.tm.numspechit <= 0 {
                return false;
            }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            while self.tm.numspechit > 0 {
                self.tm.numspechit -= 1;
                let idx = self.tm.numspechit as usize;
                if idx < self.tm.spechit.len() {
                    let ld = self.tm.spechit[idx];
                    if self.use_special_line(actor, ld, 0) {
                        good = true;
                    }
                }
            }
            self.tm.numspechit = -1;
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
        self.mobjs[actor].movecount = self.rng.p_random() & 15;
        true
    }

    pub fn new_chase_dir(&mut self, actor: MobjId) {
        let Some(tgt) = self.mobjs[actor].target else {
            super::mobj::fatal_error("P_NewChaseDir: called with no target".into());
        };
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let deltax = self.mobjs[tgt].x.wrapping_sub(self.mobjs[actor].x);
        let deltay = self.mobjs[tgt].y.wrapping_sub(self.mobjs[actor].y);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT {
            0
        } else if deltax < -10 * FRACUNIT {
            4
        } else {
            DI_NODIR
        };
        d[2] = if deltay < -10 * FRACUNIT {
            6
        } else if deltay > 10 * FRACUNIT {
            2
        } else {
            DI_NODIR
        };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            self.mobjs[actor].movedir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            if self.mobjs[actor].movedir != turnaround && self.try_walk(actor) {
                return;
            }
        }
        if self.rng.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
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

    pub fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook;
            if self.playeringame[ll as usize] {
                let was = c;
                c += 1;
                if was == 2 || ll == stop {
                    return false;
                }
                let pl = &self.players[ll as usize];
                if pl.health > 0 {
                    if let Some(pmo) = pl.mo {
                        if self.check_sight(actor, pmo) {
                            let mut ok = true;
                            if !allaround {
                                let a = &self.mobjs[actor];
                                let p = &self.mobjs[pmo];
                                let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                                if an > ANG90 && an < ANG270 {
                                    let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                                    if dist > MELEERANGE {
                                        ok = false;
                                    }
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

    // ---------------------------------------------------------------- actions
    fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor].threshold = 0;
        let sec = self.mo_sector(actor);
        let targ = self.map.sectors[sec].soundtarget;
        let mut seen = false;
        if let Some(t) = targ {
            if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor].target = Some(t);
                if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                    if self.check_sight(actor, t) {
                        seen = true;
                    }
                } else {
                    seen = true;
                }
            }
        }
        if !seen && !self.look_for_players(actor, false) {
            return;
        }
        let info = self.mobjinfo[self.mobjs[actor].kind];
        if info.seesound != 0 {
            let s = info.seesound as usize;
            let sound = match s {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + (self.rng.p_random() % 3) as usize,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + (self.rng.p_random() % 2) as usize,
                _ => s,
            };
            let k = self.mobjs[actor].kind;
            if k == mt::SPIDER_MASTERMIND || k == mt::CYBERDEMON {
                self.start_sound(Origin::None, sound);
            } else {
                self.start_sound_mobj(actor, sound);
            }
        }
        self.set_mobj_state(actor, info.seestate as usize);
    }

    pub fn a_chase(&mut self, actor: MobjId) {
        {
            let m = &mut self.mobjs[actor];
            if m.reactiontime != 0 {
                m.reactiontime -= 1;
            }
        }
        if self.mobjs[actor].threshold != 0 {
            let t = self.mobjs[actor].target;
            let gone = match t {
                None => true,
                Some(t) => self.mobjs[t].health <= 0,
            };
            if gone && self.gameversion != GameVersion::V1_2 {
                self.mobjs[actor].threshold = 0;
            } else {
                self.mobjs[actor].threshold -= 1;
            }
        }
        {
            let m = &mut self.mobjs[actor];
            if m.movedir < 8 {
                m.angle &= 7 << 29;
                let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
                if delta > 0 {
                    m.angle = m.angle.wrapping_sub(ANG90 / 2);
                } else if delta < 0 {
                    m.angle = m.angle.wrapping_add(ANG90 / 2);
                }
            }
        }
        let tgt = self.mobjs[actor].target;
        let lost = match tgt {
            None => true,
            Some(t) => self.mobjs[t].flags & MF_SHOOTABLE == 0,
        };
        let info = self.mobjinfo[self.mobjs[actor].kind];
        if lost {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate as usize);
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
                self.start_sound_mobj(actor, info.attacksound as usize);
            }
            self.set_mobj_state(actor, info.meleestate as usize);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.fastparm && self.mobjs[actor].movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate as usize);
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
            self.start_sound_mobj(actor, info.activesound as usize);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (ax, ay) = (self.mobjs[actor].x, self.mobjs[actor].y);
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let mut an = point_to_angle2(ax, ay, tx, ty);
        if tf & MF_SHADOW != 0 {
            an = an.wrapping_add(self.rng.p_spread(21) as u32);
        }
        self.mobjs[actor].angle = an;
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound_mobj(actor, sfx::PISTOL);
        let angle = angle.wrapping_add(self.rng.p_spread(20) as u32);
        let damage = (self.rng.p_random() % 5 + 1) * 3;
        self.line_attack(Some(actor), angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId, bullets: i32) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.start_sound_mobj(actor, sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..bullets {
            let angle = bangle.wrapping_add(self.rng.p_spread(20) as u32);
            let damage = (self.rng.p_random() % 5 + 1) * 3;
            self.line_attack(Some(actor), angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p_random() < chance {
            return;
        }
        let stop = match self.mobjs[actor].target {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if stop {
            let ss = self.mobjinfo[self.mobjs[actor].kind].seestate as usize;
            self.set_mobj_state(actor, ss);
        }
    }

    fn melee_or_missile(&mut self, actor: MobjId, face: bool, sound: usize, rollmod: i32, mult: i32, missile: Option<usize>) {
        let Some(t) = self.mobjs[actor].target else { return };
        if face {
            self.a_face_target(actor);
        }
        if self.check_melee_range(actor) {
            if sound != 0 {
                self.start_sound_mobj(actor, sound);
            }
            let damage = (self.rng.p_random() % rollmod + 1) * mult;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        if let Some(k) = missile {
            let t = self.mobjs[actor].target;
            self.spawn_missile(actor, t, k);
        }
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_add(16 * FRACUNIT);
        let t = self.mobjs[actor].target;
        let mo = self.spawn_missile(actor, t, mt::REVENANT_MISSILE);
        self.mobjs[actor].z = self.mobjs[actor].z.wrapping_sub(16 * FRACUNIT);
        let tg = self.mobjs[actor].target;
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = tg;
    }

    fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z) = (self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[actor].z);
        self.spawn_puff(x, y, z);
        let (mx, my) = (self.mobjs[actor].momx, self.mobjs[actor].momy);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, mt::SMOKE);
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
                m.angle = m.angle.wrapping_sub(0x0C00_0000);
                if exact.wrapping_sub(m.angle) < 0x8000_0000 {
                    m.angle = exact;
                }
            } else {
                m.angle = m.angle.wrapping_add(0x0C00_0000);
                if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                    m.angle = exact;
                }
            }
        }
        let speed = self.mobjinfo[m.kind].speed;
        m.momx = fixed_mul(speed, cos_a(m.angle));
        m.momy = fixed_mul(speed, sin_a(m.angle));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(m.z) / dist;
        if slope < m.momz {
            m.momz = m.momz.wrapping_sub(FRACUNIT / 8);
        } else {
            m.momz = m.momz.wrapping_add(FRACUNIT / 8);
        }
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let dir = self.mobjs[actor].movedir;
        if dir != DI_NODIR && (0..8).contains(&dir) {
            let speed = self.mobjinfo[self.mobjs[actor].kind].speed;
            let tryx = self.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
            let tryy = self.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
            let ox = self.map.bmaporgx;
            let oy = self.map.bmaporgy;
            let xl = tryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> 23;
            let xh = tryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> 23;
            let yl = tryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> 23;
            let yh = tryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> 23;
            let vile_radius = self.mobjinfo[mt::ARCH_VILE].radius;
            for bx in xl..=xh {
                for by in yl..=yh {
                    let mut cur = self.cell_head(bx, by);
                    while let Some(id) = cur {
                        let t = &self.mobjs[id];
                        let info = self.mobjinfo[t.kind];
                        let mut found = false;
                        if t.flags & MF_CORPSE != 0 && t.tics == -1 && info.raisestate != 0 {
                            let maxdist = info.radius.wrapping_add(vile_radius);
                            if t.x.wrapping_sub(tryx).wrapping_abs() <= maxdist
                                && t.y.wrapping_sub(tryy).wrapping_abs() <= maxdist
                            {
                                let c = &mut self.mobjs[id];
                                c.momx = 0;
                                c.momy = 0;
                                c.height = c.height.wrapping_shl(2);
                                let (cx, cy) = (c.x, c.y);
                                let check = self.check_position(id, cx, cy);
                                let c = &mut self.mobjs[id];
                                c.height >>= 2;
                                found = check;
                            }
                        }
                        if found {
                            let corpse = id;
                            let temp = self.mobjs[actor].target;
                            self.mobjs[actor].target = Some(corpse);
                            self.a_face_target(actor);
                            self.mobjs[actor].target = temp;
                            self.set_mobj_state(actor, st::ARCH_VILE_HEAL_1);
                            self.start_sound_mobj(corpse, sfx::SLOP);
                            let info = self.mobjinfo[self.mobjs[corpse].kind];
                            self.set_mobj_state(corpse, info.raisestate as usize);
                            let c = &mut self.mobjs[corpse];
                            c.height = c.height.wrapping_shl(2);
                            c.flags = info.flags;
                            c.health = info.spawnhealth;
                            c.target = None;
                            return;
                        }
                        cur = self.mobjs[id].bnext;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].tracer else { return };
        let Some(vile) = self.mobjs[actor].target else { return };
        if !self.check_sight(vile, dest) {
            return;
        }
        let d = &self.mobjs[dest];
        let an = d.angle;
        let (dx, dy, dz) = (d.x, d.y, d.z);
        self.unset_thing_position(actor);
        let m = &mut self.mobjs[actor];
        m.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, cos_a(an)));
        m.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, sin_a(an)));
        m.z = dz;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, mt::ARCH_VILE_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound_mobj(actor, sfx::BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.mobjinfo[self.mobjs[t].kind].mass;
        self.mobjs[t].momz = (1000 * FRACUNIT) / mass;
        let an = self.mobjs[actor].angle;
        let Some(fire) = self.mobjs[actor].tracer else { return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, cos_a(an)));
        self.mobjs[fire].y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, sin_a(an)));
        self.radius_attack(fire, Some(actor), 70);
    }

    fn turn_missile(&mut self, mo: MobjId, delta: i64) {
        let m = &mut self.mobjs[mo];
        m.angle = (m.angle as i64 + delta) as u32;
        let speed = self.mobjinfo[m.kind].speed;
        m.momx = fixed_mul(speed, cos_a(m.angle));
        m.momy = fixed_mul(speed, sin_a(m.angle));
    }

    fn a_fat_attack(&mut self, actor: MobjId, volley: i32) {
        const FS: i64 = 0x0800_0000;
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        match volley {
            1 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FS as u32);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, FS);
            }
            2 => {
                self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FS as u32);
                self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, -FS * 2);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, -FS / 2);
                let mo = self.spawn_missile(actor, t, mt::MANCUBUS_SHOT);
                self.turn_missile(mo, FS / 2);
            }
        }
    }

    pub fn a_skull_attack(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let snd = self.mobjinfo[self.mobjs[actor].kind].attacksound;
        if snd != 0 {
            self.start_sound_mobj(actor, snd as usize);
        }
        self.a_face_target(actor);
        let d = &self.mobjs[dest];
        let (dx, dy, dz, dh) = (d.x, d.y, d.z, d.height);
        let m = &mut self.mobjs[actor];
        m.momx = fixed_mul(20 * FRACUNIT, cos_a(m.angle));
        m.momy = fixed_mul(20 * FRACUNIT, sin_a(m.angle));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= 20 * FRACUNIT;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_add(dh >> 1).wrapping_sub(m.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in &self.thinkers {
            if let super::Thinker::Mobj(id) = *t {
                let m = &self.mobjs[id];
                if !m.removed && m.kind == mt::LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let prestep = 4 * FRACUNIT
            + 3 * (self.mobjinfo[self.mobjs[actor].kind].radius + self.mobjinfo[mt::LOST_SOUL].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fixed_mul(prestep, cos_a(angle)));
        let y = a.y.wrapping_add(fixed_mul(prestep, sin_a(angle)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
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
        let ds = self.mobjinfo[self.mobjs[actor].kind].deathsound as usize;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + (self.rng.p_random() % 3) as usize,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + (self.rng.p_random() % 2) as usize,
            _ => ds,
        };
        let k = self.mobjs[actor].kind;
        if k == mt::SPIDER_MASTERMIND || k == mt::CYBERDEMON {
            self.start_sound(Origin::None, sound);
        } else {
            self.start_sound_mobj(actor, sound);
        }
    }

    fn others_alive(&self, mo: MobjId) -> bool {
        let kind = self.mobjs[mo].kind;
        for t in &self.thinkers {
            if let super::Thinker::Mobj(id) = *t {
                let m = &self.mobjs[id];
                if !m.removed && id != mo && m.kind == kind && m.health > 0 {
                    return true;
                }
            }
        }
        false
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let kind = self.mobjs[mo].kind;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap != 7 {
                return;
            }
            if kind != mt::MANCUBUS && kind != mt::ARACHNOTRON {
                return;
            }
        } else if self.gameversion >= GameVersion::Ultimate {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || kind != mt::BARON {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || kind != mt::CYBERDEMON {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || kind != mt::SPIDER_MASTERMIND {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if kind != mt::CYBERDEMON {
                            return;
                        }
                    }
                    8 => {
                        if kind != mt::SPIDER_MASTERMIND {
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
            if kind == mt::BARON && self.gameepisode != 1 {
                return;
            }
        }
        if !(0..MAXPLAYERS).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        if self.others_alive(mo) {
            return;
        }
        if self.gamemode == GameMode::Commercial {
            if self.gamemap == 7 {
                if kind == mt::MANCUBUS {
                    self.ev_do_floor_tag(666, super::movers::FloorType::LowerFloorToLowest, None);
                    return;
                }
                if kind == mt::ARACHNOTRON {
                    self.ev_do_floor_tag(667, super::movers::FloorType::RaiseToTexture, None);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, super::movers::FloorType::LowerFloorToLowest, None);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, super::movers::DoorType::BlazeOpen);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, super::movers::FloorType::LowerFloorToLowest, None);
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
        self.ev_do_door_tag(666, super::movers::DoorType::Open);
    }

    fn a_brain_awake(&mut self) {
        self.brain.targets.clear();
        self.brain.targeton = 0;
        for t in &self.thinkers {
            if let super::Thinker::Mobj(id) = *t {
                let m = &self.mobjs[id];
                if !m.removed && m.kind == mt::CUBE_TARGET {
                    self.brain.targets.push(id);
                }
            }
        }
        self.start_sound(Origin::None, sfx::BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.rng.p_random().wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        self.mobjs[th].momz = self.rng.p_random().wrapping_mul(512);
        self.set_mobj_state(th, st::ICON_EXPLOSION_1);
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
        self.start_sound(Origin::None, sfx::BOSDTH);
    }

    fn a_brain_explode(&mut self, mo: MobjId) {
        let d = self.rng.p_spread(11);
        let x = self.mobjs[mo].x.wrapping_add(d);
        let y = self.mobjs[mo].y;
        self.brain_explosion(x, y);
    }

    fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain.easy ^= 1;
        if self.gameskill <= 1 && self.brain.easy == 0 {
            return;
        }
        if self.brain.targets.is_empty() {
            return;
        }
        let targ = self.brain.targets[self.brain.targeton];
        self.brain.targeton = (self.brain.targeton + 1) % self.brain.targets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), mt::SPAWN_CUBE);
        self.mobjs[newmobj].target = Some(targ);
        let momy = self.mobjs[newmobj].momy;
        let tics = self.states[self.mobjs[newmobj].state].tics;
        if momy != 0 && tics != 0 {
            let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[mo].y);
            self.mobjs[newmobj].reactiontime = (dy / momy) / tics;
        }
        self.start_sound(Origin::None, sfx::BOSPIT);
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
        self.start_sound_mobj(fog, sfx::TELEPT);
        let r = self.rng.p_random();
        let kind = if r < 50 {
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
        let newmobj = self.spawn_mobj(tx, ty, tz, kind);
        if self.look_for_players(newmobj, true) {
            let ss = self.mobjinfo[kind].seestate as usize;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    fn a_bfg_spray(&mut self, mo: MobjId) {
        let src = self.mobjs[mo].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.tm.linetarget else { continue };
            let t = &self.mobjs[lt];
            let (x, y, z) = (t.x, t.y, t.z.wrapping_add(t.height >> 2));
            self.spawn_mobj(x, y, z, mt::BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.rng.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    /// Runs the action of a state entered by an object.
    pub fn mobj_action(&mut self, mo: MobjId, action: Action) {
        use Action as A;
        match action {
            A::LookForATarget => self.a_look(mo),
            A::Chase => self.a_chase(mo),
            A::ChaseWithHoofStep => {
                self.start_sound_mobj(mo, sfx::HOOF);
                self.a_chase(mo);
            }
            A::ChaseWithMetalStep => {
                self.start_sound_mobj(mo, sfx::METAL);
                self.a_chase(mo);
            }
            A::ChaseWithArachnotronStep => {
                self.start_sound_mobj(mo, sfx::BSPWLK);
                self.a_chase(mo);
            }
            A::FaceTarget => self.a_face_target(mo),
            A::ZombiemanShot => self.a_pos_attack(mo),
            A::ShotgunGuyShot => self.a_spos_attack(mo, 3),
            A::ChaingunnerShot => self.a_spos_attack(mo, 1),
            A::ChaingunnerKeepsFiring => self.a_refire(mo, 40),
            A::MastermindKeepsFiring => self.a_refire(mo, 10),
            A::ImpAttack => self.melee_or_missile(mo, true, sfx::CLAW, 8, 3, Some(mt::IMP_SHOT)),
            A::DemonBite => {
                if self.gameversion == GameVersion::V1_2 {
                    if self.mobjs[mo].target.is_some() {
                        self.a_face_target(mo);
                        let damage = (self.rng.p_random() % 10 + 1) * 4;
                        let a = self.mobjs[mo].angle;
                        self.line_attack(Some(mo), a, MELEERANGE, 0, damage);
                    }
                } else {
                    self.melee_or_missile(mo, true, 0, 10, 4, None)
                }
            }
            A::CacodemonAttack => self.melee_or_missile(mo, true, 0, 6, 10, Some(mt::CACODEMON_SHOT)),
            A::BaronAttack => self.melee_or_missile(mo, false, sfx::CLAW, 8, 10, Some(mt::BARON_SHOT)),
            A::CyberdemonRocket => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    let t = self.mobjs[mo].target;
                    self.spawn_missile(mo, t, mt::ROCKET);
                }
            }
            A::ArachnotronShot => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    let t = self.mobjs[mo].target;
                    self.spawn_missile(mo, t, mt::ARACHNOTRON_SHOT);
                }
            }
            A::RevenantSwing => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    self.start_sound_mobj(mo, sfx::SKESWG);
                }
            }
            A::RevenantPunch => {
                if let Some(t) = self.mobjs[mo].target {
                    self.a_face_target(mo);
                    if self.check_melee_range(mo) {
                        let damage = (self.rng.p_random() % 10 + 1) * 6;
                        self.start_sound_mobj(mo, sfx::SKEPCH);
                        self.damage_mobj(t, Some(mo), Some(mo), damage);
                    }
                }
            }
            A::RevenantLaunch => self.a_skel_missile(mo),
            A::Homing => self.a_tracer(mo),
            A::MancubusReady => {
                self.a_face_target(mo);
                self.start_sound_mobj(mo, sfx::MANATK);
            }
            A::MancubusVolley1 => self.a_fat_attack(mo, 1),
            A::MancubusVolley2 => self.a_fat_attack(mo, 2),
            A::MancubusVolley3 => self.a_fat_attack(mo, 3),
            A::ArchVileChase => self.a_vile_chase(mo),
            A::ArchVileStart => self.start_sound_mobj(mo, sfx::VILATK),
            A::ArchVileMark => self.a_vile_target(mo),
            A::ArchVileBlast => self.a_vile_attack(mo),
            A::FireFollows => self.a_fire(mo),
            A::FireFollowsWithCrackle => {
                self.start_sound_mobj(mo, sfx::FLAME);
                self.a_fire(mo);
            }
            A::FireStarts => {
                self.start_sound_mobj(mo, sfx::FLAMST);
                self.a_fire(mo);
            }
            A::LostSoulCharge => self.a_skull_attack(mo),
            A::PainElementalAttack => {
                if self.mobjs[mo].target.is_some() {
                    self.a_face_target(mo);
                    let a = self.mobjs[mo].angle;
                    self.pain_shoot_skull(mo, a);
                }
            }
            A::PainElementalDeath => {
                self.mobjs[mo].flags &= !MF_SOLID;
                let a = self.mobjs[mo].angle;
                self.pain_shoot_skull(mo, a.wrapping_add(ANG90));
                self.pain_shoot_skull(mo, a.wrapping_add(ANG180));
                self.pain_shoot_skull(mo, a.wrapping_add(ANG270));
            }
            A::PainSound => {
                let ps = self.mobjinfo[self.mobjs[mo].kind].painsound;
                if ps != 0 {
                    self.start_sound_mobj(mo, ps as usize);
                }
            }
            A::BecomePassable => self.mobjs[mo].flags &= !MF_SOLID,
            A::DeathCry => self.a_scream(mo),
            A::GibSound => self.start_sound_mobj(mo, sfx::SLOP),
            A::PlayerDeathCry => {
                let s = if self.gamemode == GameMode::Commercial && self.mobjs[mo].health < -50 {
                    sfx::PDIEHI
                } else {
                    sfx::PLDETH
                };
                self.start_sound_mobj(mo, s);
            }
            A::Explode => {
                let t = self.mobjs[mo].target;
                self.radius_attack(mo, t, 128);
            }
            A::LastBoss => self.a_boss_death(mo),
            A::LastKeen => self.a_keen_die(mo),
            A::IconWakes => self.a_brain_awake(),
            A::IconPain => self.start_sound(Origin::None, sfx::BOSPN),
            A::IconDeathExplosions => self.a_brain_scream(mo),
            A::IconEndsLevel => self.exit_level(),
            A::IconExplosionAgain => self.a_brain_explode(mo),
            A::SpitCube => self.a_brain_spit(mo),
            A::CubeFlies => self.a_spawn_fly(mo),
            A::CubeFliesWithSound => {
                self.start_sound_mobj(mo, sfx::BOSCUB);
                self.a_spawn_fly(mo);
            }
            A::BFGRays => self.a_bfg_spray(mo),
            _ => {}
        }
    }
}
