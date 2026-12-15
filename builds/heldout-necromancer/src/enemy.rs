//! Monster AI and mobj action functions (spec ch06, ch16 §16.5.2-5, ch17).
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::spec::{DoorType, FloorType};
use crate::tables::*;

const DI_NODIR: i32 = 8;
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const XSPEED: [i32; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const SKULLSPEED: i32 = 20 * FRACUNIT;
const FATSPREAD: u32 = ANG90 / 8;
const TRACEANGLE: u32 = 0x0C00_0000;
const FLOATSPEED: i32 = 4 * FRACUNIT;

#[derive(Debug)]
pub struct EnemyState {
    soundtarget: usize,
    corpsehit: usize,
    viletryx: i32,
    viletryy: i32,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    easy: bool,
}

impl Default for EnemyState {
    fn default() -> Self {
        EnemyState {
            soundtarget: NIL,
            corpsehit: NIL,
            viletryx: 0,
            viletryy: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            easy: false,
        }
    }
}

impl Game {
    // ---------------------------------------------------------------- sound propagation

    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.en.soundtarget = target;
        self.validcount += 1;
        self.recursive_sound(self.sec_of(emitter), 0);
    }

    fn recursive_sound(&mut self, s: usize, blocks: i32) {
        let sec = &mut self.lv.sectors[s];
        if sec.validcount == self.validcount && sec.soundtraversed <= blocks + 1 {
            return;
        }
        sec.validcount = self.validcount;
        sec.soundtraversed = blocks + 1;
        sec.soundtarget = self.en.soundtarget;
        for i in 0..self.lv.sectors[s].linecount {
            let l = &self.lv.lines[self.lv.linebuf[self.lv.sectors[s].lines + i]];
            if l.flags & ML_TWOSIDED == 0 || l.back == NIL {
                continue;
            }
            let (a, b) = (&self.lv.sectors[l.front], &self.lv.sectors[l.back]);
            let range = a.ceilingheight.min(b.ceilingheight) - a.floorheight.max(b.floorheight);
            if range <= 0 {
                continue;
            }
            let other = if l.front == s { l.back } else { l.front };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if blocks == 0 {
                    self.recursive_sound(other, 1);
                }
            } else {
                self.recursive_sound(other, blocks);
            }
        }
    }

    // ---------------------------------------------------------------- range checks

    fn check_melee_range(&mut self, a: usize) -> bool {
        let t = self.mo[a].target;
        if t == NIL {
            return false;
        }
        let (m, pl) = (&self.mo[a], &self.mo[t]);
        let dist = approx_distance(pl.x - m.x, pl.y - m.y);
        let range = if self.gameversion < EXE_1_5 {
            MELEERANGE
        } else {
            MELEERANGE - 20 * FRACUNIT + self.info(t).radius
        };
        dist < range && self.check_sight(a, t)
    }

    fn check_missile_range(&mut self, a: usize) -> bool {
        let t = self.mo[a].target;
        if !self.check_sight(a, t) {
            return false;
        }
        let m = &mut self.mo[a];
        if m.flags & MF_JUSTHIT != 0 {
            m.flags &= !MF_JUSTHIT;
            return true;
        }
        if m.reactiontime != 0 {
            return false;
        }
        let m = &self.mo[a];
        let pl = &self.mo[t];
        let mut dist = approx_distance(m.x - pl.x, m.y - pl.y) - 64 * FRACUNIT;
        if self.info(a).meleestate == S_NULL {
            dist -= 128 * FRACUNIT;
        }
        dist >>= 16;
        let typ = m.typ;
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
        dist = dist.min(200);
        if typ == MT_CYBORG {
            dist = dist.min(160);
        }
        self.p_random() >= dist
    }

    // ---------------------------------------------------------------- movement

    fn p_move(&mut self, a: usize) -> bool {
        let m = &self.mo[a];
        if m.movedir == DI_NODIR {
            return false;
        }
        let sp = self.info(a).speed;
        let d = m.movedir as usize;
        let tryx = m.x + sp * XSPEED[d];
        let tryy = m.y + sp * YSPEED[d];
        if !self.try_move(a, tryx, tryy) {
            let m = &mut self.mo[a];
            if m.flags & MF_FLOAT != 0 && self.mv.floatok {
                if m.z < self.mv.tmfloorz {
                    m.z += FLOATSPEED;
                } else {
                    m.z -= FLOATSPEED;
                }
                m.flags |= MF_INFLOAT;
                return true;
            }
            if self.mv.numspechit == 0 {
                return false;
            }
            m.movedir = DI_NODIR;
            let mut good = false;
            while let Some(li) = self.next_spechit() {
                if self.use_special_line(a, li, 0) {
                    good = true;
                }
            }
            return good;
        }
        let m = &mut self.mo[a];
        m.flags &= !MF_INFLOAT;
        if m.flags & MF_FLOAT == 0 {
            m.z = m.floorz;
        }
        true
    }

    fn try_walk(&mut self, a: usize, dir: i32) -> bool {
        self.mo[a].movedir = dir;
        if !self.p_move(a) {
            return false;
        }
        self.mo[a].movecount = self.p_random() & 15;
        true
    }

    fn new_chase_dir(&mut self, a: usize) {
        let m = self.mo[a];
        let t = self.mo[m.target];
        let olddir = m.movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let dx = t.x - m.x;
        let dy = t.y - m.y;
        let mut d1 = if dx > 10 * FRACUNIT {
            0
        } else if dx < -10 * FRACUNIT {
            4
        } else {
            DI_NODIR
        };
        let mut d2 = if dy < -10 * FRACUNIT {
            6
        } else if dy > 10 * FRACUNIT {
            2
        } else {
            DI_NODIR
        };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let d = DIAGS[(((dy < 0) as usize) << 1) + (dx > 0) as usize];
            self.mo[a].movedir = d;
            if d != turnaround && self.try_walk(a, d) {
                return;
            }
        }
        if self.p_random() > 200 || iabs(dy) > iabs(dx) {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1 == turnaround {
            d1 = DI_NODIR;
        }
        if d2 == turnaround {
            d2 = DI_NODIR;
        }
        for d in [d1, d2, olddir] {
            if d != DI_NODIR && self.try_walk(a, d) {
                return;
            }
        }
        let fwd = self.p_random() & 1 != 0;
        for i in 0..8 {
            let d = if fwd { i } else { 7 - i };
            if d != turnaround && self.try_walk(a, d) {
                return;
            }
        }
        if turnaround != DI_NODIR && self.try_walk(a, turnaround) {
            return;
        }
        self.mo[a].movedir = DI_NODIR;
    }

    // ---------------------------------------------------------------- targets

    /// ch17.3: nearest visible living non-thrall monster within 1024 units.
    fn thrall_look(&mut self, a: usize) -> bool {
        let mut best = NIL;
        let mut bestdist = 1024 * FRACUNIT;
        for i in 0..self.thinkers.len() {
            let Th::Mobj(t) = self.thinkers[i] else { continue };
            let th = &self.mo[t];
            if th.removed
                || t == a
                || th.health <= 0
                || th.flags & MF_SHOOTABLE == 0
                || th.flags & MF_COUNTKILL == 0
                || th.is_thrall()
            {
                continue;
            }
            let dist = approx_distance(th.x - self.mo[a].x, th.y - self.mo[a].y);
            if dist >= bestdist || !self.check_sight(a, t) {
                continue;
            }
            best = t;
            bestdist = dist;
        }
        if best == NIL {
            return false;
        }
        self.mo[a].target = best;
        true
    }

    fn look_for_players(&mut self, a: usize, allaround: bool) -> bool {
        if self.mo[a].is_thrall() {
            return self.thrall_look(a);
        }
        let mut c = 0;
        let stop = (self.mo[a].lastlook - 1) & 3;
        loop {
            let ll = self.mo[a].lastlook;
            if self.playeringame[ll as usize] {
                let old = c;
                c += 1;
                if old == 2 || ll == stop {
                    return false;
                }
                let pm = self.players[ll as usize].mo;
                if self.players[ll as usize].health > 0 && self.check_sight(a, pm) {
                    let (m, p) = (&self.mo[a], &self.mo[pm]);
                    let mut ok = true;
                    if !allaround {
                        let an = point_to_angle(m.x, m.y, p.x, p.y) - m.angle;
                        if an > ANG90 && an < ANG270 && approx_distance(p.x - m.x, p.y - m.y) > MELEERANGE {
                            ok = false;
                        }
                    }
                    if ok {
                        self.mo[a].target = pm;
                        return true;
                    }
                }
            }
            self.mo[a].lastlook = (ll + 1) & 3;
        }
    }

    fn a_look(&mut self, a: usize) {
        self.mo[a].threshold = 0;
        let mut see = false;
        if !self.mo[a].is_thrall() {
            let targ = self.lv.sectors[self.sec_of(a)].soundtarget;
            if targ != NIL && self.mo[targ].flags & MF_SHOOTABLE != 0 {
                self.mo[a].target = targ;
                see = self.mo[a].flags & MF_AMBUSH == 0 || self.check_sight(a, targ);
            }
        }
        if !see && !self.look_for_players(a, false) {
            return;
        }
        let info = *self.info(a);
        if info.seesound != 0 {
            let s = match info.seesound {
                sfx_posit1 | sfx_posit2 | sfx_posit3 => sfx_posit1 + (self.p_random() % 3) as usize,
                sfx_bgsit1 | sfx_bgsit2 => sfx_bgsit1 + (self.p_random() % 2) as usize,
                s => s,
            };
            self.boss_sound(a, s);
        }
        self.set_mobj_state(a, info.seestate);
    }

    /// Full-volume sound for the two big bosses, positional otherwise.
    fn boss_sound(&mut self, a: usize, s: usize) {
        let big = matches!(self.mo[a].typ, MT_SPIDER | MT_CYBORG);
        self.s_start(if big { Org::Null } else { Org::Mobj(a) }, s);
    }

    fn a_chase(&mut self, a: usize) {
        let info = *self.info(a);
        let m = &mut self.mo[a];
        if m.reactiontime != 0 {
            m.reactiontime -= 1;
        }
        if m.threshold != 0 {
            let t = m.target;
            if self.gameversion > EXE_1_2 && (t == NIL || self.mo[t].health <= 0) {
                self.mo[a].threshold = 0;
            } else {
                self.mo[a].threshold -= 1;
            }
        }
        let m = &mut self.mo[a];
        if m.movedir < 8 {
            m.angle &= 0xE000_0000;
            let delta = (m.angle - ((m.movedir as u32) << 29)) as i32;
            if delta > 0 {
                m.angle -= ANG45;
            } else if delta < 0 {
                m.angle += ANG45;
            }
        }
        let t = m.target;
        if t == NIL || self.mo[t].flags & MF_SHOOTABLE == 0 {
            if !self.look_for_players(a, true) {
                self.set_mobj_state(a, info.spawnstate);
            }
            return;
        }
        let slow = self.gameskill != 4 && !self.fastparm;
        let m = &mut self.mo[a];
        if m.flags & MF_JUSTATTACKED != 0 {
            m.flags &= !MF_JUSTATTACKED;
            if slow {
                self.new_chase_dir(a);
            }
            return;
        }
        if info.meleestate != S_NULL && self.check_melee_range(a) {
            if info.attacksound != 0 {
                self.s_start(Org::Mobj(a), info.attacksound);
            }
            self.set_mobj_state(a, info.meleestate);
            return;
        }
        if info.missilestate != S_NULL
            && !(slow && self.mo[a].movecount != 0)
            && self.check_missile_range(a)
        {
            self.set_mobj_state(a, info.missilestate);
            self.mo[a].flags |= MF_JUSTATTACKED;
            return;
        }
        if self.netgame
            && self.mo[a].threshold == 0
            && !self.check_sight(a, self.mo[a].target)
            && self.look_for_players(a, true)
        {
            return;
        }
        self.mo[a].movecount -= 1;
        if self.mo[a].movecount < 0 || !self.p_move(a) {
            self.new_chase_dir(a);
        }
        if info.activesound != 0 && self.p_random() < 3 {
            self.s_start(Org::Mobj(a), info.activesound);
        }
    }

    // ---------------------------------------------------------------- attacks

    fn a_face_target(&mut self, a: usize) {
        let t = self.mo[a].target;
        if t == NIL {
            return;
        }
        let t = self.mo[t];
        let m = &mut self.mo[a];
        m.flags &= !MF_AMBUSH;
        m.angle = point_to_angle(m.x, m.y, t.x, t.y);
        if t.flags & MF_SHADOW != 0 {
            let r = self.p_subrandom() << 21;
            self.mo[a].angle += r as u32;
        }
    }

    fn bullet(&mut self, a: usize, base: u32, slope: i32) {
        let angle = base + (self.p_subrandom() << 20) as u32;
        let damage = (self.p_random() % 5 + 1) * 3;
        self.line_attack(a, angle, MISSILERANGE, slope, damage);
    }

    fn hitscan(&mut self, a: usize, n: i32) {
        self.s_start(Org::Mobj(a), sfx_shotgn);
        self.a_face_target(a);
        let an = self.mo[a].angle;
        let slope = self.aim_line_attack(a, an, MISSILERANGE);
        for _ in 0..n {
            self.bullet(a, an, slope);
        }
    }

    fn refire(&mut self, a: usize, chance: i32) {
        self.a_face_target(a);
        if self.p_random() < chance {
            return;
        }
        let t = self.mo[a].target;
        if t == NIL || self.mo[t].health <= 0 || !self.check_sight(a, t) {
            let s = self.info(a).seestate;
            self.set_mobj_state(a, s);
        }
    }

    /// Melee hit of `(P_Random() % n + 1) * mult` with optional sound.
    fn claw(&mut self, a: usize, n: i32, mult: i32, snd: usize) {
        if snd != 0 {
            self.s_start(Org::Mobj(a), snd);
        }
        let d = (self.p_random() % n + 1) * mult;
        self.damage_mobj(self.mo[a].target, a, a, d);
    }

    fn missile_at_target(&mut self, a: usize, typ: usize) -> usize {
        self.spawn_missile(a, self.mo[a].target, typ)
    }

    fn a_tracer(&mut self, a: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        let m = self.mo[a];
        self.spawn_puff(m.x, m.y, m.z);
        let th = self.spawn_mobj(m.x - m.momx, m.y - m.momy, m.z, MT_SMOKE);
        self.mo[th].momz = FRACUNIT;
        self.sub_tics(th);
        if m.tracer == NIL || self.mo[m.tracer].health <= 0 {
            return;
        }
        let d = self.mo[m.tracer];
        let speed = self.info(a).speed;
        let exact = point_to_angle(m.x, m.y, d.x, d.y);
        let m = &mut self.mo[a];
        if exact != m.angle {
            if exact - m.angle > ANG180 {
                m.angle -= TRACEANGLE;
                if exact - m.angle < ANG180 {
                    m.angle = exact;
                }
            } else {
                m.angle += TRACEANGLE;
                if exact - m.angle > ANG180 {
                    m.angle = exact;
                }
            }
        }
        let f = fine(m.angle);
        m.momx = fmul(speed, cos(f));
        m.momy = fmul(speed, sin(f));
        let dist = (approx_distance(d.x - m.x, d.y - m.y) / speed).max(1);
        let slope = (d.z + 40 * FRACUNIT - m.z) / dist;
        if slope < m.momz {
            m.momz -= FRACUNIT / 8;
        } else {
            m.momz += FRACUNIT / 8;
        }
    }

    // ---------------------------------------------------------------- arch-vile

    fn pit_vile_check(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        if th.flags & MF_CORPSE == 0 || th.tics != -1 || self.info(t).raisestate == S_NULL {
            return true;
        }
        let maxdist = self.info(t).radius + self.mobjinfo[MT_VILE].radius;
        if iabs(th.x - self.en.viletryx) > maxdist || iabs(th.y - self.en.viletryy) > maxdist {
            return true;
        }
        self.en.corpsehit = t;
        let th = &mut self.mo[t];
        th.momx = 0;
        th.momy = 0;
        th.height <<= 2;
        let (x, y) = (th.x, th.y);
        let ok = self.check_position(t, x, y);
        self.mo[t].height >>= 2;
        !ok
    }

    fn a_vile_chase(&mut self, a: usize) {
        let m = self.mo[a];
        if m.movedir != DI_NODIR {
            let sp = self.info(a).speed;
            let vx = m.x + sp * XSPEED[m.movedir as usize];
            let vy = m.y + sp * YSPEED[m.movedir as usize];
            self.en.viletryx = vx;
            self.en.viletryy = vy;
            let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
            let r = MAXRADIUS * 2;
            let (xl, xh) = ((vx - ox - r) >> MAPBLOCKSHIFT, (vx - ox + r) >> MAPBLOCKSHIFT);
            let (yl, yh) = ((vy - oy - r) >> MAPBLOCKSHIFT, (vy - oy + r) >> MAPBLOCKSHIFT);
            for bx in xl..=xh {
                for by in yl..=yh {
                    if !self.block_things(bx, by, Game::pit_vile_check) {
                        let c = self.en.corpsehit;
                        let temp = self.mo[a].target;
                        self.mo[a].target = c;
                        self.a_face_target(a);
                        self.mo[a].target = temp;
                        self.set_mobj_state(a, S_VILE_HEAL1);
                        self.s_start(Org::Mobj(c), sfx_slop);
                        let info = *self.info(c);
                        self.set_mobj_state(c, info.raisestate);
                        let m = &mut self.mo[c];
                        m.height <<= 2;
                        m.flags = info.flags;
                        m.health = info.spawnhealth;
                        m.target = NIL;
                        return;
                    }
                }
            }
        }
        self.a_chase(a);
    }

    fn a_fire(&mut self, a: usize) {
        let dest = self.mo[a].tracer;
        if dest == NIL {
            return;
        }
        let vile = self.mo[a].target;
        if vile == NIL || !self.check_sight(vile, dest) {
            return;
        }
        let d = self.mo[dest];
        let an = fine(d.angle);
        self.unset_thing_position(a);
        let m = &mut self.mo[a];
        m.x = d.x + fmul(24 * FRACUNIT, cos(an));
        m.y = d.y + fmul(24 * FRACUNIT, sin(an));
        m.z = d.z;
        self.set_thing_position(a);
    }

    fn a_vile_attack(&mut self, a: usize) {
        self.a_face_target(a);
        let t = self.mo[a].target;
        if !self.check_sight(a, t) {
            return;
        }
        self.s_start(Org::Mobj(a), sfx_barexp);
        self.damage_mobj(t, a, a, 20);
        self.mo[t].momz = 1000 * FRACUNIT / self.info(t).mass;
        let an = fine(self.mo[a].angle);
        let fire = self.mo[a].tracer;
        if fire == NIL {
            return;
        }
        let (tx, ty) = (self.mo[t].x, self.mo[t].y);
        self.mo[fire].x = tx - fmul(24 * FRACUNIT, cos(an));
        self.mo[fire].y = ty - fmul(24 * FRACUNIT, sin(an));
        self.radius_attack(fire, a, 70);
    }

    // ---------------------------------------------------------------- mancubus, skulls

    fn fat_shot(&mut self, a: usize, spread: u32) {
        let m = self.missile_at_target(a, MT_FATSHOT);
        if spread != 0 {
            let sp = self.info(m).speed;
            let mo = &mut self.mo[m];
            mo.angle += spread;
            let an = fine(mo.angle);
            mo.momx = fmul(sp, cos(an));
            mo.momy = fmul(sp, sin(an));
        }
    }

    fn a_skull_attack(&mut self, a: usize) {
        let t = self.mo[a].target;
        if t == NIL {
            return;
        }
        self.mo[a].flags |= MF_SKULLFLY;
        let snd = self.info(a).attacksound;
        self.s_start(Org::Mobj(a), snd);
        self.a_face_target(a);
        let d = self.mo[t];
        let m = &mut self.mo[a];
        let an = fine(m.angle);
        m.momx = fmul(SKULLSPEED, cos(an));
        m.momy = fmul(SKULLSPEED, sin(an));
        let dist = (approx_distance(d.x - m.x, d.y - m.y) / SKULLSPEED).max(1);
        m.momz = (d.z + (d.height >> 1) - m.z) / dist;
    }

    fn pain_shoot_skull(&mut self, a: usize, angle: u32) {
        let count = self
            .thinkers
            .iter()
            .filter(|t| matches!(**t, Th::Mobj(m) if !self.mo[m].removed && self.mo[m].typ == MT_SKULL))
            .count();
        if count > 20 {
            return;
        }
        let an = fine(angle);
        let prestep = 4 * FRACUNIT + 3 * (self.info(a).radius + self.mobjinfo[MT_SKULL].radius) / 2;
        let m = self.mo[a];
        let x = m.x + fmul(prestep, cos(an));
        let y = m.y + fmul(prestep, sin(an));
        let n = self.spawn_mobj(x, y, m.z + 8 * FRACUNIT, MT_SKULL);
        if !self.try_move(n, x, y) {
            self.damage_mobj(n, a, a, 10000);
            return;
        }
        if m.is_thrall() {
            self.mo[n].flags |= MF_THRALL;
        }
        self.mo[n].target = self.mo[a].target;
        self.a_skull_attack(n);
    }

    // ---------------------------------------------------------------- deaths

    fn a_scream(&mut self, a: usize) {
        let s = match self.info(a).deathsound {
            0 => return,
            sfx_podth1 | sfx_podth2 | sfx_podth3 => sfx_podth1 + (self.p_random() % 3) as usize,
            sfx_bgdth1 | sfx_bgdth2 => sfx_bgdth1 + (self.p_random() % 2) as usize,
            s => s,
        };
        self.boss_sound(a, s);
    }

    fn other_alive(&self, a: usize, skip_thralls: bool) -> bool {
        self.thinkers.iter().any(|t| match *t {
            Th::Mobj(m) => {
                let o = &self.mo[m];
                !o.removed
                    && m != a
                    && o.typ == self.mo[a].typ
                    && o.health > 0
                    && !(skip_thralls && o.is_thrall())
            }
            _ => false,
        })
    }

    fn a_keen_die(&mut self, a: usize) {
        self.mo[a].flags &= !MF_SOLID;
        if !self.other_alive(a, false) {
            self.ev_do_door(666, DoorType::Open);
        }
    }

    fn a_boss_death(&mut self, a: usize) {
        let (typ, ep, map) = (self.mo[a].typ, self.gameepisode, self.gamemap);
        if self.mo[a].is_thrall() {
            return;
        }
        let ok = if self.commercial() {
            map == 7 && (typ == MT_FATSO || typ == MT_BABY)
        } else if !self.ult() {
            map == 8 && !(typ == MT_BRUISER && ep != 1)
        } else {
            match ep {
                1 => map == 8 && typ == MT_BRUISER,
                2 => map == 8 && typ == MT_CYBORG,
                3 => map == 8 && typ == MT_SPIDER,
                4 => (map == 6 && typ == MT_CYBORG) || (map == 8 && typ == MT_SPIDER),
                _ => map == 8,
            }
        };
        if !ok || !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        if self.other_alive(a, true) {
            return;
        }
        if self.commercial() {
            if typ == MT_FATSO {
                self.ev_do_floor(666, NIL, FloorType::LowerFloorToLowest);
            } else {
                self.ev_do_floor(667, NIL, FloorType::RaiseToTexture);
            }
            return;
        }
        match (ep, map) {
            (1, _) | (4, 8) => {
                self.ev_do_floor(666, NIL, FloorType::LowerFloorToLowest);
            }
            (4, 6) => {
                self.ev_do_door(666, DoorType::BlazeOpen);
            }
            _ => self.exit_level(),
        }
    }

    // ---------------------------------------------------------------- Icon of Sin

    fn brain_explosion(&mut self, x: i32, y: i32) {
        let z = 128 + self.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.mo[th].momz = self.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1);
        let r = self.p_random() & 7;
        let m = &mut self.mo[th];
        m.tics = (m.tics - r).max(1);
    }

    fn a_brain_spit(&mut self, a: usize) {
        self.en.easy = !self.en.easy;
        if self.gameskill <= 1 && !self.en.easy {
            return;
        }
        let n = self.en.braintargets.len();
        if n == 0 {
            return;
        }
        let targ = self.en.braintargets[self.en.braintargeton % n];
        self.en.braintargeton = (self.en.braintargeton + 1) % n;
        let m = self.spawn_missile(a, targ, MT_SPAWNSHOT);
        let dy = self.mo[targ].y - self.mo[a].y;
        let tics = self.states[self.mo[m].state].tics;
        let mo = &mut self.mo[m];
        mo.target = targ;
        mo.reactiontime = if mo.momy != 0 && tics != 0 { dy.wrapping_div(mo.momy) / tics } else { 0 };
        self.s_start(Org::Null, sfx_bospit);
    }

    fn a_spawn_fly(&mut self, a: usize) {
        self.mo[a].reactiontime -= 1;
        if self.mo[a].reactiontime != 0 {
            return;
        }
        let t = self.mo[self.mo[a].target];
        let fog = self.spawn_mobj(t.x, t.y, t.z, MT_SPAWNFIRE);
        self.s_start(Org::Mobj(fog), sfx_telept);
        let typ = match self.p_random() {
            0..=49 => MT_TROOP,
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
        let n = self.spawn_mobj(t.x, t.y, t.z, typ);
        if self.look_for_players(n, true) {
            let s = self.info(n).seestate;
            self.set_mobj_state(n, s);
        }
        let (x, y) = (self.mo[n].x, self.mo[n].y);
        self.teleport_move(n, x, y);
        self.remove_mobj(a);
    }

    // ---------------------------------------------------------------- dispatch

    pub fn mobj_action(&mut self, a: usize, act: Act) {
        let org = Org::Mobj(a);
        let has_target = self.mo[a].target != NIL;
        match act {
            Act::Look => self.a_look(a),
            Act::Chase => self.a_chase(a),
            Act::Hoof => {
                self.s_start(org, sfx_hoof);
                self.a_chase(a);
            }
            Act::Metal => {
                self.s_start(org, sfx_metal);
                self.a_chase(a);
            }
            Act::BabyMetal => {
                self.s_start(org, sfx_bspwlk);
                self.a_chase(a);
            }
            Act::FaceTarget => self.a_face_target(a),
            Act::PosAttack if has_target => {
                self.a_face_target(a);
                let an = self.mo[a].angle;
                let slope = self.aim_line_attack(a, an, MISSILERANGE);
                self.s_start(org, sfx_pistol);
                self.bullet(a, an, slope);
            }
            Act::SPosAttack if has_target => self.hitscan(a, 3),
            Act::CPosAttack if has_target => self.hitscan(a, 1),
            Act::CPosRefire => self.refire(a, 40),
            Act::SpidRefire => self.refire(a, 10),
            Act::BspiAttack if has_target => {
                self.a_face_target(a);
                self.missile_at_target(a, MT_ARACHPLAZ);
            }
            Act::TroopAttack if has_target => {
                self.a_face_target(a);
                if self.check_melee_range(a) {
                    self.claw(a, 8, 3, sfx_claw);
                } else {
                    self.missile_at_target(a, MT_TROOPSHOT);
                }
            }
            Act::SargAttack if has_target => {
                self.a_face_target(a);
                if self.gameversion < EXE_1_5 {
                    let d = (self.p_random() % 10 + 1) * 4;
                    let an = self.mo[a].angle;
                    self.line_attack(a, an, MELEERANGE, 0, d);
                } else if self.check_melee_range(a) {
                    self.claw(a, 10, 4, 0);
                }
            }
            Act::HeadAttack if has_target => {
                self.a_face_target(a);
                if self.check_melee_range(a) {
                    self.claw(a, 6, 10, 0);
                } else {
                    self.missile_at_target(a, MT_HEADSHOT);
                }
            }
            Act::CyberAttack if has_target => {
                self.a_face_target(a);
                self.missile_at_target(a, MT_ROCKET);
            }
            Act::BruisAttack if has_target => {
                if self.check_melee_range(a) {
                    self.claw(a, 8, 10, sfx_claw);
                } else {
                    self.missile_at_target(a, MT_BRUISERSHOT);
                }
            }
            Act::SkelMissile if has_target => {
                self.a_face_target(a);
                self.mo[a].z += 16 * FRACUNIT;
                let m = self.missile_at_target(a, MT_TRACER);
                self.mo[a].z -= 16 * FRACUNIT;
                let t = self.mo[a].target;
                let m = &mut self.mo[m];
                m.x += m.momx;
                m.y += m.momy;
                m.tracer = t;
            }
            Act::Tracer => self.a_tracer(a),
            Act::SkelWhoosh if has_target => {
                self.a_face_target(a);
                self.s_start(org, sfx_skeswg);
            }
            Act::SkelFist if has_target => {
                self.a_face_target(a);
                if self.check_melee_range(a) {
                    self.claw(a, 10, 6, sfx_skepch);
                }
            }
            Act::VileChase => self.a_vile_chase(a),
            Act::VileStart => self.s_start(org, sfx_vilatk),
            Act::VileTarget if has_target => {
                self.a_face_target(a);
                let t = self.mo[a].target;
                let d = self.mo[t];
                let fog = self.spawn_mobj(d.x, d.x, d.z, MT_FIRE);
                self.mo[a].tracer = fog;
                self.mo[fog].target = a;
                self.mo[fog].tracer = t;
                self.a_fire(fog);
            }
            Act::VileAttack if has_target => self.a_vile_attack(a),
            Act::StartFire => {
                self.s_start(org, sfx_flamst);
                self.a_fire(a);
            }
            Act::FireCrackle => {
                self.s_start(org, sfx_flame);
                self.a_fire(a);
            }
            Act::Fire => self.a_fire(a),
            Act::FatRaise => {
                self.a_face_target(a);
                self.s_start(org, sfx_manatk);
            }
            Act::FatAttack1 if has_target => {
                self.a_face_target(a);
                self.mo[a].angle += FATSPREAD;
                self.fat_shot(a, 0);
                self.fat_shot(a, FATSPREAD);
            }
            Act::FatAttack2 if has_target => {
                self.a_face_target(a);
                self.mo[a].angle -= FATSPREAD;
                self.fat_shot(a, 0);
                self.fat_shot(a, (FATSPREAD * 2).wrapping_neg());
            }
            Act::FatAttack3 if has_target => {
                self.a_face_target(a);
                self.fat_shot(a, (FATSPREAD / 2).wrapping_neg());
                self.fat_shot(a, FATSPREAD / 2);
            }
            Act::SkullAttack => self.a_skull_attack(a),
            Act::PainAttack if has_target => {
                self.a_face_target(a);
                self.pain_shoot_skull(a, self.mo[a].angle);
            }
            Act::PainDie => {
                self.mo[a].flags &= !MF_SOLID;
                for o in [ANG90, ANG180, ANG270] {
                    self.pain_shoot_skull(a, self.mo[a].angle + o);
                }
            }
            Act::Scream => self.a_scream(a),
            Act::XScream => self.s_start(org, sfx_slop),
            Act::Pain => {
                let s = self.info(a).painsound;
                if s != 0 {
                    self.s_start(org, s);
                }
            }
            Act::Fall => self.mo[a].flags &= !MF_SOLID,
            Act::Explode => self.radius_attack(a, self.mo[a].target, 128),
            Act::PlayerScream => {
                let hi = self.commercial() && self.mo[a].health < -50;
                self.s_start(org, if hi { sfx_pdiehi } else { sfx_pldeth });
            }
            Act::KeenDie => self.a_keen_die(a),
            Act::BossDeath => self.a_boss_death(a),
            Act::BrainAwake => {
                self.en.braintargeton = 0;
                self.en.braintargets = self
                    .thinkers
                    .iter()
                    .filter_map(|t| match *t {
                        Th::Mobj(m) if !self.mo[m].removed && self.mo[m].typ == MT_BOSSTARGET => Some(m),
                        _ => None,
                    })
                    .collect();
                self.s_start(Org::Null, sfx_bossit);
            }
            Act::BrainPain => self.s_start(Org::Null, sfx_bospn),
            Act::BrainScream => {
                let m = self.mo[a];
                let mut x = m.x - 196 * FRACUNIT;
                while x < m.x + 320 * FRACUNIT {
                    self.brain_explosion(x, m.y - 320 * FRACUNIT);
                    x += 8 * FRACUNIT;
                }
                self.s_start(Org::Null, sfx_bosdth);
            }
            Act::BrainExplode => {
                let x = self.mo[a].x + self.p_subrandom() * 2048;
                self.brain_explosion(x, self.mo[a].y);
            }
            Act::BrainDie => self.exit_level(),
            Act::BrainSpit => self.a_brain_spit(a),
            Act::SpawnSound => {
                self.s_start(org, sfx_boscub);
                self.a_spawn_fly(a);
            }
            Act::SpawnFly => self.a_spawn_fly(a),
            Act::BFGSpray => self.a_bfg_spray(a),
            _ => {}
        }
    }
}
