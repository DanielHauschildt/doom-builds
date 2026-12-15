//! Map objects, thinkers and the player's per-tic code (spec/04, spec/17).
use crate::game::Game;
use crate::math::*;
use crate::tables::*;
use crate::types::*;

pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const ANG5: u32 = ANG90 / 18;
const MAXMOVE: i32 = 30 * FRACUNIT;
const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xE800;
const ITEMQUESIZE: usize = 128;

/// ANG45 * (angle / 45) with C semantics
pub fn thing_angle(deg: i32) -> u32 {
    ANG45.wrapping_mul((deg / 45) as u32)
}

impl Game {
    // ---- tick -------------------------------------------------------------

    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menu.active && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        // spec/17: time moves when a player moves or acts, else every 8th tic
        let mut world = self.leveltime & 7 == 0 || cfg!(feature = "basegame");
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &self.players[i];
                let c = p.cmd;
                if p.playerstate != PState::Live
                    || c.forwardmove != 0
                    || c.sidemove != 0
                    || (c.buttons & BT_SPECIAL == 0 && c.buttons & (BT_ATTACK | BT_USE | BT_CHANGE) != 0)
                {
                    world = true;
                }
            }
        }
        for i in 0..4 {
            if self.playeringame[i] {
                self.p_player_think(i);
            }
        }
        self.p_run_thinkers(!world);
        if world {
            self.p_update_specials();
            self.p_respawn_specials();
        }
        self.leveltime += 1;
    }

    fn p_run_thinkers(&mut self, frozen: bool) {
        let mut i = 0;
        let mut dead = false;
        // thinkers appended during the walk run in the same tic
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Th::M(m) => {
                    if self.mo[m].removed {
                        dead = true;
                    } else if !frozen || self.mo[m].player != NIL {
                        self.p_mobj_thinker(m);
                    }
                }
                Th::S(s) => {
                    if self.sp[s].removed {
                        dead = true;
                    } else if !frozen && !self.sp[s].stasis {
                        self.run_special(s);
                    }
                }
            }
            i += 1;
        }
        if dead {
            let (mo, sp) = (&self.mo, &self.sp);
            self.thinkers.retain(|t| match *t {
                Th::M(m) => !mo[m].removed,
                Th::S(s) => !sp[s].removed,
            });
        }
    }

    // ---- mobj -------------------------------------------------------------

    pub fn p_set_mobj_state(&mut self, m: usize, state: usize) -> bool {
        let mut state = state;
        loop {
            if state == S_NULL {
                self.mo[m].state = S_NULL;
                self.p_remove_mobj(m);
                return false;
            }
            let st = self.states[state];
            let mo = &mut self.mo[m];
            mo.state = state;
            mo.tics = st.tics;
            mo.sprite = st.sprite;
            mo.frame = st.frame;
            if st.action != A::None {
                self.mobj_action(st.action, m);
            }
            state = st.next;
            if self.mo[m].tics != 0 {
                return true;
            }
        }
    }

    pub fn p_explode_missile(&mut self, m: usize) {
        let mo = &mut self.mo[m];
        mo.momx = 0;
        mo.momy = 0;
        mo.momz = 0;
        let info = self.mobjinfo[mo.typ];
        self.p_set_mobj_state(m, info.deathstate);
        let r = self.p_random() & 3;
        let mo = &mut self.mo[m];
        mo.tics -= r;
        if mo.tics < 1 {
            mo.tics = 1;
        }
        mo.flags &= !MF_MISSILE;
        if info.deathsound != 0 {
            self.s_start(Origin::Mobj(m), info.deathsound);
        }
    }

    fn p_mobj_thinker(&mut self, m: usize) {
        let mo = &self.mo[m];
        if mo.momx != 0 || mo.momy != 0 || mo.flags & MF_SKULLFLY != 0 {
            self.p_xy_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        let mo = &self.mo[m];
        if mo.z != mo.floorz || mo.momz != 0 {
            self.p_z_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        let mo = &mut self.mo[m];
        if mo.tics != -1 {
            mo.tics -= 1;
            if mo.tics == 0 {
                let next = self.states[mo.state].next;
                self.p_set_mobj_state(m, next);
            }
        } else {
            if mo.flags & MF_COUNTKILL == 0 || !self.respawnmonsters {
                return;
            }
            mo.movecount += 1;
            if mo.movecount < 12 * 35 || self.leveltime & 31 != 0 {
                return;
            }
            if self.p_random() > 4 {
                return;
            }
            self.p_nightmare_respawn(m);
        }
    }

    fn p_xy_movement(&mut self, m: usize) {
        let mo = &mut self.mo[m];
        if mo.momx == 0 && mo.momy == 0 {
            if mo.flags & MF_SKULLFLY != 0 {
                mo.flags &= !MF_SKULLFLY;
                mo.momz = 0;
                let s = self.mobjinfo[mo.typ].spawnstate;
                self.p_set_mobj_state(m, s);
            }
            return;
        }
        let player = mo.player;
        mo.momx = mo.momx.clamp(-MAXMOVE, MAXMOVE);
        mo.momy = mo.momy.clamp(-MAXMOVE, MAXMOVE);
        let mut xmove = mo.momx;
        let mut ymove = mo.momy;
        loop {
            let mo = &self.mo[m];
            let (px, py);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                px = mo.x + xmove / 2;
                py = mo.y + ymove / 2;
                xmove >>= 1;
                ymove >>= 1;
            } else {
                px = mo.x + xmove;
                py = mo.y + ymove;
                xmove = 0;
                ymove = 0;
            }
            if !self.p_try_move(m, px, py) {
                if self.mo[m].player != NIL {
                    self.p_slide_move(m);
                } else if self.mo[m].flags & MF_MISSILE != 0 {
                    if self.ceilingline != NIL {
                        let b = self.lines[self.ceilingline].back;
                        if b != NIL && self.sectors[b].ceilingpic == self.skyflatnum {
                            self.p_remove_mobj(m);
                            return;
                        }
                    }
                    self.p_explode_missile(m);
                } else {
                    self.mo[m].momx = 0;
                    self.mo[m].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // friction
        if player != NIL && self.players[player].cheats & CF_NOMOMENTUM != 0 {
            self.mo[m].momx = 0;
            self.mo[m].momy = 0;
            return;
        }
        let mo = &self.mo[m];
        if mo.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || mo.z > mo.floorz {
            return;
        }
        if mo.flags & MF_CORPSE != 0 {
            const Q: i32 = FRACUNIT / 4;
            if (mo.momx > Q || mo.momx < -Q || mo.momy > Q || mo.momy < -Q)
                && mo.floorz != self.sectors[self.subsectors[mo.subsector].sector].floorheight
            {
                return;
            }
        }
        if mo.momx > -STOPSPEED
            && mo.momx < STOPSPEED
            && mo.momy > -STOPSPEED
            && mo.momy < STOPSPEED
            && (player == NIL || (self.players[player].cmd.forwardmove == 0 && self.players[player].cmd.sidemove == 0))
        {
            if player != NIL {
                let pm = self.players[player].mo;
                if self.mo[pm].state.wrapping_sub(S_PLAY_RUN1) < 4 {
                    self.p_set_mobj_state(pm, S_PLAY);
                }
            }
            self.mo[m].momx = 0;
            self.mo[m].momy = 0;
        } else {
            let mo = &mut self.mo[m];
            mo.momx = fixed_mul(mo.momx, FRICTION);
            mo.momy = fixed_mul(mo.momy, FRICTION);
        }
    }

    fn p_z_movement(&mut self, m: usize) {
        let player = self.mo[m].player;
        if player != NIL && self.mo[m].z < self.mo[m].floorz {
            let d = self.mo[m].floorz - self.mo[m].z;
            let p = &mut self.players[player];
            p.viewheight -= d;
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        self.mo[m].z += self.mo[m].momz;

        let t = self.mo[m].target;
        if self.mo[m].flags & MF_FLOAT != 0 && t != NIL && self.mo[m].flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let (tx, ty, tz) = (self.mo[t].x, self.mo[t].y, self.mo[t].z);
            let mo = &mut self.mo[m];
            let dist = aprox_distance(mo.x - tx, mo.y - ty);
            let delta = (tz + (mo.height >> 1)) - mo.z;
            if delta < 0 && dist < -(delta * 3) {
                mo.z -= 4 * FRACUNIT;
            } else if delta > 0 && dist < delta * 3 {
                mo.z += 4 * FRACUNIT;
            }
        }

        let bounce = self.ver >= Ver::Ultimate;
        if self.mo[m].z <= self.mo[m].floorz {
            if bounce && self.mo[m].flags & MF_SKULLFLY != 0 {
                self.mo[m].momz = -self.mo[m].momz;
            }
            if self.mo[m].momz < 0 {
                if player != NIL && self.mo[m].momz < -FRACUNIT * 8 {
                    self.players[player].deltaviewheight = self.mo[m].momz >> 3;
                    self.s_start(Origin::Mobj(m), sfx_oof);
                }
                self.mo[m].momz = 0;
            }
            let mo = &mut self.mo[m];
            mo.z = mo.floorz;
            if !bounce && mo.flags & MF_SKULLFLY != 0 {
                mo.momz = -mo.momz;
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0 {
                self.p_explode_missile(m);
                return;
            }
        } else if self.mo[m].flags & MF_NOGRAVITY == 0 {
            let mo = &mut self.mo[m];
            if mo.momz == 0 {
                mo.momz = -FRACUNIT * 2;
            } else {
                mo.momz -= FRACUNIT;
            }
        }
        let mo = &mut self.mo[m];
        if mo.z + mo.height > mo.ceilingz {
            if mo.momz > 0 {
                mo.momz = 0;
            }
            mo.z = mo.ceilingz - mo.height;
            if mo.flags & MF_SKULLFLY != 0 {
                mo.momz = -mo.momz;
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0 {
                self.p_explode_missile(m);
            }
        }
    }

    fn p_nightmare_respawn(&mut self, m: usize) {
        let mt = self.mo[m].spawnpoint;
        let (x, y) = (mt.x << 16, mt.y << 16);
        if !self.p_check_position(m, x, y) {
            return;
        }
        let fh = self.sectors[self.mo_sector(m)].floorheight;
        let f = self.p_spawn_mobj(self.mo[m].x, self.mo[m].y, fh, MT_TFOG);
        self.s_start(Origin::Mobj(f), sfx_telept);
        let ss = self.point_in_subsector(x, y);
        let fh = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.p_spawn_mobj(x, y, fh, MT_TFOG);
        self.s_start(Origin::Mobj(f), sfx_telept);
        let typ = self.mo[m].typ;
        let z = if self.mobjinfo[typ].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.p_spawn_mobj(x, y, z, typ);
        let mo = &mut self.mo[n];
        mo.spawnpoint = mt;
        mo.angle = thing_angle(mt.angle);
        if mt.options & 8 != 0 {
            mo.flags |= MF_AMBUSH;
        }
        mo.reactiontime = 18;
        self.p_remove_mobj(m);
    }

    pub fn mo_sector(&self, m: usize) -> usize {
        self.subsectors[self.mo[m].subsector].sector
    }

    pub fn p_spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: usize) -> usize {
        let info = self.mobjinfo[typ];
        let reactiontime = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % 4;
        let st = self.states[info.spawnstate];
        let m = self.mo.len();
        self.mo.push(Mobj {
            removed: false,
            x,
            y,
            z,
            snext: NIL,
            sprev: NIL,
            angle: 0,
            sprite: st.sprite,
            frame: st.frame,
            bnext: NIL,
            bprev: NIL,
            subsector: 0,
            floorz: 0,
            ceilingz: 0,
            radius: info.radius,
            height: info.height,
            momx: 0,
            momy: 0,
            momz: 0,
            typ,
            tics: st.tics,
            state: info.spawnstate,
            flags: info.flags,
            health: info.spawnhealth,
            movedir: 0,
            movecount: 0,
            target: NIL,
            reactiontime,
            threshold: 0,
            player: NIL,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: NIL,
        });
        self.p_set_thing_position(m);
        let s = &self.sectors[self.mo_sector(m)];
        let mo = &mut self.mo[m];
        mo.floorz = s.floorheight;
        mo.ceilingz = s.ceilingheight;
        if z == ONFLOORZ {
            mo.z = mo.floorz;
        } else if z == ONCEILINGZ {
            mo.z = mo.ceilingz - info.height;
        }
        self.thinkers.push(Th::M(m));
        m
    }

    pub fn p_remove_mobj(&mut self, m: usize) {
        let mo = &self.mo[m];
        if mo.flags & MF_SPECIAL != 0 && mo.flags & MF_DROPPED == 0 && mo.typ != MT_INV && mo.typ != MT_INS {
            self.itemrespawnque[self.iquehead] = (mo.spawnpoint, self.leveltime);
            self.iquehead = (self.iquehead + 1) & (ITEMQUESIZE - 1);
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
            }
        }
        self.p_unset_thing_position(m);
        self.s_stop(Origin::Mobj(m));
        self.mo[m].removed = true;
    }

    fn p_respawn_specials(&mut self) {
        if self.deathmatch != 2 || self.iquehead == self.iquetail {
            return;
        }
        let (mt, time) = self.itemrespawnque[self.iquetail];
        if self.leveltime - time < 30 * 35 {
            return;
        }
        let (x, y) = (mt.x << 16, mt.y << 16);
        let ss = self.point_in_subsector(x, y);
        let fh = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.p_spawn_mobj(x, y, fh, MT_IFOG);
        self.s_start(Origin::Mobj(f), sfx_itmbk);
        if let Some(i) = self.mobjinfo.iter().position(|i| i.doomednum == mt.typ) {
            let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
            let n = self.p_spawn_mobj(x, y, z, i);
            self.mo[n].spawnpoint = mt;
            self.mo[n].angle = thing_angle(mt.angle);
        }
        self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
    }

    pub fn p_spawn_map_thing(&mut self, mt: MapThing) {
        if mt.typ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mt);
            }
            return;
        }
        if mt.typ <= 4 {
            if mt.typ <= 0 {
                return; // undefined in the original
            }
            self.playerstarts[mt.typ as usize - 1] = mt;
            if self.deathmatch == 0 {
                self.p_spawn_player(mt);
            }
            return;
        }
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
        let Some(i) = self.mobjinfo.iter().position(|i| i.doomednum == mt.typ) else {
            panic!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y);
        };
        let fl = self.mobjinfo[i].flags;
        if self.deathmatch != 0 && fl & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || fl & MF_COUNTKILL != 0) {
            return;
        }
        let z = if fl & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let m = self.p_spawn_mobj(mt.x << 16, mt.y << 16, z, i);
        self.mo[m].spawnpoint = mt;
        if self.mo[m].tics > 0 {
            let r = self.p_random();
            self.mo[m].tics = 1 + r % self.mo[m].tics;
        }
        let mo = &mut self.mo[m];
        if mo.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if mo.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        mo.angle = thing_angle(mt.angle);
        if mt.options & 8 != 0 {
            mo.flags |= MF_AMBUSH;
        }
    }

    pub fn p_spawn_player(&mut self, mt: MapThing) {
        let pn = mt.typ as usize - 1;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PState::Reborn {
            self.g_player_reborn(pn);
        }
        let m = self.p_spawn_mobj(mt.x << 16, mt.y << 16, ONFLOORZ, MT_PLAYER);
        let p = &mut self.players[pn];
        let mo = &mut self.mo[m];
        if mt.typ > 1 {
            mo.flags |= (mt.typ - 1) << MF_TRANSSHIFT;
        }
        mo.angle = thing_angle(mt.angle);
        mo.player = pn;
        mo.health = p.health;
        p.mo = m;
        p.playerstate = PState::Live;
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
            self.st_start();
            self.hu_start();
        }
    }

    pub fn p_spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z + (self.p_random_diff() << 10);
        let t = self.p_spawn_mobj(x, y, z, MT_PUFF);
        let r = self.p_random() & 3;
        let th = &mut self.mo[t];
        th.momz = FRACUNIT;
        th.tics = (th.tics - r).max(1);
        if self.attackrange == MELEERANGE {
            self.p_set_mobj_state(t, S_PUFF3);
        }
    }

    pub fn p_spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z + (self.p_random_diff() << 10);
        let t = self.p_spawn_mobj(x, y, z, MT_BLOOD);
        let r = self.p_random() & 3;
        let th = &mut self.mo[t];
        th.momz = FRACUNIT * 2;
        th.tics = (th.tics - r).max(1);
        if (9..=12).contains(&damage) {
            self.p_set_mobj_state(t, S_BLOOD2);
        } else if damage < 9 {
            self.p_set_mobj_state(t, S_BLOOD3);
        }
    }

    fn p_check_missile_spawn(&mut self, t: usize) {
        let r = self.p_random() & 3;
        let th = &mut self.mo[t];
        th.tics = (th.tics - r).max(1);
        th.x += th.momx >> 1;
        th.y += th.momy >> 1;
        th.z += th.momz >> 1;
        let (x, y) = (th.x, th.y);
        if !self.p_try_move(t, x, y) {
            self.p_explode_missile(t);
        }
    }

    pub fn p_spawn_missile(&mut self, source: usize, dest: usize, typ: usize) -> usize {
        let (sx, sy, sz) = (self.mo[source].x, self.mo[source].y, self.mo[source].z);
        let t = self.p_spawn_mobj(sx, sy, sz + 4 * 8 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            self.s_start(Origin::Mobj(t), info.seesound);
        }
        self.mo[t].target = source;
        let d = &self.mo[dest];
        let (dx, dy, dz) = (d.x, d.y, d.z);
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if d.flags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.p_random_diff() << 20) as u32);
        }
        let a = (an >> 19) as usize;
        let dist = (aprox_distance(dx - sx, dy - sy) / info.speed).max(1);
        let th = &mut self.mo[t];
        th.angle = an;
        th.momx = fixed_mul(info.speed, finecosine(a));
        th.momy = fixed_mul(info.speed, finesine(a));
        th.momz = (dz - sz) / dist;
        self.p_check_missile_spawn(t);
        t
    }

    pub fn p_spawn_player_missile(&mut self, source: usize, typ: usize) {
        const R: i32 = 16 * 64 * FRACUNIT;
        let base = self.mo[source].angle;
        let mut an = base;
        let mut slope = self.p_aim_line_attack(source, an, R);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            slope = self.p_aim_line_attack(source, an, R);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                slope = self.p_aim_line_attack(source, an, R);
            }
            if self.linetarget == NIL {
                an = base;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mo[source].x, self.mo[source].y, self.mo[source].z);
        let t = self.p_spawn_mobj(x, y, z + 32 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            self.s_start(Origin::Mobj(t), info.seesound);
        }
        let a = (an >> 19) as usize;
        let th = &mut self.mo[t];
        th.target = source;
        th.angle = an;
        th.momx = fixed_mul(info.speed, finecosine(a));
        th.momy = fixed_mul(info.speed, finesine(a));
        th.momz = fixed_mul(info.speed, slope);
        self.p_check_missile_spawn(t);
    }

    // ---- player -----------------------------------------------------------

    fn p_thrust(&mut self, pn: usize, angle: u32, mv: i32) {
        let a = (angle >> 19) as usize;
        let mo = &mut self.mo[self.players[pn].mo];
        mo.momx += fixed_mul(mv, finecosine(a));
        mo.momy += fixed_mul(mv, finesine(a));
    }

    fn p_calc_height(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        let mo = &self.mo[p.mo];
        p.bob = fixed_mul(mo.momx, mo.momx) + fixed_mul(mo.momy, mo.momy);
        p.bob >>= 2;
        if p.bob > 0x100000 {
            p.bob = 0x100000;
        }
        if p.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            p.viewz = mo.z + p.viewheight;
            return;
        }
        let angle = (409i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
        if p.playerstate == PState::Live {
            p.viewheight += p.deltaviewheight;
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 {
                    p.deltaviewheight = 1;
                }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 {
                    p.deltaviewheight = 1;
                }
            }
        }
        p.viewz = mo.z + p.viewheight + bob;
        if p.viewz > mo.ceilingz - 4 * FRACUNIT {
            p.viewz = mo.ceilingz - 4 * FRACUNIT;
        }
    }

    fn p_move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let m = self.players[pn].mo;
        self.mo[m].angle = self.mo[m].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mo[m].z <= self.mo[m].floorz;
        let an = self.mo[m].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.p_thrust(pn, an, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.p_thrust(pn, an.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mo[m].state == S_PLAY {
            self.p_set_mobj_state(m, S_PLAY_RUN1);
        }
    }

    fn p_death_think(&mut self, pn: usize) {
        self.p_move_psprites(pn);
        let m = self.players[pn].mo;
        let p = &mut self.players[pn];
        if p.viewheight > 6 * FRACUNIT {
            p.viewheight -= FRACUNIT;
        }
        if p.viewheight < 6 * FRACUNIT {
            p.viewheight = 6 * FRACUNIT;
        }
        p.deltaviewheight = 0;
        self.onground = self.mo[m].z <= self.mo[m].floorz;
        self.p_calc_height(pn);
        let p = &mut self.players[pn];
        if p.attacker != NIL && p.attacker != m {
            let (ax, ay) = (self.mo[p.attacker].x, self.mo[p.attacker].y);
            let mo = &mut self.mo[m];
            let angle = point_to_angle2(mo.x, mo.y, ax, ay);
            let delta = angle.wrapping_sub(mo.angle);
            if delta < ANG5 || delta > 0u32.wrapping_sub(ANG5) {
                mo.angle = angle;
                if p.damagecount != 0 {
                    p.damagecount -= 1;
                }
            } else if delta < ANG180 {
                mo.angle = mo.angle.wrapping_add(ANG5);
            } else {
                mo.angle = mo.angle.wrapping_sub(ANG5);
            }
        } else if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.cmd.buttons & BT_USE != 0 {
            p.playerstate = PState::Reborn;
        }
    }

    fn p_player_think(&mut self, pn: usize) {
        let m = self.players[pn].mo;
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mo[m].flags |= MF_NOCLIP;
        } else {
            self.mo[m].flags &= !MF_NOCLIP;
        }
        if self.mo[m].flags & MF_JUSTATTACKED != 0 {
            let cmd = &mut self.players[pn].cmd;
            cmd.angleturn = 0;
            cmd.forwardmove = (0xC800 / 512) as i8;
            cmd.sidemove = 0;
            self.mo[m].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PState::Dead {
            self.p_death_think(pn);
            return;
        }
        if self.mo[m].reactiontime != 0 {
            self.mo[m].reactiontime -= 1;
        } else {
            self.p_move_player(pn);
        }
        self.p_calc_height(pn);
        if self.sectors[self.mo_sector(m)].special != 0 {
            self.p_player_in_special_sector(pn);
        }
        let commercial = self.mode == GameMode::Commercial;
        let shareware = self.mode == GameMode::Shareware;
        let p = &mut self.players[pn];
        if p.cmd.buttons & BT_SPECIAL != 0 {
            p.cmd.buttons = 0;
        }
        if p.cmd.buttons & BT_CHANGE != 0 {
            let mut nw = ((p.cmd.buttons & 0x38) >> 3) as usize;
            if nw == WP_FIST
                && p.weaponowned[WP_CHAINSAW]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                nw = WP_CHAINSAW;
            }
            if commercial
                && nw == WP_SHOTGUN
                && p.weaponowned[WP_SUPERSHOTGUN]
                && p.readyweapon != WP_SUPERSHOTGUN
            {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw] && nw != p.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || !shareware) {
                p.pendingweapon = nw;
            }
        }
        if p.cmd.buttons & BT_USE != 0 {
            if !p.usedown {
                self.p_use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            p.usedown = false;
        }
        self.p_move_psprites(pn);

        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1;
        }
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.powers[PW_INVULNERABILITY] -= 1;
        }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                self.mo[p.mo].flags &= !MF_SHADOW;
            }
        }
        if p.powers[PW_INFRARED] != 0 {
            p.powers[PW_INFRARED] -= 1;
        }
        if p.powers[PW_IRONFEET] != 0 {
            p.powers[PW_IRONFEET] -= 1;
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        let on = |v: i32| v > 4 * 32 || v & 8 != 0;
        p.fixedcolormap = if p.powers[PW_INVULNERABILITY] != 0 {
            if on(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if p.powers[PW_INFRARED] != 0 {
            on(p.powers[PW_INFRARED]) as i32
        } else {
            0
        };
    }
}
