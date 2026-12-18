//! Objects: creation, states, turns, missiles, puffs, blood, bodies (chapter 04).
use super::*;
use crate::data::tables::*;
use crate::data::tables::Action;

pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xe800;
pub const GRAVITY: i32 = FRACUNIT;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;

// Type numbers (things.json)
pub const MT_PLAYER: usize = 0;
pub const MT_POSSESSED: usize = 1;
pub const MT_SHOTGUY: usize = 2;
pub const MT_VILE: usize = 3;
pub const MT_FIRE: usize = 4;
pub const MT_UNDEAD: usize = 5;
pub const MT_TRACER: usize = 6;
pub const MT_SMOKE: usize = 7;
pub const MT_FATSO: usize = 8;
pub const MT_FATSHOT: usize = 9;
pub const MT_CHAINGUY: usize = 10;
pub const MT_TROOP: usize = 11;
pub const MT_SERGEANT: usize = 12;
pub const MT_SHADOWS: usize = 13;
pub const MT_HEAD: usize = 14;
pub const MT_BRUISER: usize = 15;
pub const MT_BRUISERSHOT: usize = 16;
pub const MT_KNIGHT: usize = 17;
pub const MT_SKULL: usize = 18;
pub const MT_SPIDER: usize = 19;
pub const MT_BABY: usize = 20;
pub const MT_CYBORG: usize = 21;
pub const MT_PAIN: usize = 22;
pub const MT_WOLFSS: usize = 23;
pub const MT_KEEN: usize = 24;
pub const MT_BOSSBRAIN: usize = 25;
pub const MT_BOSSSPIT: usize = 26;
pub const MT_BOSSTARGET: usize = 27;
pub const MT_SPAWNSHOT: usize = 28;
pub const MT_SPAWNFIRE: usize = 29;
pub const MT_BARREL: usize = 30;
pub const MT_TROOPSHOT: usize = 31;
pub const MT_HEADSHOT: usize = 32;
pub const MT_ROCKET: usize = 33;
pub const MT_PLASMA: usize = 34;
pub const MT_BFG: usize = 35;
pub const MT_ARACHPLAZ: usize = 36;
pub const MT_PUFF: usize = 37;
pub const MT_BLOOD: usize = 38;
pub const MT_TFOG: usize = 39;
pub const MT_IFOG: usize = 40;
pub const MT_TELEPORTMAN: usize = 41;
pub const MT_EXTRABFG: usize = 42;
pub const MT_CLIP: usize = 63;
pub const MT_CHAINGUN: usize = 73;
pub const MT_SHOTGUN: usize = 77;

pub const S_PLAY: usize = 149;
pub const S_PLAY_RUN1: usize = 150;
pub const S_PLAY_ATK1: usize = 154;
pub const S_PLAY_ATK2: usize = 155;

impl Game {
    #[inline] pub fn mo(&self, id: Id) -> &Mobj { &self.level.mobjs[id] }
    #[inline] pub fn mo_mut(&mut self, id: Id) -> &mut Mobj { &mut self.level.mobjs[id] }

    /// §2 enter a state. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: Id, mut state: usize) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mo_mut(id).state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.info.states[state];
            {
                let mo = self.mo_mut(id);
                mo.state = state;
                mo.tics = st.tics;
                mo.sprite = st.sprite;
                mo.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(id, st.action);
            }
            state = st.next as usize;
            if self.mo(id).tics != 0 { break; }
            guard += 1;
            if guard > 100000 { crate::fatal("endless chain of states with duration 0"); }
        }
        true
    }

    /// §3.1 create an object.
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, kind: usize) -> Id {
        let info = self.info.things[kind];
        let mut mo = Mobj {
            kind, x, y, radius: info.radius, height: info.height, flags: info.flags, health: info.spawnhealth,
            snext: NONE, sprev: NONE, bnext: NONE, bprev: NONE, ..Default::default()
        };
        if self.skill != 4 { mo.reactiontime = info.reactiontime; }
        mo.lastlook = self.rng.p() % 4;
        let st = self.info.states[info.spawnstate as usize];
        mo.state = info.spawnstate as usize;
        mo.tics = st.tics;
        mo.sprite = st.sprite;
        mo.frame = st.frame;
        let id = self.level.mobjs.len();
        mo.thinker = self.level.thinkers.len();
        self.level.mobjs.push(mo);
        self.level.thinkers.push(Thinker::Mobj(id));
        self.set_thing_position(id);
        let sec = self.level.m.subsectors[self.mo(id).subsector].sector;
        let (fl, cl) = (self.level.m.sectors[sec].floorheight, self.level.m.sectors[sec].ceilingheight);
        let mo = self.mo_mut(id);
        mo.floorz = fl;
        mo.ceilingz = cl;
        mo.z = if z == ONFLOORZ { fl } else if z == ONCEILINGZ { cl.wrapping_sub(info.height) } else { z };
        id
    }

    /// §3.2 remove an object.
    pub fn remove_mobj(&mut self, id: Id) {
        if self.mo(id).removed { return; }
        let (flags, kind) = (self.mo(id).flags, self.mo(id).kind);
        if flags & MF_PICKUP != 0 && flags & MF_DROPPED == 0 && kind != 56 && kind != 58 {
            // invulnerability (56) and partial invisibility (58) excluded
            let sp = self.mo(id).spawnpoint;
            if self.level.itemrespawnque.len() >= 127 { self.level.itemrespawnque.pop_front(); }
            self.level.itemrespawnque.push_back((sp, self.leveltime));
        }
        self.unset_thing_position(id);
        crate::sound::stop_sound(self, crate::sound::Origin::Mobj(id));
        let t = self.mo(id).thinker;
        self.level.thinkers[t] = Thinker::Removed;
        self.mo_mut(id).removed = true;
        // Variant §7: removing a host ends the possession.
        self.possess_host_gone(id, false);
    }

    /// §4 an object's turn.
    pub fn mobj_thinker(&mut self, id: Id) {
        let (mx, my, charging) = { let m = self.mo(id); (m.momx, m.momy, m.flags & MF_CHARGING != 0) };
        if mx != 0 || my != 0 || charging {
            self.xy_movement(id);
            if self.mo(id).removed { return; }
        }
        let (z, fz, mz) = { let m = self.mo(id); (m.z, m.floorz, m.momz) };
        if z != fz || mz != 0 {
            self.z_movement(id);
            if self.mo(id).removed { return; }
        }
        if self.mo(id).tics != -1 {
            self.mo_mut(id).tics -= 1;
            if self.mo(id).tics == 0 {
                let next = self.info.states[self.mo(id).state].next as usize;
                self.set_mobj_state(id, next);
            }
        } else {
            // §8.1 coming back
            if self.mo(id).flags & MF_COUNTS_AS_KILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mo_mut(id).movecount += 1;
            if self.mo(id).movecount < 12 * 35 { return; }
            if self.leveltime & 31 != 0 { return; }
            if self.rng.p() > 4 { return; }
            self.nightmare_respawn(id);
        }
    }

    fn nightmare_respawn(&mut self, id: Id) {
        let sp = self.mo(id).spawnpoint;
        let x = (sp.x as i32) << 16;
        let y = (sp.y as i32) << 16;
        if !self.check_position(id, x, y) { return; }
        let (ox, oy, ss) = { let m = self.mo(id); (m.x, m.y, m.subsector) };
        let fz = self.level.m.sectors[self.level.m.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(ox, oy, fz, MT_TFOG);
        self.start_sound(Some(fog), SFX_TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fz = self.level.m.sectors[self.level.m.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x, y, fz, MT_TFOG);
        self.start_sound(Some(fog), SFX_TELEPT);
        let kind = self.mo(id).kind;
        let z = if self.info.things[kind].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, kind);
        self.mo_mut(n).spawnpoint = sp;
        self.mo_mut(n).angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 { self.mo_mut(n).flags |= MF_AMBUSH; }
        self.mo_mut(n).reactiontime = 18;
        self.remove_mobj(id);
    }

    /// §4.1 sideways movement.
    pub fn xy_movement(&mut self, id: Id) {
        if self.mo(id).momx == 0 && self.mo(id).momy == 0 {
            if self.mo(id).flags & MF_CHARGING != 0 {
                let m = self.mo_mut(id);
                m.flags &= !MF_CHARGING;
                m.momx = 0; m.momy = 0; m.momz = 0;
                let s = self.info.things[self.mo(id).kind].spawnstate as usize;
                self.set_mobj_state(id, s);
            }
            return;
        }
        let player = self.mo(id).player;
        {
            let m = self.mo_mut(id);
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mo(id).momx;
        let mut ymove = self.mo(id).momy;
        loop {
            let (ptryx, ptryy);
            let (x, y) = (self.mo(id).x, self.mo(id).y);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = x.wrapping_add(xmove / 2);
                ptryy = y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = x.wrapping_add(xmove);
                ptryy = y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(id, ptryx, ptryy) {
                if self.mo(id).player.is_some() {
                    self.slide_move(id);
                } else if self.mo(id).flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.g.ceilingline {
                        if let Some(b) = self.level.m.lines[cl].backsector {
                            if self.level.m.sectors[b].ceilingpic == self.level.sky_flat {
                                self.remove_mobj(id);
                                return;
                            }
                        }
                    }
                    self.explode_missile(id);
                } else {
                    let m = self.mo_mut(id);
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 { break; }
        }
        // slowing down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let m = self.mo_mut(id); m.momx = 0; m.momy = 0; return;
            }
        }
        let m = self.mo(id);
        if m.flags & (MF_MISSILE | MF_CHARGING) != 0 { return; }
        if m.z > m.floorz { return; }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.level.m.subsectors[m.subsector].sector;
                if m.floorz != self.level.m.sectors[sec].floorheight { return; }
            }
        }
        let still = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let cmd_zero = match player {
            None => true,
            Some(p) => {
                let c = self.effective_cmd(p);
                c.forwardmove == 0 && c.sidemove == 0
            }
        };
        if still && cmd_zero {
            if let Some(p) = player {
                if let Some(body) = self.players[p].mo {
                    let s = self.mo(body).state;
                    if (S_PLAY_RUN1..S_PLAY_RUN1 + 4).contains(&s) {
                        self.set_mobj_state(body, S_PLAY);
                    }
                }
            }
            let m = self.mo_mut(id);
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = self.mo_mut(id);
            m.momx = fmul(m.momx, FRICTION);
            m.momy = fmul(m.momy, FRICTION);
        }
    }

    /// §4.2 vertical movement.
    pub fn z_movement(&mut self, id: Id) {
        let player = self.mo(id).player;
        if let Some(p) = player {
            let (z, fz) = (self.mo(id).z, self.mo(id).floorz);
            if z < fz {
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(fz.wrapping_sub(z));
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        { let m = self.mo_mut(id); m.z = m.z.wrapping_add(m.momz); }
        let m = self.mo(id);
        if m.flags & MF_FLOATS != 0 && m.flags & (MF_CHARGING | MF_ADJUSTING_HEIGHT) == 0 {
            if m.possessor.is_some() {
                // Variant §5: a floating host keeps 32 units above its floor.
                let target_z = m.floorz.wrapping_add(32 * FRACUNIT);
                let d = target_z.wrapping_sub(m.z);
                if d > 4 * FRACUNIT { self.mo_mut(id).z += 4 * FRACUNIT; }
                else if d < -4 * FRACUNIT { self.mo_mut(id).z -= 4 * FRACUNIT; }
            } else if let Some(t) = m.target {
                let tm = self.mo(t);
                let dist = approx_distance(m.x.wrapping_sub(tm.x), m.y.wrapping_sub(tm.y));
                let delta = tm.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                if delta < 0 && dist < delta.wrapping_mul(-3) {
                    self.mo_mut(id).z -= 4 * FRACUNIT;
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    self.mo_mut(id).z += 4 * FRACUNIT;
                }
            }
        }
        let m = self.mo(id);
        if m.z <= m.floorz {
            let ultimate = self.version >= Version::Ultimate;
            if ultimate && m.flags & MF_CHARGING != 0 { let mm = self.mo_mut(id); mm.momz = mm.momz.wrapping_neg(); }
            if self.mo(id).momz < 0 {
                if let Some(p) = player {
                    if self.mo(id).momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mo(id).momz >> 3;
                        self.start_sound(Some(id), SFX_OOF);
                    }
                }
                self.mo_mut(id).momz = 0;
            }
            { let mm = self.mo_mut(id); mm.z = mm.floorz; }
            if !ultimate && self.mo(id).flags & MF_CHARGING != 0 { let mm = self.mo_mut(id); mm.momz = mm.momz.wrapping_neg(); }
            let m = self.mo(id);
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NO_GRAVITY == 0 {
            let mm = self.mo_mut(id);
            if mm.momz == 0 { mm.momz = -GRAVITY * 2; } else { mm.momz -= GRAVITY; }
        }
        let m = self.mo(id);
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let mm = self.mo_mut(id);
            if mm.momz > 0 { mm.momz = 0; }
            mm.z = mm.ceilingz.wrapping_sub(mm.height);
            if mm.flags & MF_CHARGING != 0 { mm.momz = mm.momz.wrapping_neg(); }
            if mm.flags & MF_MISSILE != 0 && mm.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(id);
            }
        }
    }

    /// Shorten a duration: one draw & 3.
    fn shorten(&mut self, id: Id) {
        let r = self.rng.p() & 3;
        let m = self.mo_mut(id);
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
    }

    /// §6.1 a missile explodes.
    pub fn explode_missile(&mut self, id: Id) {
        { let m = self.mo_mut(id); m.momx = 0; m.momy = 0; m.momz = 0; }
        let ds = self.info.things[self.mo(id).kind].deathstate as usize;
        self.set_mobj_state(id, ds);
        self.shorten(id);
        self.mo_mut(id).flags &= !MF_MISSILE;
        let snd = self.info.things[self.mo(id).kind].deathsound;
        if snd != 0 { self.start_sound(Some(id), snd); }
    }

    /// §6.2 launch check.
    pub fn check_missile_spawn(&mut self, id: Id) {
        self.shorten(id);
        {
            let m = self.mo_mut(id);
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = (self.mo(id).x, self.mo(id).y);
        if !self.try_move(id, x, y) { self.explode_missile(id); }
    }

    /// A monster's missile (§6.2). `dest` None acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: Id, dest: Option<Id>, kind: usize) -> Id {
        let (sx, sy, sz) = { let s = self.mo(source); (s.x, s.y, s.z) };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), kind);
        let ss = self.info.things[kind].seesound;
        if ss != 0 { self.start_sound(Some(th), ss); }
        self.mo_mut(th).target = Some(source);
        let (dx, dy, dz, shadow) = match dest { Some(d) => { let m = self.mo(d); (m.x, m.y, m.z, m.flags & MF_SHADOWED != 0) } None => (0, 0, 0, false) };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if shadow { an = an.wrapping_add(self.rng.spread(20) as u32); }
        let speed = self.info.things[kind].speed;
        self.mo_mut(th).angle = an;
        let f = fine(an);
        self.mo_mut(th).momx = fmul(speed, finecosine(f));
        self.mo_mut(th).momy = fmul(speed, finesine(f));
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 { dist = 1; }
        self.mo_mut(th).momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    /// A player's missile (§6.2), also used by hosts (VARIANT §5).
    pub fn spawn_player_missile(&mut self, source: Id, kind: usize) -> Id {
        let mut an = self.mo(source).angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.g.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.g.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.g.linetarget.is_none() {
                an = self.mo(source).angle;
                slope = 0;
            }
        }
        let (x, y, z) = { let s = self.mo(source); (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT)) };
        let th = self.spawn_mobj(x, y, z, kind);
        let ss = self.info.things[kind].seesound;
        if ss != 0 { self.start_sound(Some(th), ss); }
        self.mo_mut(th).target = Some(source);
        self.mo_mut(th).angle = an;
        let speed = self.info.things[kind].speed;
        let f = fine(an);
        self.mo_mut(th).momx = fmul(speed, finecosine(f));
        self.mo_mut(th).momy = fmul(speed, finesine(f));
        self.mo_mut(th).momz = fmul(speed, slope);
        self.check_missile_spawn(th);
        th
    }

    /// §6.3 bullet puff.
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.spread(10));
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mo_mut(th).momz = FRACUNIT;
        self.shorten(th);
        if self.g.attackrange == 64 * FRACUNIT { self.set_mobj_state(th, 95); }
    }

    /// §6.4 blood.
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.spread(10));
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mo_mut(th).momz = FRACUNIT * 2;
        self.shorten(th);
        if (9..=12).contains(&damage) { self.set_mobj_state(th, 91); }
        else if damage < 9 { self.set_mobj_state(th, 92); }
    }

    /// The command that the player's slowing down reads (chapter 04 §4.1, VARIANT §4).
    pub fn effective_cmd(&self, p: usize) -> TicCmd {
        let mut c = self.players[p].cmd;
        if self.players[p].host.is_some() { c.forwardmove = 0; c.sidemove = 0; }
        c
    }
}
