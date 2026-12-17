// Object turns: movement, missiles, puffs, blood (chapter 04).
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;

impl Game {
    pub fn mobj_thinker(&mut self, mobj: i32) {
        let (momx, momy, flags) = {
            let m = self.mo(mobj);
            (m.momx, m.momy, m.flags)
        };
        if momx != 0 || momy != 0 || flags & MF_CHARGING != 0 {
            self.xy_movement(mobj);
            if self.mo(mobj).removed {
                return;
            }
        }
        let (z, floorz, momz) = {
            let m = self.mo(mobj);
            (m.z, m.floorz, m.momz)
        };
        if z != floorz || momz != 0 {
            self.z_movement(mobj);
            if self.mo(mobj).removed {
                return;
            }
        }
        let tics = self.mo(mobj).tics;
        if tics != -1 {
            let m = self.mom(mobj);
            m.tics -= 1;
            if m.tics == 0 {
                let st = m.state;
                let next = self.states[st as usize].next as i32;
                self.set_mobj_state(mobj, next);
            }
        } else {
            if self.mo(mobj).flags & MF_COUNTS_AS_KILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mom(mobj).movecount += 1;
            if self.mo(mobj).movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(mobj);
        }
    }

    pub fn xy_movement(&mut self, mo: i32) {
        {
            let m = self.mo(mo);
            if m.momx == 0 && m.momy == 0 {
                if m.flags & MF_CHARGING != 0 {
                    let ss = self.mobjinfo[m.type_].spawnstate;
                    let m = self.mom(mo);
                    m.flags &= !MF_CHARGING;
                    m.momx = 0;
                    m.momy = 0;
                    m.momz = 0;
                    self.set_mobj_state(mo, ss);
                }
                return;
            }
        }
        let player = self.mo(mo).player;
        let (xmove0, ymove0) = {
            let m = self.mom(mo);
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
            (m.momx, m.momy)
        };
        let mut xmove = xmove0;
        let mut ymove = ymove0;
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
                if self.mo(mo).player != -1 {
                    self.slide_move(mo);
                } else if self.mo(mo).flags & MF_MISSILE != 0 {
                    if self.ceilingline != -1 {
                        let bs = self.lv.lines[self.ceilingline as usize].backsector;
                        if bs != -1 && self.lv.sectors[bs as usize].ceilingpic == self.skyflatnum {
                            self.remove_mobj(mo);
                            return;
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    let m = self.mom(mo);
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slowing down
        if player != -1 && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            let m = self.mom(mo);
            m.momx = 0;
            m.momy = 0;
            return;
        }
        let m = self.mo(mo);
        if m.flags & (MF_MISSILE | MF_CHARGING) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                if m.floorz != self.lv.sectors[m.sector as usize].floorheight {
                    return;
                }
            }
        }
        if m.momx > -STOPSPEED
            && m.momx < STOPSPEED
            && m.momy > -STOPSPEED
            && m.momy < STOPSPEED
            && (player == -1
                || (self.players[player as usize].cmd.forwardmove == 0 && self.players[player as usize].cmd.sidemove == 0))
        {
            if player != -1 {
                let pmo = self.players[player as usize].mo;
                let st = self.mo(pmo).state;
                if ((st - S_PLAY_RUN1) as u32) < 4 {
                    self.set_mobj_state(pmo, S_PLAY);
                }
            }
            let m = self.mom(mo);
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = self.mom(mo);
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    pub fn z_movement(&mut self, mo: i32) {
        let player = self.mo(mo).player;
        {
            let (z, floorz) = (self.mo(mo).z, self.mo(mo).floorz);
            if player != -1 && z < floorz {
                let p = &mut self.players[player as usize];
                p.viewheight = p.viewheight.wrapping_sub(floorz.wrapping_sub(z));
                p.deltaviewheight = (VIEWHEIGHT.wrapping_sub(p.viewheight)) >> 3;
            }
        }
        {
            let m = self.mom(mo);
            m.z = m.z.wrapping_add(m.momz);
        }
        let (flags, target) = (self.mo(mo).flags, self.mo(mo).target);
        if flags & MF_FLOATS != 0 && target != -1 {
            if flags & MF_CHARGING == 0 && flags & MF_ADJUSTING_HEIGHT == 0 {
                let (tx, ty, tz) = (self.mo(target).x, self.mo(target).y, self.mo(target).z);
                let m = self.mom(mo);
                let dist = approx_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
                let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                }
            }
        }
        let ultimate = self.ultimate;
        if self.mo(mo).z <= self.mo(mo).floorz {
            if ultimate && self.mo(mo).flags & MF_CHARGING != 0 {
                let m = self.mom(mo);
                m.momz = m.momz.wrapping_neg();
            }
            if self.mo(mo).momz < 0 {
                let momz = self.mo(mo).momz;
                if player != -1 && momz < -GRAVITY * 8 {
                    self.players[player as usize].deltaviewheight = momz >> 3;
                }
                self.mom(mo).momz = 0;
            }
            {
                let m = self.mom(mo);
                m.z = m.floorz;
                if !ultimate && m.flags & MF_CHARGING != 0 {
                    m.momz = m.momz.wrapping_neg();
                }
            }
            let f = self.mo(mo).flags;
            if f & MF_MISSILE != 0 && f & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mo(mo).flags & MF_NO_GRAVITY == 0 {
            let m = self.mom(mo);
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = self.mo(mo);
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let m = self.mom(mo);
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_CHARGING != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
            }
        }
    }

    pub fn nightmare_respawn(&mut self, mobj: i32) {
        let sp = self.mo(mobj).spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mobj, x, y) {
            return;
        }
        let (mx, my, sec) = (self.mo(mobj).x, self.mo(mobj).y, self.mo(mobj).sector);
        let fh = self.lv.sectors[sec as usize].floorheight;
        self.spawn_mobj(mx, my, fh, MT_TFOG);
        let ss = self.point_in_subsector(x, y);
        let fh2 = self.lv.sectors[self.lv.subsectors[ss].sector as usize].floorheight;
        self.spawn_mobj(x, y, fh2, MT_TFOG);
        let t = self.mo(mobj).type_;
        let z = if self.mobjinfo[t].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, t);
        {
            let m = self.mom(mo);
            m.spawnpoint = sp;
            m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
            if sp.options & 8 != 0 {
                m.flags |= MF_AMBUSH;
            }
            m.reactiontime = 18;
        }
        self.remove_mobj(mobj);
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.itemrespawnque.is_empty() {
            return;
        }
        if self.leveltime - self.itemrespawnque[0].1 < 30 * 35 {
            return;
        }
        let mt = self.itemrespawnque[0].0;
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fh = self.lv.sectors[self.lv.subsectors[ss].sector as usize].floorheight;
        self.spawn_mobj(x, y, fh, MT_IFOG);
        let mut i = usize::MAX;
        for (k, info) in self.mobjinfo.iter().enumerate() {
            if info.doomednum == mt.type_ as i32 {
                i = k;
                break;
            }
        }
        if i == usize::MAX {
            crate::wad::fatal("P_RespawnSpecials: unknown thing");
        }
        let z = if self.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        let m = self.mom(mo);
        m.spawnpoint = mt;
        m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.itemrespawnque.remove(0);
    }

    pub fn explode_missile(&mut self, mo: i32) {
        {
            let m = self.mom(mo);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let t = self.mo(mo).type_;
        let ds = self.mobjinfo[t].deathstate;
        self.set_mobj_state(mo, ds);
        let r = self.p_random() & 3;
        let m = self.mom(mo);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mom(th).momz = FRACUNIT;
        let r = self.p_random() & 3;
        {
            let m = self.mom(th);
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, 95);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mom(th).momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        {
            let m = self.mom(th);
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        if damage <= 12 && damage >= 9 {
            self.set_mobj_state(th, 91);
        } else if damage < 9 {
            self.set_mobj_state(th, 92);
        }
    }

    pub fn check_missile_spawn(&mut self, th: i32) {
        let r = self.p_random() & 3;
        let (x, y) = {
            let m = self.mom(th);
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

    pub fn spawn_missile(&mut self, source: i32, dest: i32, type_: usize) -> i32 {
        let (sx, sy, sz) = (self.mo(source).x, self.mo(source).y, self.mo(source).z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        self.mom(th).target = source;
        // dest may be -1 only in odd cases (handled by callers)
        let (dx, dy, dz, dflags) = if dest == -1 {
            (0, 0, 0, 0)
        } else {
            let d = self.mo(dest);
            (d.x, d.y, d.z, d.flags)
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 {
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let speed = self.mobjinfo[type_].speed;
        let m = self.mom(th);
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

    pub fn spawn_player_missile(&mut self, source: i32, type_: usize) {
        let sangle = self.mo(source).angle;
        let mut an = sangle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget == -1 {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget == -1 {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget == -1 {
                an = sangle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mo(source).x, self.mo(source).y, self.mo(source).z.wrapping_add(32 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, type_);
        let speed = self.mobjinfo[type_].speed;
        let m = self.mom(th);
        m.target = source;
        m.angle = an;
        m.momx = fixed_mul(speed, cos_a(an));
        m.momy = fixed_mul(speed, sin_a(an));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }
}

#[allow(dead_code)]
pub fn action_name(a: Action) -> &'static str {
    let _ = a;
    ""
}
