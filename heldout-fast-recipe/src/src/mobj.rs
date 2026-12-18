// Objects: creation, removal, states, movement (chapter 04).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::G;
use crate::sound::Origin;

pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
const MAXMOVE: Fixed = 30 * FRACUNIT;
const STOPSPEED: Fixed = 0x1000;
const FRICTION: Fixed = 0xe800;
const GRAVITY: Fixed = FRACUNIT;
const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;

impl G {
    #[inline]
    pub fn mo(&self, m: u32) -> &Mobj {
        &self.mobjs[m as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, m: u32) -> &mut Mobj {
        &mut self.mobjs[m as usize]
    }

    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: i32) -> u32 {
        let info = self.t.mobjinfo[type_ as usize];
        let mut mo = Mobj::blank();
        mo.type_ = type_;
        mo.x = x;
        mo.y = y;
        mo.radius = info.radius;
        mo.height = info.height;
        mo.flags = info.flags;
        mo.health = info.spawnhealth;
        if self.gameskill != 4 {
            mo.reactiontime = info.reactiontime;
        }
        mo.lastlook = self.rng.p_random() % MAXPLAYERS as i32;
        let st = self.t.states[info.spawnstate as usize];
        mo.state = info.spawnstate;
        mo.tics = st.tics;
        mo.sprite = st.sprite;
        mo.frame = st.frame;
        let id = self.mobjs.len() as u32;
        self.mobjs.push(mo);
        self.set_thing_position(id);
        let ss = self.mobjs[id as usize].subsector;
        let sec = self.subsectors[ss as usize].sector as usize;
        let (fz, cz) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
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
        let t = self.add_thinker(Thinker::Mobj(id));
        self.mobjs[id as usize].thinker = t;
        id
    }

    pub fn remove_mobj(&mut self, m: u32) {
        let mo = &self.mobjs[m as usize];
        if mo.removed {
            return;
        }
        if (mo.flags & MF_PICKUP) != 0
            && (mo.flags & MF_DROPPED) == 0
            && mo.type_ != MT_INVULNERABILITY
            && mo.type_ != MT_PARTIAL_INVISIBILITY
        {
            self.itemrespawnque[self.iquehead] = mo.spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.unset_thing_position(m);
        self.stop_sound(Origin::Mobj(m));
        let t = self.mobjs[m as usize].thinker;
        self.remove_thinker(t);
        self.mobjs[m as usize].removed = true;
    }

    /// Returns false if the object was removed by entering state 0.
    pub fn set_mobj_state(&mut self, m: u32, state: i32) -> bool {
        let mut state = state;
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[m as usize].state = 0;
                self.remove_mobj(m);
                return false;
            }
            let st = self.t.states[state as usize];
            {
                let mo = &mut self.mobjs[m as usize];
                mo.state = state;
                mo.tics = st.tics;
                mo.sprite = st.sprite;
                mo.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(m, st.action);
            }
            state = st.next;
            if self.mobjs[m as usize].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("P_SetMobjState: endless state cycle");
            }
        }
        true
    }

    pub fn mobj_thinker(&mut self, m: u32) {
        let (momx, momy, flags) = {
            let mo = &self.mobjs[m as usize];
            (mo.momx, mo.momy, mo.flags)
        };
        if momx != 0 || momy != 0 || (flags & MF_CHARGING) != 0 {
            self.xy_movement(m);
            if self.mobjs[m as usize].removed {
                return;
            }
        }
        {
            let mo = &self.mobjs[m as usize];
            if mo.z != mo.floorz || mo.momz != 0 {
                self.z_movement(m);
                if self.mobjs[m as usize].removed {
                    return;
                }
            }
        }
        let tics = self.mobjs[m as usize].tics;
        if tics != -1 {
            let mo = &mut self.mobjs[m as usize];
            mo.tics -= 1;
            if mo.tics == 0 {
                let next = self.t.states[mo.state as usize].next;
                self.set_mobj_state(m, next);
            }
        } else {
            let mo = &mut self.mobjs[m as usize];
            if mo.flags & MF_COUNTS_AS_KILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            mo.movecount += 1;
            if mo.movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.rng.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(m);
        }
    }

    fn nightmare_respawn(&mut self, m: u32) {
        let sp = self.mobjs[m as usize].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(m, x, y) {
            return;
        }
        let (ox, oy, ss) = {
            let mo = &self.mobjs[m as usize];
            (mo.x, mo.y, mo.subsector)
        };
        let fz = self.sectors[self.subsectors[ss as usize].sector as usize].floorheight;
        let f = self.spawn_mobj(ox, oy, fz, MT_TELEPORT_FOG);
        self.start_sound(Origin::Mobj(f), SFX_TELEPT);
        let ss2 = self.point_in_subsector(x, y);
        let fz2 = self.sectors[self.subsectors[ss2 as usize].sector as usize].floorheight;
        let f2 = self.spawn_mobj(x, y, fz2, MT_TELEPORT_FOG);
        self.start_sound(Origin::Mobj(f2), SFX_TELEPT);
        let t = self.mobjs[m as usize].type_;
        let z = if self.t.mobjinfo[t as usize].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, t);
        let nm = &mut self.mobjs[n as usize];
        nm.spawnpoint = sp;
        nm.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            nm.flags |= MF_AMBUSH;
        }
        nm.reactiontime = 18;
        self.remove_mobj(m);
    }

    pub fn xy_movement(&mut self, m: u32) {
        {
            let mo = &mut self.mobjs[m as usize];
            if mo.momx == 0 && mo.momy == 0 {
                if mo.flags & MF_CHARGING != 0 {
                    mo.flags &= !MF_CHARGING;
                    mo.momx = 0;
                    mo.momy = 0;
                    mo.momz = 0;
                    let s = self.t.mobjinfo[mo.type_ as usize].spawnstate;
                    self.set_mobj_state(m, s);
                }
                return;
            }
        }
        let player = self.mobjs[m as usize].player;
        let (mut xmove, mut ymove) = {
            let mo = &mut self.mobjs[m as usize];
            mo.momx = mo.momx.clamp(-MAXMOVE, MAXMOVE);
            mo.momy = mo.momy.clamp(-MAXMOVE, MAXMOVE);
            (mo.momx, mo.momy)
        };
        loop {
            let (ptryx, ptryy);
            {
                let mo = &self.mobjs[m as usize];
                if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                    ptryx = mo.x.wrapping_add(xmove / 2);
                    ptryy = mo.y.wrapping_add(ymove / 2);
                    xmove >>= 1;
                    ymove >>= 1;
                } else {
                    ptryx = mo.x.wrapping_add(xmove);
                    ptryy = mo.y.wrapping_add(ymove);
                    xmove = 0;
                    ymove = 0;
                }
            }
            if !self.try_move(m, ptryx, ptryy) {
                let mo = &self.mobjs[m as usize];
                if mo.player >= 0 {
                    self.slide_move(m);
                } else if mo.flags & MF_MISSILE != 0 {
                    let cl = self.ceilingline;
                    if cl != NONE {
                        let bs = self.lines[cl as usize].backsector;
                        if bs != NONE && self.sectors[bs as usize].ceilingpic == self.skyflatnum {
                            self.remove_mobj(m);
                            return;
                        }
                    }
                    self.explode_missile(m);
                } else {
                    let mo = &mut self.mobjs[m as usize];
                    mo.momx = 0;
                    mo.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slow down
        if player >= 0 && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            let mo = &mut self.mobjs[m as usize];
            mo.momx = 0;
            mo.momy = 0;
            return;
        }
        let mo = &self.mobjs[m as usize];
        if mo.flags & (MF_MISSILE | MF_CHARGING) != 0 {
            return;
        }
        if mo.z > mo.floorz {
            return;
        }
        if mo.flags & MF_CORPSE != 0 {
            if mo.momx > FRACUNIT / 4 || mo.momx < -FRACUNIT / 4 || mo.momy > FRACUNIT / 4 || mo.momy < -FRACUNIT / 4 {
                let sec = self.subsectors[mo.subsector as usize].sector;
                if mo.floorz != self.sectors[sec as usize].floorheight {
                    return;
                }
            }
        }
        let still = mo.momx > -STOPSPEED && mo.momx < STOPSPEED && mo.momy > -STOPSPEED && mo.momy < STOPSPEED;
        let cmd_zero = if player >= 0 {
            let c = &self.players[player as usize].cmd;
            c.forwardmove == 0 && c.sidemove == 0
        } else {
            true
        };
        if still && cmd_zero {
            if player >= 0 {
                let pmo = self.players[player as usize].mo;
                if pmo != NONE {
                    let st = self.mobjs[pmo as usize].state;
                    if ((st - S_PLAYER_CHASE_1) as u32) < 4 {
                        self.set_mobj_state(pmo, S_PLAYER);
                    }
                }
            }
            let mo = &mut self.mobjs[m as usize];
            mo.momx = 0;
            mo.momy = 0;
        } else {
            let mo = &mut self.mobjs[m as usize];
            mo.momx = fmul(mo.momx, FRICTION);
            mo.momy = fmul(mo.momy, FRICTION);
        }
    }

    pub fn z_movement(&mut self, m: u32) {
        let pl = self.mobjs[m as usize].player;
        {
            let (z, floorz) = (self.mobjs[m as usize].z, self.mobjs[m as usize].floorz);
            if pl >= 0 && z < floorz {
                let p = &mut self.players[pl as usize];
                p.viewheight = p.viewheight.wrapping_sub(floorz.wrapping_sub(z));
                p.deltaviewheight = (VIEWHEIGHT.wrapping_sub(p.viewheight)) >> 3;
            }
        }
        {
            let mo = &mut self.mobjs[m as usize];
            mo.z = mo.z.wrapping_add(mo.momz);
        }
        let (flags, target) = (self.mobjs[m as usize].flags, self.mobjs[m as usize].target);
        if flags & MF_FLOATS != 0 && target != NONE {
            if flags & MF_CHARGING == 0 && flags & MF_ADJUSTING_HEIGHT == 0 {
                let (tx, ty, tz) = {
                    let t = &self.mobjs[target as usize];
                    (t.x, t.y, t.z)
                };
                let mo = &mut self.mobjs[m as usize];
                let dist = approx_distance(mo.x.wrapping_sub(tx), mo.y.wrapping_sub(ty));
                let delta = tz.wrapping_add(mo.height >> 1).wrapping_sub(mo.z);
                if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                    mo.z = mo.z.wrapping_sub(FLOATSPEED);
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    mo.z = mo.z.wrapping_add(FLOATSPEED);
                }
            }
        }
        let ultimate = self.version == crate::game::Version::Ultimate;
        let (z, floorz) = (self.mobjs[m as usize].z, self.mobjs[m as usize].floorz);
        if z <= floorz {
            if ultimate && self.mobjs[m as usize].flags & MF_CHARGING != 0 {
                let mo = &mut self.mobjs[m as usize];
                mo.momz = mo.momz.wrapping_neg();
            }
            if self.mobjs[m as usize].momz < 0 {
                let momz = self.mobjs[m as usize].momz;
                if pl >= 0 && momz < -GRAVITY * 8 {
                    self.players[pl as usize].deltaviewheight = momz >> 3;
                    self.start_sound(Origin::Mobj(m), SFX_OOF);
                }
                self.mobjs[m as usize].momz = 0;
            }
            let mo = &mut self.mobjs[m as usize];
            mo.z = mo.floorz;
            if !ultimate && mo.flags & MF_CHARGING != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(m);
                return;
            }
        } else if self.mobjs[m as usize].flags & MF_NO_GRAVITY == 0 {
            let mo = &mut self.mobjs[m as usize];
            if mo.momz == 0 {
                mo.momz = -GRAVITY * 2;
            } else {
                mo.momz = mo.momz.wrapping_sub(GRAVITY);
            }
        }
        let mo = &mut self.mobjs[m as usize];
        if mo.z.wrapping_add(mo.height) > mo.ceilingz {
            if mo.momz > 0 {
                mo.momz = 0;
            }
            mo.z = mo.ceilingz.wrapping_sub(mo.height);
            if mo.flags & MF_CHARGING != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(m);
            }
        }
    }

    pub fn explode_missile(&mut self, m: u32) {
        {
            let mo = &mut self.mobjs[m as usize];
            mo.momx = 0;
            mo.momy = 0;
            mo.momz = 0;
        }
        let t = self.mobjs[m as usize].type_;
        let ds = self.t.mobjinfo[t as usize].deathstate;
        self.set_mobj_state(m, ds);
        let r = self.rng.p_random() & 3;
        let mo = &mut self.mobjs[m as usize];
        mo.tics -= r;
        if mo.tics < 1 {
            mo.tics = 1;
        }
        mo.flags &= !MF_MISSILE;
        let snd = self.t.mobjinfo[t as usize].deathsound;
        if snd != 0 {
            self.start_sound(Origin::Mobj(m), snd);
        }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let d = self.rng.p_subrandom();
        let z = z.wrapping_add(d.wrapping_shl(10));
        let th = self.spawn_mobj(x, y, z, MT_BULLET_PUFF);
        let r = self.rng.p_random() & 3;
        let mo = &mut self.mobjs[th as usize];
        mo.momz = FRACUNIT;
        mo.tics -= r;
        if mo.tics < 1 {
            mo.tics = 1;
        }
        if self.attackrange == 64 * FRACUNIT {
            self.set_mobj_state(th, S_BULLET_PUFF_3);
        }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let d = self.rng.p_subrandom();
        let z = z.wrapping_add(d.wrapping_shl(10));
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        let r = self.rng.p_random() & 3;
        let mo = &mut self.mobjs[th as usize];
        mo.momz = FRACUNIT * 2;
        mo.tics -= r;
        if mo.tics < 1 {
            mo.tics = 1;
        }
        if damage <= 12 && damage >= 9 {
            self.set_mobj_state(th, S_BLOOD_2);
        } else if damage < 9 {
            self.set_mobj_state(th, S_BLOOD_3);
        }
    }

    pub fn check_missile_spawn(&mut self, th: u32) {
        let r = self.rng.p_random() & 3;
        let (x, y) = {
            let mo = &mut self.mobjs[th as usize];
            mo.tics -= r;
            if mo.tics < 1 {
                mo.tics = 1;
            }
            mo.x = mo.x.wrapping_add(mo.momx >> 1);
            mo.y = mo.y.wrapping_add(mo.momy >> 1);
            mo.z = mo.z.wrapping_add(mo.momz >> 1);
            (mo.x, mo.y)
        };
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// dest NONE acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: u32, dest: u32, type_: i32) -> u32 {
        let (sx, sy, sz) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let info = self.t.mobjinfo[type_ as usize];
        if info.seesound != 0 {
            self.start_sound(Origin::Mobj(th), info.seesound);
        }
        self.mobjs[th as usize].target = source;
        let (dx, dy, dz, dflags) = if dest != NONE {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.flags)
        } else {
            (0, 0, 0, 0)
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 {
            let d = self.rng.p_subrandom();
            an = an.wrapping_add((d << 20) as u32);
        }
        let speed = info.speed;
        let mo = &mut self.mobjs[th as usize];
        mo.angle = an;
        mo.momx = fmul(speed, cos_a(an));
        mo.momy = fmul(speed, sin_a(an));
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 {
            dist = 1;
        }
        mo.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: u32, type_: i32) {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NONE {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NONE {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget == NONE {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let (x, y, z) = {
            let s = &self.mobjs[source as usize];
            (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT))
        };
        let th = self.spawn_mobj(x, y, z, type_);
        let info = self.t.mobjinfo[type_ as usize];
        if info.seesound != 0 {
            self.start_sound(Origin::Mobj(th), info.seesound);
        }
        let mo = &mut self.mobjs[th as usize];
        mo.target = source;
        mo.angle = an;
        mo.momx = fmul(info.speed, cos_a(an));
        mo.momy = fmul(info.speed, sin_a(an));
        mo.momz = fmul(info.speed, slope);
        self.check_missile_spawn(th);
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        let pl = (mt.type_ - 1) as usize;
        if pl >= MAXPLAYERS || !self.playeringame[pl] {
            return;
        }
        if self.players[pl].playerstate == PST_REBORN {
            self.player_reborn(pl);
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let m = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        {
            let mo = &mut self.mobjs[m as usize];
            if mt.type_ > 1 {
                mo.flags = mo.flags.wrapping_add(((mt.type_ - 1) as u32) << 26);
            }
            mo.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
            mo.player = pl as i32;
            mo.health = self.players[pl].health;
        }
        let p = &mut self.players[pl];
        p.mo = m;
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pl);
        if self.deathmatch != 0 {
            self.players[pl].cards = [true; NUMCARDS];
        }
        if pl == self.consoleplayer {
            crate::st::start(self);
            crate::hu::start(self);
        }
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime.wrapping_sub(self.itemrespawntime[self.iquetail]) < 30 * 35 {
            return;
        }
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fz = self.sectors[self.subsectors[ss as usize].sector as usize].floorheight;
        let f = self.spawn_mobj(x, y, fz, MT_ITEM_FOG);
        self.start_sound(Origin::Mobj(f), SFX_ITMBK);
        let mut ti = None;
        for (i, mi) in self.t.mobjinfo.iter().enumerate() {
            if mi.doomednum == mt.type_ as i32 {
                ti = Some(i as i32);
                break;
            }
        }
        let ti = match ti {
            Some(t) => t,
            None => crate::fatal("P_RespawnSpecials: unknown thing type"),
        };
        let z = if self.t.mobjinfo[ti as usize].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ti);
        self.mobjs[n as usize].spawnpoint = mt;
        self.mobjs[n as usize].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & 127;
    }
}
