// Monster behavior (chapter 06).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::map::*;
use crate::maputl::*;
use crate::mobj::*;
use crate::movers::*;
use crate::tables::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0xc000000;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    // ---- noise ----
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        if self.sectors[sec].validcount == self.validcount && self.sectors[sec].soundtraversed <= soundblocks + 1 {
            return;
        }
        self.sectors[sec].validcount = self.validcount;
        self.sectors[sec].soundtraversed = soundblocks + 1;
        self.sectors[sec].soundtarget = self.soundtarget;
        let n = self.sectors[sec].linecount as usize;
        let base = self.sectors[sec].lines;
        for i in 0..n {
            let li = self.linebuffer[base + i] as usize;
            let l = self.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            if l.backsector < 0 {
                continue;
            }
            let f = self.sectors[l.frontsector as usize];
            let b = self.sectors[l.backsector as usize];
            let top = if f.ceilingheight < b.ceilingheight { f.ceilingheight } else { b.ceilingheight };
            let bot = if f.floorheight > b.floorheight { f.floorheight } else { b.floorheight };
            if top.wrapping_sub(bot) <= 0 {
                continue;
            }
            let s0 = self.sides[l.sidenum[0] as usize].sector as usize;
            let other = if s0 == sec { self.sides[l.sidenum[1] as usize].sector as usize } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn noise_alert(&mut self, target: i32, emitter: i32) {
        self.soundtarget = target;
        self.validcount = self.validcount.wrapping_add(1);
        let sec = self.mobjs[emitter as usize].sector as usize;
        self.recursive_sound(sec, 0);
    }

    // ---- checks ----
    fn check_melee_range(&mut self, actor: i32) -> bool {
        let a = self.mobjs[actor as usize];
        if a.target < 0 {
            return false;
        }
        let pl = self.mobjs[a.target as usize];
        let dist = approx_distance(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        let limit = if self.gameversion <= EXE_1_2 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.mobjinfo[pl.type_ as usize].radius
        };
        if dist >= limit {
            return false;
        }
        self.check_sight(actor, a.target)
    }

    fn check_missile_range(&mut self, actor: i32) -> bool {
        let m = actor as usize;
        let tgt = self.mobjs[m].target;
        if !self.check_sight(actor, tgt) {
            return false;
        }
        if self.mobjs[m].flags & MF_JUST_HURT != 0 {
            self.mobjs[m].flags &= !MF_JUST_HURT;
            return true;
        }
        if self.mobjs[m].reactiontime != 0 {
            return false;
        }
        let a = self.mobjs[m];
        let t = self.mobjs[tgt as usize];
        let mut dist = approx_distance(a.x.wrapping_sub(t.x), a.y.wrapping_sub(t.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.type_ as usize].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        if a.type_ == MT_ARCH_VILE && dist > 14 * 64 {
            return false;
        }
        if a.type_ == MT_REVENANT {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if a.type_ == MT_CYBERDEMON || a.type_ == MT_SPIDER_MASTERMIND || a.type_ == MT_LOST_SOUL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if a.type_ == MT_CYBERDEMON && dist > 160 {
            dist = 160;
        }
        if self.rng.p() < dist {
            return false;
        }
        true
    }

    fn p_move(&mut self, actor: i32) -> bool {
        let m = actor as usize;
        let dir = self.mobjs[m].movedir;
        if dir == DI_NODIR {
            return false;
        }
        if dir < 0 || dir > 8 {
            crate::fatal("Weird actor->movedir!");
        }
        let speed = self.mobjinfo[self.mobjs[m].type_ as usize].speed;
        let tryx = self.mobjs[m].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = self.mobjs[m].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[m].flags & MF_FLOATS != 0 && self.floatok {
                if self.mobjs[m].z < self.tmfloorz {
                    self.mobjs[m].z = self.mobjs[m].z.wrapping_add(FLOATSPEED);
                } else {
                    self.mobjs[m].z = self.mobjs[m].z.wrapping_sub(FLOATSPEED);
                }
                self.mobjs[m].flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.numspechit <= 0 {
                return false;
            }
            self.mobjs[m].movedir = DI_NODIR;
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
                let ld = self.spechit[idx] as usize;
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mobjs[m].flags &= !MF_ADJUSTING_HEIGHT;
        }
        if self.mobjs[m].flags & MF_FLOATS == 0 {
            self.mobjs[m].z = self.mobjs[m].floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: i32) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        self.mobjs[actor as usize].movecount = self.rng.p() & 15;
        true
    }

    fn new_chase_dir(&mut self, actor: i32) {
        let m = actor as usize;
        let tgt = self.mobjs[m].target;
        if tgt < 0 {
            crate::fatal("P_NewChaseDir: called with no target");
        }
        let olddir = self.mobjs[m].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let t = self.mobjs[tgt as usize];
        let deltax = t.x.wrapping_sub(self.mobjs[m].x);
        let deltay = t.y.wrapping_sub(self.mobjs[m].y);
        let mut d1 = if deltax > 10 * FRACUNIT { 0 } else if deltax < -10 * FRACUNIT { 4 } else { DI_NODIR };
        let mut d2 = if deltay < -10 * FRACUNIT { 6 } else if deltay > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
            self.mobjs[m].movedir = DIAGS[idx];
            if self.mobjs[m].movedir != turnaround && self.try_walk(actor) {
                return;
            }
        }
        if self.rng.p() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            let t = d1;
            d1 = d2;
            d2 = t;
        }
        if d1 == turnaround {
            d1 = DI_NODIR;
        }
        if d2 == turnaround {
            d2 = DI_NODIR;
        }
        if d1 != DI_NODIR {
            self.mobjs[m].movedir = d1;
            if self.try_walk(actor) {
                return;
            }
        }
        if d2 != DI_NODIR {
            self.mobjs[m].movedir = d2;
            if self.try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mobjs[m].movedir = olddir;
            if self.try_walk(actor) {
                return;
            }
        }
        if self.rng.p() & 1 != 0 {
            for tdir in 0..8 {
                if tdir != turnaround {
                    self.mobjs[m].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            let mut tdir = 7;
            while tdir >= 0 {
                if tdir != turnaround {
                    self.mobjs[m].movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
                tdir -= 1;
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[m].movedir = turnaround;
            if self.try_walk(actor) {
                return;
            }
        }
        self.mobjs[m].movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, actor: i32, allaround: bool) -> bool {
        let m = actor as usize;
        let mut c = 0;
        let stop = (self.mobjs[m].lastlook - 1) & 3;
        let mut guard = 0;
        loop {
            let ll = self.mobjs[m].lastlook as usize;
            guard += 1;
            if guard > 64 {
                return false;
            }
            if !self.playeringame[ll] {
                self.mobjs[m].lastlook = (self.mobjs[m].lastlook + 1) & 3;
                continue;
            }
            let cc = c;
            c += 1;
            if cc == 2 || ll as i32 == stop {
                return false;
            }
            let pmo = self.players[ll].mo;
            let ok = 'chk: {
                if self.players[ll].health <= 0 {
                    break 'chk false;
                }
                if !self.check_sight(actor, pmo) {
                    break 'chk false;
                }
                if !allaround {
                    let a = self.mobjs[m];
                    let p = self.mobjs[pmo as usize];
                    let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 {
                        let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                        if dist > MELEERANGE {
                            break 'chk false;
                        }
                    }
                }
                true
            };
            if ok {
                self.mobjs[m].target = pmo;
                return true;
            }
            self.mobjs[m].lastlook = (self.mobjs[m].lastlook + 1) & 3;
        }
    }

    // ---- actions ----
    fn a_look(&mut self, actor: i32) {
        let m = actor as usize;
        self.mobjs[m].threshold = 0;
        let sec = self.mobjs[m].sector as usize;
        let targ = self.sectors[sec].soundtarget;
        let mut seen = false;
        if targ >= 0 && self.mobjs[targ as usize].flags & MF_SHOOTABLE != 0 {
            self.mobjs[m].target = targ;
            if self.mobjs[m].flags & MF_AMBUSH != 0 {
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
        let info = self.mobjinfo[self.mobjs[m].type_ as usize];
        if info.seesound != 0 {
            let sound = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + self.rng.p() % 3,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + self.rng.p() % 2,
                s => s,
            };
            let ty = self.mobjs[m].type_;
            if ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON {
                self.start_sound_mobj(-1, sound);
            } else {
                self.start_sound_mobj(actor, sound);
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    fn a_chase(&mut self, actor: i32) {
        let m = actor as usize;
        if self.mobjs[m].reactiontime != 0 {
            self.mobjs[m].reactiontime -= 1;
        }
        if self.mobjs[m].threshold != 0 {
            let t = self.mobjs[m].target;
            if self.gameversion > EXE_1_2 && (t < 0 || self.mobjs[t as usize].health <= 0) {
                self.mobjs[m].threshold = 0;
            } else {
                self.mobjs[m].threshold -= 1;
            }
        }
        if self.mobjs[m].movedir < 8 {
            self.mobjs[m].angle &= 7 << 29;
            let delta = self.mobjs[m].angle.wrapping_sub((self.mobjs[m].movedir as u32) << 29) as i32;
            if delta > 0 {
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_sub(ANG90 / 2);
            } else if delta < 0 {
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_add(ANG90 / 2);
            }
        }
        let t = self.mobjs[m].target;
        if t < 0 || self.mobjs[t as usize].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) {
                return;
            }
            let ss = self.mobjinfo[self.mobjs[m].type_ as usize].spawnstate;
            self.set_mobj_state(actor, ss);
            return;
        }
        if self.mobjs[m].flags & MF_JUST_ATTACKED != 0 {
            self.mobjs[m].flags &= !MF_JUST_ATTACKED;
            if self.gameskill != SK_NIGHTMARE && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        let info = self.mobjinfo[self.mobjs[m].type_ as usize];
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound_mobj(actor, info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut nomissile = false;
        if info.missilestate != 0 {
            if self.gameskill < SK_NIGHTMARE && !self.fastparm && self.mobjs[m].movecount != 0 {
                nomissile = true;
            } else if !self.check_missile_range(actor) {
                nomissile = true;
            }
            if !nomissile {
                self.set_mobj_state(actor, info.missilestate);
                self.mobjs[m].flags |= MF_JUST_ATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[m].threshold == 0 {
            let t = self.mobjs[m].target;
            if !self.check_sight(actor, t) {
                if self.look_for_players(actor, true) {
                    return;
                }
            }
        }
        self.mobjs[m].movecount -= 1;
        if self.mobjs[m].movecount < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.rng.p() < 3 {
            self.start_sound_mobj(actor, info.activesound);
        }
    }

    fn a_face_target(&mut self, actor: i32) {
        let m = actor as usize;
        let t = self.mobjs[m].target;
        if t < 0 {
            return;
        }
        self.mobjs[m].flags &= !MF_AMBUSH;
        let tt = self.mobjs[t as usize];
        self.mobjs[m].angle = point_to_angle2(self.mobjs[m].x, self.mobjs[m].y, tt.x, tt.y);
        if tt.flags & MF_SHADOWED != 0 {
            let r = self.rng.sub_random();
            self.mobjs[m].angle = self.mobjs[m].angle.wrapping_add((r << 21) as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: i32) {
        if self.mobjs[actor as usize].target < 0 {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        self.start_sound_mobj(actor, SFX_PISTOL);
        let r = self.rng.sub_random();
        angle = angle.wrapping_add((r << 20) as u32);
        let damage = (self.rng.p() % 5 + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: i32, n: i32) {
        if self.mobjs[actor as usize].target < 0 {
            return;
        }
        self.start_sound_mobj(actor, SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor as usize].angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..n {
            let r = self.rng.sub_random();
            let angle = bangle.wrapping_add((r << 20) as u32);
            let damage = (self.rng.p() % 5 + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_refire_check(&mut self, actor: i32, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p() < chance {
            return;
        }
        let t = self.mobjs[actor as usize].target;
        if t < 0 || self.mobjs[t as usize].health <= 0 || !self.check_sight(actor, t) {
            let ss = self.mobjinfo[self.mobjs[actor as usize].type_ as usize].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn melee_or_missile(&mut self, actor: i32, face: bool, sound: i32, sound_after_roll: bool, dmul: (i32, i32), missile: i32) {
        let t = self.mobjs[actor as usize].target;
        if t < 0 {
            return;
        }
        if face {
            self.a_face_target(actor);
        }
        if dmul.0 > 0 && self.check_melee_range(actor) {
            if sound != 0 && !sound_after_roll {
                self.start_sound_mobj(actor, sound);
            }
            let damage = (self.rng.p() % dmul.0 + 1) * dmul.1;
            if sound != 0 && sound_after_roll {
                self.start_sound_mobj(actor, sound);
            }
            let t = self.mobjs[actor as usize].target;
            self.damage_mobj(t, actor, actor, damage);
            return;
        }
        if missile >= 0 {
            let t = self.mobjs[actor as usize].target;
            self.spawn_missile(actor, t, missile);
        }
    }

    fn a_sarg_attack(&mut self, actor: i32) {
        if self.mobjs[actor as usize].target < 0 {
            return;
        }
        self.a_face_target(actor);
        if self.gameversion > EXE_1_2 {
            if self.check_melee_range(actor) {
                let damage = (self.rng.p() % 10 + 1) * 4;
                let t = self.mobjs[actor as usize].target;
                self.damage_mobj(t, actor, actor, damage);
            }
        } else {
            let damage = (self.rng.p() % 10 + 1) * 4;
            let a = self.mobjs[actor as usize].angle;
            self.line_attack(actor, a, MELEERANGE, 0, damage);
        }
    }

    fn a_skel_missile(&mut self, actor: i32) {
        let m = actor as usize;
        if self.mobjs[m].target < 0 {
            return;
        }
        self.a_face_target(actor);
        self.mobjs[m].z = self.mobjs[m].z.wrapping_add(16 * FRACUNIT);
        let t = self.mobjs[m].target;
        let mo = self.spawn_missile(actor, t, MT_REVENANT_MISSILE) as usize;
        self.mobjs[m].z = self.mobjs[m].z.wrapping_sub(16 * FRACUNIT);
        self.mobjs[mo].x = self.mobjs[mo].x.wrapping_add(self.mobjs[mo].momx);
        self.mobjs[mo].y = self.mobjs[mo].y.wrapping_add(self.mobjs[mo].momy);
        self.mobjs[mo].tracer = self.mobjs[m].target;
    }

    fn a_tracer(&mut self, actor: i32) {
        if self.gametic & 3 != 0 {
            return;
        }
        let m = actor as usize;
        let a = self.mobjs[m];
        self.spawn_puff(a.x, a.y, a.z);
        let th = self.spawn_mobj(a.x.wrapping_sub(a.momx), a.y.wrapping_sub(a.momy), a.z, MT_SMOKE) as usize;
        self.mobjs[th].momz = FRACUNIT;
        let r = self.rng.p() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
        let dest = self.mobjs[m].tracer;
        if dest < 0 || self.mobjs[dest as usize].health <= 0 {
            return;
        }
        let d = self.mobjs[dest as usize];
        let exact = point_to_angle2(a.x, a.y, d.x, d.y);
        let mut ang = self.mobjs[m].angle;
        if exact != ang {
            if exact.wrapping_sub(ang) > 0x8000_0000 {
                ang = ang.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(ang) < 0x8000_0000 {
                    ang = exact;
                }
            } else {
                ang = ang.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(ang) > 0x8000_0000 {
                    ang = exact;
                }
            }
        }
        self.mobjs[m].angle = ang;
        let fa = fine_of(ang);
        let speed = self.mobjinfo[a.type_ as usize].speed;
        self.mobjs[m].momx = fixed_mul(speed, finecosine(fa));
        self.mobjs[m].momy = fixed_mul(speed, finesine(fa));
        let mut dist = approx_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 {
            dist = 1;
        }
        let slope = d.z.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < self.mobjs[m].momz {
            self.mobjs[m].momz -= FRACUNIT / 8;
        } else {
            self.mobjs[m].momz += FRACUNIT / 8;
        }
    }

    fn a_skel_fist(&mut self, actor: i32) {
        if self.mobjs[actor as usize].target < 0 {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.rng.p() % 10 + 1) * 6;
            self.start_sound_mobj(actor, SFX_SKEPCH);
            let t = self.mobjs[actor as usize].target;
            self.damage_mobj(t, actor, actor, damage);
        }
    }

    pub fn pit_vile_check(&mut self, th: i32) -> bool {
        let t = th as usize;
        if self.mobjs[t].flags & MF_CORPSE == 0 {
            return true;
        }
        if self.mobjs[t].tics != -1 {
            return true;
        }
        let info = self.mobjinfo[self.mobjs[t].type_ as usize];
        if info.raisestate == 0 {
            return true;
        }
        let maxdist = info.radius + self.mobjinfo[MT_ARCH_VILE as usize].radius;
        if self.mobjs[t].x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist
            || self.mobjs[t].y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist
        {
            return true;
        }
        self.corpsehit = th;
        self.mobjs[t].momx = 0;
        self.mobjs[t].momy = 0;
        self.mobjs[t].height <<= 2;
        let (x, y) = (self.mobjs[t].x, self.mobjs[t].y);
        let check = self.check_position(th, x, y);
        self.mobjs[t].height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: i32) {
        let m = actor as usize;
        let dir = self.mobjs[m].movedir;
        if dir != DI_NODIR && dir >= 0 && dir < 8 {
            let speed = self.mobjinfo[self.mobjs[m].type_ as usize].speed;
            self.viletryx = self.mobjs[m].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
            self.viletryy = self.mobjs[m].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
            let xl = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let mut bx = xl;
            while bx <= xh {
                let mut by = yl;
                while by <= yh {
                    if !self.block_things_iterator(bx, by, ThingFn::VileCheck) {
                        let ch = self.corpsehit;
                        let temp = self.mobjs[m].target;
                        self.mobjs[m].target = ch;
                        self.a_face_target(actor);
                        self.mobjs[m].target = temp;
                        self.set_mobj_state(actor, S_ARCH_VILE_HEAL_1);
                        self.start_sound_mobj(ch, SFX_SLOP);
                        let info = self.mobjinfo[self.mobjs[ch as usize].type_ as usize];
                        self.set_mobj_state(ch, info.raisestate);
                        let c = ch as usize;
                        self.mobjs[c].height <<= 2;
                        self.mobjs[c].flags = info.flags;
                        self.mobjs[c].health = info.spawnhealth;
                        self.mobjs[c].target = -1;
                        return;
                    }
                    by += 1;
                }
                bx += 1;
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: i32) {
        let m = actor as usize;
        let dest = self.mobjs[m].tracer;
        if dest < 0 {
            return;
        }
        let target = self.mobjs[m].target;
        if target < 0 {
            return;
        }
        if !self.check_sight(target, dest) {
            return;
        }
        let d = self.mobjs[dest as usize];
        let an = fine_of(d.angle);
        self.unset_thing_position(actor);
        self.mobjs[m].x = d.x.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.mobjs[m].y = d.y.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.mobjs[m].z = d.z;
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: i32) {
        let m = actor as usize;
        if self.mobjs[m].target < 0 {
            return;
        }
        self.a_face_target(actor);
        let t = self.mobjs[self.mobjs[m].target as usize];
        let fog = self.spawn_mobj(t.x, t.x, t.z, MT_ARCH_VILE_FIRE);
        self.mobjs[m].tracer = fog;
        self.mobjs[fog as usize].target = actor;
        self.mobjs[fog as usize].tracer = self.mobjs[m].target;
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: i32) {
        let m = actor as usize;
        if self.mobjs[m].target < 0 {
            return;
        }
        self.a_face_target(actor);
        let t = self.mobjs[m].target;
        if !self.check_sight(actor, t) {
            return;
        }
        self.start_sound_mobj(actor, SFX_BAREXP);
        self.damage_mobj(t, actor, actor, 20);
        let mass = self.mobjinfo[self.mobjs[t as usize].type_ as usize].mass;
        self.mobjs[t as usize].momz = if mass != 0 { 1000 * FRACUNIT / mass } else { 0 };
        let an = fine_of(self.mobjs[m].angle);
        let fire = self.mobjs[m].tracer;
        if fire < 0 {
            return;
        }
        let tt = self.mobjs[t as usize];
        self.mobjs[fire as usize].x = tt.x.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.mobjs[fire as usize].y = tt.y.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.radius_attack(fire, actor, 70);
    }

    fn a_skull_attack(&mut self, actor: i32) {
        let m = actor as usize;
        let dest = self.mobjs[m].target;
        if dest < 0 {
            return;
        }
        self.mobjs[m].flags |= MF_CHARGING;
        let snd = self.mobjinfo[self.mobjs[m].type_ as usize].attacksound;
        self.start_sound_mobj(actor, snd);
        self.a_face_target(actor);
        let an = fine_of(self.mobjs[m].angle);
        self.mobjs[m].momx = fixed_mul(SKULLSPEED, finecosine(an));
        self.mobjs[m].momy = fixed_mul(SKULLSPEED, finesine(an));
        let d = self.mobjs[dest as usize];
        let a = self.mobjs[m];
        let mut dist = approx_distance(d.x.wrapping_sub(a.x), d.y.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        self.mobjs[m].momz = d.z.wrapping_add(d.height >> 1).wrapping_sub(a.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: i32, angle: u32) {
        let mut count = 0;
        for i in 0..self.thinkers.len() {
            if let Think::Mobj(mi) = self.thinkers[i] {
                if self.mobjs[mi as usize].type_ == MT_LOST_SOUL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let a = self.mobjs[actor as usize];
        let an = fine_of(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[a.type_ as usize].radius + self.mobjinfo[MT_LOST_SOUL as usize].radius) / 2;
        let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = a.y.wrapping_add(fixed_mul(prestep, finesine(an)));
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

    fn a_scream(&mut self, actor: i32) {
        let m = actor as usize;
        let ds = self.mobjinfo[self.mobjs[m].type_ as usize].deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + self.rng.p() % 3,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + self.rng.p() % 2,
            s => s,
        };
        let ty = self.mobjs[m].type_;
        if ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON {
            self.start_sound_mobj(-1, sound);
        } else {
            self.start_sound_mobj(actor, sound);
        }
    }

    fn others_alive(&self, mo: i32) -> bool {
        let ty = self.mobjs[mo as usize].type_;
        for i in 0..self.thinkers.len() {
            if let Think::Mobj(mi) = self.thinkers[i] {
                if mi != mo && self.mobjs[mi as usize].type_ == ty && self.mobjs[mi as usize].health > 0 {
                    return true;
                }
            }
        }
        false
    }

    fn a_boss_death(&mut self, mo: i32) {
        let ty = self.mobjs[mo as usize].type_;
        if self.gamemode == COMMERCIAL {
            if self.gamemap != 7 {
                return;
            }
            if ty != MT_MANCUBUS && ty != MT_ARACHNOTRON {
                return;
            }
        } else if self.gameversion >= EXE_ULTIMATE {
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
        let mut any = false;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].health > 0 {
                any = true;
                break;
            }
        }
        if !any {
            return;
        }
        if self.others_alive(mo) {
            return;
        }
        if self.gamemode == COMMERCIAL {
            if self.gamemap == 7 {
                if ty == MT_MANCUBUS {
                    self.ev_do_floor_tag(666, FL_LOWER_FLOOR_TO_LOWEST);
                    return;
                }
                if ty == MT_ARACHNOTRON {
                    self.ev_do_floor_tag(667, FL_RAISE_TO_TEXTURE);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, FL_LOWER_FLOOR_TO_LOWEST);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door_tag(666, DR_BLAZE_OPEN);
                        return;
                    }
                    8 => {
                        self.ev_do_floor_tag(666, FL_LOWER_FLOOR_TO_LOWEST);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_keen_die(&mut self, mo: i32) {
        self.mobjs[mo as usize].flags &= !MF_SOLID;
        if self.others_alive(mo) {
            return;
        }
        self.ev_do_door_tag(666, DR_OPEN);
    }

    fn fat_shot_turn(&mut self, mo: i32, delta: u32, add: bool) {
        let m = mo as usize;
        if add {
            self.mobjs[m].angle = self.mobjs[m].angle.wrapping_add(delta);
        } else {
            self.mobjs[m].angle = self.mobjs[m].angle.wrapping_sub(delta);
        }
        let an = fine_of(self.mobjs[m].angle);
        let speed = self.mobjinfo[self.mobjs[m].type_ as usize].speed;
        self.mobjs[m].momx = fixed_mul(speed, finecosine(an));
        self.mobjs[m].momy = fixed_mul(speed, finesine(an));
    }

    fn a_fat_attack(&mut self, actor: i32, which: i32) {
        self.a_face_target(actor);
        let m = actor as usize;
        let t = self.mobjs[m].target;
        match which {
            1 => {
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_add(FATSPREAD);
                self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.fat_shot_turn(mo, FATSPREAD, true);
            }
            2 => {
                self.mobjs[m].angle = self.mobjs[m].angle.wrapping_sub(FATSPREAD);
                self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.fat_shot_turn(mo, FATSPREAD * 2, false);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.fat_shot_turn(mo, FATSPREAD / 2, false);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.fat_shot_turn(mo, FATSPREAD / 2, true);
            }
        }
    }

    fn brain_explosion(&mut self, x: i32, y: i32) {
        let r = self.rng.p();
        let z = 128i32.wrapping_add(r.wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        let r2 = self.rng.p();
        self.mobjs[th as usize].momz = r2.wrapping_mul(512);
        self.set_mobj_state(th, S_ICON_EXPLOSION_1);
        let r3 = self.rng.p() & 7;
        let t = th as usize;
        self.mobjs[t].tics -= r3;
        if self.mobjs[t].tics < 1 {
            self.mobjs[t].tics = 1;
        }
    }

    fn a_brain_spit(&mut self, mo: i32) {
        self.brain_easy ^= 1;
        if self.gameskill <= SK_EASY && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let nm = self.spawn_missile(mo, targ, MT_SPAWN_CUBE);
        let n = nm as usize;
        self.mobjs[n].target = targ;
        let momy = self.mobjs[n].momy;
        let tics = self.states[self.mobjs[n].state as usize].tics;
        let dy = self.mobjs[targ as usize].y.wrapping_sub(self.mobjs[mo as usize].y);
        self.mobjs[n].reactiontime = if momy != 0 && tics != 0 { (dy / momy) / tics } else { 0 };
        self.start_sound_mobj(-1, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: i32) {
        let m = mo as usize;
        self.mobjs[m].reactiontime -= 1;
        if self.mobjs[m].reactiontime != 0 {
            return;
        }
        let tg = self.mobjs[m].target;
        let (tx, ty, tz) = if tg >= 0 {
            let t = self.mobjs[tg as usize];
            (t.x, t.y, t.z)
        } else {
            (0, 0, 0)
        };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWN_FIRE);
        self.start_sound_mobj(fog, SFX_TELEPT);
        let r = self.rng.p();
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
            let ss = self.mobjinfo[ty_ as usize].seestate;
            self.set_mobj_state(nm, ss);
        }
        let (nx, ny) = (self.mobjs[nm as usize].x, self.mobjs[nm as usize].y);
        self.teleport_move(nm, nx, ny);
        self.remove_mobj(mo);
    }

    pub fn mobj_action(&mut self, act: u8, mo: i32) {
        match act {
            A_LOOK_FOR_A_TARGET => self.a_look(mo),
            A_CHASE => self.a_chase(mo),
            A_CHASE_WITH_HOOF_STEP => {
                self.start_sound_mobj(mo, SFX_HOOF);
                self.a_chase(mo);
            }
            A_CHASE_WITH_METAL_STEP => {
                self.start_sound_mobj(mo, SFX_METAL);
                self.a_chase(mo);
            }
            A_CHASE_WITH_ARACHNOTRON_STEP => {
                self.start_sound_mobj(mo, SFX_BSPWLK);
                self.a_chase(mo);
            }
            A_FACE_TARGET => self.a_face_target(mo),
            A_ZOMBIEMAN_SHOT => self.a_pos_attack(mo),
            A_SHOTGUN_GUY_SHOT => self.a_spos_attack(mo, 3),
            A_CHAINGUNNER_SHOT => self.a_spos_attack(mo, 1),
            A_CHAINGUNNER_KEEPS_FIRING => self.a_refire_check(mo, 40),
            A_MASTERMIND_KEEPS_FIRING => self.a_refire_check(mo, 10),
            A_IMP_ATTACK => self.melee_or_missile(mo, true, SFX_CLAW, false, (8, 3), MT_IMP_SHOT),
            A_DEMON_BITE => self.a_sarg_attack(mo),
            A_CACODEMON_ATTACK => self.melee_or_missile(mo, true, 0, false, (6, 10), MT_CACODEMON_SHOT),
            A_BARON_ATTACK => self.melee_or_missile(mo, false, SFX_CLAW, false, (8, 10), MT_BARON_SHOT),
            A_CYBERDEMON_ROCKET => self.melee_or_missile(mo, true, 0, false, (0, 0), MT_ROCKET),
            A_ARACHNOTRON_SHOT => self.melee_or_missile(mo, true, 0, false, (0, 0), MT_ARACHNOTRON_SHOT),
            A_REVENANT_SWING => {
                if self.mobjs[mo as usize].target < 0 {
                    return;
                }
                self.a_face_target(mo);
                self.start_sound_mobj(mo, SFX_SKESWG);
            }
            A_REVENANT_PUNCH => self.a_skel_fist(mo),
            A_REVENANT_LAUNCH => self.a_skel_missile(mo),
            A_HOMING => self.a_tracer(mo),
            A_MANCUBUS_READY => {
                self.a_face_target(mo);
                self.start_sound_mobj(mo, SFX_MANATK);
            }
            A_MANCUBUS_VOLLEY_1 => self.a_fat_attack(mo, 1),
            A_MANCUBUS_VOLLEY_2 => self.a_fat_attack(mo, 2),
            A_MANCUBUS_VOLLEY_3 => self.a_fat_attack(mo, 3),
            A_ARCH_VILE_CHASE => self.a_vile_chase(mo),
            A_ARCH_VILE_START => self.start_sound_mobj(mo, SFX_VILATK),
            A_ARCH_VILE_MARK => self.a_vile_target(mo),
            A_ARCH_VILE_BLAST => self.a_vile_attack(mo),
            A_FIRE_FOLLOWS => self.a_fire(mo),
            A_FIRE_FOLLOWS_WITH_CRACKLE => {
                self.start_sound_mobj(mo, SFX_FLAME);
                self.a_fire(mo);
            }
            A_FIRE_STARTS => {
                self.start_sound_mobj(mo, SFX_FLAMST);
                self.a_fire(mo);
            }
            A_LOST_SOUL_CHARGE => self.a_skull_attack(mo),
            A_PAIN_ELEMENTAL_ATTACK => {
                if self.mobjs[mo as usize].target < 0 {
                    return;
                }
                self.a_face_target(mo);
                let a = self.mobjs[mo as usize].angle;
                self.pain_shoot_skull(mo, a);
            }
            A_PAIN_ELEMENTAL_DEATH => {
                self.mobjs[mo as usize].flags &= !MF_SOLID;
                let a = self.mobjs[mo as usize].angle;
                self.pain_shoot_skull(mo, a.wrapping_add(ANG90));
                self.pain_shoot_skull(mo, a.wrapping_add(ANG180));
                self.pain_shoot_skull(mo, a.wrapping_add(ANG270));
            }
            A_PAIN_SOUND => {
                let ps = self.mobjinfo[self.mobjs[mo as usize].type_ as usize].painsound;
                if ps != 0 {
                    self.start_sound_mobj(mo, ps);
                }
            }
            A_BECOME_PASSABLE => self.mobjs[mo as usize].flags &= !MF_SOLID,
            A_DEATH_CRY => self.a_scream(mo),
            A_GIB_SOUND => self.start_sound_mobj(mo, SFX_SLOP),
            A_PLAYER_DEATH_CRY => {
                let mut s = SFX_PLDETH;
                if self.gamemode == COMMERCIAL && self.mobjs[mo as usize].health < -50 {
                    s = SFX_PDIEHI;
                }
                self.start_sound_mobj(mo, s);
            }
            A_EXPLODE => {
                let t = self.mobjs[mo as usize].target;
                self.radius_attack(mo, t, 128);
            }
            A_LAST_BOSS => self.a_boss_death(mo),
            A_LAST_KEEN => self.a_keen_die(mo),
            A_ICON_WAKES => {
                self.braintargets.clear();
                self.braintargeton = 0;
                for i in 0..self.thinkers.len() {
                    if let Think::Mobj(mi) = self.thinkers[i] {
                        if self.mobjs[mi as usize].type_ == MT_CUBE_TARGET {
                            self.braintargets.push(mi);
                        }
                    }
                }
                self.start_sound_mobj(-1, SFX_BOSSIT);
            }
            A_ICON_PAIN => self.start_sound_mobj(-1, SFX_BOSPN),
            A_ICON_DEATH_EXPLOSIONS => {
                let m = self.mobjs[mo as usize];
                let mut x = m.x.wrapping_sub(196 * FRACUNIT);
                while x < m.x.wrapping_add(320 * FRACUNIT) {
                    let y = m.y.wrapping_sub(320 * FRACUNIT);
                    self.brain_explosion(x, y);
                    x = x.wrapping_add(8 * FRACUNIT);
                }
                self.start_sound_mobj(-1, SFX_BOSDTH);
            }
            A_ICON_EXPLOSION_AGAIN => {
                let r = self.rng.sub_random();
                let m = self.mobjs[mo as usize];
                let x = m.x.wrapping_add(r.wrapping_mul(2048));
                self.brain_explosion(x, m.y);
            }
            A_ICON_ENDS_LEVEL => self.exit_level(),
            A_SPIT_CUBE => self.a_brain_spit(mo),
            A_CUBE_FLIES => self.a_spawn_fly(mo),
            A_CUBE_FLIES_WITH_SOUND => {
                self.start_sound_mobj(mo, SFX_BOSCUB);
                self.a_spawn_fly(mo);
            }
            A_BFG_RAYS => self.a_bfg_spray(mo),
            _ => {}
        }
    }
}
