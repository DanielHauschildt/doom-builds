//! Monsters (chapter 06).
#![allow(dead_code)]
use super::*;
use super::maputl::MAPBLOCKSHIFT;

pub const DI_NODIR: i32 = 8;
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const S_VILE_HEAL1: usize = 266;
const S_BRAINEXPLODE1: usize = 799;
const FATSPREAD: u32 = 0x0800_0000;
const SKULLSPEED: i32 = 20 * FRACUNIT;

impl Game {
    // ---------------- noise (§1) ----------------
    pub fn noise_alert(&mut self, target: Mid, emitter: Mid) {
        self.m.soundtarget = Some(target);
        self.m.validcount += 1;
        let s = self.sector_of(emitter);
        self.recursive_sound(s, 0);
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let vc = self.m.validcount;
        {
            let s = &self.lv.sectors[sec];
            if s.validcount == vc && s.soundtraversed <= soundblocks + 1 { return; }
        }
        {
            let s = &mut self.lv.sectors[sec];
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
            s.soundtarget = self.m.soundtarget;
        }
        let n = self.lv.sectors[sec].linecount;
        for i in 0..n {
            let li = self.lv.sec_line(sec, i);
            let l = &self.lv.lines[li];
            if l.flags & ML_TWOSIDED == 0 { continue; }
            if l.sidenum[1] == -1 { continue; }
            let f = &self.lv.sectors[l.frontsector];
            let b = &self.lv.sectors[l.backsector.unwrap_or(l.frontsector)];
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 { continue; }
            let s0 = self.lv.sides[l.sidenum[0] as usize].sector;
            let other = if s0 == sec { self.lv.sides[l.sidenum[1] as usize].sector } else { s0 };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 { self.recursive_sound(other, 1); }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    // ---------------- checks ----------------
    pub fn check_melee_range(&mut self, actor: Mid) -> bool {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return false };
        let a = &self.mobjs[actor];
        let pl = &self.mobjs[t];
        let dist = approx_distance(pl.x.wrapping_sub(a.x), pl.y.wrapping_sub(a.y));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.mobjinfo[pl.typ].radius { return false; }
        self.check_sight(actor, t)
    }

    fn check_missile_range(&mut self, actor: Mid) -> bool {
        let t = self.mobjs[actor].target.unwrap();
        if !self.check_sight(actor, t) { return false; }
        if self.mobjs[actor].flags & MF_JUSTHIT != 0 {
            self.mobjs[actor].flags &= !MF_JUSTHIT;
            return true;
        }
        let a = &self.mobjs[actor];
        if a.reactiontime != 0 { return false; }
        let tg = &self.mobjs[t];
        let mut dist = approx_distance(a.x.wrapping_sub(tg.x), a.y.wrapping_sub(tg.y)).wrapping_sub(64 * FRACUNIT);
        if self.mobjinfo[a.typ].meleestate == 0 { dist = dist.wrapping_sub(128 * FRACUNIT); }
        dist >>= 16;
        let ty = a.typ;
        if ty == MT_VILE && dist > 14 * 64 { return false; }
        if ty == MT_UNDEAD {
            if dist < 196 { return false; }
            dist >>= 1;
        }
        if ty == MT_CYBORG || ty == MT_SPIDER || ty == MT_SKULL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if ty == MT_CYBORG && dist > 160 { dist = 160; }
        if self.rng.p() < dist { return false; }
        true
    }

    // ---------------- walking (§4) ----------------
    fn p_move(&mut self, actor: Mid) -> bool {
        let dir = self.mobjs[actor].movedir;
        if dir == DI_NODIR { return false; }
        if !(0..8).contains(&dir) { crate::fatal("Weird actor->movedir!"); }
        let a = &self.mobjs[actor];
        let speed = self.mobjinfo[a.typ].speed;
        let tryx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mobjs[actor].flags & MF_FLOAT != 0 && self.m.floatok {
                let m = &mut self.mobjs[actor];
                if m.z < self.m.tmfloorz { m.z += FLOATSPEED_E; } else { m.z -= FLOATSPEED_E; }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.m.numspechit <= 0 { return false; }
            self.mobjs[actor].movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.m.numspechit;
                self.m.numspechit -= 1;
                if n <= 0 { break; }
                let idx = self.m.numspechit as usize;
                if idx >= self.m.spechit.len() { break; }
                let ld = self.m.spechit[idx];
                if self.use_special_line(actor, ld, 0) { good = true; }
            }
            return good;
        }
        self.mobjs[actor].flags &= !MF_INFLOAT;
        if self.mobjs[actor].flags & MF_FLOAT == 0 {
            let m = &mut self.mobjs[actor];
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, actor: Mid) -> bool {
        if !self.p_move(actor) { return false; }
        self.mobjs[actor].movecount = self.rng.p() & 15;
        true
    }

    fn new_chase_dir(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => crate::fatal("P_NewChaseDir: called with no target") };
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
        if self.rng.p() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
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
        if self.rng.p() & 1 != 0 {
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

    pub fn look_for_players(&mut self, actor: Mid, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[actor].lastlook - 1) & 3;
        loop {
            let ll = self.mobjs[actor].lastlook;
            if self.playeringame[ll as usize] {
                let cc = c;
                c += 1;
                if cc == 2 || ll == stop { return false; }
                let p = ll as usize;
                let ok = 'chk: {
                    if self.players[p].health <= 0 { break 'chk false; }
                    let pm = match self.players[p].mo { Some(m) => m, None => break 'chk false };
                    if !self.check_sight(actor, pm) { break 'chk false; }
                    if !allaround {
                        let a = &self.mobjs[actor];
                        let pmo = &self.mobjs[pm];
                        let an = point_to_angle2(a.x, a.y, pmo.x, pmo.y).wrapping_sub(a.angle);
                        if an > ANG90 && an < ANG270 {
                            let dist = approx_distance(pmo.x.wrapping_sub(a.x), pmo.y.wrapping_sub(a.y));
                            if dist > MELEERANGE { break 'chk false; }
                        }
                    }
                    self.mobjs[actor].target = Some(pm);
                    true
                };
                if ok { return true; }
            }
            self.mobjs[actor].lastlook = (self.mobjs[actor].lastlook + 1) & 3;
        }
    }

    fn see_sound(&mut self, actor: Mid) {
        let ss = self.info(actor).seesound;
        if ss == 0 { return; }
        let p1 = sound_num("posit1");
        let b1 = sound_num("bgsit1");
        let sound = if ss >= p1 && ss <= p1 + 2 { p1 + self.rng.p() % 3 } else if ss == b1 || ss == b1 + 1 { b1 + self.rng.p() % 2 } else { ss };
        let ty = self.mobjs[actor].typ;
        if ty == MT_SPIDER || ty == MT_CYBORG { self.start_sound(None, sound); } else { self.start_sound(Some(actor), sound); }
    }

    pub fn a_look(&mut self, actor: Mid) {
        self.mobjs[actor].threshold = 0;
        let sec = self.sector_of(actor);
        let targ = self.lv.sectors[sec].soundtarget;
        let mut seen = false;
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
        if !seen && !self.look_for_players(actor, false) { return; }
        self.see_sound(actor);
        let st = self.info(actor).seestate as usize;
        self.set_mobj_state(actor, st);
    }

    pub fn a_chase(&mut self, actor: Mid) {
        {
            let a = &mut self.mobjs[actor];
            if a.reactiontime != 0 { a.reactiontime -= 1; }
        }
        if self.mobjs[actor].threshold != 0 {
            let dead = match self.mobjs[actor].target { None => true, Some(t) => self.mobjs[t].health <= 0 };
            if dead { self.mobjs[actor].threshold = 0; } else { self.mobjs[actor].threshold -= 1; }
        }
        {
            let a = &mut self.mobjs[actor];
            if a.movedir < 8 {
                a.angle &= 7 << 29;
                let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
                if delta > 0 { a.angle = a.angle.wrapping_sub(ANG90 / 2); } else if delta < 0 { a.angle = a.angle.wrapping_add(ANG90 / 2); }
            }
        }
        let tgt_ok = match self.mobjs[actor].target { Some(t) => self.mobjs[t].flags & MF_SHOOTABLE != 0, None => false };
        if !tgt_ok {
            if self.look_for_players(actor, true) { return; }
            let st = self.info(actor).spawnstate as usize;
            self.set_mobj_state(actor, st);
            return;
        }
        if self.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[actor].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm { self.new_chase_dir(actor); }
            return;
        }
        let info = *self.info(actor);
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 { self.start_sound(Some(actor), info.attacksound); }
            self.set_mobj_state(actor, info.meleestate as usize);
            return;
        }
        'nomissile: {
            if info.missilestate != 0 {
                if self.gameskill < 4 && !self.fastparm && self.mobjs[actor].movecount != 0 { break 'nomissile; }
                if !self.check_missile_range(actor) { break 'nomissile; }
                self.set_mobj_state(actor, info.missilestate as usize);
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
        if info.activesound != 0 && self.rng.p() < 3 {
            self.start_sound(Some(actor), info.activesound);
        }
    }

    pub fn a_face_target(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.mobjs[actor].flags &= !MF_AMBUSH;
        let (ax, ay) = (self.mobjs[actor].x, self.mobjs[actor].y);
        let (tx, ty, tf) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let mut an = point_to_angle2(ax, ay, tx, ty);
        if tf & MF_SHADOW != 0 { an = an.wrapping_add(self.rng.spread(21) as u32); }
        self.mobjs[actor].angle = an;
    }

    pub fn a_pos_attack(&mut self, actor: Mid) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        let mut angle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound(Some(actor), sound_num("pistol"));
        angle = angle.wrapping_add(self.rng.spread(20) as u32);
        let damage = ((self.rng.p() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    pub fn a_spos_attack(&mut self, actor: Mid) {
        if self.mobjs[actor].target.is_none() { return; }
        self.start_sound(Some(actor), sound_num("shotgn"));
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..3 {
            let angle = bangle.wrapping_add(self.rng.spread(20) as u32);
            let damage = ((self.rng.p() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    pub fn a_cpos_attack(&mut self, actor: Mid) {
        if self.mobjs[actor].target.is_none() { return; }
        self.start_sound(Some(actor), sound_num("shotgn"));
        self.a_face_target(actor);
        let bangle = self.mobjs[actor].angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        let angle = bangle.wrapping_add(self.rng.spread(20) as u32);
        let damage = ((self.rng.p() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn refire(&mut self, actor: Mid, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p() < chance { return; }
        let lost = match self.mobjs[actor].target {
            None => true,
            Some(t) => self.mobjs[t].health <= 0 || !self.check_sight(actor, t),
        };
        if lost {
            let st = self.info(actor).seestate as usize;
            self.set_mobj_state(actor, st);
        }
    }
    pub fn a_cpos_refire(&mut self, actor: Mid) { self.refire(actor, 40) }
    pub fn a_spid_refire(&mut self, actor: Mid) { self.refire(actor, 10) }

    pub fn a_bspi_attack(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        self.spawn_missile(actor, Some(t), MT_ARACHPLAZ);
    }

    pub fn a_troop_attack(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            self.start_sound(Some(actor), sound_num("claw"));
            let damage = (self.rng.p() % 8 + 1) * 3;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_TROOPSHOT);
    }

    pub fn a_sarg_attack(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.rng.p() % 10) + 1) * 4;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    pub fn a_head_attack(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = (self.rng.p() % 6 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_HEADSHOT);
    }

    pub fn a_cyber_attack(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        self.spawn_missile(actor, Some(t), MT_ROCKET);
    }

    pub fn a_bruis_attack(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        if self.check_melee_range(actor) {
            self.start_sound(Some(actor), sound_num("claw"));
            let damage = (self.rng.p() % 8 + 1) * 10;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        self.spawn_missile(actor, Some(t), MT_BRUISERSHOT);
    }

    pub fn a_skel_missile(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        self.mobjs[actor].z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, Some(t), MT_TRACER);
        self.mobjs[actor].z -= 16 * FRACUNIT;
        let m = &mut self.mobjs[mo];
        m.x = m.x.wrapping_add(m.momx);
        m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    pub fn a_tracer(&mut self, actor: Mid) {
        if self.gametic & 3 != 0 { return; }
        let (x, y, z) = (self.mobjs[actor].x, self.mobjs[actor].y, self.mobjs[actor].z);
        self.spawn_puff(x, y, z);
        let (mx, my) = (self.mobjs[actor].momx, self.mobjs[actor].momy);
        let th = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.rng.p() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        let dest = match self.mobjs[actor].tracer { Some(d) => d, None => return };
        if self.mobjs[dest].health <= 0 { return; }
        let (dx, dy, dz) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z);
        let exact = point_to_angle2(x, y, dx, dy);
        let a = &mut self.mobjs[actor];
        if exact != a.angle {
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = a.angle.wrapping_sub(0x0C00_0000);
                if exact.wrapping_sub(a.angle) < 0x8000_0000 { a.angle = exact; }
            } else {
                a.angle = a.angle.wrapping_add(0x0C00_0000);
                if exact.wrapping_sub(a.angle) > 0x8000_0000 { a.angle = exact; }
            }
        }
        let speed = self.mobjinfo[a.typ].speed;
        a.momx = fmul(speed, cos_a(a.angle));
        a.momy = fmul(speed, sin_a(a.angle));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z) / dist;
        if slope < a.momz { a.momz -= FRACUNIT / 8; } else { a.momz += FRACUNIT / 8; }
    }

    pub fn a_skel_whoosh(&mut self, actor: Mid) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        self.start_sound(Some(actor), sound_num("skeswg"));
    }

    pub fn a_skel_fist(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if self.check_melee_range(actor) {
            let damage = ((self.rng.p() % 10) + 1) * 6;
            self.start_sound(Some(actor), sound_num("skepch"));
            self.damage_mobj(t, Some(actor), Some(actor), damage);
        }
    }

    pub fn a_fat_raise(&mut self, actor: Mid) {
        self.a_face_target(actor);
        self.start_sound(Some(actor), sound_num("manatk"));
    }

    fn turn_shot(&mut self, mo: Mid, delta: u32) {
        let m = &mut self.mobjs[mo];
        m.angle = m.angle.wrapping_add(delta);
        let speed = self.mobjinfo[m.typ].speed;
        m.momx = fmul(speed, cos_a(m.angle));
        m.momy = fmul(speed, sin_a(m.angle));
    }

    pub fn a_fat_attack1(&mut self, actor: Mid) {
        self.a_face_target(actor);
        self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_add(FATSPREAD);
        let t = self.mobjs[actor].target;
        self.spawn_missile(actor, t, MT_FATSHOT);
        let mo = self.spawn_missile(actor, t, MT_FATSHOT);
        self.turn_shot(mo, FATSPREAD);
    }
    pub fn a_fat_attack2(&mut self, actor: Mid) {
        self.a_face_target(actor);
        self.mobjs[actor].angle = self.mobjs[actor].angle.wrapping_sub(FATSPREAD);
        let t = self.mobjs[actor].target;
        self.spawn_missile(actor, t, MT_FATSHOT);
        let mo = self.spawn_missile(actor, t, MT_FATSHOT);
        self.turn_shot(mo, 0u32.wrapping_sub(FATSPREAD * 2));
    }
    pub fn a_fat_attack3(&mut self, actor: Mid) {
        self.a_face_target(actor);
        let t = self.mobjs[actor].target;
        let mo = self.spawn_missile(actor, t, MT_FATSHOT);
        self.turn_shot(mo, 0u32.wrapping_sub(FATSPREAD / 2));
        let mo = self.spawn_missile(actor, t, MT_FATSHOT);
        self.turn_shot(mo, FATSPREAD / 2);
    }

    pub fn a_skull_attack(&mut self, actor: Mid) {
        let dest = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.mobjs[actor].flags |= MF_SKULLFLY;
        let snd = self.info(actor).attacksound;
        self.start_sound(Some(actor), snd);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = { let d = &self.mobjs[dest]; (d.x, d.y, d.z, d.height) };
        let a = &mut self.mobjs[actor];
        a.momx = fmul(SKULLSPEED, cos_a(a.angle));
        a.momy = fmul(SKULLSPEED, sin_a(a.angle));
        let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
        dist /= SKULLSPEED;
        if dist < 1 { dist = 1; }
        a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: Mid, angle: Angle) {
        let mut count = 0;
        for th in &self.thinkers {
            if let Th::Mobj(m) = *th {
                if !self.mobjs[m].removed && self.mobjs[m].typ == MT_SKULL { count += 1; }
            }
        }
        if count > 20 { return; }
        let prestep = 4 * FRACUNIT + 3 * (self.info(actor).radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let a = &self.mobjs[actor];
        let x = a.x.wrapping_add(fmul(prestep, cos_a(angle)));
        let y = a.y.wrapping_add(fmul(prestep, sin_a(angle)));
        let z = a.z.wrapping_add(8 * FRACUNIT);
        let nm = self.spawn_mobj(x, y, z, MT_SKULL);
        let (nx, ny) = (self.mobjs[nm].x, self.mobjs[nm].y);
        if !self.try_move(nm, nx, ny) {
            self.damage_mobj(nm, Some(actor), Some(actor), 10000);
            return;
        }
        self.mobjs[nm].target = self.mobjs[actor].target;
        self.a_skull_attack(nm);
    }

    pub fn a_pain_attack(&mut self, actor: Mid) {
        if self.mobjs[actor].target.is_none() { return; }
        self.a_face_target(actor);
        let an = self.mobjs[actor].angle;
        self.pain_shoot_skull(actor, an);
    }

    pub fn a_pain_die(&mut self, actor: Mid) {
        self.a_fall(actor);
        let an = self.mobjs[actor].angle;
        self.pain_shoot_skull(actor, an.wrapping_add(ANG90));
        self.pain_shoot_skull(actor, an.wrapping_add(ANG180));
        self.pain_shoot_skull(actor, an.wrapping_add(ANG270));
    }

    pub fn a_scream(&mut self, actor: Mid) {
        let ds = self.info(actor).deathsound;
        if ds == 0 { return; }
        let p1 = sound_num("podth1");
        let b1 = sound_num("bgdth1");
        let sound = if ds >= p1 && ds <= p1 + 2 { p1 + self.rng.p() % 3 } else if ds == b1 || ds == b1 + 1 { b1 + self.rng.p() % 2 } else { ds };
        let ty = self.mobjs[actor].typ;
        if ty == MT_SPIDER || ty == MT_CYBORG { self.start_sound(None, sound); } else { self.start_sound(Some(actor), sound); }
    }
    pub fn a_xscream(&mut self, actor: Mid) { self.start_sound(Some(actor), sound_num("slop")); }
    pub fn a_pain(&mut self, actor: Mid) {
        let s = self.info(actor).painsound;
        if s != 0 { self.start_sound(Some(actor), s); }
    }
    pub fn a_fall(&mut self, actor: Mid) { self.mobjs[actor].flags &= !MF_SOLID; }
    pub fn a_explode(&mut self, actor: Mid) {
        let t = self.mobjs[actor].target;
        self.radius_attack(actor, t, 128);
    }
    pub fn a_player_scream(&mut self, actor: Mid) {
        let mut s = sound_num("pldeth");
        if self.doom2 && self.mobjs[actor].health < -50 { s = sound_num("pdiehi"); }
        self.start_sound(Some(actor), s);
    }

    fn others_alive(&self, actor: Mid) -> bool {
        let ty = self.mobjs[actor].typ;
        self.thinkers.iter().any(|th| match *th {
            Th::Mobj(m) => m != actor && !self.mobjs[m].removed && self.mobjs[m].typ == ty && self.mobjs[m].health > 0,
            _ => false,
        })
    }

    pub fn a_boss_death(&mut self, actor: Mid) {
        let ty = self.mobjs[actor].typ;
        if self.doom2 {
            if self.gamemap != 7 { return; }
            if ty != MT_FATSO && ty != MT_BABY { return; }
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
            if self.version < Version::Ultimate && self.gamemap != 8 { return; }
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) { return; }
        if self.others_alive(actor) { return; }
        if self.doom2 {
            if self.gamemap == 7 {
                if ty == MT_FATSO { self.ev_do_floor(None, 666, 1); return; }
                if ty == MT_BABY { self.ev_do_floor(None, 667, 5); return; }
            }
        } else {
            match self.gameepisode {
                1 => { self.ev_do_floor(None, 666, 1); return; }
                4 => match self.gamemap {
                    6 => { self.ev_do_door(None, 666, 6); return; }
                    8 => { self.ev_do_floor(None, 666, 1); return; }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    pub fn a_keen_die(&mut self, actor: Mid) {
        self.a_fall(actor);
        if self.others_alive(actor) { return; }
        self.ev_do_door(None, 666, 3);
    }

    pub fn a_brain_awake(&mut self, _actor: Mid) {
        self.braintargets.clear();
        self.braintargeton = 0;
        for th in &self.thinkers {
            if let Th::Mobj(m) = *th {
                if !self.mobjs[m].removed && self.mobjs[m].typ == MT_BOSSTARGET { self.braintargets.push(m); }
            }
        }
        self.start_sound(None, sound_num("bossit"));
    }
    pub fn a_brain_pain(&mut self, _actor: Mid) { self.start_sound(None, sound_num("bospn")); }
    pub fn a_brain_scream(&mut self, actor: Mid) {
        let (mx, my) = (self.mobjs[actor].x, self.mobjs[actor].y);
        let mut x = mx.wrapping_sub(196 * FRACUNIT);
        while x < mx.wrapping_add(320 * FRACUNIT) {
            let y = my.wrapping_sub(320 * FRACUNIT);
            let z = 128 + self.rng.p() * 2 * FRACUNIT;
            let th = self.spawn_mobj(x, y, z, MT_ROCKET);
            self.mobjs[th].momz = self.rng.p() * 512;
            self.set_mobj_state(th, S_BRAINEXPLODE1);
            let r = self.rng.p() & 7;
            self.mobjs[th].tics -= r;
            if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.start_sound(None, sound_num("bosdth"));
    }
    pub fn a_brain_explode(&mut self, actor: Mid) {
        let (mx, my) = (self.mobjs[actor].x, self.mobjs[actor].y);
        let x = mx.wrapping_add(self.rng.spread(0).wrapping_mul(2048));
        let z = 128 + self.rng.p() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, my, z, MT_ROCKET);
        self.mobjs[th].momz = self.rng.p() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.rng.p() & 7;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
    }
    pub fn a_brain_die(&mut self, _actor: Mid) { self.exit_level(); }

    pub fn a_brain_spit(&mut self, actor: Mid) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy { return; }
        if self.braintargets.is_empty() { return; }
        let targ = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let nm = self.spawn_missile(actor, Some(targ), MT_SPAWNSHOT);
        self.mobjs[nm].target = Some(targ);
        let dy = self.mobjs[targ].y.wrapping_sub(self.mobjs[actor].y);
        let my = self.mobjs[nm].momy;
        let tics = self.states[self.mobjs[nm].state].tics;
        let rt = if my != 0 && tics != 0 { (dy / my) / tics } else { 0 };
        self.mobjs[nm].reactiontime = rt;
        self.start_sound(None, sound_num("bospit"));
    }

    pub fn a_spawn_fly(&mut self, mo: Mid) {
        self.mobjs[mo].reactiontime -= 1;
        if self.mobjs[mo].reactiontime != 0 { return; }
        let (tx, ty, tz) = match self.mobjs[mo].target { Some(t) => (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z), None => (0, 0, 0) };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWNFIRE);
        self.start_sound(Some(fog), sound_num("telept"));
        let r = self.rng.p();
        let typ = if r < 50 { MT_TROOP } else if r < 90 { MT_SERGEANT } else if r < 120 { MT_SHADOWS } else if r < 130 { MT_PAIN }
            else if r < 160 { MT_HEAD } else if r < 162 { MT_VILE } else if r < 172 { MT_UNDEAD } else if r < 192 { MT_BABY }
            else if r < 222 { MT_FATSO } else if r < 246 { MT_KNIGHT } else { MT_BRUISER };
        let nm = self.spawn_mobj(tx, ty, tz, typ);
        if self.look_for_players(nm, true) {
            let st = self.info(nm).seestate as usize;
            self.set_mobj_state(nm, st);
        }
        let (nx, ny) = (self.mobjs[nm].x, self.mobjs[nm].y);
        self.teleport_move(nm, nx, ny);
        self.remove_mobj(mo);
    }

    // ---------------- arch-vile ----------------
    pub fn a_vile_chase(&mut self, actor: Mid) {
        let dir = self.mobjs[actor].movedir;
        if dir != DI_NODIR && (0..8).contains(&dir) {
            let a = &self.mobjs[actor];
            let speed = self.mobjinfo[a.typ].speed;
            let vx = a.x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
            let vy = a.y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
            self.m.viletryx = vx;
            self.m.viletryy = vy;
            let ox = self.lv.bmaporgx;
            let oy = self.lv.bmaporgy;
            let xl = vx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let xh = vx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yl = vy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            let yh = vy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
            self.m.vileobj = Some(actor);
            let mut found: Option<Mid> = None;
            'outer: for bx in xl..=xh {
                for by in yl..=yh {
                    let mut hit = None;
                    let ok = self.iter_block_things(bx, by, &mut |g, t| {
                        let th = &g.mobjs[t];
                        if th.flags & MF_CORPSE == 0 { return true; }
                        if th.tics != -1 { return true; }
                        let info = g.mobjinfo[th.typ];
                        if info.raisestate == 0 { return true; }
                        let maxdist = info.radius + g.mobjinfo[MT_VILE].radius;
                        if th.x.wrapping_sub(g.m.viletryx).wrapping_abs() > maxdist || th.y.wrapping_sub(g.m.viletryy).wrapping_abs() > maxdist { return true; }
                        {
                            let c = &mut g.mobjs[t];
                            c.momx = 0;
                            c.momy = 0;
                            c.height = c.height.wrapping_shl(2);
                        }
                        let (cx, cy) = (g.mobjs[t].x, g.mobjs[t].y);
                        let check = g.check_position(t, cx, cy);
                        g.mobjs[t].height >>= 2;
                        if !check { return true; }
                        hit = Some(t);
                        false
                    });
                    if !ok { found = hit; break 'outer; }
                }
            }
            if let Some(c) = found {
                let temp = self.mobjs[actor].target;
                self.mobjs[actor].target = Some(c);
                self.a_face_target(actor);
                self.mobjs[actor].target = temp;
                self.set_mobj_state(actor, S_VILE_HEAL1);
                self.start_sound(Some(c), sound_num("slop"));
                let info = *self.info(c);
                self.set_mobj_state(c, info.raisestate as usize);
                let cm = &mut self.mobjs[c];
                cm.height = cm.height.wrapping_shl(2);
                cm.flags = info.flags;
                cm.health = info.spawnhealth;
                cm.target = None;
                return;
            }
        }
        self.a_chase(actor);
    }

    pub fn a_vile_start(&mut self, actor: Mid) { self.start_sound(Some(actor), sound_num("vilatk")); }

    pub fn a_fire(&mut self, actor: Mid) {
        let dest = match self.mobjs[actor].tracer { Some(d) => d, None => return };
        let viewer = match self.mobjs[actor].target { Some(v) => v, None => return };
        if !self.check_sight(viewer, dest) { return; }
        let d = &self.mobjs[dest];
        let (dx, dy, dz, da) = (d.x, d.y, d.z, d.angle);
        self.unset_thing_position(actor);
        let a = &mut self.mobjs[actor];
        a.x = dx.wrapping_add(fmul(24 * FRACUNIT, cos_a(da)));
        a.y = dy.wrapping_add(fmul(24 * FRACUNIT, sin_a(da)));
        a.z = dz;
        self.set_thing_position(actor);
    }

    pub fn a_vile_target(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
        let fog = self.spawn_mobj(tx, tx, tz, MT_FIRE);
        self.mobjs[actor].tracer = Some(fog);
        self.mobjs[fog].target = Some(actor);
        self.mobjs[fog].tracer = Some(t);
        self.a_fire(fog);
    }

    pub fn a_vile_attack(&mut self, actor: Mid) {
        let t = match self.mobjs[actor].target { Some(t) => t, None => return };
        self.a_face_target(actor);
        if !self.check_sight(actor, t) { return; }
        self.start_sound(Some(actor), sound_num("barexp"));
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info(t).mass;
        self.mobjs[t].momz = if mass != 0 { 1000 * FRACUNIT / mass } else { 0 };
        let an = self.mobjs[actor].angle;
        let fire = match self.mobjs[actor].tracer { Some(f) => f, None => return };
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        let f = &mut self.mobjs[fire];
        f.x = tx.wrapping_sub(fmul(24 * FRACUNIT, cos_a(an)));
        f.y = ty.wrapping_sub(fmul(24 * FRACUNIT, sin_a(an)));
        self.radius_attack(fire, Some(actor), 70);
    }
}

const FLOATSPEED_E: i32 = 4 * FRACUNIT;
