//! Thinkers, map objects, player movement (spec 04).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const MAXMOVE: i32 = 30 * FRACUNIT;
const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xE800;

impl Game {
    pub fn p_ticker(&mut self) {
        if self.paused { return; }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 { return; }
        for i in 0..4 { if self.playeringame[i] { self.player_think(i); } }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Think::Mobj(m) => if !self.mobjs[m].removed { self.mobj_thinker(m); },
                Think::Spec(s) => if self.specs[s].func == Func::Run { self.spec_thinker(s); },
            }
            i += 1;
        }
        let (mobjs, specs) = (&self.mobjs, &self.specs);
        self.thinkers.retain(|t| match *t {
            Think::Mobj(m) => !mobjs[m].removed,
            Think::Spec(s) => specs[s].func != Func::Removed,
        });
    }

    /// Ids of all live mobjs in thinker-list order.
    pub fn mobj_list(&self) -> Vec<usize> {
        self.thinkers.iter().filter_map(|t| match *t { Think::Mobj(m) if !self.mobjs[m].removed => Some(m), _ => None }).collect()
    }

    pub fn set_mobj_state(&mut self, mo: usize, mut state: i32) -> bool {
        loop {
            if state == S_NULL {
                self.mobjs[mo].state = S_NULL;
                self.remove_mobj(mo);
                return false;
            }
            let st = self.states[state as usize];
            let m = &mut self.mobjs[mo];
            m.state = state;
            m.tics = st.tics;
            m.sprite = st.sprite;
            m.frame = st.frame;
            if st.action != Act::None { self.mobj_action(st.action, mo); }
            state = st.next;
            if self.mobjs[mo].tics != 0 { return true; }
        }
    }

    pub fn explode_missile(&mut self, mo: usize) {
        let m = &mut self.mobjs[mo];
        m.momx = 0;
        m.momy = 0;
        m.momz = 0;
        let ds = self.minfo(mo).deathstate;
        self.set_mobj_state(mo, ds);
        self.shorten_tics(mo);
        self.mobjs[mo].flags &= !MF_MISSILE;
        let snd = self.minfo(mo).deathsound;
        if snd != 0 { self.start_sound(Origin::Mobj(mo), snd); }
    }

    /// tics -= P_Random() & 3, at least 1
    pub fn shorten_tics(&mut self, mo: usize) {
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
    }

    fn mobj_thinker(&mut self, mo: usize) {
        let m = &self.mobjs[mo];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
            self.xy_movement(mo);
            if self.mobjs[mo].removed { return; }
        }
        let m = &self.mobjs[mo];
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(mo);
            if self.mobjs[mo].removed { return; }
        }
        let m = &mut self.mobjs[mo];
        if m.tics != -1 {
            m.tics -= 1;
            if m.tics == 0 {
                let next = self.states[m.state as usize].next;
                self.set_mobj_state(mo, next);
            }
            return;
        }
        // Override 17.2: corpses rise as thralls.
        let raise = self.info[m.ty as usize].raisestate;
        if !cfg!(feature = "base-game") && m.flags & MF_CORPSE != 0 && m.flags & MF_THRALL == 0 && raise != S_NULL && m.height != 0 {
            m.movecount += 1;
            if m.movecount < 175 { return; }
            if self.leveltime & 15 != 0 { return; }
            m.height <<= 2;
            let (x, y) = (m.x, m.y);
            let ok = self.check_position(mo, x, y);
            self.mobjs[mo].height >>= 2;
            if !ok { return; }
            self.start_sound(Origin::Mobj(mo), sfx_slop);
            self.set_mobj_state(mo, raise);
            let (fl, hp) = (self.minfo(mo).flags, self.minfo(mo).spawnhealth);
            let m = &mut self.mobjs[mo];
            m.height <<= 2;
            m.flags = (fl & !MF_COUNTKILL) | MF_THRALL;
            m.health = hp;
            m.target = NIL;
            m.threshold = 0;
            m.movecount = 0;
            return;
        }
        // nightmare respawn
        if m.flags & MF_COUNTKILL == 0 || !self.respawnmonsters { return; }
        m.movecount += 1;
        if m.movecount < 12 * 35 || self.leveltime & 31 != 0 { return; }
        if self.p_random() > 4 { return; }
        self.nightmare_respawn(mo);
    }

    fn xy_movement(&mut self, mo: usize) {
        let m = &mut self.mobjs[mo];
        if m.momx == 0 && m.momy == 0 {
            if m.flags & MF_SKULLFLY != 0 {
                m.flags &= !MF_SKULLFLY;
                m.momz = 0;
                let s = self.minfo(mo).spawnstate;
                self.set_mobj_state(mo, s);
            }
            return;
        }
        let player = m.player;
        m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
        m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        let (mut xmove, mut ymove) = (m.momx, m.momy);
        loop {
            let m = &self.mobjs[mo];
            let (px, py);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                px = m.x + xmove / 2;
                py = m.y + ymove / 2;
                xmove >>= 1;
                ymove >>= 1;
            } else {
                px = m.x + xmove;
                py = m.y + ymove;
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, px, py) {
                if self.mobjs[mo].player != NIL {
                    self.slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if self.ceilingline != NIL {
                        let b = self.lines[self.ceilingline].back;
                        if b != NIL && self.sectors[b].ceilingpic == self.gfx.skyflatnum {
                            self.remove_mobj(mo);
                            return;
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    self.mobjs[mo].momx = 0;
                    self.mobjs[mo].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 { break; }
        }
        // friction
        if player != NIL && self.players[player].cheats & CF_NOMOMENTUM != 0 {
            self.mobjs[mo].momx = 0;
            self.mobjs[mo].momy = 0;
            return;
        }
        let m = &self.mobjs[mo];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || m.z > m.floorz { return; }
        if m.flags & MF_CORPSE != 0 {
            let q = FRACUNIT / 4;
            if (m.momx > q || m.momx < -q || m.momy > q || m.momy < -q) && m.floorz != self.sectors[self.sector_of(mo)].floorheight { return; }
        }
        let still = player == NIL || (self.players[player].cmd.forward == 0 && self.players[player].cmd.side == 0);
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && still {
            if player != NIL {
                let pmo = self.players[player].mo;
                if ((self.mobjs[pmo].state - S_PLAY_RUN1) as u32) < 4 { self.set_mobj_state(pmo, S_PLAY); }
            }
            self.mobjs[mo].momx = 0;
            self.mobjs[mo].momy = 0;
        } else {
            let m = &mut self.mobjs[mo];
            m.momx = fmul(m.momx, FRICTION);
            m.momy = fmul(m.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, mo: usize) {
        let m = &mut self.mobjs[mo];
        if m.player != NIL && m.z < m.floorz {
            let p = &mut self.players[m.player];
            p.viewheight -= m.floorz - m.z;
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        m.z += m.momz;
        if m.flags & MF_FLOAT != 0 && m.target != NIL && m.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let t = self.mobjs[self.mobjs[mo].target];
            let m = &mut self.mobjs[mo];
            let dist = aprox_distance(m.x - t.x, m.y - t.y);
            let delta = t.z + (m.height >> 1) - m.z;
            if delta < 0 && dist < -(delta * 3) { m.z -= 4 * FRACUNIT; }
            else if delta > 0 && dist < delta * 3 { m.z += 4 * FRACUNIT; }
        }
        let bounce = self.gameversion >= EXE_ULTIMATE;
        let m = &mut self.mobjs[mo];
        if m.z <= m.floorz {
            if bounce && m.flags & MF_SKULLFLY != 0 { m.momz = -m.momz; }
            let mut oof = false;
            if m.momz < 0 {
                if m.player != NIL && m.momz < -FRACUNIT * 8 {
                    self.players[m.player].deltaviewheight = m.momz >> 3;
                    oof = true;
                }
                m.momz = 0;
            }
            m.z = m.floorz;
            if !bounce && m.flags & MF_SKULLFLY != 0 { m.momz = -m.momz; }
            let boom = m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0;
            if oof { self.start_sound(Origin::Mobj(mo), sfx_oof); }
            if boom { self.explode_missile(mo); return; }
        } else if m.flags & MF_NOGRAVITY == 0 {
            if m.momz == 0 { m.momz = -FRACUNIT * 2; } else { m.momz -= FRACUNIT; }
        }
        let m = &mut self.mobjs[mo];
        if m.z + m.height > m.ceilingz {
            if m.momz > 0 { m.momz = 0; }
            m.z = m.ceilingz - m.height;
            if m.flags & MF_SKULLFLY != 0 { m.momz = -m.momz; }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 { self.explode_missile(mo); }
        }
    }

    fn nightmare_respawn(&mut self, mo: usize) {
        let mt = self.mobjs[mo].spawnpoint;
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        if !self.check_position(mo, x, y) { return; }
        let m = self.mobjs[mo];
        let z = self.sectors[self.sector_of(mo)].floorheight;
        let f = self.spawn_mobj(m.x, m.y, z, MT_TFOG);
        self.start_sound(Origin::Mobj(f), sfx_telept);
        let ss = self.point_in_subsector(x, y);
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, z, MT_TFOG);
        self.start_sound(Origin::Mobj(f), sfx_telept);
        let z = if self.minfo(mo).flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, m.ty);
        let nm = &mut self.mobjs[n];
        nm.spawnpoint = mt;
        nm.angle = mapangle(mt.angle);
        if mt.options & 8 != 0 { nm.flags |= MF_AMBUSH; }
        nm.reactiontime = 18;
        self.remove_mobj(mo);
    }

    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, ty: i32) -> usize {
        let info = self.info[ty as usize];
        let mut m = Mobj::zero();
        m.ty = ty;
        m.x = x;
        m.y = y;
        m.radius = info.radius;
        m.height = info.height;
        m.flags = info.flags;
        m.health = info.spawnhealth;
        if self.gameskill != 4 { m.reactiontime = info.reactiontime; }
        m.lastlook = self.p_random() % 4;
        let st = &self.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        let id = self.mobjs.len();
        self.mobjs.push(m);
        self.set_thing_position(id);
        let sec = self.sector_of(id);
        let (f, c) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[id];
        m.floorz = f;
        m.ceilingz = c;
        m.z = if z == ONFLOORZ { f } else if z == ONCEILINGZ { c - info.height } else { z };
        self.thinkers.push(Think::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, mo: usize) {
        let m = &self.mobjs[mo];
        if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.ty != MT_INV && m.ty != MT_INS {
            self.itemque[self.iquehead] = (m.spawnpoint, self.leveltime);
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail { self.iquetail = (self.iquetail + 1) & 127; }
        }
        self.unset_thing_position(mo);
        self.stop_sound(Origin::Mobj(mo));
        self.mobjs[mo].removed = true;
    }

    fn respawn_specials(&mut self) {
        if self.deathmatch != 2 || self.iquehead == self.iquetail { return; }
        let (mt, time) = self.itemque[self.iquetail];
        if self.leveltime - time < 30 * 35 { return; }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let ss = self.point_in_subsector(x, y);
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x, y, z, MT_IFOG);
        self.start_sound(Origin::Mobj(mo), sfx_itmbk);
        if let Some(i) = self.info.iter().position(|m| m.doomednum == mt.ty as i32) {
            let z = if self.info[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
            let mo = self.spawn_mobj(x, y, z, i as i32);
            self.mobjs[mo].spawnpoint = mt;
            self.mobjs[mo].angle = mapangle(mt.angle);
        }
        self.iquetail = (self.iquetail + 1) & 127;
    }

    // ---- spawn helpers
    pub fn spawn_puff(&mut self, x: i32, y: i32, mut z: i32) {
        z += self.p_subrandom() << 10;
        let th = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        self.shorten_tics(th);
        if self.attackrange == MELEERANGE { self.set_mobj_state(th, S_PUFF3); }
    }
    pub fn spawn_blood(&mut self, x: i32, y: i32, mut z: i32, damage: i32) {
        z += self.p_subrandom() << 10;
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        self.shorten_tics(th);
        if (9..=12).contains(&damage) { self.set_mobj_state(th, S_BLOOD2); } else if damage < 9 { self.set_mobj_state(th, S_BLOOD3); }
    }
    fn check_missile_spawn(&mut self, th: usize) {
        self.shorten_tics(th);
        let m = &mut self.mobjs[th];
        m.x += m.momx >> 1;
        m.y += m.momy >> 1;
        m.z += m.momz >> 1;
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }
    pub fn spawn_missile(&mut self, source: usize, dest: usize, ty: i32) -> usize {
        let s = self.mobjs[source];
        let th = self.spawn_mobj(s.x, s.y, s.z + 32 * FRACUNIT, ty);
        let info = self.info[ty as usize];
        if info.seesound != 0 { self.start_sound(Origin::Mobj(th), info.seesound); }
        self.mobjs[th].target = source;
        let d = self.mobjs[dest];
        let mut an = point_to_angle(s.x, s.y, d.x, d.y);
        if d.flags & MF_SHADOW != 0 { an = an.wrapping_add((self.p_subrandom() << 20) as u32); }
        let m = &mut self.mobjs[th];
        m.angle = an;
        m.momx = fmul(info.speed, fcos(an));
        m.momy = fmul(info.speed, fsin(an));
        let dist = (aprox_distance(d.x - s.x, d.y - s.y) / info.speed).max(1);
        m.momz = (d.z - s.z) / dist;
        self.check_missile_spawn(th);
        th
    }
    pub fn spawn_player_missile(&mut self, source: usize, ty: i32) {
        const R: i32 = 16 * 64 * FRACUNIT;
        let sa = self.mobjs[source].angle;
        let mut an = sa;
        let mut slope = self.aim_line_attack(source, an, R);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, R);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, R);
            }
            if self.linetarget == NIL {
                an = sa;
                slope = 0;
            }
        }
        let s = self.mobjs[source];
        let th = self.spawn_mobj(s.x, s.y, s.z + 32 * FRACUNIT, ty);
        let info = self.info[ty as usize];
        if info.seesound != 0 { self.start_sound(Origin::Mobj(th), info.seesound); }
        let m = &mut self.mobjs[th];
        m.target = source;
        m.angle = an;
        m.momx = fmul(info.speed, fcos(an));
        m.momy = fmul(info.speed, fsin(an));
        m.momz = fmul(info.speed, slope);
        self.check_missile_spawn(th);
    }

    // ---- players (p_user.c)
    fn thrust(&mut self, pn: usize, angle: u32, mv: i32) {
        let m = &mut self.mobjs[self.players[pn].mo];
        m.momx += fmul(mv, fcos(angle));
        m.momy += fmul(mv, fsin(angle));
    }

    fn player_think(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        if self.players[pn].cheats & CF_NOCLIP != 0 { self.mobjs[mo].flags |= MF_NOCLIP; } else { self.mobjs[mo].flags &= !MF_NOCLIP; }
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forward = (0xC800 / 512) as i8;
            c.side = 0;
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PST_DEAD {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 { self.mobjs[mo].reactiontime -= 1; } else { self.move_player(pn); }
        self.calc_height(pn);
        if self.sectors[self.sector_of(mo)].special != 0 { self.player_in_special_sector(pn); }
        if self.players[pn].cmd.buttons as i32 & BT_SPECIAL != 0 { self.players[pn].cmd.buttons = 0; }
        let buttons = self.players[pn].cmd.buttons as i32;
        if buttons & BT_CHANGE != 0 {
            let p = &mut self.players[pn];
            let mut w = (buttons & 0x38) >> 3;
            if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) { w = WP_CHAINSAW; }
            if self.gamemode == COMMERCIAL && w == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN { w = WP_SUPERSHOTGUN; }
            if p.weaponowned[w as usize] && w != p.readyweapon && ((w != WP_PLASMA && w != WP_BFG) || self.gamemode != SHAREWARE) { p.pendingweapon = w; }
        }
        if buttons & BT_USE != 0 {
            if !self.players[pn].usedown {
                self.use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            self.players[pn].usedown = false;
        }
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 { p.powers[PW_STRENGTH] += 1; }
        if p.powers[PW_INVULNERABILITY] != 0 { p.powers[PW_INVULNERABILITY] -= 1; }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 { self.mobjs[p.mo].flags &= !MF_SHADOW; }
        }
        if p.powers[PW_INFRARED] != 0 { p.powers[PW_INFRARED] -= 1; }
        if p.powers[PW_IRONFEET] != 0 { p.powers[PW_IRONFEET] -= 1; }
        if p.damagecount != 0 { p.damagecount -= 1; }
        if p.bonuscount != 0 { p.bonuscount -= 1; }
        let blink = |v: i32| v > 4 * 32 || v & 8 != 0;
        p.fixedcolormap = if p.powers[PW_INVULNERABILITY] != 0 {
            if blink(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if p.powers[PW_INFRARED] != 0 {
            if blink(p.powers[PW_INFRARED]) { 1 } else { 0 }
        } else { 0 };
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo;
        let m = &mut self.mobjs[mo];
        m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        let angle = m.angle;
        self.onground = m.z <= m.floorz;
        if cmd.forward != 0 && self.onground { self.thrust(pn, angle, cmd.forward as i32 * 2048); }
        if cmd.side != 0 && self.onground { self.thrust(pn, angle.wrapping_sub(ANG90), cmd.side as i32 * 2048); }
        if (cmd.forward != 0 || cmd.side != 0) && self.mobjs[mo].state == S_PLAY { self.set_mobj_state(mo, S_PLAY_RUN1); }
    }

    fn calc_height(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        let m = &self.mobjs[p.mo];
        p.bob = (fmul(m.momx, m.momx) + fmul(m.momy, m.momy)) >> 2;
        if p.bob > 0x100000 { p.bob = 0x100000; }
        if p.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            p.viewz = m.z + p.viewheight;
            return;
        }
        let angle = (409 * self.leveltime) & FINEMASK;
        let bob = fmul(p.bob / 2, FINESINE[angle as usize]);
        if p.playerstate == PST_LIVE {
            p.viewheight += p.deltaviewheight;
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 { p.deltaviewheight = 1; }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 { p.deltaviewheight = 1; }
            }
        }
        p.viewz = m.z + p.viewheight + bob;
        if p.viewz > m.ceilingz - 4 * FRACUNIT { p.viewz = m.ceilingz - 4 * FRACUNIT; }
    }

    fn death_think(&mut self, pn: usize) {
        const ANG5: u32 = ANG90 / 18;
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.viewheight > 6 * FRACUNIT { p.viewheight -= FRACUNIT; }
        if p.viewheight < 6 * FRACUNIT { p.viewheight = 6 * FRACUNIT; }
        p.deltaviewheight = 0;
        let mo = p.mo;
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(pn);
        let p = &mut self.players[pn];
        if p.attacker != NIL && p.attacker != mo {
            let a = self.mobjs[p.attacker];
            let m = &mut self.mobjs[mo];
            let angle = point_to_angle(m.x, m.y, a.x, a.y);
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                m.angle = angle;
                if p.damagecount != 0 { p.damagecount -= 1; }
            } else if delta < ANG180 {
                m.angle = m.angle.wrapping_add(ANG5);
            } else {
                m.angle = m.angle.wrapping_sub(ANG5);
            }
        } else if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.cmd.buttons as i32 & BT_USE != 0 { p.playerstate = PST_REBORN; }
    }
}
