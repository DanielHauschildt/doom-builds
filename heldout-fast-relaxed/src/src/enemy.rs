// Monster behavior and object actions (chapter 06).
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::mobj::*;
use crate::spec::*;
use crate::tables::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0xc000000;

// sound ids used for random choices
fn sfx(name: &str) -> i32 {
    SFXNAMES.iter().position(|&n| n == name).unwrap_or(0) as i32
}

impl Game {
    pub fn noise_alert(&mut self, target: i32, emitter: i32) {
        self.soundtarget = target;
        self.validcount += 1;
        let sec = self.mo(emitter).sector;
        self.recursive_sound(sec, 0);
    }

    fn recursive_sound(&mut self, sec: i32, soundblocks: i32) {
        {
            let s = &self.lv.sectors[sec as usize];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        {
            let vc = self.validcount;
            let st = self.soundtarget;
            let s = &mut self.lv.sectors[sec as usize];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let (start, count) = (self.lv.sectors[sec as usize].lines_start, self.lv.sectors[sec as usize].linecount);
        for i in 0..count {
            let li = self.lv.linebuffer[(start + i) as usize] as usize;
            let check = &self.lv.lines[li];
            if check.flags & crate::level::ML_TWOSIDED == 0 {
                continue;
            }
            // opening (doesn't change the last opening)
            if check.sidenum[1] == -1 {
                continue;
            }
            let f = &self.lv.sectors[check.frontsector as usize];
            let b = &self.lv.sectors[check.backsector as usize];
            let top = if f.ceilingheight < b.ceilingheight { f.ceilingheight } else { b.ceilingheight };
            let bot = if f.floorheight > b.floorheight { f.floorheight } else { b.floorheight };
            if top.wrapping_sub(bot) <= 0 {
                continue;
            }
            let other = if self.lv.sides[check.sidenum[0] as usize].sector == sec {
                self.lv.sides[check.sidenum[1] as usize].sector
            } else {
                self.lv.sides[check.sidenum[0] as usize].sector
            };
            if check.flags & crate::level::ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn check_melee_range(&mut self, actor: i32) -> bool {
        let t = self.mo(actor).target;
        if t == -1 {
            return false;
        }
        let pl = self.mo(t);
        let a = self.mo(actor);
        let dist = approx_distance(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        if dist >= (MELEERANGE - 20 * FRACUNIT).wrapping_add(self.mobjinfo[pl.type_].radius) {
            return false;
        }
        self.check_sight(actor, t)
    }

    fn check_missile_range(&mut self, actor: i32) -> bool {
        let t = self.mo(actor).target;
        if !self.check_sight(actor, t) {
            return false;
        }
        if self.mo(actor).flags & MF_JUST_HURT != 0 {
            self.mom(actor).flags &= !MF_JUST_HURT;
            return true;
        }
        if self.mo(actor).reactiontime != 0 {
            return false;
        }
        let a = self.mo(actor);
        let tg = self.mo(t);
        let mut dist = approx_distance(a.x.wrapping_sub(tg.x), a.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.type_].meleestate == 0 {
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == MT_UNDEAD {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if ty == MT_CYBORG || ty == MT_SPIDER || ty == MT_SKULL {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if ty == MT_CYBORG && dist > 160 {
            dist = 160;
        }
        if self.p_random() < dist {
            return false;
        }
        true
    }

    fn p_move(&mut self, actor: i32) -> bool {
        let md = self.mo(actor).movedir;
        if md == DI_NODIR {
            return false;
        }
        if md as u32 >= 8 {
            crate::wad::fatal("Weird actor->movedir!");
        }
        let a = self.mo(actor);
        let speed = self.mobjinfo[a.type_].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mo(actor).flags & MF_FLOATS != 0 && self.floatok {
                let tf = self.tmfloorz;
                let m = self.mom(actor);
                if m.z < tf {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                } else {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                }
                m.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.numspechit <= 0 {
                return false;
            }
            self.mom(actor).movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                if self.use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mom(actor).flags &= !MF_ADJUSTING_HEIGHT;
        }
        let m = self.mom(actor);
        if m.flags & MF_FLOATS == 0 {
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: i32) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        let r = self.p_random() & 15;
        self.mom(actor).movecount = r;
        true
    }

    pub fn new_chase_dir(&mut self, actor: i32) {
        let t = self.mo(actor).target;
        if t == -1 {
            crate::wad::fatal("P_NewChaseDir: called with no target");
        }
        let olddir = self.mo(actor).movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.mo(t).x.wrapping_sub(self.mo(actor).x);
        let deltay = self.mo(t).y.wrapping_sub(self.mo(actor).y);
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
            self.mom(actor).movedir = md;
            if md != turnaround && self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround {
            d[1] = DI_NODIR;
        }
        if d[2] == turnaround {
            d[2] = DI_NODIR;
        }
        if d[1] != DI_NODIR {
            self.mom(actor).movedir = d[1];
            if self.try_walk(actor) {
                return;
            }
        }
        if d[2] != DI_NODIR {
            self.mom(actor).movedir = d[2];
            if self.try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.mom(actor).movedir = olddir;
            if self.try_walk(actor) {
                return;
            }
        }
        if self.p_random() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround {
                    self.mom(actor).movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround {
                    self.mom(actor).movedir = tdir;
                    if self.try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.mom(actor).movedir = turnaround;
            if self.try_walk(actor) {
                return;
            }
        }
        self.mom(actor).movedir = DI_NODIR;
    }

    pub fn look_for_players(&mut self, actor: i32, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo(actor).lastlook - 1) & 3;
        loop {
            let ll = self.mo(actor).lastlook;
            if self.playeringame[ll as usize] {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop {
                    return false;
                }
                let health = self.players[ll as usize].health;
                let pmo = self.players[ll as usize].mo;
                if health > 0 && self.check_sight(actor, pmo) {
                    let mut ok = true;
                    if !allaround {
                        let a = self.mo(actor);
                        let p = self.mo(pmo);
                        let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                        if an > ANG90 && an < ANG270 {
                            let dist = approx_distance(p.x.wrapping_sub(a.x), p.y.wrapping_sub(a.y));
                            if dist > MELEERANGE {
                                ok = false;
                            }
                        }
                    }
                    if ok {
                        self.mom(actor).target = pmo;
                        return true;
                    }
                }
            }
            let m = self.mom(actor);
            m.lastlook = (m.lastlook + 1) & 3;
        }
    }

    fn a_look(&mut self, actor: i32) {
        self.mom(actor).threshold = 0;
        let sec = self.mo(actor).sector;
        let targ = self.lv.sectors[sec as usize].soundtarget;
        let mut see = false;
        if targ != -1 && self.mo(targ).flags & MF_SHOOTABLE != 0 {
            self.mom(actor).target = targ;
            if self.mo(actor).flags & MF_AMBUSH != 0 {
                if self.check_sight(actor, targ) {
                    see = true;
                }
            } else {
                see = true;
            }
        }
        if !see && !self.look_for_players(actor, false) {
            return;
        }
        let info = self.mobjinfo[self.mo(actor).type_];
        if info.seesound != 0 {
            let s = info.seesound;
            if s == sfx("posit1") || s == sfx("posit2") || s == sfx("posit3") {
                let _ = self.p_random() % 3;
            } else if s == sfx("bgsit1") || s == sfx("bgsit2") {
                let _ = self.p_random() % 2;
            }
        }
        self.set_mobj_state(actor, info.seestate);
    }

    pub fn a_chase(&mut self, actor: i32) {
        {
            let m = self.mom(actor);
            if m.reactiontime != 0 {
                m.reactiontime -= 1;
            }
        }
        if self.mo(actor).threshold != 0 {
            let t = self.mo(actor).target;
            if t == -1 || self.mo(t).health <= 0 {
                self.mom(actor).threshold = 0;
            } else {
                self.mom(actor).threshold -= 1;
            }
        }
        {
            let m = self.mom(actor);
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
        let t = self.mo(actor).target;
        let info = self.mobjinfo[self.mo(actor).type_];
        if t == -1 || self.mo(t).flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(actor, true) {
                return;
            }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        if self.mo(actor).flags & MF_JUST_ATTACKED != 0 {
            self.mom(actor).flags &= !MF_JUST_ATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        let mut nomissile = false;
        if info.missilestate != 0 {
            if self.gameskill < 4 && !self.fastparm && self.mo(actor).movecount != 0 {
                nomissile = true;
            } else if !self.check_missile_range(actor) {
                nomissile = true;
            } else {
                self.set_mobj_state(actor, info.missilestate);
                self.mom(actor).flags |= MF_JUST_ATTACKED;
                return;
            }
        }
        let _ = nomissile;
        if self.netgame && self.mo(actor).threshold == 0 {
            let t = self.mo(actor).target;
            if !self.check_sight(actor, t) {
                if self.look_for_players(actor, true) {
                    return;
                }
            }
        }
        let mc = {
            let m = self.mom(actor);
            m.movecount -= 1;
            m.movecount
        };
        if mc < 0 || !self.p_move(actor) {
            self.new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            // sound
        }
    }

    pub fn a_face_target(&mut self, actor: i32) {
        let t = self.mo(actor).target;
        if t == -1 {
            return;
        }
        let (tx, ty, tf) = (self.mo(t).x, self.mo(t).y, self.mo(t).flags);
        let (ax, ay) = (self.mo(actor).x, self.mo(actor).y);
        {
            let m = self.mom(actor);
            m.flags &= !MF_AMBUSH;
            m.angle = point_to_angle2(ax, ay, tx, ty);
        }
        if tf & MF_SHADOWED != 0 {
            let r = self.p_subrandom() << 21;
            let m = self.mom(actor);
            m.angle = m.angle.wrapping_add(r as u32);
        }
    }

    fn a_pos_attack(&mut self, actor: i32) {
        if self.mo(actor).target == -1 {
            return;
        }
        self.a_face_target(actor);
        let mut angle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, angle, MISSILERANGE);
        angle = angle.wrapping_add((self.p_subrandom() << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: i32, n: i32) {
        if self.mo(actor).target == -1 {
            return;
        }
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..n {
            let angle = bangle.wrapping_add((self.p_subrandom() << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_mon_refire(&mut self, actor: i32, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance {
            return;
        }
        let t = self.mo(actor).target;
        if t == -1 || self.mo(t).health <= 0 || !self.check_sight(actor, t) {
            let ss = self.mobjinfo[self.mo(actor).type_].seestate;
            self.set_mobj_state(actor, ss);
        }
    }

    fn melee_or_missile(&mut self, actor: i32, face: bool, roll: i32, mult: i32, missile: usize) {
        let t = self.mo(actor).target;
        if t == -1 {
            return;
        }
        if face {
            self.a_face_target(actor);
        }
        if self.check_melee_range(actor) {
            let damage = (self.p_random() % roll + 1) * mult;
            let t = self.mo(actor).target;
            self.damage_mobj(t, actor, actor, damage);
            return;
        }
        if missile != usize::MAX {
            let t = self.mo(actor).target;
            self.spawn_missile(actor, t, missile);
        }
    }

    fn a_skel_missile(&mut self, actor: i32) {
        let t = self.mo(actor).target;
        if t == -1 {
            return;
        }
        self.a_face_target(actor);
        self.mom(actor).z += 16 * FRACUNIT;
        let t = self.mo(actor).target;
        let mo = self.spawn_missile(actor, t, MT_TRACER);
        self.mom(actor).z -= 16 * FRACUNIT;
        let m = self.mom(mo);
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = t;
    }

    fn a_tracer(&mut self, actor: i32) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, mx, my) = {
            let a = self.mo(actor);
            (a.x, a.y, a.z, a.momx, a.momy)
        };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mom(th).momz = FRACUNIT;
        let r = self.p_random() & 3;
        {
            let m = self.mom(th);
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        let dest = self.mo(actor).tracer;
        if dest == -1 || self.mo(dest).health <= 0 {
            return;
        }
        let (dx, dy, dz) = (self.mo(dest).x, self.mo(dest).y, self.mo(dest).z);
        let exact = point_to_angle2(x, y, dx, dy);
        let speed = self.mobjinfo[self.mo(actor).type_].speed;
        let m = self.mom(actor);
        if exact != m.angle {
            if exact.wrapping_sub(m.angle) > 0x80000000 {
                m.angle = m.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(m.angle) < 0x80000000 {
                    m.angle = exact;
                }
            } else {
                m.angle = m.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(m.angle) > 0x80000000 {
                    m.angle = exact;
                }
            }
        }
        m.momx = fixed_mul(speed, cos_a(m.angle));
        m.momy = fixed_mul(speed, sin_a(m.angle));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= speed;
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

    fn a_skel_fist(&mut self, actor: i32) {
        if self.mo(actor).target == -1 {
            return;
        }
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            let t = self.mo(actor).target;
            self.damage_mobj(t, actor, actor, damage);
        }
    }

    fn a_vile_chase(&mut self, actor: i32) {
        let md = self.mo(actor).movedir;
        if md != DI_NODIR {
            let a = *self.mo(actor);
            let speed = self.mobjinfo[a.type_].speed;
            self.viletryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[md as usize]));
            self.viletryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[md as usize]));
            let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
            let xl = self.viletryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = self.viletryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = self.viletryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = self.viletryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = actor;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, pit_vile_check) {
                        let ch = self.corpsehit;
                        let temp = self.mo(actor).target;
                        self.mom(actor).target = ch;
                        self.a_face_target(actor);
                        self.mom(actor).target = temp;
                        self.set_mobj_state(actor, 266);
                        let info = self.mobjinfo[self.mo(ch).type_];
                        self.set_mobj_state(ch, info.raisestate);
                        let m = self.mom(ch);
                        m.height <<= 2;
                        m.flags = info.flags;
                        m.health = info.spawnhealth;
                        m.target = -1;
                        return;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: i32) {
        let dest = self.mo(actor).tracer;
        if dest == -1 {
            return;
        }
        let t = self.mo(actor).target;
        if t == -1 || !self.check_sight(t, dest) {
            return;
        }
        let (dx, dy, dz, da) = (self.mo(dest).x, self.mo(dest).y, self.mo(dest).z, self.mo(dest).angle);
        self.unset_thing_position(actor);
        {
            let m = self.mom(actor);
            m.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, cos_a(da)));
            m.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, sin_a(da)));
            m.z = dz;
        }
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: i32) {
        let t = self.mo(actor).target;
        if t == -1 {
            return;
        }
        self.a_face_target(actor);
        let t = self.mo(actor).target;
        let (tx, tz) = (self.mo(t).x, self.mo(t).z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mom(actor).tracer = fog;
        self.mom(fog).target = actor;
        self.mom(fog).tracer = t;
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: i32) {
        if self.mo(actor).target == -1 {
            return;
        }
        self.a_face_target(actor);
        let t = self.mo(actor).target;
        if !self.check_sight(actor, t) {
            return;
        }
        self.damage_mobj(t, actor, actor, 20);
        let mass = self.mobjinfo[self.mo(t).type_].mass;
        self.mom(t).momz = (1000 * FRACUNIT) / mass;
        let an = self.mo(actor).angle;
        let fire = self.mo(actor).tracer;
        if fire == -1 {
            return;
        }
        let (tx, ty) = (self.mo(t).x, self.mo(t).y);
        {
            let m = self.mom(fire);
            m.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, cos_a(an)));
            m.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, sin_a(an)));
        }
        self.radius_attack(fire, actor, 70);
    }

    fn fat_shot(&mut self, actor: i32, turn: Option<i32>) {
        let t = self.mo(actor).target;
        let mo = self.spawn_missile(actor, t, MT_FATSHOT);
        if let Some(d) = turn {
            let speed = self.mobjinfo[MT_FATSHOT].speed;
            let m = self.mom(mo);
            m.angle = m.angle.wrapping_add(d as u32);
            m.momx = fixed_mul(speed, cos_a(m.angle));
            m.momy = fixed_mul(speed, sin_a(m.angle));
        }
    }

    fn a_skull_attack(&mut self, actor: i32) {
        let dest = self.mo(actor).target;
        if dest == -1 {
            return;
        }
        self.mom(actor).flags |= MF_CHARGING;
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = (self.mo(dest).x, self.mo(dest).y, self.mo(dest).z, self.mo(dest).height);
        let m = self.mom(actor);
        m.momx = fixed_mul(SKULLSPEED, cos_a(m.angle));
        m.momy = fixed_mul(SKULLSPEED, sin_a(m.angle));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= SKULLSPEED;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_add(dh >> 1).wrapping_sub(m.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: i32, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                let mo = &self.mobjs[m as usize];
                if !mo.removed && mo.type_ == MT_SKULL {
                    count += 1;
                }
            }
        }
        if count > 20 {
            return;
        }
        let a = self.mo(actor);
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[a.type_].radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let x = a.x.wrapping_add(fixed_mul(prestep, cos_a(angle)));
        let y = a.y.wrapping_add(fixed_mul(prestep, sin_a(angle)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let nm = self.spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mo(nm).x, self.mo(nm).y);
        if !self.try_move(nm, nx, ny) {
            self.damage_mobj(nm, actor, actor, 10000);
            return;
        }
        let t = self.mo(actor).target;
        self.mom(nm).target = t;
        self.a_skull_attack(nm);
    }

    fn a_scream(&mut self, actor: i32) {
        let ds = self.mobjinfo[self.mo(actor).type_].deathsound;
        if ds == 0 {
            return;
        }
        if ds == sfx("podth1") || ds == sfx("podth2") || ds == sfx("podth3") {
            let _ = self.p_random() % 3;
        } else if ds == sfx("bgdth1") || ds == sfx("bgdth2") {
            let _ = self.p_random() % 2;
        }
    }

    fn boss_death(&mut self, mo: i32) {
        let ty = self.mo(mo).type_;
        if self.gamemode == GameMode::Commercial {
            if self.gamemap != 7 {
                return;
            }
            if ty != MT_FATSO && ty != MT_BABY {
                return;
            }
        } else if self.ultimate {
            match self.gameepisode {
                1 => {
                    if self.gamemap != 8 || ty != MT_BRUISER {
                        return;
                    }
                }
                2 => {
                    if self.gamemap != 8 || ty != MT_CYBORG {
                        return;
                    }
                }
                3 => {
                    if self.gamemap != 8 || ty != MT_SPIDER {
                        return;
                    }
                }
                4 => match self.gamemap {
                    6 => {
                        if ty != MT_CYBORG {
                            return;
                        }
                    }
                    8 => {
                        if ty != MT_SPIDER {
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
            if ty == MT_BRUISER && self.gameepisode != 1 {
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
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                let o = &self.mobjs[m as usize];
                if !o.removed && m as i32 != mo && o.type_ == ty && o.health > 0 {
                    return;
                }
            }
        }
        if self.gamemode == GameMode::Commercial {
            if self.gamemap == 7 {
                if ty == MT_FATSO {
                    self.ev_do_floor(-1, 666, FL_LOWER_TO_LOWEST);
                    return;
                }
                if ty == MT_BABY {
                    self.ev_do_floor(-1, 667, FL_RAISE_TO_TEXTURE);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor(-1, 666, FL_LOWER_TO_LOWEST);
                    return;
                }
                4 => match self.gamemap {
                    6 => {
                        self.ev_do_door(-1, 666, DOOR_BLAZE_OPEN);
                        return;
                    }
                    8 => {
                        self.ev_do_floor(-1, 666, FL_LOWER_TO_LOWEST);
                        return;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn keen_die(&mut self, mo: i32) {
        self.mom(mo).flags &= !MF_SOLID;
        let ty = self.mo(mo).type_;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                let o = &self.mobjs[m as usize];
                if !o.removed && m as i32 != mo && o.type_ == ty && o.health > 0 {
                    return;
                }
            }
        }
        self.ev_do_door(-1, 666, DOOR_OPEN);
    }

    fn brain_awake(&mut self) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                let o = &self.mobjs[m as usize];
                if !o.removed && o.type_ == MT_BOSSTARGET {
                    self.braintargets.push(m as i32);
                }
            }
        }
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128i32.wrapping_add(self.p_random().wrapping_mul(2 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        let mz = self.p_random() * 512;
        self.mom(th).momz = mz;
        self.set_mobj_state(th, 799);
        let r = self.p_random() & 7;
        let m = self.mom(th);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    fn brain_spit(&mut self, mo: i32) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let nm = self.spawn_missile(mo, targ, MT_SPAWNSHOT);
        self.mom(nm).target = targ;
        let (ty, my) = (self.mo(targ).y, self.mo(mo).y);
        let momy = self.mo(nm).momy;
        let tics = self.states[self.mo(nm).state as usize].tics;
        if momy != 0 && tics != 0 {
            self.mom(nm).reactiontime = (ty.wrapping_sub(my) / momy) / tics;
        }
    }

    fn spawn_fly(&mut self, mo: i32) {
        {
            let m = self.mom(mo);
            m.reactiontime -= 1;
            if m.reactiontime != 0 {
                return;
            }
        }
        let targ = self.mo(mo).target;
        let (tx, ty, tz) = if targ == -1 { (0, 0, 0) } else { (self.mo(targ).x, self.mo(targ).y, self.mo(targ).z) };
        self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        let r = self.p_random();
        let ty_ = if r < 50 {
            MT_TROOP
        } else if r < 90 {
            MT_SERGEANT
        } else if r < 120 {
            MT_SHADOWS
        } else if r < 130 {
            MT_PAIN
        } else if r < 160 {
            MT_HEAD
        } else if r < 162 {
            MT_VILE
        } else if r < 172 {
            MT_UNDEAD
        } else if r < 192 {
            MT_BABY
        } else if r < 222 {
            MT_FATSO
        } else if r < 246 {
            MT_KNIGHT
        } else {
            MT_BRUISER
        };
        let nm = self.spawn_mobj(tx, ty, tz, ty_);
        if self.look_for_players(nm, true) {
            let ss = self.mobjinfo[ty_].seestate;
            self.set_mobj_state(nm, ss);
        }
        let (nx, ny) = (self.mo(nm).x, self.mo(nm).y);
        self.teleport_move(nm, nx, ny);
        self.remove_mobj(mo);
    }

    pub fn call_mobj_action(&mut self, a: Action, mo: i32) {
        match a {
            Action::LookForATarget => self.a_look(mo),
            Action::Chase => self.a_chase(mo),
            Action::ChaseWithHoofStep | Action::ChaseWithMetalStep | Action::ChaseWithArachnotronStep => self.a_chase(mo),
            Action::FaceTarget => self.a_face_target(mo),
            Action::ZombiemanShot => self.a_pos_attack(mo),
            Action::ShotgunGuyShot => self.a_spos_attack(mo, 3),
            Action::ChaingunnerShot => self.a_spos_attack(mo, 1),
            Action::ChaingunnerKeepsFiring => self.a_mon_refire(mo, 40),
            Action::MastermindKeepsFiring => self.a_mon_refire(mo, 10),
            Action::ImpAttack => self.melee_or_missile(mo, true, 8, 3, MT_TROOPSHOT),
            Action::DemonBite => self.melee_or_missile(mo, true, 10, 4, usize::MAX),
            Action::CacodemonAttack => self.melee_or_missile(mo, true, 6, 10, MT_HEADSHOT),
            Action::BaronAttack => self.melee_or_missile(mo, false, 8, 10, MT_BRUISERSHOT),
            Action::CyberdemonRocket => {
                if self.mo(mo).target != -1 {
                    self.a_face_target(mo);
                    let t = self.mo(mo).target;
                    self.spawn_missile(mo, t, MT_ROCKET);
                }
            }
            Action::ArachnotronShot => {
                if self.mo(mo).target != -1 {
                    self.a_face_target(mo);
                    let t = self.mo(mo).target;
                    self.spawn_missile(mo, t, MT_ARACHPLAZ);
                }
            }
            Action::RevenantSwing => {
                if self.mo(mo).target != -1 {
                    self.a_face_target(mo);
                }
            }
            Action::RevenantPunch => self.a_skel_fist(mo),
            Action::RevenantLaunch => self.a_skel_missile(mo),
            Action::Homing => self.a_tracer(mo),
            Action::MancubusReady => self.a_face_target(mo),
            Action::MancubusVolley1 => {
                self.a_face_target(mo);
                let m = self.mom(mo);
                m.angle = m.angle.wrapping_add(FATSPREAD);
                self.fat_shot(mo, None);
                self.fat_shot(mo, Some(FATSPREAD as i32));
            }
            Action::MancubusVolley2 => {
                self.a_face_target(mo);
                let m = self.mom(mo);
                m.angle = m.angle.wrapping_sub(FATSPREAD);
                self.fat_shot(mo, None);
                self.fat_shot(mo, Some((FATSPREAD * 2).wrapping_neg() as i32));
            }
            Action::MancubusVolley3 => {
                self.a_face_target(mo);
                self.fat_shot(mo, Some((FATSPREAD / 2).wrapping_neg() as i32));
                self.fat_shot(mo, Some((FATSPREAD / 2) as i32));
            }
            Action::ArchVileChase => self.a_vile_chase(mo),
            Action::ArchVileStart => {}
            Action::ArchVileMark => self.a_vile_target(mo),
            Action::ArchVileBlast => self.a_vile_attack(mo),
            Action::FireFollows | Action::FireFollowsWithCrackle | Action::FireStarts => self.a_fire(mo),
            Action::LostSoulCharge => self.a_skull_attack(mo),
            Action::PainElementalAttack => {
                if self.mo(mo).target != -1 {
                    self.a_face_target(mo);
                    let an = self.mo(mo).angle;
                    self.pain_shoot_skull(mo, an);
                }
            }
            Action::PainElementalDeath => {
                self.mom(mo).flags &= !MF_SOLID;
                let an = self.mo(mo).angle;
                self.pain_shoot_skull(mo, an.wrapping_add(ANG90));
                self.pain_shoot_skull(mo, an.wrapping_add(ANG180));
                self.pain_shoot_skull(mo, an.wrapping_add(ANG270));
            }
            Action::PainSound => {}
            Action::BecomePassable => self.mom(mo).flags &= !MF_SOLID,
            Action::DeathCry => self.a_scream(mo),
            Action::GibSound => {}
            Action::PlayerDeathCry => {}
            Action::Explode => {
                let t = self.mo(mo).target;
                self.radius_attack(mo, t, 128);
            }
            Action::LastBoss => self.boss_death(mo),
            Action::LastKeen => self.keen_die(mo),
            Action::IconWakes => self.brain_awake(),
            Action::IconPain => {}
            Action::IconDeathExplosions => {
                let (mx, my) = (self.mo(mo).x, self.mo(mo).y);
                let mut x = mx.wrapping_sub(196 * FRACUNIT);
                while x < mx.wrapping_add(320 * FRACUNIT) {
                    let y = my.wrapping_sub(320 * FRACUNIT);
                    self.brain_explosion(x, y);
                    x = x.wrapping_add(FRACUNIT * 8);
                }
            }
            Action::IconEndsLevel => self.exit_level(),
            Action::IconExplosionAgain => {
                let (mx, my) = (self.mo(mo).x, self.mo(mo).y);
                let x = mx.wrapping_add(self.p_subrandom().wrapping_mul(2048));
                self.brain_explosion(x, my);
            }
            Action::SpitCube => self.brain_spit(mo),
            Action::CubeFlies | Action::CubeFliesWithSound => self.spawn_fly(mo),
            Action::BFGRays => self.bfg_spray(mo),
            _ => {}
        }
    }

    fn bfg_spray(&mut self, mo: i32) {
        let target = self.mo(mo).target;
        for i in 0..40u32 {
            let an = self.mo(mo).angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(target, an, 16 * 64 * FRACUNIT);
            let lt = self.linetarget;
            if lt == -1 {
                continue;
            }
            let (x, y, z, h) = {
                let l = self.mo(lt);
                (l.x, l.y, l.z, l.height)
            };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, target, target, damage);
        }
    }
}

fn pit_vile_check(g: &mut Game, thing: i32) -> bool {
    let t = g.mo(thing);
    if t.flags & MF_CORPSE == 0 {
        return true;
    }
    if t.tics != -1 {
        return true;
    }
    let info = g.mobjinfo[t.type_];
    if info.raisestate == 0 {
        return true;
    }
    let maxdist = info.radius.wrapping_add(g.mobjinfo[MT_VILE].radius);
    if t.x.wrapping_sub(g.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(g.viletryy).wrapping_abs() > maxdist {
        return true;
    }
    g.corpsehit = thing;
    {
        let m = g.mom(thing);
        m.momx = 0;
        m.momy = 0;
        m.height <<= 2;
    }
    let (x, y) = (g.mo(thing).x, g.mo(thing).y);
    let check = g.check_position(thing, x, y);
    g.mom(thing).height >>= 2;
    !check
}
