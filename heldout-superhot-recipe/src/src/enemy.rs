// Monster behavior and actions (spec chapter 06).
use crate::data::sfx;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::mobj::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
const FATSPREAD: u32 = ANG90 / 8;
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const TRACEANGLE: u32 = 0xc000000;

impl Game {
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.level.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        {
            let st = self.soundtarget;
            let s = &mut self.level.sectors[sec];
            s.validcount = self.validcount;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let (start, count) = (self.level.sectors[sec].line_start, self.level.sectors[sec].linecount);
        for i in 0..count {
            let li = self.level.linebuffer[start + i];
            let l = &self.level.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            if l.sidenum[1] == -1 {
                continue;
            }
            let front = &self.level.sectors[l.frontsector];
            let back = &self.level.sectors[l.backsector.unwrap()];
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 {
                continue;
            }
            let s0 = self.level.sides[l.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.level.sides[l.sidenum[1] as usize].sector } else { s0 };
            let flags = l.flags;
            if flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.level.subsectors[self.mobjs[emitter as usize].subsector].sector;
        self.recursive_sound(sec, 0);
    }

    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return false,
        };
        let a = &self.mobjs[actor as usize];
        let pl = &self.mobjs[t as usize];
        let dist = approx_distance(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[pl.typ as usize].radius {
            return false;
        }
        self.check_sight(actor, t)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let t = self.mobjs[actor as usize].target.unwrap();
        if !self.check_sight(actor, t) {
            return false;
        }
        let a = &mut self.mobjs[actor as usize];
        if a.flags & MF_JUSTHIT != 0 {
            a.flags &= !MF_JUSTHIT;
            return true;
        }
        if a.reactiontime != 0 {
            return false;
        }
        let a = &self.mobjs[actor as usize];
        let tg = &self.mobjs[t as usize];
        let mut dist = approx_distance(a.x.wrapping_sub(tg.x), a.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.typ as usize].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let typ = a.typ;
        if typ == mt::VILE && dist > 14 * 64 {
            return false;
        }
        if typ == mt::UNDEAD {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if typ == mt::CYBORG || typ == mt::SPIDER || typ == mt::SKULL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if typ == mt::CYBORG && dist > 160 {
            dist = 160;
        }
        self.rng.p_random() >= dist
    }

    fn p_move(&mut self, actor: MobjId) -> bool {
        let md = self.mobjs[actor as usize].movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            fatal_error("Weird actor->movedir!");
        }
        let (x, y, typ) = {
            let a = &self.mobjs[actor as usize];
            (a.x, a.y, a.typ)
        };
        let speed = self.mobjinfo[typ as usize].speed;
        let tryx = x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[actor as usize].flags & MF_FLOAT != 0 && self.floatok {
                let tf = self.tmfloorz;
                let a = &mut self.mobjs[actor as usize];
                if a.z < tf {
                    a.z = a.z.wrapping_add(FLOATSPEED);
                } else {
                    a.z = a.z.wrapping_sub(FLOATSPEED);
                }
                a.flags |= MF_INFLOAT;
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
                if n == 0 {
                    break;
                }
                let li = self.spechit[self.numspechit as usize];
                if self.use_special_line(actor, li, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mobjs[actor as usize].flags &= !MF_INFLOAT;
        }
        let a = &mut self.mobjs[actor as usize];
        if a.flags & MF_FLOAT == 0 {
            a.z = a.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        let r = self.rng.p_random() & 15;
        self.mobjs[actor as usize].movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => fatal_error("P_NewChaseDir: called with no target"),
        };
        let olddir = self.mobjs[actor as usize].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.mobjs[t as usize].x.wrapping_sub(self.mobjs[actor as usize].x);
        let deltay = self.mobjs[t as usize].y.wrapping_sub(self.mobjs[actor as usize].y);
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
            let md = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mobjs[actor as usize].movedir = md;
            if md != turnaround && self.try_walk(actor) {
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
            self.mobjs[actor as usize].movedir = d[1];
            if self.try_walk(actor) {
                return;
            }
        }
        if d[2] != DI_NODIR {
            self.mobjs[actor as usize].movedir = d[2];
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
        if self.rng.p_random() & 1 != 0 {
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
            let ll = self.mobjs[actor as usize].lastlook;
            if self.playeringame[ll as usize] {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop {
                    return false;
                }
                let pl = ll as usize;
                let ok = 'chk: {
                    if self.players[pl].health <= 0 {
                        break 'chk false;
                    }
                    let pmo = match self.players[pl].mo {
                        Some(m) => m,
                        None => break 'chk false,
                    };
                    if !self.check_sight(actor, pmo) {
                        break 'chk false;
                    }
                    if !allaround {
                        let a = &self.mobjs[actor as usize];
                        let p = &self.mobjs[pmo as usize];
                        let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                        if an > ANG90 && an < ANG270 {
                            let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                            if dist > MELEERANGE {
                                break 'chk false;
                            }
                        }
                    }
                    self.mobjs[actor as usize].target = Some(pmo);
                    true
                };
                if ok {
                    return true;
                }
            }
            let m = &mut self.mobjs[actor as usize];
            m.lastlook = (m.lastlook + 1) & 3;
        }
    }

    pub fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor as usize].threshold = 0;
        let sec = self.level.subsectors[self.mobjs[actor as usize].subsector].sector;
        let targ = self.level.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.mobjs[t as usize].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor as usize].target = Some(t);
                if self.mobjs[actor as usize].flags & MF_AMBUSH != 0 {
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
        let typ = self.mobjs[actor as usize].typ;
        let info = self.mobjinfo[typ as usize];
        if info.seesound != 0 {
            let sound = match info.seesound {
                sfx::POSIT1 | sfx::POSIT2 | sfx::POSIT3 => sfx::POSIT1 + self.rng.p_random() % 3,
                sfx::BGSIT1 | sfx::BGSIT2 => sfx::BGSIT1 + self.rng.p_random() % 2,
                s => s,
            };
            if typ == mt::SPIDER || typ == mt::CYBORG {
                self.start_sound_mobj(None, sound);
            } else {
                self.start_sound_mobj(Some(actor), sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    pub fn a_chase(&mut self, actor: MobjId) {
        let ai = actor as usize;
        if self.mobjs[ai].reactiontime != 0 {
            self.mobjs[ai].reactiontime -= 1;
        }
        if self.mobjs[ai].threshold != 0 {
            let gone = match self.mobjs[ai].target {
                None => true,
                Some(t) => self.mobjs[t as usize].health <= 0,
            };
            if self.gameversion > EXE_DOOM_1_2 && gone {
                self.mobjs[ai].threshold = 0;
            } else {
                self.mobjs[ai].threshold -= 1;
            }
        }
        if self.mobjs[ai].movedir < 8 {
            let m = &mut self.mobjs[ai];
            m.angle &= 7 << 29;
            let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
            if delta > 0 {
                m.angle = m.angle.wrapping_sub(ANG90 / 2);
            } else if delta < 0 {
                m.angle = m.angle.wrapping_add(ANG90 / 2);
            }
        }
        let typ = self.mobjs[ai].typ;
        let info = self.mobjinfo[typ as usize];
        let tgt_ok = match self.mobjs[ai].target {
            None => false,
            Some(t) => self.mobjs[t as usize].flags & MF_SHOOTABLE != 0,
        };
        if !tgt_ok {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        if self.mobjs[ai].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[ai].flags &= !MF_JUSTATTACKED;
            if self.gameskill != SK_NIGHTMARE && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound_mobj(Some(actor), info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        'nomissile: {
            if info.missilestate != 0 {
                if self.gameskill < SK_NIGHTMARE && !self.fastparm && self.mobjs[ai].movecount != 0 {
                    break 'nomissile;
                }
                if !self.check_missile_range(actor) {
                    break 'nomissile;
                }
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[ai].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[ai].threshold == 0 {
            let t = self.mobjs[ai].target.unwrap();
            if !self.check_sight(actor, t) && self.look_for_players(actor, true) {
                return;
            }
        }
        self.mobjs[ai].movecount -= 1;
        if self.mobjs[ai].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.rng.p_random() < 3 {
            self.start_sound_mobj(Some(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        let (tx, ty, tflags) = {
            let m = &self.mobjs[t as usize];
            (m.x, m.y, m.flags)
        };
        let a = &mut self.mobjs[actor as usize];
        a.flags &= !MF_AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, tx, ty);
        if tflags & MF_SHADOW != 0 {
            let r1 = self.rng.p_random();
            let r2 = self.rng.p_random();
            let a = &mut self.mobjs[actor as usize];
            a.angle = a.angle.wrapping_add(((r1 - r2) << 21) as u32);
        }
    }

    fn bullet_rand_angle(&mut self, base: Angle) -> Angle {
        let r1 = self.rng.p_random();
        let r2 = self.rng.p_random();
        base.wrapping_add(((r1 - r2) << 20) as u32)
    }

    pub fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let angle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound_mobj(Some(actor), sfx::PISTOL);
        let angle = self.bullet_rand_angle(angle);
        let damage = ((self.rng.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    pub fn a_spos_attack(&mut self, actor: MobjId, n: i32) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.start_sound_mobj(Some(actor), sfx::SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..n {
            let angle = self.bullet_rand_angle(bangle);
            let damage = ((self.rng.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    pub fn a_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p_random() < chance {
            return;
        }
        let lost = match self.mobjs[actor as usize].target {
            None => true,
            Some(t) => self.mobjs[t as usize].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let ss = self.mobjinfo[self.mobjs[actor as usize].typ as usize].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    pub fn a_missile_attack(&mut self, actor: MobjId, kind: i32) {
        // kind: 0 imp, 1 demon bite, 2 caco, 3 baron, 4 cyber, 5 arachnotron
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        match kind {
            0 => {
                self.a_face_target(actor);
                if self.check_melee_range(actor) {
                    self.start_sound_mobj(Some(actor), sfx::CLAW);
                    let damage = (self.rng.p_random() % 8 + 1) * 3;
                    self.damage_mobj(t, Some(actor), Some(actor), damage);
                    return;
                }
                self.spawn_missile(actor, Some(t), mt::TROOPSHOT);
            }
            1 => {
                self.a_face_target(actor);
                if self.check_melee_range(actor) {
                    let damage = ((self.rng.p_random() % 10) + 1) * 4;
                    let t = self.mobjs[actor as usize].target.unwrap();
                    self.damage_mobj(t, Some(actor), Some(actor), damage);
                }
            }
            2 => {
                self.a_face_target(actor);
                if self.check_melee_range(actor) {
                    let damage = (self.rng.p_random() % 6 + 1) * 10;
                    let t = self.mobjs[actor as usize].target.unwrap();
                    self.damage_mobj(t, Some(actor), Some(actor), damage);
                    return;
                }
                let t = self.mobjs[actor as usize].target;
                self.spawn_missile(actor, t, mt::HEADSHOT);
            }
            3 => {
                if self.check_melee_range(actor) {
                    self.start_sound_mobj(Some(actor), sfx::CLAW);
                    let damage = (self.rng.p_random() % 8 + 1) * 10;
                    let t = self.mobjs[actor as usize].target.unwrap();
                    self.damage_mobj(t, Some(actor), Some(actor), damage);
                    return;
                }
                let t = self.mobjs[actor as usize].target;
                self.spawn_missile(actor, t, mt::BRUISERSHOT);
            }
            4 => {
                self.a_face_target(actor);
                let t = self.mobjs[actor as usize].target;
                self.spawn_missile(actor, t, mt::ROCKET);
            }
            _ => {
                self.a_face_target(actor);
                let t = self.mobjs[actor as usize].target;
                self.spawn_missile(actor, t, mt::ARACHPLAZ);
            }
        }
    }

    pub fn a_skel_missile(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.mobjs[actor as usize].z = self.mobjs[actor as usize].z.wrapping_add(16 * FRACUNIT);
        let t = self.mobjs[actor as usize].target;
        let mo = self.spawn_missile(actor, t, mt::TRACER);
        self.mobjs[actor as usize].z = self.mobjs[actor as usize].z.wrapping_sub(16 * FRACUNIT);
        let t = self.mobjs[actor as usize].target;
        let m = &mut self.mobjs[mo as usize];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = t;
    }

    pub fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, momx, momy) = {
            let a = &self.mobjs[actor as usize];
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, mt::SMOKE);
        self.mobjs[th as usize].momz = FRACUNIT;
        let r = self.rng.p_random() & 3;
        {
            let m = &mut self.mobjs[th as usize];
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        let dest = match self.mobjs[actor as usize].tracer {
            Some(d) => d,
            None => return,
        };
        if self.mobjs[dest as usize].health <= 0 {
            return;
        }
        let (dx, dy, dz) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z)
        };
        let speed = self.mobjinfo[self.mobjs[actor as usize].typ as usize].speed;
        let a = &mut self.mobjs[actor as usize];
        let exact = point_to_angle2(a.x, a.y, dx, dy);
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
        let e = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fixed_mul(speed, finecosine(e));
        a.momy = fixed_mul(speed, finesine(e));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz {
            a.momz = a.momz.wrapping_sub(FRACUNIT / 8);
        } else {
            a.momz = a.momz.wrapping_add(FRACUNIT / 8);
        }
    }

    pub fn a_skel_whoosh(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.start_sound_mobj(Some(actor), sfx::SKESWG);
    }

    pub fn a_skel_fist(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.rng.p_random() % 10) + 1) * 6;
            self.start_sound_mobj(Some(actor), sfx::SKEPCH);
            let t = self.mobjs[actor as usize].target.unwrap();
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn pit_vile_check(g: &mut Game, th: MobjId) -> bool {
        let (flags, tics, typ, x, y) = {
            let t = &g.mobjs[th as usize];
            (t.flags, t.tics, t.typ, t.x, t.y)
        };
        if flags & MF_CORPSE == 0 {
            return true;
        }
        if tics != -1 {
            return true;
        }
        let info = g.mobjinfo[typ as usize];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius.wrapping_add(g.mobjinfo[mt::VILE as usize].radius);
        if x.wrapping_sub(g.viletryx).wrapping_abs() > maxdist || y.wrapping_sub(g.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        g.corpsehit = Some(th);
        {
            let c = &mut g.mobjs[th as usize];
            c.momx = 0;
            c.momy = 0;
            c.height <<= 2;
        }
        let check = g.check_position(th, x, y);
        g.mobjs[th as usize].height >>= 2;
        !check
    }

    pub fn a_vile_chase(&mut self, actor: MobjId) {
        let md = self.mobjs[actor as usize].movedir;
        if md != DI_NODIR {
            let (x, y, typ) = {
                let a = &self.mobjs[actor as usize];
                (a.x, a.y, a.typ)
            };
            let speed = self.mobjinfo[typ as usize].speed;
            self.viletryx = x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let orgx = self.level.bmaporgx;
            let orgy = self.level.bmaporgy;
            let xl = (self.viletryx.wrapping_sub(orgx).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let xh = (self.viletryx.wrapping_sub(orgx).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yl = (self.viletryy.wrapping_sub(orgy).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yh = (self.viletryy.wrapping_sub(orgy).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, Game::pit_vile_check) {
                        let corpse = self.corpsehit.unwrap();
                        let temp = self.mobjs[actor as usize].target;
                        self.mobjs[actor as usize].target = Some(corpse);
                        self.a_face_target(actor);
                        self.mobjs[actor as usize].target = temp;
                        self.set_mobj_state(actor, S_VILE_HEAL1);
                        self.start_sound_mobj(Some(corpse), sfx::SLOP);
                        let info = self.mobjinfo[self.mobjs[corpse as usize].typ as usize];
                        self.set_mobj_state(corpse, info.raisestate);
                        let c = &mut self.mobjs[corpse as usize];
                        c.height <<= 2;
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

    pub fn a_fire(&mut self, actor: MobjId) {
        let dest = match self.mobjs[actor as usize].tracer {
            Some(d) => d,
            None => return,
        };
        let tgt = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        if !self.check_sight(tgt, dest) {
            return;
        }
        let (dx, dy, dz, dang) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.angle)
        };
        let an = (dang >> ANGLETOFINESHIFT) as usize;
        self.unset_thing_position(actor);
        {
            let a = &mut self.mobjs[actor as usize];
            a.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
            a.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
            a.z = dz;
        }
        self.set_thing_position(actor);
    }

    pub fn a_vile_target(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].z);
        let fog = self.spawn_mobj(tx, tx, tz, mt::FIRE);
        self.mobjs[actor as usize].tracer = Some(fog);
        self.mobjs[fog as usize].target = Some(actor);
        self.mobjs[fog as usize].tracer = Some(t);
        self.a_fire(fog);
    }

    pub fn a_vile_attack(&mut self, actor: MobjId) {
        let t = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound_mobj(Some(actor), sfx::BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.mobjinfo[self.mobjs[t as usize].typ as usize].mass;
        self.mobjs[t as usize].momz = (1000 * FRACUNIT) / mass;
        let an = (self.mobjs[actor as usize].angle >> ANGLETOFINESHIFT) as usize;
        let fire = match self.mobjs[actor as usize].tracer {
            Some(f) => f,
            None => return,
        };
        let (tx, ty) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y);
        {
            let f = &mut self.mobjs[fire as usize];
            f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
            f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        }
        self.radius_attack(fire, Some(actor), 70);
    }

    fn fat_turn(&mut self, mo: MobjId, delta: i64) {
        let speed = self.mobjinfo[self.mobjs[mo as usize].typ as usize].speed;
        let m = &mut self.mobjs[mo as usize];
        m.angle = (m.angle as i64 + delta) as u32;
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    pub fn a_fat_attack(&mut self, actor: MobjId, volley: i32) {
        self.a_face_target(actor);
        let t = self.mobjs[actor as usize].target;
        let sp = FATSPREAD as i64;
        match volley {
            1 => {
                self.mobjs[actor as usize].angle = self.mobjs[actor as usize].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, mt::FATSHOT);
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.fat_turn(mo, sp);
            }
            2 => {
                self.mobjs[actor as usize].angle = self.mobjs[actor as usize].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, mt::FATSHOT);
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.fat_turn(mo, -sp * 2);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.fat_turn(mo, -sp / 2);
                let mo = self.spawn_missile(actor, t, mt::FATSHOT);
                self.fat_turn(mo, sp / 2);
            }
        }
    }

    pub fn a_skull_attack(&mut self, actor: MobjId) {
        let dest = match self.mobjs[actor as usize].target {
            Some(t) => t,
            None => return,
        };
        self.mobjs[actor as usize].flags |= MF_SKULLFLY;
        let snd = self.mobjinfo[self.mobjs[actor as usize].typ as usize].attacksound;
        self.start_sound_mobj(Some(actor), snd);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.height)
        };
        let a = &mut self.mobjs[actor as usize];
        let an = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fixed_mul(SKULLSPEED, finecosine(an));
        a.momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = t {
                if self.mobjs[*id as usize].typ == mt::SKULL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[self.mobjs[actor as usize].typ as usize].radius + self.mobjinfo[mt::SKULL as usize].radius) / 2;
        let (ax, ay, az) = {
            let a = &self.mobjs[actor as usize];
            (a.x, a.y, a.z)
        };
        let x = ax.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = ay.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = az.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, mt::SKULL);
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj as usize].target = self.mobjs[actor as usize].target;
        self.a_skull_attack(newmobj);
    }

    pub fn a_pain_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let a = self.mobjs[actor as usize].angle;
        self.pain_shoot_skull(actor, a);
    }

    pub fn a_pain_die(&mut self, actor: MobjId) {
        self.mobjs[actor as usize].flags &= !MF_SOLID;
        let a = self.mobjs[actor as usize].angle;
        self.pain_shoot_skull(actor, a.wrapping_add(ANG90));
        self.pain_shoot_skull(actor, a.wrapping_add(ANG180));
        self.pain_shoot_skull(actor, a.wrapping_add(ANG270));
    }

    pub fn a_scream(&mut self, actor: MobjId) {
        let typ = self.mobjs[actor as usize].typ;
        let ds = self.mobjinfo[typ as usize].deathsound;
        let sound = match ds {
            0 => return,
            sfx::PODTH1 | sfx::PODTH2 | sfx::PODTH3 => sfx::PODTH1 + self.rng.p_random() % 3,
            sfx::BGDTH1 | sfx::BGDTH2 => sfx::BGDTH1 + self.rng.p_random() % 2,
            s => s,
        };
        if typ == mt::SPIDER || typ == mt::CYBORG {
            self.start_sound_mobj(None, sound);
        } else {
            self.start_sound_mobj(Some(actor), sound);
        }
    }

    pub fn a_boss_death(&mut self, mo: MobjId) {
        let typ = self.mobjs[mo as usize].typ;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap != 7 {
                return;
            }
            if typ != mt::FATSO && typ != mt::BABY {
                return;
            }
        } else if self.gameversion < EXE_ULTIMATE {
            if self.gamemap != 8 {
                return;
            }
            if typ == mt::BRUISER && self.gameepisode != 1 {
                return;
            }
        } else {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || typ != mt::BRUISER {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || typ != mt::CYBORG {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || typ != mt::SPIDER {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if typ != mt::CYBORG {
                            return;
                        }
                    }
                    8 => {
                        if typ != mt::SPIDER {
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
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = *t {
                if id != mo && self.mobjs[id as usize].typ == typ && self.mobjs[id as usize].health > 0 {
                    return;
                }
            }
        }
        if self.gamemode == GameMode::Commercial {
            if self.gamemap == 7 {
                if typ == mt::FATSO {
                    self.ev_do_floor_tag(666, crate::spec::FLOOR_LOWER_TO_LOWEST, None);
                    return;
                }
                if typ == mt::BABY {
                    self.ev_do_floor_tag(667, crate::spec::FLOOR_RAISE_TO_TEXTURE, None);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, crate::spec::FLOOR_LOWER_TO_LOWEST, None);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, crate::spec::DOOR_BLAZE_OPEN);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, crate::spec::FLOOR_LOWER_TO_LOWEST, None);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    pub fn a_keen_die(&mut self, mo: MobjId) {
        self.mobjs[mo as usize].flags &= !MF_SOLID;
        let typ = self.mobjs[mo as usize].typ;
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = *t {
                if id != mo && self.mobjs[id as usize].typ == typ && self.mobjs[id as usize].health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door_tag(666, crate::spec::DOOR_NORMAL_OPEN);
    }

    pub fn a_player_scream(&mut self, mo: MobjId) {
        let mut sound = sfx::PLDETH;
        if self.gamemode == GameMode::Commercial && self.mobjs[mo as usize].health < -50 {
            sound = sfx::PDIEHI;
        }
        self.start_sound_mobj(Some(mo), sound);
    }

    pub fn a_brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = *t {
                if self.mobjs[id as usize].typ == mt::BOSSTARGET {
                    self.braintargets.push(id);
                }
            }
        }
        self.start_sound_mobj(None, sfx::BOSSIT);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.rng.p_random().wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, mt::ROCKET);
        self.mobjs[th as usize].momz = self.rng.p_random().wrapping_mul(512);
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.rng.p_random() & 7;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    pub fn a_brain_scream(&mut self, mo: MobjId) {
        let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            self.brain_explosion(x, y);
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound_mobj(None, sfx::BOSDTH);
    }

    pub fn a_brain_explode(&mut self, mo: MobjId) {
        let r1 = self.rng.p_random();
        let r2 = self.rng.p_random();
        let x = self.mobjs[mo as usize].x.wrapping_add((r1 - r2).wrapping_mul(2048));
        let y = self.mobjs[mo as usize].y;
        self.brain_explosion(x, y);
    }

    pub fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain_easy ^= 1;
        if self.gameskill <= 1 && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.spawn_missile(mo, Some(targ), mt::SPAWNSHOT);
        self.mobjs[newmobj as usize].target = Some(targ);
        let (ty, my) = (self.mobjs[targ as usize].y, self.mobjs[mo as usize].y);
        let n = &self.mobjs[newmobj as usize];
        let st_tics = self.states[n.state as usize].tics;
        let momy = n.momy;
        let rt = if momy != 0 && st_tics != 0 { (ty.wrapping_sub(my) / momy) / st_tics } else { 0 };
        self.mobjs[newmobj as usize].reactiontime = rt;
        self.start_sound_mobj(None, sfx::BOSPIT);
    }

    pub fn a_spawn_fly(&mut self, mo: MobjId) {
        self.mobjs[mo as usize].reactiontime -= 1;
        if self.mobjs[mo as usize].reactiontime != 0 {
            return;
        }
        let (tx, ty, tz) = match self.mobjs[mo as usize].target {
            Some(t) => {
                let m = &self.mobjs[t as usize];
                (m.x, m.y, m.z)
            }
            None => (0, 0, 0),
        };
        let fog = self.spawn_mobj(tx, ty, tz, mt::SPAWNFIRE);
        self.start_sound_mobj(Some(fog), sfx::TELEPT);
        let r = self.rng.p_random();
        let typ = if r < 50 {
            mt::TROOP
        } else if r < 90 {
            mt::SERGEANT
        } else if r < 120 {
            mt::SHADOWS
        } else if r < 130 {
            mt::PAIN
        } else if r < 160 {
            mt::HEAD
        } else if r < 162 {
            mt::VILE
        } else if r < 172 {
            mt::UNDEAD
        } else if r < 192 {
            mt::BABY
        } else if r < 222 {
            mt::FATSO
        } else if r < 246 {
            mt::KNIGHT
        } else {
            mt::BRUISER
        };
        let newmobj = self.spawn_mobj(tx, ty, tz, typ);
        if self.look_for_players(newmobj, true) {
            let ss = self.mobjinfo[typ as usize].seestate;
            self.set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj as usize].x, self.mobjs[newmobj as usize].y);
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }
}
