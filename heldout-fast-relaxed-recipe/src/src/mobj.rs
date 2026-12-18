// Objects: creation, removal, states, movement (chapter 04).
use crate::defs::*;
use crate::fixed::*;
use crate::game::{Game, Version};
use crate::tables::{mf, mt, sfx};

pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;

pub const S_PLAY: usize = 149;
pub const S_PLAY_RUN1: usize = 150;
pub const S_PLAY_ATK1: usize = 154;
pub const S_PLAY_ATK2: usize = 155;
pub const S_PUFF3: usize = 95;
pub const S_BLOOD2: usize = 91;
pub const S_BLOOD3: usize = 92;
pub const S_GIBS: usize = 895;

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }

    pub fn add_thinker(&mut self, kind: ThinkerKind, idx: u32) -> u32 {
        self.thinkers.push(Thinker { kind, idx, removed: false });
        (self.thinkers.len() - 1) as u32
    }

    /// Create an object (chapter 04 §3.1).
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.mobjinfo[type_];
        let reaction = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate];
        let id = self.mobjs.len() as MobjId;
        self.mobjs.push(Mobj {
            x,
            y,
            z: 0,
            snext: NONE,
            sprev: NONE,
            angle: 0,
            sprite: st.sprite as i32,
            frame: st.frame as i32,
            bnext: NONE,
            bprev: NONE,
            subsector: 0,
            floorz: 0,
            ceilingz: 0,
            radius: info.radius,
            height: info.height,
            momx: 0,
            momy: 0,
            momz: 0,
            validcount: 0,
            type_,
            tics: st.tics,
            state: info.spawnstate,
            flags: info.flags,
            health: info.spawnhealth,
            movedir: 0,
            movecount: 0,
            target: NONE,
            reactiontime: reaction,
            threshold: 0,
            player: -1,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: NONE,
            removed: false,
            blockcell: -1,
            insector: usize::MAX,
        });
        self.set_thing_position(id);
        let sec = self.subsectors[self.mobjs[id as usize].subsector].sector;
        let fz = self.sectors[sec].floorheight;
        let cz = self.sectors[sec].ceilingheight;
        let m = &mut self.mobjs[id as usize];
        m.floorz = fz;
        m.ceilingz = cz;
        m.z = if z == ONFLOORZ {
            fz
        } else if z == ONCEILINGZ {
            cz.wrapping_sub(info.height)
        } else {
            z
        };
        self.add_thinker(ThinkerKind::Mobj, id);
        id
    }

    /// Remove an object (chapter 04 §3.2).
    pub fn remove_mobj(&mut self, id: MobjId) {
        let m = &self.mobjs[id as usize];
        if m.flags & mf::PICKUP != 0
            && m.flags & mf::DROPPED == 0
            && m.type_ != mt::INVULNERABILITY
            && m.type_ != mt::PARTIAL_INVISIBILITY
        {
            self.itemrespawnque[self.iquehead] = m.spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.unset_thing_position(id);
        self.stop_sound_origin(id);
        self.mobjs[id as usize].removed = true;
        self.thinkers_dirty = true;
    }

    /// Enter a state (chapter 04 §2). Returns false if the object was removed by state 0.
    pub fn set_mobj_state(&mut self, id: MobjId, state: usize) -> bool {
        let _prof = crate::prof::Scope::new(13);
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
                m.sprite = st.sprite as i32;
                m.frame = st.frame as i32;
            }
            if st.action != crate::tables::Action::None {
                self.mobj_action(id, st.action);
            }
            state = st.next as usize;
            if self.mobjs[id as usize].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("endless chain of states with duration 0");
            }
        }
        true
    }

    /// Chapter 04 §6.1.
    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[id as usize].type_].deathstate;
        self.set_mobj_state(id, ds);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[id as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !mf::MISSILE;
        let snd = self.mobjinfo[m.type_].deathsound;
        if snd != 0 {
            self.start_sound(SoundOrigin::Mobj(id), snd);
        }
    }

    /// Sideways movement (chapter 04 §4.1).
    pub fn xy_movement(&mut self, id: MobjId) {
        let _prof = crate::prof::Scope::new(2);
        {
            let m = &mut self.mobjs[id as usize];
            if m.momx == 0 && m.momy == 0 {
                if m.flags & mf::CHARGING != 0 {
                    m.flags &= !mf::CHARGING;
                    m.momx = 0;
                    m.momy = 0;
                    m.momz = 0;
                    let ss = self.mobjinfo[m.type_].spawnstate;
                    self.set_mobj_state(id, ss);
                }
                return;
            }
        }
        let player = self.mobjs[id as usize].player;
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mobjs[id as usize].momx;
        let mut ymove = self.mobjs[id as usize].momy;
        loop {
            let (ptryx, ptryy);
            let (mx, my) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = mx.wrapping_add(xmove / 2);
                ptryy = my.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = mx.wrapping_add(xmove);
                ptryy = my.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(id, ptryx, ptryy) {
                if self.mobjs[id as usize].player >= 0 {
                    self.slide_move(id);
                } else if self.mobjs[id as usize].flags & mf::MISSILE != 0 {
                    if self.ceilingline >= 0 {
                        if let Some(bs) = self.lines[self.ceilingline as usize].backsector {
                            if self.sectors[bs].ceilingpic == self.skyflatnum {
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
        // slowing down
        if player >= 0 && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
            return;
        }
        let m = &self.mobjs[id as usize];
        if m.flags & (mf::MISSILE | mf::CHARGING) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & mf::CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.subsectors[m.subsector].sector;
                if m.floorz != self.sectors[sec].floorheight {
                    return;
                }
            }
        }
        if m.momx > -STOPSPEED
            && m.momx < STOPSPEED
            && m.momy > -STOPSPEED
            && m.momy < STOPSPEED
            && (player < 0
                || (self.players[player as usize].cmd.forwardmove == 0 && self.players[player as usize].cmd.sidemove == 0))
        {
            if player >= 0 {
                let pmo = self.players[player as usize].mo;
                if pmo != NONE {
                    let s = self.mobjs[pmo as usize].state;
                    if s >= S_PLAY_RUN1 && s < S_PLAY_RUN1 + 4 {
                        self.set_mobj_state(pmo, S_PLAY);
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

    /// Vertical movement (chapter 04 §4.2).
    pub fn z_movement(&mut self, id: MobjId) {
        let _prof = crate::prof::Scope::new(3);
        let ultimate = self.version >= Version::Ultimate;
        let player = self.mobjs[id as usize].player;
        {
            let m = &self.mobjs[id as usize];
            if player >= 0 && m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let p = &mut self.players[player as usize];
                p.viewheight = p.viewheight.wrapping_sub(d);
                p.deltaviewheight = (VIEWHEIGHT.wrapping_sub(p.viewheight)) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[id as usize];
            m.z = m.z.wrapping_add(m.momz);
        }
        let m = &self.mobjs[id as usize];
        if m.flags & mf::FLOATS != 0 && m.target != NONE {
            if m.flags & (mf::CHARGING | mf::ADJUSTING_HEIGHT) == 0 {
                let t = &self.mobjs[m.target as usize];
                let dist = approx_distance(m.x.wrapping_sub(t.x), m.y.wrapping_sub(t.y));
                let delta = t.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                let m = &mut self.mobjs[id as usize];
                if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                }
            }
        }
        let m = &self.mobjs[id as usize];
        if m.z <= m.floorz {
            if ultimate && m.flags & mf::CHARGING != 0 {
                let m = &mut self.mobjs[id as usize];
                m.momz = m.momz.wrapping_neg();
            }
            let m = &self.mobjs[id as usize];
            if m.momz < 0 {
                if player >= 0 && m.momz < -GRAVITY * 8 {
                    let mz = m.momz;
                    self.players[player as usize].deltaviewheight = mz >> 3;
                    self.start_sound(SoundOrigin::Mobj(id), sfx::OOF);
                }
                self.mobjs[id as usize].momz = 0;
            }
            let m = &mut self.mobjs[id as usize];
            m.z = m.floorz;
            if !ultimate && m.flags & mf::CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & mf::MISSILE != 0 && m.flags & mf::NO_CLIPPING == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & mf::NO_GRAVITY == 0 {
            let m = &mut self.mobjs[id as usize];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &mut self.mobjs[id as usize];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & mf::CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & mf::MISSILE != 0 && m.flags & mf::NO_CLIPPING == 0 {
                self.explode_missile(id);
            }
        }
    }

    /// An object's turn (chapter 04 §4).
    pub fn mobj_thinker(&mut self, id: MobjId) {
        let _prof = crate::prof::Scope::new(1);
        {
            let m = &self.mobjs[id as usize];
            if m.momx != 0 || m.momy != 0 || m.flags & mf::CHARGING != 0 {
                self.xy_movement(id);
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
        let m = &mut self.mobjs[id as usize];
        if m.tics != -1 {
            m.tics -= 1;
            if m.tics == 0 {
                let next = self.states[m.state].next as usize;
                self.set_mobj_state(id, next);
            }
        } else {
            if m.flags & mf::COUNTS_AS_KILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            m.movecount += 1;
            if m.movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(id);
        }
    }

    /// Chapter 04 §8.1.
    fn nightmare_respawn(&mut self, id: MobjId) {
        let sp = self.mobjs[id as usize].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(id, x, y) {
            return;
        }
        let (ox, oy, oss) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.subsector)
        };
        let fz = self.sectors[self.subsectors[oss].sector].floorheight;
        let mo = self.spawn_mobj(ox, oy, fz, mt::TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), sfx::TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fz, mt::TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), sfx::TELEPT);
        let t = self.mobjs[id as usize].type_;
        let z = if self.mobjinfo[t].flags & mf::HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, t);
        let m = &mut self.mobjs[mo as usize];
        m.spawnpoint = sp;
        m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            m.flags |= mf::AMBUSH;
        }
        m.reactiontime = 18;
        self.remove_mobj(id);
    }

    /// Chapter 04 §8.2.
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 {
            return;
        }
        let mthing = self.itemrespawnque[self.iquetail];
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fz, mt::ITEM_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), sfx::ITMBK);
        let i = match self.mobjinfo.iter().position(|mi| mi.doomednum == mthing.type_ as i32) {
            Some(i) => i,
            None => crate::fatal(&format!("P_RespawnSpecials: no type for thing number {}", mthing.type_)),
        };
        let z = if self.mobjinfo[i].flags & mf::HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        let m = &mut self.mobjs[mo as usize];
        m.spawnpoint = mthing;
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & 127;
    }

    /// Creating a player's body at a start (chapter 04 §7.1).
    pub fn spawn_player(&mut self, mthing: MapThing, _p: usize) {
        let pn = mthing.type_ as i32 - 1;
        if !(0..4).contains(&pn) {
            return;
        }
        let pn = pn as usize;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mo = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        let health = self.players[pn].health;
        {
            let m = &mut self.mobjs[mo as usize];
            if mthing.type_ > 1 {
                m.flags = m.flags.wrapping_add(((mthing.type_ as u32) - 1) << 26);
            }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = pn as i32;
            m.health = health;
        }
        {
            let p = &mut self.players[pn];
            p.mo = mo;
            p.playerstate = PlayerState::Live;
            p.refire = 0;
            p.message = None;
            p.damagecount = 0;
            p.bonuscount = 0;
            p.extralight = 0;
            p.fixedcolormap = 0;
            p.viewheight = VIEWHEIGHT;
        }
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.hud_player_spawned();
        }
    }

    /// Placing one thing of a map (chapter 04 §5.2).
    pub fn spawn_map_thing(&mut self, mthing: MapThing) {
        if mthing.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mthing);
            }
            return;
        }
        if mthing.type_ <= 0 {
            return;
        }
        if mthing.type_ <= 4 {
            let p = (mthing.type_ - 1) as usize;
            self.playerstarts[p] = mthing;
            self.playerstart_set[p] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mthing, p);
            }
            return;
        }
        if !self.netgame && mthing.options & 16 != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == 0 {
            1
        } else if self.gameskill == 4 {
            4
        } else if self.gameskill < 0 {
            1 << 30
        } else {
            1 << (self.gameskill - 1)
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        let i = match self.mobjinfo.iter().position(|mi| mi.doomednum == mthing.type_ as i32) {
            Some(i) => i,
            None => crate::fatal(&format!(
                "P_SpawnMapThing: Unknown type {} at ({}, {})",
                mthing.type_, mthing.x, mthing.y
            )),
        };
        if self.deathmatch != 0 && self.mobjinfo[i].flags & mf::NOT_IN_DEATHMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::LOST_SOUL || self.mobjinfo[i].flags & mf::COUNTS_AS_KILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & mf::HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo as usize].spawnpoint = mthing;
        if self.mobjs[mo as usize].tics > 0 {
            let r = self.p_random();
            let m = &mut self.mobjs[mo as usize];
            m.tics = 1 + r % m.tics;
        }
        let m = &mut self.mobjs[mo as usize];
        if m.flags & mf::COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if m.flags & mf::COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            m.flags |= mf::AMBUSH;
        }
    }

    /// Chapter 04 §6.3.
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BULLET_PUFF);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.momz = FRACUNIT;
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, S_PUFF3);
        }
    }

    /// Chapter 04 §6.4.
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.momz = FRACUNIT * 2;
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, S_BLOOD2);
        } else if damage < 9 {
            self.set_mobj_state(th, S_BLOOD3);
        }
    }

    /// The launch check (chapter 04 §6.2).
    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.p_random() & 3;
        let (x, y) = {
            let m = &mut self.mobjs[th as usize];
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
            (m.x, m.y)
        };
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// A monster's missile (chapter 04 §6.2). dest may be NONE (acts as an object at 0,0,0).
    pub fn spawn_missile(&mut self, source: MobjId, dest: MobjId, type_: usize) -> MobjId {
        let (sx, sy, sz) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), type_);
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound(SoundOrigin::Mobj(th), ss);
        }
        self.mobjs[th as usize].target = source;
        let (dx, dy, dz, dflags) = if dest != NONE {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.flags)
        } else {
            (0, 0, 0, 0)
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & mf::SHADOWED != 0 {
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let speed = self.mobjinfo[type_].speed;
        let fa = fine(an);
        let dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        let mut dist = if speed != 0 { dist / speed } else { dist };
        if dist < 1 {
            dist = 1;
        }
        {
            let m = &mut self.mobjs[th as usize];
            m.angle = an;
            m.momx = fixed_mul(speed, finecosine(fa));
            m.momy = fixed_mul(speed, finesine(fa));
            m.momz = dz.wrapping_sub(sz) / dist;
        }
        self.check_missile_spawn(th);
        th
    }

    /// A player's missile (chapter 04 §6.2).
    pub fn spawn_player_missile(&mut self, source: MobjId, type_: usize) {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NONE {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NONE {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget == NONE {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let (x, y, z) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z.wrapping_add(4 * 8 * FRACUNIT))
        };
        let th = self.spawn_mobj(x, y, z, type_);
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound(SoundOrigin::Mobj(th), ss);
        }
        let speed = self.mobjinfo[type_].speed;
        {
            let m = &mut self.mobjs[th as usize];
            m.target = source;
            m.angle = an;
            m.momx = fixed_mul(speed, finecosine(fine(an)));
            m.momy = fixed_mul(speed, finesine(fine(an)));
            m.momz = fixed_mul(speed, slope);
        }
        self.check_missile_spawn(th);
    }
}
