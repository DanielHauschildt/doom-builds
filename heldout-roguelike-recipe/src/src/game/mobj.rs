//! Creating, removing, animating and moving objects (chapter 04).
use super::types::*;
use super::Game;
use crate::data::*;
use crate::fixed::*;
use crate::level::*;

pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 23;

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }

    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }

    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.defs.mobjinfo[type_];
        let reactiontime = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % 4;
        let st = self.defs.states[info.spawnstate as usize];
        let id = self.mobjs.len() as MobjId;
        let thinker = self.thinkers.len();
        self.mobjs.push(Mobj {
            x,
            y,
            z: 0,
            snext: NOMOBJ,
            sprev: NOMOBJ,
            bnext: NOMOBJ,
            bprev: NOMOBJ,
            angle: 0,
            sprite: st.sprite,
            frame: st.frame,
            subsector: 0,
            floorz: 0,
            ceilingz: 0,
            radius: info.radius,
            height: info.height,
            momx: 0,
            momy: 0,
            momz: 0,
            type_,
            tics: st.tics,
            state: info.spawnstate,
            flags: info.flags,
            health: info.spawnhealth,
            movedir: 0,
            movecount: 0,
            target: NOMOBJ,
            reactiontime,
            threshold: 0,
            player: None,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: NOMOBJ,
            removed: false,
            thinker,
            blockcell: -1,
        });
        self.thinkers.push(Thinker::Mobj(id));
        self.set_thing_position(id);
        let sec = self.level.subsectors[self.mobjs[id as usize].subsector].sector;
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
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        let m = &self.mobjs[id as usize];
        if m.removed {
            return;
        }
        if m.flags & MF_PICKUP != 0 && m.flags & MF_DROPPED == 0 && m.type_ != MT_INVULNERABILITY && m.type_ != MT_PARTIAL_INVISIBILITY {
            let sp = m.spawnpoint;
            self.itemrespawnque[self.iquehead] = sp;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.unset_thing_position(id);
        self.stop_sound(SoundOrigin::Mobj(id));
        let t = self.mobjs[id as usize].thinker;
        self.mobjs[id as usize].removed = true;
        self.thinkers[t] = Thinker::Removed;
    }

    pub fn cell_index(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let bx = x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
        let by = y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
        if bx >= 0 && by >= 0 && bx < self.level.bmapwidth && by < self.level.bmapheight {
            let idx = (by * self.level.bmapwidth + bx) as usize;
            if idx < self.level.blocklinks.len() {
                return Some(idx);
            }
        }
        None
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mobjs[id as usize].clone();
        if m.flags & MF_NOT_IN_SECTOR_LIST == 0 {
            if m.snext != NOMOBJ {
                self.mobjs[m.snext as usize].sprev = m.sprev;
            }
            if m.sprev != NOMOBJ {
                self.mobjs[m.sprev as usize].snext = m.snext;
            } else {
                let sec = self.level.subsectors[m.subsector].sector;
                self.level.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOT_IN_BLOCKMAP == 0 {
            if m.bnext != NOMOBJ {
                self.mobjs[m.bnext as usize].bprev = m.bprev;
            }
            if m.bprev != NOMOBJ {
                self.mobjs[m.bprev as usize].bnext = m.bnext;
            } else if let Some(idx) = self.cell_index(m.x, m.y) {
                self.level.blocklinks[idx] = m.bnext;
            }
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.flags)
        };
        let ss = self.level.point_in_subsector(x, y);
        self.mobjs[id as usize].subsector = ss;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let sec = self.level.subsectors[ss].sector;
            let head = self.level.sectors[sec].thinglist;
            {
                let m = &mut self.mobjs[id as usize];
                m.sprev = NOMOBJ;
                m.snext = head;
            }
            if head != NOMOBJ {
                self.mobjs[head as usize].sprev = id;
            }
            self.level.sectors[sec].thinglist = id;
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            if let Some(idx) = self.cell_index(x, y) {
                let head = self.level.blocklinks[idx];
                {
                    let m = &mut self.mobjs[id as usize];
                    m.bprev = NOMOBJ;
                    m.bnext = head;
                }
                if head != NOMOBJ {
                    self.mobjs[head as usize].bprev = id;
                }
                self.level.blocklinks[idx] = id;
            } else {
                let m = &mut self.mobjs[id as usize];
                m.bnext = NOMOBJ;
                m.bprev = NOMOBJ;
            }
        }
    }

    /// Enters a state (chapter 04 §2). Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[id as usize].state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.defs.states[state as usize];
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
                crate::fatal("endless chain of states of duration 0");
            }
        }
        true
    }

    pub fn mobj_thinker(&mut self, id: MobjId) {
        let (momx, momy, flags) = {
            let m = &self.mobjs[id as usize];
            (m.momx, m.momy, m.flags)
        };
        if momx != 0 || momy != 0 || flags & MF_CHARGING != 0 {
            self.xy_movement(id);
            if self.mobjs[id as usize].removed {
                return;
            }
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
        let tics = self.mobjs[id as usize].tics;
        if tics != -1 {
            let m = &mut self.mobjs[id as usize];
            m.tics -= 1;
            if m.tics == 0 {
                let next = self.defs.states[m.state as usize].next;
                self.set_mobj_state(id, next);
            }
        } else {
            if self.mobjs[id as usize].flags & MF_COUNTS_AS_KILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[id as usize].movecount += 1;
            if self.mobjs[id as usize].movecount < 12 * 35 {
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

    fn nightmare_respawn(&mut self, id: MobjId) {
        let sp = self.mobjs[id as usize].spawnpoint;
        let x = (sp.x as i32) << 16;
        let y = (sp.y as i32) << 16;
        if !self.check_position(id, x, y) {
            return;
        }
        let (ox, oy, osub) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.subsector)
        };
        let sec = self.level.subsectors[osub].sector;
        let fz = self.level.sectors[sec].floorheight;
        let fog = self.spawn_mobj(ox, oy, fz, MT_TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
        let ss = self.level.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        let fz = self.level.sectors[sec].floorheight;
        let fog = self.spawn_mobj(x, y, fz, MT_TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
        let t = self.mobjs[id as usize].type_;
        let z = if self.defs.mobjinfo[t].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, t);
        let m = &mut self.mobjs[mo as usize];
        m.spawnpoint = sp;
        m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
        m.reactiontime = 18;
        self.remove_mobj(id);
    }

    pub fn xy_movement(&mut self, id: MobjId) {
        let (momx, momy, flags) = {
            let m = &self.mobjs[id as usize];
            (m.momx, m.momy, m.flags)
        };
        if momx == 0 && momy == 0 {
            if flags & MF_CHARGING != 0 {
                let spawn = self.defs.mobjinfo[self.mobjs[id as usize].type_].spawnstate;
                let m = &mut self.mobjs[id as usize];
                m.flags &= !MF_CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                self.set_mobj_state(id, spawn);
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
            let (x, y) = (self.mobjs[id as usize].x, self.mobjs[id as usize].y);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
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
                if player.is_some() {
                    self.slide_move(id);
                } else if self.mobjs[id as usize].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.level.lines[cl].backsector {
                            if self.level.sectors[bs].ceilingpic == self.gfx.skyflatnum {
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
            if self.mobjs[id as usize].removed {
                return;
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slowing down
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
                let sec = self.level.subsectors[m.subsector].sector;
                if m.floorz != self.level.sectors[sec].floorheight {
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
                let pmo = self.players[p].mo;
                if pmo != NOMOBJ {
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

    pub fn z_movement(&mut self, id: MobjId) {
        let player = self.mobjs[id as usize].player;
        if let Some(p) = player {
            let (z, floorz) = (self.mobjs[id as usize].z, self.mobjs[id as usize].floorz);
            if z < floorz {
                let pl = &mut self.players[p];
                pl.viewheight -= floorz - z;
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[id as usize];
            m.z = m.z.wrapping_add(m.momz);
        }
        let (flags, target) = (self.mobjs[id as usize].flags, self.mobjs[id as usize].target);
        if flags & MF_FLOATS != 0 && target != NOMOBJ && flags & (MF_CHARGING | MF_ADJUSTING_HEIGHT) == 0 {
            let (tx, ty, tz) = {
                let t = &self.mobjs[target as usize];
                (t.x, t.y, t.z)
            };
            let m = &mut self.mobjs[id as usize];
            let dist = approx_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
            let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
            if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                m.z -= FLOATSPEED;
            } else if delta > 0 && dist < delta.wrapping_mul(3) {
                m.z += FLOATSPEED;
            }
        }
        let ultimate = self.version >= 8;
        let m = &self.mobjs[id as usize];
        if m.z <= m.floorz {
            if ultimate && m.flags & MF_CHARGING != 0 {
                let m = &mut self.mobjs[id as usize];
                m.momz = m.momz.wrapping_neg();
            }
            if self.mobjs[id as usize].momz < 0 {
                let momz = self.mobjs[id as usize].momz;
                if let Some(p) = player {
                    if momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = momz >> 3;
                        self.start_sound(SoundOrigin::Mobj(id), SFX_OOF);
                    }
                }
                self.mobjs[id as usize].momz = 0;
            }
            let m = &mut self.mobjs[id as usize];
            m.z = m.floorz;
            if !ultimate && m.flags & MF_CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NO_GRAVITY == 0 {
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
            if m.flags & MF_CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(id);
            }
        }
    }

    fn shorten_tics(&mut self, id: MobjId) {
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[id as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = &mut self.mobjs[id as usize];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let t = self.mobjs[id as usize].type_;
        let ds = self.defs.mobjinfo[t].deathstate;
        self.set_mobj_state(id, ds);
        self.shorten_tics(id);
        self.mobjs[id as usize].flags &= !MF_MISSILE;
        let snd = self.defs.mobjinfo[t].deathsound;
        if snd != 0 {
            self.start_sound(SoundOrigin::Mobj(id), snd);
        }
    }

    pub fn check_missile_spawn(&mut self, id: MobjId) {
        self.shorten_tics(id);
        let (x, y) = {
            let m = &mut self.mobjs[id as usize];
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
            (m.x, m.y)
        };
        if !self.try_move(id, x, y) {
            self.explode_missile(id);
        }
    }

    pub fn spawn_missile(&mut self, source: MobjId, dest: MobjId, type_: usize) -> MobjId {
        let (sx, sy, sz) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), type_);
        let seesound = self.defs.mobjinfo[type_].seesound;
        if seesound != 0 {
            self.start_sound(SoundOrigin::Mobj(th), seesound);
        }
        self.mobjs[th as usize].target = source;
        let (dx, dy, dz, dflags) = if dest == NOMOBJ {
            (0, 0, 0, 0)
        } else {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.flags)
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 {
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let speed = self.defs.mobjinfo[type_].speed;
        {
            let t = &mut self.mobjs[th as usize];
            t.angle = an;
            t.momx = fixed_mul(speed, cos_ang(an));
            t.momy = fixed_mul(speed, sin_ang(an));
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

    pub fn spawn_player_missile(&mut self, source: MobjId, type_: usize) {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NOMOBJ {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NOMOBJ {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget == NOMOBJ {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let (x, y, z) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z.wrapping_add(4 * 8 * FRACUNIT))
        };
        let th = self.spawn_mobj(x, y, z, type_);
        let seesound = self.defs.mobjinfo[type_].seesound;
        if seesound != 0 {
            self.start_sound(SoundOrigin::Mobj(th), seesound);
        }
        let speed = self.defs.mobjinfo[type_].speed;
        {
            let t = &mut self.mobjs[th as usize];
            t.target = source;
            t.angle = an;
            t.momx = fixed_mul(speed, cos_ang(an));
            t.momy = fixed_mul(speed, sin_ang(an));
            t.momz = fixed_mul(speed, slope);
        }
        self.check_missile_spawn(th);
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BULLET_PUFF);
        self.mobjs[th as usize].momz = FRACUNIT;
        self.shorten_tics(th);
        if self.attackrange == 64 * FRACUNIT {
            self.set_mobj_state(th, 95);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th as usize].momz = FRACUNIT * 2;
        self.shorten_tics(th);
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, 91);
        } else if damage < 9 {
            self.set_mobj_state(th, 92);
        }
    }

    // ---------- map things ----------

    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        let t = mt.type_ as i32;
        if t == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mt);
            }
            return;
        }
        if t <= 0 {
            return;
        }
        if t <= 4 {
            let p = (t - 1) as usize;
            self.playerstarts[p] = Some(mt);
            if self.deathmatch == 0 {
                self.spawn_player(mt);
            }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == -1 {
            // bit 30 of the sign-extended value
            1 << 30
        } else if self.gameskill == 0 || self.gameskill == 1 {
            1
        } else if self.gameskill == 2 {
            2
        } else {
            4
        };
        if (mt.options as i32) & bit == 0 {
            return;
        }
        let mut num = t;
        // Roguelike shuffle (variant §2.2)
        if self.variant {
            if let Some(newnum) = self.shuffle_thing(num) {
                num = newnum;
            }
        }
        let Some(i) = self.defs.mobjinfo.iter().position(|m| m.doomednum == num) else {
            crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", num, mt.x, mt.y));
        };
        if self.deathmatch != 0 && self.defs.mobjinfo[i].flags & MF_NOT_IN_DEATHMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_LOST_SOUL || self.defs.mobjinfo[i].flags & MF_COUNTS_AS_KILL != 0) {
            return;
        }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let z = if self.defs.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        let mut entry = mt;
        entry.type_ = num as i16;
        self.mobjs[mobj as usize].spawnpoint = entry;
        if self.mobjs[mobj as usize].tics > 0 {
            let r = self.p_random();
            let m = &mut self.mobjs[mobj as usize];
            m.tics = 1 + (r % m.tics);
        }
        let flags = self.mobjs[mobj as usize].flags;
        if flags & MF_COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if flags & MF_COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        let m = &mut self.mobjs[mobj as usize];
        m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    pub fn player_reborn(&mut self, p: usize) {
        let pl = &self.players[p];
        let frags = pl.frags;
        let (k, i, s) = (pl.killcount, pl.itemcount, pl.secretcount);
        let mut np = Player::new();
        np.frags = frags;
        np.killcount = k;
        np.itemcount = i;
        np.secretcount = s;
        np.usedown = true;
        np.attackdown = true;
        np.playerstate = PlayerState::Live;
        np.health = self.initial_health;
        np.readyweapon = WP_PISTOL;
        np.pendingweapon = WP_PISTOL;
        np.weaponowned[WP_FIST] = true;
        np.weaponowned[WP_PISTOL] = true;
        np.ammo[AM_CLIP] = self.initial_bullets;
        np.maxammo = [200, 50, 300, 50];
        // keep psprite durations and positions (chapter 07 §1.3)
        np.psprites = self.players[p].psprites;
        self.players[p] = np;
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        let p = (mt.type_ - 1) as usize;
        if p > 3 || !self.playeringame[p] {
            return;
        }
        if self.players[p].playerstate == PlayerState::Reborn {
            self.player_reborn(p);
        }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        {
            let health = self.players[p].health;
            let m = &mut self.mobjs[mobj as usize];
            if p > 0 {
                m.flags |= (p as i32) << 26;
            }
            m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
            m.player = Some(p);
            m.health = health;
        }
        {
            let pl = &mut self.players[p];
            pl.mo = mobj;
            pl.playerstate = PlayerState::Live;
            pl.refire = 0;
            pl.message = None;
            pl.damagecount = 0;
            pl.bonuscount = 0;
            pl.extralight = 0;
            pl.fixedcolormap = 0;
            pl.viewheight = VIEWHEIGHT;
        }
        self.setup_psprites(p);
        if self.deathmatch != 0 {
            self.players[p].cards = [true; 6];
        }
        if p == self.consoleplayer {
            self.ui_player_spawned();
        }
    }
}
