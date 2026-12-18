//! Objects: states, creation, removal, movement (chapter 04).
use super::fixed::*;
use super::info::*;
use super::level::*;
use super::sound::Origin;
use super::*;

pub const ONFLOORZ: Fixed = MININT;
pub const ONCEILINGZ: Fixed = MAXINT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MF_SURRENDERED: u32 = 0x1000_0000;

impl Game {
    /// Enter a state (chapter 04 §2). Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, mut state: usize) -> bool {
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
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(id, st.action);
            }
            state = st.next as usize;
            if self.mobjs[id as usize].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal("P_SetMobjState: endless chain of states");
            }
        }
        true
    }

    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, ty: usize) -> MobjId {
        let info = self.mobjinfo[ty];
        let id = self.mobjs.len() as MobjId;
        self.serial_counter = self.serial_counter.wrapping_add(1);
        let mut m = Mobj {
            ty,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            serial: self.serial_counter,
            ..Default::default()
        };
        if self.gameskill != 4 {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.p_random() % 4;
        let st = self.states[info.spawnstate];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite as usize;
        m.frame = st.frame;
        self.mobjs.push(m);
        self.set_thing_position(id);
        let ss = self.mobjs[id as usize].subsector;
        let sec = self.level.subsectors[ss].sector;
        let (fh, ch) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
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
        self.thinkers.push(Thinker::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        if self.mobjs[id as usize].removed {
            return;
        }
        let m = &self.mobjs[id as usize];
        if m.flags & mf::PICKUP != 0 && m.flags & mf::DROPPED == 0 && m.ty != mt::INVULNERABILITY && m.ty != mt::PARTIAL_INVISIBILITY {
            let sp = m.spawnpoint;
            if self.itemrespawnque.len() >= 127 {
                self.itemrespawnque.pop_front();
            }
            self.itemrespawnque.push_back((sp, self.leveltime));
        }
        self.unset_thing_position(id);
        self.stop_sound(Origin::Mobj(id));
        self.mobjs[id as usize].removed = true;
    }

    /// One object's turn (chapter 04 §4).
    pub fn mobj_thinker(&mut self, id: MobjId) {
        let (momx, momy, flags) = {
            let m = &self.mobjs[id as usize];
            (m.momx, m.momy, m.flags)
        };
        if momx != 0 || momy != 0 || flags & mf::CHARGING != 0 {
            self.xy_movement(id);
            if self.mobjs[id as usize].removed {
                return;
            }
        }
        if self.variant_on {
            self.paint_missile_trail(id);
        }
        let (z, floorz, momz) = {
            let m = &self.mobjs[id as usize];
            (m.z, m.floorz, m.momz)
        };
        if z != floorz || momz != 0 {
            self.z_movement(id);
            if self.mobjs[id as usize].removed {
                return;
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
            if m.flags & MF_SURRENDERED != 0 {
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

    pub fn xy_movement(&mut self, id: MobjId) {
        {
            let m = &mut self.mobjs[id as usize];
            if m.momx == 0 && m.momy == 0 {
                if m.flags & mf::CHARGING != 0 {
                    m.flags &= !mf::CHARGING;
                    m.momx = 0;
                    m.momy = 0;
                    m.momz = 0;
                    let s = self.mobjinfo[m.ty].spawnstate;
                    self.set_mobj_state(id, s);
                }
                return;
            }
        }
        let player = self.mobjs[id as usize].player;
        let (mut xmove, mut ymove) = {
            let m = &mut self.mobjs[id as usize];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
            (m.momx, m.momy)
        };
        let fast_neg = self.variant_on && player.is_some();
        loop {
            let (x, y) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 || (fast_neg && (xmove < -MAXMOVE / 2 || ymove < -MAXMOVE / 2)) {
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
                if self.mobjs[id as usize].player.is_some() {
                    self.slide_move(id);
                } else if self.mobjs[id as usize].flags & mf::MISSILE != 0 {
                    let sky = match self.g.ceilingline {
                        Some(l) => match self.level.lines[l].backsector {
                            Some(b) => self.level.sectors[b].ceilingpic == self.assets.skyflatnum,
                            None => false,
                        },
                        None => false,
                    };
                    if sky {
                        self.remove_mobj(id);
                        return;
                    }
                    self.explode_missile(id);
                } else {
                    if self.variant_on && self.mobjs[id as usize].flags & mf::CHARGING != 0 {
                        // paint: a charge that hits a wall paints under the lost soul
                        let (x, y) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
                        self.splat(x, y, 32 * FRACUNIT, super::paint::THEIRS, None);
                    }
                    let m = &mut self.mobjs[id as usize];
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if self.mobjs[id as usize].removed {
                return;
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slow down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let m = &mut self.mobjs[id as usize];
                m.momx = 0;
                m.momy = 0;
                return;
            }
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
                let sec = m.sector(&self.level);
                if m.floorz != self.level.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let stop = m.momx > -STOPSPEED
            && m.momx < STOPSPEED
            && m.momy > -STOPSPEED
            && m.momy < STOPSPEED
            && match player {
                None => true,
                Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
            };
        if stop {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.mobjs[pmo as usize].state;
                    if (st::PLAYER_CHASE_1..st::PLAYER_CHASE_1 + 4).contains(&s) {
                        self.set_mobj_state(pmo, st::PLAYER);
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

    pub fn z_movement(&mut self, id: MobjId) {
        if let Some(p) = self.mobjs[id as usize].player {
            let m = &self.mobjs[id as usize];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[id as usize];
            m.z = m.z.wrapping_add(m.momz);
        }
        let (flags, target) = (self.mobjs[id as usize].flags, self.mobjs[id as usize].target);
        if flags & mf::FLOATS != 0 {
            if let Some(t) = target {
                if flags & mf::CHARGING == 0 && flags & mf::ADJUSTING_HEIGHT == 0 {
                    let (tx, ty_, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y, self.mobjs[t as usize].z);
                    let m = &mut self.mobjs[id as usize];
                    let dist = approx_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty_));
                    let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        m.z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        m.z += FLOATSPEED;
                    }
                }
            }
        }
        let m = &self.mobjs[id as usize];
        if m.z <= m.floorz {
            let ultimate = self.ultimate;
            let player = m.player;
            let m = &mut self.mobjs[id as usize];
            if ultimate && m.flags & mf::CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            let mut oof = false;
            if m.momz < 0 {
                if let Some(p) = player {
                    if m.momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = m.momz >> 3;
                        oof = true;
                    }
                }
                m.momz = 0;
            }
            m.z = m.floorz;
            if !ultimate && m.flags & mf::CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            let fl = m.flags;
            if oof {
                self.start_sound(Origin::Mobj(id), sfx::OOF);
            }
            if fl & mf::MISSILE != 0 && fl & mf::NO_CLIPPING == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & mf::NO_GRAVITY == 0 {
            let m = &mut self.mobjs[id as usize];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz -= GRAVITY;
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

    fn nightmare_respawn(&mut self, id: MobjId) {
        let sp = self.mobjs[id as usize].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(id, x, y) {
            return;
        }
        let (ox, oy) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
        let sec = self.mobjs[id as usize].sector(&self.level);
        let fh = self.level.sectors[sec].floorheight;
        let fog = self.spawn_mobj(ox, oy, fh, mt::TELEPORT_FOG);
        self.start_sound(Origin::Mobj(fog), sfx::TELEPT);
        let ss = self.level.point_in_subsector(x, y);
        let fh2 = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x, y, fh2, mt::TELEPORT_FOG);
        self.start_sound(Origin::Mobj(fog), sfx::TELEPT);
        let ty = self.mobjs[id as usize].ty;
        let z = if self.mobjinfo[ty].flags & mf::HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ty);
        let m = &mut self.mobjs[n as usize];
        m.spawnpoint = sp;
        m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            m.flags |= mf::AMBUSH;
        }
        m.reactiontime = 18;
        self.remove_mobj(id);
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(sp, t)) = self.itemrespawnque.front() else { return };
        if self.leveltime - t < 30 * 35 {
            return;
        }
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        let ss = self.level.point_in_subsector(x, y);
        let fh = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x, y, fh, mt::ITEM_FOG);
        self.start_sound(Origin::Mobj(fog), sfx::ITMBK);
        let Some(i) = self.mobjinfo.iter().position(|mi| mi.doomednum == sp.ty as i32) else {
            fatal(&format!("P_RespawnSpecials: no type for {}", sp.ty))
        };
        let z = if self.mobjinfo[i].flags & mf::HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, i);
        let m = &mut self.mobjs[n as usize];
        m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        m.spawnpoint = sp;
        self.itemrespawnque.pop_front();
    }

    /// Create a player's body at a start (chapter 04 §7.1).
    pub fn spawn_player(&mut self, mthing: &MapThing) {
        let pn = (mthing.ty as i32 - 1) as usize;
        if pn >= 4 || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let id = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        {
            let m = &mut self.mobjs[id as usize];
            if pn > 0 {
                m.flags |= (pn as u32) << 26;
            }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = self.players[pn].health;
        }
        let p = &mut self.players[pn];
        p.mo = Some(id);
        p.playerstate = PlayerState::Live;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.events.push(GameEvent::LevelStarted);
        }
    }

    /// Starting values (chapter 04 §7.4) with the paint variant.
    pub fn player_reborn(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        let frags = p.frags;
        let kills = p.killcount;
        let items = p.itemcount;
        let secrets = p.secretcount;
        *p = Player::default();
        p.frags = frags;
        p.killcount = kills;
        p.itemcount = items;
        p.secretcount = secrets;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = 100; // MAXHEALTH (deh can change; not used by freedoom)
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo[AM_CLIP] = 50;
        p.maxammo = [200, 50, 300, 50];
        if self.variant_on {
            p.ammo[AM_CLIP] = 200;
            p.weaponowned[WP_BFG] = self.gamemode != GameMode::Shareware;
        }
    }

    /// Place a thing of the map (chapter 04 §5.2). Returns false if placing must end.
    pub fn spawn_map_thing(&mut self, mthing: MapThing) {
        if mthing.ty == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mthing);
            }
            return;
        }
        if mthing.ty <= 0 {
            return;
        }
        if mthing.ty <= 4 {
            let pn = (mthing.ty - 1) as usize;
            self.playerstarts[pn] = mthing;
            self.playerstart_known[pn] = true;
            if self.deathmatch == 0 {
                self.spawn_player(&mthing);
            }
            return;
        }
        if !self.netgame && mthing.options & 16 != 0 {
            return;
        }
        let bit: i32 = match self.gameskill {
            -1 => 1 << 30,
            0 | 1 => 1,
            4 => 4,
            s => 1 << (s - 1),
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        let Some(i) = self.mobjinfo.iter().position(|mi| mi.doomednum == mthing.ty as i32) else {
            fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.ty, mthing.x, mthing.y))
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
        let id = self.spawn_mobj(x, y, z, i);
        self.mobjs[id as usize].spawnpoint = mthing;
        if self.mobjs[id as usize].tics > 0 {
            let t = self.mobjs[id as usize].tics;
            let r = self.p_random();
            self.mobjs[id as usize].tics = 1 + (r % t);
        }
        let m = &mut self.mobjs[id as usize];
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

    pub fn shorten_tics(&mut self, id: MobjId) {
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[id as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BULLET_PUFF);
        self.mobjs[th as usize].momz = FRACUNIT;
        self.shorten_tics(th);
        if self.g.attackrange == 64 * FRACUNIT {
            self.set_mobj_state(th, st::BULLET_PUFF_3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.mobjs[th as usize].momz = FRACUNIT * 2;
        self.shorten_tics(th);
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, st::BLOOD_2);
        } else if damage < 9 {
            self.set_mobj_state(th, st::BLOOD_3);
        }
    }

    pub fn check_missile_spawn(&mut self, th: MobjId) {
        self.shorten_tics(th);
        let m = &mut self.mobjs[th as usize];
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    pub fn explode_missile(&mut self, id: MobjId) {
        if self.variant_on {
            self.paint_missile_explodes(id);
        }
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[id as usize].ty].deathstate;
        self.set_mobj_state(id, ds);
        self.shorten_tics(id);
        self.mobjs[id as usize].flags &= !mf::MISSILE;
        let snd = self.mobjinfo[self.mobjs[id as usize].ty].deathsound;
        if snd != 0 {
            self.start_sound(Origin::Mobj(id), snd);
        }
    }

    /// A monster's missile (chapter 04 §6.2). `dest` None acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, ty: usize) -> MobjId {
        let (sx, sy, sz) = (self.mobjs[source as usize].x, self.mobjs[source as usize].y, self.mobjs[source as usize].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), ty);
        let seesound = self.mobjinfo[ty].seesound;
        if seesound != 0 {
            self.start_sound(Origin::Mobj(th), seesound);
        }
        self.mobjs[th as usize].target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => {
                let m = &self.mobjs[d as usize];
                (m.x, m.y, m.z, m.flags)
            }
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & mf::SHADOWED != 0 {
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let speed = self.mobjinfo[ty].speed;
        {
            let m = &mut self.mobjs[th as usize];
            m.angle = an;
            m.momx = fixed_mul(speed, cos_a(an));
            m.momy = fixed_mul(speed, sin_a(an));
        }
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        self.mobjs[th as usize].momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    /// A player's missile (chapter 04 §6.2).
    pub fn spawn_player_missile(&mut self, source: MobjId, ty: usize) -> MobjId {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.g.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.g.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.g.linetarget.is_none() {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mobjs[source as usize].x, self.mobjs[source as usize].y, self.mobjs[source as usize].z);
        let th = self.spawn_mobj(x, y, z.wrapping_add(4 * 8 * FRACUNIT), ty);
        let seesound = self.mobjinfo[ty].seesound;
        if seesound != 0 {
            self.start_sound(Origin::Mobj(th), seesound);
        }
        let speed = self.mobjinfo[ty].speed;
        {
            let m = &mut self.mobjs[th as usize];
            m.target = Some(source);
            m.angle = an;
            m.momx = fixed_mul(speed, cos_a(an));
            m.momy = fixed_mul(speed, sin_a(an));
            m.momz = fixed_mul(speed, slope);
        }
        self.check_missile_spawn(th);
        th
    }
}
