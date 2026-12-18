//! Objects: creation, removal, states, movement (chapter 04).
use super::level::MAPBLOCKSHIFT;
use super::*;
use crate::data::*;

pub const ONFLOORZ: Fixed = MININT;
pub const ONCEILINGZ: Fixed = MAXINT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;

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
pub const MT_INV: usize = 56;
pub const MT_INS: usize = 58;
pub const MT_CHAINGUN: usize = 73;
pub const MT_SHOTGUN: usize = 77;

pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
pub const S_PUFF3: i32 = 95;
pub const S_BLOOD2: i32 = 91;
pub const S_BLOOD3: i32 = 92;
pub const S_GIBS: i32 = 895;

impl Game {
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.d.mobjinfo[type_];
        let reactiontime = if self.skill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % 4;
        let st = self.d.states[info.spawnstate as usize];
        let id = self.mobjs.len() as MobjId;
        self.mobjs.push(Mobj {
            x,
            y,
            z: 0,
            snext: NIL,
            sprev: NIL,
            angle: 0,
            sprite: st.sprite,
            frame: st.frame,
            bnext: NIL,
            bprev: NIL,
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
            target: None,
            reactiontime,
            threshold: 0,
            player: None,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: None,
            removed: false,
            blockcell: -1,
            in_sector_list: false,
            sound_id: 0,
        });
        self.set_thing_position(id);
        let sec = self.subsectors[self.mobjs[id as usize].subsector].sector;
        let (fl, ce) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[id as usize];
        m.floorz = fl;
        m.ceilingz = ce;
        m.z = if z == ONFLOORZ {
            fl
        } else if z == ONCEILINGZ {
            ce.wrapping_sub(info.height)
        } else {
            z
        };
        self.thinkers.push(ThinkerRef { kind: ThinkerKind::Mobj, idx: id });
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        let m = &self.mobjs[id as usize];
        if m.flags & MF_PICKUP != 0 && m.flags & MF_DROPPED == 0 && m.type_ != MT_INV && m.type_ != MT_INS {
            let sp = m.spawnpoint;
            self.itemrespawnque.push_back((sp, self.leveltime));
            if self.itemrespawnque.len() > 127 {
                self.itemrespawnque.pop_front();
            }
        }
        self.unset_thing_position(id);
        self.snd.stop_origin(crate::sound::Origin::Mobj(id));
        self.mobjs[id as usize].removed = true;
    }

    /// P_SetMobjState; returns false if the object was removed
    pub fn set_mobj_state(&mut self, id: MobjId, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[id as usize].state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.d.states[state as usize];
            {
                let m = &mut self.mobjs[id as usize];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(st.action, id);
            }
            state = st.next;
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

    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let t = self.mobjs[id as usize].type_;
        let ds = self.d.mobjinfo[t].deathstate;
        self.set_mobj_state(id, ds);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[id as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.d.mobjinfo[t].deathsound;
        if snd != 0 {
            self.start_sound_mobj(id, snd);
        }
    }

    fn xy_movement(&mut self, id: MobjId) {
        let (momx, momy, flags) = {
            let m = &self.mobjs[id as usize];
            (m.momx, m.momy, m.flags)
        };
        if momx == 0 && momy == 0 {
            if flags & MF_CHARGING != 0 {
                let t = self.mobjs[id as usize].type_;
                let m = &mut self.mobjs[id as usize];
                m.flags &= !MF_CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let ss = self.d.mobjinfo[t].spawnstate;
                self.set_mobj_state(id, ss);
            }
            return;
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
                if self.mobjs[id as usize].player.is_some() {
                    self.slide_move(id);
                } else if self.mobjs[id as usize].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.m.ceilingline {
                        if let Some(bs) = self.lines[cl].backsector {
                            if self.sectors[bs].ceilingpic == self.res.skyflatnum {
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
        if m.flags & (MF_MISSILE | MF_CHARGING) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.subsectors[m.subsector].sector;
                if m.floorz != self.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let still = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let nocmd = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if still && nocmd {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let st = self.mobjs[pmo as usize].state;
                    if (st.wrapping_sub(S_PLAY_RUN1) as u32) < 4 {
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

    fn z_movement(&mut self, id: MobjId) {
        let ultimate = self.version >= Version::Ultimate;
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
        let m = &self.mobjs[id as usize];
        if m.flags & MF_FLOATS != 0 {
            if let Some(t) = m.target {
                if m.flags & MF_CHARGING == 0 && m.flags & MF_ADJUSTINGHEIGHT == 0 {
                    let tm = &self.mobjs[t as usize];
                    let dist = aprox_distance(m.x.wrapping_sub(tm.x), m.y.wrapping_sub(tm.y));
                    let delta = tm.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    let mm = &mut self.mobjs[id as usize];
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        mm.z = mm.z.wrapping_sub(FLOATSPEED);
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        mm.z = mm.z.wrapping_add(FLOATSPEED);
                    }
                }
            }
        }
        let m = &self.mobjs[id as usize];
        if m.z <= m.floorz {
            if ultimate && m.flags & MF_CHARGING != 0 {
                let mm = &mut self.mobjs[id as usize];
                mm.momz = mm.momz.wrapping_neg();
            }
            let m = &self.mobjs[id as usize];
            if m.momz < 0 {
                if let Some(p) = m.player {
                    if m.momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = m.momz >> 3;
                        self.start_sound_mobj(id, crate::sound::SFX_OOF);
                    }
                }
                self.mobjs[id as usize].momz = 0;
            }
            let mm = &mut self.mobjs[id as usize];
            mm.z = mm.floorz;
            if !ultimate && mm.flags & MF_CHARGING != 0 {
                mm.momz = mm.momz.wrapping_neg();
            }
            if mm.flags & MF_MISSILE != 0 && mm.flags & MF_NOCLIPPING == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            let mm = &mut self.mobjs[id as usize];
            if mm.momz == 0 {
                mm.momz = -GRAVITY * 2;
            } else {
                mm.momz = mm.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &self.mobjs[id as usize];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let mm = &mut self.mobjs[id as usize];
            if mm.momz > 0 {
                mm.momz = 0;
            }
            mm.z = mm.ceilingz.wrapping_sub(mm.height);
            if mm.flags & MF_CHARGING != 0 {
                mm.momz = mm.momz.wrapping_neg();
            }
            if mm.flags & MF_MISSILE != 0 && mm.flags & MF_NOCLIPPING == 0 {
                self.explode_missile(id);
            }
        }
    }

    fn nightmare_respawn(&mut self, id: MobjId) {
        let m = self.mobjs[id as usize].clone();
        let x = (m.spawnpoint.x as i32) << FRACBITS;
        let y = (m.spawnpoint.y as i32) << FRACBITS;
        if !self.check_position(id, x, y) {
            return;
        }
        let sec = self.subsectors[self.mobjs[id as usize].subsector].sector;
        let fz = self.sectors[sec].floorheight;
        let (mx, my) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
        let f = self.spawn_mobj(mx, my, fz, MT_TFOG);
        self.start_sound_mobj(f, crate::sound::SFX_TELEPT);
        let s2 = self.sector_at(x, y);
        let fz2 = self.sectors[s2].floorheight;
        let f = self.spawn_mobj(x, y, fz2, MT_TFOG);
        self.start_sound_mobj(f, crate::sound::SFX_TELEPT);
        let z = if self.d.mobjinfo[m.type_].flags & MF_HANGSFROMCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, m.type_);
        let nm = &mut self.mobjs[n as usize];
        nm.spawnpoint = m.spawnpoint;
        nm.angle = ANG45.wrapping_mul((m.spawnpoint.angle as i32 / 45) as u32);
        if m.spawnpoint.options & 8 != 0 {
            nm.flags |= MF_AMBUSH;
        }
        nm.reactiontime = 18;
        self.remove_mobj(id);
    }

    /// P_MobjThinker
    pub fn mobj_thinker(&mut self, id: MobjId) {
        let m = &self.mobjs[id as usize];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_CHARGING != 0 {
            self.xy_movement(id);
            if self.mobjs[id as usize].removed {
                return;
            }
        }
        let m = &self.mobjs[id as usize];
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(id);
            if self.mobjs[id as usize].removed {
                return;
            }
        }
        let m = &mut self.mobjs[id as usize];
        if m.tics != -1 {
            m.tics -= 1;
            if m.tics == 0 {
                let next = self.d.states[m.state as usize].next;
                self.set_mobj_state(id, next);
            }
        } else {
            if m.flags & MF_COUNTSASKILL == 0 {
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

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let (mthing, t) = match self.itemrespawnque.front() {
            Some(e) => *e,
            None => return,
        };
        if self.leveltime.wrapping_sub(t) < 30 * 35 {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let s = self.sector_at(x, y);
        let fz = self.sectors[s].floorheight;
        let f = self.spawn_mobj(x, y, fz, MT_IFOG);
        self.start_sound_mobj(f, crate::sound::SFX_ITMBK);
        let i = match self.d.mobjinfo.iter().position(|mi| mi.doomednum == mthing.type_ as i32) {
            Some(i) => i,
            None => fatal(&format!("P_RespawnSpecials: Failed to find mobj type with doomednum {}", mthing.type_)),
        };
        let z = if self.d.mobjinfo[i].flags & MF_HANGSFROMCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, i);
        self.mobjs[n as usize].spawnpoint = mthing;
        self.mobjs[n as usize].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.itemrespawnque.pop_front();
    }

    /// P_SpawnPlayer
    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.type_ - 1) as usize;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let id = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        let health = self.players[pn].health;
        {
            let m = &mut self.mobjs[id as usize];
            if mt.type_ > 1 {
                m.flags = m.flags.wrapping_add(((mt.type_ - 1) as u32) << 26);
            }
            m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = health;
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
            self.st_start();
            self.hu_start();
        }
        self.views.player_spawned(pn);
    }

    /// P_SpawnMapThing
    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mt);
            }
            return;
        }
        if mt.type_ <= 0 {
            return;
        }
        if mt.type_ <= 4 {
            let pn = (mt.type_ - 1) as usize;
            self.playerstarts[pn] = mt;
            self.playerstart_seen[pn] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mt);
            }
            return;
        }
        if !self.netgame && (mt.options & 16) != 0 {
            return;
        }
        let bit: i32 = if self.skill == 0 {
            1
        } else if self.skill == 4 {
            4
        } else {
            1i32.wrapping_shl(((self.skill - 1) & 31) as u32)
        };
        if (mt.options as i32) & bit == 0 {
            return;
        }
        let i = match self.d.mobjinfo.iter().position(|mi| mi.doomednum == mt.type_ as i32) {
            Some(i) => i,
            None => fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y)),
        };
        if self.deathmatch != 0 && self.d.mobjinfo[i].flags & MF_NOTINDEATHMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || self.d.mobjinfo[i].flags & MF_COUNTSASKILL != 0) {
            return;
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if self.d.mobjinfo[i].flags & MF_HANGSFROMCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let id = self.spawn_mobj(x, y, z, i);
        self.mobjs[id as usize].spawnpoint = mt;
        if self.mobjs[id as usize].tics > 0 {
            let r = self.p_random();
            let m = &mut self.mobjs[id as usize];
            m.tics = 1 + r % m.tics;
        }
        let m = &mut self.mobjs[id as usize];
        if m.flags & MF_COUNTSASKILL != 0 {
            self.totalkills += 1;
        }
        if m.flags & MF_COUNTSASITEM != 0 {
            self.totalitems += 1;
        }
        m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let a = self.p_random();
        let b = self.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.momz = FRACUNIT;
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.m.attackrange == MELEERANGE {
            self.set_mobj_state(th, S_PUFF3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let a = self.p_random();
        let b = self.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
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

    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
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

    /// P_SpawnMissile; dest None acts as an unshadowed object at 0,0,0
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, type_: usize) -> MobjId {
        let (sx, sy, sz) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let ss = self.d.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound_mobj(th, ss);
        }
        self.mobjs[th as usize].target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => {
                let d = &self.mobjs[d as usize];
                (d.x, d.y, d.z, d.flags)
            }
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 {
            let a = self.p_random();
            let b = self.p_random();
            an = an.wrapping_add(((a - b) << 20) as u32);
        }
        let speed = self.d.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th as usize];
        m.angle = an;
        m.momx = fixed_mul(speed, cos_a(an));
        m.momy = fixed_mul(speed, sin_a(an));
        let mut dist = aprox_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: MobjId, type_: usize) {
        let sangle = self.mobjs[source as usize].angle;
        let mut an = sangle;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.m.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.m.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.m.linetarget.is_none() {
                an = sangle;
                slope = 0;
            }
        }
        let (x, y, z) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT))
        };
        let th = self.spawn_mobj(x, y, z, type_);
        let ss = self.d.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound_mobj(th, ss);
        }
        let speed = self.d.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th as usize];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, cos_a(an));
        m.momy = fixed_mul(speed, sin_a(an));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }

    // ------------------------------------------------------------------
    // linking (chapter 05 §2)

    pub fn block_index(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        if bx >= 0 && bx < self.bmapwidth && by >= 0 && by < self.bmapheight {
            let i = (by as i64 * self.bmapwidth as i64 + bx as i64) as usize;
            if i < self.blocklinks.len() {
                return Some(i);
            }
        }
        None
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mobjs[id as usize].clone();
        if m.flags & MF_NOTINSECTORLIST == 0 {
            if m.snext != NIL {
                self.mobjs[m.snext as usize].sprev = m.sprev;
            }
            if m.sprev != NIL {
                self.mobjs[m.sprev as usize].snext = m.snext;
            } else {
                let sec = self.subsectors[m.subsector].sector;
                self.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOTINBLOCKMAP == 0 {
            if m.bnext != NIL {
                self.mobjs[m.bnext as usize].bprev = m.bprev;
            }
            if m.bprev != NIL {
                self.mobjs[m.bprev as usize].bnext = m.bnext;
            } else if let Some(i) = self.block_index(m.x, m.y) {
                self.blocklinks[i] = m.bnext;
            }
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.flags)
        };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[id as usize].subsector = ss;
        if flags & MF_NOTINSECTORLIST == 0 {
            let sec = self.subsectors[ss].sector;
            let head = self.sectors[sec].thinglist;
            {
                let m = &mut self.mobjs[id as usize];
                m.sprev = NIL;
                m.snext = head;
            }
            if head != NIL {
                self.mobjs[head as usize].sprev = id;
            }
            self.sectors[sec].thinglist = id;
        }
        if flags & MF_NOTINBLOCKMAP == 0 {
            if let Some(i) = self.block_index(x, y) {
                let head = self.blocklinks[i];
                {
                    let m = &mut self.mobjs[id as usize];
                    m.bprev = NIL;
                    m.bnext = head;
                }
                if head != NIL {
                    self.mobjs[head as usize].bprev = id;
                }
                self.blocklinks[i] = id;
            } else {
                let m = &mut self.mobjs[id as usize];
                m.bnext = NIL;
                m.bprev = NIL;
            }
        }
    }
}
