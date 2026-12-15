//! Thinkers, map objects and player movement (spec 04).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const MAXMOVE: i32 = 30 * FRACUNIT;
const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xE800;
const FLOATSPEED: i32 = 4 * FRACUNIT;
const ANG5: u32 = ANG90 / 18;

impl Game {
    pub fn p_run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Th::Mobj(m) => {
                    if !self.mo[m].removed {
                        self.p_mobj_thinker(m)
                    }
                }
                Th::Spec(s) => self.run_special(s),
            }
            i += 1;
        }
        // Unlinking removed thinkers here instead of when they are next reached is not
        // observable: every other walk of the list skips them.
        let (mo, sp) = (&self.mo, &self.specials);
        self.thinkers.retain(|t| match *t {
            Th::Mobj(m) => !mo[m].removed,
            Th::Spec(s) => !sp[s].removed,
        });
    }

    /// Returns false if the mobj was removed.
    pub fn p_set_mobj_state(&mut self, m: usize, state: usize) -> bool {
        let mut state = state;
        loop {
            if state == S_NULL {
                self.mo[m].state = S_NULL;
                self.p_remove_mobj(m);
                return false;
            }
            let st = self.states[state];
            let o = &mut self.mo[m];
            o.state = state;
            o.tics = st.tics;
            o.sprite = st.sprite;
            o.frame = st.frame;
            if st.action != Action::None {
                self.mobj_action(st.action, m);
            }
            state = st.next;
            if self.mo[m].tics != 0 {
                return true;
            }
        }
    }

    pub fn p_explode_missile(&mut self, m: usize) {
        let o = &mut self.mo[m];
        o.momx = 0;
        o.momy = 0;
        o.momz = 0;
        let info = self.mobjinfo[o.typ];
        self.p_set_mobj_state(m, info.deathstate);
        let r = self.p_random() & 3;
        let o = &mut self.mo[m];
        o.tics -= r;
        if o.tics < 1 {
            o.tics = 1;
        }
        o.flags &= !MF_MISSILE;
        if info.deathsound != 0 {
            self.sound(Org::Mo(m), info.deathsound);
        }
    }

    fn p_mobj_thinker(&mut self, m: usize) {
        let o = &self.mo[m];
        if o.momx != 0 || o.momy != 0 || o.flags & MF_SKULLFLY != 0 {
            self.p_xy_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        let o = &self.mo[m];
        if o.z != o.floorz || o.momz != 0 {
            self.p_z_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        let o = &mut self.mo[m];
        if o.tics != -1 {
            o.tics -= 1;
            if o.tics == 0 {
                let n = self.states[o.state].next;
                self.p_set_mobj_state(m, n);
            }
        } else {
            if o.flags & MF_COUNTKILL == 0 || !self.respawnmonsters {
                return;
            }
            o.movecount += 1;
            if o.movecount < 12 * 35 || self.leveltime & 31 != 0 {
                return;
            }
            if self.p_random() > 4 {
                return;
            }
            self.p_nightmare_respawn(m);
        }
    }

    fn p_xy_movement(&mut self, m: usize) {
        let o = &mut self.mo[m];
        if o.momx == 0 && o.momy == 0 {
            if o.flags & MF_SKULLFLY != 0 {
                o.flags &= !MF_SKULLFLY;
                o.momz = 0;
                let s = self.mobjinfo[o.typ].spawnstate;
                self.p_set_mobj_state(m, s);
            }
            return;
        }
        let player = o.player;
        o.momx = o.momx.clamp(-MAXMOVE, MAXMOVE);
        o.momy = o.momy.clamp(-MAXMOVE, MAXMOVE);
        let mut xmove = o.momx;
        let mut ymove = o.momy;
        loop {
            let (px, py);
            let o = &self.mo[m];
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                px = o.x + xmove / 2;
                py = o.y + ymove / 2;
                xmove >>= 1;
                ymove >>= 1;
            } else {
                px = o.x + xmove;
                py = o.y + ymove;
                xmove = 0;
                ymove = 0;
            }
            if !self.p_try_move(m, px, py) {
                if self.mo[m].player != NIL {
                    self.p_slide_move(m);
                } else if self.mo[m].flags & MF_MISSILE != 0 {
                    let cl = self.m.ceilingline;
                    if cl != NIL && self.lines[cl].back != NIL && self.sectors[self.lines[cl].back].ceilingpic == self.skyflatnum {
                        self.p_remove_mobj(m);
                        return;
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
        let o = &mut self.mo[m];
        if player != NIL && self.players[player].cheats & CF_NOMOMENTUM != 0 {
            o.momx = 0;
            o.momy = 0;
            return;
        }
        if o.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || o.z > o.floorz {
            return;
        }
        if o.flags & MF_CORPSE != 0 {
            const Q: i32 = FRACUNIT / 4;
            if (o.momx > Q || o.momx < -Q || o.momy > Q || o.momy < -Q)
                && o.floorz != self.sectors[self.subsectors[o.subsector].sector].floorheight
            {
                return;
            }
        }
        if o.momx > -STOPSPEED
            && o.momx < STOPSPEED
            && o.momy > -STOPSPEED
            && o.momy < STOPSPEED
            && (player == NIL || (self.players[player].cmd.forward == 0 && self.players[player].cmd.side == 0))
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
            o.momx = fmul(o.momx, FRICTION);
            o.momy = fmul(o.momy, FRICTION);
        }
    }

    fn p_z_movement(&mut self, m: usize) {
        let o = &mut self.mo[m];
        if o.player != NIL && o.z < o.floorz {
            let p = &mut self.players[o.player];
            p.viewheight -= o.floorz - o.z;
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        o.z += o.momz;
        if o.flags & MF_FLOAT != 0 && o.target != NIL && o.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let t = o.target;
            let (tx, ty, tz) = (self.mo[t].x, self.mo[t].y, self.mo[t].z);
            let o = &mut self.mo[m];
            let dist = aprox_distance(o.x - tx, o.y - ty);
            let delta = (tz + (o.height >> 1)) - o.z;
            if delta < 0 && dist < -(delta * 3) {
                o.z -= FLOATSPEED;
            } else if delta > 0 && dist < delta * 3 {
                o.z += FLOATSPEED;
            }
        }
        let ult = self.gameversion >= EXE_ULTIMATE;
        let o = &mut self.mo[m];
        if o.z <= o.floorz {
            if ult && o.flags & MF_SKULLFLY != 0 {
                o.momz = -o.momz;
            }
            let mut oof = false;
            if o.momz < 0 {
                if o.player != NIL && o.momz < -FRACUNIT * 8 {
                    self.players[o.player].deltaviewheight = o.momz >> 3;
                    oof = true;
                }
                o.momz = 0;
            }
            o.z = o.floorz;
            if !ult && o.flags & MF_SKULLFLY != 0 {
                o.momz = -o.momz;
            }
            let boom = o.flags & MF_MISSILE != 0 && o.flags & MF_NOCLIP == 0;
            if oof {
                self.sound(Org::Mo(m), sfx_oof);
            }
            if boom {
                self.p_explode_missile(m);
                return;
            }
        } else if o.flags & MF_NOGRAVITY == 0 {
            if o.momz == 0 {
                o.momz = -FRACUNIT * 2;
            } else {
                o.momz -= FRACUNIT;
            }
        }
        let o = &mut self.mo[m];
        if o.z + o.height > o.ceilingz {
            if o.momz > 0 {
                o.momz = 0;
            }
            o.z = o.ceilingz - o.height;
            if o.flags & MF_SKULLFLY != 0 {
                o.momz = -o.momz;
            }
            if o.flags & MF_MISSILE != 0 && o.flags & MF_NOCLIP == 0 {
                self.p_explode_missile(m);
            }
        }
    }

    fn floor_at(&self, x: i32, y: i32) -> i32 {
        self.sectors[self.subsectors[self.point_in_subsector(x, y)].sector].floorheight
    }

    fn p_nightmare_respawn(&mut self, m: usize) {
        let sp = self.mo[m].spawnpoint;
        let x = (sp.x as i32) << 16;
        let y = (sp.y as i32) << 16;
        if !self.p_check_position(m, x, y) {
            return;
        }
        let (mx, my, typ) = (self.mo[m].x, self.mo[m].y, self.mo[m].typ);
        let fz = self.sectors[self.subsectors[self.mo[m].subsector].sector].floorheight;
        let f = self.p_spawn_mobj(mx, my, fz, MT_TFOG);
        self.sound(Org::Mo(f), sfx_telept);
        let fz = self.floor_at(x, y);
        let f = self.p_spawn_mobj(x, y, fz, MT_TFOG);
        self.sound(Org::Mo(f), sfx_telept);
        let z = if self.mobjinfo[typ].flags & MF_SPAWNCEILING != 0 { i32::MAX } else { i32::MIN };
        let n = self.p_spawn_mobj(x, y, z, typ);
        let o = &mut self.mo[n];
        o.spawnpoint = sp;
        o.angle = thing_angle(sp.angle);
        if sp.options & 8 != 0 {
            o.flags |= MF_AMBUSH;
        }
        o.reactiontime = 18;
        self.p_remove_mobj(m);
    }

    /// z: i32::MIN = ONFLOORZ, i32::MAX = ONCEILINGZ
    pub fn p_spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: usize) -> usize {
        let info = self.mobjinfo[typ];
        let lastlook = self.p_random() % 4;
        let st = self.states[info.spawnstate];
        let m = self.mo.len();
        self.mo.push(Mobj {
            x, y, z: 0, snext: NIL, sprev: NIL, angle: 0, sprite: st.sprite, frame: st.frame, bnext: NIL, bprev: NIL,
            subsector: 0, floorz: 0, ceilingz: 0, radius: info.radius, height: info.height, momx: 0, momy: 0, momz: 0,
            typ, tics: st.tics, state: info.spawnstate, flags: info.flags, health: info.spawnhealth, movedir: 0,
            movecount: 0, target: NIL, reactiontime: if self.gameskill != SK_NIGHTMARE { info.reactiontime } else { 0 },
            threshold: 0, player: NIL, lastlook, spawnpoint: MapThing::default(), tracer: NIL, removed: false,
        });
        self.p_set_thing_position(m);
        let o = &mut self.mo[m];
        let s = &self.sectors[self.subsectors[o.subsector].sector];
        o.floorz = s.floorheight;
        o.ceilingz = s.ceilingheight;
        o.z = match z {
            i32::MIN => o.floorz,
            i32::MAX => o.ceilingz - info.height,
            z => z,
        };
        self.thinkers.push(Th::Mobj(m));
        m
    }

    pub fn p_remove_mobj(&mut self, m: usize) {
        let o = &self.mo[m];
        if o.flags & MF_SPECIAL != 0 && o.flags & MF_DROPPED == 0 && o.typ != MT_INV && o.typ != MT_INS {
            self.itemque[self.iquehead] = (o.spawnpoint, self.leveltime);
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.p_unset_thing_position(m);
        self.snd.stop_origin(Org::Mo(m));
        self.mo[m].removed = true;
    }

    pub fn p_respawn_specials(&mut self) {
        if self.deathmatch != 2 || self.iquehead == self.iquetail {
            return;
        }
        let (mt, t) = self.itemque[self.iquetail];
        if self.leveltime - t < 30 * 35 {
            return;
        }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let fz = self.floor_at(x, y);
        let f = self.p_spawn_mobj(x, y, fz, MT_IFOG);
        self.sound(Org::Mo(f), sfx_itmbk);
        if let Some(i) = self.mobjinfo.iter().position(|i| i.doomednum == mt.typ as i32) {
            let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { i32::MAX } else { i32::MIN };
            let n = self.p_spawn_mobj(x, y, z, i);
            self.mo[n].spawnpoint = mt;
            self.mo[n].angle = thing_angle(mt.angle);
        }
        self.iquetail = (self.iquetail + 1) & 127;
    }

    // ------------------------------------------------------------ spawn helpers

    pub fn tics_minus(&mut self, m: usize, mask: i32) {
        let r = self.p_random() & mask;
        let o = &mut self.mo[m];
        o.tics -= r;
        if o.tics < 1 {
            o.tics = 1;
        }
    }

    pub fn p_spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z + (self.p_subrandom() << 10);
        let t = self.p_spawn_mobj(x, y, z, MT_PUFF);
        self.mo[t].momz = FRACUNIT;
        self.tics_minus(t, 3);
        if self.m.attackrange == 64 * FRACUNIT {
            self.p_set_mobj_state(t, S_PUFF3);
        }
    }

    pub fn p_spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z + (self.p_subrandom() << 10);
        let t = self.p_spawn_mobj(x, y, z, MT_BLOOD);
        self.mo[t].momz = FRACUNIT * 2;
        self.tics_minus(t, 3);
        if (9..=12).contains(&damage) {
            self.p_set_mobj_state(t, S_BLOOD2);
        } else if damage < 9 {
            self.p_set_mobj_state(t, S_BLOOD3);
        }
    }

    fn p_check_missile_spawn(&mut self, m: usize) {
        self.tics_minus(m, 3);
        let o = &mut self.mo[m];
        o.x += o.momx >> 1;
        o.y += o.momy >> 1;
        o.z += o.momz >> 1;
        let (x, y) = (o.x, o.y);
        if !self.p_try_move(m, x, y) {
            self.p_explode_missile(m);
        }
    }

    pub fn p_spawn_missile(&mut self, source: usize, dest: usize, typ: usize) -> usize {
        let (sx, sy, sz) = (self.mo[source].x, self.mo[source].y, self.mo[source].z);
        let th = self.p_spawn_mobj(sx, sy, sz + 32 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            self.sound(Org::Mo(th), info.seesound);
        }
        self.mo[th].target = source;
        let (dx, dy, dz, df) = {
            let d = &self.mo[dest];
            (d.x, d.y, d.z, d.flags)
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if df & MF_SHADOW != 0 {
            an += (self.p_subrandom() << 20) as u32;
        }
        let o = &mut self.mo[th];
        o.angle = an;
        o.momx = fmul(info.speed, finecosine(an >> 19));
        o.momy = fmul(info.speed, finesine(an >> 19));
        let mut dist = aprox_distance(dx - sx, dy - sy) / info.speed;
        if dist < 1 {
            dist = 1;
        }
        o.momz = (dz - sz) / dist;
        self.p_check_missile_spawn(th);
        th
    }

    pub fn p_spawn_player_missile(&mut self, source: usize, typ: usize) {
        const R: i32 = 16 * 64 * FRACUNIT;
        let sa = self.mo[source].angle;
        let mut an = sa;
        let mut slope = self.p_aim_line_attack(source, an, R);
        if self.m.linetarget == NIL {
            an += 1 << 26;
            slope = self.p_aim_line_attack(source, an, R);
            if self.m.linetarget == NIL {
                an -= 2 << 26;
                slope = self.p_aim_line_attack(source, an, R);
            }
            if self.m.linetarget == NIL {
                an = sa;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mo[source].x, self.mo[source].y, self.mo[source].z);
        let th = self.p_spawn_mobj(x, y, z + 32 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            self.sound(Org::Mo(th), info.seesound);
        }
        let o = &mut self.mo[th];
        o.target = source;
        o.angle = an;
        o.momx = fmul(info.speed, finecosine(an >> 19));
        o.momy = fmul(info.speed, finesine(an >> 19));
        o.momz = fmul(info.speed, slope);
        self.p_check_missile_spawn(th);
    }

    // ------------------------------------------------------------ players

    fn p_thrust(&mut self, m: usize, angle: u32, mv: i32) {
        let a = angle >> 19;
        self.mo[m].momx += fmul(mv, finecosine(a));
        self.mo[m].momy += fmul(mv, finesine(a));
    }

    pub fn p_player_think(&mut self, pi: usize) {
        let m = self.players[pi].mo;
        let p = &mut self.players[pi];
        let o = &mut self.mo[m];
        if p.cheats & CF_NOCLIP != 0 {
            o.flags |= MF_NOCLIP;
        } else {
            o.flags &= !MF_NOCLIP;
        }
        if o.flags & MF_JUSTATTACKED != 0 {
            p.cmd.angleturn = 0;
            p.cmd.forward = (0xC800 / 512) as i8;
            p.cmd.side = 0;
            o.flags &= !MF_JUSTATTACKED;
        }
        if p.playerstate == PST_DEAD {
            self.p_death_think(pi);
            return;
        }
        if o.reactiontime != 0 {
            o.reactiontime -= 1;
        } else {
            self.p_move_player(pi);
        }
        self.p_calc_height(pi);
        if self.sectors[self.subsectors[self.mo[m].subsector].sector].special != 0 {
            self.p_player_in_special_sector(pi);
        }
        let com = self.commercial();
        let share = self.gamemode == GameMode::Shareware;
        let p = &mut self.players[pi];
        if p.cmd.buttons & BT_SPECIAL != 0 {
            p.cmd.buttons = 0;
        }
        if p.cmd.buttons & BT_CHANGE != 0 {
            let mut n = ((p.cmd.buttons & 0x38) >> 3) as i32;
            if n == WP_FIST
                && p.weaponowned[WP_CHAINSAW as usize]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                n = WP_CHAINSAW;
            }
            if com && n == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                n = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[n as usize] && n != p.readyweapon && ((n != WP_PLASMA && n != WP_BFG) || !share) {
                p.pendingweapon = n;
            }
        }
        if p.cmd.buttons & BT_USE != 0 {
            if !p.usedown {
                self.p_use_lines(pi);
                self.players[pi].usedown = true;
            }
        } else {
            p.usedown = false;
        }
        self.p_move_psprites(pi);
        let p = &mut self.players[pi];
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
            if on(p.powers[PW_INFRARED]) { 1 } else { 0 }
        } else {
            0
        };
    }

    fn p_move_player(&mut self, pi: usize) {
        let m = self.players[pi].mo;
        let cmd = self.players[pi].cmd;
        let o = &mut self.mo[m];
        o.angle += ((cmd.angleturn as i32) << 16) as u32;
        let a = o.angle;
        self.onground = o.z <= o.floorz;
        if cmd.forward != 0 && self.onground {
            self.p_thrust(m, a, cmd.forward as i32 * 2048);
        }
        if cmd.side != 0 && self.onground {
            self.p_thrust(m, a - ANG90, cmd.side as i32 * 2048);
        }
        if (cmd.forward != 0 || cmd.side != 0) && self.mo[m].state == S_PLAY {
            self.p_set_mobj_state(m, S_PLAY_RUN1);
        }
    }

    fn p_calc_height(&mut self, pi: usize) {
        let p = &mut self.players[pi];
        let o = &self.mo[p.mo];
        p.bob = (fmul(o.momx, o.momx) + fmul(o.momy, o.momy)) >> 2;
        if p.bob > 0x100000 {
            p.bob = 0x100000;
        }
        if p.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            p.viewz = o.z + p.viewheight;
            return;
        }
        let angle = (409i32 * self.leveltime) & FINEMASK;
        let bob = fmul(p.bob / 2, FINESINE[angle as usize]);
        if p.playerstate == PST_LIVE {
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
        p.viewz = o.z + p.viewheight + bob;
        if p.viewz > o.ceilingz - 4 * FRACUNIT {
            p.viewz = o.ceilingz - 4 * FRACUNIT;
        }
    }

    fn p_death_think(&mut self, pi: usize) {
        self.p_move_psprites(pi);
        let p = &mut self.players[pi];
        if p.viewheight > 6 * FRACUNIT {
            p.viewheight -= FRACUNIT;
        }
        if p.viewheight < 6 * FRACUNIT {
            p.viewheight = 6 * FRACUNIT;
        }
        p.deltaviewheight = 0;
        let m = p.mo;
        self.onground = self.mo[m].z <= self.mo[m].floorz;
        self.p_calc_height(pi);
        let p = &mut self.players[pi];
        if p.attacker != NIL && p.attacker != m {
            let (ax, ay) = (self.mo[p.attacker].x, self.mo[p.attacker].y);
            let o = &mut self.mo[m];
            let angle = point_to_angle2(o.x, o.y, ax, ay);
            let delta = angle - o.angle;
            if delta < ANG5 || delta > 0u32 - ANG5 {
                o.angle = angle;
                if p.damagecount != 0 {
                    p.damagecount -= 1;
                }
            } else if delta < ANG180 {
                o.angle += ANG5;
            } else {
                o.angle -= ANG5;
            }
        } else if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.cmd.buttons & BT_USE != 0 {
            p.playerstate = PST_REBORN;
        }
    }
}
