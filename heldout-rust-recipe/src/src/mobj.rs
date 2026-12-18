//! Objects: creation, states, movement (chapter 04).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

impl Game {
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, ty: i32) -> usize {
        let info = self.mobjinfo[ty as usize];
        let reactiontime = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate as usize];
        let m = Mobj {
            x, y, z: 0,
            snext: NIL, sprev: NIL, angle: 0,
            sprite: st.sprite, frame: st.frame,
            bnext: NIL, bprev: NIL, subsector: 0,
            floorz: 0, ceilingz: 0,
            radius: info.radius, height: info.height,
            momx: 0, momy: 0, momz: 0,
            type_: ty, tics: st.tics, state: info.spawnstate,
            flags: info.flags, health: info.spawnhealth,
            movedir: 0, movecount: 0, target: None, reactiontime, threshold: 0,
            player: None, lastlook, spawnpoint: MapThing::default(), tracer: None,
            removed: false, validcount: 0,
        };
        let id = self.new_mobj_id(m);
        self.set_thing_position(id);
        let sec = self.sector_of(id);
        let fz = self.sectors[sec].floorheight;
        let cz = self.sectors[sec].ceilingheight;
        let mo = &mut self.mobjs[id];
        mo.floorz = fz;
        mo.ceilingz = cz;
        mo.z = if z == ONFLOORZ { fz } else if z == ONCEILINGZ { cz.wrapping_sub(info.height) } else { z };
        self.add_thinker(Thinker::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, mo: usize) {
        let m = &self.mobjs[mo];
        if (m.flags & MF_PICKUP) != 0 && (m.flags & MF_DROPPED) == 0 && m.type_ != MT_INVULNERABILITY && m.type_ != MT_PARTIAL_INVISIBILITY {
            let sp = m.spawnpoint;
            self.itemrespawnque.push((sp, self.leveltime));
            if self.itemrespawnque.len() > 127 { self.itemrespawnque.remove(0); }
        }
        self.unset_thing_position(mo);
        self.stop_sound_origin(SoundOrigin::Mobj(mo));
        self.mobjs[mo].removed = true;
        // the thinker slot is found and cleared lazily
        if let Some(pos) = self.thinkers.iter().rposition(|t| *t == Thinker::Mobj(mo)) {
            self.thinkers[pos] = Thinker::Removed;
        }
    }

    /// Enter a state (04 §2). Returns false if the object was removed by state 0.
    pub fn set_mobj_state(&mut self, mo: usize, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[mo].state = 0;
                if !self.mobjs[mo].removed { self.remove_mobj(mo); }
                return false;
            }
            let st = self.states[state as usize];
            {
                let m = &mut self.mobjs[mo];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != A::None { self.call_mobj_action(st.action, mo); }
            state = st.next;
            if self.mobjs[mo].tics != 0 { break; }
            guard += 1;
            if guard > 100000 { fatal("P_SetMobjState: endless chain of states"); }
        }
        true
    }

    pub fn set_thing_position(&mut self, id: usize) {
        let (x, y) = (self.mobjs[id].x, self.mobjs[id].y);
        let ss = self.point_in_subsector(x, y);
        self.mobjs[id].subsector = ss;
        let flags = self.mobjs[id].flags;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let sec = self.subsectors[ss].sector;
            let head = self.sectors[sec].thinglist;
            self.mobjs[id].sprev = NIL;
            self.mobjs[id].snext = head;
            if head != NIL { self.mobjs[head].sprev = id; }
            self.sectors[sec].thinglist = id;
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
            match self.block_index(bx, by) {
                Some(idx) => {
                    let head = self.blocklinks[idx];
                    self.mobjs[id].bprev = NIL;
                    self.mobjs[id].bnext = head;
                    if head != NIL { self.mobjs[head].bprev = id; }
                    self.blocklinks[idx] = id;
                }
                None => {
                    self.mobjs[id].bnext = NIL;
                    self.mobjs[id].bprev = NIL;
                }
            }
        }
    }

    pub fn block_index(&self, bx: i32, by: i32) -> Option<usize> {
        if bx >= 0 && bx < self.bmapwidth && by >= 0 && by < self.bmapheight {
            let i = (by.wrapping_mul(self.bmapwidth).wrapping_add(bx)) as usize;
            if i < self.blocklinks.len() { Some(i) } else { None }
        } else { None }
    }

    pub fn unset_thing_position(&mut self, id: usize) {
        let m = self.mobjs[id].clone();
        if m.flags & MF_NOT_IN_SECTOR_LIST == 0 {
            if m.snext != NIL { self.mobjs[m.snext].sprev = m.sprev; }
            if m.sprev != NIL { self.mobjs[m.sprev].snext = m.snext; } else {
                let sec = self.subsectors[m.subsector].sector;
                self.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOT_IN_BLOCKMAP == 0 {
            if m.bnext != NIL { self.mobjs[m.bnext].bprev = m.bprev; }
            if m.bprev != NIL { self.mobjs[m.bprev].bnext = m.bnext; } else {
                let bx = m.x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
                let by = m.y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
                if let Some(idx) = self.block_index(bx, by) { self.blocklinks[idx] = m.bnext; }
            }
        }
    }

    /// An object's turn (04 §4).
    pub fn mobj_thinker(&mut self, mo: usize) {
        {
            let m = &self.mobjs[mo];
            if m.momx != 0 || m.momy != 0 || (m.flags & MF_CHARGING) != 0 {
                self.xy_movement(mo);
                if self.mobjs[mo].removed { return; }
            }
        }
        {
            let m = &self.mobjs[mo];
            if m.z != m.floorz || m.momz != 0 {
                self.z_movement(mo);
                if self.mobjs[mo].removed { return; }
            }
        }
        if self.mobjs[mo].tics != -1 {
            self.mobjs[mo].tics -= 1;
            if self.mobjs[mo].tics == 0 {
                let next = self.states[self.mobjs[mo].state as usize].next;
                self.set_mobj_state(mo, next);
            }
        } else {
            if self.mobjs[mo].flags & MF_COUNTS_AS_KILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mobjs[mo].movecount += 1;
            if self.mobjs[mo].movecount < 12 * TICRATE { return; }
            if self.leveltime & 31 != 0 { return; }
            if self.p_random() > 4 { return; }
            self.nightmare_respawn(mo);
        }
    }

    fn xy_movement(&mut self, mo: usize) {
        if self.mobjs[mo].momx == 0 && self.mobjs[mo].momy == 0 {
            if self.mobjs[mo].flags & MF_CHARGING != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let s = self.mobjinfo[m.type_ as usize].spawnstate;
                self.set_mobj_state(mo, s);
            }
            return;
        }
        let player = self.mobjs[mo].player;
        {
            let m = &mut self.mobjs[mo];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mobjs[mo].momx;
        let mut ymove = self.mobjs[mo].momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mobjs[mo].x.wrapping_add(xmove / 2);
                ptryy = self.mobjs[mo].y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[mo].x.wrapping_add(xmove);
                ptryy = self.mobjs[mo].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mobjs[mo].player.is_some() {
                    self.slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.lines[cl].backsector {
                            if self.sectors[bs].ceilingpic == self.skyflatnum {
                                self.remove_mobj(mo);
                                return;
                            }
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    self.mobjs[mo].momx = 0;
                    self.mobjs[mo].momy = 0;
                }
            }
            if self.mobjs[mo].removed { return; }
            if xmove == 0 && ymove == 0 { break; }
        }
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[mo].momx = 0;
                self.mobjs[mo].momy = 0;
                return;
            }
        }
        let m = &self.mobjs[mo];
        if m.flags & (MF_MISSILE | MF_CHARGING) != 0 { return; }
        if m.z > m.floorz { return; }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.subsectors[m.subsector].sector;
                if m.floorz != self.sectors[sec].floorheight { return; }
            }
        }
        let stop = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED
            && match player { None => true, Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0 };
        if stop {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.mobjs[pmo].state;
                    if ((s - S_PLAYER_CHASE_1) as u32) < 4 { self.set_mobj_state(pmo, S_PLAYER); }
                }
            }
            self.mobjs[mo].momx = 0;
            self.mobjs[mo].momy = 0;
        } else {
            let m = &mut self.mobjs[mo];
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, mo: usize) {
        if let Some(p) = self.mobjs[mo].player {
            let m = &self.mobjs[mo];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[mo];
            m.z = m.z.wrapping_add(m.momz);
        }
        let m = self.mobjs[mo].clone();
        if m.flags & MF_FLOATS != 0 {
            if let Some(t) = m.target {
                if m.flags & MF_CHARGING == 0 && m.flags & MF_ADJUSTING_HEIGHT == 0 {
                    let tm = &self.mobjs[t];
                    let dist = aprox_distance(m.x.wrapping_sub(tm.x), m.y.wrapping_sub(tm.y));
                    let delta = tm.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        self.mobjs[mo].z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mobjs[mo].z += FLOATSPEED;
                    }
                }
            }
        }
        let correct_bounce = self.version >= GameVersion::Ultimate;
        if self.mobjs[mo].z <= self.mobjs[mo].floorz {
            if correct_bounce && self.mobjs[mo].flags & MF_CHARGING != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].momz < 0 {
                if let Some(p) = self.mobjs[mo].player {
                    if self.mobjs[mo].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[mo].momz >> 3;
                        self.start_sound(SoundOrigin::Mobj(mo), SFX_OOF);
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            self.mobjs[mo].z = self.mobjs[mo].floorz;
            if !correct_bounce && self.mobjs[mo].flags & MF_CHARGING != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].flags & MF_MISSILE != 0 && self.mobjs[mo].flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mobjs[mo].flags & MF_NO_GRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 { m.momz = -GRAVITY * 2; } else { m.momz -= GRAVITY; }
        }
        let m = &mut self.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            if m.momz > 0 { m.momz = 0; }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_CHARGING != 0 { m.momz = m.momz.wrapping_neg(); }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mo: usize) {
        let sp = self.mobjs[mo].spawnpoint;
        let x = (sp.x as i32) << 16;
        let y = (sp.y as i32) << 16;
        if !self.check_position(mo, x, y) { return; }
        let sec = self.sector_of(mo);
        let (ox, oy) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let f = self.spawn_mobj(ox, oy, self.sectors[sec].floorheight, MT_TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(f), SFX_TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fz, MT_TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(f), SFX_TELEPT);
        let ty = self.mobjs[mo].type_;
        let z = if self.mobjinfo[ty as usize].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ty);
        self.mobjs[n].spawnpoint = sp;
        self.mobjs[n].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 { self.mobjs[n].flags |= MF_AMBUSH; }
        self.mobjs[n].reactiontime = 18;
        self.remove_mobj(mo);
    }

    /// Items come back (04 §8.2).
    pub fn respawn_specials(&mut self) {
        if self.opts.deathmatch != 2 { return; }
        if self.itemrespawnque.is_empty() { return; }
        let (mt, t) = self.itemrespawnque[0];
        if self.leveltime.wrapping_sub(t) < 30 * 35 { return; }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let ss = self.point_in_subsector(x, y);
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fz, MT_ITEM_FOG);
        self.start_sound(SoundOrigin::Mobj(f), SFX_ITMBK);
        let mut ty = None;
        for (i, info) in self.mobjinfo.iter().enumerate() {
            if info.doomednum == mt.type_ as i32 { ty = Some(i as i32); break; }
        }
        let ty = match ty { Some(t) => t, None => fatal("P_RespawnSpecials: Failed to find mobj type") };
        let z = if self.mobjinfo[ty as usize].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ty);
        self.mobjs[n].spawnpoint = mt;
        self.mobjs[n].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.itemrespawnque.remove(0);
    }

    pub fn explode_missile(&mut self, mo: usize) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ty = self.mobjs[mo].type_ as usize;
        self.set_mobj_state(mo, self.mobjinfo[ty].deathstate);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        m.flags &= !MF_MISSILE;
        let ds = self.mobjinfo[ty].deathsound;
        if ds != 0 { self.start_sound(SoundOrigin::Mobj(mo), ds); }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BULLET_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        if self.attackrange == MELEERANGE { self.set_mobj_state(th, S_BULLET_PUFF_3); }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        if damage <= 12 && damage >= 9 { self.set_mobj_state(th, S_BLOOD_2); } else if damage < 9 { self.set_mobj_state(th, S_BLOOD_3); }
    }

    pub fn check_missile_spawn(&mut self, th: usize) {
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }

    /// Position of an optional object, or the made-up one at 0,0,0 of height 0.
    pub fn mobj_pos(&self, m: Option<usize>) -> (Fixed, Fixed, Fixed, i32) {
        match m { Some(i) => (self.mobjs[i].x, self.mobjs[i].y, self.mobjs[i].z, self.mobjs[i].flags), None => (0, 0, 0, 0) }
    }

    pub fn spawn_missile(&mut self, source: usize, dest: Option<usize>, ty: i32) -> usize {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), ty);
        let ss = self.mobjinfo[ty as usize].seesound;
        if ss != 0 { self.start_sound(SoundOrigin::Mobj(th), ss); }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = self.mobj_pos(dest);
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 {
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let speed = self.mobjinfo[ty as usize].speed;
        let m = &mut self.mobjs[th];
        m.angle = an;
        let f = fine(an);
        m.momx = fixed_mul(speed, finecosine(f));
        m.momy = fixed_mul(speed, finesine(f));
        let mut dist = aprox_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: usize, ty: i32) {
        let mut an = self.mobjs[source].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mobjs[source].angle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z.wrapping_add(4 * 8 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, ty);
        let ss = self.mobjinfo[ty as usize].seesound;
        if ss != 0 { self.start_sound(SoundOrigin::Mobj(th), ss); }
        let speed = self.mobjinfo[ty as usize].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine(fine(an)));
        m.momy = fixed_mul(speed, finesine(fine(an)));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }
}
