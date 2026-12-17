//! Objects: creation, removal, states, movement, map things (chapter 04).
use super::map::sfx;
use super::world::*;
use crate::data::Action;
use crate::fixed::*;
use crate::info::*;
use crate::level::*;

impl World {
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, ty: usize) -> MobjId {
        let info = self.info.mobjinfo[ty];
        let id = self.mobjs.len() as MobjId;
        let lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.info.states[info.spawnstate as usize];
        let mut m = Mobj {
            ty,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            lastlook,
            state: info.spawnstate,
            tics: st.tics,
            sprite: st.sprite,
            frame: st.frame,
            movedir: 0,
            ..Default::default()
        };
        if self.gameskill != 4 {
            m.reactiontime = info.reactiontime;
        }
        self.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.mobj_sector(id);
        let (fh, ch) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
        let m = self.mom(id);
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
        let m = self.mo(id).clone();
        if m.removed {
            return;
        }
        if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.ty != 56 && m.ty != 58 {
            self.itemrespawnque.push_back((m.spawnpoint, self.leveltime));
            if self.itemrespawnque.len() > 127 {
                self.itemrespawnque.pop_front();
            }
        }
        self.unset_thing_position(id);
        self.sounds.push(SoundEvent::Stop(SoundOrigin::Mobj(id)));
        self.mom(id).removed = true;
    }

    /// P_SetMobjState: returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mom(id).state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.info.states[state as usize];
            {
                let m = self.mom(id);
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.call_mobj_action(id, st.action);
            }
            state = st.next;
            if self.mo(id).tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("P_SetMobjState: endless state cycle");
            }
        }
        true
    }

    pub fn explode_missile(&mut self, id: MobjId) {
        {
            let m = self.mom(id);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ty = self.mo(id).ty;
        let ds = self.info.mobjinfo[ty].deathstate;
        self.set_mobj_state(id, ds);
        let r = self.p_random() & 3;
        let m = self.mom(id);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let ds = self.info.mobjinfo[ty].deathsound;
        if ds != 0 {
            self.start_sound(SoundOrigin::Mobj(id), ds);
        }
    }

    fn xy_movement(&mut self, mo: MobjId) {
        let m = self.mo(mo).clone();
        if m.momx == 0 && m.momy == 0 {
            if m.flags & MF_SKULLFLY != 0 {
                let mm = self.mom(mo);
                mm.flags &= !MF_SKULLFLY;
                mm.momx = 0;
                mm.momy = 0;
                mm.momz = 0;
                let ss = self.info.mobjinfo[m.ty].spawnstate;
                self.set_mobj_state(mo, ss);
            }
            return;
        }
        let player = m.player;
        {
            let mm = self.mom(mo);
            mm.momx = mm.momx.clamp(-MAXMOVE, MAXMOVE);
            mm.momy = mm.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mo(mo).momx;
        let mut ymove = self.mo(mo).momy;
        loop {
            let (ptryx, ptryy);
            let (x, y) = (self.mo(mo).x, self.mo(mo).y);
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
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mo(mo).player.is_some() {
                    self.slide_move(mo);
                } else if self.mo(mo).flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(b) = self.level.lines[cl].backsector {
                            if self.level.sectors[b].ceilingpic == self.skyflatnum {
                                self.remove_mobj(mo);
                                return;
                            }
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    let mm = self.mom(mo);
                    mm.momx = 0;
                    mm.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        let m = self.mo(mo).clone();
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let mm = self.mom(mo);
                mm.momx = 0;
                mm.momy = 0;
                return;
            }
        }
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
        let cmd_still = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && cmd_still {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let st = self.mo(pmo).state;
                    if ((st - S_PLAY_RUN1) as u32) < 4 {
                        self.set_mobj_state(pmo, S_PLAY);
                    }
                }
            }
            let mm = self.mom(mo);
            mm.momx = 0;
            mm.momy = 0;
        } else {
            let mm = self.mom(mo);
            mm.momx = fixed_mul(mm.momx, FRICTION);
            mm.momy = fixed_mul(mm.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, mo: MobjId) {
        let m = self.mo(mo).clone();
        if let Some(p) = m.player {
            if m.z < m.floorz {
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(m.floorz.wrapping_sub(m.z));
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        self.mom(mo).z = m.z.wrapping_add(m.momz);
        let m = self.mo(mo).clone();
        if m.flags & MF_FLOAT != 0 {
            if let Some(t) = m.target {
                if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                    let tg = self.mo(t);
                    let dist = approx_distance(m.x.wrapping_sub(tg.x), m.y.wrapping_sub(tg.y));
                    let delta = tg.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        self.mom(mo).z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mom(mo).z += FLOATSPEED;
                    }
                }
            }
        }
        let ultimate = self.is_ultimate_or_later();
        let m = self.mo(mo).clone();
        if m.z <= m.floorz {
            if ultimate && m.flags & MF_SKULLFLY != 0 {
                self.mom(mo).momz = -self.mo(mo).momz;
            }
            if self.mo(mo).momz < 0 {
                if let Some(p) = m.player {
                    if self.mo(mo).momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mo(mo).momz >> 3;
                        self.start_sound(SoundOrigin::Mobj(mo), sfx::OOF);
                    }
                }
                self.mom(mo).momz = 0;
            }
            self.mom(mo).z = m.floorz;
            if !ultimate && m.flags & MF_SKULLFLY != 0 {
                self.mom(mo).momz = -self.mo(mo).momz;
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            let mm = self.mom(mo);
            if mm.momz == 0 {
                mm.momz = -GRAVITY * 2;
            } else {
                mm.momz -= GRAVITY;
            }
        }
        let m = self.mo(mo).clone();
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let mm = self.mom(mo);
            if mm.momz > 0 {
                mm.momz = 0;
            }
            mm.z = mm.ceilingz.wrapping_sub(mm.height);
            if mm.flags & MF_SKULLFLY != 0 {
                mm.momz = -mm.momz;
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mobj: MobjId) {
        let m = self.mo(mobj).clone();
        let x = (m.spawnpoint.x as i32) << FRACBITS;
        let y = (m.spawnpoint.y as i32) << FRACBITS;
        if !self.check_position(mobj, x, y) {
            return;
        }
        let sec = self.sector_at(m.x, m.y);
        let fh = self.level.sectors[sec].floorheight;
        let f = self.spawn_mobj(m.x, m.y, fh, mt::TFOG);
        self.start_sound(SoundOrigin::Mobj(f), sfx::TELEPT);
        let sec = self.sector_at(x, y);
        let fh = self.level.sectors[sec].floorheight;
        let f = self.spawn_mobj(x, y, fh, mt::TFOG);
        self.start_sound(SoundOrigin::Mobj(f), sfx::TELEPT);
        let z = if self.info.mobjinfo[m.ty].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, m.ty);
        let nm = self.mom(mo);
        nm.spawnpoint = m.spawnpoint;
        nm.angle = ANG45.wrapping_mul((m.spawnpoint.angle as i32 / 45) as u32);
        if m.spawnpoint.options & 8 != 0 {
            nm.flags |= MF_AMBUSH;
        }
        nm.reactiontime = 18;
        self.remove_mobj(mobj);
    }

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
        let m = self.mo(mo).clone();
        if m.tics != -1 {
            self.mom(mo).tics -= 1;
            if self.mo(mo).tics == 0 {
                let next = self.info.states[m.state as usize].next;
                self.set_mobj_state(mo, next);
            }
        } else {
            if m.flags & MF_COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mom(mo).movecount += 1;
            if self.mo(mo).movecount < 12 * 35 {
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

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(mthing, time)) = self.itemrespawnque.front() else { return };
        if self.leveltime.wrapping_sub(time) < 30 * 35 {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let sec = self.sector_at(x, y);
        let fh = self.level.sectors[sec].floorheight;
        let f = self.spawn_mobj(x, y, fh, mt::IFOG);
        self.start_sound(SoundOrigin::Mobj(f), sfx::ITMBK);
        let Some(i) = self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.ty as i32) else {
            crate::fatal("P_RespawnSpecials: unknown thing type");
        };
        let z = if self.info.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mom(mo).spawnpoint = mthing;
        self.mom(mo).angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.itemrespawnque.pop_front();
    }

    /// G_PlayerReborn: starting values (§7.4).
    pub fn player_reborn(&mut self, p: usize) {
        let old = &self.players[p];
        let frags = old.frags;
        let (k, i, s) = (old.killcount, old.itemcount, old.secretcount);
        let mut np = Player::default();
        np.frags = frags;
        np.killcount = k;
        np.itemcount = i;
        np.secretcount = s;
        np.usedown = true;
        np.attackdown = true;
        np.playerstate = PST_LIVE;
        np.health = self.info.initial_health;
        np.readyweapon = WP_PISTOL;
        np.pendingweapon = WP_PISTOL;
        np.weaponowned[0] = true;
        np.weaponowned[1] = true;
        np.ammo[AM_CLIP] = self.info.initial_bullets;
        np.maxammo = [200, 50, 300, 50];
        self.players[p] = np;
    }

    pub fn spawn_player(&mut self, mthing: &MapThing) {
        let pn = (mthing.ty - 1) as usize;
        if pn >= MAXPLAYERS || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PST_REBORN {
            self.player_reborn(pn);
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        let health = self.players[pn].health;
        {
            let m = self.mom(mobj);
            if mthing.ty > 1 {
                m.flags |= ((mthing.ty - 1) as i32) << MF_TRANSSHIFT;
            }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = health;
        }
        let p = &mut self.players[pn];
        p.mo = Some(mobj);
        p.playerstate = PST_LIVE;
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
            self.statusbar_reset = true;
        }
    }

    /// Roguelike shuffle (VARIANT §2.2). Returns the (possibly replaced) thing number.
    fn shuffle_thing(&mut self, ty: i32) -> i32 {
        const GROUPS: &[(bool, &[(i32, i32)])] = &[
            (true, &[(3004, 3), (9, 3), (3001, 3), (65, 2), (3006, 1)]),
            (true, &[(3002, 1), (58, 1)]),
            (true, &[(3005, 3), (71, 1)]),
            (true, &[(66, 2), (69, 3), (3003, 2), (64, 1)]),
            (true, &[(67, 1), (68, 1)]),
            (false, &[(2011, 1), (2012, 1)]),
            (false, &[(2014, 1), (2015, 1)]),
            (false, &[(2018, 3), (2019, 1)]),
            (false, &[(2007, 1), (2008, 1), (2010, 1), (2047, 1)]),
            (false, &[(2048, 1), (2049, 1), (2046, 1), (17, 1)]),
            (false, &[(2005, 1), (2001, 3), (82, 2), (2002, 2)]),
            (false, &[(2003, 3), (2004, 2), (2006, 1)]),
            (false, &[(2023, 1), (2024, 1), (2026, 1), (2045, 1)]),
            (false, &[(2013, 2), (83, 1), (2022, 1)]),
        ];
        let Some(&(monster, members)) = GROUPS.iter().find(|(_, m)| m.iter().any(|&(n, _)| n == ty)) else {
            return ty;
        };
        if monster && self.is_boss_map() {
            return ty;
        }
        let not_d2 = [65, 71, 66, 69, 64, 67, 68, 82, 83];
        let not_sw = [3005, 2004, 2006, 2047, 17];
        let avail: Vec<(i32, i32)> = members
            .iter()
            .copied()
            .filter(|&(n, _)| {
                !(self.gamemode != GameMode::Commercial && not_d2.contains(&n))
                    && !(self.gamemode == GameMode::Shareware && not_sw.contains(&n))
            })
            .collect();
        self.run_seq = self.run_seq.wrapping_mul(1103515245).wrapping_add(12345);
        let pick = ((self.run_seq >> 16) % 32768) as i32;
        let sum: i32 = avail.iter().map(|a| a.1).sum();
        let mut r = pick % sum;
        for &(n, wgt) in &avail {
            if wgt > r {
                return n;
            }
            r -= wgt;
        }
        ty
    }

    pub fn is_boss_map(&self) -> bool {
        if self.gamemode == GameMode::Commercial {
            self.gamemap == 7
        } else {
            self.gamemap == 8 || (self.gameepisode == 4 && self.gamemap == 6)
        }
    }

    pub fn spawn_map_thing(&mut self, mthing0: &MapThing) {
        let mut mthing = *mthing0;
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
            self.playerstart_seen[pn] = true;
            if self.deathmatch == 0 {
                self.spawn_player(&mthing);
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
        } else {
            1i32.wrapping_shl((self.gameskill - 1) as u32 & 31)
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        if self.roguelike {
            mthing.ty = self.shuffle_thing(mthing.ty as i32) as i16;
        }
        let Some(i) = self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.ty as i32) else {
            crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.ty, mthing.x, mthing.y));
        };
        let flags = self.info.mobjinfo[i].flags;
        if self.deathmatch != 0 && flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::SKULL || flags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mom(mobj).spawnpoint = mthing;
        if self.mo(mobj).tics > 0 {
            let r = self.p_random();
            let m = self.mom(mobj);
            m.tics = 1 + (r % m.tics);
        }
        let f = self.mo(mobj).flags;
        if f & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if f & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        let m = self.mom(mobj);
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::PUFF);
        self.mom(th).momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = self.mom(th);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, 95);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.mom(th).momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        let m = self.mom(th);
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

    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.p_random() & 3;
        {
            let m = self.mom(th);
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = (self.mo(th).x, self.mo(th).y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// P_SpawnMissile. `dest` None acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, ty: usize) -> MobjId {
        let s = self.mo(source).clone();
        let th = self.spawn_mobj(s.x, s.y, s.z.wrapping_add(32 * FRACUNIT), ty);
        let info = self.info.mobjinfo[ty];
        if info.seesound != 0 {
            self.start_sound(SoundOrigin::Mobj(th), info.seesound);
        }
        self.mom(th).target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => {
                let d = self.mo(d);
                (d.x, d.y, d.z, d.flags)
            }
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(s.x, s.y, dx, dy);
        if dflags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.rng.p_subrandom() << 20) as u32);
        }
        let speed = info.speed;
        let mut dist = approx_distance(dx.wrapping_sub(s.x), dy.wrapping_sub(s.y));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        {
            let m = self.mom(th);
            m.angle = an;
            m.momx = fixed_mul(speed, finecosine(fine(an)));
            m.momy = fixed_mul(speed, finesine(fine(an)));
            m.momz = dz.wrapping_sub(s.z) / dist;
        }
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: MobjId, ty: usize) {
        let mut an = self.mo(source).angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mo(source).angle;
                slope = 0;
            }
        }
        let s = self.mo(source).clone();
        let th = self.spawn_mobj(s.x, s.y, s.z.wrapping_add(32 * FRACUNIT), ty);
        let info = self.info.mobjinfo[ty];
        if info.seesound != 0 {
            self.start_sound(SoundOrigin::Mobj(th), info.seesound);
        }
        {
            let m = self.mom(th);
            m.target = Some(source);
            m.angle = an;
            m.momx = fixed_mul(info.speed, finecosine(fine(an)));
            m.momy = fixed_mul(info.speed, finesine(fine(an)));
            m.momz = fixed_mul(info.speed, slope);
        }
        self.check_missile_spawn(th);
    }
}
