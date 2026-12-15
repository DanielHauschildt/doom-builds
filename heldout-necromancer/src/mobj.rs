//! Map objects (spec ch04, ch16 §16.5.1, ch17.2).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const MAXMOVE: i32 = 30 * FRACUNIT;
const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xE800;
const FLOATSPEED: i32 = 4 * FRACUNIT;

impl Game {
    pub fn info(&self, m: usize) -> &MobjInfo {
        &self.mobjinfo[self.mo[m].typ]
    }

    pub fn set_mobj_state(&mut self, m: usize, mut state: usize) -> bool {
        loop {
            if state == S_NULL {
                self.mo[m].state = S_NULL;
                self.remove_mobj(m);
                return false;
            }
            let st = self.states[state];
            let mo = &mut self.mo[m];
            mo.state = state;
            mo.tics = st.tics;
            mo.sprite = st.sprite;
            mo.frame = st.frame;
            if st.action != Act::None {
                self.mobj_action(m, st.action);
            }
            state = st.next;
            if self.mo[m].tics != 0 {
                return true;
            }
        }
    }

    pub fn explode_missile(&mut self, m: usize) {
        let mo = &mut self.mo[m];
        mo.momx = 0;
        mo.momy = 0;
        mo.momz = 0;
        let s = self.info(m).deathstate;
        self.set_mobj_state(m, s);
        self.sub_tics(m);
        self.mo[m].flags &= !MF_MISSILE;
        let snd = self.info(m).deathsound;
        if snd != 0 {
            self.s_start(Org::Mobj(m), snd);
        }
    }

    /// `tics -= P_Random() & 3`, clamped to at least 1.
    pub fn sub_tics(&mut self, m: usize) {
        let r = self.p_random() & 3;
        let mo = &mut self.mo[m];
        mo.tics -= r;
        if mo.tics < 1 {
            mo.tics = 1;
        }
    }

    fn xy_movement(&mut self, m: usize) {
        let mo = &mut self.mo[m];
        if mo.momx == 0 && mo.momy == 0 {
            if mo.flags & MF_SKULLFLY != 0 {
                mo.flags &= !MF_SKULLFLY;
                mo.momz = 0;
                let s = self.info(m).spawnstate;
                self.set_mobj_state(m, s);
            }
            return;
        }
        let player = mo.player;
        mo.momx = mo.momx.clamp(-MAXMOVE, MAXMOVE);
        mo.momy = mo.momy.clamp(-MAXMOVE, MAXMOVE);
        let (mut xmove, mut ymove) = (mo.momx, mo.momy);
        loop {
            let mo = &self.mo[m];
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = mo.x + xmove / 2;
                ptryy = mo.y + ymove / 2;
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = mo.x + xmove;
                ptryy = mo.y + ymove;
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(m, ptryx, ptryy) {
                if self.mo[m].player != NIL {
                    self.slide_move(m);
                } else if self.mo[m].flags & MF_MISSILE != 0 {
                    let cl = self.mv.ceilingline;
                    if cl != NIL {
                        let b = self.lv.lines[cl].back;
                        if b != NIL && self.lv.sectors[b].ceilingpic == self.gfx.skyflatnum {
                            self.remove_mobj(m);
                            return;
                        }
                    }
                    self.explode_missile(m);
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
        let mo = &mut self.mo[m];
        if player != NIL && self.players[player].cheats & CF_NOMOMENTUM != 0 {
            mo.momx = 0;
            mo.momy = 0;
            return;
        }
        if mo.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || mo.z > mo.floorz {
            return;
        }
        if mo.flags & MF_CORPSE != 0 {
            const Q: i32 = FRACUNIT / 4;
            if mo.momx > Q || mo.momx < -Q || mo.momy > Q || mo.momy < -Q {
                let s = self.lv.subs[mo.subsector].sector;
                if mo.floorz != self.lv.sectors[s].floorheight {
                    return;
                }
            }
        }
        let still = |v: i32| v > -STOPSPEED && v < STOPSPEED;
        if still(mo.momx)
            && still(mo.momy)
            && (player == NIL || {
                let c = &self.players[player].cmd;
                c.forwardmove == 0 && c.sidemove == 0
            })
        {
            if player != NIL {
                let pm = self.players[player].mo;
                let s = self.mo[pm].state;
                if (S_PLAY_RUN1..S_PLAY_RUN1 + 4).contains(&s) {
                    self.set_mobj_state(pm, S_PLAY);
                }
            }
            self.mo[m].momx = 0;
            self.mo[m].momy = 0;
        } else {
            mo.momx = fmul(mo.momx, FRICTION);
            mo.momy = fmul(mo.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, m: usize) {
        let ult = self.ult();
        let mo = &mut self.mo[m];
        if mo.player != NIL && mo.z < mo.floorz {
            let p = &mut self.players[mo.player];
            p.viewheight -= mo.floorz - mo.z;
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        mo.z += mo.momz;
        if mo.flags & MF_FLOAT != 0 && mo.target != NIL && mo.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let t = self.mo[self.mo[m].target];
            let mo = &mut self.mo[m];
            let dist = approx_distance(mo.x - t.x, mo.y - t.y);
            let delta = t.z + (mo.height >> 1) - mo.z;
            if delta < 0 && dist < -(delta * 3) {
                mo.z -= FLOATSPEED;
            } else if delta > 0 && dist < delta * 3 {
                mo.z += FLOATSPEED;
            }
        }
        let mo = &mut self.mo[m];
        let explodes = mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0;
        let skull = mo.flags & MF_SKULLFLY != 0;
        if mo.z <= mo.floorz {
            if ult && skull {
                mo.momz = -mo.momz;
            }
            if mo.momz < 0 {
                let oof = mo.player != NIL && mo.momz < -8 * FRACUNIT;
                if oof {
                    self.players[mo.player].deltaviewheight = mo.momz >> 3;
                }
                mo.momz = 0;
                if oof {
                    self.s_start(Org::Mobj(m), sfx_oof);
                }
            }
            let mo = &mut self.mo[m];
            mo.z = mo.floorz;
            if !ult && skull {
                mo.momz = -mo.momz;
            }
            if explodes {
                self.explode_missile(m);
                return;
            }
        } else if mo.flags & MF_NOGRAVITY == 0 {
            if mo.momz == 0 {
                mo.momz = -2 * FRACUNIT;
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
            if skull {
                mo.momz = -mo.momz;
            }
            if explodes {
                self.explode_missile(m);
            }
        }
    }

    pub fn mobj_thinker(&mut self, m: usize) {
        let mo = &self.mo[m];
        if mo.momx != 0 || mo.momy != 0 || mo.flags & MF_SKULLFLY != 0 {
            self.xy_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        let mo = &self.mo[m];
        if mo.z != mo.floorz || mo.momz != 0 {
            self.z_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        let mo = &mut self.mo[m];
        if mo.tics != -1 {
            mo.tics -= 1;
            if mo.tics == 0 {
                let next = self.states[mo.state].next;
                self.set_mobj_state(m, next);
            }
            return;
        }
        let info = &self.mobjinfo[mo.typ];
        // ch17.2: the dead rise
        if !cfg!(feature = "basegame")
            && mo.flags & MF_CORPSE != 0
            && !mo.is_thrall()
            && info.raisestate != S_NULL && mo.height != 0 {
            mo.movecount += 1;
            if mo.movecount < 175 || self.leveltime & 15 != 0 {
                return;
            }
            let (raise, flags, health) = (info.raisestate, info.flags, info.spawnhealth);
            let (x, y) = (mo.x, mo.y);
            mo.height <<= 2;
            let ok = self.check_position(m, x, y);
            self.mo[m].height >>= 2;
            if !ok {
                return;
            }
            self.s_start(Org::Mobj(m), sfx_slop);
            self.set_mobj_state(m, raise);
            let mo = &mut self.mo[m];
            mo.height <<= 2;
            mo.flags = (flags & !MF_COUNTKILL) | MF_THRALL;
            mo.health = health;
            mo.target = NIL;
            mo.threshold = 0;
            mo.movecount = 0;
            return;
        }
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
        self.nightmare_respawn(m);
    }

    fn nightmare_respawn(&mut self, m: usize) {
        let mt = self.mo[m].spawnpoint;
        let (x, y) = ((mt.x as i32) << 16, (mt.y as i32) << 16);
        if !self.check_position(m, x, y) {
            return;
        }
        let mo = self.mo[m];
        let fz = self.lv.sectors[self.sec_of(m)].floorheight;
        let f = self.spawn_mobj(mo.x, mo.y, fz, MT_TFOG);
        self.s_start(Org::Mobj(f), sfx_telept);
        let ss = self.lv.point_in_subsector(x, y);
        let fz = self.lv.sectors[self.lv.subs[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fz, MT_TFOG);
        self.s_start(Org::Mobj(f), sfx_telept);
        let z = if self.info(m).flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, mo.typ);
        let nm = &mut self.mo[n];
        nm.spawnpoint = mt;
        nm.angle = deg_to_angle(mt.angle);
        if mt.options & 8 != 0 {
            nm.flags |= MF_AMBUSH;
        }
        nm.reactiontime = 18;
        self.remove_mobj(m);
    }

    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: usize) -> usize {
        let info = self.mobjinfo[typ];
        let id = self.mo.len();
        let st = self.states[info.spawnstate];
        let lastlook = self.p_random() % 4;
        self.mo.push(Mobj {
            typ,
            x,
            y,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            health: info.spawnhealth,
            reactiontime: if self.gameskill != 4 { info.reactiontime } else { 0 },
            lastlook,
            state: info.spawnstate,
            tics: st.tics,
            sprite: st.sprite,
            frame: st.frame,
            ..Mobj::default()
        });
        self.set_thing_position(id);
        let s = self.lv.sectors[self.sec_of(id)];
        let mo = &mut self.mo[id];
        mo.floorz = s.floorheight;
        mo.ceilingz = s.ceilingheight;
        mo.z = match z {
            ONFLOORZ => mo.floorz,
            ONCEILINGZ => mo.ceilingz - info.height,
            _ => z,
        };
        self.thinkers.push(Th::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, m: usize) {
        let mo = self.mo[m];
        if mo.flags & MF_SPECIAL != 0 && mo.flags & MF_DROPPED == 0 && mo.typ != MT_INV && mo.typ != MT_INS {
            self.itemque[self.iquehead] = (mo.spawnpoint, self.leveltime);
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & 127;
            }
        }
        self.unset_thing_position(m);
        self.s_stop(Org::Mobj(m));
        self.mo[m].removed = true;
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 || self.iquehead == self.iquetail {
            return;
        }
        let (mt, t) = self.itemque[self.iquetail];
        if self.leveltime - t < 30 * 35 {
            return;
        }
        let (x, y) = ((mt.x as i32) << 16, (mt.y as i32) << 16);
        let ss = self.lv.point_in_subsector(x, y);
        let fz = self.lv.sectors[self.lv.subs[ss].sector].floorheight;
        let f = self.spawn_mobj(x, y, fz, MT_IFOG);
        self.s_start(Org::Mobj(f), sfx_itmbk);
        if let Some(i) = self.mobjinfo.iter().position(|m| m.doomednum == mt.typ as i32) {
            let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
            let m = self.spawn_mobj(x, y, z, i);
            self.mo[m].spawnpoint = mt;
            self.mo[m].angle = deg_to_angle(mt.angle);
        }
        self.iquetail = (self.iquetail + 1) & 127;
    }

    // ---------------------------------------------------------------- spawn helpers

    pub fn spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z + (self.p_subrandom() << 10);
        let t = self.spawn_mobj(x, y, z, MT_PUFF);
        self.mo[t].momz = FRACUNIT;
        self.sub_tics(t);
        if self.mv.attackrange == MELEERANGE {
            self.set_mobj_state(t, S_PUFF3);
        }
    }

    pub fn spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z + (self.p_subrandom() << 10);
        let t = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mo[t].momz = 2 * FRACUNIT;
        self.sub_tics(t);
        if (9..=12).contains(&damage) {
            self.set_mobj_state(t, S_BLOOD2);
        } else if damage < 9 {
            self.set_mobj_state(t, S_BLOOD3);
        }
    }

    fn check_missile_spawn(&mut self, t: usize) {
        self.sub_tics(t);
        let m = &mut self.mo[t];
        m.x += m.momx >> 1;
        m.y += m.momy >> 1;
        m.z += m.momz >> 1;
        let (x, y) = (m.x, m.y);
        if !self.try_move(t, x, y) {
            self.explode_missile(t);
        }
    }

    pub fn spawn_missile(&mut self, source: usize, dest: usize, typ: usize) -> usize {
        let s = self.mo[source];
        let d = self.mo[dest];
        let t = self.spawn_mobj(s.x, s.y, s.z + 32 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            self.s_start(Org::Mobj(t), info.seesound);
        }
        self.mo[t].target = source;
        let mut an = point_to_angle(s.x, s.y, d.x, d.y);
        if d.flags & MF_SHADOW != 0 {
            an += (self.p_subrandom() << 20) as u32;
        }
        let m = &mut self.mo[t];
        m.angle = an;
        m.momx = fmul(info.speed, cos(fine(an)));
        m.momy = fmul(info.speed, sin(fine(an)));
        let dist = (approx_distance(d.x - s.x, d.y - s.y) / info.speed).max(1);
        m.momz = (d.z - s.z) / dist;
        self.check_missile_spawn(t);
        t
    }

    pub fn spawn_player_missile(&mut self, source: usize, typ: usize) {
        let s = self.mo[source];
        let range = 16 * 64 * FRACUNIT;
        let mut an = s.angle;
        let mut slope = self.aim_line_attack(source, an, range);
        if self.mv.linetarget == NIL {
            an += 1 << 26;
            slope = self.aim_line_attack(source, an, range);
            if self.mv.linetarget == NIL {
                an -= 2 << 26;
                slope = self.aim_line_attack(source, an, range);
            }
            if self.mv.linetarget == NIL {
                an = s.angle;
                slope = 0;
            }
        }
        let t = self.spawn_mobj(s.x, s.y, s.z + 32 * FRACUNIT, typ);
        let info = self.mobjinfo[typ];
        if info.seesound != 0 {
            self.s_start(Org::Mobj(t), info.seesound);
        }
        let m = &mut self.mo[t];
        m.target = source;
        m.angle = an;
        m.momx = fmul(info.speed, cos(fine(an)));
        m.momy = fmul(info.speed, sin(fine(an)));
        m.momz = fmul(info.speed, slope);
        self.check_missile_spawn(t);
    }
}
