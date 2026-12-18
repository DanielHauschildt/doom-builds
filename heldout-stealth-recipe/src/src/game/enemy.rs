//! Monsters (chapter 06) with the stealth rules (VARIANT §1-§4).
use crate::fixed::*;
use crate::game::level::*;
use crate::game::pmap::*;
use crate::game::types::*;
use crate::game::Game;
use crate::tables::*;

pub const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
pub const S_VILE_HEAL1: i32 = 266;
pub const S_BRAINEXPLODE1: i32 = 799;

impl Game {
    // ---- stealth (VARIANT §1, §2) ----

    /// Visibility v of a player, 0..18 (VARIANT §1).
    pub fn visibility(&self, p: usize) -> i32 {
        let Some(mo) = self.players[p].mo else { return 0 };
        let Some(l) = self.level.as_ref() else { return 0 };
        let m = &l.mobjs[mo as usize];
        let sec = l.map.subsectors[m.subsector].sector;
        let light = (l.map.sectors[sec].lightlevel as i32).clamp(0, 255);
        let e = self.players[p].extralight;
        let cmd = self.players[p].cmd;
        let mv = if cmd.forwardmove != 0 || cmd.sidemove != 0 { 3 } else { 0 };
        let s = if m.flags & MF_SHADOWED != 0 { 6 } else { 0 };
        (light / 16 + 8 * e + mv - s).clamp(0, 18)
    }

    /// Sight range of a player in raw fixed-point units.
    pub fn sight_range(&self, p: usize) -> Fixed {
        let v = self.visibility(p);
        if v <= 2 { 0 } else { (96 * (v - 2)) << FRACBITS }
    }

    /// Does `monster` notice the player's body `body` (VARIANT §2)?
    pub fn notices(&mut self, monster: MobjId, body: MobjId, ahead_only: bool) -> bool {
        let Some(p) = self.mo(body).player else { return self.check_sight(monster, body) };
        if !self.stealth { return self.check_sight(monster, body); }
        if self.players[p].health <= 0 { return false; }
        if !self.check_sight(monster, body) { return false; }
        let (mx, my, ma) = { let m = self.mo(monster); (m.x, m.y, m.angle) };
        let (bx, by) = { let m = self.mo(body); (m.x, m.y) };
        let dist = approx_distance(bx.wrapping_sub(mx), by.wrapping_sub(my));
        if dist <= 64 * FRACUNIT { return true; }
        let mut range = self.sight_range(p);
        if ahead_only {
            let mut d = point_to_angle2(mx, my, bx, by).wrapping_sub(ma);
            if d > ANG180 { d = 0u32.wrapping_sub(d); }
            if d >= ANG90 { range = 0; } else if d >= ANG45 { range = ((range >> FRACBITS) / 2) << FRACBITS; }
        }
        dist < range
    }

    /// Sight of a target: noticing (all around) for a player's body, ordinary sight otherwise.
    pub fn sees(&mut self, monster: MobjId, target: MobjId) -> bool {
        if self.mo(target).player.is_some() { self.notices(monster, target, false) } else { self.check_sight(monster, target) }
    }

    /// Make t the monster's target, remembering the time last seen (VARIANT §4).
    pub fn set_target(&mut self, mo: MobjId, t: Option<MobjId>) {
        let lt = self.level.as_ref().map(|l| l.leveltime).unwrap_or(0);
        let m = self.mo_mut(mo);
        m.target = t;
        if t.is_some() { m.lastseen = lt; }
    }

    /// Noise of a player's weapon (06 §1 changed by VARIANT §3).
    pub fn noise_alert(&mut self, emitter: MobjId) {
        self.g.validcount = self.g.validcount.wrapping_add(1);
        let sec = { let m = self.mo(emitter); self.map().subsectors[m.subsector].sector };
        self.g.soundtarget_tmp = Some(emitter);
        self.recursive_sound(sec, 0);
        let vc = self.g.validcount;
        if !self.stealth { return; }
        let Some(p) = self.mo(emitter).player else { return };
        let reach: i32 = match self.players[p].readyweapon {
            WP_FIST => 0, WP_CHAINSAW => 384, WP_PISTOL => 640, WP_PLASMA => 768, WP_BFG => 1536, _ => 1024,
        };
        let (ex, ey) = { let m = self.mo(emitter); (m.x, m.y) };
        let n = self.lvl().mobjs.len();
        for i in 0..n {
            let id = i as MobjId;
            let (removed, health, state, ss, flags, x, y) = { let m = self.mo(id); (m.removed, m.health, m.state, m.subsector, m.flags, m.x, m.y) };
            if removed || health <= 0 || flags & MF_NOT_IN_SECTOR_LIST != 0 { continue; }
            if self.info.states[state as usize].action != Action::LookForATarget { continue; }
            let sec = self.map().subsectors[ss].sector;
            let s = &self.map().sectors[sec];
            if s.validcount != vc { continue; }
            let r = if s.soundtraversed == 2 { reach / 2 } else { reach };
            let dist = approx_distance(x.wrapping_sub(ex), y.wrapping_sub(ey));
            if dist < (r << FRACBITS) {
                if self.trace { println!("[stealth] tic {} hear: mobj {} type {} dist {} reach {} noise {}", self.lvl().leveltime, id, self.mo(id).typ, dist >> FRACBITS, r, self.map().sectors[sec].soundtraversed); }
                self.set_target(id, Some(emitter));
            }
        }
    }

    fn recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let vc = self.g.validcount;
        {
            let s = &mut self.map_mut().sectors[sec];
            if s.validcount == vc && s.soundtraversed <= soundblocks + 1 { return; }
            s.validcount = vc;
            s.soundtraversed = soundblocks + 1;
        }
        if !self.stealth { let t = self.g.soundtarget_tmp; self.map_mut().sectors[sec].soundtarget = t; }
        let count = self.map().sectors[sec].linecount;
        for i in 0..count {
            let li = self.map().sector_line(sec, i);
            let (flags, s0, s1) = { let l = &self.map().lines[li]; (l.flags, l.sidenum[0], l.sidenum[1]) };
            if flags & ML_TWOSIDED == 0 { continue; }
            // opening without touching the last opening (05 §0.2)
            if s1 == -1 { continue; }
            let (front, back) = { let l = &self.map().lines[li]; (l.frontsector, l.backsector.unwrap()) };
            let (fs, bs) = (&self.map().sectors[front], &self.map().sectors[back]);
            let opentop = fs.ceilingheight.min(bs.ceilingheight);
            let openbottom = fs.floorheight.max(bs.floorheight);
            if opentop.wrapping_sub(openbottom) <= 0 { continue; }
            let other = if self.map().sides[s0 as usize].sector == sec { self.map().sides[s1 as usize].sector } else { self.map().sides[s0 as usize].sector };
            if flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 { self.recursive_sound(other, 1); }
            } else {
                self.recursive_sound(other, soundblocks);
            }
        }
    }

    // ---- reach and shooting (06 §3) ----
    fn check_melee_range(&mut self, actor: MobjId) -> bool {
        let Some(pl) = self.mo(actor).target else { return false };
        let (ax, ay) = { let m = self.mo(actor); (m.x, m.y) };
        let (px, py, ptyp) = { let m = self.mo(pl); (m.x, m.y, m.typ) };
        let dist = approx_distance(px.wrapping_sub(ax), py.wrapping_sub(ay));
        if dist >= MELEERANGE - 20 * FRACUNIT + self.info.mobjinfo[ptyp].radius { return false; }
        self.sees(actor, pl)
    }

    fn check_missile_range(&mut self, actor: MobjId) -> bool {
        let t = self.mo(actor).target.unwrap();
        if !self.sees(actor, t) { return false; }
        if self.mo(actor).flags & MF_JUST_HURT != 0 { self.mo_mut(actor).flags &= !MF_JUST_HURT; return true; }
        if self.mo(actor).reactiontime != 0 { return false; }
        let (ax, ay, typ) = { let m = self.mo(actor); (m.x, m.y, m.typ) };
        let (tx, ty) = { let m = self.mo(t); (m.x, m.y) };
        let mut dist = approx_distance(ax.wrapping_sub(tx), ay.wrapping_sub(ty)).wrapping_sub(64 * FRACUNIT);
        if self.info.mobjinfo[typ].meleestate == 0 { dist = dist.wrapping_sub(128 * FRACUNIT); }
        dist >>= 16;
        if typ == MT_ARCH_VILE && dist > 14 * 64 { return false; }
        if typ == MT_REVENANT { if dist < 196 { return false; } dist >>= 1; }
        if typ == MT_CYBERDEMON || typ == MT_SPIDER_MASTERMIND || typ == MT_LOST_SOUL { dist >>= 1; }
        if dist > 200 { dist = 200; }
        if typ == MT_CYBERDEMON && dist > 160 { dist = 160; }
        if self.rng.p() < dist { return false; }
        true
    }

    // ---- walking (06 §4) ----
    fn p_move(&mut self, actor: MobjId) -> bool {
        let (dir, x, y, typ) = { let m = self.mo(actor); (m.movedir, m.x, m.y, m.typ) };
        if dir == DI_NODIR { return false; }
        if !(0..8).contains(&dir) { crate::fatal("Weird actor->movedir!"); }
        let speed = self.info.mobjinfo[typ].speed;
        let tryx = x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        if !self.try_move(actor, tryx, tryy) {
            if self.mo(actor).flags & MF_FLOATS != 0 && self.g.floatok {
                let tf = self.g.tmfloorz;
                let m = self.mo_mut(actor);
                if m.z < tf { m.z = m.z.wrapping_add(4 * FRACUNIT); } else { m.z = m.z.wrapping_sub(4 * FRACUNIT); }
                m.flags |= MF_ADJUSTING_HEIGHT;
                return true;
            }
            if self.g.numspechit <= 0 { return false; }
            self.mo_mut(actor).movedir = DI_NODIR;
            let mut good = false;
            loop {
                let n = self.g.numspechit;
                self.g.numspechit = n - 1;
                if n <= 0 { break; }
                let ld = self.g.spechit[(n - 1) as usize];
                if self.use_special_line(actor, ld, 0) { good = true; }
            }
            return good;
        }
        self.mo_mut(actor).flags &= !MF_ADJUSTING_HEIGHT;
        let m = self.mo_mut(actor);
        if m.flags & MF_FLOATS == 0 { m.z = m.floorz; }
        true
    }

    fn try_walk(&mut self, actor: MobjId) -> bool {
        if !self.p_move(actor) { return false; }
        let r = self.rng.p() & 15;
        self.mo_mut(actor).movecount = r;
        true
    }

    fn new_chase_dir(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { crate::fatal("P_NewChaseDir: called with no target") };
        let olddir = self.mo(actor).movedir;
        let turnaround = OPPOSITE[olddir.clamp(0, 8) as usize];
        let (ax, ay) = { let m = self.mo(actor); (m.x, m.y) };
        let (tx, ty) = { let m = self.mo(t); (m.x, m.y) };
        let deltax = tx.wrapping_sub(ax); let deltay = ty.wrapping_sub(ay);
        let mut d = [0i32; 3];
        d[1] = if deltax > 10 * FRACUNIT { 0 } else if deltax < -10 * FRACUNIT { 4 } else { DI_NODIR };
        d[2] = if deltay < -10 * FRACUNIT { 6 } else if deltay > 10 * FRACUNIT { 2 } else { DI_NODIR };
        if d[1] != DI_NODIR && d[2] != DI_NODIR {
            let dir = DIAGS[(((deltay < 0) as usize) << 1) + (deltax > 0) as usize];
            self.mo_mut(actor).movedir = dir;
            if dir != turnaround && self.try_walk(actor) { return; }
        }
        if self.rng.p() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() { d.swap(1, 2); }
        if d[1] == turnaround { d[1] = DI_NODIR; }
        if d[2] == turnaround { d[2] = DI_NODIR; }
        if d[1] != DI_NODIR { self.mo_mut(actor).movedir = d[1]; if self.try_walk(actor) { return; } }
        if d[2] != DI_NODIR { self.mo_mut(actor).movedir = d[2]; if self.try_walk(actor) { return; } }
        if olddir != DI_NODIR { self.mo_mut(actor).movedir = olddir; if self.try_walk(actor) { return; } }
        if self.rng.p() & 1 != 0 {
            for tdir in 0..=7 {
                if tdir != turnaround { self.mo_mut(actor).movedir = tdir; if self.try_walk(actor) { return; } }
            }
        } else {
            for tdir in (0..=7).rev() {
                if tdir != turnaround { self.mo_mut(actor).movedir = tdir; if self.try_walk(actor) { return; } }
            }
        }
        if turnaround != DI_NODIR { self.mo_mut(actor).movedir = turnaround; if self.try_walk(actor) { return; } }
        self.mo_mut(actor).movedir = DI_NODIR;
    }

    /// Looking for a player (06 §2.1 with noticing).
    pub fn look_for_players(&mut self, actor: MobjId, allaround: bool) -> bool {
        let mut c = 0;
        let stop = (self.mo(actor).lastlook - 1) & 3;
        loop {
            let ll = self.mo(actor).lastlook;
            if self.playeringame[ll as usize] {
                if c == 2 || ll == stop { return false; }
                c += 1;
                if let Some(body) = self.players[ll as usize].mo {
                    if !self.stealth {
                        // original sight rule (only for checking the base engine with -nostealth)
                        let ok = self.players[ll as usize].health > 0 && self.check_sight(actor, body) && (allaround || {
                            let (ax, ay, aa) = { let m = self.mo(actor); (m.x, m.y, m.angle) };
                            let (bx, by) = { let m = self.mo(body); (m.x, m.y) };
                            let an = point_to_angle2(ax, ay, bx, by).wrapping_sub(aa);
                            !(an > ANG90 && an < ANG270) || approx_distance(bx.wrapping_sub(ax), by.wrapping_sub(ay)) <= MELEERANGE
                        });
                        if ok { self.set_target(actor, Some(body)); return true; }
                        self.mo_mut(actor).lastlook = (ll + 1) & 3;
                        continue;
                    }
                    if self.notices(actor, body, !allaround) {
                        self.set_target(actor, Some(body));
                        return true;
                    }
                }
            }
            self.mo_mut(actor).lastlook = (ll + 1) & 3;
        }
    }

    // ---- actions ----
    fn a_look(&mut self, actor: MobjId) {
        self.mo_mut(actor).threshold = 0;
        let mut seeyou = false;
        if !self.stealth {
            let ss = self.mo(actor).subsector; let sec = self.map().subsectors[ss].sector;
            if let Some(t) = self.map().sectors[sec].soundtarget {
                if self.mo(t).flags & MF_SHOOTABLE != 0 {
                    self.mo_mut(actor).target = Some(t);
                    if self.mo(actor).flags & MF_AMBUSH == 0 || self.check_sight(actor, t) { seeyou = true; }
                }
            }
        } else if let Some(t) = self.mo(actor).target {
            if self.mo(t).flags & MF_SHOOTABLE != 0 {
                if self.mo(actor).flags & MF_AMBUSH != 0 {
                    if self.sees(actor, t) { seeyou = true; }
                } else { seeyou = true; }
            }
        }
        if !seeyou && !self.look_for_players(actor, false) { return; }
        let typ = self.mo(actor).typ;
        let ss = self.info.mobjinfo[typ].seesound;
        if ss != 0 {
            let sound = if (SFX_POSIT1..=SFX_POSIT3).contains(&ss) { SFX_POSIT1 + self.rng.p() % 3 }
                else if ss == SFX_BGSIT1 || ss == SFX_BGSIT2 { SFX_BGSIT1 + self.rng.p() % 2 } else { ss };
            if typ == MT_SPIDER_MASTERMIND || typ == MT_CYBERDEMON { self.start_sound(None, sound); } else { self.start_sound(Some(actor), sound); }
        }
        if self.trace { let t = self.mo(actor).target; println!("[stealth] tic {} wake: mobj {} type {} target {:?} heard/hurt {} ambush {}", self.lvl().leveltime, actor, typ, t, seeyou, self.mo(actor).flags & MF_AMBUSH != 0); }
        let see = self.info.mobjinfo[typ].seestate;
        self.set_mobj_state(actor, see);
    }

    fn a_chase(&mut self, actor: MobjId) {
        {
            let m = self.mo_mut(actor);
            if m.reactiontime != 0 { m.reactiontime -= 1; }
        }
        if self.mo(actor).threshold != 0 {
            let t = self.mo(actor).target;
            let dead = match t { None => true, Some(t) => self.mo(t).health <= 0 };
            let m = self.mo_mut(actor);
            if dead { m.threshold = 0; } else { m.threshold -= 1; }
        }
        {
            let m = self.mo_mut(actor);
            if m.movedir < 8 {
                m.angle &= 7 << 29;
                let delta = m.angle.wrapping_sub((m.movedir as u32) << 29) as i32;
                if delta > 0 { m.angle = m.angle.wrapping_sub(ANG45); } else if delta < 0 { m.angle = m.angle.wrapping_add(ANG45); }
            }
        }
        let typ = self.mo(actor).typ;
        let info = self.info.mobjinfo[typ];
        let target = self.mo(actor).target;
        let lost = match target { None => true, Some(t) => self.mo(t).flags & MF_SHOOTABLE == 0 };
        if lost {
            if self.look_for_players(actor, true) { return; }
            self.set_mobj_state(actor, info.spawnstate);
            return;
        }
        let target = target.unwrap();
        // VARIANT §4: losing the player
        if self.stealth && self.mo(target).player.is_some() {
            let lt = self.lvl().leveltime;
            if self.notices(actor, target, false) {
                self.mo_mut(actor).lastseen = lt;
            } else if lt.wrapping_sub(self.mo(actor).lastseen) >= 175 {
                if self.trace { println!("[stealth] tic {} giveup: mobj {} type {} lastseen {}", lt, actor, self.mo(actor).typ, self.mo(actor).lastseen); }
                self.mo_mut(actor).target = None;
                self.set_mobj_state(actor, info.spawnstate);
                return;
            }
        }
        if self.mo(actor).flags & MF_JUST_ATTACKED != 0 {
            self.mo_mut(actor).flags &= !MF_JUST_ATTACKED;
            if self.gameskill != 4 && !self.opts.fastparm { self.new_chase_dir(actor); }
            return;
        }
        if info.meleestate != 0 && self.check_melee_range(actor) {
            if info.attacksound != 0 { self.start_sound(Some(actor), info.attacksound); }
            self.set_mobj_state(actor, info.meleestate);
            return;
        }
        if info.missilestate != 0 {
            let skip = self.gameskill < 4 && !self.opts.fastparm && self.mo(actor).movecount != 0;
            if !skip && self.check_missile_range(actor) {
                self.set_mobj_state(actor, info.missilestate);
                self.mo_mut(actor).flags |= MF_JUST_ATTACKED;
                return;
            }
        }
        if self.netgame && self.mo(actor).threshold == 0 {
            let t = self.mo(actor).target.unwrap();
            if !self.sees(actor, t) && self.look_for_players(actor, true) { return; }
        }
        let mc = self.mo(actor).movecount - 1;
        self.mo_mut(actor).movecount = mc;
        if mc < 0 || !self.p_move(actor) { self.new_chase_dir(actor); }
        if info.activesound != 0 && self.rng.p() < 3 { self.start_sound(Some(actor), info.activesound); }
    }

    fn a_face_target(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        let (tx, ty, tflags) = { let m = self.mo(t); (m.x, m.y, m.flags) };
        let (ax, ay) = { let m = self.mo(actor); (m.x, m.y) };
        let mut a = point_to_angle2(ax, ay, tx, ty);
        if tflags & MF_SHADOWED != 0 { a = a.wrapping_add(self.rng.spread(21) as u32); }
        let m = self.mo_mut(actor);
        m.flags &= !MF_AMBUSH;
        m.angle = a;
    }

    fn a_pos_attack(&mut self, actor: MobjId) {
        if self.mo(actor).target.is_none() { return; }
        self.a_face_target(actor);
        let angle = self.mo(actor).angle;
        let slope = self.aim_line_attack(Some(actor), angle, MISSILERANGE);
        self.start_sound(Some(actor), SFX_PISTOL);
        let angle = angle.wrapping_add(self.rng.spread(20) as u32);
        let damage = ((self.rng.p() % 5) + 1) * 3;
        self.line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    fn a_spos_attack(&mut self, actor: MobjId, n: i32) {
        if self.mo(actor).target.is_none() { return; }
        self.start_sound(Some(actor), SFX_SHOTGN);
        self.a_face_target(actor);
        let bangle = self.mo(actor).angle;
        let slope = self.aim_line_attack(Some(actor), bangle, MISSILERANGE);
        for _ in 0..n {
            let angle = bangle.wrapping_add(self.rng.spread(20) as u32);
            let damage = ((self.rng.p() % 5) + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_refire(&mut self, actor: MobjId, chance: i32) {
        self.a_face_target(actor);
        if self.rng.p() < chance { return; }
        let t = self.mo(actor).target;
        let bad = match t { None => true, Some(t) => self.mo(t).health <= 0 || !self.sees(actor, t) };
        if bad { let s = self.info.mobjinfo[self.mo(actor).typ].seestate; self.set_mobj_state(actor, s); }
    }

    fn melee_or_missile(&mut self, actor: MobjId, face: bool, sound: i32, roll: i32, mul: i32, missile: Option<usize>) {
        let Some(t) = self.mo(actor).target else { return };
        if face { self.a_face_target(actor); }
        if roll > 0 && self.check_melee_range(actor) {
            if sound != 0 { self.start_sound(Some(actor), sound); }
            let damage = ((self.rng.p() % roll) + 1) * mul;
            self.damage_mobj(t, Some(actor), Some(actor), damage);
            return;
        }
        if let Some(mt) = missile { self.spawn_missile(actor, Some(t), mt); }
    }

    fn a_skel_missile(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        self.mo_mut(actor).z += 16 * FRACUNIT;
        let mo = self.spawn_missile(actor, Some(t), MT_REVENANT_MISSILE);
        self.mo_mut(actor).z -= 16 * FRACUNIT;
        let m = self.mo_mut(mo);
        m.x = m.x.wrapping_add(m.momx); m.y = m.y.wrapping_add(m.momy);
        m.tracer = Some(t);
    }

    fn a_tracer(&mut self, actor: MobjId) {
        if self.gametic & 3 != 0 { return; }
        let (x, y, z, momx, momy) = { let m = self.mo(actor); (m.x, m.y, m.z, m.momx, m.momy) };
        self.spawn_puff(x, y, z);
        let th = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, MT_SMOKE);
        let r = self.rng.p() & 3;
        { let m = self.mo_mut(th); m.momz = FRACUNIT; m.tics -= r; if m.tics < 1 { m.tics = 1; } }
        let Some(dest) = self.mo(actor).tracer else { return };
        if self.mo(dest).health <= 0 { return; }
        let (dx, dy, dz) = { let m = self.mo(dest); (m.x, m.y, m.z) };
        let (ax, ay) = { let m = self.mo(actor); (m.x, m.y) };
        let exact = point_to_angle2(ax, ay, dx, dy);
        let speed = self.info.mobjinfo[self.mo(actor).typ].speed;
        let m = self.mo_mut(actor);
        if exact != m.angle {
            if exact.wrapping_sub(m.angle) > 0x8000_0000 {
                m.angle = m.angle.wrapping_sub(0x0C00_0000);
                if exact.wrapping_sub(m.angle) < 0x8000_0000 { m.angle = exact; }
            } else {
                m.angle = m.angle.wrapping_add(0x0C00_0000);
                if exact.wrapping_sub(m.angle) > 0x8000_0000 { m.angle = exact; }
            }
        }
        let a = fine(m.angle);
        m.momx = fixed_mul(speed, finecosine(a));
        m.momy = fixed_mul(speed, finesine(a));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        let slope = (dz.wrapping_add(40 * FRACUNIT).wrapping_sub(m.z)) / dist;
        if slope < m.momz { m.momz -= FRACUNIT / 8; } else { m.momz += FRACUNIT / 8; }
    }

    fn pit_vile_check(&mut self, thing: MobjId) -> bool {
        let (flags, tics, typ, x, y) = { let m = self.mo(thing); (m.flags, m.tics, m.typ, m.x, m.y) };
        if flags & MF_CORPSE == 0 { return true; }
        if tics != -1 { return true; }
        if self.info.mobjinfo[typ].raisestate == 0 { return true; }
        let maxdist = self.info.mobjinfo[typ].radius + self.info.mobjinfo[MT_ARCH_VILE].radius;
        if (x.wrapping_sub(self.g.viletryx)).wrapping_abs() > maxdist || (y.wrapping_sub(self.g.viletryy)).wrapping_abs() > maxdist { return true; }
        self.g.corpsehit = Some(thing);
        { let m = self.mo_mut(thing); m.momx = 0; m.momy = 0; m.height <<= 2; }
        let check = self.check_position(thing, x, y);
        self.mo_mut(thing).height >>= 2;
        !check
    }

    fn a_vile_chase(&mut self, actor: MobjId) {
        let (dir, x, y, typ) = { let m = self.mo(actor); (m.movedir, m.x, m.y, m.typ) };
        if dir != DI_NODIR && (0..8).contains(&dir) {
            let speed = self.info.mobjinfo[typ].speed;
            self.g.viletryx = x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
            self.g.viletryy = y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
            let (ox, oy) = (self.map().bmaporgx, self.map().bmaporgy);
            let xl = (self.g.viletryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let xh = (self.g.viletryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yl = (self.g.viletryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yh = (self.g.viletryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            for bx in xl..=xh {
                for by in yl..=yh {
                    let mut cur = self.blocklinks_head_pub(bx, by);
                    let mut found = false;
                    while let Some(id) = cur {
                        if !self.pit_vile_check(id) { found = true; break; }
                        cur = self.mo(id).bnext;
                    }
                    if found {
                        let corpse = self.g.corpsehit.unwrap();
                        let temp = self.mo(actor).target;
                        self.set_target(actor, Some(corpse));
                        self.a_face_target(actor);
                        self.set_target(actor, temp);
                        self.set_mobj_state(actor, S_VILE_HEAL1);
                        self.start_sound(Some(corpse), SFX_SLOP);
                        let ctyp = self.mo(corpse).typ;
                        let info = self.info.mobjinfo[ctyp];
                        self.set_mobj_state(corpse, info.raisestate);
                        let m = self.mo_mut(corpse);
                        m.height <<= 2; m.flags = info.flags; m.health = info.spawnhealth; m.target = None;
                        return;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    fn a_fire(&mut self, actor: MobjId) {
        let Some(dest) = self.mo(actor).tracer else { return };
        let Some(vile) = self.mo(actor).target else { return };
        if !self.sees(vile, dest) { return; }
        let (dx, dy, dz, da) = { let m = self.mo(dest); (m.x, m.y, m.z, m.angle) };
        self.unset_thing_position(actor);
        let a = fine(da);
        { let m = self.mo_mut(actor); m.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(a))); m.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(a))); m.z = dz; }
        self.set_thing_position(actor);
    }

    fn a_vile_target(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        let (tx, tz) = { let m = self.mo(t); (m.x, m.z) };
        let fog = self.spawn_mobj(tx, tx, tz, MT_ARCH_VILE_FIRE);
        self.mo_mut(actor).tracer = Some(fog);
        { let m = self.mo_mut(fog); m.target = Some(actor); m.tracer = Some(t); }
        self.a_fire(fog);
    }

    fn a_vile_attack(&mut self, actor: MobjId) {
        let Some(t) = self.mo(actor).target else { return };
        self.a_face_target(actor);
        if !self.sees(actor, t) { return; }
        self.start_sound(Some(actor), SFX_BAREXP);
        self.damage_mobj(t, Some(actor), Some(actor), 20);
        let mass = self.info.mobjinfo[self.mo(t).typ].mass;
        self.mo_mut(t).momz = if mass != 0 { 1000 * FRACUNIT / mass } else { 0 };
        let a = fine(self.mo(actor).angle);
        let Some(fire) = self.mo(actor).tracer else { return };
        let (tx, ty) = { let m = self.mo(t); (m.x, m.y) };
        { let m = self.mo_mut(fire); m.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(a))); m.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(a))); }
        self.radius_attack(fire, Some(actor), 70);
    }

    fn turn_missile(&mut self, mo: MobjId, delta: i64) {
        let speed = self.info.mobjinfo[self.mo(mo).typ].speed;
        let m = self.mo_mut(mo);
        m.angle = m.angle.wrapping_add(delta as i32 as u32);
        let a = fine(m.angle);
        m.momx = fixed_mul(speed, finecosine(a));
        m.momy = fixed_mul(speed, finesine(a));
    }

    fn a_fat_attack(&mut self, actor: MobjId, which: i32) {
        const FATSPREAD: i64 = 0x0800_0000;
        self.a_face_target(actor);
        let t = self.mo(actor).target;
        match which {
            1 => {
                self.mo_mut(actor).angle = self.mo(actor).angle.wrapping_add(FATSPREAD as u32);
                self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD);
            }
            2 => {
                self.mo_mut(actor).angle = self.mo(actor).angle.wrapping_sub(FATSPREAD as u32);
                self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.turn_missile(mo, -FATSPREAD * 2);
            }
            _ => {
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.turn_missile(mo, -FATSPREAD / 2);
                let mo = self.spawn_missile(actor, t, MT_MANCUBUS_SHOT);
                self.turn_missile(mo, FATSPREAD / 2);
            }
        }
    }

    pub fn a_skull_attack(&mut self, actor: MobjId) {
        let Some(dest) = self.mo(actor).target else { return };
        self.mo_mut(actor).flags |= MF_CHARGING;
        let snd = self.info.mobjinfo[self.mo(actor).typ].attacksound;
        self.start_sound(Some(actor), snd);
        self.a_face_target(actor);
        let (dx, dy, dz, dh) = { let m = self.mo(dest); (m.x, m.y, m.z, m.height) };
        let m = self.mo_mut(actor);
        let a = fine(m.angle);
        m.momx = fixed_mul(20 * FRACUNIT, finecosine(a));
        m.momy = fixed_mul(20 * FRACUNIT, finesine(a));
        let mut dist = approx_distance(dx.wrapping_sub(m.x), dy.wrapping_sub(m.y));
        dist /= 20 * FRACUNIT;
        if dist < 1 { dist = 1; }
        m.momz = (dz.wrapping_add(dh >> 1).wrapping_sub(m.z)) / dist;
    }

    fn pain_shoot_skull(&mut self, actor: MobjId, angle: Angle) {
        let count = self.lvl().mobjs.iter().filter(|m| !m.removed && m.typ == MT_LOST_SOUL).count();
        if count > 20 { return; }
        let a = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info.mobjinfo[self.mo(actor).typ].radius + self.info.mobjinfo[MT_LOST_SOUL].radius) / 2;
        let (ax, ay, az) = { let m = self.mo(actor); (m.x, m.y, m.z) };
        let x = ax.wrapping_add(fixed_mul(prestep, finecosine(a)));
        let y = ay.wrapping_add(fixed_mul(prestep, finesine(a)));
        let z = az.wrapping_add(8 * FRACUNIT);
        let newmobj = self.spawn_mobj(x, y, z, MT_LOST_SOUL);
        let (nx, ny) = { let m = self.mo(newmobj); (m.x, m.y) };
        if !self.try_move(newmobj, nx, ny) {
            self.damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        let t = self.mo(actor).target;
        self.set_target(newmobj, t);
        self.a_skull_attack(newmobj);
    }

    fn a_scream(&mut self, actor: MobjId) {
        let typ = self.mo(actor).typ;
        let ds = self.info.mobjinfo[typ].deathsound;
        if ds == 0 { return; }
        let sound = if (SFX_PODTH1..=SFX_PODTH3).contains(&ds) { SFX_PODTH1 + self.rng.p() % 3 }
            else if ds == SFX_BGDTH1 || ds == SFX_BGDTH2 { SFX_BGDTH1 + self.rng.p() % 2 } else { ds };
        if typ == MT_SPIDER_MASTERMIND || typ == MT_CYBERDEMON { self.start_sound(None, sound); } else { self.start_sound(Some(actor), sound); }
    }

    fn a_boss_death(&mut self, mo: MobjId) {
        let typ = self.mo(mo).typ;
        let ultimate = self.version == crate::game::GameVersion::Ultimate;
        if self.commercial() {
            if self.gamemap != 7 { return; }
            if typ != MT_MANCUBUS && typ != MT_ARACHNOTRON { return; }
        } else if ultimate {
            match self.gameepisode {
                1 => { if self.gamemap != 8 || typ != MT_BARON { return; } }
                2 => { if self.gamemap != 8 || typ != MT_CYBERDEMON { return; } }
                3 => { if self.gamemap != 8 || typ != MT_SPIDER_MASTERMIND { return; } }
                4 => match self.gamemap { 6 => if typ != MT_CYBERDEMON { return; }, 8 => if typ != MT_SPIDER_MASTERMIND { return; }, _ => return },
                _ => { if self.gamemap != 8 { return; } }
            }
        } else if self.gamemap != 8 { return; }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) { return; }
        if self.lvl().mobjs.iter().enumerate().any(|(i, m)| i as MobjId != mo && !m.removed && m.typ == typ && m.health > 0) { return; }
        if self.commercial() {
            if self.gamemap == 7 {
                if typ == MT_MANCUBUS { self.ev_do_floor_tag(666, crate::game::specials::FloorType::LowerFloorToLowest); return; }
                if typ == MT_ARACHNOTRON { self.ev_do_floor_tag(667, crate::game::specials::FloorType::RaiseToTexture); return; }
            }
        } else if ultimate || self.gameepisode == 1 || self.gameepisode == 4 {
            match self.gameepisode {
                1 => { self.ev_do_floor_tag(666, crate::game::specials::FloorType::LowerFloorToLowest); return; }
                4 => match self.gamemap {
                    6 => { self.ev_do_door_tag(666, crate::game::specials::DoorType::BlazeOpen); return; }
                    8 => { self.ev_do_floor_tag(666, crate::game::specials::FloorType::LowerFloorToLowest); return; }
                    _ => {}
                },
                _ => {}
            }
        }
        self.exit_level();
    }

    fn a_brain_spit(&mut self, mo: MobjId) {
        self.brain_easy ^= true;
        if self.gameskill <= 1 && !self.brain_easy { return; }
        let n = self.lvl().braintargets.len();
        if n == 0 { return; }
        let on = self.lvl().braintargeton;
        let targ = self.lvl().braintargets[on];
        self.lvl_mut().braintargeton = (on + 1) % n;
        let newmobj = self.spawn_missile(mo, Some(targ), MT_SPAWN_CUBE);
        self.mo_mut(newmobj).target = Some(targ);
        let (ty, my) = (self.mo(targ).y, self.mo(mo).y);
        let (momy, st) = { let m = self.mo(newmobj); (m.momy, m.state) };
        let tics = self.info.states[st as usize].tics;
        let rt = if momy != 0 && tics != 0 { ((ty.wrapping_sub(my)) / momy) / tics } else { 0 };
        self.mo_mut(newmobj).reactiontime = rt;
        self.start_sound(None, SFX_BOSPIT);
    }

    fn a_spawn_fly(&mut self, mo: MobjId) {
        let rt = self.mo(mo).reactiontime - 1;
        self.mo_mut(mo).reactiontime = rt;
        if rt != 0 { return; }
        let (tx, ty, tz) = match self.mo(mo).target { Some(t) => { let m = self.mo(t); (m.x, m.y, m.z) } None => (0, 0, 0) };
        let fog = self.spawn_mobj(tx, ty, tz, MT_SPAWN_FIRE);
        self.start_sound(Some(fog), SFX_TELEPT);
        let r = self.rng.p();
        let typ = if r < 50 { MT_IMP } else if r < 90 { MT_DEMON } else if r < 120 { MT_SPECTRE } else if r < 130 { MT_PAIN_ELEMENTAL }
            else if r < 160 { MT_CACODEMON } else if r < 162 { MT_ARCH_VILE } else if r < 172 { MT_REVENANT } else if r < 192 { MT_ARACHNOTRON }
            else if r < 222 { MT_MANCUBUS } else if r < 246 { MT_HELL_KNIGHT } else { MT_BARON };
        let newmobj = self.spawn_mobj(tx, ty, tz, typ);
        if self.look_for_players(newmobj, true) {
            let s = self.info.mobjinfo[typ].seestate;
            self.set_mobj_state(newmobj, s);
        }
        let (nx, ny) = { let m = self.mo(newmobj); (m.x, m.y) };
        self.teleport_move(newmobj, nx, ny);
        self.remove_mobj(mo);
    }

    fn brain_explosion(&mut self, x: Fixed, y: Fixed) {
        let z = 128 + self.rng.p() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        let r = self.rng.p();
        self.mo_mut(th).momz = r * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.rng.p() & 7;
        let m = self.mo_mut(th);
        m.tics -= r; if m.tics < 1 { m.tics = 1; }
    }

    /// Run the action of an object state.
    pub fn mobj_action(&mut self, id: MobjId, action: Action) {
        use Action::*;
        match action {
            LookForATarget => self.a_look(id),
            Chase => self.a_chase(id),
            ChaseWithHoofStep => { self.start_sound(Some(id), SFX_HOOF); self.a_chase(id); }
            ChaseWithMetalStep => { self.start_sound(Some(id), SFX_METAL); self.a_chase(id); }
            ChaseWithArachnotronStep => { self.start_sound(Some(id), SFX_BSPWLK); self.a_chase(id); }
            FaceTarget => self.a_face_target(id),
            ZombiemanShot => self.a_pos_attack(id),
            ShotgunGuyShot => self.a_spos_attack(id, 3),
            ChaingunnerShot => self.a_spos_attack(id, 1),
            ChaingunnerKeepsFiring => self.a_refire(id, 40),
            MastermindKeepsFiring => self.a_refire(id, 10),
            ImpAttack => self.melee_or_missile(id, true, SFX_CLAW, 8, 3, Some(MT_IMP_SHOT)),
            DemonBite => self.melee_or_missile(id, true, 0, 10, 4, Option::None),
            CacodemonAttack => self.melee_or_missile(id, true, 0, 6, 10, Some(MT_CACODEMON_SHOT)),
            BaronAttack => self.melee_or_missile(id, false, SFX_CLAW, 8, 10, Some(MT_BARON_SHOT)),
            CyberdemonRocket => self.melee_or_missile(id, true, 0, 0, 0, Some(MT_ROCKET)),
            ArachnotronShot => self.melee_or_missile(id, true, 0, 0, 0, Some(MT_ARACHNOTRON_SHOT)),
            RevenantSwing => { if self.mo(id).target.is_none() { return; } self.a_face_target(id); self.start_sound(Some(id), SFX_SKESWG); }
            RevenantPunch => {
                let Some(t) = self.mo(id).target else { return };
                self.a_face_target(id);
                if self.check_melee_range(id) {
                    let damage = ((self.rng.p() % 10) + 1) * 6;
                    self.start_sound(Some(id), SFX_SKEPCH);
                    self.damage_mobj(t, Some(id), Some(id), damage);
                }
            }
            RevenantLaunch => self.a_skel_missile(id),
            Homing => self.a_tracer(id),
            MancubusReady => { self.a_face_target(id); self.start_sound(Some(id), SFX_MANATK); }
            MancubusVolley1 => self.a_fat_attack(id, 1),
            MancubusVolley2 => self.a_fat_attack(id, 2),
            MancubusVolley3 => self.a_fat_attack(id, 3),
            ArchVileChase => self.a_vile_chase(id),
            ArchVileStart => self.start_sound(Some(id), SFX_VILATK),
            ArchVileMark => self.a_vile_target(id),
            ArchVileBlast => self.a_vile_attack(id),
            FireFollows => self.a_fire(id),
            FireFollowsWithCrackle => { self.start_sound(Some(id), SFX_FLAME); self.a_fire(id); }
            FireStarts => { self.start_sound(Some(id), SFX_FLAMST); self.a_fire(id); }
            LostSoulCharge => self.a_skull_attack(id),
            PainElementalAttack => { if self.mo(id).target.is_none() { return; } self.a_face_target(id); let a = self.mo(id).angle; self.pain_shoot_skull(id, a); }
            PainElementalDeath => {
                self.mo_mut(id).flags &= !MF_SOLID;
                let a = self.mo(id).angle;
                self.pain_shoot_skull(id, a.wrapping_add(ANG90));
                self.pain_shoot_skull(id, a.wrapping_add(ANG180));
                self.pain_shoot_skull(id, a.wrapping_add(ANG270));
            }
            PainSound => { let s = self.info.mobjinfo[self.mo(id).typ].painsound; if s != 0 { self.start_sound(Some(id), s); } }
            BecomePassable => self.mo_mut(id).flags &= !MF_SOLID,
            DeathCry => self.a_scream(id),
            GibSound => self.start_sound(Some(id), SFX_SLOP),
            PlayerDeathCry => {
                let s = if self.commercial() && self.mo(id).health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
                self.start_sound(Some(id), s);
            }
            Explode => { let t = self.mo(id).target; self.radius_attack(id, t, 128); }
            LastBoss => self.a_boss_death(id),
            LastKeen => {
                self.mo_mut(id).flags &= !MF_SOLID;
                let typ = self.mo(id).typ;
                if self.lvl().mobjs.iter().enumerate().any(|(i, m)| i as MobjId != id && !m.removed && m.typ == typ && m.health > 0) { return; }
                self.ev_do_door_tag(666, crate::game::specials::DoorType::Open);
            }
            IconWakes => {
                let targets: Vec<MobjId> = self.lvl().thinkers.iter().filter_map(|t| if let crate::game::Thinker::Mobj(m) = t { Some(*m) } else { Option::None })
                    .filter(|&m| !self.mo(m).removed && self.mo(m).typ == MT_CUBE_TARGET).collect();
                self.lvl_mut().braintargets = targets;
                self.lvl_mut().braintargeton = 0;
                self.start_sound(Option::None, SFX_BOSSIT);
            }
            IconPain => self.start_sound(Option::None, SFX_BOSPN),
            IconDeathExplosions => {
                let (mx, my) = { let m = self.mo(id); (m.x, m.y) };
                let mut x = mx.wrapping_sub(196 * FRACUNIT);
                while x < mx.wrapping_add(320 * FRACUNIT) {
                    self.brain_explosion(x, my.wrapping_sub(320 * FRACUNIT));
                    x = x.wrapping_add(FRACUNIT * 8);
                }
                self.start_sound(Option::None, SFX_BOSDTH);
            }
            IconExplosionAgain => {
                let (mx, my) = { let m = self.mo(id); (m.x, m.y) };
                let x = mx.wrapping_add(self.rng.spread(11));
                self.brain_explosion(x, my);
            }
            IconEndsLevel => self.exit_level(),
            SpitCube => self.a_brain_spit(id),
            CubeFlies => self.a_spawn_fly(id),
            CubeFliesWithSound => { self.start_sound(Some(id), SFX_BOSCUB); self.a_spawn_fly(id); }
            BfgRays => self.a_bfg_spray(id),
            _ => {} // weapon actions belong to psprites
        }
    }

    pub fn blocklinks_head_pub(&self, x: i32, y: i32) -> Option<MobjId> {
        let map = self.map();
        if x < 0 || y < 0 || x >= map.bmapwidth || y >= map.bmapheight { return None; }
        map.blocklinks.get((y * map.bmapwidth + x) as usize).copied().flatten()
    }
}
