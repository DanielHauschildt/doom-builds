// Objects: creation, removal, states, movement (chapter 04).
use crate::fixed::*;
use crate::game::*;
use crate::tables::{mt, sfx, Action};

pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xE600;
pub const FLOATSPEED: i32 = 4 * FRACUNIT;

impl Game {
    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    pub fn add_mover(&mut self, kind: MoverKind) -> usize {
        let id = self.movers.len();
        let th = self.add_thinker(Thinker::Mover(id));
        self.movers.push(Mover { kind, removed: false, thinker: th });
        id
    }

    pub fn remove_mover(&mut self, id: usize) {
        if self.movers[id].removed {
            return;
        }
        self.movers[id].removed = true;
        let th = self.movers[id].thinker;
        self.thinkers[th] = Thinker::Removed;
        self.removed_thinkers += 1;
    }

    /// P_SpawnMobj
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.info.mobjinfo[type_];
        let reactiontime = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.rng.p_random() % MAXPLAYERS as i32;
        let st = self.info.states[info.spawnstate as usize];
        let id = self.mobjs.len();
        let m = Mobj {
            x,
            y,
            z: 0,
            snext: None,
            sprev: None,
            angle: 0,
            sprite: st.sprite,
            frame: st.frame,
            bnext: None,
            bprev: None,
            subsector: 0,
            floorz: 0,
            ceilingz: 0,
            radius: info.radius,
            height: info.height,
            momx: 0,
            momy: 0,
            momz: 0,
            validcount: 0,
            type_,
            tics: st.tics,
            state: info.spawnstate,
            flags: info.flags,
            health: info.spawnhealth,
            movedir: 0,
            movecount: 0,
            target: None,
            reactiontime,
            threshold: 0,
            player: None,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: None,
            removed: false,
            thinker: 0,
            blocknum: None,
        };
        self.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.mobj_sector(id);
        let fz = self.lvl.sectors[sec].floorheight;
        let cz = self.lvl.sectors[sec].ceilingheight;
        let m = &mut self.mobjs[id];
        m.floorz = fz;
        m.ceilingz = cz;
        m.z = if z == ONFLOORZ {
            fz
        } else if z == ONCEILINGZ {
            cz.wrapping_sub(info.height)
        } else {
            z
        };
        let th = self.add_thinker(Thinker::Mobj(id));
        self.mobjs[id].thinker = th;
        id
    }

    /// P_RemoveMobj
    pub fn remove_mobj(&mut self, id: MobjId) {
        if self.mobjs[id].removed {
            return;
        }
        let (flags, type_, sp) = (self.mobjs[id].flags, self.mobjs[id].type_, self.mobjs[id].spawnpoint);
        if flags & MF_SPECIAL != 0 && flags & MF_DROPPED == 0 && type_ != mt::INVULNERABILITY && type_ != mt::PARTIAL_INVISIBILITY {
            self.itemrespawnque.push((sp, self.leveltime));
            if self.itemrespawnque.len() > 127 {
                self.itemrespawnque.remove(0);
            }
        }
        self.unset_thing_position(id);
        self.stop_sound_origin(id);
        self.mobjs[id].removed = true;
        let th = self.mobjs[id].thinker;
        self.thinkers[th] = Thinker::Removed;
        self.removed_thinkers += 1;
    }

    /// P_SetMobjState. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: MobjId, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.remove_mobj(id);
                return false;
            }
            let st = self.info.states[state as usize];
            {
                let m = &mut self.mobjs[id];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(id, st.action);
            }
            state = st.next;
            if self.mobjs[id].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("P_SetMobjState: endless chain of states");
            }
        }
        true
    }

    /// P_MobjThinker
    pub fn mobj_thinker(&mut self, id: MobjId) {
        let m = &self.mobjs[id];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
            self.xy_movement(id);
            if self.mobjs[id].removed {
                return;
            }
        }
        let m = &self.mobjs[id];
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(id);
            if self.mobjs[id].removed {
                return;
            }
        }
        if self.mobjs[id].tics != -1 {
            self.mobjs[id].tics -= 1;
            if self.mobjs[id].tics == 0 {
                let next = self.info.states[self.mobjs[id].state as usize].next;
                self.set_mobj_state(id, next);
            }
        } else {
            if self.mobjs[id].flags & MF_COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[id].movecount += 1;
            if self.mobjs[id].movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.rng.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(id);
        }
    }

    fn xy_movement(&mut self, mo: MobjId) {
        if self.mobjs[mo].momx == 0 && self.mobjs[mo].momy == 0 {
            if self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_SKULLFLY;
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
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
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
                if self.mobjs[mo].player.is_some() {
                    self.slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.lvl.lines[cl].backsector {
                            if self.lvl.sectors[bs].ceilingpic == self.skyflatnum {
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
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[mo].momx = 0;
                self.mobjs[mo].momy = 0;
                return;
            }
        }
        let m = &self.mobjs[mo];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.mobj_sector(mo);
                if m.floorz != self.lvl.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let m = &self.mobjs[mo];
        let stopped = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let noinput = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if stopped && noinput {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.mobjs[pmo].state;
                    if (150..=153).contains(&s) {
                        self.set_mobj_state(pmo, 149);
                    }
                }
            }
            self.mobjs[mo].momx = 0;
            self.mobjs[mo].momy = 0;
        } else {
            let m = &mut self.mobjs[mo];
            let fr = if crate::vanilla() { 0xE800 } else { FRICTION };
            m.momx = fixed_mul(m.momx, fr);
            m.momy = fixed_mul(m.momy, fr);
        }
    }

    fn z_movement(&mut self, mo: MobjId) {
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
        let (flags, target) = (self.mobjs[mo].flags, self.mobjs[mo].target);
        if flags & MF_FLOAT != 0 {
            if let Some(t) = target {
                if flags & MF_SKULLFLY == 0 && flags & MF_INFLOAT == 0 {
                    let (tx, ty, tz) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z);
                    let m = &mut self.mobjs[mo];
                    let dist = approx_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
                    let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        m.z = m.z.wrapping_sub(FLOATSPEED);
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        m.z = m.z.wrapping_add(FLOATSPEED);
                    }
                }
            }
        }
        let ultimate_bounce = self.version >= Version::Ultimate;
        if self.mobjs[mo].z <= self.mobjs[mo].floorz {
            if ultimate_bounce && self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].momz < 0 {
                if let Some(p) = self.mobjs[mo].player {
                    if self.mobjs[mo].momz < -8 * FRACUNIT {
                        self.players[p].deltaviewheight = self.mobjs[mo].momz >> 3;
                        self.start_sound(SoundOrigin::Mobj(mo), sfx::OOF);
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            self.mobjs[mo].z = self.mobjs[mo].floorz;
            if !ultimate_bounce && self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                self.mobjs[mo].momz = self.mobjs[mo].momz.wrapping_neg();
            }
            if self.mobjs[mo].flags & MF_MISSILE != 0 && self.mobjs[mo].flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mobjs[mo].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 {
                m.momz = if crate::vanilla() { -2 * FRACUNIT } else { -3 * FRACUNIT };
            } else {
                m.momz = m.momz.wrapping_sub(if crate::vanilla() { FRACUNIT } else { FRACUNIT + FRACUNIT / 2 });
            }
        }
        let m = &self.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let m = &mut self.mobjs[mo];
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mobj: MobjId) {
        let sp = self.mobjs[mobj].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mobj, x, y) {
            return;
        }
        let (mx, my) = (self.mobjs[mobj].x, self.mobjs[mobj].y);
        let sec = self.sector_at(mx, my);
        let fz = self.lvl.sectors[sec].floorheight;
        let mo = self.spawn_mobj(mx, my, fz, mt::TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), sfx::TELEPT);
        let sec = self.sector_at(x, y);
        let fz = self.lvl.sectors[sec].floorheight;
        let mo = self.spawn_mobj(x, y, fz, mt::TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), sfx::TELEPT);
        let t = self.mobjs[mobj].type_;
        let z = if self.info.mobjinfo[t].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, t);
        self.mobjs[mo].spawnpoint = sp;
        self.mobjs[mo].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
        self.mobjs[mo].reactiontime = 18;
        self.remove_mobj(mobj);
    }

    /// P_RespawnSpecials
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.itemrespawnque.is_empty() {
            return;
        }
        let (mthing, time) = self.itemrespawnque[0];
        if self.leveltime.wrapping_sub(time) < 30 * 35 {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let sec = self.sector_at(x, y);
        let fz = self.lvl.sectors[sec].floorheight;
        let mo = self.spawn_mobj(x, y, fz, mt::ITEM_FOG);
        self.start_sound(SoundOrigin::Mobj(mo), sfx::ITMBK);
        let Some(i) = self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.type_ as i32) else {
            crate::fatal(&format!("P_RespawnSpecials: Failed to find mobj type with doomednum {}", mthing.type_));
        };
        let z = if self.info.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mthing;
        self.mobjs[mo].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.itemrespawnque.remove(0);
    }

    /// G_PlayerReborn: the starting values.
    pub fn player_reborn(&mut self, p: usize) {
        let old = &self.players[p];
        let frags = old.frags;
        let (k, i, s) = (old.killcount, old.itemcount, old.secretcount);
        let mut n = Player::new();
        n.frags = frags;
        n.killcount = k;
        n.itemcount = i;
        n.secretcount = s;
        n.usedown = true;
        n.attackdown = true;
        n.playerstate = PlayerState::Live;
        n.health = self.info.initial_health;
        n.readyweapon = WP_PISTOL;
        n.pendingweapon = WP_PISTOL;
        n.weaponowned[WP_FIST as usize] = true;
        n.weaponowned[WP_PISTOL as usize] = true;
        n.ammo[AM_CLIP] = self.info.initial_bullets;
        n.maxammo = MAXAMMO;
        self.players[p] = n;
    }

    /// P_SpawnPlayer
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
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        if mthing.type_ > 1 {
            self.mobjs[mobj].flags = self.mobjs[mobj].flags.wrapping_add(((mthing.type_ as i32) - 1) << MF_TRANSSHIFT);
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
        if pn == self.consoleplayer {
            self.statusbar_reset = true;
            self.st_start();
        }
    }

    /// P_SpawnMapThing
    pub fn spawn_map_thing(&mut self, mthing: MapThing) {
        if mthing.type_ == 11 {
            if self.dmatch_starts.len() < 10 {
                self.dmatch_starts.push(mthing);
            }
            return;
        }
        if mthing.type_ <= 0 {
            return;
        }
        if mthing.type_ <= 4 {
            let i = (mthing.type_ - 1) as usize;
            self.playerstarts[i] = mthing;
            self.playerstart_set[i] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mthing);
            }
            return;
        }
        if !self.netgame && (mthing.options & 16) != 0 {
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
        let Some(i) = self.info.mobjinfo.iter().position(|mi| mi.doomednum == mthing.type_ as i32) else {
            crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.type_, mthing.x, mthing.y));
        };
        let iflags = self.info.mobjinfo[i].flags;
        if self.deathmatch != 0 && iflags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::LOST_SOUL || iflags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if iflags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mobjs[mobj].spawnpoint = mthing;
        if self.mobjs[mobj].tics > 0 {
            let r = self.rng.p_random();
            self.mobjs[mobj].tics = 1 + (r % self.mobjs[mobj].tics);
        }
        if self.mobjs[mobj].flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if self.mobjs[mobj].flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        self.mobjs[mobj].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 {
            self.mobjs[mobj].flags |= MF_AMBUSH;
        }
    }

    fn shorten_tics(&mut self, mo: MobjId) {
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    /// P_SpawnPuff
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BULLET_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        self.shorten_tics(th);
        if self.attackrange == 64 * FRACUNIT {
            self.set_mobj_state(th, 95);
        }
    }

    /// P_SpawnBlood
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        self.shorten_tics(th);
        if (9..=12).contains(&damage) {
            self.set_mobj_state(th, 91);
        } else if damage < 9 {
            self.set_mobj_state(th, 92);
        }
    }

    /// P_ExplodeMissile
    pub fn explode_missile(&mut self, mo: MobjId) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let t = self.mobjs[mo].type_;
        let ds = self.info.mobjinfo[t].deathstate;
        self.set_mobj_state(mo, ds);
        self.shorten_tics(mo);
        self.mobjs[mo].flags &= !MF_MISSILE;
        let snd = self.info.mobjinfo[t].deathsound;
        if snd != 0 {
            self.start_sound(SoundOrigin::Mobj(mo), snd);
        }
    }

    /// P_CheckMissileSpawn: the launch check
    pub fn check_missile_spawn(&mut self, th: MobjId) {
        self.shorten_tics(th);
        {
            let m = &mut self.mobjs[th];
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = (self.mobjs[th].x, self.mobjs[th].y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// P_SpawnMissile. `dest` None acts as an unshadowed object at 0,0,0.
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, type_: usize) -> MobjId {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), type_);
        let see = self.info.mobjinfo[type_].seesound;
        if see != 0 {
            self.start_sound(SoundOrigin::Mobj(th), see);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => (self.mobjs[d].x, self.mobjs[d].y, self.mobjs[d].z, self.mobjs[d].flags),
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.rng.p_subrandom() << 20) as u32);
        }
        let speed = self.info.mobjinfo[type_].speed;
        {
            let m = &mut self.mobjs[th];
            m.angle = an;
            m.momx = fixed_mul(speed, finecosine(fine(an)));
            m.momy = fixed_mul(speed, finesine(fine(an)));
        }
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 {
            dist = 1;
        }
        self.mobjs[th].momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    /// P_SpawnPlayerMissile
    pub fn spawn_player_missile(&mut self, source: MobjId, type_: usize) {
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
        let see = self.info.mobjinfo[type_].seesound;
        if see != 0 {
            self.start_sound(SoundOrigin::Mobj(th), see);
        }
        let speed = self.info.mobjinfo[type_].speed;
        {
            let m = &mut self.mobjs[th];
            m.target = Some(source);
            m.angle = an;
            m.momx = fixed_mul(speed, finecosine(fine(an)));
            m.momy = fixed_mul(speed, finesine(fine(an)));
            m.momz = fixed_mul(speed, slope);
        }
        self.check_missile_spawn(th);
    }
}
