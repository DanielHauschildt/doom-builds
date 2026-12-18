//! Objects: creation, removal, states, movement (chapter 04).
#![allow(dead_code)]
use super::*;
use crate::data::Action;

pub const S_PLAY: usize = 149;
pub const S_PLAY_RUN1: usize = 150;
pub const S_PLAY_ATK1: usize = 154;
pub const S_PLAY_ATK2: usize = 155;
pub const S_PUFF3: usize = 95;
pub const S_BLOOD2: usize = 91;
pub const S_BLOOD3: usize = 92;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xe800;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const GRAVITY: i32 = FRACUNIT;
pub const FLOATSPEED: i32 = 4 * FRACUNIT;

impl Game {
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, typ: usize) -> Mid {
        let info = self.mobjinfo[typ];
        let st = self.states[info.spawnstate as usize];
        let reactiontime = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.rng.p() % 4;
        let m = Mobj {
            x, y, z: 0,
            snext: None, sprev: None, bnext: None, bprev: None,
            angle: 0,
            sprite: st.sprite,
            frame: st.frame,
            subsector: 0,
            floorz: 0, ceilingz: 0,
            radius: info.radius,
            height: info.height,
            momx: 0, momy: 0, momz: 0,
            validcount: 0,
            typ,
            tics: st.tics,
            state: info.spawnstate as usize,
            flags: info.flags,
            health: info.spawnhealth,
            movedir: 0, movecount: 0,
            target: None,
            reactiontime,
            threshold: 0,
            player: None,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: None,
            removed: false,
            cell: None,
        };
        let id = self.mobjs.len();
        self.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.lv.subsectors[self.mobjs[id].subsector].sector;
        let (fh, ch) = (self.lv.sectors[sec].floorheight, self.lv.sectors[sec].ceilingheight);
        let mo = &mut self.mobjs[id];
        mo.floorz = fh;
        mo.ceilingz = ch;
        mo.z = if z == ONFLOORZ { fh } else if z == ONCEILINGZ { ch.wrapping_sub(info.height) } else { z };
        self.thinkers.push(Th::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, id: Mid) {
        if self.mobjs[id].removed { return; }
        let m = &self.mobjs[id];
        if m.flags & MF_PICKUP != 0 && m.flags & MF_DROPPED == 0 {
            let d = self.mobjinfo[m.typ].doomednum;
            if d != 2022 && d != 2024 {
                self.itemrespawnque.push_back((m.spawnpoint, self.leveltime));
                if self.itemrespawnque.len() > 127 { self.itemrespawnque.pop_front(); }
            }
        }
        self.unset_thing_position(id);
        self.stop_sound_of(id);
        self.mobjs[id].removed = true;
    }

    /// Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, id: Mid, mut state: usize) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[id].state = 0;
                self.remove_mobj(id);
                return false;
            }
            let st = self.states[state];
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
            state = st.next as usize;
            if self.mobjs[id].tics != 0 { break; }
            guard += 1;
            if guard > 100000 { crate::fatal("P_SetMobjState: endless chain of states"); }
        }
        true
    }

    pub fn mobj_action(&mut self, id: Mid, a: Action) {
        use Action::*;
        match a {
            ALookForATarget => self.a_look(id),
            AChase => self.a_chase(id),
            AChaseWithHoofStep => { self.start_sound(Some(id), sound_num("hoof")); self.a_chase(id) }
            AChaseWithMetalStep => { self.start_sound(Some(id), sound_num("metal")); self.a_chase(id) }
            AChaseWithArachnotronStep => { self.start_sound(Some(id), sound_num("bspwlk")); self.a_chase(id) }
            AFaceTarget => self.a_face_target(id),
            AZombiemanShot => self.a_pos_attack(id),
            AShotgunGuyShot => self.a_spos_attack(id),
            AChaingunnerShot => self.a_cpos_attack(id),
            AChaingunnerKeepsFiring => self.a_cpos_refire(id),
            AMastermindKeepsFiring => self.a_spid_refire(id),
            AImpAttack => self.a_troop_attack(id),
            ADemonBite => self.a_sarg_attack(id),
            ACacodemonAttack => self.a_head_attack(id),
            ABaronAttack => self.a_bruis_attack(id),
            ACyberdemonRocket => self.a_cyber_attack(id),
            AArachnotronShot => self.a_bspi_attack(id),
            ARevenantSwing => self.a_skel_whoosh(id),
            ARevenantPunch => self.a_skel_fist(id),
            ARevenantLaunch => self.a_skel_missile(id),
            AHoming => self.a_tracer(id),
            AMancubusReady => self.a_fat_raise(id),
            AMancubusVolley1 => self.a_fat_attack1(id),
            AMancubusVolley2 => self.a_fat_attack2(id),
            AMancubusVolley3 => self.a_fat_attack3(id),
            AArchVileChase => self.a_vile_chase(id),
            AArchVileStart => self.a_vile_start(id),
            AArchVileMark => self.a_vile_target(id),
            AArchVileBlast => self.a_vile_attack(id),
            AFireFollows => self.a_fire(id),
            AFireFollowsWithCrackle => { self.start_sound(Some(id), sound_num("flame")); self.a_fire(id) }
            AFireStarts => { self.start_sound(Some(id), sound_num("flamst")); self.a_fire(id) }
            ALostSoulCharge => self.a_skull_attack(id),
            APainElementalAttack => self.a_pain_attack(id),
            APainElementalDeath => self.a_pain_die(id),
            APainSound => self.a_pain(id),
            ABecomePassable => self.a_fall(id),
            ADeathCry => self.a_scream(id),
            AGibSound => self.a_xscream(id),
            APlayerDeathCry => self.a_player_scream(id),
            AExplode => self.a_explode(id),
            ALastBoss => self.a_boss_death(id),
            ALastKeen => self.a_keen_die(id),
            AIconWakes => self.a_brain_awake(id),
            AIconPain => self.a_brain_pain(id),
            AIconDeathExplosions => self.a_brain_scream(id),
            AIconEndsLevel => self.a_brain_die(id),
            AIconExplosionAgain => self.a_brain_explode(id),
            ASpitCube => self.a_brain_spit(id),
            ACubeFlies => self.a_spawn_fly(id),
            ACubeFliesWithSound => { self.start_sound(Some(id), sound_num("boscub")); self.a_spawn_fly(id) }
            ABfgRays => self.a_bfg_spray(id),
            _ => {} // weapon actions on objects do nothing
        }
    }

    pub fn is_route_body(&self, id: Mid) -> Option<usize> {
        let p = self.mobjs[id].player?;
        if self.players[p].mo == Some(id) && self.players[p].route.valid { Some(p) } else { None }
    }

    pub fn mobj_thinker(&mut self, id: Mid) {
        if let Some(p) = self.is_route_body(id) {
            if self.players[p].rspeed != 0 {
                self.route_move(p, id);
                if self.mobjs[id].removed { return; }
            }
        } else if self.mobjs[id].momx != 0 || self.mobjs[id].momy != 0 || self.mobjs[id].flags & MF_SKULLFLY != 0 {
            self.xy_movement(id);
            if self.mobjs[id].removed { return; }
        }
        let m = &self.mobjs[id];
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(id);
            if self.mobjs[id].removed { return; }
        }
        if self.mobjs[id].tics != -1 {
            self.mobjs[id].tics -= 1;
            if self.mobjs[id].tics == 0 {
                let next = self.states[self.mobjs[id].state].next as usize;
                self.set_mobj_state(id, next);
            }
        } else {
            if self.mobjs[id].flags & MF_COUNTKILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mobjs[id].movecount += 1;
            if self.mobjs[id].movecount < 12 * 35 { return; }
            if self.leveltime & 31 != 0 { return; }
            if self.rng.p() > 4 { return; }
            self.nightmare_respawn(id);
        }
    }

    pub fn xy_movement(&mut self, id: Mid) {
        let m = &self.mobjs[id];
        if m.momx == 0 && m.momy == 0 {
            if m.flags & MF_SKULLFLY != 0 {
                let st = self.info(id).spawnstate as usize;
                let m = &mut self.mobjs[id];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0; m.momy = 0; m.momz = 0;
                self.set_mobj_state(id, st);
            }
            return;
        }
        let player = m.player;
        {
            let m = &mut self.mobjs[id];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mobjs[id].momx;
        let mut ymove = self.mobjs[id].momy;
        loop {
            let (ptryx, ptryy);
            let (x, y) = (self.mobjs[id].x, self.mobjs[id].y);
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
            if !self.try_move(id, ptryx, ptryy) {
                if self.mobjs[id].player.is_some() {
                    self.slide_move(id);
                } else if self.mobjs[id].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.m.ceilingline {
                        if let Some(b) = self.lv.lines[cl].backsector {
                            if self.lv.sectors[b].ceilingpic == self.res.skyflatnum {
                                self.remove_mobj(id);
                                return;
                            }
                        }
                    }
                    self.explode_missile(id);
                } else {
                    self.mobjs[id].momx = 0;
                    self.mobjs[id].momy = 0;
                }
            }
            if self.mobjs[id].removed { return; }
            if xmove == 0 && ymove == 0 { break; }
        }
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                self.mobjs[id].momx = 0;
                self.mobjs[id].momy = 0;
                return;
            }
        }
        let m = &self.mobjs[id];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 { return; }
        if m.z > m.floorz { return; }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let s = self.lv.subsectors[m.subsector].sector;
                if m.floorz != self.lv.sectors[s].floorheight { return; }
            }
        }
        let still = player.map(|p| self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0).unwrap_or(true);
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && still {
            if let Some(p) = player {
                if let Some(pm) = self.players[p].mo {
                    let s = self.mobjs[pm].state;
                    if s >= S_PLAY_RUN1 && s < S_PLAY_RUN1 + 4 { self.set_mobj_state(pm, S_PLAY); }
                }
            }
            self.mobjs[id].momx = 0;
            self.mobjs[id].momy = 0;
        } else {
            let m = &mut self.mobjs[id];
            m.momx = fmul(m.momx, FRICTION);
            m.momy = fmul(m.momy, FRICTION);
        }
    }

    pub fn z_movement(&mut self, id: Mid) {
        if let Some(p) = self.mobjs[id].player {
            let m = &self.mobjs[id];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[id];
            m.z = m.z.wrapping_add(m.momz);
        }
        let m = &self.mobjs[id];
        if m.flags & MF_FLOAT != 0 {
            if let Some(t) = m.target {
                if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                    let tg = &self.mobjs[t];
                    let dist = approx_distance(m.x.wrapping_sub(tg.x), m.y.wrapping_sub(tg.y));
                    let delta = tg.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                        self.mobjs[id].z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        self.mobjs[id].z += FLOATSPEED;
                    }
                }
            }
        }
        let ultimate = self.version >= Version::Ultimate;
        let m = &self.mobjs[id];
        if m.z <= m.floorz {
            if ultimate && m.flags & MF_SKULLFLY != 0 { self.mobjs[id].momz = self.mobjs[id].momz.wrapping_neg(); }
            if self.mobjs[id].momz < 0 {
                if let Some(p) = self.mobjs[id].player {
                    if self.mobjs[id].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[id].momz >> 3;
                        self.start_sound(Some(id), sound_num("oof"));
                    }
                }
                self.mobjs[id].momz = 0;
            }
            let m = &mut self.mobjs[id];
            m.z = m.floorz;
            if !ultimate && m.flags & MF_SKULLFLY != 0 { m.momz = m.momz.wrapping_neg(); }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[id];
            if m.momz == 0 { m.momz = -GRAVITY * 2; } else { m.momz -= GRAVITY; }
        }
        let m = &self.mobjs[id];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            let m = &mut self.mobjs[id];
            if m.momz > 0 { m.momz = 0; }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_SKULLFLY != 0 { m.momz = m.momz.wrapping_neg(); }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(id);
            }
        }
    }

    fn nightmare_respawn(&mut self, id: Mid) {
        let sp = self.mobjs[id].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(id, x, y) { return; }
        let m = &self.mobjs[id];
        let s = self.lv.subsectors[m.subsector].sector;
        let (mx, my, fh) = (m.x, m.y, self.lv.sectors[s].floorheight);
        let fog = self.spawn_mobj(mx, my, fh, MT_TFOG);
        self.start_sound(Some(fog), sound_num("telept"));
        let s2 = self.sector_at(x, y);
        let fh2 = self.lv.sectors[s2].floorheight;
        let fog = self.spawn_mobj(x, y, fh2, MT_TFOG);
        self.start_sound(Some(fog), sound_num("telept"));
        let typ = self.mobjs[id].typ;
        let z = if self.mobjinfo[typ].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, typ);
        self.mobjs[mo].spawnpoint = sp;
        self.mobjs[mo].angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 { self.mobjs[mo].flags |= MF_AMBUSH; }
        self.mobjs[mo].reactiontime = 18;
        self.remove_mobj(id);
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 { return; }
        let (mt, time) = match self.itemrespawnque.front() { Some(&e) => e, None => return };
        if self.leveltime.wrapping_sub(time) < 30 * 35 { return; }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let s = self.sector_at(x, y);
        let fh = self.lv.sectors[s].floorheight;
        let mo = self.spawn_mobj(x, y, fh, MT_IFOG);
        self.start_sound(Some(mo), sound_num("itmbk"));
        let i = match self.mobjinfo.iter().position(|m| m.doomednum == mt.typ as i32) {
            Some(i) => i,
            None => crate::fatal(&format!("P_RespawnSpecials: Failed to find mobj type with doomednum {}", mt.typ)),
        };
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mt;
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.itemrespawnque.pop_front();
    }

    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.typ == 11 {
            if self.deathmatchstarts.len() < 10 { self.deathmatchstarts.push(mt); }
            return;
        }
        if mt.typ <= 0 { return; }
        if mt.typ <= 4 {
            let p = (mt.typ - 1) as usize;
            self.playerstarts[p] = Some(mt);
            self.playerstarts_ever[p] = mt;
            if self.deathmatch == 0 { self.spawn_player(mt); }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 { return; }
        let bit: i32 = match self.gameskill {
            -1 => 1 << 30,
            0 => 1,
            4 => 4,
            s => 1 << (s - 1),
        };
        if (mt.options as i32) & bit == 0 { return; }
        let i = match self.mobjinfo.iter().position(|m| m.doomednum == mt.typ as i32) {
            Some(i) => i,
            None => crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y)),
        };
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOTDMATCH != 0 { return; }
        if self.nomonsters && (i == MT_SKULL || self.mobjinfo[i].flags & MF_COUNTKILL != 0) { return; }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mt;
        if self.mobjs[mo].tics > 0 {
            let t = self.mobjs[mo].tics;
            self.mobjs[mo].tics = 1 + (self.rng.p() % t);
        }
        if self.mobjs[mo].flags & MF_COUNTKILL != 0 { self.totalkills += 1; }
        if self.mobjs[mo].flags & MF_COUNTITEM != 0 { self.totalitems += 1; }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 { self.mobjs[mo].flags |= MF_AMBUSH; }
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.typ - 1) as usize;
        if pn > 3 || !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PST_REBORN { self.player_reborn(pn); }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let mo = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        if mt.typ > 1 { self.mobjs[mo].flags = self.mobjs[mo].flags.wrapping_add(((mt.typ - 1) as i32) << MF_TRANSSHIFT); }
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
        // VARIANT §2: every player owns the three keycards
        p.cards[0] = true;
        p.cards[1] = true;
        p.cards[2] = true;
        p.route.valid = false;
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            for i in 0..6 { self.players[pn].cards[i] = true; }
        }
        if pn == self.consoleplayer { self.ui_player_start(); }
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.spread(10));
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        let r = self.rng.p() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        if self.m.attackrange == MELEERANGE { self.set_mobj_state(th, S_PUFF3); }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.spread(10));
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        let r = self.rng.p() & 3;
        self.mobjs[th].tics -= r;
        if self.mobjs[th].tics < 1 { self.mobjs[th].tics = 1; }
        if damage <= 12 && damage >= 9 { self.set_mobj_state(th, S_BLOOD2); } else if damage < 9 { self.set_mobj_state(th, S_BLOOD3); }
    }

    pub fn explode_missile(&mut self, id: Mid) {
        {
            let m = &mut self.mobjs[id];
            m.momx = 0; m.momy = 0; m.momz = 0;
        }
        let ds = self.info(id).deathstate as usize;
        self.set_mobj_state(id, ds);
        let r = self.rng.p() & 3;
        let m = &mut self.mobjs[id];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        m.flags &= !MF_MISSILE;
        let snd = self.info(id).deathsound;
        if snd != 0 { self.start_sound(Some(id), snd); }
    }

    pub fn check_missile_spawn(&mut self, th: Mid) {
        let r = self.rng.p() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }

    /// dest None: acts as an unshadowed object at 0,0,0
    pub fn spawn_missile(&mut self, source: Mid, dest: Option<Mid>, typ: usize) -> Mid {
        let s = &self.mobjs[source];
        let (sx, sy, sz) = (s.x, s.y, s.z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), typ);
        let ss = self.mobjinfo[typ].seesound;
        if ss != 0 { self.start_sound(Some(th), ss); }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = match dest { Some(d) => { let m = &self.mobjs[d]; (m.x, m.y, m.z, m.flags) } None => (0, 0, 0, 0) };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 { an = an.wrapping_add(self.rng.spread(20) as u32); }
        let speed = self.mobjinfo[typ].speed;
        let m = &mut self.mobjs[th];
        m.angle = an;
        m.momx = fmul(speed, cos_a(an));
        m.momy = fmul(speed, sin_a(an));
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist = if speed != 0 { dist / speed } else { 0 };
        if dist < 1 { dist = 1; }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: Mid, typ: usize) {
        self.variant_aim(source);
        let mut an = self.mobjs[source].angle;
        let mut slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
        if self.m.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            if self.m.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(source), an, 16 * 64 * FRACUNIT);
            }
            if self.m.linetarget.is_none() {
                an = self.mobjs[source].angle;
                slope = 0;
            }
        }
        let s = &self.mobjs[source];
        let (x, y, z) = (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, typ);
        let ss = self.mobjinfo[typ].seesound;
        if ss != 0 { self.start_sound(Some(th), ss); }
        let speed = self.mobjinfo[typ].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fmul(speed, cos_a(an));
        m.momy = fmul(speed, sin_a(an));
        m.momz = fmul(speed, slope);
        self.check_missile_spawn(th);
    }
}
