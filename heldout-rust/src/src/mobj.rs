// Map objects (spec ch. 04 p_mobj.c)
use crate::defs::*;
use crate::game::*;
use crate::info::*;

impl Game {
    pub fn set_mobj_state(&mut self, m: usize, mut state: i32) -> bool {
        loop {
            if state == S_NULL {
                self.mobjs[m].state = S_NULL;
                self.remove_mobj(m);
                return false;
            }
            let st = self.states[state as usize];
            {
                let mo = &mut self.mobjs[m];
                mo.state = state;
                mo.tics = st.tics;
                mo.sprite = st.sprite;
                mo.frame = st.frame;
            }
            if st.action != Action::None {
                self.call_mobj_action(st.action, m);
            }
            state = st.nextstate;
            if self.mobjs[m].tics != 0 { break; }
        }
        true
    }

    pub fn explode_missile(&mut self, m: usize) {
        {
            let mo = &mut self.mobjs[m];
            mo.momx = 0; mo.momy = 0; mo.momz = 0;
        }
        let ds = self.info(m).deathstate;
        self.set_mobj_state(m, ds);
        let r = self.p_random() & 3;
        let mo = &mut self.mobjs[m];
        mo.tics -= r;
        if mo.tics < 1 { mo.tics = 1; }
        mo.flags &= !MF_MISSILE;
        let snd = self.info(m).deathsound;
        if snd != 0 { self.mobj_sound(m, snd); }
    }

    pub fn mobj_thinker(&mut self, m: usize) {
        {
            let mo = &self.mobjs[m];
            if mo.momx != 0 || mo.momy != 0 || (mo.flags & MF_SKULLFLY) != 0 {
                self.xy_movement(m);
                if self.mobjs[m].removed { return; }
            }
        }
        {
            let mo = &self.mobjs[m];
            if mo.z != mo.floorz || mo.momz != 0 {
                self.z_movement(m);
                if self.mobjs[m].removed { return; }
            }
        }
        if self.mobjs[m].tics != -1 {
            self.mobjs[m].tics -= 1;
            if self.mobjs[m].tics == 0 {
                let ns = self.states[self.mobjs[m].state as usize].nextstate;
                if !self.set_mobj_state(m, ns) { return; }
            }
        } else {
            if self.mobjs[m].flags & MF_COUNTKILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mobjs[m].movecount += 1;
            if self.mobjs[m].movecount < 12 * 35 { return; }
            if self.leveltime & 31 != 0 { return; }
            if self.p_random() > 4 { return; }
            self.nightmare_respawn(m);
        }
    }

    fn xy_movement(&mut self, m: usize) {
        if self.mobjs[m].momx == 0 && self.mobjs[m].momy == 0 {
            if self.mobjs[m].flags & MF_SKULLFLY != 0 {
                let mo = &mut self.mobjs[m];
                mo.flags &= !MF_SKULLFLY;
                mo.momx = 0; mo.momy = 0; mo.momz = 0;
                let ss = self.info(m).spawnstate;
                self.set_mobj_state(m, ss);
            }
            return;
        }
        let player = self.mobjs[m].player;
        {
            let mo = &mut self.mobjs[m];
            if mo.momx > MAXMOVE { mo.momx = MAXMOVE; } else if mo.momx < -MAXMOVE { mo.momx = -MAXMOVE; }
            if mo.momy > MAXMOVE { mo.momy = MAXMOVE; } else if mo.momy < -MAXMOVE { mo.momy = -MAXMOVE; }
        }
        let mut xmove = self.mobjs[m].momx;
        let mut ymove = self.mobjs[m].momy;
        loop {
            let (ptryx, ptryy);
            let (mx, my) = (self.mobjs[m].x, self.mobjs[m].y);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = mx.wrapping_add(xmove / 2);
                ptryy = my.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = mx.wrapping_add(xmove);
                ptryy = my.wrapping_add(ymove);
                xmove = 0; ymove = 0;
            }
            if !self.try_move(m, ptryx, ptryy) {
                if self.mobjs[m].player.is_some() {
                    self.slide_move(m);
                } else if self.mobjs[m].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.lines[cl].backsector {
                            if self.sectors[bs].ceilingpic == self.skyflatnum {
                                self.remove_mobj(m);
                                return;
                            }
                        }
                    }
                    self.explode_missile(m);
                } else {
                    self.mobjs[m].momx = 0;
                    self.mobjs[m].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 { break; }
        }
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[m].momx = 0; self.mobjs[m].momy = 0;
                return;
            }
        }
        let mo = &self.mobjs[m];
        if mo.flags & (MF_MISSILE | MF_SKULLFLY) != 0 { return; }
        if mo.z > mo.floorz { return; }
        if mo.flags & MF_CORPSE != 0 {
            if mo.momx > FRACUNIT / 4 || mo.momx < -FRACUNIT / 4 || mo.momy > FRACUNIT / 4 || mo.momy < -FRACUNIT / 4 {
                let sec = self.subsectors[mo.subsector].sector;
                if mo.floorz != self.sectors[sec].floorheight { return; }
            }
        }
        let stop = mo.momx > -STOPSPEED && mo.momx < STOPSPEED && mo.momy > -STOPSPEED && mo.momy < STOPSPEED
            && match player { None => true, Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0 };
        if stop {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    if ((self.mobjs[pmo].state - S_PLAY_RUN1) as u32) < 4 {
                        self.set_mobj_state(pmo, S_PLAY);
                    }
                }
            }
            self.mobjs[m].momx = 0;
            self.mobjs[m].momy = 0;
        } else {
            let mo = &mut self.mobjs[m];
            mo.momx = fixed_mul(mo.momx, FRICTION);
            mo.momy = fixed_mul(mo.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, m: usize) {
        if let Some(p) = self.mobjs[m].player {
            let mo = &self.mobjs[m];
            if mo.z < mo.floorz {
                let d = mo.floorz.wrapping_sub(mo.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        {
            let mo = &mut self.mobjs[m];
            mo.z = mo.z.wrapping_add(mo.momz);
        }
        let (flags, target) = (self.mobjs[m].flags, self.mobjs[m].target);
        if flags & MF_FLOAT != 0 {
            if let Some(t) = target {
                if flags & MF_SKULLFLY == 0 && flags & MF_INFLOAT == 0 {
                    let (tx, ty, tz) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z);
                    let mo = &mut self.mobjs[m];
                    let dist = aprox_distance(mo.x.wrapping_sub(tx), mo.y.wrapping_sub(ty));
                    let delta = tz.wrapping_add(mo.height >> 1).wrapping_sub(mo.z);
                    if delta < 0 && dist < -(delta.wrapping_mul(3)) { mo.z -= FLOATSPEED; }
                    else if delta > 0 && dist < delta.wrapping_mul(3) { mo.z += FLOATSPEED; }
                }
            }
        }
        let ult = self.gameversion >= EXE_ULTIMATE;
        if self.mobjs[m].z <= self.mobjs[m].floorz {
            if ult && self.mobjs[m].flags & MF_SKULLFLY != 0 { self.mobjs[m].momz = -self.mobjs[m].momz; }
            if self.mobjs[m].momz < 0 {
                if let Some(p) = self.mobjs[m].player {
                    if self.mobjs[m].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[m].momz >> 3;
                        self.mobj_sound(m, sfx_oof);
                    }
                }
                self.mobjs[m].momz = 0;
            }
            self.mobjs[m].z = self.mobjs[m].floorz;
            if !ult && self.mobjs[m].flags & MF_SKULLFLY != 0 { self.mobjs[m].momz = -self.mobjs[m].momz; }
            if self.mobjs[m].flags & MF_MISSILE != 0 && self.mobjs[m].flags & MF_NOCLIP == 0 {
                self.explode_missile(m);
                return;
            }
        } else if self.mobjs[m].flags & MF_NOGRAVITY == 0 {
            let mo = &mut self.mobjs[m];
            if mo.momz == 0 { mo.momz = -GRAVITY * 2; } else { mo.momz -= GRAVITY; }
        }
        let mo = &mut self.mobjs[m];
        if mo.z.wrapping_add(mo.height) > mo.ceilingz {
            if mo.momz > 0 { mo.momz = 0; }
            mo.z = mo.ceilingz.wrapping_sub(mo.height);
            if mo.flags & MF_SKULLFLY != 0 { mo.momz = -mo.momz; }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0 {
                self.explode_missile(m);
            }
        }
    }

    fn nightmare_respawn(&mut self, m: usize) {
        let sp = self.mobjs[m].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(m, x, y) { return; }
        let sec = self.sector_of(m);
        let (mx, my) = (self.mobjs[m].x, self.mobjs[m].y);
        let fh = self.sectors[sec].floorheight;
        let mo = self.spawn_mobj(mx, my, fh, MT_TFOG);
        self.mobj_sound(mo, sfx_telept);
        let ss = self.point_in_subsector(x, y);
        let fh = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fh, MT_TFOG);
        self.mobj_sound(mo, sfx_telept);
        let z = if self.info(m).flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let t = self.mobjs[m].type_;
        let mo = self.spawn_mobj(x, y, z, t);
        self.mobjs[mo].spawnpoint = sp;
        self.mobjs[mo].angle = snap_angle(sp.angle);
        if sp.options & 8 != 0 { self.mobjs[mo].flags |= MF_AMBUSH; }
        self.mobjs[mo].reactiontime = 18;
        self.remove_mobj(m);
    }

    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: i32) -> usize {
        let info = self.mobjinfo[type_ as usize];
        let id = self.mobjs.len();
        let mut mo = Mobj::default();
        mo.type_ = type_;
        mo.x = x; mo.y = y;
        mo.radius = info.radius;
        mo.height = info.height;
        mo.flags = info.flags;
        mo.health = info.spawnhealth;
        if self.gameskill != SK_NIGHTMARE { mo.reactiontime = info.reactiontime; }
        self.mobjs.push(mo);
        let r = self.p_random();
        self.mobjs[id].lastlook = r % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate as usize];
        {
            let mo = &mut self.mobjs[id];
            mo.state = info.spawnstate;
            mo.tics = st.tics;
            mo.sprite = st.sprite;
            mo.frame = st.frame;
        }
        self.set_thing_position(id);
        let sec = self.sector_of(id);
        let (fh, ch) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
        let mo = &mut self.mobjs[id];
        mo.floorz = fh;
        mo.ceilingz = ch;
        if z == ONFLOORZ { mo.z = mo.floorz; }
        else if z == ONCEILINGZ { mo.z = mo.ceilingz.wrapping_sub(info.height); }
        else { mo.z = z; }
        let th = self.add_thinker(ThinkerKind::Mobj(id));
        self.mobjs[id].thinker = th;
        id
    }

    pub fn remove_mobj(&mut self, m: usize) {
        let (flags, t) = (self.mobjs[m].flags, self.mobjs[m].type_);
        if flags & MF_SPECIAL != 0 && flags & MF_DROPPED == 0 && t != MT_INV && t != MT_INS {
            self.itemrespawnque[self.iquehead] = self.mobjs[m].spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & (ITEMQUESIZE - 1);
            if self.iquehead == self.iquetail { self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1); }
        }
        self.unset_thing_position(m);
        self.s_stop_sound(SoundOrigin::Mobj(m));
        let th = self.mobjs[m].thinker;
        self.remove_thinker(th);
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 { return; }
        if self.iquehead == self.iquetail { return; }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 { return; }
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fh = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fh, MT_IFOG);
        self.mobj_sound(mo, sfx_itmbk);
        let i = match self.mobjinfo.iter().position(|mi| mi.doomednum == mt.type_ as i32) { Some(i) => i, None => { self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1); return; } };
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i as i32);
        self.mobjs[mo].spawnpoint = mt;
        self.mobjs[mo].angle = snap_angle(mt.angle);
        self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom().wrapping_shl(10));
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        if self.attackrange == MELEERANGE { self.set_mobj_state(th, S_PUFF3); }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom().wrapping_shl(10));
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        if (9..=12).contains(&damage) { self.set_mobj_state(th, S_BLOOD2); }
        else if damage < 9 { self.set_mobj_state(th, S_BLOOD3); }
    }

    pub fn check_missile_spawn(&mut self, th: usize) {
        let r = self.p_random() & 3;
        {
            let mo = &mut self.mobjs[th];
            mo.tics -= r;
            if mo.tics < 1 { mo.tics = 1; }
            mo.x = mo.x.wrapping_add(mo.momx >> 1);
            mo.y = mo.y.wrapping_add(mo.momy >> 1);
            mo.z = mo.z.wrapping_add(mo.momz >> 1);
        }
        let (x, y) = (self.mobjs[th].x, self.mobjs[th].y);
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }

    pub fn spawn_missile(&mut self, source: usize, dest: usize, type_: i32) -> usize {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let ss = self.info(th).seesound;
        if ss != 0 { self.mobj_sound(th, ss); }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z, self.mobjs[dest].flags);
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 {
            an = an.wrapping_add(self.p_subrandom().wrapping_shl(20) as u32);
        }
        let speed = self.info(th).speed;
        {
            let mo = &mut self.mobjs[th];
            mo.angle = an;
            mo.momx = fixed_mul(speed, finecosine(fine(an)));
            mo.momy = fixed_mul(speed, finesine(fine(an)));
        }
        let mut dist = aprox_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy)) / speed;
        if dist < 1 { dist = 1; }
        self.mobjs[th].momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: usize, type_: i32) {
        let mut an = self.mobjs[source].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mobjs[source].angle;
                slope = 0;
            }
        }
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let ss = self.info(th).seesound;
        if ss != 0 { self.mobj_sound(th, ss); }
        let speed = self.info(th).speed;
        {
            let mo = &mut self.mobjs[th];
            mo.target = Some(source);
            mo.angle = an;
            mo.momx = fixed_mul(speed, finecosine(fine(an)));
            mo.momy = fixed_mul(speed, finesine(fine(an)));
            mo.momz = fixed_mul(speed, slope);
        }
        self.check_missile_spawn(th);
    }
}
