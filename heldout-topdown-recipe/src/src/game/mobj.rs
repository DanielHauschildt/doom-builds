//! Objects: states, creation, removal, movement (chapter 04).
use super::data::{mt, sfx, st};
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::{Game, Thinker};

pub fn fatal_error(msg: String) -> ! {
    std::panic::panic_any(FatalError(msg))
}

#[derive(Debug, Clone)]
pub struct FatalError(pub String);

impl Game {
    // ---------------------------------------------------------------- states
    /// Enters a state (chapter 04 §2). Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, mo: MobjId, state: usize) -> bool {
        let mut state = state;
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[mo].tics = -1;
                self.remove_mobj(mo);
                return false;
            }
            let stt = self.states[state];
            {
                let m = &mut self.mobjs[mo];
                m.state = state;
                m.tics = stt.tics;
                m.sprite = stt.sprite;
                m.frame = stt.frame;
            }
            if stt.action != super::data::Action::None {
                self.mobj_action(mo, stt.action);
            }
            state = stt.next as usize;
            if self.mobjs[mo].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal_error("P_SetMobjState: endless chain of states".into());
            }
        }
        true
    }

    // ---------------------------------------------------------------- links
    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id];
            (m.x, m.y, m.flags)
        };
        let ss = self.map.point_in_subsector(x, y);
        self.mobjs[id].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.map.subsectors[ss].sector;
            let head = self.map.sectors[sec].thinglist;
            self.mobjs[id].sprev = None;
            self.mobjs[id].snext = head;
            if let Some(h) = head {
                self.mobjs[h].sprev = Some(id);
            }
            self.map.sectors[sec].thinglist = Some(id);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.map.bmaporgx) >> 23;
            let by = y.wrapping_sub(self.map.bmaporgy) >> 23;
            if bx >= 0 && bx < self.map.bmapwidth && by >= 0 && by < self.map.bmapheight {
                let cell = (by * self.map.bmapwidth + bx) as usize;
                if cell < self.map.blocklinks.len() {
                    let head = self.map.blocklinks[cell];
                    self.mobjs[id].bprev = None;
                    self.mobjs[id].bnext = head;
                    if let Some(h) = head {
                        self.mobjs[h].bprev = Some(id);
                    }
                    self.map.blocklinks[cell] = Some(id);
                } else {
                    self.mobjs[id].bnext = None;
                    self.mobjs[id].bprev = None;
                }
            } else {
                self.mobjs[id].bnext = None;
                self.mobjs[id].bprev = None;
            }
        }
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mobjs[id].clone();
        if m.flags & MF_NOSECTOR == 0 {
            if let Some(n) = m.snext {
                self.mobjs[n].sprev = m.sprev;
            }
            if let Some(p) = m.sprev {
                self.mobjs[p].snext = m.snext;
            } else {
                let sec = self.map.subsectors[m.subsector].sector;
                self.map.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = m.bnext {
                self.mobjs[n].bprev = m.bprev;
            }
            if let Some(p) = m.bprev {
                self.mobjs[p].bnext = m.bnext;
            } else {
                let bx = m.x.wrapping_sub(self.map.bmaporgx) >> 23;
                let by = m.y.wrapping_sub(self.map.bmaporgy) >> 23;
                if bx >= 0 && bx < self.map.bmapwidth && by >= 0 && by < self.map.bmapheight {
                    let cell = (by * self.map.bmapwidth + bx) as usize;
                    if cell < self.map.blocklinks.len() {
                        self.map.blocklinks[cell] = m.bnext;
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------- creation
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, kind: usize) -> MobjId {
        let info = self.mobjinfo[kind];
        let reaction = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.rng.p_random() % MAXPLAYERS as i32;
        let stt = self.states[info.spawnstate as usize];
        let id = self.mobjs.len();
        self.mobjs.push(Mobj {
            x,
            y,
            z: 0,
            snext: None,
            sprev: None,
            bnext: None,
            bprev: None,
            angle: 0,
            sprite: stt.sprite,
            frame: stt.frame,
            subsector: 0,
            floorz: 0,
            ceilingz: 0,
            radius: info.radius,
            height: info.height,
            momx: 0,
            momy: 0,
            momz: 0,
            validcount: 0,
            kind,
            tics: stt.tics,
            state: info.spawnstate as usize,
            flags: info.flags,
            health: info.spawnhealth,
            movedir: 0,
            movecount: 0,
            target: None,
            reactiontime: reaction,
            threshold: 0,
            player: None,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: None,
            removed: false,
            linked_block: false,
            linked_sector: false,
        });
        self.set_thing_position(id);
        let sec = self.mo_sector(id);
        let fz = self.map.sectors[sec].floorheight;
        let cz = self.map.sectors[sec].ceilingheight;
        let m = &mut self.mobjs[id];
        m.floorz = fz;
        m.ceilingz = cz;
        m.z = if z == ONFLOORZ {
            fz
        } else if z == ONCEILINGZ {
            cz.wrapping_sub(info.height)
        } else {
            z
        };
        self.thinkers.push(Thinker::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        if self.mobjs[id].removed {
            return;
        }
        let m = &self.mobjs[id];
        if m.flags & MF_SPECIAL != 0
            && m.flags & MF_DROPPED == 0
            && m.kind != mt::INVULNERABILITY
            && m.kind != mt::PARTIAL_INVISIBILITY
        {
            self.itemrespawnque[self.iquehead] = m.spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.unset_thing_position(id);
        self.stop_sound_origin(super::sound::Origin::Mobj(id));
        // its turn is skipped from now on (the thinker list checks this mark)
        self.mobjs[id].removed = true;
    }

    // ---------------------------------------------------------------- the turn
    pub fn mobj_thinker(&mut self, id: MobjId) {
        {
            let m = &self.mobjs[id];
            if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
                self.xy_movement(id);
                if self.mobjs[id].removed {
                    return;
                }
            }
        }
        {
            let m = &self.mobjs[id];
            if m.z != m.floorz || m.momz != 0 {
                self.z_movement(id);
                if self.mobjs[id].removed {
                    return;
                }
            }
        }
        if self.mobjs[id].tics != -1 {
            self.mobjs[id].tics -= 1;
            if self.mobjs[id].tics == 0 {
                let next = self.states[self.mobjs[id].state].next as usize;
                self.set_mobj_state(id, next);
            }
        } else {
            if self.mobjs[id].flags & MF_COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[id].movecount += 1;
            if self.mobjs[id].movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.rng.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(id);
        }
    }

    fn nightmare_respawn(&mut self, id: MobjId) {
        let sp = self.mobjs[id].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(id, x, y) {
            return;
        }
        let (ox, oy) = (self.mobjs[id].x, self.mobjs[id].y);
        let ss = self.map.point_in_subsector(ox, oy);
        let fz = self.map.sectors[self.map.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(ox, oy, fz, mt::TELEPORT_FOG);
        self.start_sound_mobj(fog, sfx::TELEPT);
        let ss = self.map.point_in_subsector(x, y);
        let fz = self.map.sectors[self.map.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x, y, fz, mt::TELEPORT_FOG);
        self.start_sound_mobj(fog, sfx::TELEPT);
        let kind = self.mobjs[id].kind;
        let z = if self.mobjinfo[kind].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, kind);
        self.mobjs[mo].spawnpoint = sp;
        self.mobjs[mo].angle = thing_angle(sp.angle);
        if sp.options & 8 != 0 {
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
        self.mobjs[mo].reactiontime = 18;
        self.remove_mobj(id);
    }

    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = &mut self.mobjs[id];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[id].kind].deathstate as usize;
        self.set_mobj_state(id, ds);
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[id];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let ds = self.mobjinfo[m.kind].deathsound;
        if ds != 0 {
            self.start_sound_mobj(id, ds as usize);
        }
    }

    pub fn xy_movement(&mut self, id: MobjId) {
        if self.mobjs[id].momx == 0 && self.mobjs[id].momy == 0 {
            if self.mobjs[id].flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[id];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let ss = self.mobjinfo[m.kind].spawnstate as usize;
                self.set_mobj_state(id, ss);
            }
            return;
        }
        let player = self.mobjs[id].player;
        {
            let m = &mut self.mobjs[id];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mobjs[id].momx;
        let mut ymove = self.mobjs[id].momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mobjs[id].x.wrapping_add(xmove / 2);
                ptryy = self.mobjs[id].y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[id].x.wrapping_add(xmove);
                ptryy = self.mobjs[id].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(id, ptryx, ptryy) {
                if self.mobjs[id].player.is_some() {
                    self.slide_move(id);
                } else if self.mobjs[id].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.tm.ceilingline {
                        if let Some(b) = self.map.lines[cl].backsector {
                            if self.map.sectors[b].ceilingpic == self.skyflatnum {
                                self.remove_mobj(id);
                                return;
                            }
                        }
                    }
                    self.explode_missile(id);
                } else {
                    self.mobjs[id].momx = 0;
                    self.mobjs[id].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slowing down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[id].momx = 0;
                self.mobjs[id].momy = 0;
                return;
            }
        }
        let m = &self.mobjs[id];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0
            && (m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4)
        {
            let sec = self.map.subsectors[m.subsector].sector;
            if m.floorz != self.map.sectors[sec].floorheight {
                return;
            }
        }
        let still = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let cmd_zero = match player {
            None => true,
            Some(p) => self.players[p].cmd.north == 0 && self.players[p].cmd.east == 0,
        };
        if still && cmd_zero {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.mobjs[pmo].state;
                    if s >= st::PLAYER_CHASE_1 && s < st::PLAYER_CHASE_1 + 4 {
                        self.set_mobj_state(pmo, st::PLAYER);
                    }
                }
            }
            self.mobjs[id].momx = 0;
            self.mobjs[id].momy = 0;
        } else {
            let m = &mut self.mobjs[id];
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    pub fn z_movement(&mut self, id: MobjId) {
        if let Some(p) = self.mobjs[id].player {
            let m = &self.mobjs[id];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[id];
            m.z = m.z.wrapping_add(m.momz);
        }
        let m = &self.mobjs[id];
        if m.flags & MF_FLOAT != 0 {
            if let Some(t) = m.target {
                if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                    let tg = &self.mobjs[t];
                    let dist = approx_distance(m.x.wrapping_sub(tg.x), m.y.wrapping_sub(tg.y));
                    let delta = tg.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        self.mobjs[id].z = self.mobjs[id].z.wrapping_sub(FLOATSPEED);
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mobjs[id].z = self.mobjs[id].z.wrapping_add(FLOATSPEED);
                    }
                }
            }
        }
        let ultimate_bounce = self.gameversion >= GameVersion::Ultimate;
        if self.mobjs[id].z <= self.mobjs[id].floorz {
            if ultimate_bounce && self.mobjs[id].flags & MF_SKULLFLY != 0 {
                self.mobjs[id].momz = self.mobjs[id].momz.wrapping_neg();
            }
            if self.mobjs[id].momz < 0 {
                if let Some(p) = self.mobjs[id].player {
                    if self.mobjs[id].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[id].momz >> 3;
                        self.start_sound_mobj(id, sfx::OOF);
                    }
                }
                self.mobjs[id].momz = 0;
            }
            self.mobjs[id].z = self.mobjs[id].floorz;
            if !ultimate_bounce && self.mobjs[id].flags & MF_SKULLFLY != 0 {
                self.mobjs[id].momz = self.mobjs[id].momz.wrapping_neg();
            }
            let f = self.mobjs[id].flags;
            if f & MF_MISSILE != 0 && f & MF_NOCLIP == 0 {
                self.explode_missile(id);
                return;
            }
        } else if self.mobjs[id].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[id];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &mut self.mobjs[id];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
            }
        }
    }

    // ---------------------------------------------------------------- items come back
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime.wrapping_sub(self.itemrespawntime[self.iquetail]) < 30 * 35 {
            return;
        }
        let mthing = self.itemrespawnque[self.iquetail];
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let ss = self.map.point_in_subsector(x, y);
        let fz = self.map.sectors[self.map.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fz, mt::ITEM_FOG);
        self.start_sound_mobj(mo, sfx::ITMBK);
        let i = match self.mobjinfo.iter().position(|m| m.doomednum == mthing.kind as i32) {
            Some(i) => i,
            None => fatal_error(format!("P_RespawnSpecials: no type for thing {}", mthing.kind)),
        };
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mthing;
        self.mobjs[mo].angle = thing_angle(mthing.angle);
        self.iquetail = (self.iquetail + 1) & 127;
    }

    // ---------------------------------------------------------------- players
    pub fn spawn_player(&mut self, mthing: &MapThing) {
        let pn = (mthing.kind - 1) as usize;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        if mthing.kind > 1 {
            self.mobjs[mobj].flags |= ((mthing.kind - 1) as i32) << MF_TRANSSHIFT;
        }
        self.mobjs[mobj].angle = thing_angle(mthing.angle);
        self.mobjs[mobj].player = Some(pn);
        self.mobjs[mobj].health = self.players[pn].health;
        {
            let p = &mut self.players[pn];
            p.mo = Some(mobj);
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
            self.players[pn].cards = [true; NUMCARDS];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
            // variant §3.3: the wanted facing follows the new body
            self.input.wanted_facing = (self.mobjs[mobj].angle >> 16) as u16;
        }
    }

    /// The starting values of a player (chapter 04 §7.4).
    pub fn player_reborn(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        let frags = p.frags;
        let killcount = p.killcount;
        let itemcount = p.itemcount;
        let secretcount = p.secretcount;
        *p = Player::default();
        p.frags = frags;
        p.killcount = killcount;
        p.itemcount = itemcount;
        p.secretcount = secretcount;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = self.start_health;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo[AM_CLIP] = self.start_bullets;
        p.maxammo = [200, 50, 300, 50];
    }

    pub fn spawn_map_thing(&mut self, mthing: &MapThing) {
        if mthing.kind == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(*mthing);
            }
            return;
        }
        if mthing.kind <= 0 {
            return;
        }
        if mthing.kind <= 4 {
            let pn = (mthing.kind - 1) as usize;
            self.playerstarts[pn] = *mthing;
            self.playerstart_known[pn] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mthing);
            }
            return;
        }
        if !self.netgame && mthing.options & 16 != 0 {
            return;
        }
        let opts = mthing.options as i32;
        let ok = match self.gameskill {
            0 => opts & 1 != 0,
            4 => opts & 4 != 0,
            s if s >= 1 => opts & (1 << (s - 1)) != 0,
            _ => opts & (1 << 30) != 0,
        };
        if !ok {
            return;
        }
        let i = match self.mobjinfo.iter().position(|m| m.doomednum == mthing.kind as i32) {
            Some(i) => i,
            None => fatal_error(format!(
                "P_SpawnMapThing: Unknown type {} at ({}, {})",
                mthing.kind, mthing.x, mthing.y
            )),
        };
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::LOST_SOUL || self.mobjinfo[i].flags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mobjs[mobj].spawnpoint = *mthing;
        if self.mobjs[mobj].tics > 0 {
            let r = self.rng.p_random();
            self.mobjs[mobj].tics = 1 + r % self.mobjs[mobj].tics;
        }
        if self.mobjs[mobj].flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if self.mobjs[mobj].flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        self.mobjs[mobj].angle = thing_angle(mthing.angle);
        if mthing.options & 8 != 0 {
            self.mobjs[mobj].flags |= MF_AMBUSH;
        }
    }

    // ---------------------------------------------------------------- puffs, blood, missiles
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.p_spread(10));
        let th = self.spawn_mobj(x, y, z, mt::BULLET_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.tm.attackrange == MELEERANGE {
            self.set_mobj_state(th, st::BULLET_PUFF_3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.p_spread(10));
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, st::BLOOD_2);
        } else if damage < 9 {
            self.set_mobj_state(th, st::BLOOD_3);
        }
    }

    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.rng.p_random() & 3;
        {
            let m = &mut self.mobjs[th];
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = (self.mobjs[th].x, self.mobjs[th].y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// A monster's missile. `dest` None acts as an unshadowed object at (0,0,0).
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, kind: usize) -> MobjId {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), kind);
        let ss = self.mobjinfo[kind].seesound;
        if ss != 0 {
            self.start_sound_mobj(th, ss as usize);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => (self.mobjs[d].x, self.mobjs[d].y, self.mobjs[d].z, self.mobjs[d].flags),
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 {
            an = an.wrapping_add(self.rng.p_spread(20) as u32);
        }
        let speed = self.mobjinfo[kind].speed;
        {
            let m = &mut self.mobjs[th];
            m.angle = an;
            m.momx = fixed_mul(speed, cos_a(an));
            m.momy = fixed_mul(speed, sin_a(an));
        }
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        self.mobjs[th].momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    /// A player's missile (variant §4: one aim straight ahead).
    pub fn spawn_player_missile(&mut self, source: MobjId, kind: usize) {
        let mut an = self.mobjs[source].angle;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.classic && self.tm.linetarget.is_none() {
            // chapter 04 §6.2 step 1 unchanged (test mode)
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.tm.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.tm.linetarget.is_none() {
                an = self.mobjs[source].angle;
            }
        }
        if self.tm.linetarget.is_none() {
            slope = 0;
        }
        let (x, y, z) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z.wrapping_add(32 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, kind);
        let ss = self.mobjinfo[kind].seesound;
        if ss != 0 {
            self.start_sound_mobj(th, ss as usize);
        }
        let speed = self.mobjinfo[kind].speed;
        {
            let m = &mut self.mobjs[th];
            m.target = Some(source);
            m.angle = an;
            m.momx = fixed_mul(speed, cos_a(an));
            m.momy = fixed_mul(speed, sin_a(an));
            m.momz = fixed_mul(speed, slope);
        }
        self.check_missile_spawn(th);
    }
}

/// The angle of a map entry: degrees ÷ 45, cut toward zero, × 45°.
pub fn thing_angle(a: i16) -> Angle {
    ANG45.wrapping_mul(((a as i32) / 45) as u32)
}
