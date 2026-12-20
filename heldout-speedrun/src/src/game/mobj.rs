//! Objects: states, creation, removal, movement, map things, puffs, blood
//! and missiles (chapter 04).
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::sound::sfx;
use super::tables::*;
use super::Game;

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
pub const MT_INV: usize = 56;
pub const MT_INS: usize = 58;
pub const MT_CLIP: usize = 63;
pub const MT_CHAINGUN: usize = 73;
pub const MT_SHOTGUN: usize = 77;

pub const ONFLOORZ: Fixed = MININT;
pub const ONCEILINGZ: Fixed = MAXINT;

pub const S_PUFF3: i32 = 95;
pub const S_BLOOD2: i32 = 91;
pub const S_BLOOD3: i32 = 92;
pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;

const MAXMOVE: Fixed = 30 * FRACUNIT;
const STOPSPEED: Fixed = 0x1000;
const FRICTION: Fixed = 0xe800;
const GRAVITY: Fixed = FRACUNIT;
const FLOATSPEED: Fixed = 4 * FRACUNIT;

impl Game {
    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    pub fn remove_thinker(&mut self, idx: usize) {
        self.thinkers[idx] = Thinker::Removed;
    }

    /// An object enters a state (§2). Returns false if it was removed.
    pub fn set_mobj_state(&mut self, mo: MobjId, state: i32) -> bool {
        let mut state = state;
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[mo].state = 0;
                self.remove_mobj(mo);
                return false;
            }
            let st = self.info.states[state as usize];
            {
                let m = &mut self.mobjs[mo];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            self.mobj_action(st.action, mo);
            state = st.next;
            if self.mobjs[mo].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100_000 {
                crate::fatal("P_SetMobjState: endless chain of states");
            }
        }
        true
    }

    /// Creates an object (§3.1).
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, ty: usize) -> MobjId {
        let info = self.info.mobjinfo[ty];
        let id = self.mobjs.len();
        let mut m = Mobj {
            ty,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            bcell: -1,
            ..Default::default()
        };
        if self.gameskill != 4 {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.info.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        self.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.lvl.subsectors[self.mobjs[id].subsector].sector;
        let (fh, ch) = (self.lvl.sectors[sec].floorheight, self.lvl.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[id];
        m.floorz = fh;
        m.ceilingz = ch;
        m.z = if z == ONFLOORZ {
            fh
        } else if z == ONCEILINGZ {
            ch.wrapping_sub(info.height)
        } else {
            z
        };
        let t = self.add_thinker(Thinker::Mobj(id));
        self.mobjs[id].thinker = t;
        id
    }

    /// Removes an object (§3.2).
    pub fn remove_mobj(&mut self, mo: MobjId) {
        if self.mobjs[mo].removed {
            return;
        }
        let m = &self.mobjs[mo];
        if m.flags & MF_PICKUP != 0 && m.flags & MF_DROPPED == 0 && m.ty != MT_INV && m.ty != MT_INS {
            let sp = m.spawnpoint;
            self.itemrespawnque.push((sp, self.leveltime));
            if self.itemrespawnque.len() > 127 {
                self.itemrespawnque.remove(0);
            }
        }
        self.unset_thing_position(mo);
        self.stop_sound(super::sound::Origin::Mobj(mo));
        let t = self.mobjs[mo].thinker;
        self.remove_thinker(t);
        self.mobjs[mo].removed = true;
    }

    // ---- movement (§4) ----

    fn xy_movement(&mut self, mo: MobjId) {
        if self.mobjs[mo].momx == 0 && self.mobjs[mo].momy == 0 {
            if self.mobjs[mo].flags & MF_CHARGING != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let s = self.info.mobjinfo[self.mobjs[mo].ty].spawnstate;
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
            let m = &self.mobjs[mo];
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
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mobjs[mo].player.is_some() {
                    self.slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ms.ceilingline {
                        if let Some(b) = self.lvl.lines[cl].backsector {
                            if self.lvl.sectors[b].ceilingpic == self.skyflatnum {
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
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slowing down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[mo].momx = 0;
                self.mobjs[mo].momy = 0;
                return;
            }
        }
        let m = &self.mobjs[mo];
        if m.flags & (MF_MISSILE | MF_CHARGING) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0
            && (m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4)
        {
            let sec = self.lvl.subsectors[m.subsector].sector;
            if m.floorz != self.lvl.sectors[sec].floorheight {
                return;
            }
        }
        let still = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let nocmd = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if still && nocmd {
            if let Some(p) = player {
                if let Some(pm) = self.players[p].mo {
                    let st = self.mobjs[pm].state;
                    if (st.wrapping_sub(S_PLAY_RUN1) as u32) < 4 {
                        self.set_mobj_state(pm, S_PLAY);
                    }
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

    fn z_movement(&mut self, mo: MobjId) {
        if let Some(p) = self.mobjs[mo].player {
            let m = &self.mobjs[mo];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[mo];
            m.z = m.z.wrapping_add(m.momz);
        }
        let m = &self.mobjs[mo];
        if m.flags & MF_FLOATS != 0 {
            if let Some(t) = m.target {
                if m.flags & (MF_CHARGING | MF_ADJUSTING_HEIGHT) == 0 {
                    let tt = &self.mobjs[t];
                    let dist = approx_distance(m.x.wrapping_sub(tt.x), m.y.wrapping_sub(tt.y));
                    let delta = tt.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    let mz = if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        m.z.wrapping_sub(FLOATSPEED)
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        m.z.wrapping_add(FLOATSPEED)
                    } else {
                        m.z
                    };
                    self.mobjs[mo].z = mz;
                }
            }
        }
        let ultimate = self.version >= GameVersion::Ultimate;
        let m = &self.mobjs[mo];
        if m.z <= m.floorz {
            if ultimate && m.flags & MF_CHARGING != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].momz < 0 {
                if let Some(p) = self.mobjs[mo].player {
                    if self.mobjs[mo].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[mo].momz >> 3;
                        self.start_sound(Some(mo), sfx("oof"));
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            let m = &mut self.mobjs[mo];
            m.z = m.floorz;
            if !ultimate && m.flags & MF_CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if m.flags & MF_NO_GRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &mut self.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mo: MobjId) {
        let sp = self.mobjs[mo].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mo, x, y) {
            return;
        }
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let ss = self.lvl.point_in_subsector(mx, my);
        let fh = self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(mx, my, fh, MT_TFOG);
        self.start_sound(Some(f), sfx("telept"));
        let ss = self.lvl.point_in_subsector(x, y);
        let fh = self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fh, MT_TFOG);
        self.start_sound(Some(f), sfx("telept"));
        let ty = self.mobjs[mo].ty;
        let z = if self.info.mobjinfo[ty].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ty);
        self.mobjs[n].spawnpoint = sp;
        self.mobjs[n].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            self.mobjs[n].flags |= MF_AMBUSH;
        }
        self.mobjs[n].reactiontime = 18;
        self.remove_mobj(mo);
    }

    /// An object's turn (§4).
    pub fn mobj_thinker(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_CHARGING != 0 {
            self.xy_movement(mo);
            if self.mobjs[mo].removed {
                return;
            }
        }
        let m = &self.mobjs[mo];
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(mo);
            if self.mobjs[mo].removed {
                return;
            }
        }
        if self.mobjs[mo].tics != -1 {
            self.mobjs[mo].tics -= 1;
            if self.mobjs[mo].tics == 0 {
                let next = self.info.states[self.mobjs[mo].state as usize].next;
                self.set_mobj_state(mo, next);
            }
        } else {
            if self.mobjs[mo].flags & MF_COUNTS_AS_KILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[mo].movecount += 1;
            if self.mobjs[mo].movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(mo);
        }
    }

    /// One item may come back (§8.2).
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.itemrespawnque.is_empty() {
            return;
        }
        let (mthing, time) = self.itemrespawnque[0];
        if self.leveltime.wrapping_sub(time) < 30 * 35 {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let ss = self.lvl.point_in_subsector(x, y);
        let fh = self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fh, MT_IFOG);
        self.start_sound(Some(f), sfx("itmbk"));
        let i = match self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.ty as i32) {
            Some(i) => i,
            None => crate::fatal(&format!("P_RespawnSpecials: Failed to find mobj type with doomednum {}", mthing.ty)),
        };
        let z = if self.info.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mthing;
        self.mobjs[mo].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.itemrespawnque.remove(0);
    }

    // ---- players and map things (§5, §7) ----

    /// Creates a player's body at a start (§7.1).
    pub fn spawn_player(&mut self, mthing: MapThing) {
        let pn = (mthing.ty - 1) as usize;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mo = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        if mthing.ty > 1 {
            self.mobjs[mo].flags = self.mobjs[mo].flags.wrapping_add(((mthing.ty as i32) - 1) << 26);
        }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.mobjs[mo].player = Some(pn);
        self.mobjs[mo].health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = Some(mo);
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
            self.players[pn].cards = [true; NUMCARDS];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    /// Places one thing of the map (§5.2). Returns false to end the placing.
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
            self.playerstart_set[pn] = true;
            self.starts_this_map[pn] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mthing);
            }
            return;
        }
        if !self.netgame && mthing.options & 16 != 0 {
            return;
        }
        let bit: i32 = match self.gameskill {
            0 => 1,
            4 => 4,
            s => 1i32.wrapping_shl((s - 1) as u32),
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        let i = match self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.ty as i32) {
            Some(i) => i,
            None => crate::fatal(&format!(
                "P_SpawnMapThing: Unknown type {} at ({}, {})",
                mthing.ty, mthing.x, mthing.y
            )),
        };
        if self.deathmatch != 0 && self.info.mobjinfo[i].flags & MF_NOT_IN_DEATHMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || self.info.mobjinfo[i].flags & MF_COUNTS_AS_KILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.info.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mthing;
        if self.mobjs[mo].tics > 0 {
            let t = self.mobjs[mo].tics;
            self.mobjs[mo].tics = 1 + (self.p_random() % t);
        }
        if self.mobjs[mo].flags & MF_COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if self.mobjs[mo].flags & MF_COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
    }

    // ---- puffs, blood, missiles (§6) ----

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.ms.attackrange == super::map::MELEERANGE {
            self.set_mobj_state(th, S_PUFF3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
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

    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    pub fn explode_missile(&mut self, mo: MobjId) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.info.mobjinfo[self.mobjs[mo].ty].deathstate;
        self.set_mobj_state(mo, ds);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.info.mobjinfo[m.ty].deathsound;
        if snd != 0 {
            self.start_sound(Some(mo), snd);
        }
    }

    /// A monster's missile at a target (or at 0,0,0 without one).
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, ty: usize) -> MobjId {
        let s = &self.mobjs[source];
        let (sx, sy, sz) = (s.x, s.y, s.z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), ty);
        let ss = self.info.mobjinfo[ty].seesound;
        if ss != 0 {
            self.start_sound(Some(th), ss);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => {
                let d = &self.mobjs[d];
                (d.x, d.y, d.z, d.flags)
            }
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 {
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let speed = self.info.mobjinfo[ty].speed;
        let m = &mut self.mobjs[th];
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine(fine(an)));
        m.momy = fixed_mul(speed, finesine(fine(an)));
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: MobjId, ty: usize) {
        let mut an = self.mobjs[source].angle;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.ms.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.ms.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.ms.linetarget.is_none() {
                an = self.mobjs[source].angle;
                slope = 0;
            }
        }
        let s = &self.mobjs[source];
        let (x, y, z) = (s.x, s.y, s.z.wrapping_add(4 * 8 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, ty);
        let ss = self.info.mobjinfo[ty].seesound;
        if ss != 0 {
            self.start_sound(Some(th), ss);
        }
        let speed = self.info.mobjinfo[ty].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine(fine(an)));
        m.momy = fixed_mul(speed, finesine(fine(an)));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }
}

#[allow(dead_code)]
fn _x() -> usize {
    FINESINE.len()
}
