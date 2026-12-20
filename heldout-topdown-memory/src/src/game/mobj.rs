//! Objects: spawning, removing, states, movement (p_mobj).

use super::*;

pub const ITEMQUESIZE: usize = 128;

impl Game {
    pub fn add_thinker(&mut self, t: Thinker) -> ThinkerId {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    pub fn remove_thinker(&mut self, id: ThinkerId) {
        self.thinkers[id] = Thinker::Removed;
    }

    /// P_SpawnMobj
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, kind: usize) -> MobjId {
        let info = self.info.mobjinfo[kind];
        let st = self.info.states[info.spawnstate];
        let reactiontime = if self.gameskill != Skill::Nightmare { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % MAXPLAYERS as i32;
        let id = self.mobjs.len() as MobjId;
        self.mobjs.push(Mobj {
            x,
            y,
            z: 0,
            angle: 0,
            sprite: st.sprite,
            frame: st.frame,
            bnext: None,
            bprev: None,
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
            in_blocks: false,
            thinker: 0,
        });
        self.set_thing_position(id);
        let sec = self.sector_of(id);
        let (fl, ce) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
        let m = self.mo_mut(id);
        m.floorz = fl;
        m.ceilingz = ce;
        m.z = if z == ONFLOORZ {
            fl
        } else if z == ONCEILINGZ {
            ce - info.height
        } else {
            z
        };
        let t = self.add_thinker(Thinker::Mobj(id));
        self.mo_mut(id).thinker = t;
        id
    }

    /// P_RemoveMobj
    pub fn remove_mobj(&mut self, id: MobjId) {
        let m = self.mo(id);
        if m.removed {
            return;
        }
        if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.kind != MT_INV && m.kind != MT_INS {
            let sp = m.spawnpoint;
            self.itemrespawnque.push((sp, self.leveltime));
            if self.itemrespawnque.len() > ITEMQUESIZE - 1 {
                self.itemrespawnque.remove(0);
            }
        }
        self.unset_thing_position(id);
        self.sounds.push(SoundEvent::Stop { origin: SoundOrigin::Mobj(id) });
        let t = self.mo(id).thinker;
        self.remove_thinker(t);
        self.mo_mut(id).removed = true;
    }

    /// P_SetMobjState. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, mut state: usize) -> bool {
        loop {
            if state == S_NULL {
                self.mo_mut(id).state = S_NULL;
                self.remove_mobj(id);
                return false;
            }
            let st = self.info.states[state];
            {
                let m = self.mo_mut(id);
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(st.action, id);
            }
            state = st.nextstate;
            if self.mo(id).tics != 0 {
                break;
            }
        }
        true
    }

    /// P_ExplodeMissile
    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = self.mo_mut(id);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let kind = self.mo(id).kind;
        let ds = self.info.mobjinfo[kind].deathstate;
        self.set_mobj_state(id, ds);
        let r = self.p_random() & 3;
        let m = self.mo_mut(id);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.info.mobjinfo[kind].deathsound;
        if snd != 0 {
            self.mobj_sound(id, snd);
        }
    }

    /// P_XYMovement
    pub fn xy_movement(&mut self, mo: MobjId) {
        if self.mo(mo).momx == 0 && self.mo(mo).momy == 0 {
            if self.mo(mo).flags & MF_SKULLFLY != 0 {
                let ss = self.info.mobjinfo[self.mo(mo).kind].spawnstate;
                let m = self.mo_mut(mo);
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                self.set_mobj_state(mo, ss);
            }
            return;
        }
        let player = self.mo(mo).player;
        {
            let m = self.mo_mut(mo);
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mo(mo).momx;
        let mut ymove = self.mo(mo).momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mo(mo).x + xmove / 2;
                ptryy = self.mo(mo).y + ymove / 2;
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mo(mo).x + xmove;
                ptryy = self.mo(mo).y + ymove;
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mo(mo).player.is_some() {
                    self.slide_move(mo);
                } else if self.mo(mo).flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.level.lines[cl].backsector {
                            if self.level.sectors[bs].ceilingpic == self.skyflatnum {
                                self.remove_mobj(mo);
                                return;
                            }
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    let m = self.mo_mut(mo);
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let m = self.mo_mut(mo);
                m.momx = 0;
                m.momy = 0;
                return;
            }
        }
        let m = self.mo(mo);
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.sector_of(mo);
                if m.floorz != self.level.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let still_cmd = match player {
            Some(p) => self.players[p].cmd.north == 0 && self.players[p].cmd.east == 0,
            None => true,
        };
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && still_cmd {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let st = self.mo(pmo).state;
                    if st >= S_PLAY_RUN1 && st < S_PLAY_RUN1 + 4 {
                        self.set_mobj_state(pmo, S_PLAY);
                    }
                }
            }
            let m = self.mo_mut(mo);
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = self.mo_mut(mo);
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    /// P_ZMovement
    pub fn z_movement(&mut self, mo: MobjId) {
        let m = self.mo(mo).clone();
        if let Some(p) = m.player {
            if m.z < m.floorz {
                let pl = &mut self.players[p];
                pl.viewheight -= m.floorz - m.z;
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        self.mo_mut(mo).z += m.momz;
        if m.flags & MF_FLOAT != 0 {
            if let Some(t) = m.target {
                if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                    let tm = self.mo(t);
                    let dist = aprox_distance(m.x - tm.x, m.y - tm.y);
                    let delta = (tm.z + (m.height >> 1)) - self.mo(mo).z;
                    if delta < 0 && dist < -(delta.wrapping_mul(3)) {
                        self.mo_mut(mo).z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mo_mut(mo).z += FLOATSPEED;
                    }
                }
            }
        }
        if self.mo(mo).z <= self.mo(mo).floorz {
            if self.mo(mo).flags & MF_SKULLFLY != 0 {
                let mm = self.mo_mut(mo);
                mm.momz = -mm.momz;
            }
            if self.mo(mo).momz < 0 {
                if let Some(p) = m.player {
                    if self.mo(mo).momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mo(mo).momz >> 3;
                        self.mobj_sound(mo, SFX_OOF);
                    }
                }
                self.mo_mut(mo).momz = 0;
            }
            let mm = self.mo_mut(mo);
            mm.z = mm.floorz;
            if mm.flags & MF_MISSILE != 0 && mm.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mo(mo).flags & MF_NOGRAVITY == 0 {
            let mm = self.mo_mut(mo);
            if mm.momz == 0 {
                mm.momz = -GRAVITY * 2;
            } else {
                mm.momz -= GRAVITY;
            }
        }
        let mm = self.mo_mut(mo);
        if mm.z + mm.height > mm.ceilingz {
            if mm.momz > 0 {
                mm.momz = 0;
            }
            mm.z = mm.ceilingz - mm.height;
            if mm.flags & MF_SKULLFLY != 0 {
                mm.momz = -mm.momz;
            }
            if mm.flags & MF_MISSILE != 0 && mm.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
            }
        }
    }

    /// P_NightmareRespawn
    pub fn nightmare_respawn(&mut self, mobj: MobjId) {
        let sp = self.mo(mobj).spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mobj, x, y) {
            return;
        }
        let (mx, my) = (self.mo(mobj).x, self.mo(mobj).y);
        let fh = self.level.sectors[self.sector_of(mobj)].floorheight;
        let mo = self.spawn_mobj(mx, my, fh, MT_TFOG);
        self.mobj_sound(mo, SFX_TELEPT);
        let ss = self.level.point_in_subsector(x, y);
        let fh = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fh, MT_TFOG);
        self.mobj_sound(mo, SFX_TELEPT);
        let kind = self.mo(mobj).kind;
        let z = if self.info.mobjinfo[kind].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, kind);
        let m = self.mo_mut(mo);
        m.spawnpoint = sp;
        m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
        m.reactiontime = 18;
        self.remove_mobj(mobj);
    }

    /// P_MobjThinker
    pub fn mobj_thinker(&mut self, mo: MobjId) {
        let m = self.mo(mo);
        if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
            self.xy_movement(mo);
            if self.mo(mo).removed {
                return;
            }
        }
        let m = self.mo(mo);
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(mo);
            if self.mo(mo).removed {
                return;
            }
        }
        let m = self.mo(mo);
        if m.tics != -1 {
            let mm = self.mo_mut(mo);
            mm.tics -= 1;
            if mm.tics == 0 {
                let st = mm.state;
                let next = self.info.states[st].nextstate;
                self.set_mobj_state(mo, next);
            }
        } else {
            if m.flags & MF_COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mo_mut(mo).movecount += 1;
            if self.mo(mo).movecount < 12 * TICRATE {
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

    /// P_RespawnSpecials
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(mthing, time)) = self.itemrespawnque.first() else { return };
        if self.leveltime - time < 30 * TICRATE {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let ss = self.level.point_in_subsector(x, y);
        let fh = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fh, MT_IFOG);
        self.mobj_sound(mo, SFX_ITMBK);
        if let Some(i) = self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.kind as i32) {
            let z = if self.info.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
            let mo = self.spawn_mobj(x, y, z, i);
            let m = self.mo_mut(mo);
            m.spawnpoint = mthing;
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        }
        self.itemrespawnque.remove(0);
    }

    /// P_SpawnPuff
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, mut z: Fixed) {
        let a = self.p_random();
        let b = self.p_random();
        z += (a - b) << 10;
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mo_mut(th).momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = self.mo_mut(th);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, S_PUFF3);
        }
    }

    /// P_SpawnBlood
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, mut z: Fixed, damage: i32) {
        let a = self.p_random();
        let b = self.p_random();
        z += (a - b) << 10;
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mo_mut(th).momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        let m = self.mo_mut(th);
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

    /// P_CheckMissileSpawn
    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.p_random() & 3;
        let m = self.mo_mut(th);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.x += m.momx >> 1;
        m.y += m.momy >> 1;
        m.z += m.momz >> 1;
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// P_SpawnMissile
    pub fn spawn_missile(&mut self, source: MobjId, dest: MobjId, kind: usize) -> MobjId {
        let s = self.mo(source).clone();
        let th = self.spawn_mobj(s.x, s.y, s.z + 4 * 8 * FRACUNIT, kind);
        let info = self.info.mobjinfo[kind];
        if info.seesound != 0 {
            self.mobj_sound(th, info.seesound);
        }
        self.mo_mut(th).target = Some(source);
        let d = self.mo(dest).clone();
        let mut an = point_to_angle2(s.x, s.y, d.x, d.y);
        if d.flags & MF_SHADOW != 0 {
            let a = self.p_random();
            let b = self.p_random();
            an = an.wrapping_add(((a - b) << 20) as u32);
        }
        let mut dist = aprox_distance(d.x - s.x, d.y - s.y);
        dist /= info.speed;
        if dist < 1 {
            dist = 1;
        }
        let m = self.mo_mut(th);
        m.angle = an;
        m.momx = fixed_mul(info.speed, finecosine(fine(an)));
        m.momy = fixed_mul(info.speed, finesine(fine(an)));
        m.momz = (d.z - s.z) / dist;
        self.check_missile_spawn(th);
        th
    }

    /// P_SpawnPlayerMissile: in this variant aims once, straight along the body's angle.
    pub fn spawn_player_missile(&mut self, source: MobjId, kind: usize) {
        let an = self.mo(source).angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            slope = 0;
        }
        let s = self.mo(source).clone();
        let th = self.spawn_mobj(s.x, s.y, s.z + 4 * 8 * FRACUNIT, kind);
        let info = self.info.mobjinfo[kind];
        if info.seesound != 0 {
            self.mobj_sound(th, info.seesound);
        }
        let m = self.mo_mut(th);
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(info.speed, finecosine(fine(an)));
        m.momy = fixed_mul(info.speed, finesine(fine(an)));
        m.momz = fixed_mul(info.speed, slope);
        self.check_missile_spawn(th);
    }
}
