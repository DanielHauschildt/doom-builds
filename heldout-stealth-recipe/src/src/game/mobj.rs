//! Objects: creation, removal, states, movement (chapter 04).
use crate::fixed::*;
use crate::game::level::*;
use crate::game::types::*;
use crate::game::{Game, Thinker};
use crate::tables::*;

pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const S_GIBS: i32 = 895;
pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
pub const S_BLOOD2: i32 = 91;
pub const S_BLOOD3: i32 = 92;
pub const S_PUFF3: i32 = 95;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const GRAVITY: Fixed = FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;

impl Game {
    // ---- sounds (game side: positions; output is chapter 11) ----
    pub fn listener(&self) -> Option<crate::sound::Listener> {
        let l = self.level.as_ref()?;
        let mo = self.players[self.consoleplayer].mo?;
        let m = l.mobjs.get(mo as usize)?;
        Some(crate::sound::Listener { x: m.x, y: m.y, angle: m.angle, origin: Some(crate::sound::mobj_origin(mo)) })
    }
    /// Start a sound from an object (or from nowhere with None).
    pub fn start_sound(&mut self, origin: Option<MobjId>, sfx: i32) {
        if sfx <= 0 { return; }
        let lis = self.listener();
        let org = origin.map(|o| { let m = self.mo(o); (crate::sound::mobj_origin(o), m.x, m.y) });
        self.sound.start(&mut self.rng, org, sfx, lis.as_ref());
    }
    /// Start a sound from the middle of a sector.
    pub fn start_sector_sound(&mut self, sector: usize, sfx: i32) {
        let lis = self.listener();
        let (x, y) = self.map().sectors[sector].soundorg;
        self.sound.start(&mut self.rng, Some((crate::sound::sector_origin(sector), x, y)), sfx, lis.as_ref());
    }
    pub fn start_point_sound(&mut self, id: crate::sound::OriginId, x: Fixed, y: Fixed, sfx: i32) {
        let lis = self.listener();
        self.sound.start(&mut self.rng, Some((id, x, y)), sfx, lis.as_ref());
    }

    // ---- creating and removing (04 §3) ----
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, typ: usize) -> MobjId {
        let info = self.info.mobjinfo[typ];
        let mut m = Mobj::default();
        m.typ = typ; m.x = x; m.y = y; m.radius = info.radius; m.height = info.height; m.flags = info.flags; m.health = info.spawnhealth;
        m.bcell = -1;
        if self.gameskill != 4 { m.reactiontime = info.reactiontime; }
        m.lastlook = self.rng.p() % 4;
        let st = self.info.states[info.spawnstate as usize];
        m.state = info.spawnstate; m.tics = st.tics; m.sprite = st.sprite; m.frame = st.frame;
        m.movedir = 0;
        let l = self.level.as_mut().unwrap();
        let id = l.mobjs.len() as MobjId;
        l.mobjs.push(m);
        self.set_thing_position(id);
        let l = self.level.as_mut().unwrap();
        let sec = l.map.subsectors[l.mobjs[id as usize].subsector].sector;
        let (fz, cz) = (l.map.sectors[sec].floorheight, l.map.sectors[sec].ceilingheight);
        let m = &mut l.mobjs[id as usize];
        m.floorz = fz; m.ceilingz = cz;
        m.z = if z == ONFLOORZ { fz } else if z == ONCEILINGZ { cz.wrapping_sub(info.height) } else { z };
        l.thinkers.push(Thinker::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, id: MobjId) {
        if self.mo(id).removed { return; }
        let (flags, typ, sp) = { let m = self.mo(id); (m.flags, m.typ, m.spawnpoint) };
        if flags & MF_PICKUP != 0 && flags & MF_DROPPED == 0 && typ != MT_INVULNERABILITY && typ != MT_PARTIAL_INVISIBILITY {
            let lt = self.lvl().leveltime;
            let q = &mut self.lvl_mut().itemrespawnque;
            q.push_back((sp, lt));
            if q.len() > 127 { q.pop_front(); }
        }
        self.unset_thing_position(id);
        self.sound.stop(crate::sound::mobj_origin(id));
        self.mo_mut(id).removed = true;
    }

    /// Enter a state (04 §2). Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mo_mut(id).state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.info.states[state as usize];
            { let m = self.mo_mut(id); m.state = state; m.tics = st.tics; m.sprite = st.sprite; m.frame = st.frame; }
            if st.action != Action::None { self.mobj_action(id, st.action); }
            state = st.next;
            if self.mo(id).tics != 0 { break; }
            guard += 1;
            if guard > 100000 { crate::fatal("P_SetMobjState: endless state cycle"); }
        }
        true
    }

    // ---- movement (04 §4) ----
    fn xy_movement(&mut self, mo: MobjId) {
        let (momx, momy, flags) = { let m = self.mo(mo); (m.momx, m.momy, m.flags) };
        if momx == 0 && momy == 0 {
            if flags & MF_CHARGING != 0 {
                let typ = { let m = self.mo_mut(mo); m.flags &= !MF_CHARGING; m.momx = 0; m.momy = 0; m.momz = 0; m.typ };
                let s = self.info.mobjinfo[typ].spawnstate;
                self.set_mobj_state(mo, s);
            }
            return;
        }
        let player = self.mo(mo).player;
        {
            let m = self.mo_mut(mo);
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let (mut xmove, mut ymove) = { let m = self.mo(mo); (m.momx, m.momy) };
        loop {
            let (x, y) = { let m = self.mo(mo); (m.x, m.y) };
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = x.wrapping_add(xmove / 2); ptryy = y.wrapping_add(ymove / 2);
                xmove >>= 1; ymove >>= 1;
            } else {
                ptryx = x.wrapping_add(xmove); ptryy = y.wrapping_add(ymove);
                xmove = 0; ymove = 0;
            }
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mo(mo).player.is_some() {
                    self.slide_move(mo);
                } else if self.mo(mo).flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.g.ceilingline {
                        if let Some(b) = self.map().lines[cl].backsector {
                            if self.map().sectors[b].ceilingpic == self.assets.skyflatnum {
                                self.remove_mobj(mo);
                                return;
                            }
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    let m = self.mo_mut(mo); m.momx = 0; m.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 { break; }
        }
        // slowing down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 { let m = self.mo_mut(mo); m.momx = 0; m.momy = 0; return; }
        }
        let (flags, z, floorz, momx, momy, ss) = { let m = self.mo(mo); (m.flags, m.z, m.floorz, m.momx, m.momy, m.subsector) };
        if flags & (MF_MISSILE | MF_CHARGING) != 0 { return; }
        if z > floorz { return; }
        if flags & MF_CORPSE != 0 {
            if momx > FRACUNIT / 4 || momx < -FRACUNIT / 4 || momy > FRACUNIT / 4 || momy < -FRACUNIT / 4 {
                let sec = self.map().subsectors[ss].sector;
                if floorz != self.map().sectors[sec].floorheight { return; }
            }
        }
        let still = momx > -STOPSPEED && momx < STOPSPEED && momy > -STOPSPEED && momy < STOPSPEED
            && player.map(|p| self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0).unwrap_or(true);
        if still {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let st = self.mo(pmo).state;
                    if (S_PLAY_RUN1..S_PLAY_RUN1 + 4).contains(&st) { self.set_mobj_state(pmo, S_PLAY); }
                }
            }
            let m = self.mo_mut(mo); m.momx = 0; m.momy = 0;
        } else {
            let m = self.mo_mut(mo); m.momx = fixed_mul(m.momx, FRICTION); m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, mo: MobjId) {
        let ultimate = self.version == crate::game::GameVersion::Ultimate;
        if let Some(p) = self.mo(mo).player {
            let (z, fz) = { let m = self.mo(mo); (m.z, m.floorz) };
            if z < fz {
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(fz.wrapping_sub(z));
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        { let m = self.mo_mut(mo); m.z = m.z.wrapping_add(m.momz); }
        let (flags, target) = { let m = self.mo(mo); (m.flags, m.target) };
        if flags & MF_FLOATS != 0 {
            if let Some(t) = target {
                if flags & (MF_CHARGING | MF_ADJUSTING_HEIGHT) == 0 {
                    let (tx, ty, tz) = { let m = self.mo(t); (m.x, m.y, m.z) };
                    let m = self.mo_mut(mo);
                    let dist = approx_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
                    let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() { m.z = m.z.wrapping_sub(FLOATSPEED); }
                    else if delta > 0 && dist < delta.wrapping_mul(3) { m.z = m.z.wrapping_add(FLOATSPEED); }
                }
            }
        }
        let (z, fz) = { let m = self.mo(mo); (m.z, m.floorz) };
        if z <= fz {
            if ultimate && self.mo(mo).flags & MF_CHARGING != 0 { let m = self.mo_mut(mo); m.momz = m.momz.wrapping_neg(); }
            if self.mo(mo).momz < 0 {
                let (pl, momz) = { let m = self.mo(mo); (m.player, m.momz) };
                if let Some(p) = pl {
                    if momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = momz >> 3;
                        self.start_sound(Some(mo), SFX_OOF);
                    }
                }
                self.mo_mut(mo).momz = 0;
            }
            { let m = self.mo_mut(mo); m.z = m.floorz; }
            if !ultimate && self.mo(mo).flags & MF_CHARGING != 0 { let m = self.mo_mut(mo); m.momz = m.momz.wrapping_neg(); }
            let f = self.mo(mo).flags;
            if f & MF_MISSILE != 0 && f & MF_NO_CLIPPING == 0 { self.explode_missile(mo); return; }
        } else if self.mo(mo).flags & MF_NO_GRAVITY == 0 {
            let m = self.mo_mut(mo);
            if m.momz == 0 { m.momz = -GRAVITY * 2; } else { m.momz = m.momz.wrapping_sub(GRAVITY); }
        }
        let (z, h, cz) = { let m = self.mo(mo); (m.z, m.height, m.ceilingz) };
        if z.wrapping_add(h) > cz {
            let m = self.mo_mut(mo);
            if m.momz > 0 { m.momz = 0; }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_CHARGING != 0 { m.momz = m.momz.wrapping_neg(); }
            let f = m.flags;
            if f & MF_MISSILE != 0 && f & MF_NO_CLIPPING == 0 { self.explode_missile(mo); }
        }
    }

    fn nightmare_respawn(&mut self, mobj: MobjId) {
        let (sp, typ, flags) = { let m = self.mo(mobj); (m.spawnpoint, m.typ, m.flags) };
        let x = (sp.x as i32) << FRACBITS; let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mobj, x, y) { return; }
        let _ = flags;
        let (mx, my, ss) = { let m = self.mo(mobj); (m.x, m.y, m.subsector) };
        let sec = self.map().subsectors[ss].sector;
        let fh = self.map().sectors[sec].floorheight;
        let mo = self.spawn_mobj(mx, my, fh, MT_TELEPORT_FOG);
        self.start_sound(Some(mo), SFX_TELEPT);
        let sec2 = self.map().sector_at(x, y);
        let fh2 = self.map().sectors[sec2].floorheight;
        let mo = self.spawn_mobj(x, y, fh2, MT_TELEPORT_FOG);
        self.start_sound(Some(mo), SFX_TELEPT);
        let z = if self.info.mobjinfo[typ].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, typ);
        {
            let m = self.mo_mut(mo);
            m.spawnpoint = sp;
            m.angle = ANG45.wrapping_mul((sp.angle / 45) as i32 as u32);
            if sp.options & 8 != 0 { m.flags |= MF_AMBUSH; }
            m.reactiontime = 18;
        }
        self.remove_mobj(mobj);
    }

    /// An object's turn (04 §4).
    pub fn mobj_thinker(&mut self, mo: MobjId) {
        let (momx, momy, flags) = { let m = self.mo(mo); (m.momx, m.momy, m.flags) };
        if momx != 0 || momy != 0 || flags & MF_CHARGING != 0 {
            self.xy_movement(mo);
            if self.mo(mo).removed { return; }
        }
        let (z, fz, momz) = { let m = self.mo(mo); (m.z, m.floorz, m.momz) };
        if z != fz || momz != 0 {
            self.z_movement(mo);
            if self.mo(mo).removed { return; }
        }
        let tics = self.mo(mo).tics;
        if tics != -1 {
            let t = tics - 1;
            self.mo_mut(mo).tics = t;
            if t == 0 {
                let next = self.info.states[self.mo(mo).state as usize].next;
                self.set_mobj_state(mo, next);
            }
        } else {
            if self.mo(mo).flags & MF_COUNTS_AS_KILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mo_mut(mo).movecount += 1;
            if self.mo(mo).movecount < 12 * 35 { return; }
            if self.lvl().leveltime & 31 != 0 { return; }
            if self.rng.p() > 4 { return; }
            self.nightmare_respawn(mo);
        }
    }

    // ---- missiles, puffs and blood (04 §6) ----
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.spread(10));
        let th = self.spawn_mobj(x, y, z, MT_BULLET_PUFF);
        let r = self.rng.p() & 3;
        { let m = self.mo_mut(th); m.momz = FRACUNIT; m.tics -= r; if m.tics < 1 { m.tics = 1; } }
        if self.g.attackrange == crate::game::pmap::MELEERANGE { self.set_mobj_state(th, S_PUFF3); }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.spread(10));
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        let r = self.rng.p() & 3;
        { let m = self.mo_mut(th); m.momz = FRACUNIT * 2; m.tics -= r; if m.tics < 1 { m.tics = 1; } }
        if (9..=12).contains(&damage) { self.set_mobj_state(th, S_BLOOD2); } else if damage < 9 { self.set_mobj_state(th, S_BLOOD3); }
    }

    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.rng.p() & 3;
        {
            let m = self.mo_mut(th);
            m.tics -= r; if m.tics < 1 { m.tics = 1; }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = { let m = self.mo(th); (m.x, m.y) };
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }

    pub fn explode_missile(&mut self, mo: MobjId) {
        let typ = { let m = self.mo_mut(mo); m.momx = 0; m.momy = 0; m.momz = 0; m.typ };
        let ds = self.info.mobjinfo[typ].deathstate;
        self.set_mobj_state(mo, ds);
        let r = self.rng.p() & 3;
        { let m = self.mo_mut(mo); m.tics -= r; if m.tics < 1 { m.tics = 1; } m.flags &= !MF_MISSILE; }
        let snd = self.info.mobjinfo[typ].deathsound;
        if snd != 0 { self.start_sound(Some(mo), snd); }
    }

    /// A monster's missile (04 §6.2). dest None: as if an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, typ: usize) -> MobjId {
        let (sx, sy, sz) = { let m = self.mo(source); (m.x, m.y, m.z) };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), typ);
        let ss = self.info.mobjinfo[typ].seesound;
        if ss != 0 { self.start_sound(Some(th), ss); }
        self.mo_mut(th).target = Some(source);
        let (dx, dy, dz, dflags) = match dest { Some(d) => { let m = self.mo(d); (m.x, m.y, m.z, m.flags) } None => (0, 0, 0, 0) };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOWED != 0 { an = an.wrapping_add(self.rng.spread(20) as u32); }
        let speed = self.info.mobjinfo[typ].speed;
        {
            let m = self.mo_mut(th);
            m.angle = an;
            let a = fine(an);
            m.momx = fixed_mul(speed, finecosine(a));
            m.momy = fixed_mul(speed, finesine(a));
        }
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        self.mo_mut(th).momz = (dz.wrapping_sub(sz)) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: MobjId, typ: usize) {
        let sa = self.mo(source).angle;
        let mut an = sa;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.g.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.g.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.g.linetarget.is_none() { an = sa; slope = 0; }
        }
        let (x, y, z) = { let m = self.mo(source); (m.x, m.y, m.z) };
        let th = self.spawn_mobj(x, y, z.wrapping_add(32 * FRACUNIT), typ);
        let ss = self.info.mobjinfo[typ].seesound;
        if ss != 0 { self.start_sound(Some(th), ss); }
        let speed = self.info.mobjinfo[typ].speed;
        {
            let m = self.mo_mut(th);
            m.target = Some(source);
            m.angle = an;
            let a = fine(an);
            m.momx = fixed_mul(speed, finecosine(a));
            m.momy = fixed_mul(speed, finesine(a));
            m.momz = fixed_mul(speed, slope);
        }
        self.check_missile_spawn(th);
    }

    // ---- placing map things and players (04 §5, §7) ----
    pub fn spawn_player(&mut self, mthing: MapThing) {
        let pn = (mthing.typ - 1) as usize;
        if pn >= 4 || !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PST_REBORN { self.player_reborn(pn); }
        let x = (mthing.x as i32) << FRACBITS; let y = (mthing.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        let health = self.players[pn].health;
        {
            let m = self.mo_mut(mobj);
            if mthing.typ > 1 { m.flags = m.flags.wrapping_add(((mthing.typ - 1) as i32) << 26); }
            m.angle = ANG45.wrapping_mul((mthing.angle / 45) as i32 as u32);
            m.player = Some(pn);
            m.health = health;
        }
        {
            let p = &mut self.players[pn];
            p.mo = Some(mobj); p.playerstate = PST_LIVE; p.refire = 0; p.message = None; p.damagecount = 0; p.bonuscount = 0;
            p.extralight = 0; p.fixedcolormap = 0; p.viewheight = VIEWHEIGHT;
        }
        self.setup_psprites(pn);
        if self.deathmatch != 0 { self.players[pn].cards = [true; 6]; }
        if pn == self.consoleplayer { self.ui_events.push(crate::game::UiEvent::PlayerSpawned(pn)); }
    }

    /// Returns false to stop placing (04 §5.1 Doom 1 rule).
    pub fn spawn_map_thing(&mut self, mthing: MapThing) -> bool {
        if mthing.typ == 11 {
            let l = self.lvl_mut();
            if l.deathmatchstarts.len() < 10 { l.deathmatchstarts.push(mthing); }
            return true;
        }
        if mthing.typ <= 0 { return true; }
        if mthing.typ <= 4 {
            let pn = (mthing.typ - 1) as usize;
            self.playerstarts[pn] = mthing;
            self.playerstart_known[pn] = true;
            if self.deathmatch == 0 { self.spawn_player(mthing); }
            return true;
        }
        if !self.netgame && mthing.options & 16 != 0 { return true; }
        let bit: i32 = if self.gameskill == 0 { 1 } else if self.gameskill == 4 { 4 } else if self.gameskill < 0 { 1 << 30 } else { 1 << (self.gameskill - 1) };
        if (mthing.options as i32) & bit == 0 { return true; }
        let Some(i) = self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.typ as i32) else {
            crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.typ, mthing.x, mthing.y));
        };
        if self.deathmatch != 0 && self.info.mobjinfo[i].flags & MF_NOT_IN_DEATHMATCH != 0 { return true; }
        if self.opts.nomonsters && (i == MT_LOST_SOUL || self.info.mobjinfo[i].flags & MF_COUNTS_AS_KILL != 0) { return true; }
        let x = (mthing.x as i32) << FRACBITS; let y = (mthing.y as i32) << FRACBITS;
        let z = if self.info.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mo_mut(mobj).spawnpoint = mthing;
        let tics = self.mo(mobj).tics;
        if tics > 0 { let r = self.rng.p(); self.mo_mut(mobj).tics = 1 + (r % tics); }
        let flags = self.mo(mobj).flags;
        if flags & MF_COUNTS_AS_KILL != 0 { self.lvl_mut().totalkills += 1; }
        if flags & MF_COUNTS_AS_ITEM != 0 { self.lvl_mut().totalitems += 1; }
        let m = self.mo_mut(mobj);
        m.angle = ANG45.wrapping_mul((mthing.angle / 45) as i32 as u32);
        if mthing.options & 8 != 0 { m.flags |= MF_AMBUSH; }
        true
    }

    /// Item respawn (04 §8.2), once per tic in altdeath.
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 { return; }
        let lt = self.lvl().leveltime;
        let Some(&(mthing, t)) = self.lvl().itemrespawnque.front() else { return };
        if lt - t < 30 * 35 { return; }
        let x = (mthing.x as i32) << FRACBITS; let y = (mthing.y as i32) << FRACBITS;
        let sec = self.map().sector_at(x, y);
        let fh = self.map().sectors[sec].floorheight;
        let mo = self.spawn_mobj(x, y, fh, MT_ITEM_FOG);
        self.start_sound(Some(mo), SFX_ITMBK);
        let Some(i) = self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.typ as i32) else {
            crate::fatal("P_RespawnSpecials: unknown type");
        };
        let z = if self.info.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        { let m = self.mo_mut(mo); m.spawnpoint = mthing; m.angle = ANG45.wrapping_mul((mthing.angle / 45) as i32 as u32); }
        self.lvl_mut().itemrespawnque.pop_front();
    }
}
