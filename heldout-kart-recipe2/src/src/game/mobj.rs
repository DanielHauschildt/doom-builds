//! Objects: creation, removal, states, and their turn (chapter 04 §2-4, §6).
#![allow(dead_code)]
use super::defs::*;
use super::*;
use crate::data::Action;

pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xe800;

impl Game {
    /// Chapter 04 §3.1.
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, ty: usize) -> MobjId {
        let info = self.info.mobjinfo[ty];
        let id = self.mobjs.len() as MobjId;
        let mut m = Mobj {
            x,
            y,
            ty,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            reactiontime: if self.gameskill != 4 { info.reactiontime } else { 0 },
            snext: NONE,
            sprev: NONE,
            bnext: NONE,
            bprev: NONE,
            movedir: 0,
            in_blockmap_cell: -1,
            ..Default::default()
        };
        m.lastlook = self.p_random() % 4;
        let st = self.info.states[info.spawnstate as usize];
        m.state = info.spawnstate as usize;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        self.mobjs.push(m);
        self.set_thing_position(id);
        let ss = self.mo(id).subsector;
        let sec = self.subsectors[ss].sector;
        let (fl, ce) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
        let mo = self.mo_mut(id);
        mo.floorz = fl;
        mo.ceilingz = ce;
        mo.z = if z == ONFLOORZ {
            fl
        } else if z == ONCEILINGZ {
            ce.wrapping_sub(info.height)
        } else {
            z
        };
        self.thinkers.push(Thinker::Mobj(id));
        id
    }

    /// Chapter 04 §3.2.
    pub fn remove_mobj(&mut self, id: MobjId) {
        let m = self.mo(id);
        if m.removed {
            return;
        }
        if m.flags & MF_PICKUP != 0 && m.flags & MF_DROPPED == 0 && m.ty != 56 && m.ty != 58 && m.ty != MT_MISC71_BACKPACK {
            // packs never join the list (variant §6.1); other pickups don't exist in this game
            let sp = m.spawnpoint;
            if self.itemrespawnque.len() >= 127 {
                self.itemrespawnque.pop_front();
            }
            self.itemrespawnque.push_back((sp, self.leveltime));
        }
        self.unset_thing_position(id);
        self.sound_stop_source(sound::Source::Mobj(id));
        let m = self.mo_mut(id);
        m.removed = true;
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[nodenum];
            let side = map::point_on_side_node(x, y, node);
            let child = node.children[side];
            if child & 0x8000 != 0 {
                return (child & 0x7fff) as usize;
            }
            nodenum = child as usize;
        }
    }

    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.subsectors[self.point_in_subsector(x, y)].sector
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = self.mo(id);
            (m.x, m.y, m.flags)
        };
        let ss = self.point_in_subsector(x, y);
        let sec = self.subsectors[ss].sector;
        self.mo_mut(id).subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let head = self.sectors[sec].thinglist;
            {
                let m = self.mo_mut(id);
                m.sprev = NONE;
                m.snext = head;
                m.linked_sector = sec;
            }
            if head != NONE {
                self.mo_mut(head).sprev = id;
            }
            self.sectors[sec].thinglist = id;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
                let idx = (by * self.bmapwidth + bx) as usize;
                let head = self.blocklinks[idx];
                {
                    let m = self.mo_mut(id);
                    m.bprev = NONE;
                    m.bnext = head;
                    m.in_blockmap_cell = idx as i32;
                }
                if head != NONE {
                    self.mo_mut(head).bprev = id;
                }
                self.blocklinks[idx] = id;
            } else {
                let m = self.mo_mut(id);
                m.bnext = NONE;
                m.bprev = NONE;
                m.in_blockmap_cell = -1;
            }
        }
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mo(id).clone();
        if m.flags & MF_NOSECTOR == 0 {
            if m.snext != NONE {
                self.mo_mut(m.snext).sprev = m.sprev;
            }
            if m.sprev != NONE {
                self.mo_mut(m.sprev).snext = m.snext;
            } else {
                self.sectors[m.linked_sector].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if m.bnext != NONE {
                self.mo_mut(m.bnext).bprev = m.bprev;
            }
            if m.bprev != NONE {
                self.mo_mut(m.bprev).bnext = m.bnext;
            } else {
                let bx = m.x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
                let by = m.y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
                    self.blocklinks[(by * self.bmapwidth + bx) as usize] = m.bnext;
                }
            }
        }
    }

    /// Chapter 04 §2. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, state: usize) -> bool {
        let mut st = state;
        let mut guard = 0;
        loop {
            if st == 0 {
                self.mo_mut(id).state = 0;
                self.remove_mobj(id);
                return false;
            }
            let s = self.info.states[st];
            {
                let m = self.mo_mut(id);
                m.state = st;
                m.tics = s.tics;
                m.sprite = s.sprite;
                m.frame = s.frame;
            }
            if s.action != Action::None {
                self.mobj_action(id, s.action);
            }
            st = s.next as usize;
            if self.mo(id).tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("P_SetMobjState: endless chain of states");
            }
        }
        true
    }

    fn mobj_action(&mut self, id: MobjId, a: Action) {
        match a {
            Action::Explode => self.a_explode(id),
            Action::PainSound => {
                let s = self.info.mobjinfo[self.mo(id).ty].painsound;
                if s != 0 {
                    self.start_sound_mobj(id, s as usize);
                }
            }
            Action::BecomePassable => self.mo_mut(id).flags &= !MF_SOLID,
            Action::DeathCry => self.a_scream(id),
            Action::GibSound => self.start_sound_mobj(id, sound::sfx("slop")),
            Action::PlayerDeathCry => {
                let s = if self.doom2 && self.mo(id).health < -50 { sound::sfx("pdiehi") } else { sound::sfx("pldeth") };
                self.start_sound_mobj(id, s);
            }
            // Monster behavior (chapter 06) never runs in this variant: no monster is ever placed.
            _ => {}
        }
    }

    fn a_scream(&mut self, id: MobjId) {
        let ds = self.info.mobjinfo[self.mo(id).ty].deathsound as usize;
        if ds == 0 {
            return;
        }
        let p1 = sound::sfx("podth1");
        let b1 = sound::sfx("bgdth1");
        let s = if ds >= p1 && ds <= p1 + 2 {
            p1 + (self.p_random() % 3) as usize
        } else if ds >= b1 && ds <= b1 + 1 {
            b1 + (self.p_random() % 2) as usize
        } else {
            ds
        };
        let ty = self.mo(id).ty;
        if ty == MT_SPIDER || ty == MT_CYBORG {
            self.start_sound(sound::Source::Nowhere, s);
        } else {
            self.start_sound_mobj(id, s);
        }
    }

    pub fn a_explode(&mut self, id: MobjId) {
        let t = self.mo(id).target;
        self.radius_attack(id, t, 128);
    }

    /// Chapter 04 §6.1.
    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = self.mo_mut(id);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.info.mobjinfo[self.mo(id).ty].deathstate as usize;
        if !self.set_mobj_state(id, ds) {
            // removed; the rest still applies to its values
        }
        let r = self.p_random() & 3;
        let m = self.mo_mut(id);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.info.mobjinfo[self.mo(id).ty].deathsound;
        if snd != 0 {
            self.start_sound_mobj(id, snd as usize);
        }
    }

    /// Launch check, chapter 04 §6.2.
    pub fn check_missile_spawn(&mut self, id: MobjId) {
        let r = self.p_random() & 3;
        let m = self.mo_mut(id);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.try_move(id, x, y) {
            self.explode_missile(id);
        }
    }

    /// Run all objects and movers (chapter 04 §1.1 step 2).
    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match &self.thinkers[i] {
                Thinker::Mobj(id) => {
                    let id = *id;
                    if !self.mo(id).removed {
                        self.mobj_thinker(id);
                    }
                }
                Thinker::Removed => {}
                _ => self.run_mover(i),
            }
            i += 1;
        }
    }

    /// Chapter 04 §4 with the variant's changes.
    pub fn mobj_thinker(&mut self, id: MobjId) {
        let racer = self.mo(id).racer;
        if self.mo(id).seeker && self.mo(id).flags & MF_MISSILE != 0 {
            self.seeker_turn(id);
            if self.mo(id).removed {
                return;
            }
        }
        let was_on_ground = { let m = self.mo(id); m.z <= m.floorz };
        let f_start = if racer.is_some() { self.racer_f(id) } else { 0 };
        let _ = f_start;
        if self.mo(id).momx != 0 || self.mo(id).momy != 0 || self.mo(id).flags & MF_SKULLFLY != 0 {
            self.xy_movement(id);
            if self.mo(id).removed {
                return;
            }
        }
        if racer.is_some() {
            // variant §3.3 "a jump"
            let f = self.racer_f(id);
            let m = self.mo(id);
            if was_on_ground && f >= 10 * FRACUNIT && m.z - m.floorz > 24 * FRACUNIT {
                self.tr(format_args!("jump mobj {}", id));
                self.mo_mut(id).momz = 4 * FRACUNIT;
            }
        }
        {
            let m = self.mo(id);
            if m.z != m.floorz || m.momz != 0 {
                self.z_movement(id);
                if self.mo(id).removed {
                    return;
                }
            }
        }
        if racer.is_some() {
            return; // racer bodies never animate
        }
        if self.mo(id).tics != -1 {
            self.mo_mut(id).tics -= 1;
            if self.mo(id).tics == 0 {
                let next = self.info.states[self.mo(id).state].next as usize;
                if !self.set_mobj_state(id, next) {
                    return;
                }
            }
        }
        // variant: resting packs and slicks count down after step 3
        if self.mo(id).resting {
            self.mo_mut(id).reactiontime -= 1;
            if self.mo(id).reactiontime <= 0 {
                let m = self.mo_mut(id);
                m.resting = false;
                m.flags |= MF_PICKUP;
                let (x, y) = (m.x, m.y);
                let sec = self.sector_at(x, y);
                let fz = self.sectors[sec].floorheight;
                let fog = self.spawn_mobj(x, y, fz, MT_IFOG);
                self.tr(format_args!("packback {}", id));
                self.start_sound_mobj(fog, sound::sfx("itmbk"));
            }
        } else if self.mo(id).slick {
            self.mo_mut(id).reactiontime -= 1;
            if self.mo(id).reactiontime <= 0 {
                self.remove_mobj(id);
            }
        }
    }

    /// Chapter 04 §4.1 with the variant's changes for racers.
    pub fn xy_movement(&mut self, id: MobjId) {
        if self.mo(id).momx == 0 && self.mo(id).momy == 0 {
            if self.mo(id).flags & MF_SKULLFLY != 0 {
                let m = self.mo_mut(id);
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let st = self.info.mobjinfo[self.mo(id).ty].spawnstate as usize;
                self.set_mobj_state(id, st);
            }
            return;
        }
        let player = self.mo(id).player;
        let racer = self.mo(id).racer;
        {
            let m = self.mo_mut(id);
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mo(id).momx;
        let mut ymove = self.mo(id).momy;
        loop {
            let (ptryx, ptryy);
            {
                let m = self.mo(id);
                if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                    ptryx = m.x.wrapping_add(xmove / 2);
                    ptryy = m.y.wrapping_add(ymove / 2);
                    xmove >>= 1;
                    ymove >>= 1;
                } else {
                    ptryx = m.x.wrapping_add(xmove);
                    ptryy = m.y.wrapping_add(ymove);
                    xmove = 0;
                    ymove = 0;
                }
            }
            self.blocking_mobj = None;
            if !self.try_move(id, ptryx, ptryy) {
                let blocker = self.blocking_mobj;
                if racer.is_some() && blocker.map(|b| self.mo(b).racer.is_some()).unwrap_or(false) {
                    self.racer_bump(id, blocker.unwrap());
                } else if player.is_some() || racer.is_some() {
                    self.slide_move(id);
                } else if self.mo(id).flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.lines[cl].backsector {
                            if self.sectors[bs].ceilingpic == self.skyflatnum() {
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
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slowing down
        let m = self.mo(id);
        if let Some(r) = racer {
            let fwd = self.race.racers[r].cmd.forwardmove;
            let m = self.mo_mut(id);
            if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && fwd == 0 {
                m.momx = 0;
                m.momy = 0;
            }
            return;
        }
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if (m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4)
                && m.floorz != self.sectors[self.subsectors[m.subsector].sector].floorheight
            {
                return;
            }
        }
        let cmd_zero = match player {
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
            None => true,
        };
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && cmd_zero {
            if let Some(p) = player {
                let pmo = self.players[p].mo;
                if pmo != NONE {
                    let s = self.mo(pmo).state;
                    if (150..=153).contains(&s) {
                        self.set_mobj_state(pmo, S_PLAY);
                    }
                }
            }
            let m = self.mo_mut(id);
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = self.mo_mut(id);
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    /// Chapter 04 §4.2.
    pub fn z_movement(&mut self, id: MobjId) {
        let player = self.mo(id).player;
        {
            let m = self.mo(id);
            if let Some(p) = player {
                if m.z < m.floorz {
                    let d = m.floorz - m.z;
                    let pl = &mut self.players[p];
                    pl.viewheight -= d;
                    pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
                }
            }
        }
        {
            let m = self.mo_mut(id);
            m.z = m.z.wrapping_add(m.momz);
        }
        // floating toward target
        {
            let m = self.mo(id).clone();
            if m.flags & MF_FLOAT != 0 && m.target.is_some() && m.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
                let t = self.mo(m.target.unwrap()).clone();
                let dist = approx_distance(m.x - t.x, m.y - t.y);
                let delta = t.z + (m.height >> 1) - m.z;
                if delta < 0 && dist < -(delta * 3) {
                    self.mo_mut(id).z -= 4 * FRACUNIT;
                } else if delta > 0 && dist < delta * 3 {
                    self.mo_mut(id).z += 4 * FRACUNIT;
                }
            }
        }
        let ultimate = self.version >= GameVersion::Ultimate;
        let m = self.mo(id).clone();
        if m.z <= m.floorz {
            if ultimate && m.flags & MF_SKULLFLY != 0 {
                self.mo_mut(id).momz = -self.mo(id).momz;
            }
            if self.mo(id).momz < 0 {
                if let Some(p) = player {
                    if self.mo(id).momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mo(id).momz >> 3;
                        self.start_sound_mobj(id, sound::sfx("oof"));
                    }
                }
                self.mo_mut(id).momz = 0;
            }
            let fz = self.mo(id).floorz;
            self.mo_mut(id).z = fz;
            if !ultimate && self.mo(id).flags & MF_SKULLFLY != 0 {
                self.mo_mut(id).momz = -self.mo(id).momz;
            }
            if self.mo(id).flags & MF_MISSILE != 0 && self.mo(id).flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            let mm = self.mo_mut(id);
            if mm.momz == 0 {
                mm.momz = -GRAVITY * 2;
            } else {
                mm.momz -= GRAVITY;
            }
        }
        let m = self.mo(id).clone();
        if m.z.wrapping_add(m.height) > m.ceilingz {
            if m.momz > 0 {
                self.mo_mut(id).momz = 0;
            }
            {
                let mm = self.mo_mut(id);
                mm.z = mm.ceilingz.wrapping_sub(mm.height);
            }
            if m.flags & MF_SKULLFLY != 0 {
                self.mo_mut(id).momz = -self.mo(id).momz;
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
            }
        }
    }

    pub fn skyflatnum(&self) -> i32 {
        self.flow.skyflatnum
    }
}
