//! Chapter 04: map objects, spawning, player thinking.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::sound::Origin;

const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xE800;
const MAXMOVE: i32 = 30 * FRACUNIT;
const ANG5: u32 = ANG90 / 18;

#[inline] pub fn map_angle(deg: i32) -> u32 { ANG45.wrapping_mul((deg / 45) as u32) }

impl Game {
    pub fn set_mobj_state(&mut self, m: usize, state: usize) -> bool {
        let mut state = state;
        loop {
            if state == S_NULL {
                self.mobjs[m].state = S_NULL;
                self.remove_mobj(m);
                return false;
            }
            let st = self.states[state];
            let mo = &mut self.mobjs[m];
            mo.state = state; mo.tics = st.tics; mo.sprite = st.sprite; mo.frame = st.frame;
            self.mobj_action(st.action, m);
            state = st.next;
            if self.mobjs[m].tics != 0 { return true; }
        }
    }
    pub fn explode_missile(&mut self, m: usize) {
        let mo = &mut self.mobjs[m];
        mo.momx = 0; mo.momy = 0; mo.momz = 0;
        let info = self.mobjinfo[mo.typ];
        self.set_mobj_state(m, info.deathstate);
        self.random_tics(m, 3);
        self.mobjs[m].flags &= !MF_MISSILE;
        if info.deathsound != 0 { self.start_sound(Origin::Mobj(m), info.deathsound); }
    }
    /// `tics -= P_Random() & mask; if tics < 1: tics = 1`
    pub fn random_tics(&mut self, m: usize, mask: i32) {
        let r = self.p_random() & mask;
        let mo = &mut self.mobjs[m];
        mo.tics -= r;
        if mo.tics < 1 { mo.tics = 1; }
    }
    pub fn mobj_thinker(&mut self, m: usize) {
        let mo = &self.mobjs[m];
        if mo.momx != 0 || mo.momy != 0 || mo.flags & MF_SKULLFLY != 0 {
            self.xy_movement(m);
            if self.mobj_removed(m) { return; }
        }
        let mo = &self.mobjs[m];
        if mo.z != mo.floorz || mo.momz != 0 {
            self.z_movement(m);
            if self.mobj_removed(m) { return; }
        }
        let mo = &mut self.mobjs[m];
        if mo.tics != -1 {
            mo.tics -= 1;
            if mo.tics == 0 {
                let next = self.states[mo.state].next;
                self.set_mobj_state(m, next);
            }
        } else {
            if mo.flags & MF_COUNTKILL == 0 || !self.respawnmonsters { return; }
            mo.movecount += 1;
            if mo.movecount < 12 * 35 || self.leveltime & 31 != 0 { return; }
            if self.p_random() > 4 { return; }
            self.nightmare_respawn(m);
        }
    }
    fn xy_movement(&mut self, m: usize) {
        let mo = &mut self.mobjs[m];
        if mo.momx == 0 && mo.momy == 0 {
            if mo.flags & MF_SKULLFLY != 0 {
                mo.flags &= !MF_SKULLFLY;
                mo.momx = 0; mo.momy = 0; mo.momz = 0;
                let s = self.mobjinfo[mo.typ].spawnstate;
                self.set_mobj_state(m, s);
            }
            return;
        }
        let player = mo.player;
        mo.momx = mo.momx.clamp(-MAXMOVE, MAXMOVE);
        mo.momy = mo.momy.clamp(-MAXMOVE, MAXMOVE);
        let (mut xmove, mut ymove) = (mo.momx, mo.momy);
        loop {
            let (px, py);
            let mo = &self.mobjs[m];
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                px = mo.x + xmove / 2; py = mo.y + ymove / 2;
                xmove >>= 1; ymove >>= 1;
            } else {
                px = mo.x + xmove; py = mo.y + ymove;
                xmove = 0; ymove = 0;
            }
            if !self.try_move(m, px, py) {
                if self.mobjs[m].player != NIL {
                    self.slide_move(m);
                } else if self.mobjs[m].flags & MF_MISSILE != 0 {
                    if self.ceilingline != NIL {
                        let b = self.lines[self.ceilingline].back;
                        if b != NIL && self.sectors[b].ceilingpic == self.r.skyflatnum { self.remove_mobj(m); return; }
                    }
                    self.explode_missile(m);
                } else {
                    let mo = &mut self.mobjs[m];
                    mo.momx = 0; mo.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 { break; }
        }
        // friction
        if player != NIL && self.players[player].cheats & CF_NOMOMENTUM != 0 {
            self.mobjs[m].momx = 0; self.mobjs[m].momy = 0;
            return;
        }
        let mo = &self.mobjs[m];
        if mo.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || mo.z > mo.floorz { return; }
        if mo.flags & MF_CORPSE != 0 {
            let q = FRACUNIT / 4;
            if (mo.momx > q || mo.momx < -q || mo.momy > q || mo.momy < -q) && mo.floorz != self.sectors[self.mobj_sector(m)].floorheight { return; }
        }
        let still = player == NIL || { let c = &self.players[player].cmd; c.forwardmove == 0 && c.sidemove == 0 };
        if mo.momx > -STOPSPEED && mo.momx < STOPSPEED && mo.momy > -STOPSPEED && mo.momy < STOPSPEED && still {
            if player != NIL {
                let pmo = self.players[player].mo;
                if self.mobjs[pmo].state.wrapping_sub(S_PLAY_RUN1) < 4 { self.set_mobj_state(pmo, S_PLAY); }
            }
            let mo = &mut self.mobjs[m];
            mo.momx = 0; mo.momy = 0;
        } else {
            let mo = &mut self.mobjs[m];
            mo.momx = fixed_mul(mo.momx, FRICTION);
            mo.momy = fixed_mul(mo.momy, FRICTION);
        }
    }
    fn z_movement(&mut self, m: usize) {
        let mo = &mut self.mobjs[m];
        if mo.player != NIL && mo.z < mo.floorz {
            let p = &mut self.players[mo.player];
            p.viewheight -= mo.floorz - mo.z;
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        mo.z += mo.momz;
        if mo.flags & MF_FLOAT != 0 && mo.target != NIL && mo.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let t = self.mobjs[self.mobjs[m].target];
            let mo = &mut self.mobjs[m];
            let dist = aprox_distance(mo.x - t.x, mo.y - t.y);
            let delta = (t.z + (mo.height >> 1)) - mo.z;
            if delta < 0 && dist < -(delta * 3) { mo.z -= 4 * FRACUNIT; } else if delta > 0 && dist < delta * 3 { mo.z += 4 * FRACUNIT; }
        }
        let ult = self.version >= Version::Ultimate;
        let mo = &mut self.mobjs[m];
        if mo.z <= mo.floorz {
            if ult && mo.flags & MF_SKULLFLY != 0 { mo.momz = -mo.momz; }
            let mut oof = false;
            if mo.momz < 0 {
                if mo.player != NIL && mo.momz < -FRACUNIT * 8 {
                    self.players[mo.player].deltaviewheight = mo.momz >> 3;
                    oof = true;
                }
                mo.momz = 0;
            }
            mo.z = mo.floorz;
            if !ult && mo.flags & MF_SKULLFLY != 0 { mo.momz = -mo.momz; }
            let boom = mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0;
            if oof { self.start_sound(Origin::Mobj(m), sfx_oof); }
            if boom { self.explode_missile(m); return; }
        } else if mo.flags & MF_NOGRAVITY == 0 {
            if mo.momz == 0 { mo.momz = -FRACUNIT * 2; } else { mo.momz -= FRACUNIT; }
        }
        let mo = &mut self.mobjs[m];
        if mo.z + mo.height > mo.ceilingz {
            if mo.momz > 0 { mo.momz = 0; }
            mo.z = mo.ceilingz - mo.height;
            if mo.flags & MF_SKULLFLY != 0 { mo.momz = -mo.momz; }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0 { self.explode_missile(m); }
        }
    }
    fn nightmare_respawn(&mut self, m: usize) {
        let old = self.mobjs[m];
        let mt = old.spawnpoint;
        let (x, y) = (mt.x << 16, mt.y << 16);
        if !self.check_position(m, x, y) { return; }
        let old_floor = self.sectors[self.mobj_sector(m)].floorheight;
        let mo = self.spawn_mobj(old.x, old.y, old_floor, MT_TFOG);
        self.start_sound(Origin::Mobj(mo), sfx_telept);
        let ss = self.point_in_subsector(x, y);
        let fl = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fl, MT_TFOG);
        self.start_sound(Origin::Mobj(mo), sfx_telept);
        let z = if self.mobjinfo[old.typ].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, old.typ);
        let n = &mut self.mobjs[mo];
        n.spawnpoint = mt;
        n.angle = map_angle(mt.angle);
        if mt.options & 8 != 0 { n.flags |= MF_AMBUSH; }
        n.reactiontime = 18;
        self.remove_mobj(m);
    }
    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: usize) -> usize {
        let info = self.mobjinfo[typ];
        let mut mo = ZERO_MOBJ;
        mo.typ = typ; mo.x = x; mo.y = y;
        mo.radius = info.radius; mo.height = info.height; mo.flags = info.flags; mo.health = info.spawnhealth;
        if self.gameskill != 4 { mo.reactiontime = info.reactiontime; }
        mo.lastlook = self.p_random() % 4;
        let st = self.states[info.spawnstate];
        mo.state = info.spawnstate; mo.tics = st.tics; mo.sprite = st.sprite; mo.frame = st.frame;
        let m = self.mobjs.len();
        self.mobjs.push(mo);
        self.set_thing_position(m);
        let (fl, cl) = { let s = &self.sectors[self.mobj_sector(m)]; (s.floorheight, s.ceilingheight) };
        let th = self.add_thinker(ThData::Mobj(m));
        let mo = &mut self.mobjs[m];
        mo.floorz = fl; mo.ceilingz = cl;
        mo.z = if z == ONFLOORZ { fl } else if z == ONCEILINGZ { cl - info.height } else { z };
        mo.th = th;
        m
    }
    pub fn remove_mobj(&mut self, m: usize) {
        let mo = self.mobjs[m];
        if mo.flags & MF_SPECIAL != 0 && mo.flags & MF_DROPPED == 0 && mo.typ != MT_INV && mo.typ != MT_INS {
            self.itemrespawnque[self.iquehead] = mo.spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail { self.iquetail = (self.iquetail + 1) & 127; }
        }
        self.unset_thing_position(m);
        self.stop_sound(Origin::Mobj(m));
        self.remove_thinker(mo.th);
    }
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 || self.iquehead == self.iquetail { return; }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 { return; }
        let mt = self.itemrespawnque[self.iquetail];
        let (x, y) = (mt.x << 16, mt.y << 16);
        let ss = self.point_in_subsector(x, y);
        let fl = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, fl, MT_IFOG);
        self.start_sound(Origin::Mobj(mo), sfx_itmbk);
        let Some(i) = self.mobjinfo.iter().position(|i| i.doomednum == mt.typ) else { fatal("P_RespawnSpecials: unknown type") };
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mt;
        self.mobjs[mo].angle = map_angle(mt.angle);
        self.iquetail = (self.iquetail + 1) & 127;
    }
    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.typ == 11 {
            if self.dmstarts.len() < 10 { self.dmstarts.push(mt); }
            return;
        }
        if mt.typ <= 0 { return; } // undefined in the original (out of bounds)
        if mt.typ <= 4 {
            self.playerstarts[mt.typ as usize - 1] = mt;
            if self.deathmatch == 0 { self.spawn_player(mt); }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 { return; }
        let bit = match self.gameskill { 0 => 1, 4 => 4, s => 1 << (s - 1) };
        if mt.options & bit == 0 { return; }
        let Some(i) = self.mobjinfo.iter().position(|i| i.doomednum == mt.typ) else {
            fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.typ, mt.x, mt.y))
        };
        let fl = self.mobjinfo[i].flags;
        if self.deathmatch != 0 && fl & MF_NOTDMATCH != 0 { return; }
        if self.nomonsters && (i == MT_SKULL || fl & MF_COUNTKILL != 0) { return; }
        let z = if fl & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let m = self.spawn_mobj(mt.x << 16, mt.y << 16, z, i);
        self.mobjs[m].spawnpoint = mt;
        if self.mobjs[m].tics > 0 { let r = self.p_random(); let t = &mut self.mobjs[m].tics; *t = 1 + r % *t; }
        let mo = &mut self.mobjs[m];
        if mo.flags & MF_COUNTKILL != 0 { self.totalkills += 1; }
        if mo.flags & MF_COUNTITEM != 0 { self.totalitems += 1; }
        mo.angle = map_angle(mt.angle);
        if mt.options & 8 != 0 { mo.flags |= MF_AMBUSH; }
    }
    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.typ - 1) as usize;
        if !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PST_REBORN { self.player_reborn(pn); }
        let m = self.spawn_mobj(mt.x << 16, mt.y << 16, ONFLOORZ, MT_PLAYER);
        let mo = &mut self.mobjs[m];
        let p = &mut self.players[pn];
        if mt.typ > 1 { mo.flags |= (mt.typ - 1) << MF_TRANSSHIFT; }
        mo.angle = map_angle(mt.angle);
        mo.player = pn; mo.health = p.health;
        p.mo = m; p.playerstate = PST_LIVE; p.refire = 0; p.message = None; p.damagecount = 0; p.bonuscount = 0;
        p.extralight = 0; p.fixedcolormap = 0; p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 { self.players[pn].cards = [true; 6]; }
        if pn == self.consoleplayer { self.st_start(); self.hu_start(); }
    }

    // ---- spawn helpers
    pub fn spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z + (self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        self.random_tics(th, 3);
        if self.attackrange == MELEERANGE { self.set_mobj_state(th, S_PUFF3); }
    }
    pub fn spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z + (self.p_subrandom() << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        self.random_tics(th, 3);
        if (9..=12).contains(&damage) { self.set_mobj_state(th, S_BLOOD2); } else if damage < 9 { self.set_mobj_state(th, S_BLOOD3); }
    }
    fn check_missile_spawn(&mut self, th: usize) {
        self.random_tics(th, 3);
        let mo = &mut self.mobjs[th];
        mo.x += mo.momx >> 1; mo.y += mo.momy >> 1; mo.z += mo.momz >> 1;
        let (x, y) = (mo.x, mo.y);
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }
    pub fn spawn_missile(&mut self, source: usize, dest: usize, typ: usize) -> usize {
        let s = self.mobjs[source];
        let th = self.spawn_mobj(s.x, s.y, s.z + 32 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 { self.start_sound(Origin::Mobj(th), info.seesound); }
        self.mobjs[th].target = source;
        let d = self.mobjs[dest];
        let mut an = point_to_angle(s.x, s.y, d.x, d.y);
        if d.flags & MF_SHADOW != 0 { an = an.wrapping_add((self.p_subrandom() << 20) as u32); }
        let dist = (aprox_distance(d.x - s.x, d.y - s.y) / info.speed).max(1);
        let mo = &mut self.mobjs[th];
        mo.angle = an;
        mo.momx = fixed_mul(info.speed, acos(an));
        mo.momy = fixed_mul(info.speed, asin(an));
        mo.momz = (d.z - s.z) / dist;
        self.check_missile_spawn(th);
        th
    }
    pub fn spawn_player_missile(&mut self, source: usize, typ: usize) {
        let s = self.mobjs[source];
        let r = 16 * 64 * FRACUNIT;
        let mut an = s.angle;
        let mut slope = self.aim_line_attack(source, an, r);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, r);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, r);
            }
            if self.linetarget == NIL { an = s.angle; slope = 0; }
        }
        let th = self.spawn_mobj(s.x, s.y, s.z + 32 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 { self.start_sound(Origin::Mobj(th), info.seesound); }
        let mo = &mut self.mobjs[th];
        mo.target = source; mo.angle = an;
        mo.momx = fixed_mul(info.speed, acos(an));
        mo.momy = fixed_mul(info.speed, asin(an));
        mo.momz = fixed_mul(info.speed, slope);
        self.check_missile_spawn(th);
    }

    // ---- players (p_user.c)
    fn thrust(&mut self, p: usize, angle: u32, mv: i32) {
        let mo = &mut self.mobjs[self.players[p].mo];
        mo.momx += fixed_mul(mv, acos(angle));
        mo.momy += fixed_mul(mv, asin(angle));
    }
    pub fn player_think(&mut self, p: usize) {
        let m = self.players[p].mo;
        if self.players[p].cheats & CF_NOCLIP != 0 { self.mobjs[m].flags |= MF_NOCLIP; } else { self.mobjs[m].flags &= !MF_NOCLIP; }
        if self.mobjs[m].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0; c.forwardmove = (0xC800 / 512) as i8; c.sidemove = 0;
            self.mobjs[m].flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PST_DEAD { self.death_think(p); return; }
        if self.mobjs[m].reactiontime != 0 { self.mobjs[m].reactiontime -= 1; } else { self.move_player(p); }
        self.calc_height(p);
        if self.sectors[self.mobj_sector(m)].special != 0 { self.player_in_special_sector(p); }
        let commercial = self.commercial();
        let pl = &mut self.players[p];
        if pl.cmd.buttons & BT_SPECIAL != 0 { pl.cmd.buttons = 0; }
        if pl.cmd.buttons & BT_CHANGE != 0 {
            let mut nw = ((pl.cmd.buttons & 0x38) >> 3) as usize;
            if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) { nw = WP_CHAINSAW; }
            if commercial && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN] && pl.readyweapon != WP_SUPERSHOTGUN { nw = WP_SUPERSHOTGUN; }
            if pl.weaponowned[nw] && nw != pl.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || self.mode != GameMode::Shareware) { pl.pendingweapon = nw; }
        }
        if pl.cmd.buttons & BT_USE != 0 {
            if !pl.usedown { self.use_lines(p); self.players[p].usedown = true; }
        } else { pl.usedown = false; }
        self.move_psprites(p);
        let pl = &mut self.players[p];
        if pl.powers[PW_STRENGTH] != 0 { pl.powers[PW_STRENGTH] += 1; }
        if pl.powers[PW_INVULNERABILITY] != 0 { pl.powers[PW_INVULNERABILITY] -= 1; }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 { self.mobjs[pl.mo].flags &= !MF_SHADOW; }
        }
        if pl.powers[PW_INFRARED] != 0 { pl.powers[PW_INFRARED] -= 1; }
        if pl.powers[PW_IRONFEET] != 0 { pl.powers[PW_IRONFEET] -= 1; }
        if pl.damagecount != 0 { pl.damagecount -= 1; }
        if pl.bonuscount != 0 { pl.bonuscount -= 1; }
        let (inv, inf) = (pl.powers[PW_INVULNERABILITY], pl.powers[PW_INFRARED]);
        pl.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 { 32 } else { 0 }
        } else if inf != 0 {
            if inf > 4 * 32 || inf & 8 != 0 { 1 } else { 0 }
        } else { 0 };
    }
    fn move_player(&mut self, p: usize) {
        let c = self.players[p].cmd;
        let m = self.players[p].mo;
        let mo = &mut self.mobjs[m];
        mo.angle = mo.angle.wrapping_add(((c.angleturn as i32) << 16) as u32);
        let angle = mo.angle;
        self.onground = mo.z <= mo.floorz;
        if c.forwardmove != 0 && self.onground { self.thrust(p, angle, c.forwardmove as i32 * 2048); }
        if c.sidemove != 0 && self.onground { self.thrust(p, angle.wrapping_sub(ANG90), c.sidemove as i32 * 2048); }
        if (c.forwardmove != 0 || c.sidemove != 0) && self.mobjs[m].state == S_PLAY { self.set_mobj_state(m, S_PLAY_RUN1); }
    }
    fn calc_height(&mut self, p: usize) {
        let pl = &mut self.players[p];
        let mo = &self.mobjs[pl.mo];
        pl.bob = (fixed_mul(mo.momx, mo.momx) + fixed_mul(mo.momy, mo.momy)) >> 2;
        if pl.bob > 0x100000 { pl.bob = 0x100000; }
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            pl.viewz = mo.z + pl.viewheight;
            return;
        }
        let angle = (409 * self.leveltime) & FINEMASK;
        let bob = fixed_mul(pl.bob / 2, finesine(angle as u32));
        if pl.playerstate == PST_LIVE {
            pl.viewheight += pl.deltaviewheight;
            if pl.viewheight > VIEWHEIGHT { pl.viewheight = VIEWHEIGHT; pl.deltaviewheight = 0; }
            if pl.viewheight < VIEWHEIGHT / 2 {
                pl.viewheight = VIEWHEIGHT / 2;
                if pl.deltaviewheight <= 0 { pl.deltaviewheight = 1; }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight += FRACUNIT / 4;
                if pl.deltaviewheight == 0 { pl.deltaviewheight = 1; }
            }
        }
        pl.viewz = mo.z + pl.viewheight + bob;
        if pl.viewz > mo.ceilingz - 4 * FRACUNIT { pl.viewz = mo.ceilingz - 4 * FRACUNIT; }
    }
    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let pl = &mut self.players[p];
        if pl.viewheight > 6 * FRACUNIT { pl.viewheight -= FRACUNIT; }
        if pl.viewheight < 6 * FRACUNIT { pl.viewheight = 6 * FRACUNIT; }
        pl.deltaviewheight = 0;
        let mo = &self.mobjs[pl.mo];
        self.onground = mo.z <= mo.floorz;
        self.calc_height(p);
        let pl = &mut self.players[p];
        if pl.attacker != NIL && pl.attacker != pl.mo {
            let a = self.mobjs[pl.attacker];
            let mo = &mut self.mobjs[pl.mo];
            let angle = point_to_angle(mo.x, mo.y, a.x, a.y);
            let delta = angle.wrapping_sub(mo.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                mo.angle = angle;
                if pl.damagecount != 0 { pl.damagecount -= 1; }
            } else if delta < ANG180 { mo.angle = mo.angle.wrapping_add(ANG5); } else { mo.angle = mo.angle.wrapping_sub(ANG5); }
        } else if pl.damagecount != 0 { pl.damagecount -= 1; }
        if pl.cmd.buttons & BT_USE != 0 { pl.playerstate = PST_REBORN; }
    }
}
