// Objects: creation, removal, states, movement (spec chapter 04).
use crate::data::sfx;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::maputl::*;
use crate::enemy::MELEERANGE;

pub const ONFLOORZ: Fixed = MININT;
pub const ONCEILINGZ: Fixed = MAXINT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const ITEMQUESIZE: usize = 128;

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }

    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    pub fn set_mobj_state(&mut self, id: MobjId, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[id as usize].state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.states[state as usize];
            {
                let m = &mut self.mobjs[id as usize];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != crate::data::Action::None {
                self.mobj_action(id, st.action);
            }
            state = st.next;
            if self.mobjs[id as usize].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal_error("P_SetMobjState: endless state chain");
            }
        }
        true
    }

    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, typ: i32) -> MobjId {
        let info = self.mobjinfo[typ as usize];
        let id = self.mobjs.len() as MobjId;
        let mut m = Mobj { typ, x, y, radius: info.radius, height: info.height, flags: info.flags, health: info.spawnhealth, ..Default::default() };
        if self.gameskill != SK_NIGHTMARE {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.rng.p_random() % 4;
        let st = self.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        self.mobjs.push(m);
        self.set_thing_position(id);
        let ss = self.mobjs[id as usize].subsector;
        let sec = self.level.subsectors[ss].sector;
        let (fh, ch) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[id as usize];
        m.floorz = fh;
        m.ceilingz = ch;
        if z == ONFLOORZ {
            m.z = m.floorz;
        } else if z == ONCEILINGZ {
            m.z = m.ceilingz.wrapping_sub(info.height);
        } else {
            m.z = z;
        }
        let t = self.add_thinker(Thinker::Mobj(id));
        self.mobjs[id as usize].thinker = t;
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        if self.mobjs[id as usize].removed {
            return;
        }
        let (flags, typ, sp) = {
            let m = &self.mobjs[id as usize];
            (m.flags, m.typ, m.spawnpoint)
        };
        if flags & MF_SPECIAL != 0 && flags & MF_DROPPED == 0 && typ != mt::INV && typ != mt::INS {
            self.itemrespawnque[self.iquehead] = sp;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & (ITEMQUESIZE - 1);
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
            }
        }
        self.unset_thing_position(id);
        self.stop_sound_mobj(id);
        let t = self.mobjs[id as usize].thinker;
        self.thinkers[t] = Thinker::Removed;
        self.mobjs[id as usize].removed = true;
    }

    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[id as usize].typ as usize].deathstate;
        self.set_mobj_state(id, ds);
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[id as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.mobjinfo[m.typ as usize].deathsound;
        if snd != 0 {
            self.start_sound_mobj(Some(id), snd);
        }
    }

    fn xy_movement(&mut self, id: MobjId) {
        let i = id as usize;
        if self.mobjs[i].momx == 0 && self.mobjs[i].momy == 0 {
            if self.mobjs[i].flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[i];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let ss = self.mobjinfo[m.typ as usize].spawnstate;
                self.set_mobj_state(id, ss);
            }
            return;
        }
        let player = self.mobjs[i].player;
        {
            let m = &mut self.mobjs[i];
            if m.momx > MAXMOVE {
                m.momx = MAXMOVE;
            } else if m.momx < -MAXMOVE {
                m.momx = -MAXMOVE;
            }
            if m.momy > MAXMOVE {
                m.momy = MAXMOVE;
            } else if m.momy < -MAXMOVE {
                m.momy = -MAXMOVE;
            }
        }
        let mut xmove = self.mobjs[i].momx;
        let mut ymove = self.mobjs[i].momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mobjs[i].x.wrapping_add(xmove / 2);
                ptryy = self.mobjs[i].y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[i].x.wrapping_add(xmove);
                ptryy = self.mobjs[i].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(id, ptryx, ptryy) {
                if self.mobjs[i].player.is_some() {
                    self.slide_move(id);
                } else if self.mobjs[i].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(b) = self.level.lines[cl].backsector {
                            if self.level.sectors[b].ceilingpic == self.gfx.skyflatnum {
                                self.remove_mobj(id);
                                return;
                            }
                        }
                    }
                    self.explode_missile(id);
                } else {
                    self.mobjs[i].momx = 0;
                    self.mobjs[i].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slow down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[i].momx = 0;
                self.mobjs[i].momy = 0;
                return;
            }
        }
        let m = &self.mobjs[i];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.level.subsectors[m.subsector].sector;
                if m.floorz != self.level.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let stopped = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let nocmd = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if stopped && nocmd {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let st = self.mobjs[pmo as usize].state;
                    if (S_PLAY_RUN1..S_PLAY_RUN1 + 4).contains(&st) {
                        self.set_mobj_state(pmo, S_PLAY);
                    }
                }
            }
            self.mobjs[i].momx = 0;
            self.mobjs[i].momy = 0;
        } else {
            let m = &mut self.mobjs[i];
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, id: MobjId) {
        let i = id as usize;
        if let Some(p) = self.mobjs[i].player {
            let m = &self.mobjs[i];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[i];
            m.z = m.z.wrapping_add(m.momz);
        }
        let (flags, target) = (self.mobjs[i].flags, self.mobjs[i].target);
        if flags & MF_FLOAT != 0 {
            if let Some(t) = target {
                if flags & MF_SKULLFLY == 0 && flags & MF_INFLOAT == 0 {
                    let (tx, ty, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y, self.mobjs[t as usize].z);
                    let m = &mut self.mobjs[i];
                    let dist = approx_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
                    let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        m.z = m.z.wrapping_sub(FLOATSPEED);
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        m.z = m.z.wrapping_add(FLOATSPEED);
                    }
                }
            }
        }
        let correct_bounce = self.gameversion >= EXE_ULTIMATE;
        if self.mobjs[i].z <= self.mobjs[i].floorz {
            if correct_bounce && self.mobjs[i].flags & MF_SKULLFLY != 0 {
                self.mobjs[i].momz = self.mobjs[i].momz.wrapping_neg();
            }
            if self.mobjs[i].momz < 0 {
                if let Some(p) = self.mobjs[i].player {
                    if self.mobjs[i].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[i].momz >> 3;
                        self.start_sound_mobj(Some(id), sfx::OOF);
                    }
                }
                self.mobjs[i].momz = 0;
            }
            self.mobjs[i].z = self.mobjs[i].floorz;
            if !correct_bounce && self.mobjs[i].flags & MF_SKULLFLY != 0 {
                self.mobjs[i].momz = self.mobjs[i].momz.wrapping_neg();
            }
            if self.mobjs[i].flags & MF_MISSILE != 0 && self.mobjs[i].flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
                return;
            }
        } else if self.mobjs[i].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[i];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        if self.mobjs[i].z.wrapping_add(self.mobjs[i].height) > self.mobjs[i].ceilingz {
            let m = &mut self.mobjs[i];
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

    fn nightmare_respawn(&mut self, id: MobjId) {
        let sp = self.mobjs[id as usize].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(id, x, y) {
            return;
        }
        let (mx, my, ss, typ) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.subsector, m.typ)
        };
        let fh = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(mx, my, fh, mt::TFOG);
        self.start_sound_mobj(Some(mo), sfx::TELEPT);
        let ss2 = point_in_subsector(&self.level, x, y);
        let fh2 = self.level.sectors[self.level.subsectors[ss2].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fh2, mt::TFOG);
        self.start_sound_mobj(Some(mo), sfx::TELEPT);
        let z = if self.mobjinfo[typ as usize].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, typ);
        let m = &mut self.mobjs[mo as usize];
        m.spawnpoint = sp;
        m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
        m.reactiontime = 18;
        self.remove_mobj(id);
    }

    pub fn mobj_thinker(&mut self, id: MobjId) {
        let i = id as usize;
        if self.mobjs[i].momx != 0 || self.mobjs[i].momy != 0 || self.mobjs[i].flags & MF_SKULLFLY != 0 {
            self.xy_movement(id);
            if self.mobjs[i].removed {
                return;
            }
        }
        if self.mobjs[i].z != self.mobjs[i].floorz || self.mobjs[i].momz != 0 {
            self.z_movement(id);
            if self.mobjs[i].removed {
                return;
            }
        }
        if self.mobjs[i].tics != -1 {
            self.mobjs[i].tics -= 1;
            if self.mobjs[i].tics == 0 {
                let next = self.states[self.mobjs[i].state as usize].next;
                self.set_mobj_state(id, next);
            }
        } else {
            if self.mobjs[i].flags & MF_COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[i].movecount += 1;
            if self.mobjs[i].movecount < 12 * 35 {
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
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = point_in_subsector(&self.level, x, y);
        let fh = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fh, mt::IFOG);
        self.start_sound_mobj(Some(mo), sfx::ITMBK);
        let i = match self.mobjinfo.iter().position(|m| m.doomednum == mt.typ as i32) {
            Some(i) => i as i32,
            None => fatal_error(&format!("P_RespawnSpecials: Failed to find mobj type with doomednum {}", mt.typ)),
        };
        let z = if self.mobjinfo[i as usize].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo as usize].spawnpoint = mt;
        self.mobjs[mo as usize].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
    }

    pub fn spawn_player(&mut self, mthing: MapThing) {
        let pn = (mthing.typ as i32 - 1) as usize;
        if pn >= 4 || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        {
            let m = &mut self.mobjs[mobj as usize];
            if mthing.typ > 1 {
                m.flags |= ((mthing.typ as i32) - 1) << MF_TRANSSHIFT;
            }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = self.players[pn].health;
        }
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
            for c in 0..6 {
                self.players[pn].cards[c] = true;
            }
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    pub fn spawn_map_thing(&mut self, mthing: MapThing) {
        if mthing.typ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mthing);
            }
            return;
        }
        if mthing.typ <= 0 {
            return;
        }
        if mthing.typ <= 4 {
            self.playerstarts[(mthing.typ - 1) as usize] = mthing;
            self.playerstart_seen[(mthing.typ - 1) as usize] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mthing);
            }
            return;
        }
        if !self.netgame && (mthing.options & 16) != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == 0 {
            1
        } else if self.gameskill == SK_NIGHTMARE {
            4
        } else {
            1i32.wrapping_shl(((self.gameskill - 1) as u32) & 31)
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        let i = match self.mobjinfo.iter().position(|m| m.doomednum == mthing.typ as i32) {
            Some(i) => i as i32,
            None => fatal_error(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.typ, mthing.x, mthing.y)),
        };
        let info = self.mobjinfo[i as usize];
        if self.deathmatch != 0 && info.flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::SKULL || info.flags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if info.flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mobjs[mobj as usize].spawnpoint = mthing;
        if self.mobjs[mobj as usize].tics > 0 {
            let r = self.rng.p_random();
            let m = &mut self.mobjs[mobj as usize];
            m.tics = 1 + (r % m.tics);
        }
        let flags = self.mobjs[mobj as usize].flags;
        if flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        let m = &mut self.mobjs[mobj as usize];
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, mt::PUFF);
        self.mobjs[th as usize].momz = FRACUNIT;
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, S_PUFF3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.mobjs[th as usize].momz = FRACUNIT * 2;
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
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
        let r = self.rng.p_random() & 3;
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

    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, typ: i32) -> MobjId {
        let (sx, sy, sz) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), typ);
        let info = self.mobjinfo[typ as usize];
        if info.seesound != 0 {
            self.start_sound_mobj(Some(th), info.seesound);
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
        if dflags & MF_SHADOW != 0 {
            let a = self.rng.p_random();
            let b = self.rng.p_random();
            an = an.wrapping_add(((a - b) << 20) as u32);
        }
        let speed = info.speed;
        let m = &mut self.mobjs[th as usize];
        m.angle = an;
        let a = (an >> ANGLETOFINESHIFT) as usize;
        m.momx = fixed_mul(speed, finecosine(a));
        m.momy = fixed_mul(speed, finesine(a));
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: MobjId, typ: i32) {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let (x, y, z) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z.wrapping_add(4 * 8 * FRACUNIT))
        };
        let th = self.spawn_mobj(x, y, z, typ);
        let info = self.mobjinfo[typ as usize];
        if info.seesound != 0 {
            self.start_sound_mobj(Some(th), info.seesound);
        }
        let m = &mut self.mobjs[th as usize];
        m.target = Some(source);
        m.angle = an;
        let a = (an >> ANGLETOFINESHIFT) as usize;
        m.momx = fixed_mul(info.speed, finecosine(a));
        m.momy = fixed_mul(info.speed, finesine(a));
        m.momz = fixed_mul(info.speed, slope);
        self.check_missile_spawn(th);
    }
}
