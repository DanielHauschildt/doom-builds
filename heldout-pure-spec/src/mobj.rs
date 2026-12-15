//! Objects: states, creation, movement in their turn (spec chapter 04).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

pub const ONFLOOR: i32 = i32::MIN;
pub const ONCEILING: i32 = i32::MAX;
const VIEWHEIGHT: i32 = 41 * FRACUNIT;

impl Game {
    /// Returns false if the object was removed.
    pub fn set_state(&mut self, m: Id, state: usize) -> bool {
        let mut st = state;
        let mut count = 0;
        loop {
            if st == 0 {
                self.mm(m).state = 0;
                self.remove_mobj(m);
                return false;
            }
            let s = self.states[st];
            let mo = self.mm(m);
            mo.state = st;
            mo.tics = s.tics;
            mo.sprite = s.sprite;
            mo.frame = s.frame;
            if s.action != Action::None {
                self.mobj_action(m, s.action);
            }
            st = s.next;
            if self.m(m).tics != 0 {
                return true;
            }
            count += 1;
            if count > 1_000_000 {
                crate::fatal("P_SetMobjState: Infinite state cycle detected!");
            }
        }
    }

    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: usize) -> Id {
        let i = self.infos[typ];
        let reaction = if self.skill != 4 { i.reactiontime } else { 0 };
        let lastlook = self.rnd() % 4;
        let s = self.states[i.spawnstate];
        let id = self.mobjs.len() as Id;
        self.mobjs.push(Mobj {
            typ,
            x,
            y,
            z,
            angle: 0,
            momx: 0,
            momy: 0,
            momz: 0,
            floorz: 0,
            ceilingz: 0,
            radius: i.radius,
            height: i.height,
            health: i.spawnhealth,
            state: i.spawnstate,
            tics: s.tics,
            sprite: s.sprite,
            frame: s.frame,
            flags: i.flags,
            movedir: 0,
            movecount: 0,
            reactiontime: reaction,
            threshold: 0,
            lastlook,
            target: None,
            tracer: None,
            player: None,
            spawnpoint: MapThing::default(),
            sector: 0,
            snext: None,
            sprev: None,
            bnext: None,
            bprev: None,
            removed: false,
        });
        self.set_thing_position(id);
        let sec = &self.sectors[self.mobjs[id as usize].sector];
        let (f, c) = (sec.floor, sec.ceil);
        let mo = self.mm(id);
        mo.floorz = f;
        mo.ceilingz = c;
        mo.z = match z {
            ONFLOOR => f,
            ONCEILING => c.wrapping_sub(i.height),
            _ => z,
        };
        self.order.push(Thinker::Mobj(id));
        id
    }

    pub fn remove_mobj(&mut self, m: Id) {
        let mo = self.m(m);
        if mo.removed {
            return;
        }
        if mo.flags & MF_PICKUP != 0 && mo.flags & MF_DROPPED == 0 && mo.typ != MT_INVULNERABILITY && mo.typ != MT_PARTIAL_INVISIBILITY {
            let sp = mo.spawnpoint;
            self.respawnque.push_back((sp, self.leveltime));
            if self.respawnque.len() > 127 {
                self.respawnque.pop_front();
            }
        }
        self.unset_thing_position(m);
        self.stop_sound(m);
        self.mm(m).removed = true;
    }

    pub fn mobj_think(&mut self, m: Id) {
        let mo = self.m(m);
        if mo.momx != 0 || mo.momy != 0 || mo.flags & MF_CHARGING != 0 {
            self.xy_movement(m);
            if self.m(m).removed {
                return;
            }
        }
        let mo = self.m(m);
        if mo.z != mo.floorz || mo.momz != 0 {
            self.z_movement(m);
            if self.m(m).removed {
                return;
            }
        }
        let mo = self.mm(m);
        if mo.tics != -1 {
            mo.tics = mo.tics.wrapping_sub(1);
            if mo.tics == 0 {
                let n = self.states[self.m(m).state].next;
                self.set_state(m, n);
            }
        } else {
            if mo.flags & MF_COUNTS_AS_KILL == 0 || !self.respawnmonsters {
                return;
            }
            let mo = self.mm(m);
            mo.movecount += 1;
            if mo.movecount < 420 || self.leveltime & 31 != 0 {
                return;
            }
            if self.rnd() > 4 {
                return;
            }
            self.nightmare_respawn(m);
        }
    }

    fn xy_movement(&mut self, m: Id) {
        let mo = self.mm(m);
        if mo.momx == 0 && mo.momy == 0 {
            if mo.flags & MF_CHARGING != 0 {
                mo.flags &= !MF_CHARGING;
                mo.momz = 0;
                let s = self.info(m).spawnstate;
                self.set_state(m, s);
            }
            return;
        }
        let player = mo.player;
        let max = 30 * FRACUNIT;
        mo.momx = mo.momx.clamp(-max, max);
        mo.momy = mo.momy.clamp(-max, max);
        let (mut xm, mut ym) = (mo.momx, mo.momy);
        loop {
            let (x, y) = (self.m(m).x, self.m(m).y);
            let (px, py);
            if xm > max / 2 || ym > max / 2 {
                px = x.wrapping_add(xm / 2);
                py = y.wrapping_add(ym / 2);
                xm >>= 1;
                ym >>= 1;
            } else {
                px = x.wrapping_add(xm);
                py = y.wrapping_add(ym);
                xm = 0;
                ym = 0;
            }
            if !self.try_move(m, px, py) {
                if self.m(m).player.is_some() {
                    self.slide_move(m);
                } else if self.m(m).flags & MF_MISSILE != 0 {
                    if let Some(l) = self.ceilingline {
                        if let Some(b) = self.lines[l].back {
                            if self.sectors[b].ceilpic == self.tex.skyflat {
                                self.remove_mobj(m);
                                return;
                            }
                        }
                    }
                    self.explode_missile(m);
                } else {
                    let mo = self.mm(m);
                    mo.momx = 0;
                    mo.momy = 0;
                }
            }
            if xm == 0 && ym == 0 {
                break;
            }
        }
        // slowing down
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let mo = self.mm(m);
                mo.momx = 0;
                mo.momy = 0;
                return;
            }
        }
        let mo = self.m(m);
        if mo.flags & (MF_MISSILE | MF_CHARGING) != 0 || mo.z > mo.floorz {
            return;
        }
        let q = FRACUNIT / 4;
        if mo.flags & MF_CORPSE != 0
            && (mo.momx > q || mo.momx < -q || mo.momy > q || mo.momy < -q)
            && mo.floorz != self.sectors[mo.sector].floor
        {
            return;
        }
        let s = 0x1000;
        let still = match player {
            None => true,
            Some(p) => self.players[p].cmd.forward == 0 && self.players[p].cmd.side == 0,
        };
        if mo.momx > -s && mo.momx < s && mo.momy > -s && mo.momy < s && still {
            if let Some(p) = player {
                if let Some(body) = self.players[p].mo {
                    if (150..154).contains(&self.m(body).state) {
                        self.set_state(body, S_PLAYER);
                    }
                }
            }
            let mo = self.mm(m);
            mo.momx = 0;
            mo.momy = 0;
        } else {
            let mo = self.mm(m);
            mo.momx = fmul(mo.momx, 0xe800);
            mo.momy = fmul(mo.momy, 0xe800);
        }
    }

    fn z_movement(&mut self, m: Id) {
        let bounce_early = self.version >= VULT;
        let mo = &mut self.mobjs[m as usize];
        if let Some(p) = mo.player {
            if mo.z < mo.floorz {
                let p = &mut self.players[p];
                p.viewheight = p.viewheight.wrapping_sub(mo.floorz.wrapping_sub(mo.z));
                p.deltaviewheight = VIEWHEIGHT.wrapping_sub(p.viewheight) >> 3;
            }
        }
        mo.z = mo.z.wrapping_add(mo.momz);
        if mo.flags & MF_FLOATS != 0 && mo.flags & (MF_CHARGING | MF_ADJUSTING_HEIGHT) == 0 {
            if let Some(t) = mo.target {
                let (tx, ty, tz) = { let t = self.m(t); (t.x, t.y, t.z) };
                let mo = self.mm(m);
                let dist = approx_distance(mo.x.wrapping_sub(tx), mo.y.wrapping_sub(ty));
                let delta = tz.wrapping_add(mo.height >> 1).wrapping_sub(mo.z);
                if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                    mo.z -= 4 * FRACUNIT;
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    mo.z += 4 * FRACUNIT;
                }
            }
        }
        let mo = &mut self.mobjs[m as usize];
        if mo.z <= mo.floorz {
            if bounce_early && mo.flags & MF_CHARGING != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.momz < 0 {
                if let Some(p) = mo.player {
                    if mo.momz < -8 * FRACUNIT {
                        self.players[p].deltaviewheight = mo.momz >> 3;
                        self.sound_mobj(m, SFX_OOF);
                    }
                }
                self.mm(m).momz = 0;
            }
            let mo = self.mm(m);
            mo.z = mo.floorz;
            if !bounce_early && mo.flags & MF_CHARGING != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(m);
                return;
            }
        } else if mo.flags & MF_NO_GRAVITY == 0 {
            if mo.momz == 0 {
                mo.momz = -2 * FRACUNIT;
            } else {
                mo.momz = mo.momz.wrapping_sub(FRACUNIT);
            }
        }
        let mo = self.mm(m);
        if mo.z.wrapping_add(mo.height) > mo.ceilingz {
            if mo.momz > 0 {
                mo.momz = 0;
            }
            mo.z = mo.ceilingz.wrapping_sub(mo.height);
            if mo.flags & MF_CHARGING != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(m);
            }
        }
    }

    /// One draw; the remainder by 4 shortens the remaining duration, to no less than 1.
    pub fn shorten(&mut self, m: Id) {
        let r = self.rnd() & 3;
        let mo = self.mm(m);
        mo.tics = mo.tics.wrapping_sub(r);
        if mo.tics < 1 {
            mo.tics = 1;
        }
    }

    pub fn explode_missile(&mut self, m: Id) {
        let mo = self.mm(m);
        mo.momx = 0;
        mo.momy = 0;
        mo.momz = 0;
        let i = *self.info(m);
        self.set_state(m, i.deathstate);
        self.shorten(m);
        self.mm(m).flags &= !MF_MISSILE;
        if i.deathsound != 0 {
            self.sound_mobj(m, i.deathsound);
        }
    }

    fn nightmare_respawn(&mut self, m: Id) {
        let sp = self.m(m).spawnpoint;
        let (x, y) = ((sp.x as i32) << 16, (sp.y as i32) << 16);
        if !self.check_position(m, x, y) {
            return;
        }
        let mo = self.m(m);
        let (ox, oy, oz) = (mo.x, mo.y, self.sectors[mo.sector].floor);
        let f = self.spawn_mobj(ox, oy, oz, MT_TELEPORT_FOG);
        self.sound_mobj(f, SFX_TELEPT);
        let z = self.sectors[self.sector_at(x, y)].floor;
        let f = self.spawn_mobj(x, y, z, MT_TELEPORT_FOG);
        self.sound_mobj(f, SFX_TELEPT);
        let typ = self.m(m).typ;
        let z = if self.infos[typ].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILING } else { ONFLOOR };
        let n = self.spawn_mobj(x, y, z, typ);
        let no = self.mm(n);
        no.spawnpoint = sp;
        no.angle = map_angle(sp.angle);
        if sp.options & 8 != 0 {
            no.flags |= MF_AMBUSH;
        }
        no.reactiontime = 18;
        self.remove_mobj(m);
    }

    /// Items that come back in the second kind of deathmatch.
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let (sp, time) = match self.respawnque.front() {
            None => return,
            Some(q) => *q,
        };
        if self.leveltime.wrapping_sub(time) < 1050 {
            return;
        }
        let (x, y) = ((sp.x as i32) << 16, (sp.y as i32) << 16);
        let z = self.sectors[self.sector_at(x, y)].floor;
        let f = self.spawn_mobj(x, y, z, MT_ITEM_FOG);
        self.sound_mobj(f, SFX_ITMBK);
        let typ = match self.infos.iter().position(|i| i.doomednum == sp.typ as i32) {
            Some(t) => t,
            None => crate::fatal("P_RespawnSpecials: Failed to find mobj type when respawning thing."),
        };
        let z = if self.infos[typ].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILING } else { ONFLOOR };
        let n = self.spawn_mobj(x, y, z, typ);
        let no = self.mm(n);
        no.spawnpoint = sp;
        no.angle = map_angle(sp.angle);
        self.respawnque.pop_front();
    }

    pub fn spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z.wrapping_add(self.subrnd() << 10);
        let t = self.spawn_mobj(x, y, z, MT_BULLET_PUFF);
        self.mm(t).momz = FRACUNIT;
        self.shorten(t);
        if self.attackrange == 64 * FRACUNIT {
            self.set_state(t, S_BULLET_PUFF_3);
        }
    }

    pub fn spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z.wrapping_add(self.subrnd() << 10);
        let t = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mm(t).momz = 2 * FRACUNIT;
        self.shorten(t);
        if (9..=12).contains(&damage) {
            self.set_state(t, S_BLOOD_2);
        } else if damage < 9 {
            self.set_state(t, S_BLOOD_3);
        }
    }

    fn check_missile_spawn(&mut self, t: Id) {
        self.shorten(t);
        let mo = self.mm(t);
        mo.x = mo.x.wrapping_add(mo.momx >> 1);
        mo.y = mo.y.wrapping_add(mo.momy >> 1);
        mo.z = mo.z.wrapping_add(mo.momz >> 1);
        let (x, y) = (mo.x, mo.y);
        if !self.try_move(t, x, y) {
            self.explode_missile(t);
        }
    }

    /// A monster's missile. Without a target it flies at an unshadowed object at 0, 0, 0.
    pub fn spawn_missile(&mut self, src: Id, dest: Option<Id>, typ: usize) -> Id {
        let (sx, sy, sz) = { let s = self.m(src); (s.x, s.y, s.z) };
        let (dx, dy, dz, df) = match dest {
            Some(d) => { let d = self.m(d); (d.x, d.y, d.z, d.flags) }
            None => (0, 0, 0, 0),
        };
        let t = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), typ);
        let i = self.infos[typ];
        if i.seesound != 0 {
            self.sound_mobj(t, i.seesound);
        }
        self.mm(t).target = Some(src);
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if df & MF_SHADOWED != 0 {
            an = an.wrapping_add((self.subrnd() << 20) as u32);
        }
        let dist = (approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy)).checked_div(i.speed).unwrap_or(1)).max(1);
        let mo = self.mm(t);
        mo.angle = an;
        mo.momx = fmul(i.speed, cos_a(an));
        mo.momy = fmul(i.speed, sin_a(an));
        mo.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(t);
        t
    }

    pub fn spawn_player_missile(&mut self, src: Id, typ: usize) {
        let base = self.m(src).angle;
        let mut an = base;
        let mut slope = self.aim_line_attack(Some(src), an, 1024 * FRACUNIT);
        if self.linetarget.is_none() {
            an = base.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(src), an, 1024 * FRACUNIT);
            if self.linetarget.is_none() {
                an = base.wrapping_sub(1 << 26);
                slope = self.aim_line_attack(Some(src), an, 1024 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = base;
                slope = 0;
            }
        }
        let (x, y, z) = { let s = self.m(src); (s.x, s.y, s.z) };
        let t = self.spawn_mobj(x, y, z.wrapping_add(32 * FRACUNIT), typ);
        let i = self.infos[typ];
        if i.seesound != 0 {
            self.sound_mobj(t, i.seesound);
        }
        let mo = self.mm(t);
        mo.target = Some(src);
        mo.angle = an;
        mo.momx = fmul(i.speed, cos_a(an));
        mo.momy = fmul(i.speed, sin_a(an));
        mo.momz = fmul(i.speed, slope);
        self.check_missile_spawn(t);
    }
}
