//! Chapter 04: objects, states, movement.
use super::level::*;
use super::*;

pub const S_GIBS: usize = 895;
pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;

impl Game {
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.mobjinfo[type_];
        let mut m = Mobj::default();
        m.type_ = type_;
        m.x = x;
        m.y = y;
        m.radius = info.radius;
        m.height = info.height;
        m.flags = info.flags;
        m.health = info.spawnhealth;
        if self.gameskill != 4 {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.rng.p_random() % 4;
        let st = self.states[info.spawnstate];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite as usize;
        m.frame = st.frame as u32;
        let id = self.mobjs.len() as MobjId;
        self.mobjs.push(m);
        self.set_thing_position(id);
        let ss = self.mobjs[id as usize].subsector;
        let sec = &self.level.sectors[self.level.subsectors[ss].sector];
        let (fh, ch) = (sec.floorheight, sec.ceilingheight);
        let m = &mut self.mobjs[id as usize];
        m.floorz = fh;
        m.ceilingz = ch;
        m.z = if z == ONFLOORZ {
            fh
        } else if z == ONCEILINGZ {
            ch.wrapping_sub(info.height)
        } else {
            z
        };
        self.thinkers.push(Thinker { kind: ThinkerKind::Mobj(id), removed: false });
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        if self.mobjs[id as usize].removed {
            return;
        }
        let (flags, type_, sp) = {
            let m = &self.mobjs[id as usize];
            (m.flags, m.type_, m.spawnpoint)
        };
        if flags & mf::PICKUP != 0 && flags & mf::DROPPED == 0 && type_ != mt::INVULNERABILITY && type_ != mt::PARTIAL_INVISIBILITY && !self.mobjs[id as usize].pack {
            if self.itemrespawnque.len() >= 127 {
                self.itemrespawnque.pop_front();
            }
            self.itemrespawnque.push_back((sp, self.leveltime));
        }
        self.unset_thing_position(id);
        self.sounds.push(SoundEvent::StopOrigin(SoundOrigin::Mobj(id)));
        self.mobjs[id as usize].removed = true;
    }

    /// Chapter 04 §2. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, state: usize) -> bool {
        let mut state = state;
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[id as usize].state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.states[state];
            {
                let m = &mut self.mobjs[id as usize];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite as usize;
                m.frame = st.frame as u32;
            }
            self.mobj_action(id, st.action);
            state = st.next as usize;
            if self.mobjs[id as usize].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 10000 {
                crate::fatal("P_SetMobjState: endless chain of states");
            }
        }
        true
    }

    fn mobj_action(&mut self, id: MobjId, action: Action) {
        match action {
            Action::None => {}
            Action::Explode => {
                let target = self.mobjs[id as usize].target;
                self.radius_attack(id, target, 128);
            }
            Action::DeathCry => {
                let t = self.mobjs[id as usize].type_;
                let ds = self.mobjinfo[t].deathsound;
                if ds == 0 {
                    return;
                }
                let sound = match ds {
                    x if x == sfx::PODTH1 || x == sfx::PODTH2 || x == sfx::PODTH3 => sfx::PODTH1 + (self.rng.p_random() % 3) as usize,
                    x if x == sfx::BGDTH1 || x == sfx::BGDTH2 => sfx::BGDTH1 + (self.rng.p_random() % 2) as usize,
                    x => x,
                };
                if t == mt::SPIDER_MASTERMIND || t == mt::CYBERDEMON {
                    self.start_sound(None, sound);
                } else {
                    self.start_sound(Some(id), sound);
                }
            }
            Action::BecomePassable => {
                self.mobjs[id as usize].flags &= !mf::SOLID;
            }
            Action::PainSound => {
                let ps = self.mobjinfo[self.mobjs[id as usize].type_].painsound;
                if ps != 0 {
                    self.start_sound(Some(id), ps);
                }
            }
            Action::GibSound => self.start_sound(Some(id), sfx::SLOP),
            Action::PlayerDeathCry => {
                let s = if self.is_commercial() && self.mobjs[id as usize].health < -50 { sfx::PDIEHI } else { sfx::PLDETH };
                self.start_sound(Some(id), s);
            }
            // Everything else belongs to monsters and weapons, which don't exist in a race.
            _ => {}
        }
    }

    /// Chapter 04 §6.1
    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[id as usize].type_].deathstate;
        self.set_mobj_state(id, ds);
        let r = self.rng.p_random() & 3;
        {
            let m = &mut self.mobjs[id as usize];
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
            m.flags &= !mf::MISSILE;
        }
        let ds = self.mobjinfo[self.mobjs[id as usize].type_].deathsound;
        if ds != 0 {
            self.start_sound(Some(id), ds);
        }
    }

    /// Chapter 04 §6.2 launch check
    pub fn check_missile_spawn(&mut self, id: MobjId) {
        let r = self.rng.p_random() & 3;
        let (x, y) = {
            let m = &mut self.mobjs[id as usize];
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
            (m.x, m.y)
        };
        if !self.try_move(id, x, y) {
            self.explode_missile(id);
        }
    }

    /// Chapter 04 §4 one object's turn
    pub fn mobj_thinker(&mut self, id: MobjId) {
        // a seeker in flight (kart §6.3)
        if self.mobjs[id as usize].seeker && self.mobjs[id as usize].flags & mf::MISSILE != 0 {
            self.seeker_turn(id);
            if self.mobjs[id as usize].removed {
                return;
            }
        }
        let racer = self.mobjs[id as usize].racer;
        let on_ground_at_start = {
            let m = &self.mobjs[id as usize];
            m.z <= m.floorz
        };
        {
            let m = &self.mobjs[id as usize];
            if m.momx != 0 || m.momy != 0 || m.flags & mf::CHARGING != 0 {
                self.xy_movement(id, on_ground_at_start);
                if self.mobjs[id as usize].removed {
                    return;
                }
            }
        }
        {
            let m = &self.mobjs[id as usize];
            if m.z != m.floorz || m.momz != 0 {
                self.z_movement(id);
                if self.mobjs[id as usize].removed {
                    return;
                }
            }
        }
        if racer.is_some() {
            return; // racer bodies never animate
        }
        let tics = self.mobjs[id as usize].tics;
        if tics != -1 {
            self.mobjs[id as usize].tics -= 1;
            if self.mobjs[id as usize].tics == 0 {
                let next = self.states[self.mobjs[id as usize].state].next as usize;
                if !self.set_mobj_state(id, next) {
                    return;
                }
            }
        }
        // power packs resting, slicks drying up (kart §6.1, §6.3)
        self.kart_after_animation(id);
    }

    fn xy_movement(&mut self, id: MobjId, on_ground_at_start: bool) {
        let (momx, momy, flags) = {
            let m = &self.mobjs[id as usize];
            (m.momx, m.momy, m.flags)
        };
        if momx == 0 && momy == 0 {
            if flags & mf::CHARGING != 0 {
                let m = &mut self.mobjs[id as usize];
                m.flags &= !mf::CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let s = self.mobjinfo[m.type_].spawnstate;
                self.set_mobj_state(id, s);
            }
            return;
        }
        let player = self.mobjs[id as usize].player;
        let racer = self.mobjs[id as usize].racer;
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mobjs[id as usize].momx;
        let mut ymove = self.mobjs[id as usize].momy;
        loop {
            let (ptryx, ptryy);
            {
                let m = &self.mobjs[id as usize];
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
            if !self.try_move(id, ptryx, ptryy) {
                if racer.is_some() {
                    if let Some(other) = self.g.blocking_racer {
                        self.bump(id, other);
                    } else {
                        self.slide_move(id);
                    }
                } else if player.is_some() {
                    self.slide_move(id);
                } else if self.mobjs[id as usize].flags & mf::MISSILE != 0 {
                    if let Some(cl) = self.g.ceilingline {
                        if let Some(bs) = self.level.lines[cl].backsector {
                            if self.level.sectors[bs].ceilingpic == self.assets.skyflatnum {
                                self.remove_mobj(id);
                                return;
                            }
                        }
                    }
                    self.explode_missile(id);
                } else {
                    let m = &mut self.mobjs[id as usize];
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        if self.mobjs[id as usize].removed {
            return;
        }
        if let Some(r) = racer {
            self.racer_jump(id, r, on_ground_at_start);
            // slowing down: only the smallest row
            let m = &self.mobjs[id as usize];
            if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED {
                let fwd = self.racer_cmd(r).forwardmove;
                if fwd == 0 {
                    let m = &mut self.mobjs[id as usize];
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            return;
        }
        let m = &self.mobjs[id as usize];
        if player.is_some() && false {
            // "no momentum" mark exists only in saved games
        }
        if m.flags & (mf::MISSILE | mf::CHARGING) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & mf::CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.level.subsectors[m.subsector].sector;
                if m.floorz != self.level.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let small = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let cmd_zero = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if small && cmd_zero {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let st = self.mobjs[pmo as usize].state;
                    if (150..=153).contains(&st) {
                        self.set_mobj_state(pmo, 149);
                    }
                }
            }
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = &mut self.mobjs[id as usize];
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, id: MobjId) {
        let player = self.mobjs[id as usize].player;
        {
            let m = &self.mobjs[id as usize];
            if let Some(p) = player {
                if m.z < m.floorz {
                    let d = m.floorz.wrapping_sub(m.z);
                    let pl = &mut self.players[p];
                    pl.viewheight = pl.viewheight.wrapping_sub(d);
                    pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
                }
            }
        }
        {
            let m = &mut self.mobjs[id as usize];
            m.z = m.z.wrapping_add(m.momz);
        }
        // floating toward the target (no floaters in a race, kept for completeness)
        {
            let m = self.mobjs[id as usize].clone();
            if m.flags & mf::FLOATS != 0 && m.target.is_some() && m.flags & (mf::CHARGING | mf::ADJUSTING_HEIGHT) == 0 {
                let t = &self.mobjs[m.target.unwrap() as usize];
                let dist = approx_distance(m.x.wrapping_sub(t.x), m.y.wrapping_sub(t.y));
                let delta = t.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                if delta < 0 && dist < -(delta.wrapping_mul(3)) {
                    self.mobjs[id as usize].z -= 4 * FRACUNIT;
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    self.mobjs[id as usize].z += 4 * FRACUNIT;
                }
            }
        }
        let ultimate = self.gameversion >= GameVersion::Ultimate;
        let m = self.mobjs[id as usize].clone();
        if m.z <= m.floorz {
            if ultimate && m.flags & mf::CHARGING != 0 {
                self.mobjs[id as usize].momz = -m.momz;
            }
            let momz = self.mobjs[id as usize].momz;
            if momz < 0 {
                if let Some(p) = player {
                    if momz < -8 * FRACUNIT {
                        self.players[p].deltaviewheight = momz >> 3;
                        self.start_sound(Some(id), sfx::OOF);
                    }
                }
                self.mobjs[id as usize].momz = 0;
            }
            {
                let mm = &mut self.mobjs[id as usize];
                mm.z = mm.floorz;
            }
            if !ultimate && m.flags & mf::CHARGING != 0 {
                let mm = &mut self.mobjs[id as usize];
                mm.momz = -mm.momz;
            }
            if m.flags & mf::MISSILE != 0 && m.flags & mf::NO_CLIPPING == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & mf::NO_GRAVITY == 0 {
            let mm = &mut self.mobjs[id as usize];
            if mm.momz == 0 {
                mm.momz = -GRAVITY * 2;
            } else {
                mm.momz -= GRAVITY;
            }
        }
        let m = self.mobjs[id as usize].clone();
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let mm = &mut self.mobjs[id as usize];
            if mm.momz > 0 {
                mm.momz = 0;
            }
            mm.z = mm.ceilingz.wrapping_sub(mm.height);
            if mm.flags & mf::CHARGING != 0 {
                mm.momz = -mm.momz;
            }
            if mm.flags & mf::MISSILE != 0 && mm.flags & mf::NO_CLIPPING == 0 {
                self.explode_missile(id);
            }
        }
    }

    /// Chapter 04 §5.2 angle rule
    pub fn mapthing_angle(a: i16) -> Angle {
        ((a as i32 / 45) as u32).wrapping_mul(ANG45)
    }

    /// Chapter 04 §6.4 blood (kept for crushers that use their own rule; this is the shot version)
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.spread(10));
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.mobjs[th as usize].momz = FRACUNIT * 2;
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, 91);
        } else if damage < 9 {
            self.set_mobj_state(th, 92);
        }
    }
}

pub fn _unused(_l: &Level) {}
