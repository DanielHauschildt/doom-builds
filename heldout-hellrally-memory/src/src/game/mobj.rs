//! Map objects: spawning, states, movement (chapter 04).
use super::*;

pub const FLOATSPEED: Fixed = 4 * FRACUNIT;

impl Game {
    /// P_SpawnMobj
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, typ: usize) -> usize {
        let info = self.mobjinfo[typ];
        let mut m = Mobj {
            typ,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            ..Default::default()
        };
        if self.gameskill != 4 {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.rng.p_random() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        let id = self.add_thinker(Thinker::Mobj(Box::new(m)));
        self.set_thing_position(id);
        let sec = self.sector_of(id);
        let (fh, ch) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
        let m = self.mo_mut(id);
        m.floorz = fh;
        m.ceilingz = ch;
        m.z = if z == ONFLOORZ {
            fh
        } else if z == ONCEILINGZ {
            ch - info.height
        } else {
            z
        };
        id
    }

    /// P_RemoveMobj
    pub fn remove_mobj(&mut self, id: usize) {
        if !self.mobj_alive(id) {
            return;
        }
        self.unset_thing_position(id);
        self.thinkers[id] = None;
    }

    /// P_SetMobjState. Returns false if the mobj was removed.
    pub fn set_mobj_state(&mut self, id: usize, mut state: u16) -> bool {
        loop {
            if state == S_NULL {
                self.mo_mut(id).state = S_NULL;
                self.remove_mobj(id);
                return false;
            }
            let st = self.states[state as usize];
            {
                let m = self.mo_mut(id);
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            self.call_action(id, st.action);
            if !self.mobj_alive(id) {
                return false;
            }
            state = st.next;
            if self.mo(id).tics != 0 {
                break;
            }
        }
        true
    }

    fn call_action(&mut self, id: usize, a: Action) {
        match a {
            Action::Explode => self.a_explode(id),
            Action::Scream => self.a_scream(id),
            Action::XScream => self.start_sound(Some(id), SFX_SLOP),
            Action::Pain => {
                let s = self.mobjinfo[self.mo(id).typ].painsound;
                self.start_sound(Some(id), s);
            }
            Action::Fall => self.mo_mut(id).flags &= !MF_SOLID,
            Action::PlayerScream => self.start_sound(Some(id), SFX_PLDETH),
            _ => {}
        }
    }

    fn a_scream(&mut self, id: usize) {
        let typ = self.mo(id).typ;
        let ds = self.mobjinfo[typ].deathsound;
        let sound = match ds {
            0 => return,
            x if x == SFX_PODTH1 || x == SFX_PODTH2 || x == SFX_PODTH3 => SFX_PODTH1 + (self.rng.p_random() % 3) as u16,
            x if x == SFX_BGDTH1 || x == SFX_BGDTH2 => SFX_BGDTH1 + (self.rng.p_random() % 2) as u16,
            x => x,
        };
        if typ == MT_SPIDER || typ == MT_CYBORG {
            self.start_sound(None, sound);
        } else {
            self.start_sound(Some(id), sound);
        }
    }

    fn a_explode(&mut self, id: usize) {
        let target = self.mo(id).target;
        self.radius_attack(id, target, 128);
    }

    /// P_ExplodeMissile
    pub fn explode_missile(&mut self, id: usize) {
        {
            let m = self.mo_mut(id);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.mobjinfo[self.mo(id).typ].deathstate;
        if !self.set_mobj_state(id, ds) {
            return;
        }
        let r = self.rng.p_random() & 3;
        let m = self.mo_mut(id);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let typ = m.typ;
        let ds = self.mobjinfo[typ].deathsound;
        self.start_sound(Some(id), ds);
    }

    /// P_CheckMissileSpawn
    pub fn check_missile_spawn(&mut self, id: usize) {
        let r = self.rng.p_random() & 3;
        let m = self.mo_mut(id);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.x += m.momx >> 1;
        m.y += m.momy >> 1;
        m.z += m.momz >> 1;
        let (x, y) = (m.x, m.y);
        if !self.try_move(id, x, y) {
            self.explode_missile(id);
        }
    }

    /// P_MobjThinker
    pub fn mobj_thinker(&mut self, id: usize) {
        // seeker in flight
        if self.mo(id).flags & MF_MISSILE != 0 && self.mo(id).typ == MT_ROCKET && self.mo(id).reactiontime > 0 && self.kart.is_seeker(id) {
            self.seeker_turn(id);
            if !self.mobj_alive(id) {
                return;
            }
        }
        let (momx, momy, flags) = {
            let m = self.mo(id);
            (m.momx, m.momy, m.flags)
        };
        if momx != 0 || momy != 0 || flags & MF_SKULLFLY != 0 {
            self.xy_movement(id);
            if !self.mobj_alive(id) {
                return;
            }
        }
        let m = self.mo(id);
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(id);
            if !self.mobj_alive(id) {
                return;
            }
        }
        if self.mo(id).racer.is_some() {
            return; // racer bodies never animate
        }
        if self.mo(id).tics != -1 {
            self.mo_mut(id).tics -= 1;
            if self.mo(id).tics == 0 {
                let next = self.states[self.mo(id).state as usize].next;
                if !self.set_mobj_state(id, next) {
                    return;
                }
            }
        }
        // power packs and slicks
        if self.mo(id).resting {
            self.mo_mut(id).reactiontime -= 1;
            if self.mo(id).reactiontime <= 0 {
                let m = self.mo_mut(id);
                m.resting = false;
                m.flags |= MF_SPECIAL;
                let (x, y) = (m.x, m.y);
                let fog = self.spawn_mobj(x, y, ONFLOORZ, MT_IFOG);
                self.start_sound(Some(fog), SFX_ITMBK);
            }
        } else if self.mo(id).typ == self.kart.slick_type && self.mo(id).flags & MF_DROPPED != 0 {
            self.mo_mut(id).reactiontime -= 1;
            if self.mo(id).reactiontime <= 0 {
                self.kart.slicks.retain(|s| s.0 != id);
                self.remove_mobj(id);
            }
        }
    }

    /// P_XYMovement
    pub fn xy_movement(&mut self, id: usize) {
        let racer = self.mo(id).racer;
        let was_on_ground = { let m = self.mo(id); m.z <= m.floorz };
        {
            let m = self.mo_mut(id);
            if m.momx == 0 && m.momy == 0 {
                if m.flags & MF_SKULLFLY != 0 {
                    m.flags &= !MF_SKULLFLY;
                    m.momz = 0;
                }
                return;
            }
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let player = self.mo(id).player;
        let mut xmove = self.mo(id).momx;
        let mut ymove = self.mo(id).momy;
        loop {
            let (ptryx, ptryy);
            {
                let m = self.mo(id);
                if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                    ptryx = m.x + xmove / 2;
                    ptryy = m.y + ymove / 2;
                    xmove >>= 1;
                    ymove >>= 1;
                } else {
                    ptryx = m.x + xmove;
                    ptryy = m.y + ymove;
                    xmove = 0;
                    ymove = 0;
                }
            }
            if !self.try_move(id, ptryx, ptryy) {
                if racer.is_some() && self.tm.block_thing.map(|b| self.try_mo(Some(b)).map(|o| o.racer.is_some()).unwrap_or(false)).unwrap_or(false) {
                    let other = self.tm.block_thing.unwrap();
                    self.bump(id, other);
                } else if player.is_some() || racer.is_some() {
                    self.slide_move(id);
                } else if self.mo(id).flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.tm.ceilingline {
                        if let Some(bs) = self.level.lines[cl].backsector {
                            if self.level.sectors[bs].ceilingpic == self.assets.skyflatnum {
                                self.remove_mobj(id);
                                return;
                            }
                        }
                    }
                    self.explode_missile(id);
                    return;
                } else {
                    let m = self.mo_mut(id);
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if !self.mobj_alive(id) {
                return;
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        if let Some(r) = racer {
            self.racer_after_xy(id, r, was_on_ground);
        }
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let m = self.mo_mut(id);
                m.momx = 0;
                m.momy = 0;
                return;
            }
        }
        let m = self.mo(id);
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.sector_of(id);
                if m.floorz != self.level.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let small = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        if let Some(r) = racer {
            let fwd = self.kart.racers[r].cmd.forwardmove;
            if small && fwd == 0 {
                let m = self.mo_mut(id);
                m.momx = 0;
                m.momy = 0;
            }
            return;
        }
        let stopping = small
            && match player {
                None => true,
                Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
            };
        if stopping {
            let m = self.mo_mut(id);
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = self.mo_mut(id);
            m.momx = fixed_mul(m.momx, 0xe800);
            m.momy = fixed_mul(m.momy, 0xe800);
        }
    }

    /// P_ZMovement
    pub fn z_movement(&mut self, id: usize) {
        if let Some(p) = self.mo(id).player {
            let m = self.mo(id);
            if m.z < m.floorz {
                let d = m.floorz - m.z;
                let pl = &mut self.players[p];
                pl.viewheight -= d;
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        {
            let m = self.mo_mut(id);
            m.z += m.momz;
        }
        // floating monsters
        let (flags, target) = (self.mo(id).flags, self.mo(id).target);
        if flags & MF_FLOAT != 0 {
            if let Some(tg) = self.try_mo(target).map(|t| (t.x, t.y, t.z, t.height)) {
                let m = self.mo(id);
                if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                    let dist = approx_distance(m.x - tg.0, m.y - tg.1);
                    let delta = (tg.2 + (m.height >> 1)) - m.z;
                    let m = self.mo_mut(id);
                    if delta < 0 && dist < -(delta * 3) {
                        m.z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta * 3 {
                        m.z += FLOATSPEED;
                    }
                }
            }
        }
        let m = self.mo(id);
        if m.z <= m.floorz {
            let player = m.player;
            let momz = m.momz;
            {
                let m = self.mo_mut(id);
                if m.flags & MF_SKULLFLY != 0 {
                    m.momz = -m.momz;
                }
            }
            if self.mo(id).momz < 0 {
                if let Some(p) = player {
                    if momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = momz >> 3;
                        self.start_sound(Some(id), SFX_OOF);
                    }
                }
                self.mo_mut(id).momz = 0;
            }
            let m = self.mo_mut(id);
            m.z = m.floorz;
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            let m = self.mo_mut(id);
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz -= GRAVITY;
            }
        }
        let m = self.mo(id);
        if m.z + m.height > m.ceilingz {
            let m = self.mo_mut(id);
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz - m.height;
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
            }
        }
    }

    /// P_SpawnMapThing (chapter 04 §5) with the kart rules.
    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.typ == 11 {
            self.deathmatchstarts.push(mt);
            return;
        }
        if mt.typ <= 0 {
            return;
        }
        if mt.typ <= 4 {
            self.playerstarts[(mt.typ - 1) as usize] = Some(mt);
            return;
        }
        if !self.netgame && mt.options & 16 != 0 {
            return;
        }
        let bit = match self.gameskill {
            0 => 1,
            4 => 4,
            s => 1 << (s - 1),
        };
        if mt.options & bit == 0 {
            return;
        }
        let Some(mut typ) = self.mobjinfo.iter().position(|i| i.doomednum == mt.typ as i32) else {
            eprintln!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y);
            return;
        };
        if self.deathmatch != 0 && self.mobjinfo[typ].flags & MF_NOTDMATCH != 0 {
            return;
        }
        let info = &self.mobjinfo[typ];
        if info.flags & MF_COUNTKILL != 0 || typ == MT_SKULL || typ == MT_BOSSBRAIN || typ == MT_BOSSSPIT || typ == MT_BOSSTARGET {
            return;
        }
        let pack = info.flags & MF_SPECIAL != 0;
        if pack {
            typ = self.kart.pack_type;
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if self.mobjinfo[typ].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let id = self.spawn_mobj(x, y, z, typ);
        let m = self.mo_mut(id);
        m.spawnpoint = mt;
        if m.tics > 0 {
            let r = self.rng.p_random();
            let m = self.mo_mut(id);
            m.tics = 1 + (r % m.tics);
        }
        let m = self.mo_mut(id);
        if m.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        let m = self.mo_mut(id);
        if m.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        let m = self.mo_mut(id);
        m.angle = ANG45.wrapping_mul((mt.angle / 45) as u32);
        if mt.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
        if pack {
            self.kart.packs.push(id);
        }
    }

    /// G_PlayerReborn: the starting values.
    pub fn player_reborn(&mut self, p: usize) {
        let frags = self.players[p].frags;
        let killcount = self.players[p].killcount;
        let itemcount = self.players[p].itemcount;
        let secretcount = self.players[p].secretcount;
        self.players[p] = Player { frags, killcount, itemcount, secretcount, health: 100, playerstate: PlayerState::Live, usedown: true, attackdown: true, ..Default::default() };
    }

    /// P_SpawnPlayer at a given place and angle (chapter 04 §7.1).
    pub fn spawn_player(&mut self, p: usize, x: Fixed, y: Fixed, angle: Angle) -> usize {
        if self.players[p].playerstate == PlayerState::Reborn {
            self.player_reborn(p);
        }
        let id = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        let health = self.players[p].health;
        let m = self.mo_mut(id);
        if p > 0 {
            m.flags |= (p as u32) << MF_TRANSSHIFT;
        }
        m.angle = angle;
        m.player = Some(p);
        m.health = health;
        let pl = &mut self.players[p];
        pl.mo = Some(id);
        pl.playerstate = PlayerState::Live;
        pl.message = None;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.viewheight = VIEWHEIGHT;
        if self.deathmatch != 0 {
            pl.cards = [true; 6];
        }
        id
    }
}
