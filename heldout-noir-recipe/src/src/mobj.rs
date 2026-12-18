// Objects: states, creation, removal, movement (chapter 04).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::math::*;
use crate::tables::{mt, sfx, st, Action};

pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;

impl Game {
    pub fn set_mobj_state(&mut self, id: MobjId, state: i32) -> bool {
        let mut state = state;
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[id as usize].state = 0;
                self.remove_mobj(id);
                return false;
            }
            let stdef = self.states[state as usize];
            {
                let m = &mut self.mobjs[id as usize];
                m.state = state;
                m.tics = stdef.tics;
                m.sprite = stdef.sprite;
                m.frame = stdef.frame;
            }
            if stdef.action != Action::None {
                self.mobj_action(stdef.action, id);
            }
            state = stdef.next;
            if self.mobjs[id as usize].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("P_SetMobjState: endless chain of zero-duration states");
            }
        }
        true
    }

    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.mobjinfo[type_];
        let mut m = Mobj::default();
        m.type_ = type_;
        m.x = x;
        m.y = y;
        m.radius = info.radius;
        m.height = info.height;
        m.flags = info.flags;
        m.health = info.spawnhealth;
        if self.gameskill != 4 {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.p_random() % MAXPLAYERS as i32;
        let stdef = self.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = stdef.tics;
        m.sprite = stdef.sprite;
        m.frame = stdef.frame;
        let id = self.mobjs.len() as MobjId;
        self.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.mobjs[id as usize].sector;
        let (fz, cz) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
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
        self.thinkers.push(Thinker::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        if self.mobjs[id as usize].removed {
            return;
        }
        let (flags, type_, sp) = {
            let m = &self.mobjs[id as usize];
            (m.flags, m.type_, m.spawnpoint)
        };
        if flags & MF_SPECIAL != 0 && flags & MF_DROPPED == 0 && type_ != mt::MT_INVULNERABILITY && type_ != mt::MT_PARTIAL_INVISIBILITY {
            self.itemrespawnque[self.iquehead] = sp;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.unset_thing_position(id);
        self.stop_sound(SoundOrigin::Mobj(id));
        self.mobjs[id as usize].removed = true;
        self.thinkers_dirty = true;
    }

    pub fn mobj_thinker(&mut self, id: MobjId) {
        {
            let m = &self.mobjs[id as usize];
            if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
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
                let next = self.states[m.state as usize].next;
                self.set_mobj_state(id, next);
            }
        } else {
            if m.flags & MF_COUNTKILL == 0 {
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

    fn nightmare_respawn(&mut self, id: MobjId) {
        let sp = self.mobjs[id as usize].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(id, x, y) {
            return;
        }
        let (mx, my, msec, type_) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.sector, m.type_)
        };
        let fz = self.level.sectors[msec].floorheight;
        let fog = self.spawn_mobj(mx, my, fz, mt::MT_TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let sec = self.sector_of_point(x, y);
        let fz = self.level.sectors[sec].floorheight;
        let fog = self.spawn_mobj(x, y, fz, mt::MT_TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let z = if self.mobjinfo[type_].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, type_);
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
            if flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[id as usize];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let ss = self.mobjinfo[m.type_].spawnstate;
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
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.level.lines[cl].backsector {
                            if self.level.sectors[bs].ceilingpic == self.skyflatnum {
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
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                if m.floorz != self.level.sectors[self.level.subsectors[m.subsector].sector].floorheight {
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
                    let s = self.mobjs[pmo as usize].state;
                    if ((s - st::S_PLAYER_CHASE_1) as u32) < 4 {
                        self.set_mobj_state(pmo, st::S_PLAYER);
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
        let ultimate = self.version >= GameVersion::Ultimate && self.version != GameVersion::Hacx;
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
        if flags & MF_FLOAT != 0 {
            if let Some(t) = target {
                if flags & MF_SKULLFLY == 0 && flags & MF_INFLOAT == 0 {
                    let (tx, ty, tz) = (self.mobjs[t as usize].x, self.mobjs[t as usize].y, self.mobjs[t as usize].z);
                    let m = &mut self.mobjs[id as usize];
                    let dist = aprox_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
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
            if ultimate && m.flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[id as usize];
                m.momz = m.momz.wrapping_neg();
            }
            let m = &self.mobjs[id as usize];
            if m.momz < 0 {
                if let Some(p) = m.player {
                    if m.momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = m.momz >> 3;
                        self.start_sound(SoundOrigin::Mobj(id), sfx::OOF);
                    }
                }
                self.mobjs[id as usize].momz = 0;
            }
            let m = &mut self.mobjs[id as usize];
            m.z = m.floorz;
            if !ultimate && m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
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
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
            }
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
        let ds = self.mobjinfo[t].deathstate;
        self.set_mobj_state(id, ds);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[id as usize];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.mobjinfo[t].deathsound;
        if snd != 0 {
            self.start_sound(SoundOrigin::Mobj(id), snd);
        }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::MT_BULLET_PUFF);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.momz = FRACUNIT;
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, st::S_BULLET_PUFF_3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::MT_BLOOD);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.momz = FRACUNIT * 2;
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, st::S_BLOOD_2);
        } else if damage < 9 {
            self.set_mobj_state(th, st::S_BLOOD_3);
        }
    }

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

    /// Monster missile; dest None acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, type_: usize) -> MobjId {
        let (sx, sy, sz) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let seesound = self.mobjinfo[type_].seesound;
        if seesound != 0 {
            self.start_sound(SoundOrigin::Mobj(th), seesound);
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
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let speed = self.mobjinfo[type_].speed;
        let dist0 = aprox_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        let m = &mut self.mobjs[th as usize];
        m.angle = an;
        let f = fine(an);
        m.momx = fixed_mul(speed, finecosine(f));
        m.momy = fixed_mul(speed, finesine(f));
        let mut dist = if speed != 0 { dist0 / speed } else { 0 };
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: MobjId, type_: usize) {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let (x, y, z) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT))
        };
        let th = self.spawn_mobj(x, y, z, type_);
        let seesound = self.mobjinfo[type_].seesound;
        if seesound != 0 {
            self.start_sound(SoundOrigin::Mobj(th), seesound);
        }
        let speed = self.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th as usize];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine(fine(an)));
        m.momy = fixed_mul(speed, finesine(fine(an)));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }

    pub fn spawn_player(&mut self, mthing: &MapThing) {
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
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, mt::MT_PLAYER);
        let health = self.players[pn].health;
        {
            let m = &mut self.mobjs[mobj as usize];
            if mthing.type_ > 1 {
                m.flags = m.flags.wrapping_add(((mthing.type_ as i32) - 1) << MF_TRANSSHIFT);
            }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = health;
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
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    pub fn spawn_map_thing(&mut self, mthing: &MapThing) {
        if mthing.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(*mthing);
            }
            return;
        }
        if mthing.type_ <= 0 {
            return;
        }
        if mthing.type_ <= 4 {
            let i = (mthing.type_ - 1) as usize;
            self.playerstarts[i] = *mthing;
            self.playerstart_set[i] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mthing);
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
            1i32.wrapping_shl(((self.gameskill - 1) & 31) as u32)
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        let i = match self.mobjinfo.iter().position(|mi| mi.doomednum == mthing.type_ as i32) {
            Some(i) => i,
            None => crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.type_, mthing.x, mthing.y)),
        };
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::MT_LOST_SOUL || self.mobjinfo[i].flags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mobjs[mobj as usize].spawnpoint = *mthing;
        if self.mobjs[mobj as usize].tics > 0 {
            let r = self.p_random();
            let m = &mut self.mobjs[mobj as usize];
            m.tics = 1 + (r % m.tics);
        }
        let m = &mut self.mobjs[mobj as usize];
        if m.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if m.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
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
        let mthing = self.itemrespawnque[self.iquetail];
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let sec = self.sector_of_point(x, y);
        let fz = self.level.sectors[sec].floorheight;
        let mo = self.spawn_mobj(x, y, fz, mt::MT_ITEM_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), sfx::ITMBK);
        let i = match self.mobjinfo.iter().position(|mi| mi.doomednum == mthing.type_ as i32) {
            Some(i) => i,
            None => crate::fatal(&format!("P_RespawnSpecials: Failed to find mobj type with doomednum {}", mthing.type_)),
        };
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        let m = &mut self.mobjs[mo as usize];
        m.spawnpoint = mthing;
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & 127;
    }
}
