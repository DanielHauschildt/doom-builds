//! Thinkers, mobjs, spawning, movement (spec chapter 04).
use crate::fixed::*;
use crate::game::*;
use crate::level::*;
use crate::tables::*;

pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xE800;
pub const GRAVITY: i32 = FRACUNIT;
pub const FLOATSPEED: i32 = 4 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;

impl Game {
    // ---------------- thinker list ----------------
    pub fn p_init_thinkers(&mut self) {
        // mark every old mobj removed (memory of previous level is freed)
        for m in self.mobjs.iter_mut() {
            m.removed = true;
        }
        self.thinkers.clear();
        self.thinkers.push(Thinker { prev: 0, next: 0, func: ThinkFn::Active, data: TData::Cap });
    }

    pub fn p_add_thinker(&mut self, data: TData) -> usize {
        let id = self.thinkers.len();
        let tail = self.thinkers[0].prev;
        self.thinkers.push(Thinker { prev: tail, next: 0, func: ThinkFn::Active, data });
        self.thinkers[tail].next = id;
        self.thinkers[0].prev = id;
        id
    }

    pub fn p_remove_thinker(&mut self, id: usize) {
        self.thinkers[id].func = ThinkFn::Removed;
        if let TData::Mobj(m) = self.thinkers[id].data {
            self.mobjs[m].removed = true;
        }
    }

    pub fn p_run_thinkers(&mut self) {
        let mut cur = self.thinkers[0].next;
        while cur != 0 {
            let t = self.thinkers[cur];
            match t.func {
                ThinkFn::Removed => {
                    let (p, n) = (t.prev, t.next);
                    self.thinkers[n].prev = p;
                    self.thinkers[p].next = n;
                }
                ThinkFn::Null => {}
                ThinkFn::Active => match t.data {
                    TData::Mobj(m) => self.p_mobj_thinker(m),
                    TData::Door(_) => self.t_vertical_door(cur),
                    TData::Floor(_) => self.t_move_floor(cur),
                    TData::Ceiling(_) => self.t_move_ceiling(cur),
                    TData::Plat(_) => self.t_plat_raise(cur),
                    TData::Flash(_) => self.t_light_flash(cur),
                    TData::Strobe(_) => self.t_strobe_flash(cur),
                    TData::Glow(_) => self.t_glow(cur),
                    TData::Fire(_) => self.t_fire_flicker(cur),
                    TData::Cap => {}
                },
            }
            cur = self.thinkers[cur].next;
        }
    }

    #[inline]
    pub fn mo_sector(&self, m: usize) -> usize {
        self.lv.subsectors[self.mobjs[m].subsector].sector
    }

    // ---------------- states ----------------
    pub fn p_set_mobj_state(&mut self, mo: usize, state: usize) -> bool {
        let mut state = state;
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

    pub fn p_explode_missile(&mut self, mo: usize) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ds = self.mobjinfo[self.mobjs[mo].type_].deathstate as usize;
        self.p_set_mobj_state(mo, ds);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let snd = self.mobjinfo[m.type_].deathsound;
        if snd != 0 {
            self.start_sound_mo(mo, snd);
        }
    }

    // ---------------- spawning ----------------
    pub fn p_spawn_mobj(&mut self, x: i32, y: i32, z: i32, type_: usize) -> usize {
        let info = self.mobjinfo[type_];
        let id = self.mobjs.len();
        let mut m = Mobj { type_, x, y, radius: info.radius, height: info.height, flags: info.flags, health: info.spawnhealth, ..Default::default() };
        if self.gameskill != SK_NIGHTMARE {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate as usize];
        m.state = info.spawnstate as usize;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        self.mobjs.push(m);
        self.p_set_thing_position(id);
        let sec = self.mo_sector(id);
        let (fh, ch) = (self.lv.sectors[sec].floorheight, self.lv.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[id];
        m.floorz = fh;
        m.ceilingz = ch;
        if z == ONFLOORZ {
            m.z = m.floorz;
        } else if z == ONCEILINGZ {
            m.z = m.ceilingz.wrapping_sub(info.height);
        } else {
            m.z = z;
        }
        let t = self.p_add_thinker(TData::Mobj(id));
        self.mobjs[id].thinker = t;
        id
    }

    pub fn p_remove_mobj(&mut self, mo: usize) {
        let (flags, type_, sp) = (self.mobjs[mo].flags, self.mobjs[mo].type_, self.mobjs[mo].spawnpoint);
        if flags & MF_SPECIAL != 0 && flags & MF_DROPPED == 0 && type_ != MT_INV && type_ != MT_INS {
            self.itemrespawnque[self.iquehead] = sp;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.p_unset_thing_position(mo);
        self.stop_sound(mo);
        let t = self.mobjs[mo].thinker;
        self.p_remove_thinker(t);
    }

    pub fn p_respawn_specials(&mut self) {
        if self.deathmatch != 2 || self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 {
            return;
        }
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = self.lv.point_in_subsector(x, y);
        let fh = self.lv.sectors[self.lv.subsectors[ss].sector].floorheight;
        let mo = self.p_spawn_mobj(x, y, fh, MT_IFOG);
        self.start_sound_mo(mo, sfx_itmbk);
        let i = (0..NUMMOBJTYPES).find(|&i| self.mobjinfo[i].doomednum == mt.type_ as i32).unwrap_or(0);
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.p_spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mt;
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & 127;
    }

    pub fn p_spawn_player(&mut self, mt: &MapThing) {
        let pn = (mt.type_ - 1) as usize;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PST_REBORN {
            self.g_player_reborn(pn);
        }
        let mo = self.p_spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, ONFLOORZ, MT_PLAYER);
        if mt.type_ > 1 {
            self.mobjs[mo].flags |= ((mt.type_ as i32) - 1) << MF_TRANSSHIFT;
        }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.mobjs[mo].player = Some(pn);
        self.mobjs[mo].health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = Some(mo);
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.p_setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.st_hu_start();
        }
    }

    pub fn p_spawn_map_thing(&mut self, mt: &MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(*mt);
            }
            return;
        }
        if mt.type_ <= 4 {
            if mt.type_ <= 0 {
                return;
            }
            self.playerstarts[(mt.type_ - 1) as usize] = *mt;
            if self.deathmatch == 0 {
                self.p_spawn_player(mt);
            }
            return;
        }
        if !self.netgame && (mt.options & 16) != 0 {
            return;
        }
        let bit = if self.gameskill == SK_BABY {
            1
        } else if self.gameskill == SK_NIGHTMARE {
            4
        } else {
            1 << (self.gameskill - 1)
        };
        if mt.options as i32 & bit == 0 {
            return;
        }
        let i = (0..NUMMOBJTYPES)
            .find(|&i| self.mobjinfo[i].doomednum == mt.type_ as i32)
            .unwrap_or_else(|| panic!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y));
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || self.mobjinfo[i].flags & MF_COUNTKILL != 0) {
            return;
        }
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.p_spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, i);
        self.mobjs[mo].spawnpoint = *mt;
        if self.mobjs[mo].tics > 0 {
            let r = self.p_random();
            self.mobjs[mo].tics = 1 + r % self.mobjs[mo].tics;
        }
        if self.mobjs[mo].flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if self.mobjs[mo].flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 {
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
    }

    pub fn p_setup_level(&mut self) {
        self.s_start();
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.p_init_thinkers();
        let name = if self.gamemode == GameMode::Commercial {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        };
        let lump = self.wad.get_num(&name);
        self.leveltime = 0;
        self.load_level_data(lump);
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        let things = std::mem::take(&mut self.lv.things);
        for mt in things.iter() {
            if self.gamemode != GameMode::Commercial && [68, 64, 88, 89, 69, 67, 71, 65, 66, 84].contains(&mt.type_) {
                break;
            }
            self.p_spawn_map_thing(mt);
        }
        self.lv.things = things;
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.g_deathmatch_spawn_player(i);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.p_spawn_specials();
    }

    // ---------------- thinker ----------------
    pub fn p_mobj_thinker(&mut self, mo: usize) {
        let m = &self.mobjs[mo];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
            self.p_xy_movement(mo);
            if self.mobjs[mo].removed {
                return;
            }
        }
        let m = &self.mobjs[mo];
        if m.z != m.floorz || m.momz != 0 {
            self.p_z_movement(mo);
            if self.mobjs[mo].removed {
                return;
            }
        }
        if self.mobjs[mo].tics != -1 {
            self.mobjs[mo].tics -= 1;
            if self.mobjs[mo].tics == 0 {
                let ns = self.states[self.mobjs[mo].state].nextstate;
                if !self.p_set_mobj_state(mo, ns) {
                    return;
                }
            }
        } else {
            if self.mobjs[mo].flags & MF_COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[mo].movecount += 1;
            if self.mobjs[mo].movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.p_random() > 4 {
                return;
            }
            self.p_nightmare_respawn(mo);
        }
    }

    pub fn p_nightmare_respawn(&mut self, mobj: usize) {
        let sp = self.mobjs[mobj].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.p_check_position(mobj, x, y) {
            return;
        }
        let (mx, my) = (self.mobjs[mobj].x, self.mobjs[mobj].y);
        let fh = self.lv.sectors[self.mo_sector(mobj)].floorheight;
        let mo = self.p_spawn_mobj(mx, my, fh, MT_TFOG);
        self.start_sound_mo(mo, sfx_telept);
        let ss = self.lv.point_in_subsector(x, y);
        let fh = self.lv.sectors[self.lv.subsectors[ss].sector].floorheight;
        let mo = self.p_spawn_mobj(x, y, fh, MT_TFOG);
        self.start_sound_mo(mo, sfx_telept);
        let t = self.mobjs[mobj].type_;
        let z = if self.mobjinfo[t].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.p_spawn_mobj(x, y, z, t);
        self.mobjs[mo].spawnpoint = sp;
        self.mobjs[mo].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 {
            self.mobjs[mo].flags |= MF_AMBUSH;
        }
        self.mobjs[mo].reactiontime = 18;
        self.p_remove_mobj(mobj);
    }

    pub fn p_xy_movement(&mut self, mo: usize) {
        if self.mobjs[mo].momx == 0 && self.mobjs[mo].momy == 0 {
            if self.mobjs[mo].flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let ss = self.mobjinfo[m.type_].spawnstate as usize;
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
            if !self.p_try_move(mo, ptryx, ptryy) {
                if self.mobjs[mo].player.is_some() {
                    self.p_slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.lv.lines[cl].backsector {
                            if self.lv.sectors[bs].ceilingpic == self.skyflatnum {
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
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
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
                if m.floorz != self.lv.sectors[self.mo_sector(mo)].floorheight {
                    return;
                }
            }
        }
        let m = &self.mobjs[mo];
        let still = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let nocmd = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        if still && nocmd {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.mobjs[pmo].state;
                    if (s.wrapping_sub(S_PLAY_RUN1) as u32) < 4 {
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

    pub fn p_z_movement(&mut self, mo: usize) {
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
        let m = &self.mobjs[mo];
        if m.flags & MF_FLOAT != 0 {
            if let Some(t) = m.target {
                if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                    let tm = &self.mobjs[t];
                    let dist = aprox_distance(m.x.wrapping_sub(tm.x), m.y.wrapping_sub(tm.y));
                    let delta = tm.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < -(delta.wrapping_mul(3)) {
                        self.mobjs[mo].z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mobjs[mo].z += FLOATSPEED;
                    }
                }
            }
        }
        let m = &self.mobjs[mo];
        if m.z <= m.floorz {
            // Lost soul floor bounce: Ultimate DOOM (retail) bounces before the landing
            // check; DOOM v1.9 / DOOM II negate after momz was zeroed (net: no bounce).
            // Found by demo desync (freedoom2 DEMO2 tic 5098), see spec/CHANGELOG.md.
            let correct_bounce = self.gamemode == GameMode::Retail;
            let m = &mut self.mobjs[mo];
            if correct_bounce && m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            if m.momz < 0 {
                if let Some(p) = m.player {
                    if m.momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = m.momz >> 3;
                        self.start_sound_mo(mo, sfx_oof);
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            let m = &mut self.mobjs[mo];
            m.z = m.floorz;
            if !correct_bounce && m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.p_explode_missile(mo);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz -= GRAVITY;
            }
        }
        let m = &mut self.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.p_explode_missile(mo);
            }
        }
    }

    // ---------------- spawn helpers ----------------
    pub fn p_spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z.wrapping_add(self.p_random_diff() << 10);
        let th = self.p_spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.p_set_mobj_state(th, S_PUFF3);
        }
    }

    pub fn p_spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z.wrapping_add(self.p_random_diff() << 10);
        let th = self.p_spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 {
            self.mobjs[th].tics = 1;
        }
        if (9..=12).contains(&damage) {
            self.p_set_mobj_state(th, S_BLOOD2);
        } else if damage < 9 {
            self.p_set_mobj_state(th, S_BLOOD3);
        }
    }

    pub fn p_check_missile_spawn(&mut self, th: usize) {
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.p_try_move(th, x, y) {
            self.p_explode_missile(th);
        }
    }

    pub fn p_spawn_missile(&mut self, source: usize, dest: usize, type_: usize) -> usize {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.p_spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound_mo(th, ss);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].z, self.mobjs[dest].flags);
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.p_random_diff() << 20) as u32);
        }
        let speed = self.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.angle = an;
        let f = (an >> ANGLETOFINESHIFT) as usize;
        m.momx = fixed_mul(speed, finecosine(f));
        m.momy = fixed_mul(speed, finesine(f));
        let mut dist = aprox_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy)) / speed;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.p_check_missile_spawn(th);
        th
    }

    pub fn p_spawn_player_missile(&mut self, source: usize, type_: usize) {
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
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.p_spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), type_);
        let ss = self.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound_mo(th, ss);
        }
        let speed = self.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        let f = (an >> ANGLETOFINESHIFT) as usize;
        m.momx = fixed_mul(speed, finecosine(f));
        m.momy = fixed_mul(speed, finesine(f));
        m.momz = fixed_mul(speed, slope);
        self.p_check_missile_spawn(th);
    }
}
