//! Objects: states, creation, removal, movement, missiles (chapter 04).
use super::fixed::*;
use super::info::{mf, mt, Action};
use super::level::*;
use super::*;

pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const GRAVITY: Fixed = FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;

impl Game {
    /// Chapter 04 §2. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, mo: usize, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.lvl.mobjs[mo].state = 0;
                self.remove_mobj(mo);
                return false;
            }
            let st = &self.info.states[state as usize];
            let (tics, sprite, frame, action, next) = (st.tics, st.sprite, st.frame, st.action, st.next);
            {
                let m = &mut self.lvl.mobjs[mo];
                m.state = state;
                m.tics = tics;
                m.sprite = sprite;
                m.frame = frame;
            }
            if action != Action::None {
                self.mobj_action(mo, action);
            }
            state = next;
            if self.lvl.mobjs[mo].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 10000 {
                self.fatal("endless chain of states with duration 0");
            }
        }
        true
    }

    pub fn is_removed(&self, mo: usize) -> bool {
        self.lvl.mobjs[mo].removed
    }

    /// Chapter 04 §3.1
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> usize {
        let lastlook = self.p_random() % 4;
        let info = &self.info.mobjinfo[type_];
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
        m.lastlook = lastlook;
        let st = &self.info.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        let id = self.lvl.mobjs.len();
        self.lvl.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.lvl.subsectors[self.lvl.mobjs[id].subsector].sector;
        let (fh, ch) = (self.lvl.sectors[sec].floorheight, self.lvl.sectors[sec].ceilingheight);
        let m = &mut self.lvl.mobjs[id];
        m.floorz = fh;
        m.ceilingz = ch;
        m.z = if z == ONFLOORZ {
            fh
        } else if z == ONCEILINGZ {
            ch.wrapping_sub(self.info.mobjinfo[type_].height)
        } else {
            z
        };
        self.lvl.thinkers.push(Thinker::Mobj(id));
        id
    }

    /// Chapter 04 §3.2
    pub fn remove_mobj(&mut self, mo: usize) {
        if self.lvl.mobjs[mo].removed {
            return;
        }
        let m = &self.lvl.mobjs[mo];
        if m.flags & mf::SPECIAL != 0 && m.flags & mf::DROPPED == 0 && m.type_ != mt::INV && m.type_ != mt::INS {
            let sp = m.spawnpoint;
            self.lvl.itemrespawnque.push((sp, self.leveltime));
            if self.lvl.itemrespawnque.len() > 127 {
                self.lvl.itemrespawnque.remove(0);
            }
        }
        self.unset_thing_position(mo);
        self.s_stop_sound(SndOrigin::Mobj(mo));
        self.lvl.mobjs[mo].removed = true;
    }

    /// One object's turn (§4)
    pub fn mobj_thinker(&mut self, mo: usize) {
        {
            let m = &self.lvl.mobjs[mo];
            if m.momx != 0 || m.momy != 0 || m.flags & mf::SKULLFLY != 0 {
                self.xy_movement(mo);
                if self.lvl.mobjs[mo].removed {
                    return;
                }
            }
        }
        {
            let m = &self.lvl.mobjs[mo];
            if m.z != m.floorz || m.momz != 0 {
                self.z_movement(mo);
                if self.lvl.mobjs[mo].removed {
                    return;
                }
            }
        }
        let tics = self.lvl.mobjs[mo].tics;
        if tics != -1 {
            self.lvl.mobjs[mo].tics -= 1;
            if self.lvl.mobjs[mo].tics == 0 {
                let next = self.info.states[self.lvl.mobjs[mo].state as usize].next;
                if !self.set_mobj_state(mo, next) {
                    return;
                }
            }
        } else {
            let m = &self.lvl.mobjs[mo];
            if m.flags & mf::COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.lvl.mobjs[mo].movecount += 1;
            if self.lvl.mobjs[mo].movecount < 12 * 35 {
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

    /// §8.1
    fn nightmare_respawn(&mut self, mo: usize) {
        let sp = self.lvl.mobjs[mo].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mo, x, y) {
            return;
        }
        let (ox, oy) = (self.lvl.mobjs[mo].x, self.lvl.mobjs[mo].y);
        let sec = self.lvl.subsectors[self.lvl.mobjs[mo].subsector].sector;
        let fz = self.lvl.sectors[sec].floorheight;
        let f = self.spawn_mobj(ox, oy, fz, mt::TFOG);
        self.s_start_sound(SndOrigin::Mobj(f), self.info.sfx_num("telept") as i32);
        let sec2 = self.lvl.sector_at(x, y);
        let fz2 = self.lvl.sectors[sec2].floorheight;
        let f2 = self.spawn_mobj(x, y, fz2, mt::TFOG);
        self.s_start_sound(SndOrigin::Mobj(f2), self.info.sfx_num("telept") as i32);
        let type_ = self.lvl.mobjs[mo].type_;
        let z = if self.info.mobjinfo[type_].flags & mf::SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, type_);
        let horde = self.lvl.mobjs[mo].horde;
        let nm = &mut self.lvl.mobjs[n];
        nm.spawnpoint = sp;
        nm.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            nm.flags |= mf::AMBUSH;
        }
        nm.reactiontime = 18;
        nm.horde = horde;
        self.remove_mobj(mo);
    }

    /// §4.1
    pub fn xy_movement(&mut self, mo: usize) {
        {
            let m = &self.lvl.mobjs[mo];
            if m.momx == 0 && m.momy == 0 {
                if m.flags & mf::SKULLFLY != 0 {
                    let st = self.info.mobjinfo[m.type_].spawnstate;
                    let m = &mut self.lvl.mobjs[mo];
                    m.flags &= !mf::SKULLFLY;
                    m.momx = 0;
                    m.momy = 0;
                    m.momz = 0;
                    self.set_mobj_state(mo, st);
                }
                return;
            }
        }
        let player = self.lvl.mobjs[mo].player;
        {
            let m = &mut self.lvl.mobjs[mo];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.lvl.mobjs[mo].momx;
        let mut ymove = self.lvl.mobjs[mo].momy;
        loop {
            let (ptryx, ptryy);
            let (x, y) = (self.lvl.mobjs[mo].x, self.lvl.mobjs[mo].y);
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
                if self.lvl.mobjs[mo].player.is_some() {
                    self.slide_move(mo);
                } else if self.lvl.mobjs[mo].flags & mf::MISSILE != 0 {
                    if let Some(cl) = self.tm.ceilingline {
                        if let Some(b) = self.lvl.lines[cl].backsector {
                            if self.lvl.sectors[b].ceilingpic == self.skyflatnum {
                                self.remove_mobj(mo);
                                return;
                            }
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    let m = &mut self.lvl.mobjs[mo];
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slowing down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let m = &mut self.lvl.mobjs[mo];
                m.momx = 0;
                m.momy = 0;
                return;
            }
        }
        let m = &self.lvl.mobjs[mo];
        if m.flags & (mf::MISSILE | mf::SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & mf::CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.lvl.subsectors[m.subsector].sector;
                if m.floorz != self.lvl.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let stopped = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let cmd_zero = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if stopped && cmd_zero {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.lvl.mobjs[pmo].state;
                    if (150..=153).contains(&s) {
                        self.set_mobj_state(pmo, 149);
                    }
                }
            }
            let m = &mut self.lvl.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = &mut self.lvl.mobjs[mo];
            m.momx = fmul(m.momx, FRICTION);
            m.momy = fmul(m.momy, FRICTION);
        }
    }

    /// §4.2
    pub fn z_movement(&mut self, mo: usize) {
        let player = self.lvl.mobjs[mo].player;
        if let Some(p) = player {
            let m = &self.lvl.mobjs[mo];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        {
            let m = &mut self.lvl.mobjs[mo];
            m.z = m.z.wrapping_add(m.momz);
        }
        {
            let m = &self.lvl.mobjs[mo];
            if m.flags & mf::FLOAT != 0 && m.target.is_some() && m.flags & (mf::SKULLFLY | mf::INFLOAT) == 0 {
                let t = &self.lvl.mobjs[m.target.unwrap()];
                let dist = approx_dist(t.x.wrapping_sub(m.x), t.y.wrapping_sub(m.y));
                let delta = t.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                let mz = if delta < 0 && dist < delta.wrapping_mul(-3) {
                    -FLOATSPEED
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    FLOATSPEED
                } else {
                    0
                };
                self.lvl.mobjs[mo].z = self.lvl.mobjs[mo].z.wrapping_add(mz);
            }
        }
        let ultimate = self.version >= Version::Ultimate;
        let m = &self.lvl.mobjs[mo];
        if m.z <= m.floorz {
            if ultimate && m.flags & mf::SKULLFLY != 0 {
                let m = &mut self.lvl.mobjs[mo];
                m.momz = m.momz.wrapping_neg();
            }
            let m = &self.lvl.mobjs[mo];
            if m.momz < 0 {
                if let Some(p) = player {
                    if m.momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = m.momz >> 3;
                        self.s_start_sound(SndOrigin::Mobj(mo), self.info.sfx_num("oof") as i32);
                    }
                }
                self.lvl.mobjs[mo].momz = 0;
            }
            let m = &mut self.lvl.mobjs[mo];
            m.z = m.floorz;
            if !ultimate && m.flags & mf::SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & mf::MISSILE != 0 && m.flags & mf::NOCLIP == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if m.flags & mf::NOGRAVITY == 0 {
            let m = &mut self.lvl.mobjs[mo];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &self.lvl.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let m = &mut self.lvl.mobjs[mo];
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & mf::SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & mf::MISSILE != 0 && m.flags & mf::NOCLIP == 0 {
                self.explode_missile(mo);
            }
        }
    }

    /// §5.2
    pub fn p_spawn_map_thing(&mut self, mthing: MapThing) {
        let t = mthing.type_ as i32;
        if t == 11 {
            if self.lvl.deathmatchstarts.len() < 10 {
                self.lvl.deathmatchstarts.push(mthing);
            }
            return;
        }
        if t <= 0 {
            return;
        }
        if t <= 4 {
            let p = (t - 1) as usize;
            self.levelstarts[p] = mthing;
            self.levelstart_seen[p] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mthing);
            }
            return;
        }
        if !self.netgame && (mthing.options & 16) != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == 1 {
            1
        } else if self.gameskill == -1 {
            1 << 30
        } else if self.gameskill == 0 {
            1
        } else if self.gameskill >= 4 {
            4
        } else {
            1 << (self.gameskill - 1)
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        let Some(i) = self.info.mobjinfo.iter().position(|m| m.doomednum == t) else {
            self.fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", t, mthing.x, mthing.y));
        };
        if self.deathmatch != 0 && self.info.mobjinfo[i].flags & mf::NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::SKULL || self.info.mobjinfo[i].flags & mf::COUNTKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.info.mobjinfo[i].flags & mf::SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.lvl.mobjs[mo].spawnpoint = mthing;
        if self.lvl.mobjs[mo].tics > 0 {
            let r = self.p_random();
            let m = &mut self.lvl.mobjs[mo];
            m.tics = 1 + (r % m.tics);
        }
        let flags = self.lvl.mobjs[mo].flags;
        if flags & mf::COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if flags & mf::COUNTITEM != 0 {
            self.totalitems += 1;
        }
        let m = &mut self.lvl.mobjs[mo];
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            m.flags |= mf::AMBUSH;
        }
    }

    /// §7.1
    pub fn spawn_player(&mut self, mthing: MapThing) {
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
        let mo = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        let health = self.players[pn].health;
        {
            let m = &mut self.lvl.mobjs[mo];
            if pn > 0 {
                m.flags |= (pn as i32) << mf::TRANSSHIFT;
            }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = health;
        }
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
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    /// §7.4
    pub fn player_reborn(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        let frags = p.frags;
        let (k, i, s) = (p.killcount, p.itemcount, p.secretcount);
        *p = Player::default();
        p.frags = frags;
        p.killcount = k;
        p.itemcount = i;
        p.secretcount = s;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = 100; // MAXHEALTH (patchable start value)
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true;
        p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[AM_CLIP] = 50;
        p.maxammo = [200, 50, 300, 50];
    }

    /// §6.3
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.sub() << 10);
        let th = self.spawn_mobj(x, y, z, mt::PUFF);
        self.lvl.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = &mut self.lvl.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.tm.attackrange == 64 * FRACUNIT {
            self.set_mobj_state(th, 95);
        }
    }

    /// §6.4
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.sub() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.lvl.mobjs[th].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        let m = &mut self.lvl.mobjs[th];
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

    /// §6.1
    pub fn explode_missile(&mut self, mo: usize) {
        {
            let m = &mut self.lvl.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let t = self.lvl.mobjs[mo].type_;
        let ds = self.info.mobjinfo[t].deathstate;
        self.set_mobj_state(mo, ds);
        let r = self.p_random() & 3;
        let m = &mut self.lvl.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !mf::MISSILE;
        let snd = self.info.mobjinfo[t].deathsound;
        if snd != 0 {
            self.s_start_sound(SndOrigin::Mobj(mo), snd);
        }
    }

    /// §6.2 launch check
    pub fn check_missile_spawn(&mut self, th: usize) {
        let r = self.p_random() & 3;
        {
            let m = &mut self.lvl.mobjs[th];
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = (self.lvl.mobjs[th].x, self.lvl.mobjs[th].y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// Monster missile (§6.2). `dest` None acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: usize, dest: Option<usize>, type_: usize) -> usize {
        let (sx, sy, sz) = {
            let s = &self.lvl.mobjs[source];
            (s.x, s.y, s.z)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let ss = self.info.mobjinfo[type_].seesound;
        if ss != 0 {
            self.s_start_sound(SndOrigin::Mobj(th), ss);
        }
        self.lvl.mobjs[th].target = Some(source);
        let (dx, dy, dz, dshadow) = match dest {
            Some(d) => {
                let m = &self.lvl.mobjs[d];
                (m.x, m.y, m.z, m.flags & mf::SHADOW != 0)
            }
            None => (0, 0, 0, false),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dshadow {
            an = an.wrapping_add((self.rng.sub() << 20) as u32);
        }
        let speed = self.info.mobjinfo[type_].speed;
        let f = fine(an);
        let dist = approx_dist(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        let mut flight = dist / speed;
        if flight < 1 {
            flight = 1;
        }
        let m = &mut self.lvl.mobjs[th];
        m.angle = an;
        m.momx = fmul(speed, finecosine(f));
        m.momy = fmul(speed, finesine(f));
        m.momz = dz.wrapping_sub(sz) / flight;
        self.check_missile_spawn(th);
        th
    }

    /// Player missile (§6.2)
    pub fn spawn_player_missile(&mut self, source: usize, type_: usize) {
        let mut an = self.lvl.mobjs[source].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.tm.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.tm.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.tm.linetarget.is_none() {
                an = self.lvl.mobjs[source].angle;
                slope = 0;
            }
        }
        let (x, y, z) = {
            let s = &self.lvl.mobjs[source];
            (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT))
        };
        let th = self.spawn_mobj(x, y, z, type_);
        let ss = self.info.mobjinfo[type_].seesound;
        if ss != 0 {
            self.s_start_sound(SndOrigin::Mobj(th), ss);
        }
        let speed = self.info.mobjinfo[type_].speed;
        let f = fine(an);
        let m = &mut self.lvl.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fmul(speed, finecosine(f));
        m.momy = fmul(speed, finesine(f));
        m.momz = fmul(speed, slope);
        self.check_missile_spawn(th);
    }

    /// §8.2 items coming back (deathmatch 2)
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.lvl.itemrespawnque.is_empty() {
            return;
        }
        let (mthing, time) = self.lvl.itemrespawnque[0];
        if self.leveltime - time < 30 * 35 {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let sec = self.lvl.sector_at(x, y);
        let fz = self.lvl.sectors[sec].floorheight;
        let mo = self.spawn_mobj(x, y, fz, mt::IFOG);
        self.s_start_sound(SndOrigin::Mobj(mo), self.info.sfx_num("itmbk") as i32);
        let Some(i) = self.info.mobjinfo.iter().position(|m| m.doomednum == mthing.type_ as i32) else {
            self.fatal("P_RespawnSpecials: unknown type");
        };
        let z = if self.info.mobjinfo[i].flags & mf::SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        let m = &mut self.lvl.mobjs[mo];
        m.spawnpoint = mthing;
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.lvl.itemrespawnque.remove(0);
    }

    /// Dispatch a state action for an object (chapters 06, 07).
    pub fn mobj_action(&mut self, mo: usize, a: Action) {
        use Action::*;
        match a {
            Look => self.a_look(mo),
            Chase => self.a_chase(mo),
            FaceTarget => self.a_face_target(mo),
            PosAttack => self.a_pos_attack(mo),
            SPosAttack => self.a_spos_attack(mo),
            CPosAttack => self.a_cpos_attack(mo),
            CPosRefire => self.a_cpos_refire(mo),
            SpidRefire => self.a_spid_refire(mo),
            TroopAttack => self.a_troop_attack(mo),
            SargAttack => self.a_sarg_attack(mo),
            HeadAttack => self.a_head_attack(mo),
            BruisAttack => self.a_bruis_attack(mo),
            CyberAttack => self.a_cyber_attack(mo),
            BspiAttack => self.a_bspi_attack(mo),
            SkelWhoosh => self.a_skel_whoosh(mo),
            SkelFist => self.a_skel_fist(mo),
            SkelMissile => self.a_skel_missile(mo),
            Tracer => self.a_tracer(mo),
            FatRaise => self.a_fat_raise(mo),
            FatAttack1 => self.a_fat_attack(mo, 1),
            FatAttack2 => self.a_fat_attack(mo, 2),
            FatAttack3 => self.a_fat_attack(mo, 3),
            VileChase => self.a_vile_chase(mo),
            VileStart => self.a_vile_start(mo),
            VileTarget => self.a_vile_target(mo),
            VileAttack => self.a_vile_attack(mo),
            StartFire => self.a_start_fire(mo),
            Fire => self.a_fire(mo),
            FireCrackle => self.a_fire_crackle(mo),
            SkullAttack => self.a_skull_attack(mo),
            PainAttack => self.a_pain_attack(mo),
            PainDie => self.a_pain_die(mo),
            Pain => self.a_pain(mo),
            Fall => self.a_fall(mo),
            Scream => self.a_scream(mo),
            XScream => self.a_xscream(mo),
            PlayerScream => self.a_player_scream(mo),
            Explode => self.a_explode(mo),
            BossDeath => self.a_boss_death(mo),
            KeenDie => self.a_keen_die(mo),
            Hoof => self.a_hoof(mo),
            Metal => self.a_metal(mo),
            BabyMetal => self.a_baby_metal(mo),
            BrainAwake => self.a_brain_awake(mo),
            BrainPain => self.a_brain_pain(mo),
            BrainExplode => self.a_brain_scream(mo),
            BrainExplodeAgain => self.a_brain_explode(mo),
            BrainDie => self.a_brain_die(mo),
            BrainSpit => self.a_brain_spit(mo),
            SpawnSound => self.a_spawn_sound(mo),
            SpawnFly => self.a_spawn_fly(mo),
            BfgSpray => self.a_bfg_spray(mo),
            _ => {} // weapon actions on objects do nothing
        }
    }
}
