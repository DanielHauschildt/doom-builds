//! Map object movement, spawning and state changes (p_mobj.c).
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

pub const GRAVITY: i32 = FU;
pub const MAXMOVE: i32 = 30 * FU;
pub const FLOATSPEED: i32 = 4 * FU;
const FRICTION: i32 = 0xe800;
const STOPSPEED: i32 = 0x1000;
pub const MELEERANGE: i32 = 64 * FU;

impl Game {
    /// Returns false if the mobj was removed.
    pub fn set_mobj_state(&mut self, mo: usize, mut state: i32) -> bool {
        let mut cycles = 0;
        loop {
            if state == S_NULL {
                self.m[mo].state = S_NULL;
                self.remove_mobj(mo);
                return false;
            }
            let st = self.res.states[state as usize];
            let m = &mut self.m[mo];
            m.state = state;
            m.tics = st.tics;
            m.sprite = st.sprite;
            m.frame = st.frame;
            if st.action != A::None {
                self.mobj_action(mo, st.action);
            }
            state = st.next;
            cycles += 1;
            if cycles > 1_000_000 {
                panic!("P_SetMobjState: Infinite state cycle detected!");
            }
            if self.m[mo].tics != 0 {
                return true;
            }
        }
    }

    fn explode_missile(&mut self, mo: usize) {
        let m = &mut self.m[mo];
        m.momx = 0;
        m.momy = 0;
        m.momz = 0;
        let info = self.res.mobjinfo[self.m[mo].typ as usize];
        self.set_mobj_state(mo, info.deathstate);
        self.shorten_tics(mo, 3);
        self.m[mo].flags &= !MF_MISSILE;
        if info.deathsound != 0 {
            self.sound_mo(mo, info.deathsound);
        }
    }

    /// Randomly advance the current state a little: `tics -= P_Random() & mask`, at least 1.
    pub fn shorten_tics(&mut self, mo: usize, mask: i32) {
        let r = self.random() & mask;
        let m = &mut self.m[mo];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    fn xy_movement(&mut self, mo: usize) {
        if self.m[mo].momx == 0 && self.m[mo].momy == 0 {
            if self.m[mo].flags & MF_SKULLFLY != 0 {
                // the skull slammed into something
                let m = &mut self.m[mo];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let s = self.res.mobjinfo[self.m[mo].typ as usize].spawnstate;
                self.set_mobj_state(mo, s);
            }
            return;
        }
        let player = self.m[mo].player;
        let m = &mut self.m[mo];
        m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
        m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        let mut xmove = m.momx;
        let mut ymove = m.momy;
        loop {
            let (px, py);
            let m = &self.m[mo];
            // only large positive moves are split, as in the original
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                px = m.x.wrapping_add(xmove / 2);
                py = m.y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                px = m.x.wrapping_add(xmove);
                py = m.y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, px, py) {
                if self.m[mo].player >= 0 {
                    self.slide_move(mo);
                } else if self.m[mo].flags & MF_MISSILE != 0 {
                    if self.ceilingline != NIL {
                        let b = self.lines[self.ceilingline].back;
                        if b != NIL && self.sectors[b].ceilingpic == self.res.skyflat {
                            // don't explode against the sky
                            self.remove_mobj(mo);
                            return;
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    self.m[mo].momx = 0;
                    self.m[mo].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slow down
        if player >= 0 && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            self.m[mo].momx = 0;
            self.m[mo].momy = 0;
            return;
        }
        let m = &self.m[mo];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            // do not stop sliding if halfway off a step with some momentum
            let q = FU / 4;
            if (m.momx > q || m.momx < -q || m.momy > q || m.momy < -q)
                && m.floorz != self.sectors[self.subsectors[m.subsector].sector].floorheight
            {
                return;
            }
        }
        let idle = player < 0 || {
            let c = &self.players[player as usize].cmd;
            c.forwardmove == 0 && c.sidemove == 0
        };
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && idle {
            // if in a walking frame, stop moving
            if player >= 0 {
                let pm = self.players[player as usize].mo;
                if (S_PLAY_RUN1..S_PLAY_RUN1 + 4).contains(&self.m[pm].state) {
                    self.set_mobj_state(pm, S_PLAY);
                }
            }
            self.m[mo].momx = 0;
            self.m[mo].momy = 0;
        } else {
            let m = &mut self.m[mo];
            m.momx = fmul(m.momx, FRICTION);
            m.momy = fmul(m.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, mo: usize) {
        let player = self.m[mo].player;
        // check for smooth step up
        if player >= 0 && self.m[mo].z < self.m[mo].floorz {
            let d = self.m[mo].floorz - self.m[mo].z;
            let p = &mut self.players[player as usize];
            p.viewheight -= d;
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        self.m[mo].z = self.m[mo].z.wrapping_add(self.m[mo].momz);
        let tg = self.m[mo].target;
        if self.m[mo].flags & MF_FLOAT != 0 && tg != NIL && self.m[mo].flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            // float down towards target if too close
            let (tx, ty, tz) = (self.m[tg].x, self.m[tg].y, self.m[tg].z);
            let m = &mut self.m[mo];
            let dist = aprox_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
            let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
            if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                m.z -= FLOATSPEED;
            } else if delta > 0 && dist < delta.wrapping_mul(3) {
                m.z += FLOATSPEED;
            }
        }
        // clip movement
        let correct_bounce = self.res.ultimate;
        if self.m[mo].z <= self.m[mo].floorz {
            let m = &mut self.m[mo];
            if correct_bounce && m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.momz < 0 {
                if player >= 0 && m.momz < -GRAVITY * 8 {
                    // squat down after hitting the ground hard
                    self.players[player as usize].deltaviewheight = m.momz >> 3;
                    self.sound_mo(mo, sfx_oof);
                }
                self.m[mo].momz = 0;
            }
            let m = &mut self.m[mo];
            m.z = m.floorz;
            // DOOM II v1.9 reverses the momentum too late for it to have the intended effect
            if !correct_bounce && m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.m[mo].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.m[mo];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &mut self.m[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            // hit the ceiling
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz - m.height;
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mo: usize) {
        let sp = self.m[mo].spawnpoint;
        let x = sp.x << 16;
        let y = sp.y << 16;
        if !self.check_position(mo, x, y) {
            return; // something is occupying its position
        }
        let z = self.sectors[self.subsectors[self.m[mo].subsector].sector].floorheight;
        let f = self.spawn_mobj(self.m[mo].x, self.m[mo].y, z, MT_TFOG);
        self.sound_mo(f, sfx_telept);
        let ss = self.point_in_subsector(x, y);
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, z, MT_TFOG);
        self.sound_mo(f, sfx_telept);
        let typ = self.m[mo].typ;
        let z = if self.res.mobjinfo[typ as usize].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, typ);
        let m = &mut self.m[n];
        m.spawnpoint = sp;
        m.angle = ANG45.wrapping_mul((sp.angle / 45) as u32);
        if sp.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
        m.reactiontime = 18;
        self.remove_mobj(mo);
    }

    pub fn mobj_thinker(&mut self, mo: usize) {
        let m = &self.m[mo];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
            self.xy_movement(mo);
            if self.is_removed(mo) {
                return;
            }
        }
        if self.m[mo].z != self.m[mo].floorz || self.m[mo].momz != 0 {
            self.z_movement(mo);
            if self.is_removed(mo) {
                return;
            }
        }
        if self.m[mo].tics != -1 {
            self.m[mo].tics -= 1;
            if self.m[mo].tics == 0 {
                let next = self.res.states[self.m[mo].state as usize].next;
                self.set_mobj_state(mo, next);
            }
        } else {
            // check for nightmare respawn
            if self.m[mo].flags & MF_COUNTKILL == 0 || !self.respawnmonsters {
                return;
            }
            self.m[mo].movecount += 1;
            if self.m[mo].movecount < 12 * 35 || self.leveltime & 31 != 0 || self.random() > 4 {
                return;
            }
            self.nightmare_respawn(mo);
        }
    }

    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: i32) -> usize {
        let info = self.res.mobjinfo[typ as usize];
        let i = self.m.len();
        let st = self.res.states[info.spawnstate as usize];
        self.m.push(Mobj {
            typ,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            reactiontime: if self.gameskill != 4 { info.reactiontime } else { 0 },
            state: info.spawnstate,
            tics: st.tics,
            sprite: st.sprite,
            frame: st.frame,
            ..Mobj::default()
        });
        self.m[i].lastlook = self.random() % 4;
        self.set_thing_position(i);
        let s = &self.sectors[self.subsectors[self.m[i].subsector].sector];
        let m = &mut self.m[i];
        m.floorz = s.floorheight;
        m.ceilingz = s.ceilingheight;
        m.z = match z {
            ONFLOORZ => m.floorz,
            ONCEILINGZ => m.ceilingz - info.height,
            z => z,
        };
        let t = self.add_thinker(Obj::Mobj(i));
        self.m[i].th = t;
        i
    }

    pub fn remove_mobj(&mut self, mo: usize) {
        let m = &self.m[mo];
        if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.typ != MT_INV && m.typ != MT_INS {
            self.itemque.push_back((m.spawnpoint, self.leveltime));
            // the queue holds 127 items, the oldest one is lost
            if self.itemque.len() > 127 {
                self.itemque.pop_front();
            }
        }
        self.unset_thing_position(mo);
        self.remove_thinker(self.m[mo].th);
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(mt, time)) = self.itemque.front() else { return };
        if self.leveltime - time < 30 * 35 {
            return;
        }
        let x = mt.x << 16;
        let y = mt.y << 16;
        let ss = self.point_in_subsector(x, y);
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, z, MT_IFOG);
        self.sound_mo(f, sfx_itmbk);
        if let Some(i) = self.res.mobjinfo.iter().position(|t| t.doomednum == mt.typ) {
            let z = if self.res.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
            let n = self.spawn_mobj(x, y, z, i as i32);
            self.m[n].spawnpoint = mt;
            self.m[n].angle = ANG45.wrapping_mul((mt.angle / 45) as u32);
        }
        self.itemque.pop_front();
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        if mt.typ == 0 {
            return;
        }
        let n = mt.typ as usize - 1;
        if !self.playeringame[n] {
            return;
        }
        if self.players[n].playerstate == PST_REBORN {
            self.player_reborn(n);
        }
        let mo = self.spawn_mobj(mt.x << 16, mt.y << 16, ONFLOORZ, MT_PLAYER);
        let m = &mut self.m[mo];
        // set color translations for player sprites
        if mt.typ > 1 {
            m.flags |= (mt.typ - 1) << 26;
        }
        m.angle = ANG45.wrapping_mul((mt.angle / 45) as u32);
        m.player = n as i32;
        let p = &mut self.players[n];
        m.health = p.health;
        p.mo = mo;
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(n);
        if self.deathmatch != 0 {
            self.players[n].cards = [true; 6];
        }
        if n == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.typ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mt);
            }
            return;
        }
        if mt.typ <= 0 {
            return;
        }
        if mt.typ <= 4 {
            // save spots for respawning in network games
            self.playerstarts[mt.typ as usize - 1] = mt;
            if self.deathmatch == 0 {
                self.spawn_player(mt);
            }
            return;
        }
        // check for appropriate skill level
        if !self.netgame && mt.options & 16 != 0 {
            return;
        }
        let bit = match self.gameskill {
            0 => 1,
            4 => 4,
            s => 1 << (s - 1),
        };
        if mt.options & bit == 0 {
            return;
        }
        let i = self.res.mobjinfo.iter().position(|t| t.doomednum == mt.typ)
            .unwrap_or_else(|| panic!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y));
        let flags = self.res.mobjinfo[i].flags;
        if self.deathmatch != 0 && flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i as i32 == MT_SKULL || flags & MF_COUNTKILL != 0) {
            return;
        }
        let z = if flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(mt.x << 16, mt.y << 16, z, i as i32);
        self.m[mo].spawnpoint = mt;
        if self.m[mo].tics > 0 {
            self.m[mo].tics = 1 + (self.random() % self.m[mo].tics);
        }
        let m = &mut self.m[mo];
        if m.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if m.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        m.angle = ANG45.wrapping_mul((mt.angle / 45) as u32);
        if mt.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    pub fn spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z.wrapping_add(self.subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.m[th].momz = FU;
        self.shorten_tics(th, 3);
        // don't make punches spark on the wall
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, S_PUFF3);
        }
    }

    pub fn spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z.wrapping_add(self.subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.m[th].momz = FU * 2;
        self.shorten_tics(th, 3);
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, S_BLOOD2);
        } else if damage < 9 {
            self.set_mobj_state(th, S_BLOOD3);
        }
    }

    /// Moves the missile forward a bit and possibly explodes it right there.
    fn check_missile_spawn(&mut self, th: usize) {
        self.shorten_tics(th, 3);
        let m = &mut self.m[th];
        // move a little forward so an angle can be computed if it immediately explodes
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    pub fn spawn_missile(&mut self, source: usize, dest: usize, typ: i32) -> usize {
        let (sx, sy, sz) = (self.m[source].x, self.m[source].y, self.m[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FU), typ);
        let info = self.res.mobjinfo[typ as usize];
        if info.seesound != 0 {
            self.sound_mo(th, info.seesound);
        }
        self.m[th].target = source;
        let (dx, dy, dz) = (self.m[dest].x, self.m[dest].y, self.m[dest].z);
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if self.m[dest].flags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.subrandom() << 20) as u32); // fuzzy player
        }
        let dist = (aprox_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy)) / info.speed).max(1);
        let m = &mut self.m[th];
        m.angle = an;
        m.momx = fmul(info.speed, fcos(fa(an)));
        m.momy = fmul(info.speed, fsin(fa(an)));
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: usize, typ: i32) {
        // see which target is to be aimed at
        let mut an = self.m[source].angle;
        let range = 16 * 64 * FU;
        let mut slope = self.aim_line_attack(source, an, range);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, range);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, range);
            }
            if self.linetarget == NIL {
                an = self.m[source].angle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.m[source].x, self.m[source].y, self.m[source].z.wrapping_add(32 * FU));
        let th = self.spawn_mobj(x, y, z, typ);
        let info = self.res.mobjinfo[typ as usize];
        if info.seesound != 0 {
            self.sound_mo(th, info.seesound);
        }
        let m = &mut self.m[th];
        m.target = source;
        m.angle = an;
        m.momx = fmul(info.speed, fcos(fa(an)));
        m.momy = fmul(info.speed, fsin(fa(an)));
        m.momz = fmul(info.speed, slope);
        self.check_missile_spawn(th);
    }
}
