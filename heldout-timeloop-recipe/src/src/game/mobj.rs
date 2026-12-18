//! Objects: creation, removal, states, movement (chapter 04).
use super::*;
use crate::tables::*;

pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;

impl Game {
    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    /// Create an object (§3.1). `draw` = false only for ghost bodies (variant §3.1).
    pub fn spawn_mobj_ex(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize, draw: bool) -> usize {
        let info = self.info.mobjinfo[type_];
        let mut m = Mobj {
            type_,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            ..Default::default()
        };
        if self.gameskill != 4 {
            m.reactiontime = info.reactiontime;
        }
        if draw {
            m.lastlook = self.rng.p_random() % 4;
        }
        let st = self.info.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        let idx = self.mobjs.len();
        self.mobjs.push(m);
        self.set_thing_position(idx);
        let sec = self.lev.subsectors[self.mobjs[idx].subsector].sector;
        let (fl, cl) = (self.lev.sectors[sec].floorheight, self.lev.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[idx];
        m.floorz = fl;
        m.ceilingz = cl;
        m.z = if z == ONFLOORZ {
            fl
        } else if z == ONCEILINGZ {
            cl.wrapping_sub(info.height)
        } else {
            z
        };
        let th = self.add_thinker(Thinker::Mobj(idx));
        self.mobjs[idx].thinker = th;
        idx
    }

    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> usize {
        self.spawn_mobj_ex(x, y, z, type_, true)
    }

    /// Remove an object (§3.2).
    pub fn remove_mobj(&mut self, i: usize) {
        if self.mobjs[i].removed {
            return;
        }
        let m = &self.mobjs[i];
        if m.flags & MF_PICKUP != 0 && m.flags & MF_DROPPED == 0 && m.type_ != MT_INVULNERABILITY && m.type_ != MT_PARTIALINVISIBILITY {
            if self.itemrespawnque.len() >= 127 {
                self.itemrespawnque.pop_front();
            }
            self.itemrespawnque.push_back((m.spawnpoint, self.leveltime));
        }
        self.unset_thing_position(i);
        self.stop_sound_origin(sound::Origin::Mobj(i));
        let th = self.mobjs[i].thinker;
        self.thinkers[th] = Thinker::Removed;
        self.mobjs[i].removed = true;
    }

    /// Enter a state (§2). Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, i: usize, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[i].state = 0;
                self.remove_mobj(i);
                return false;
            }
            let st = self.info.states[state as usize];
            {
                let m = &mut self.mobjs[i];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(i, st.action);
            }
            state = st.next;
            if self.mobjs[i].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("P_SetMobjState: endless state cycle");
            }
        }
        true
    }

    pub fn explode_missile(&mut self, mo: usize) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.info.mobjinfo[self.mobjs[mo].type_].deathstate;
        self.set_mobj_state(mo, ds);
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.info.mobjinfo[m.type_].deathsound;
        if snd != 0 {
            self.start_sound(sound::Origin::Mobj(mo), snd);
        }
    }

    fn xy_movement(&mut self, mo: usize) {
        if self.mobjs[mo].momx == 0 && self.mobjs[mo].momy == 0 {
            if self.mobjs[mo].flags & MF_CHARGING != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let ss = self.info.mobjinfo[m.type_].spawnstate;
                self.set_mobj_state(mo, ss);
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
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mobjs[mo].x.wrapping_add(xmove / 2);
                ptryy = self.mobjs[mo].y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[mo].x.wrapping_add(xmove);
                ptryy = self.mobjs[mo].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mobjs[mo].player.is_some() {
                    self.slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.lev.lines[cl].backsector {
                            if self.lev.sectors[bs].ceilingpic as i32 == self.skyflatnum {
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
        if let Some(p) = self.mobjs[mo].player {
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
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.lev.subsectors[m.subsector].sector;
                if m.floorz != self.lev.sectors[sec].floorheight {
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
                    let s = self.mobjs[pmo].state;
                    if (S_PLAYERCHASE1..=S_PLAYERCHASE4).contains(&s) {
                        self.set_mobj_state(pmo, S_PLAYER);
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

    fn z_movement(&mut self, mo: usize) {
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
        if self.mobjs[mo].flags & MF_FLOATS != 0 {
            if let Some(t) = self.mobjs[mo].target {
                let m = &self.mobjs[mo];
                if m.flags & MF_CHARGING == 0 && m.flags & MF_ADJUSTINGHEIGHT == 0 {
                    let tm = &self.mobjs[t];
                    let dist = approx_distance(m.x.wrapping_sub(tm.x), m.y.wrapping_sub(tm.y));
                    let delta = tm.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        self.mobjs[mo].z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mobjs[mo].z += FLOATSPEED;
                    }
                }
            }
        }
        let correct_bounce = self.version >= Version::Ultimate;
        if self.mobjs[mo].z <= self.mobjs[mo].floorz {
            if correct_bounce && self.mobjs[mo].flags & MF_CHARGING != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].momz < 0 {
                if let Some(p) = self.mobjs[mo].player {
                    if self.mobjs[mo].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[mo].momz >> 3;
                        self.start_sound(sound::Origin::Mobj(mo), SFX_OOF);
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            self.mobjs[mo].z = self.mobjs[mo].floorz;
            if !correct_bounce && self.mobjs[mo].flags & MF_CHARGING != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].flags & MF_MISSILE != 0 && self.mobjs[mo].flags & MF_NOCLIPPING == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mobjs[mo].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &self.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let m = &mut self.mobjs[mo];
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIPPING == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mobj: usize) {
        let sp = self.mobjs[mobj].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mobj, x, y) {
            return;
        }
        let (mx, my) = (self.mobjs[mobj].x, self.mobjs[mobj].y);
        let ss = self.mobjs[mobj].subsector;
        let fz = self.lev.sectors[self.lev.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(mx, my, fz, MT_TELEPORTFOG);
        self.start_sound(sound::Origin::Mobj(mo), SFX_TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fz = self.lev.sectors[self.lev.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fz, MT_TELEPORTFOG);
        self.start_sound(sound::Origin::Mobj(mo), SFX_TELEPT);
        let t = self.mobjs[mobj].type_;
        let z = if self.info.mobjinfo[t].flags & MF_HANGSFROMCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, t);
        self.mobjs[mo].spawnpoint = sp;
        self.mobjs[mo].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
        self.mobjs[mo].reactiontime = 18;
        self.remove_mobj(mobj);
    }

    /// An object's turn (§4).
    pub fn mobj_thinker(&mut self, mobj: usize) {
        let m = &self.mobjs[mobj];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_CHARGING != 0 {
            self.xy_movement(mobj);
            if self.mobjs[mobj].removed {
                return;
            }
        }
        let m = &self.mobjs[mobj];
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(mobj);
            if self.mobjs[mobj].removed {
                return;
            }
        }
        if self.mobjs[mobj].tics != -1 {
            self.mobjs[mobj].tics -= 1;
            if self.mobjs[mobj].tics == 0 {
                let next = self.info.states[self.mobjs[mobj].state as usize].next;
                self.set_mobj_state(mobj, next);
            }
        } else {
            if self.mobjs[mobj].flags & MF_COUNTSASKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[mobj].movecount += 1;
            if self.mobjs[mobj].movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.rng.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(mobj);
        }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, MT_BULLETPUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.rng.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, S_BULLETPUFF3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.rng.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, S_BLOOD2);
        } else if damage < 9 {
            self.set_mobj_state(th, S_BLOOD3);
        }
    }

    pub fn check_missile_spawn(&mut self, th: usize) {
        let r = self.rng.p_random() & 3;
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

    /// Launch a monster's missile (§6.2). `dest` None acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: usize, dest: MRef, type_: usize) -> usize {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), type_);
        let seesound = self.info.mobjinfo[type_].seesound;
        if seesound != 0 {
            self.start_sound(sound::Origin::Mobj(th), seesound);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => (self.mobjs[d].x, self.mobjs[d].y, self.mobjs[d].z, self.mobjs[d].flags),
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 {
            let a = self.rng.p_random();
            let b = self.rng.p_random();
            an = an.wrapping_add(((a - b) << 20) as u32);
        }
        let speed = self.info.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.angle = an;
        m.momx = fixed_mul(speed, cos_a(an));
        m.momy = fixed_mul(speed, sin_a(an));
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: usize, type_: usize) {
        let mut an = self.mobjs[source].angle;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mobjs[source].angle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z.wrapping_add(4 * 8 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, type_);
        let seesound = self.info.mobjinfo[type_].seesound;
        if seesound != 0 {
            self.start_sound(sound::Origin::Mobj(th), seesound);
        }
        let speed = self.info.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, cos_a(an));
        m.momy = fixed_mul(speed, sin_a(an));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }

    /// Starting values (§7.4).
    pub fn player_reborn(&mut self, p: usize) {
        let pl = &self.players[p];
        let frags = pl.frags;
        let (k, i, s) = (pl.killcount, pl.itemcount, pl.secretcount);
        let turbo = pl.turbo_mark;
        let mut np = Player::default();
        np.frags = frags;
        np.killcount = k;
        np.itemcount = i;
        np.secretcount = s;
        np.turbo_mark = turbo;
        np.usedown = true;
        np.attackdown = true;
        np.playerstate = PlayerState::Live;
        np.health = self.deh_initial_health();
        np.readyweapon = WP_PISTOL;
        np.pendingweapon = WP_PISTOL;
        np.weaponowned[WP_FIST as usize] = true;
        np.weaponowned[WP_PISTOL as usize] = true;
        np.ammo[AM_CLIP] = self.deh_initial_bullets();
        np.maxammo = [200, 50, 300, 50];
        self.players[p] = np;
    }
    pub fn deh_initial_health(&self) -> i32 { 100 }
    pub fn deh_initial_bullets(&self) -> i32 { 50 }

    /// Create a player's body at a start (§7.1).
    pub fn spawn_player(&mut self, mthing: MapThing) {
        let pn = (mthing.type_ - 1) as usize;
        if pn > 3 || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        self.spawn_player_body(pn, mthing, true);
    }

    /// Steps 2 to 9 of §7.1.
    pub fn spawn_player_body(&mut self, pn: usize, mthing: MapThing, draw: bool) {
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj_ex(x, y, ONFLOORZ, MT_PLAYER, draw);
        if pn > 0 {
            self.mobjs[mobj].flags = self.mobjs[mobj].flags.wrapping_add((pn as i32) << 26);
        }
        self.mobjs[mobj].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.mobjs[mobj].player = Some(pn);
        self.mobjs[mobj].health = self.players[pn].health;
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
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer && draw {
            self.st_start();
            self.hu_start();
        }
    }

    /// Place one thing of the map (§5.2).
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
            self.playerstarts[(mthing.type_ - 1) as usize] = mthing;
            if self.deathmatch == 0 {
                if self.timeloop.active && mthing.type_ >= 2 {
                    return; // variant §3.1: no body for players 1 to 3
                }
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
        let Some(i) = self.info.mobjinfo.iter().position(|m| m.doomednum == mthing.type_ as i32) else {
            crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.type_, mthing.x, mthing.y));
        };
        if self.deathmatch != 0 && self.info.mobjinfo[i].flags & MF_NOTINDEATHMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_LOSTSOUL || self.info.mobjinfo[i].flags & MF_COUNTSASKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.info.mobjinfo[i].flags & MF_HANGSFROMCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mobjs[mobj].spawnpoint = mthing;
        if self.mobjs[mobj].tics > 0 {
            let t = self.mobjs[mobj].tics;
            self.mobjs[mobj].tics = 1 + (self.rng.p_random() % t);
        }
        let f = self.mobjs[mobj].flags;
        if f & MF_COUNTSASKILL != 0 {
            self.totalkills += 1;
        }
        if f & MF_COUNTSASITEM != 0 {
            self.totalitems += 1;
        }
        self.mobjs[mobj].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            self.mobjs[mobj].flags |= MF_AMBUSH;
        }
    }

    /// Items come back in deathmatch 2 (§8.2).
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(mthing, t)) = self.itemrespawnque.front() else { return };
        if self.leveltime - t < 30 * 35 {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fz = self.lev.sectors[self.lev.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fz, MT_ITEMFOG);
        self.start_sound(sound::Origin::Mobj(mo), SFX_ITMBK);
        let Some(i) = self.info.mobjinfo.iter().position(|m| m.doomednum == mthing.type_ as i32) else {
            crate::fatal("P_RespawnSpecials: unknown type");
        };
        let z = if self.info.mobjinfo[i].flags & MF_HANGSFROMCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mthing;
        self.mobjs[mo].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.itemrespawnque.pop_front();
    }
}
