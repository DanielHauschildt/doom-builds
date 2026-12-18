//! Objects: creation, removal, states, movement (chapter 04) and the variant's rising (VARIANT §2).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::wad::fatal;

impl Game {
    /// P_SetMobjState. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, mo: usize, state: i32) -> bool {
        let mut state = state;
        let mut guard = 0u32;
        loop {
            if state == S_NULL {
                self.mobjs[mo].state = S_NULL;
                self.remove_mobj(mo);
                return false;
            }
            let st = self.states[state as usize];
            {
                let m = &mut self.mobjs[mo];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None { self.mobj_action(mo, st.action); }
            state = st.next;
            if self.mobjs[mo].tics != 0 { break; }
            guard += 1;
            if guard > 1_000_000 { fatal("P_SetMobjState: endless chain of states"); }
        }
        true
    }

    /// P_SpawnMobj
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> usize {
        let info = self.mobjinfo[type_];
        let mut m = Mobj::default();
        m.type_ = type_;
        m.x = x;
        m.y = y;
        m.radius = info.radius;
        m.height = info.height;
        m.flags = info.flags;
        m.health = info.spawnhealth;
        if self.gameskill != 4 { m.reactiontime = info.reactiontime; }
        m.lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        m.movedir = 0;
        let id = self.mobjs.len();
        self.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.mo_sector(id);
        let fh = self.level.sectors[sec].floorheight;
        let ch = self.level.sectors[sec].ceilingheight;
        let m = &mut self.mobjs[id];
        m.floorz = fh;
        m.ceilingz = ch;
        m.z = if z == ONFLOORZ { fh } else if z == ONCEILINGZ { ch.wrapping_sub(info.height) } else { z };
        let th = self.add_thinker(Thinker::Mobj(id));
        self.mobjs[id].thinker = th;
        id
    }

    /// P_RemoveMobj
    pub fn remove_mobj(&mut self, mo: usize) {
        if self.mobjs[mo].removed { return; }
        let m = &self.mobjs[mo];
        if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.type_ != MT_INVULNERABILITY && m.type_ != MT_PARTIALINVISIBILITY {
            self.itemrespawnque[self.iquehead] = m.spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & (ITEMQUESIZE - 1);
            if self.iquehead == self.iquetail { self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1); }
        }
        self.unset_thing_position(mo);
        self.stop_sound(SoundOrigin::Mobj(mo));
        self.mobjs[mo].removed = true;
        let th = self.mobjs[mo].thinker;
        if self.thinkers.get(th) == Some(&Some(Thinker::Mobj(mo))) { self.thinkers[th] = None; }
    }

    /// P_MobjThinker
    pub fn mobj_thinker(&mut self, mo: usize) {
        if self.mobjs[mo].momx != 0 || self.mobjs[mo].momy != 0 || self.mobjs[mo].flags & MF_SKULLFLY != 0 {
            self.xy_movement(mo);
            if self.mobjs[mo].removed { return; }
        }
        if self.mobjs[mo].z != self.mobjs[mo].floorz || self.mobjs[mo].momz != 0 {
            self.z_movement(mo);
            if self.mobjs[mo].removed { return; }
        }
        if self.mobjs[mo].tics != -1 {
            self.mobjs[mo].tics -= 1;
            if self.mobjs[mo].tics == 0 {
                let next = self.states[self.mobjs[mo].state as usize].next;
                if !self.set_mobj_state(mo, next) { return; }
            }
        } else {
            let m = &self.mobjs[mo];
            if self.variant && m.flags & MF_CORPSE != 0 && m.flags & MF_THRALL == 0 && self.mobjinfo[m.type_].raisestate != S_NULL && m.height != 0 {
                self.thrall_rise(mo);
                return;
            }
            if self.mobjs[mo].flags & MF_COUNTKILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mobjs[mo].movecount += 1;
            if self.mobjs[mo].movecount < 12 * 35 { return; }
            if self.leveltime & 31 != 0 { return; }
            if self.p_random() > 4 { return; }
            self.nightmare_respawn(mo);
        }
    }

    /// VARIANT §2: a corpse rises as a thrall.
    fn thrall_rise(&mut self, mo: usize) {
        self.mobjs[mo].movecount = self.mobjs[mo].movecount.wrapping_add(1);
        if self.mobjs[mo].movecount == 1 { self.vtrace(format_args!("corpse-wait {} type {}", mo, self.mobjs[mo].type_)); }
        if self.mobjs[mo].movecount < 175 { return; }
        if self.leveltime % 16 != 0 { return; }
        self.mobjs[mo].height = self.mobjs[mo].height.wrapping_mul(4);
        let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let check = self.check_position(mo, x, y);
        self.mobjs[mo].height >>= 2;
        if !check {
            self.vtrace(format_args!("rise-blocked {} movecount {}", mo, self.mobjs[mo].movecount));
            return;
        }
        self.vtrace(format_args!("rise {} type {} movecount {} at {} {}", mo, self.mobjs[mo].type_, self.mobjs[mo].movecount, self.mobjs[mo].x, self.mobjs[mo].y));
        self.start_sound(SoundOrigin::Mobj(mo), SFX_SLOP);
        let info = self.mobjinfo[self.mobjs[mo].type_];
        self.set_mobj_state(mo, info.raisestate);
        let m = &mut self.mobjs[mo];
        m.height = m.height.wrapping_mul(4);
        m.flags = (info.flags & !MF_COUNTKILL) | MF_THRALL;
        m.health = info.spawnhealth;
        m.target = None;
        m.threshold = 0;
        m.movecount = 0;
    }

    /// P_NightmareRespawn
    fn nightmare_respawn(&mut self, mo: usize) {
        self.vtrace(format_args!("nightmare-respawn {} type {}", mo, self.mobjs[mo].type_));
        let sp = self.mobjs[mo].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mo, x, y) { return; }
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let sec = self.mo_sector(mo);
        let fz = self.level.sectors[sec].floorheight;
        let f = self.spawn_mobj(mx, my, fz, MT_TELEPORTFOG);
        self.start_sound(SoundOrigin::Mobj(f), SFX_TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fz2 = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fz2, MT_TELEPORTFOG);
        self.start_sound(SoundOrigin::Mobj(f), SFX_TELEPT);
        let t = self.mobjs[mo].type_;
        let z = if self.mobjinfo[t].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, t);
        self.mobjs[n].spawnpoint = sp;
        self.mobjs[n].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 { self.mobjs[n].flags |= MF_AMBUSH; }
        self.mobjs[n].reactiontime = 18;
        self.remove_mobj(mo);
    }

    /// P_XYMovement
    pub fn xy_movement(&mut self, mo: usize) {
        if self.mobjs[mo].momx == 0 && self.mobjs[mo].momy == 0 {
            if self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0; m.momy = 0; m.momz = 0;
                let ss = self.mobjinfo[m.type_].spawnstate;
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
                        if let Some(bs) = self.level.lines[cl].backsector {
                            if self.level.sectors[bs].ceilingpic == self.skyflatnum {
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
            if self.mobjs[mo].removed { return; }
            if xmove == 0 && ymove == 0 { break; }
        }
        // slow down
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
            if (m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4)
                && m.floorz != self.level.sectors[self.mo_sector(mo)].floorheight {
                return;
            }
        }
        let still = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let nocmd = match player { None => true, Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0 };
        if still && nocmd {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.mobjs[pmo].state;
                    if s >= S_PLAY_RUN1 && s <= S_PLAY_RUN4 { self.set_mobj_state(pmo, S_PLAY); }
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

    /// P_ZMovement
    pub fn z_movement(&mut self, mo: usize) {
        if let Some(p) = self.mobjs[mo].player {
            let m = &self.mobjs[mo];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT - pl.viewheight) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[mo];
            m.z = m.z.wrapping_add(m.momz);
        }
        let m = &self.mobjs[mo];
        if m.flags & MF_FLOAT != 0 {
            if let Some(t) = m.target {
                if m.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
                    let t = &self.mobjs[t];
                    let dist = aprox_distance(m.x.wrapping_sub(t.x), m.y.wrapping_sub(t.y));
                    let delta = t.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    let m = &mut self.mobjs[mo];
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        m.z = m.z.wrapping_sub(FLOATSPEED);
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        m.z = m.z.wrapping_add(FLOATSPEED);
                    }
                }
            }
        }
        let ultimate = self.gameversion >= GameVersion::Ultimate;
        if self.mobjs[mo].z <= self.mobjs[mo].floorz {
            if ultimate && self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].momz < 0 {
                if let Some(p) = self.mobjs[mo].player {
                    if self.mobjs[mo].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[mo].momz >> 3;
                        self.start_sound(SoundOrigin::Mobj(mo), SFX_OOF);
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            self.mobjs[mo].z = self.mobjs[mo].floorz;
            if !ultimate && self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].flags & MF_MISSILE != 0 && self.mobjs[mo].flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mobjs[mo].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 { m.momz = -GRAVITY * 2; } else { m.momz = m.momz.wrapping_sub(GRAVITY); }
        }
        let m = &self.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let m = &mut self.mobjs[mo];
            if m.momz > 0 { m.momz = 0; }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_SKULLFLY != 0 { m.momz = m.momz.wrapping_neg(); }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
            }
        }
    }

    /// P_ExplodeMissile
    pub fn explode_missile(&mut self, mo: usize) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0; m.momy = 0; m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[mo].type_].deathstate;
        self.set_mobj_state(mo, ds);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        m.flags &= !MF_MISSILE;
        let snd = self.mobjinfo[m.type_].deathsound;
        if snd != 0 { self.start_sound(SoundOrigin::Mobj(mo), snd); }
    }

    /// P_SpawnPuff
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BULLETPUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        if self.attackrange == MELEERANGE { self.set_mobj_state(th, S_PUFF3); }
    }

    /// P_SpawnBlood
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        if damage <= 12 && damage >= 9 { self.set_mobj_state(th, S_BLOOD2); }
        else if damage < 9 { self.set_mobj_state(th, S_BLOOD3); }
    }

    /// P_CheckMissileSpawn
    pub fn check_missile_spawn(&mut self, th: usize) {
        let r = self.p_random() & 3;
        {
            let m = &mut self.mobjs[th];
            m.tics -= r;
            if m.tics < 1 { m.tics = 1; }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = (self.mobjs[th].x, self.mobjs[th].y);
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }

    /// P_SpawnMissile. `dest` None acts as an unshadowed object at (0,0,0).
    pub fn spawn_missile(&mut self, source: usize, dest: Option<usize>, type_: usize) -> usize {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), type_);
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 { self.start_sound(SoundOrigin::Mobj(th), ss); }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dshadow) = match dest {
            Some(d) => { let m = &self.mobjs[d]; (m.x, m.y, m.z, m.flags & MF_SHADOW != 0) }
            None => (0, 0, 0, false),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dshadow { an = an.wrapping_add((self.p_subrandom() << 20) as u32); }
        let speed = self.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.angle = an;
        let fi = fineidx(an);
        m.momx = fixed_mul(speed, finecosine(fi));
        m.momy = fixed_mul(speed, finesine(fi));
        let mut dist = aprox_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    /// P_SpawnPlayerMissile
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
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 { self.start_sound(SoundOrigin::Mobj(th), ss); }
        let speed = self.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        let fi = fineidx(an);
        m.momx = fixed_mul(speed, finecosine(fi));
        m.momy = fixed_mul(speed, finesine(fi));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }

    /// P_SpawnPlayer
    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = mt.type_ as i32 - 1;
        if pn < 0 || pn > 3 { return; }
        let pn = pn as usize;
        if !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PlayerState::Reborn { self.g_player_reborn(pn); }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let mo = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        if pn > 0 { self.mobjs[mo].flags |= (pn as u32) << MF_TRANSSHIFT; }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.mobjs[mo].player = Some(pn);
        self.mobjs[mo].health = self.players[pn].health;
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
        if self.deathmatch != 0 { self.players[pn].cards = [true; 6]; }
        if pn == self.consoleplayer { self.st_start(); self.hu_start(); }
    }

    /// P_SpawnMapThing
    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 { self.deathmatchstarts.push(mt); }
            return;
        }
        if mt.type_ <= 0 { return; }
        if mt.type_ <= 4 {
            let i = (mt.type_ - 1) as usize;
            self.playerstarts[i] = mt;
            self.playerstart_known[i] = true;
            if self.deathmatch == 0 { self.spawn_player(mt); }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 { return; }
        let bit: i32 = if self.gameskill == -1 { 1 << 30 } else if self.gameskill == 0 { 1 } else if self.gameskill == 4 { 4 } else { 1 << (self.gameskill - 1) };
        if (mt.options as i32) & bit == 0 { return; }
        let Some(i) = self.mobjinfo.iter().position(|m| m.doomednum == mt.type_ as i32) else {
            fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y));
        };
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOTDMATCH != 0 { return; }
        if self.nomonsters && (i == MT_LOSTSOUL || self.mobjinfo[i].flags & MF_COUNTKILL != 0) { return; }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mt;
        if self.mobjs[mo].tics > 0 {
            let r = self.p_random();
            let m = &mut self.mobjs[mo];
            m.tics = 1 + r % m.tics;
        }
        if self.mobjs[mo].flags & MF_COUNTKILL != 0 { self.totalkills += 1; }
        if self.mobjs[mo].flags & MF_COUNTITEM != 0 { self.totalitems += 1; }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 { self.mobjs[mo].flags |= MF_AMBUSH; }
        // Hidden test switch (not reachable in play): NECRO_TEST_THRALL=<thing number> spawns that thing as a thrall,
        // so that rules for thralls that can't rise (pain elemental, VARIANT §5) can be checked.
        if self.variant {
            if let Ok(v) = std::env::var("NECRO_TEST_THRALL") {
                if v.parse::<i16>().ok() == Some(mt.type_) {
                    if self.mobjs[mo].flags & MF_COUNTKILL != 0 { self.totalkills -= 1; }
                    self.mobjs[mo].flags = (self.mobjs[mo].flags & !MF_COUNTKILL) | MF_THRALL;
                }
            }
        }
    }

    /// P_RespawnSpecials
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 { return; }
        if self.iquehead == self.iquetail { return; }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 { return; }
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fz = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fz, MT_ITEMFOG);
        self.start_sound(SoundOrigin::Mobj(f), SFX_ITMBK);
        let Some(i) = self.mobjinfo.iter().position(|m| m.doomednum == mt.type_ as i32) else {
            fatal("P_RespawnSpecials: unknown type");
        };
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mt;
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
    }

    /// P_SetupLevel (chapter 03 §3)
    pub fn p_setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for i in 0..MAXPLAYERS {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
        }
        let cp = self.consoleplayer;
        self.players[cp].viewz = 1;
        self.s_start();
        self.mobjs.clear();
        self.movers.clear();
        self.thinkers.clear();
        for i in 0..MAXPLAYERS { self.players[i].mo = None; self.players[i].attacker = None; }
        let name = if self.gamemode == GameMode::Commercial { format!("MAP{:02}", self.gamemap) } else { format!("E{}M{}", self.gameepisode, self.gamemap) };
        let Some(lumpnum) = self.wad.check_num(&name) else { fatal(&format!("W_GetNumForName: {} not found!", name)); };
        self.level_lumpnum = lumpnum;
        self.leveltime = 0;
        let lv = {
            let tl = crate::textures::TexLook { td: &self.td, wad: &self.wad };
            Level::load(&self.wad, lumpnum, &tl)
        };
        self.level = lv;
        self.bodyqueslot = 0;
        self.bodyque = [None; BODYQUESIZE];
        self.deathmatchstarts.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        let things = self.level.things.clone();
        for mt in things {
            if self.gamemode != GameMode::Commercial {
                if matches!(mt.type_, 64 | 65 | 66 | 67 | 68 | 69 | 71 | 84 | 88 | 89) { break; }
            }
            self.spawn_map_thing(mt);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.g_deathmatch_spawn_player(i);
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.deathmatch == 0 && self.players[i].mo.is_none() {
                fatal(&format!("P_SetupLevel: missing player {} start", i + 1));
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
        self.level_setup_hook();
    }
}

pub fn _unused(_: &Level) {}
