//! Thinkers, map objects and player movement (spec/04).
use crate::fixed::*;
use crate::game::*;
use crate::sound::Origin;
use crate::spec::SpecState;
use crate::tables::*;

pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
const FLOATSPEED: i32 = 4 * FRACUNIT;
const GRAVITY: i32 = FRACUNIT;
const MAXMOVE: i32 = 30 * FRACUNIT;
const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xE800;
const MAXBOB: i32 = 0x100000;
const ANG5: u32 = ANG90 / 18;

impl Game {
    pub fn sound_mo(&mut self, mo: Mo, sfx: i32) {
        self.s_start_sound(Origin::Mobj(mo), sfx);
    }

    pub fn p_run_thinkers(&mut self) {
        let mut i = 0;
        // The list may grow while it is walked; new thinkers run this same tic.
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) => {
                    if !self.mobjs[m].removed {
                        self.p_mobj_thinker(m);
                    }
                }
                Thinker::Spec(s) => {
                    if self.specs[s].state == SpecState::Active {
                        self.run_spec(s);
                    }
                }
            }
            i += 1;
        }
        let (mobjs, specs) = (&self.mobjs, &self.specs);
        self.thinkers.retain(|t| match *t {
            Thinker::Mobj(m) => !mobjs[m].removed,
            Thinker::Spec(s) => specs[s].state != SpecState::Removed,
        });
    }

    /// Returns false if the mobj was removed.
    pub fn p_set_mobj_state(&mut self, mo: Mo, mut state: i32) -> bool {
        loop {
            if state == S_NULL {
                self.mobjs[mo].state = S_NULL;
                self.p_remove_mobj(mo);
                return false;
            }
            let st = self.states[state as usize];
            let m = &mut self.mobjs[mo];
            m.state = state;
            m.tics = st.tics;
            m.sprite = st.sprite;
            m.frame = st.frame;
            if st.action != Action::None {
                self.mobj_action(mo, st.action);
            }
            // A state's successor can itself have been patched, so read it again.
            state = st.next;
            if self.mobjs[mo].tics != 0 {
                return true;
            }
        }
    }

    pub fn p_explode_missile(&mut self, mo: Mo) {
        let m = &mut self.mobjs[mo];
        m.momx = 0;
        m.momy = 0;
        m.momz = 0;
        let info = self.info[m.typ as usize];
        self.p_set_mobj_state(mo, info.deathstate);
        self.shorten_tics(mo, 3);
        self.mobjs[mo].flags &= !MF_MISSILE;
        if info.deathsound != 0 {
            self.sound_mo(mo, info.deathsound);
        }
    }
    /// tics -= P_Random() & mask, at least 1
    pub fn shorten_tics(&mut self, mo: Mo, mask: i32) {
        let r = self.p_random() & mask;
        let m = &mut self.mobjs[mo];
        m.tics = (m.tics - r).max(1);
    }

    fn p_xy_movement(&mut self, mo: Mo) {
        let m = &mut self.mobjs[mo];
        if m.momx == 0 && m.momy == 0 {
            if m.flags & MF_SKULLFLY != 0 {
                m.flags &= !MF_SKULLFLY;
                m.momz = 0;
                let s = self.info[m.typ as usize].spawnstate;
                self.p_set_mobj_state(mo, s);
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
            if !self.p_try_move(mo, px, py) {
                let m = &mut self.mobjs[mo];
                if m.player.is_some() {
                    self.p_slide_move(mo);
                } else if m.flags & MF_MISSILE != 0 {
                    if let Some(b) = self.tm.ceilingline.and_then(|l| self.lines[l].back) {
                        if self.sectors[b].ceilingpic == self.res.skyflatnum {
                            self.p_remove_mobj(mo);
                            return;
                        }
                    }
                    self.p_explode_missile(mo);
                } else {
                    m.momx = 0;
                    m.momy = 0;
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
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            const Q: i32 = FRACUNIT / 4;
            if (m.momx > Q || m.momx < -Q || m.momy > Q || m.momy < -Q)
                && m.floorz != self.sectors[self.subsectors[m.subsector].sector].floorheight
            {
                return;
            }
        }
        let slow = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let idle = player.is_none_or(|p| self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0);
        if slow && idle {
            if let Some(pmo) = player.and_then(|p| self.players[p].mo) {
                if ((self.mobjs[pmo].state - S_PLAY_RUN1) as u32) < 4 {
                    self.p_set_mobj_state(pmo, S_PLAY);
                }
            }
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = &mut self.mobjs[mo];
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    fn p_z_movement(&mut self, mo: Mo) {
        let m = &mut self.mobjs[mo];
        if let Some(p) = m.player {
            if m.z < m.floorz {
                let p = &mut self.players[p];
                p.viewheight -= m.floorz - m.z;
                p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
            }
        }
        m.z += m.momz;
        if m.flags & MF_FLOAT != 0 && m.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            if let Some(t) = m.target {
                let (tx, ty, tz) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z);
                let m = &mut self.mobjs[mo];
                let dist = aprox_distance(m.x - tx, m.y - ty);
                let delta = (tz + (m.height >> 1)) - m.z;
                if delta < 0 && dist < -(delta * 3) {
                    m.z -= FLOATSPEED;
                } else if delta > 0 && dist < delta * 3 {
                    m.z += FLOATSPEED;
                }
            }
        }
        let bounce = self.version >= Version::Ultimate;
        let m = &mut self.mobjs[mo];
        let missile = |m: &Mobj| m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0;
        if m.z <= m.floorz {
            if bounce && m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            let mut oof = false;
            if m.momz < 0 {
                if let Some(p) = m.player {
                    if m.momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = m.momz >> 3;
                        oof = true;
                    }
                }
                m.momz = 0;
            }
            m.z = m.floorz;
            if !bounce && m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            let boom = missile(m);
            if oof {
                self.sound_mo(mo, SFX_OOF);
            }
            if boom {
                self.p_explode_missile(mo);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz -= GRAVITY;
            }
        }
        let m = &mut self.mobjs[mo];
        if m.z + m.height > m.ceilingz {
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz - m.height;
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            if missile(m) {
                self.p_explode_missile(mo);
            }
        }
    }

    fn p_mobj_thinker(&mut self, mo: Mo) {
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
        let m = &mut self.mobjs[mo];
        if m.tics != -1 {
            m.tics -= 1;
            if m.tics == 0 {
                let next = self.states[m.state as usize].next;
                self.p_set_mobj_state(mo, next);
            }
        } else {
            if m.flags & MF_COUNTKILL == 0 || !self.respawnmonsters {
                return;
            }
            m.movecount += 1;
            if m.movecount < 12 * 35 || self.leveltime & 31 != 0 {
                return;
            }
            if self.p_random() > 4 {
                return;
            }
            self.p_nightmare_respawn(mo);
        }
    }

    pub fn floor_at(&self, x: i32, y: i32) -> i32 {
        self.sectors[self.subsectors[self.point_in_subsector(x, y)].sector].floorheight
    }
    pub fn mo_sector(&self, mo: Mo) -> usize {
        self.subsectors[self.mobjs[mo].subsector].sector
    }

    fn p_nightmare_respawn(&mut self, mo: Mo) {
        let sp = self.mobjs[mo].spawnpoint;
        let (x, y) = ((sp.x as i32) << 16, (sp.y as i32) << 16);
        if !self.p_check_position(mo, x, y) {
            return;
        }
        let (mx, my, typ) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].typ);
        let f = self.p_spawn_mobj(mx, my, self.sectors[self.mo_sector(mo)].floorheight, MT_TFOG);
        self.sound_mo(f, SFX_TELEPT);
        let f = self.p_spawn_mobj(x, y, self.floor_at(x, y), MT_TFOG);
        self.sound_mo(f, SFX_TELEPT);
        let z = if self.info[typ as usize].flags & MF_SPAWNCEILING != 0 { MAXINT } else { MININT };
        let n = self.p_spawn_mobj(x, y, z, typ);
        let m = &mut self.mobjs[n];
        m.spawnpoint = sp;
        m.angle = snap_angle(sp.angle);
        if sp.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
        m.reactiontime = 18;
        self.p_remove_mobj(mo);
    }

    pub fn p_spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: i32) -> Mo {
        let info = self.info[typ as usize];
        let st = self.states[info.spawnstate as usize];
        let lastlook = self.p_random() % 4;
        let mo = self.mobjs.len();
        self.mobjs.push(Mobj {
            typ,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            reactiontime: if self.gameskill != SK_NIGHTMARE { info.reactiontime } else { 0 },
            lastlook,
            state: info.spawnstate,
            tics: st.tics,
            sprite: st.sprite,
            frame: st.frame,
            ..Default::default()
        });
        self.p_set_thing_position(mo);
        let s = self.mo_sector(mo);
        let (fl, ce) = (self.sectors[s].floorheight, self.sectors[s].ceilingheight);
        let m = &mut self.mobjs[mo];
        m.floorz = fl;
        m.ceilingz = ce;
        m.z = match z {
            MININT => fl,
            MAXINT => ce - info.height,
            _ => z,
        };
        self.thinkers.push(Thinker::Mobj(mo));
        mo
    }

    pub fn p_remove_mobj(&mut self, mo: Mo) {
        let m = &self.mobjs[mo];
        if m.removed {
            return;
        }
        if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.typ != MT_INV && m.typ != MT_INS {
            self.itemrespawnque[self.iquehead] = (m.spawnpoint, self.leveltime);
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.p_unset_thing_position(mo);
        self.s_stop_sound(Origin::Mobj(mo));
        self.mobjs[mo].removed = true;
    }

    pub fn p_respawn_specials(&mut self) {
        if self.deathmatch != 2 || self.iquehead == self.iquetail {
            return;
        }
        let (mt, t) = self.itemrespawnque[self.iquetail];
        if self.leveltime - t < 30 * 35 {
            return;
        }
        let (x, y) = ((mt.x as i32) << 16, (mt.y as i32) << 16);
        let f = self.p_spawn_mobj(x, y, self.floor_at(x, y), MT_IFOG);
        self.sound_mo(f, SFX_ITMBK);
        if let Some(i) = self.info.iter().position(|m| m.doomednum == mt.typ as i32) {
            let z = if self.info[i].flags & MF_SPAWNCEILING != 0 { MAXINT } else { MININT };
            let n = self.p_spawn_mobj(x, y, z, i as i32);
            self.mobjs[n].spawnpoint = mt;
            self.mobjs[n].angle = snap_angle(mt.angle);
        }
        self.iquetail = (self.iquetail + 1) & 127;
    }

    // ------------------------------------------------------------ spawn helpers
    pub fn p_spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z + (self.p_subrandom() << 10);
        let th = self.p_spawn_mobj(x, y, z, MT_PUFF);
        self.mobjs[th].momz = FRACUNIT;
        self.shorten_tics(th, 3);
        if self.tm.attackrange == MELEERANGE {
            self.p_set_mobj_state(th, S_PUFF3);
        }
    }
    pub fn p_spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z + (self.p_subrandom() << 10);
        let th = self.p_spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th].momz = FRACUNIT * 2;
        self.shorten_tics(th, 3);
        if (9..=12).contains(&damage) {
            self.p_set_mobj_state(th, S_BLOOD2);
        } else if damage < 9 {
            self.p_set_mobj_state(th, S_BLOOD3);
        }
    }
    fn p_check_missile_spawn(&mut self, th: Mo) {
        self.shorten_tics(th, 3);
        let m = &mut self.mobjs[th];
        m.x += m.momx >> 1;
        m.y += m.momy >> 1;
        m.z += m.momz >> 1;
        let (x, y) = (m.x, m.y);
        if !self.p_try_move(th, x, y) {
            self.p_explode_missile(th);
        }
    }
    /// `dest`: position and "shadowed" flag of the victim (None: an object at 0,0,0).
    pub fn p_spawn_missile(&mut self, source: Mo, dest: Option<Mo>, typ: i32) -> Mo {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.p_spawn_mobj(sx, sy, sz + 4 * 8 * FRACUNIT, typ);
        let info = self.info[typ as usize];
        if info.seesound != 0 {
            self.sound_mo(th, info.seesound);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, df) = dest.map_or((0, 0, 0, 0), |d| {
            let d = &self.mobjs[d];
            (d.x, d.y, d.z, d.flags)
        });
        let mut an = point_to_angle(sx, sy, dx, dy);
        if df & MF_SHADOW != 0 {
            an = an.wrapping_add((self.p_subrandom() << 20) as u32);
        }
        let dist = (aprox_distance(dx - sx, dy - sy) / info.speed).max(1);
        let m = &mut self.mobjs[th];
        m.angle = an;
        m.momx = fixed_mul(info.speed, cos(an));
        m.momy = fixed_mul(info.speed, sin(an));
        m.momz = (dz - sz) / dist;
        self.p_check_missile_spawn(th);
        th
    }
    pub fn p_spawn_player_missile(&mut self, source: Mo, typ: i32) {
        const R: i32 = 16 * 64 * FRACUNIT;
        let base = self.mobjs[source].angle;
        let mut an = base;
        let mut slope = self.p_aim_line_attack(source, an, R);
        if self.tm.linetarget.is_none() {
            an = base.wrapping_add(1 << 26);
            slope = self.p_aim_line_attack(source, an, R);
            if self.tm.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.p_aim_line_attack(source, an, R);
            }
            if self.tm.linetarget.is_none() {
                an = base;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.p_spawn_mobj(x, y, z + 32 * FRACUNIT, typ);
        let info = self.info[typ as usize];
        if info.seesound != 0 {
            self.sound_mo(th, info.seesound);
        }
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(info.speed, cos(an));
        m.momy = fixed_mul(info.speed, sin(an));
        m.momz = fixed_mul(info.speed, slope);
        self.p_check_missile_spawn(th);
    }

    // ------------------------------------------------------------ player (p_user.c)
    fn p_thrust(&mut self, mo: Mo, angle: u32, mv: i32) {
        let m = &mut self.mobjs[mo];
        m.momx += fixed_mul(mv, cos(angle));
        m.momy += fixed_mul(mv, sin(angle));
    }
    fn p_move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        let m = &mut self.mobjs[mo];
        m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        let an = m.angle;
        self.onground = m.z <= m.floorz;
        if cmd.forwardmove != 0 && self.onground {
            self.p_thrust(mo, an, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.p_thrust(mo, an.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAY {
            self.p_set_mobj_state(mo, S_PLAY_RUN1);
        }
    }
    fn p_calc_height(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        let mo = &self.mobjs[p.mo.unwrap()];
        p.bob = ((fixed_mul(mo.momx, mo.momx) + fixed_mul(mo.momy, mo.momy)) >> 2).min(MAXBOB);
        if p.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            p.viewz = mo.z + p.viewheight;
            return;
        }
        let angle = ((8192 / 20 * self.leveltime) & FINEMASK) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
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
        p.viewz = (mo.z + p.viewheight + bob).min(mo.ceilingz - 4 * FRACUNIT);
    }
    fn p_death_think(&mut self, pn: usize) {
        self.p_move_psprites(pn);
        let p = &mut self.players[pn];
        if p.viewheight > 6 * FRACUNIT {
            p.viewheight -= FRACUNIT;
        }
        if p.viewheight < 6 * FRACUNIT {
            p.viewheight = 6 * FRACUNIT;
        }
        p.deltaviewheight = 0;
        let mo = p.mo.unwrap();
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.p_calc_height(pn);
        let p = &mut self.players[pn];
        let dec = |p: &mut Player| {
            if p.damagecount != 0 {
                p.damagecount -= 1
            }
        };
        match p.attacker {
            Some(a) if a != mo => {
                let angle = point_to_angle(self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[a].x, self.mobjs[a].y);
                let m = &mut self.mobjs[mo];
                let delta = angle.wrapping_sub(m.angle);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    m.angle = angle;
                    dec(p);
                } else if delta < ANG180 {
                    m.angle = m.angle.wrapping_add(ANG5);
                } else {
                    m.angle = m.angle.wrapping_sub(ANG5);
                }
            }
            _ => dec(p),
        }
        if p.cmd.buttons & BT_USE != 0 {
            p.playerstate = PST_REBORN;
        }
    }

    pub fn p_player_think(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let m = &mut self.mobjs[mo];
        let p = &mut self.players[pn];
        if p.cheats & CF_NOCLIP != 0 {
            m.flags |= MF_NOCLIP;
        } else {
            m.flags &= !MF_NOCLIP;
        }
        if m.flags & MF_JUSTATTACKED != 0 {
            p.cmd.angleturn = 0;
            p.cmd.forwardmove = (0xc800 / 512) as i8;
            p.cmd.sidemove = 0;
            m.flags &= !MF_JUSTATTACKED;
        }
        if p.playerstate == PST_DEAD {
            self.p_death_think(pn);
            return;
        }
        if m.reactiontime != 0 {
            m.reactiontime -= 1;
        } else {
            self.p_move_player(pn);
        }
        self.p_calc_height(pn);
        if self.sectors[self.mo_sector(mo)].special != 0 {
            self.p_player_in_special_sector(pn);
        }
        let commercial = self.commercial();
        let shareware = self.gamemode == GameMode::Shareware;
        let p = &mut self.players[pn];
        if p.cmd.buttons & BT_SPECIAL != 0 {
            p.cmd.buttons = 0;
        }
        if p.cmd.buttons & BT_CHANGE != 0 {
            let mut nw = ((p.cmd.buttons & 0x38) >> 3) as i32;
            if nw == WP_FIST
                && p.weaponowned[WP_CHAINSAW as usize]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                nw = WP_CHAINSAW;
            }
            if commercial && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw as usize] && nw != p.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || !shareware) {
                p.pendingweapon = nw;
            }
        }
        if p.cmd.buttons & BT_USE != 0 {
            if !p.usedown {
                self.p_use_lines(mo);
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
                self.mobjs[mo].flags &= !MF_SHADOW;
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
        let blink = |t: i32| t > 4 * 32 || t & 8 != 0;
        p.fixedcolormap = if p.powers[PW_INVULNERABILITY] != 0 {
            if blink(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if p.powers[PW_INFRARED] != 0 {
            blink(p.powers[PW_INFRARED]) as i32
        } else {
            0
        };
    }
}
