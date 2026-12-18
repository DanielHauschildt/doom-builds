// p_enemy.c
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::maputl::*;
use crate::tables::*;

pub const DI_EAST: i32 = 0;
pub const DI_NORTHEAST: i32 = 1;
pub const DI_NORTH: i32 = 2;
pub const DI_NORTHWEST: i32 = 3;
pub const DI_WEST: i32 = 4;
pub const DI_SOUTHWEST: i32 = 5;
pub const DI_SOUTH: i32 = 6;
pub const DI_SOUTHEAST: i32 = 7;
pub const DI_NODIR: i32 = 8;

const OPPOSITE: [i32; 9] = [DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST, DI_EAST, DI_NORTHEAST, DI_NORTH, DI_NORTHWEST, DI_NODIR];
const DIAGS: [i32; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const TRACEANGLE: Angle = 0xc000000;
const FATSPREAD: Angle = ANG90 / 8;

impl Game {
    fn p_recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        {
            let s = &self.lv.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        {
            let vc = self.validcount;
            let st = self.soundtarget;
            let s = &mut self.lv.sectors[sec];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = st;
        }
        let n = self.lv.sectors[sec].lines.len();
        for i in 0..n {
            let li = self.lv.sectors[sec].lines[i];
            let check = self.lv.lines[li];
            if check.flags & ML_TWOSIDED == 0 { continue; }
            self.line_opening(li);
            if self.openrange <= 0 { continue; }
            let other = if self.lv.sides[check.sidenum[0] as usize].sector == sec {
                self.lv.sides[check.sidenum[1] as usize].sector
            } else {
                self.lv.sides[check.sidenum[0] as usize].sector
            };
            if check.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.p_recursive_sound(other, 1);
                }
            } else {
                self.p_recursive_sound(other, soundblocks);
            }
        }
    }

    pub fn p_noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = self.lv.subsectors[self.mobjs[emitter].subsector].sector;
        self.p_recursive_sound(sec, 0);
    }

    fn p_check_melee_range(&mut self, actor: MobjId) -> bool {
        let Some(pl) = self.mobjs[actor].target else { return false };
        let a = &self.mobjs[actor];
        let p = &self.mobjs[pl];
        let dist = aprox_distance(p.x - a.x, p.y - a.y);
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[p.type_].radius {
            return false;
        }
        self.p_check_sight(actor, pl)
    }

    fn p_check_missile_range(&mut self, actor: MobjId) -> bool {
        let Some(t) = self.mobjs[actor].target else { return false };
        if !self.p_check_sight(actor, t) {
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
        let tt = &self.mobjs[t];
        let mut dist = aprox_distance(a.x - tt.x, a.y - tt.y) - 64 * FRACUNIT;
        if self.mobjinfo[a.type_].meleestate == S_NULL {
            dist -= 128 * FRACUNIT;
        }
        dist >>= 16;
        let ty = a.type_;
        if ty == MT_VILE && dist > 14 * 64 {
            return false;
        }
        if ty == MT_UNDEAD {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if ty == MT_CYBORG || ty == MT_SPIDER || ty == MT_SKULL {
            dist >>= 1;
        }
        if dist > 200 { dist = 200; }
        if ty == MT_CYBORG && dist > 160 { dist = 160; }
        if self.p_random() < dist {
            return false;
        }
        true
    }

    fn p_move(&mut self, actor: MobjId) -> bool {
        let md = self.mobjs[actor].movedir;
        if md == DI_NODIR {
            return false;
        }
        if !(0..8).contains(&md) {
            panic!("Weird actor->movedir!");
        }
        let a = &self.mobjs[actor];
        let speed = self.mobjinfo[a.type_].speed;
        let tryx = a.x + speed * XSPEED[md as usize];
        let tryy = a.y + speed * YSPEED[md as usize];
        if !self.p_try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.floatok {
                let tf = self.tmfloorz;
                let a = &mut self.mobjs[actor];
                if a.z < tf { a.z += FLOATSPEED; } else { a.z -= FLOATSPEED; }
                a.flags |= MF_INFLOAT;
                return true;
            }
            if self.spechit.is_empty() {
                return false;
            }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            while let Some(ld) = self.spechit.pop() {
                if self.p_use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        } else {
            self.mobjs[actor].flags &= !MF_INFLOAT;
        }
        let a = &mut self.mobjs[actor];
        if a.flags & MF_FLOAT == 0 {
            a.z = a.floorz;
        }
        true
    }

    fn p_try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        self.mobjs[actor].movecount = self.p_random() & 15;
        true
    }

    fn p_new_chase_dir(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { panic!("P_NewChaseDir: called with no target") };
        let olddir = self.mobjs[actor].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.mobjs[t].x - self.mobjs[actor].x;
        let deltay = self.mobjs[t].y - self.mobjs[actor].y;
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT { DI_EAST } else if deltax < -10 * FRACUNIT { DI_WEST } else { DI_NODIR };
        d[2] = if deltay < -10 * FRACUNIT { DI_SOUTH } else if deltay > 10 * FRACUNIT { DI_NORTH } else { DI_NODIR };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            self.mobjs[actor].movedir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            if self.mobjs[actor].movedir != turnaround && self.p_try_walk(actor) {
                return;
            }
        }
        if self.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
            d.swap(1, 2);
        }
        if d[1] == turnaround { d[1] = DI_NODIR; }
        if d[2] == turnaround { d[2] = DI_NODIR; }
        if d[1] != DI_NODIR {
            self.mobjs[actor].movedir = d[1];
            if self.p_try_walk(actor) { return; }
        }
        if d[2] != DI_NODIR {
            self.mobjs[actor].movedir = d[2];
            if self.p_try_walk(actor) { return; }
        }
        if olddir != DI_NODIR {
            self.mobjs[actor].movedir = olddir;
            if self.p_try_walk(actor) { return; }
        }
        if self.p_random() & 1 != 0 {
            for tdir in DI_EAST..=DI_SOUTHEAST {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.p_try_walk(actor) { return; }
                }
            }
        } else {
            let mut tdir = DI_SOUTHEAST;
            while tdir != DI_EAST - 1 {
                if tdir != turnaround {
                    self.mobjs[actor].movedir = tdir;
                    if self.p_try_walk(actor) { return; }
                }
                tdir -= 1;
            }
        }
        if turnaround != DI_NODIR {
            self.mobjs[actor].movedir = turnaround;
            if self.p_try_walk(actor) { return; }
        }
        self.mobjs[actor].movedir = DI_NODIR;
    }

    pub fn p_look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook as usize;
            'body: {
                if !self.playeringame[ll] { break 'body; }
                let cc = c;
                c += 1;
                if cc == 2 || ll as i32 == stop {
                    return false;
                }
                if self.players[ll].health <= 0 { break 'body; }
                let Some(pmo) = self.players[ll].mo else { break 'body };
                if !self.p_check_sight(actor, pmo) { break 'body; }
                if !allaround {
                    let a = &self.mobjs[actor];
                    let p = &self.mobjs[pmo];
                    let an = point_to_angle2(a.x, a.y, p.x, p.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 {
                        let dist = aprox_distance(p.x - a.x, p.y - a.y);
                        if dist > MELEERANGE { break 'body; }
                    }
                }
                self.mobjs[actor].target = Some(pmo);
                return true;
            }
            let a = &mut self.mobjs[actor];
            a.lastlook = (a.lastlook + 1) & 3;
        }
    }

    fn any_other_alive(&self, mo: MobjId) -> bool {
        let ty = self.mobjs[mo].type_;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m2) = *t {
                if m2 != mo && self.mobjs[m2].type_ == ty && self.mobjs[m2].health > 0 {
                    return true;
                }
            }
        }
        false
    }

    pub fn a_keen_die(&mut self, mo: MobjId) {
        self.a_fall(mo);
        if self.any_other_alive(mo) { return; }
        self.ev_do_door_tag(666, DoorType::Open);
    }

    pub fn a_look(&mut self, actor: MobjId) {
        self.mobjs[actor].threshold = 0;
        let sec = self.lv.subsectors[self.mobjs[actor].subsector].sector;
        let targ = self.lv.sectors[sec].soundtarget;
        let mut seeyou = false;
        if let Some(t) = targ {
            if self.mobjs[t].flags & MF_SHOOTABLE != 0 {
                self.mobjs[actor].target = Some(t);
                if self.mobjs[actor].flags & MF_AMBUSH != 0 {
                    if self.p_check_sight(actor, t) { seeyou = true; }
                } else {
                    seeyou = true;
                }
            }
        }
        if !seeyou && !self.p_look_for_players(actor, false) {
            return;
        }
        let info = self.mobjinfo[self.mobjs[actor].type_];
        if info.seesound != 0 {
            let sound = match info.seesound {
                SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + (self.p_random() % 3) as usize,
                SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + (self.p_random() % 2) as usize,
                s => s,
            };
            let ty = self.mobjs[actor].type_;
            if ty == MT_SPIDER || ty == MT_CYBORG {
                self.s_start_sound(None, sound);
            } else {
                self.s_start_sound(Some(actor), sound);
            }
        }
        self.p_set_mobj_state(actor, info.seestate);
    }

    pub fn a_chase(&mut self, actor: MobjId) {
        {
            let a = &mut self.mobjs[actor];
            if a.reactiontime != 0 { a.reactiontime -= 1; }
        }
        if self.mobjs[actor].threshold != 0 {
            let t = self.mobjs[actor].target;
            if t.is_none() || self.mobjs[t.unwrap()].health <= 0 {
                self.mobjs[actor].threshold = 0;
            } else {
                self.mobjs[actor].threshold -= 1;
            }
        }
        {
            let a = &mut self.mobjs[actor];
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
        let info = self.mobjinfo[self.mobjs[actor].type_];
        let t = self.mobjs[actor].target;
        if t.is_none() || self.mobjs[t.unwrap()].flags & MF_SHOOTABLE == 0 {
            if self.p_look_for_players(actor, true) { return; }
            self.p_set_mobj_state(actor, info.spawnstate);
            return;
        }
        let t = t.unwrap();
        if self.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.p_new_chase_dir(actor);
            }
            return;
        }
        if info.meleestate != S_NULL && self.p_check_melee_range(actor) {
            if info.attacksound != 0 {
                self.s_start_sound(Some(actor), info.attacksound);
            }
            self.p_set_mobj_state(actor, info.meleestate);
            return;
        }
        'nomissile: {
            if info.missilestate != S_NULL {
                if self.gameskill < 4 && !self.fastparm && self.mobjs[actor].movecount != 0 {
                    break 'nomissile;
                }
                if !self.p_check_missile_range(actor) {
                    break 'nomissile;
                }
                self.p_set_mobj_state(actor, info.missilestate);
                self.mobjs[actor].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.mobjs[actor].threshold == 0 && !self.p_check_sight(actor, t) {
            if self.p_look_for_players(actor, true) { return; }
        }
        self.mobjs[actor].movecount -= 1;
        if self.mobjs[actor].movecount < 0 || !self.p_move(actor) {
            self.p_new_chase_dir(actor);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.s_start_sound(Some(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let a = &self.mobjs[actor];
        let ang = point_to_angle2(a.x, a.y, tx, ty);
        self.mobjs[actor].angle = ang;
        if tf & MF_SHADOW != 0 {
            let r1 = self.p_random();
            let r2 = self.p_random();
            self.mobjs[actor].angle = ang.wrapping_add(((r1 - r2) << 21) as u32);
        }
    }

    pub fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor].angle;
        let slope = self.p_aim_line_attack(actor, angle, MISSILERANGE);
        self.s_start_sound(Some(actor), SFX_PISTOL);
        let r1 = self.p_random();
        let r2 = self.p_random();
        angle = angle.wrapping_add(((r1 - r2) << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    pub fn a_spos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() { return; }
        self.s_start_sound(Some(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.p_aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 {
            let r1 = self.p_random();
            let r2 = self.p_random();
            let angle = bangle.wrapping_add(((r1 - r2) << 20) as u32);
            let damage = ((self.p_random() % 5) + 1) * 3;
            self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    pub fn a_cpos_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() { return; }
        self.s_start_sound(Some(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.p_aim_line_attack(actor, bangle, MISSILERANGE);
        let r1 = self.p_random();
        let r2 = self.p_random();
        let angle = bangle.wrapping_add(((r1 - r2) << 20) as u32);
        let damage = ((self.p_random() % 5) + 1) * 3;
        self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn refire_common(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.p_random() < chance { return; }
        let t = self.mobjs[actor].target;
        let lost = match t {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.p_check_sight(actor, t),
        };
        if lost {
            let ss = self.mobjinfo[self.mobjs[actor].type_].seestate;
            self.p_set_mobj_state(actor, ss);
        }
    }
    pub fn a_cpos_refire(&mut self, actor: MobjId) { self.refire_common(actor, 40); }
    pub fn a_spid_refire(&mut self, actor: MobjId) { self.refire_common(actor, 10); }

    pub fn a_bspi_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.p_spawn_missile(actor, t, MT_ARACHPLAZ);
    }

    pub fn a_troop_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            self.s_start_sound(Some(actor), SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 3;
            self.p_damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.p_spawn_missile(actor, t, MT_TROOPSHOT);
    }

    pub fn a_sarg_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 4;
            self.p_damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    pub fn a_head_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            let damage = (self.p_random() % 6 + 1) * 10;
            self.p_damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.p_spawn_missile(actor, t, MT_HEADSHOT);
    }

    pub fn a_cyber_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.p_spawn_missile(actor, t, MT_ROCKET);
    }

    pub fn a_bruis_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        if self.p_check_melee_range(actor) {
            self.s_start_sound(Some(actor), SFX_CLAW);
            let damage = (self.p_random() % 8 + 1) * 10;
            self.p_damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.p_spawn_missile(actor, t, MT_BRUISERSHOT);
    }

    pub fn a_skel_missile(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        self.mobjs[actor].z += 16 * FRACUNIT;
        let mo = self.p_spawn_missile(actor, t, MT_TRACER);
        self.mobjs[actor].z -= 16 * FRACUNIT;
        let m = &mut self.mobjs[mo];
        m.x += m.momx;
        m.y += m.momy;
        m.tracer = Some(t);
    }

    pub fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 { return; }
        let (x, y, z, mx, my) = { let a = &self.mobjs[actor]; (a.x, a.y, a.z, a.momx, a.momy) };
        self.p_spawn_puff(x, y, z);
        let th = self.p_spawn_mobj(x - mx, y - my, z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        let Some(dest) = self.mobjs[actor].tracer else { return };
        if self.mobjs[dest].health <= 0 { return; }
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let exact = point_to_angle2(x, y, dx, dy);
        let a = &mut self.mobjs[actor];
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = a.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(a.angle) < 0x8000_0000 { a.angle = exact; }
            } else {
                a.angle = a.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(a.angle) > 0x8000_0000 { a.angle = exact; }
            }
        }
        let ex = (a.angle >> ANGLETOFINESHIFT) as usize;
        let speed = self.mobjinfo[a.type_].speed;
        a.momx = fixed_mul(speed, finecosine(ex));
        a.momy = fixed_mul(speed, finesine(ex));
        let mut dist = aprox_distance(dx - a.x, dy - a.y);
        dist /= speed;
        if dist < 1 { dist = 1; }
        let slope = (dz + 40 * FRACUNIT - a.z) / dist;
        if slope < a.momz { a.momz -= FRACUNIT / 8; } else { a.momz += FRACUNIT / 8; }
    }

    pub fn a_skel_whoosh(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        self.s_start_sound(Some(actor), SFX_SKESWG);
    }

    pub fn a_skel_fist(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            let damage = ((self.p_random() % 10) + 1) * 6;
            self.s_start_sound(Some(actor), SFX_SKEPCH);
            self.p_damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    fn pit_vile_check(g: &mut Game, thing: MobjId) -> bool {
        let t = &g.mobjs[thing];
        if t.flags & MF_CORPSE == 0 { return true; }
        if t.tics != -1 { return true; }
        let info = g.mobjinfo[t.type_];
        if info.raisestate == S_NULL { return true; }
        let maxdist = info.radius + g.mobjinfo[MT_VILE].radius;
        if (t.x - g.viletryx).wrapping_abs() > maxdist || (t.y - g.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        g.corpsehit = Some(thing);
        {
            let t = &mut g.mobjs[thing];
            t.momx = 0;
            t.momy = 0;
            t.height <<= 2;
        }
        let (x, y) = (g.mobjs[thing].x, g.mobjs[thing].y);
        let check = g.p_check_position(thing, x, y);
        g.mobjs[thing].height >>= 2;
        if !check { return true; }
        false
    }

    pub fn a_vile_chase(&mut self, actor: MobjId) {
        let md = self.mobjs[actor].movedir;
        if md != DI_NODIR {
            let a = &self.mobjs[actor];
            let speed = self.mobjinfo[a.type_].speed;
            self.viletryx = a.x + speed * XSPEED[md as usize];
            self.viletryy = a.y + speed * YSPEED[md as usize];
            let xl = (self.viletryx - self.lv.bmaporgx - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = (self.viletryx - self.lv.bmaporgx + MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = (self.viletryy - self.lv.bmaporgy - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = (self.viletryy - self.lv.bmaporgy + MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.vileobj = actor;
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things_iterator(bx, by, Game::pit_vile_check) {
                        let ch = self.corpsehit.unwrap();
                        let temp = self.mobjs[actor].target;
                        self.mobjs[actor].target = Some(ch);
                        self.a_face_target(actor);
                        self.mobjs[actor].target = temp;
                        self.p_set_mobj_state(actor, S_VILE_HEAL1);
                        self.s_start_sound(Some(ch), SFX_SLOP);
                        let info = self.mobjinfo[self.mobjs[ch].type_];
                        self.p_set_mobj_state(ch, info.raisestate);
                        let c = &mut self.mobjs[ch];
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

    pub fn a_vile_start(&mut self, actor: MobjId) { self.s_start_sound(Some(actor), SFX_VILATK); }
    pub fn a_start_fire(&mut self, actor: MobjId) { self.s_start_sound(Some(actor), SFX_FLAMST); self.a_fire(actor); }
    pub fn a_fire_crackle(&mut self, actor: MobjId) { self.s_start_sound(Some(actor), SFX_FLAME); self.a_fire(actor); }

    pub fn a_fire(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].tracer else { return };
        let Some(t) = self.mobjs[actor].target else { return };
        if !self.p_check_sight(t, dest) { return; }
        let d = &self.mobjs[dest];
        let an = (d.angle >> ANGLETOFINESHIFT) as usize;
        let (dx, dy, dz) = (d.x, d.y, d.z);
        self.unset_thing_position(actor);
        let a = &mut self.mobjs[actor];
        a.x = dx + fixed_mul(24 * FRACUNIT, finecosine(an));
        a.y = dy + fixed_mul(24 * FRACUNIT, finesine(an));
        a.z = dz;
        self.set_thing_position(actor);
    }

    pub fn a_vile_target(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.p_spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    pub fn a_vile_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mobjs[actor].target else { return };
        self.a_face_target(actor);
        if !self.p_check_sight(actor, t) { return; }
        self.s_start_sound(Some(actor), SFX_BAREXP);
        self.p_damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.mobjinfo[self.mobjs[t].type_].mass;
        self.mobjs[t].momz = 1000 * FRACUNIT / mass;
        let an = (self.mobjs[actor].angle >> ANGLETOFINESHIFT) as usize;
        let Some(fire) = self.mobjs[actor].tracer else { return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[fire].x = tx - fixed_mul(24 * FRACUNIT, finecosine(an));
        self.mobjs[fire].y = ty - fixed_mul(24 * FRACUNIT, finesine(an));
        self.p_radius_attack(fire, Some(actor), 70);
    }

    pub fn a_fat_raise(&mut self, actor: MobjId) {
        self.a_face_target(actor);
        self.s_start_sound(Some(actor), SFX_MANATK);
    }

    fn fat_turn(&mut self, mo: MobjId) {
        let m = &mut self.mobjs[mo];
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        let speed = self.mobjinfo[m.type_].speed;
        m.momx = fixed_mul(speed, finecosine(an));
        m.momy = fixed_mul(speed, finesine(an));
    }

    pub fn a_fat_attack1(&mut self, actor: MobjId) {
        self.a_face_target(actor);
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
        self.p_spawn_missile(actor, t, MT_FATSHOT);
        let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(FATSPREAD);
        self.fat_turn(mo);
    }

    pub fn a_fat_attack2(&mut self, actor: MobjId) {
        self.a_face_target(actor);
        let Some(t) = self.mobjs[actor].target else { return };
        self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
        self.p_spawn_missile(actor, t, MT_FATSHOT);
        let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_sub(FATSPREAD * 2);
        self.fat_turn(mo);
    }

    pub fn a_fat_attack3(&mut self, actor: MobjId) {
        self.a_face_target(actor);
        let Some(t) = self.mobjs[actor].target else { return };
        let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_sub(FATSPREAD / 2);
        self.fat_turn(mo);
        let mo = self.p_spawn_missile(actor, t, MT_FATSHOT);
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(FATSPREAD / 2);
        self.fat_turn(mo);
    }

    pub fn a_skull_attack(&mut self, actor: MobjId) {
        let Some(dest) = self.mobjs[actor].target else { return };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let snd = self.mobjinfo[self.mobjs[actor].type_].attacksound;
        self.s_start_sound(Some(actor), snd);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = { let d = &self.mobjs[dest]; (d.x, d.y, d.z, d.height) };
        let a = &mut self.mobjs[actor];
        let an = (a.angle >> ANGLETOFINESHIFT) as usize;
        a.momx = fixed_mul(SKULLSPEED, finecosine(an));
        a.momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = aprox_distance(dx - a.x, dy - a.y);
        dist /= SKULLSPEED;
        if dist < 1 { dist = 1; }
        a.momz = (dz + (dh >> 1) - a.z) / dist;
    }

    fn a_pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let mut count = 0;
        for t in self.thinkers.iter() {
            if let Thinker::Mobj(m) = *t {
                if self.mobjs[m].type_ == MT_SKULL { count += 1; }
            }
        }
        if count > 20 { return; }
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let a = &self.mobjs[actor];
        let prestep = 4 * FRACUNIT + 3 * (self.mobjinfo[a.type_].radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let x = a.x + fixed_mul(prestep, finecosine(an));
        let y = a.y + fixed_mul(prestep, finesine(an));
        let z = a.z + 8 * FRACUNIT;
        let newmobj = self.p_spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        if !self.p_try_move(newmobj, nx, ny) {
            self.p_damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[newmobj].target = self.mobjs[actor].target;
        self.a_skull_attack(newmobj);
    }

    pub fn a_pain_attack(&mut self, actor: MobjId) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        let a = self.mobjs[actor].angle;
        self.a_pain_shoot_skull(actor, a);
    }

    pub fn a_pain_die(&mut self, actor: MobjId) {
        self.a_fall(actor);
        let a = self.mobjs[actor].angle;
        self.a_pain_shoot_skull(actor, a.wrapping_add(ANG90));
        self.a_pain_shoot_skull(actor, a.wrapping_add(ANG180));
        self.a_pain_shoot_skull(actor, a.wrapping_add(ANG270));
    }

    pub fn a_scream(&mut self, actor: MobjId) {
        let ds = self.mobjinfo[self.mobjs[actor].type_].deathsound;
        let sound = match ds {
            0 => return,
            SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + (self.p_random() % 3) as usize,
            SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + (self.p_random() % 2) as usize,
            s => s,
        };
        let ty = self.mobjs[actor].type_;
        if ty == MT_SPIDER || ty == MT_CYBORG {
            self.s_start_sound(None, sound);
        } else {
            self.s_start_sound(Some(actor), sound);
        }
    }

    pub fn a_xscream(&mut self, actor: MobjId) { self.s_start_sound(Some(actor), SFX_SLOP); }
    pub fn a_pain(&mut self, actor: MobjId) {
        let ps = self.mobjinfo[self.mobjs[actor].type_].painsound;
        if ps != 0 { self.s_start_sound(Some(actor), ps); }
    }
    pub fn a_fall(&mut self, actor: MobjId) { self.mobjs[actor].flags &= !MF_SOLID; }
    pub fn a_explode(&mut self, actor: MobjId) {
        let t = self.mobjs[actor].target;
        self.p_radius_attack(actor, t, 128);
    }

    pub fn a_boss_death(&mut self, mo: MobjId) {
        let ty = self.mobjs[mo].type_;
        if self.commercial() {
            if self.gamemap != 7 { return; }
            if ty != MT_FATSO && ty != MT_BABY { return; }
        } else if self.gamemode != GameMode::Retail {
            if self.gamemap != 8 { return; }
            if ty == MT_BRUISER && self.gameepisode != 1 { return; }
        } else {
            match self.gameepisode {
                1 => { if self.gamemap != 8 || ty != MT_BRUISER { return; } }
                2 => { if self.gamemap != 8 || ty != MT_CYBORG { return; } }
                3 => { if self.gamemap != 8 || ty != MT_SPIDER { return; } }
                4 => match self.gamemap {
                    6 => { if ty != MT_CYBORG { return; } }
                    8 => { if ty != MT_SPIDER { return; } }
                    _ => return,
                },
                _ => { if self.gamemap != 8 { return; } }
            }
        }
        let mut alive = false;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].health > 0 { alive = true; break; }
        }
        if !alive { return; }
        if self.any_other_alive(mo) { return; }
        if self.commercial() {
            if self.gamemap == 7 {
                if ty == MT_FATSO {
                    self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest);
                    return;
                }
                if ty == MT_BABY {
                    self.ev_do_floor_tag(667, FloorType::RaiseToTexture);
                    return;
                }
            }
        } else {
            match self.gameepisode {
                1 => {
                    self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest);
                    return;
                }
                4 => match self.gamemap {
                    6 => { self.ev_do_door_tag(666, DoorType::BlazeOpen); return; }
                    8 => { self.ev_do_floor_tag(666, FloorType::LowerFloorToLowest); return; }
                    _ => {}
                },
                _ => {}
            }
        }
        self.g_exit_level();
    }

    pub fn a_hoof(&mut self, mo: MobjId) { self.s_start_sound(Some(mo), SFX_HOOF); self.a_chase(mo); }
    pub fn a_metal(&mut self, mo: MobjId) { self.s_start_sound(Some(mo), SFX_METAL); self.a_chase(mo); }
    pub fn a_baby_metal(&mut self, mo: MobjId) { self.s_start_sound(Some(mo), SFX_BSPWLK); self.a_chase(mo); }

    pub fn a_brain_awake(&mut self, _mo: MobjId) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for i in 0..self.thinkers.len() {
            if let Thinker::Mobj(m) = self.thinkers[i] {
                if self.mobjs[m].type_ == MT_BOSSTARGET {
                    self.braintargets.push(m);
                }
            }
        }
        self.s_start_sound(None, SFX_BOSSIT);
    }
    pub fn a_brain_pain(&mut self, _mo: MobjId) { self.s_start_sound(None, SFX_BOSPN); }

    pub fn a_brain_scream(&mut self, mo: MobjId) {
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut x = mx - 196 * FRACUNIT;
        while x < mx + 320 * FRACUNIT {
            let y = my - 320 * FRACUNIT;
            let z = 128 + self.p_random() * 2 * FRACUNIT;
            let th = self.p_spawn_mobj(x, y, z, MT_ROCKET);
            self.mobjs[th].momz = self.p_random() * 512;
            self.p_set_mobj_state(th, S_BRAINEXPLODE1);
            let r = self.p_random() & 7;
            self.mobjs[th].tics -= r;
            if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
            x += FRACUNIT * 8;
        }
        self.s_start_sound(None, SFX_BOSDTH);
    }

    pub fn a_brain_explode(&mut self, mo: MobjId) {
        let r1 = self.p_random();
        let r2 = self.p_random();
        let x = self.mobjs[mo].x + (r1 - r2) * 2048;
        let y = self.mobjs[mo].y;
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.p_spawn_mobj(x, y, z, MT_ROCKET);
        self.mobjs[th].momz = self.p_random() * 512;
        self.p_set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
    }

    pub fn a_brain_die(&mut self, _mo: MobjId) { self.g_exit_level(); }

    pub fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy { return; }
        if self.braintargets.is_empty() { return; }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let newmobj = self.p_spawn_missile(mo, targ, MT_SPAWNSHOT);
        self.mobjs[newmobj].target = Some(targ);
        let n = &self.mobjs[newmobj];
        let tics = self.states[n.state].tics;
        if n.momy != 0 && tics != 0 {
            self.mobjs[newmobj].reactiontime = ((self.mobjs[targ].y - self.mobjs[mo].y) / self.mobjs[newmobj].momy) / tics;
        }
        self.s_start_sound(None, SFX_BOSPIT);
    }

    pub fn a_spawn_sound(&mut self, mo: MobjId) {
        self.s_start_sound(Some(mo), SFX_BOSCUB);
        self.a_spawn_fly(mo);
    }

    pub fn a_spawn_fly(&mut self, mo: MobjId) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 { return; }
        let Some(targ) = self.mobjs[mo].target else { return };
        let (tx, ty, tz) = (self.mobjs[targ].x, self.mobjs[targ].y, self.mobjs[targ].z);
        let fog = self.p_spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.s_start_sound(Some(fog), SFX_TELEPT);
        let r = self.p_random();
        let type_ = if r < 50 { MT_TROOP } else if r < 90 { MT_SERGEANT } else if r < 120 { MT_SHADOWS }
            else if r < 130 { MT_PAIN } else if r < 160 { MT_HEAD } else if r < 162 { MT_VILE }
            else if r < 172 { MT_UNDEAD } else if r < 192 { MT_BABY } else if r < 222 { MT_FATSO }
            else if r < 246 { MT_KNIGHT } else { MT_BRUISER };
        let newmobj = self.p_spawn_mobj(tx, ty, tz, type_);
        if self.p_look_for_players(newmobj, true) {
            let ss = self.mobjinfo[type_].seestate;
            self.p_set_mobj_state(newmobj, ss);
        }
        let (nx, ny) = (self.mobjs[newmobj].x, self.mobjs[newmobj].y);
        self.p_teleport_move(newmobj, nx, ny);
        self.p_remove_mobj(mo);
    }

    pub fn a_player_scream(&mut self, mo: MobjId) {
        let mut sound = SFX_PLDETH;
        if self.commercial() && self.mobjs[mo].health < -50 {
            sound = SFX_PDIEHI;
        }
        self.s_start_sound(Some(mo), sound);
    }

    pub fn call_mobj_action(&mut self, a: Action, mo: MobjId) {
        use Action::*;
        match a {
            Look => self.a_look(mo),
            Chase => self.a_chase(mo),
            FaceTarget => self.a_face_target(mo),
            PosAttack => self.a_pos_attack(mo),
            Scream => self.a_scream(mo),
            SPosAttack => self.a_spos_attack(mo),
            VileChase => self.a_vile_chase(mo),
            VileStart => self.a_vile_start(mo),
            VileTarget => self.a_vile_target(mo),
            VileAttack => self.a_vile_attack(mo),
            StartFire => self.a_start_fire(mo),
            Fire => self.a_fire(mo),
            FireCrackle => self.a_fire_crackle(mo),
            Tracer => self.a_tracer(mo),
            SkelWhoosh => self.a_skel_whoosh(mo),
            SkelFist => self.a_skel_fist(mo),
            SkelMissile => self.a_skel_missile(mo),
            FatRaise => self.a_fat_raise(mo),
            FatAttack1 => self.a_fat_attack1(mo),
            FatAttack2 => self.a_fat_attack2(mo),
            FatAttack3 => self.a_fat_attack3(mo),
            BossDeath => self.a_boss_death(mo),
            CPosAttack => self.a_cpos_attack(mo),
            CPosRefire => self.a_cpos_refire(mo),
            TroopAttack => self.a_troop_attack(mo),
            SargAttack => self.a_sarg_attack(mo),
            HeadAttack => self.a_head_attack(mo),
            BruisAttack => self.a_bruis_attack(mo),
            SkullAttack => self.a_skull_attack(mo),
            Metal => self.a_metal(mo),
            SpidRefire => self.a_spid_refire(mo),
            BabyMetal => self.a_baby_metal(mo),
            BspiAttack => self.a_bspi_attack(mo),
            Hoof => self.a_hoof(mo),
            CyberAttack => self.a_cyber_attack(mo),
            PainAttack => self.a_pain_attack(mo),
            PainDie => self.a_pain_die(mo),
            KeenDie => self.a_keen_die(mo),
            BrainPain => self.a_brain_pain(mo),
            BrainScream => self.a_brain_scream(mo),
            BrainDie => self.a_brain_die(mo),
            BrainAwake => self.a_brain_awake(mo),
            BrainSpit => self.a_brain_spit(mo),
            SpawnSound => self.a_spawn_sound(mo),
            SpawnFly => self.a_spawn_fly(mo),
            BrainExplode => self.a_brain_explode(mo),
            XScream => self.a_xscream(mo),
            Pain => self.a_pain(mo),
            Fall => self.a_fall(mo),
            Explode => self.a_explode(mo),
            PlayerScream => self.a_player_scream(mo),
            BFGSpray => self.a_bfg_spray(mo),
            _ => {}
        }
    }
}
