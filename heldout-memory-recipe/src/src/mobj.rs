// p_mobj.c
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::maputl::*;
use crate::tables::*;

pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;

impl Game {
    pub fn p_set_mobj_state(&mut self, mo: MobjId, mut state: usize) -> bool {
        loop {
            if state == S_NULL {
                self.mobjs[mo].state = S_NULL;
                self.p_remove_mobj(mo);
                return false;
            }
            let st = self.states[state];
            {
                let m = &mut self.mobjs[mo];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.call_mobj_action(st.action, mo);
            }
            state = st.nextstate;
            if self.mobjs[mo].tics != 0 {
                break;
            }
        }
        true
    }

    pub fn p_explode_missile(&mut self, mo: MobjId) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0; m.momy = 0; m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[mo].type_].deathstate;
        self.p_set_mobj_state(mo, ds);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        m.flags &= !MF_MISSILE;
        let snd = self.mobjinfo[m.type_].deathsound;
        if snd != 0 {
            self.s_start_sound(Some(mo), snd);
        }
    }

    pub fn p_xy_movement(&mut self, mo: MobjId) {
        if self.mobjs[mo].momx == 0 && self.mobjs[mo].momy == 0 {
            if self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0; m.momy = 0; m.momz = 0;
                let ss = self.mobjinfo[m.type_].spawnstate;
                self.p_set_mobj_state(mo, ss);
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
                ptryx = self.mobjs[mo].x + xmove / 2;
                ptryy = self.mobjs[mo].y + ymove / 2;
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[mo].x + xmove;
                ptryy = self.mobjs[mo].y + ymove;
                xmove = 0;
                ymove = 0;
            }
            if !self.p_try_move(mo, ptryx, ptryy) {
                if self.mobjs[mo].player.is_some() {
                    self.p_slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.lv.lines[cl].backsector {
                            if self.lv.sectors[bs].ceilingpic == self.r.skyflatnum {
                                self.p_remove_mobj(mo);
                                return;
                            }
                        }
                    }
                    self.p_explode_missile(mo);
                } else {
                    self.mobjs[mo].momx = 0;
                    self.mobjs[mo].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 { break; }
        }
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[mo].momx = 0;
                self.mobjs[mo].momy = 0;
                return;
            }
        }
        let m = &self.mobjs[mo];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 { return; }
        if m.z > m.floorz { return; }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.lv.subsectors[m.subsector].sector;
                if m.floorz != self.lv.sectors[sec].floorheight { return; }
            }
        }
        let still = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && still {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let st = self.mobjs[pmo].state;
                    if st.wrapping_sub(S_PLAY_RUN1) < 4 {
                        self.p_set_mobj_state(pmo, S_PLAY);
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

    pub fn p_z_movement(&mut self, mo: MobjId) {
        if let Some(p) = self.mobjs[mo].player {
            let m = &self.mobjs[mo];
            if m.z < m.floorz {
                let d = m.floorz - m.z;
                let pl = &mut self.players[p];
                pl.viewheight -= d;
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[mo];
            m.z = m.z.wrapping_add(m.momz);
        }
        if self.mobjs[mo].flags & MF_FLOAT != 0 {
            if let Some(t) = self.mobjs[mo].target {
                let m = &self.mobjs[mo];
                if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                    let tm = &self.mobjs[t];
                    let dist = aprox_distance(m.x.wrapping_sub(tm.x), m.y.wrapping_sub(tm.y));
                    let delta = (tm.z + (m.height >> 1)) - m.z;
                    if delta < 0 && dist < -(delta.wrapping_mul(3)) {
                        self.mobjs[mo].z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mobjs[mo].z += FLOATSPEED;
                    }
                }
            }
        }
        let correct_bounce = self.gamemode == GameMode::Retail;
        if self.mobjs[mo].z <= self.mobjs[mo].floorz {
            if correct_bounce && self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                self.mobjs[mo].momz = -self.mobjs[mo].momz;
            }
            if self.mobjs[mo].momz < 0 {
                if let Some(p) = self.mobjs[mo].player {
                    if self.mobjs[mo].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[mo].momz >> 3;
                        self.s_start_sound(Some(mo), SFX_OOF);
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            self.mobjs[mo].z = self.mobjs[mo].floorz;
            if !correct_bounce && self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                self.mobjs[mo].momz = -self.mobjs[mo].momz;
            }
            let f = self.mobjs[mo].flags;
            if f & MF_MISSILE != 0 && f & MF_NOCLIP == 0 {
                self.p_explode_missile(mo);
                return;
            }
        } else if self.mobjs[mo].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 { m.momz = -GRAVITY * 2; } else { m.momz -= GRAVITY; }
        }
        if self.mobjs[mo].z + self.mobjs[mo].height > self.mobjs[mo].ceilingz {
            let m = &mut self.mobjs[mo];
            if m.momz > 0 { m.momz = 0; }
            m.z = m.ceilingz - m.height;
            if m.flags & MF_SKULLFLY != 0 { m.momz = -m.momz; }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.p_explode_missile(mo);
            }
        }
    }

    pub fn p_nightmare_respawn(&mut self, mobj: MobjId) {
        let sp = self.mobjs[mobj].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.p_check_position(mobj, x, y) {
            return;
        }
        let m = &self.mobjs[mobj];
        let fh = self.lv.sectors[self.lv.subsectors[m.subsector].sector].floorheight;
        let (mx, my) = (m.x, m.y);
        let mo = self.p_spawn_mobj(mx, my, fh, MT_TFOG);
        self.s_start_sound(Some(mo), SFX_TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fh = self.lv.sectors[self.lv.subsectors[ss].sector].floorheight;
        let mo = self.p_spawn_mobj(x, y, fh, MT_TFOG);
        self.s_start_sound(Some(mo), SFX_TELEPT);
        let t = self.mobjs[mobj].type_;
        let z = if self.mobjinfo[t].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.p_spawn_mobj(x, y, z, t);
        self.mobjs[mo].spawnpoint = sp;
        self.mobjs[mo].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 { // MTF_AMBUSH (mapthing flag 8), not MF_AMBUSH
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
        self.mobjs[mo].reactiontime = 18;
        self.p_remove_mobj(mobj);
    }

    pub fn p_mobj_thinker(&mut self, mo: MobjId) {
        {
            let m = &self.mobjs[mo];
            if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
                self.p_xy_movement(mo);
                if self.mobjs[mo].removed { return; }
            }
        }
        {
            let m = &self.mobjs[mo];
            if m.z != m.floorz || m.momz != 0 {
                self.p_z_movement(mo);
                if self.mobjs[mo].removed { return; }
            }
        }
        if self.mobjs[mo].tics != -1 {
            self.mobjs[mo].tics -= 1;
            if self.mobjs[mo].tics == 0 {
                let ns = self.states[self.mobjs[mo].state].nextstate;
                if !self.p_set_mobj_state(mo, ns) { return; }
            }
        } else {
            if self.mobjs[mo].flags & MF_COUNTKILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mobjs[mo].movecount += 1;
            if self.mobjs[mo].movecount < 12 * 35 { return; }
            if self.leveltime & 31 != 0 { return; }
            if self.p_random() > 4 { return; }
            self.p_nightmare_respawn(mo);
        }
    }

    pub fn p_spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.mobjinfo[type_];
        let id = self.mobjs.len();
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
        self.mobjs.push(m);
        self.mobjs[id].lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate];
        {
            let m = &mut self.mobjs[id];
            m.state = info.spawnstate;
            m.tics = st.tics;
            m.sprite = st.sprite;
            m.frame = st.frame;
        }
        self.set_thing_position(id);
        let sec = self.lv.subsectors[self.mobjs[id].subsector].sector;
        let (fh, ch) = (self.lv.sectors[sec].floorheight, self.lv.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[id];
        m.floorz = fh;
        m.ceilingz = ch;
        if z == ONFLOORZ {
            m.z = m.floorz;
        } else if z == ONCEILINGZ {
            m.z = m.ceilingz - info.height;
        } else {
            m.z = z;
        }
        let t = self.add_thinker(Thinker::Mobj(id));
        self.mobjs[id].thinker = t;
        id
    }

    pub fn p_remove_mobj(&mut self, mo: MobjId) {
        if self.mobjs[mo].removed {
            return;
        }
        let m = &self.mobjs[mo];
        if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.type_ != MT_INV && m.type_ != MT_INS {
            self.itemrespawnque[self.iquehead] = m.spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.unset_thing_position(mo);
        self.s_stop_sound(mo);
        let t = self.mobjs[mo].thinker;
        self.remove_thinker(t);
        self.mobjs[mo].removed = true;
    }

    pub fn p_respawn_specials(&mut self) {
        if self.deathmatch != 2 { return; }
        if self.iquehead == self.iquetail { return; }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 { return; }
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fh = self.lv.sectors[self.lv.subsectors[ss].sector].floorheight;
        let mo = self.p_spawn_mobj(x, y, fh, MT_IFOG);
        self.s_start_sound(Some(mo), SFX_ITMBK);
        if let Some(i) = self.mobjinfo.iter().position(|m| m.doomednum == mt.type_ as i32) {
            let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
            let mo = self.p_spawn_mobj(x, y, z, i);
            self.mobjs[mo].spawnpoint = mt;
            self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        }
        self.iquetail = (self.iquetail + 1) & 127;
    }

    pub fn p_spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let r1 = self.p_random();
        let r2 = self.p_random();
        let z = z.wrapping_add((r1 - r2) << 10);
        let th = self.p_spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        if self.attackrange == MELEERANGE {
            self.p_set_mobj_state(th, S_PUFF3);
        }
    }

    pub fn p_spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let r1 = self.p_random();
        let r2 = self.p_random();
        let z = z.wrapping_add((r1 - r2) << 10);
        let th = self.p_spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        if damage <= 12 && damage >= 9 {
            self.p_set_mobj_state(th, S_BLOOD2);
        } else if damage < 9 {
            self.p_set_mobj_state(th, S_BLOOD3);
        }
    }

    pub fn p_check_missile_spawn(&mut self, th: MobjId) {
        let r = self.p_random() & 3;
        {
            let m = &mut self.mobjs[th];
            m.tics -= r;
            if m.tics < 1 { m.tics = 1; }
            m.x += m.momx >> 1;
            m.y += m.momy >> 1;
            m.z += m.momz >> 1;
        }
        let (x, y) = (self.mobjs[th].x, self.mobjs[th].y);
        if !self.p_try_move(th, x, y) {
            self.p_explode_missile(th);
        }
    }

    pub fn p_spawn_missile(&mut self, source: MobjId, dest: MobjId, type_: usize) -> MobjId {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.p_spawn_mobj(sx, sy, sz + 4 * 8 * FRACUNIT, type_);
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 {
            self.s_start_sound(Some(th), ss);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z, self.mobjs[dest].flags);
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 {
            let r1 = self.p_random();
            let r2 = self.p_random();
            an = an.wrapping_add(((r1 - r2) << 20) as u32);
        }
        let speed = self.mobjinfo[type_].speed;
        self.mobjs[th].angle = an;
        let fa = (an >> ANGLETOFINESHIFT) as usize;
        self.mobjs[th].momx = fixed_mul(speed, finecosine(fa));
        self.mobjs[th].momy = fixed_mul(speed, finesine(fa));
        let mut dist = aprox_distance(dx - sx, dy - sy);
        dist /= speed;
        if dist < 1 { dist = 1; }
        self.mobjs[th].momz = (dz - sz) / dist;
        self.p_check_missile_spawn(th);
        th
    }

    pub fn p_spawn_player_missile(&mut self, source: MobjId, type_: usize) {
        let mut an = self.mobjs[source].angle;
        let mut slope = self.p_aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.p_aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.p_aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mobjs[source].angle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z + 4 * 8 * FRACUNIT);
        let th = self.p_spawn_mobj(x, y, z, type_);
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 {
            self.s_start_sound(Some(th), ss);
        }
        let speed = self.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine((an >> ANGLETOFINESHIFT) as usize));
        m.momy = fixed_mul(speed, finesine((an >> ANGLETOFINESHIFT) as usize));
        m.momz = fixed_mul(speed, slope);
        self.p_check_missile_spawn(th);
    }
}
