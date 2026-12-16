//! Chapter 04: objects, states, creation, physics, missiles, rebirth.
use crate::level::thing_angle;
use crate::math::*;
use crate::sound::Src;
use crate::tables::*;
use crate::*;

pub const ONFLOOR: i32 = i32::MIN;
pub const ONCEILING: i32 = i32::MAX;

impl Game {
    /// §3.1
    pub fn spawn(&mut self, x: i32, y: i32, z: i32, typ: i32) -> Id {
        let inf = self.info[typ as usize];
        let lastlook = self.draw() % 4;
        let st = self.states[inf.spawn as usize];
        let id = self.obj.base.wrapping_add(self.obj.v.len() as u32);
        self.obj.v.push(Obj {
            x, y, z, angle: 0, momx: 0, momy: 0, momz: 0, floorz: 0, ceilingz: 0,
            radius: inf.radius, height: inf.height, health: inf.health,
            typ, state: inf.spawn, tics: st.tics, sprite: st.sprite, frame: st.frame, flags: inf.flags,
            movedir: 0, movecount: 0, reaction: if self.skill == 4 { 0 } else { inf.reaction }, threshold: 0, lastlook,
            target: NIL, tracer: NIL, player: -1, spawn: MapThing::default(), sub: 0, sector: 0,
            snext: NIL, sprev: NIL, bnext: NIL, bprev: NIL, removed: false, id,
        });
        self.link(id);
        let s = &self.sectors[self.obj[id].sector as usize];
        let (f, c) = (s.floor, s.ceil);
        let o = &mut self.obj[id];
        o.floorz = f;
        o.ceilingz = c;
        o.z = if z == ONFLOOR { f } else if z == ONCEILING { c.wrapping_sub(inf.height) } else { z };
        self.turns.push(Turn::Obj(id));
        id
    }
    /// §3.2
    pub fn remove(&mut self, m: Id) {
        let o = self.obj[m];
        if o.removed {
            return;
        }
        if o.flags & MF_PICKUP != 0 && o.flags & MF_DROPPED == 0 && o.typ != MT_INVULNERABILITY && o.typ != MT_PARTIAL_INVISIBILITY {
            if self.respawnque.len() == 127 {
                self.respawnque.pop_front();
            }
            self.respawnque.push_back((o.spawn, self.leveltime));
        }
        self.unlink(m);
        self.sound_stop(Src::Obj(m));
        self.obj[m].removed = true;
    }
    /// §2. False if the object was removed.
    pub fn set_state(&mut self, m: Id, mut s: i32) -> bool {
        let mut n = 0;
        loop {
            if s == 0 {
                self.obj[m].state = 0;
                self.remove(m);
                return false;
            }
            let st = self.states[s as usize];
            let o = &mut self.obj[m];
            o.state = s;
            o.tics = st.tics;
            o.sprite = st.sprite;
            o.frame = st.frame;
            if st.action != Action::None {
                self.object_action(m, st.action);
            }
            s = st.next;
            if self.obj[m].tics != 0 {
                return !self.obj[m].removed;
            }
            n += 1;
            if n > 1_000_000 {
                fatal("endless chain of states");
            }
        }
    }
    /// §4
    pub fn object_turn(&mut self, m: Id) {
        let o = self.obj[m];
        if o.momx != 0 || o.momy != 0 || o.flags & MF_CHARGING != 0 {
            self.xy_movement(m);
            if self.obj[m].removed {
                return;
            }
        }
        let o = self.obj[m];
        if o.z != o.floorz || o.momz != 0 {
            self.z_movement(m);
            if self.obj[m].removed {
                return;
            }
        }
        let o = &mut self.obj[m];
        if o.tics != -1 {
            o.tics -= 1;
            if o.tics == 0 {
                let n = self.states[o.state as usize].next;
                self.set_state(m, n);
            }
        } else {
            if o.flags & MF_COUNTS_AS_KILL == 0 || !self.respawnmonsters {
                return;
            }
            o.movecount += 1;
            if o.movecount < 12 * 35 || self.leveltime & 31 != 0 {
                return;
            }
            if self.draw() > 4 {
                return;
            }
            self.nightmare_respawn(m);
        }
    }
    fn xy_movement(&mut self, m: Id) {
        let o = self.obj[m];
        if o.momx == 0 && o.momy == 0 {
            if o.flags & MF_CHARGING != 0 {
                let q = &mut self.obj[m];
                q.flags &= !MF_CHARGING;
                q.momz = 0;
                let s = self.info[o.typ as usize].spawn;
                self.set_state(m, s);
            }
            return;
        }
        let pl = o.player;
        let mx = o.momx.clamp(-30 * U, 30 * U);
        let my = o.momy.clamp(-30 * U, 30 * U);
        self.obj[m].momx = mx;
        self.obj[m].momy = my;
        let (mut xm, mut ym) = (mx, my);
        loop {
            let q = self.obj[m];
            let (tx, ty);
            if xm > 15 * U || ym > 15 * U {
                tx = q.x.wrapping_add(xm / 2);
                ty = q.y.wrapping_add(ym / 2);
                xm >>= 1;
                ym >>= 1;
            } else {
                tx = q.x.wrapping_add(xm);
                ty = q.y.wrapping_add(ym);
                xm = 0;
                ym = 0;
            }
            if !self.try_move(m, tx, ty) {
                let q = self.obj[m];
                if q.player >= 0 {
                    self.slide_move(m);
                } else if q.flags & MF_MISSILE != 0 {
                    let cl = self.tm.ceilingline;
                    if cl >= 0 {
                        let b = self.lines[cl as usize].back;
                        if b >= 0 && self.sectors[b as usize].ceilpic == self.res.sky_flat {
                            self.remove(m);
                            return;
                        }
                    }
                    self.explode_missile(m);
                } else {
                    self.obj[m].momx = 0;
                    self.obj[m].momy = 0;
                }
            }
            if xm == 0 && ym == 0 {
                break;
            }
        }
        // slowing down
        if pl >= 0 && self.players[pl as usize].cheats & CF_NOMOMENTUM != 0 {
            self.obj[m].momx = 0;
            self.obj[m].momy = 0;
            return;
        }
        let q = self.obj[m];
        if q.flags & (MF_MISSILE | MF_CHARGING) != 0 || q.z > q.floorz {
            return;
        }
        if q.flags & MF_CORPSE != 0 {
            let l = U / 4;
            if (q.momx > l || q.momx < -l || q.momy > l || q.momy < -l) && q.floorz != self.sectors[q.sector as usize].floor {
                return;
            }
        }
        let s = 0x1000;
        let still = if pl >= 0 {
            let c = &self.players[pl as usize].cmd;
            c.forward == 0 && c.side == 0
        } else {
            true
        };
        if q.momx > -s && q.momx < s && q.momy > -s && q.momy < s && still {
            if pl >= 0 {
                let b = self.players[pl as usize].mo;
                if self.obj.valid(b) && (S_PLAYER_CHASE_1..S_PLAYER_CHASE_1 + 4).contains(&self.obj[b].state) {
                    self.set_state(b, S_PLAYER);
                }
            }
            self.obj[m].momx = 0;
            self.obj[m].momy = 0;
        } else {
            self.obj[m].momx = fmul(q.momx, 0xE800);
            self.obj[m].momy = fmul(q.momy, 0xE800);
        }
    }
    fn z_movement(&mut self, m: Id) {
        let mut o = self.obj[m];
        if o.player >= 0 && o.z < o.floorz {
            let p = &mut self.players[o.player as usize];
            p.viewheight = p.viewheight.wrapping_sub(o.floorz.wrapping_sub(o.z));
            p.deltaview = (41 * U).wrapping_sub(p.viewheight) >> 3;
        }
        o.z = o.z.wrapping_add(o.momz);
        if o.flags & MF_FLOATS != 0 && o.target != NIL && o.flags & (MF_CHARGING | MF_ADJUSTING_HEIGHT) == 0 {
            let t = &self.obj[o.target];
            let dist = approx_dist(o.x.wrapping_sub(t.x), o.y.wrapping_sub(t.y));
            let gap = t.z.wrapping_add(o.height >> 1).wrapping_sub(o.z);
            if gap < 0 && dist < gap.wrapping_mul(3).wrapping_neg() {
                o.z = o.z.wrapping_sub(4 * U);
            } else if gap > 0 && dist < gap.wrapping_mul(3) {
                o.z = o.z.wrapping_add(4 * U);
            }
        }
        let late = self.version >= Version::Ultimate;
        if o.z <= o.floorz {
            if late && o.flags & MF_CHARGING != 0 {
                o.momz = o.momz.wrapping_neg();
            }
            if o.momz < 0 {
                if o.player >= 0 && o.momz < -8 * U {
                    self.players[o.player as usize].deltaview = o.momz >> 3;
                    self.sound(Src::Obj(m), SFX_OOF);
                }
                o.momz = 0;
            }
            o.z = o.floorz;
            if !late && o.flags & MF_CHARGING != 0 {
                o.momz = o.momz.wrapping_neg();
            }
            self.obj[m].z = o.z;
            self.obj[m].momz = o.momz;
            if o.flags & MF_MISSILE != 0 && o.flags & MF_NO_CLIPPING == 0 {
                self.explode_missile(m);
                return;
            }
        } else if o.flags & MF_NO_GRAVITY == 0 {
            if o.momz == 0 {
                o.momz = -2 * U;
            } else {
                o.momz = o.momz.wrapping_sub(U);
            }
        }
        let hit = o.z.wrapping_add(o.height) > o.ceilingz;
        if hit {
            if o.momz > 0 {
                o.momz = 0;
            }
            o.z = o.ceilingz.wrapping_sub(o.height);
            if o.flags & MF_CHARGING != 0 {
                o.momz = o.momz.wrapping_neg();
            }
        }
        self.obj[m].z = o.z;
        self.obj[m].momz = o.momz;
        if hit && o.flags & MF_MISSILE != 0 && o.flags & MF_NO_CLIPPING == 0 {
            self.explode_missile(m);
        }
    }
    fn shorten(&mut self, m: Id, mask: i32) {
        let d = self.draw() & mask;
        let o = &mut self.obj[m];
        o.tics = (o.tics - d).max(1);
    }
    /// §6.1
    pub fn explode_missile(&mut self, m: Id) {
        let o = &mut self.obj[m];
        o.momx = 0;
        o.momy = 0;
        o.momz = 0;
        let inf = self.info[o.typ as usize];
        self.set_state(m, inf.death);
        self.shorten(m, 3);
        self.obj[m].flags &= !MF_MISSILE;
        if inf.deathsound != 0 {
            self.sound(Src::Obj(m), inf.deathsound);
        }
    }
    fn launch_check(&mut self, m: Id) {
        self.shorten(m, 3);
        let o = &mut self.obj[m];
        o.x = o.x.wrapping_add(o.momx >> 1);
        o.y = o.y.wrapping_add(o.momy >> 1);
        o.z = o.z.wrapping_add(o.momz >> 1);
        let (x, y) = (o.x, o.y);
        if !self.try_move(m, x, y) {
            self.explode_missile(m);
        }
    }
    /// A monster's missile (§6.2). `to` may be NIL: then the target counts as an object at 0, 0, 0.
    pub fn monster_missile(&mut self, from: Id, to: Id, typ: i32) -> Id {
        let s = self.obj[from];
        let th = self.spawn(s.x, s.y, s.z.wrapping_add(32 * U), typ);
        let inf = self.info[typ as usize];
        if inf.seesound != 0 {
            self.sound(Src::Obj(th), inf.seesound);
        }
        let (tx, ty, tz, tf) = if to == NIL { (0, 0, 0, 0) } else { let t = &self.obj[to]; (t.x, t.y, t.z, t.flags) };
        self.obj[th].target = from;
        let mut an = point_to_angle(s.x, s.y, tx, ty);
        if tf & MF_SHADOWED != 0 {
            an = an.wrapping_add(self.spread(20) as u32);
        }
        let dist = idiv(approx_dist(tx.wrapping_sub(s.x), ty.wrapping_sub(s.y)), inf.speed).max(1);
        let o = &mut self.obj[th];
        o.angle = an;
        o.momx = fmul(inf.speed, cosine(an));
        o.momy = fmul(inf.speed, sine(an));
        o.momz = tz.wrapping_sub(s.z).wrapping_div(dist);
        self.launch_check(th);
        th
    }
    pub fn player_missile(&mut self, from: Id, typ: i32) {
        let s = self.obj[from];
        let mut an = s.angle;
        let mut slope = self.aim(from, an, 1024 * U);
        if self.tm.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            slope = self.aim(from, an, 1024 * U);
            if self.tm.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim(from, an, 1024 * U);
                if self.tm.linetarget == NIL {
                    an = s.angle;
                    slope = 0;
                }
            }
        }
        let th = self.spawn(s.x, s.y, s.z.wrapping_add(32 * U), typ);
        let inf = self.info[typ as usize];
        if inf.seesound != 0 {
            self.sound(Src::Obj(th), inf.seesound);
        }
        let o = &mut self.obj[th];
        o.target = from;
        o.angle = an;
        o.momx = fmul(inf.speed, cosine(an));
        o.momy = fmul(inf.speed, sine(an));
        o.momz = fmul(inf.speed, slope);
        self.launch_check(th);
    }
    pub fn puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z.wrapping_add(self.spread(10));
        let m = self.spawn(x, y, z, MT_BULLET_PUFF);
        self.obj[m].momz = U;
        self.shorten(m, 3);
        if self.tm.attackrange == 64 * U {
            self.set_state(m, S_BULLET_PUFF_3);
        }
    }
    pub fn blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z.wrapping_add(self.spread(10));
        let m = self.spawn(x, y, z, MT_BLOOD);
        self.obj[m].momz = 2 * U;
        self.shorten(m, 3);
        if (9..=12).contains(&damage) {
            self.set_state(m, S_BLOOD_2);
        } else if damage < 9 {
            self.set_state(m, S_BLOOD_3);
        }
    }
    pub fn smoke_shorten(&mut self, m: Id, mask: i32) {
        self.shorten(m, mask)
    }

    // ---- §7 players' bodies ----
    pub fn spawn_player(&mut self, t: MapThing) {
        let i = t.typ as usize - 1;
        if !self.ingame[i] {
            return;
        }
        if self.players[i].life == 2 {
            self.player_reborn(i);
        }
        let m = self.spawn((t.x as i32) << 16, (t.y as i32) << 16, ONFLOOR, MT_PLAYER);
        let o = &mut self.obj[m];
        if i > 0 {
            o.flags |= (i as u32) << 26;
        }
        o.angle = thing_angle(t.angle);
        o.player = i as i32;
        o.health = self.players[i].health;
        let p = &mut self.players[i];
        p.mo = m;
        p.life = 0;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = 41 * U;
        self.setup_psprites(i);
        if self.deathmatch != 0 {
            self.players[i].keys = [true; 6];
        }
        if i == self.localplayer {
            self.st_start();
            self.hu_start();
        }
    }
    pub fn player_reborn(&mut self, i: usize) {
        let old = &self.players[i];
        let mut p = Player { frags: old.frags, kills: old.kills, items: old.items, secrets: old.secrets, mo: old.mo, ..Default::default() };
        p.attackdown = true;
        p.usedown = true;
        p.health = 100;
        p.weapon = 1;
        p.pending = 1;
        p.owned[0] = true;
        p.owned[1] = true;
        p.ammo[0] = 50;
        p.maxammo = [200, 50, 300, 50];
        self.players[i] = p;
    }
    /// §7.2, testing a start.
    fn spot_free(&mut self, p: usize, t: MapThing) -> bool {
        let (x, y) = ((t.x as i32) << 16, (t.y as i32) << 16);
        if !self.obj.valid(self.players[p].mo) {
            for i in 0..p {
                if self.ingame[i] && self.obj.valid(self.players[i].mo) {
                    let o = &self.obj[self.players[i].mo];
                    if o.x == x && o.y == y {
                        return false;
                    }
                }
            }
            return true;
        }
        let old = self.players[p].mo;
        if !self.check_position(old, x, y) {
            return false;
        }
        if self.bodyque.len() < 32 {
            self.bodyque.push(old);
        } else {
            let s = (self.bodyqueslot % 32) as usize;
            let o = self.bodyque[s];
            self.remove(o);
            self.bodyque[s] = old;
        }
        self.bodyqueslot += 1;
        let (sx, sy) = match (t.angle as i32 / 45).rem_euclid(8) {
            0 => (1310700, 500),
            1 => (926460, 927160),
            2 => (-500, 1310700),
            3 => (-927160, 926460),
            4 => (500, 876761216),
            5 => (1311720, -1309700),
            6 => (500, 500),
            _ => (927160, 1311720),
        };
        let f = self.sectors[self.sector_at(x, y)].floor;
        let fog = self.spawn(x.wrapping_add(sx), y.wrapping_add(sy), f, MT_TELEPORT_FOG);
        if self.players[self.localplayer].viewz != 1 {
            self.sound(Src::Obj(fog), SFX_TELEPT);
        }
        true
    }
    pub fn deathmatch_spawn(&mut self, p: usize) {
        let n = self.dmstarts.len();
        if n < 4 {
            fatal(format!("only {n} deathmatch spots, 4 required"));
        }
        for _ in 0..20 {
            let i = self.draw() as usize % n;
            let mut t = self.dmstarts[i];
            if self.spot_free(p, t) {
                t.typ = p as i16 + 1;
                self.spawn_player(t);
                return;
            }
        }
        let t = self.playerstarts[p];
        if t.typ >= 1 && t.typ <= 4 {
            self.spawn_player(t);
        } else if !self.obj.valid(self.players[p].mo) {
            fatal("no place for a player in this deathmatch level");
        }
    }
    /// Rebirth in a network game (§7.2).
    pub fn net_reborn(&mut self, p: usize) {
        let old = self.players[p].mo;
        if self.obj.valid(old) {
            self.obj[old].player = -1;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn(p);
            return;
        }
        let own = self.playerstarts[p];
        let mine = |mut t: MapThing| { t.typ = p as i16 + 1; t };
        if self.spot_free(p, own) {
            self.spawn_player(mine(own));
            return;
        }
        for i in 0..4 {
            let t = self.playerstarts[i];
            if self.spot_free(p, t) {
                self.spawn_player(mine(t));
                return;
            }
        }
        self.spawn_player(mine(own));
    }

    // ---- §8 coming back ----
    fn nightmare_respawn(&mut self, m: Id) {
        let o = self.obj[m];
        let t = o.spawn;
        let (x, y) = ((t.x as i32) << 16, (t.y as i32) << 16);
        if !self.check_position(m, x, y) {
            return;
        }
        let f = self.sectors[o.sector as usize].floor;
        let fog = self.spawn(o.x, o.y, f, MT_TELEPORT_FOG);
        self.sound(Src::Obj(fog), SFX_TELEPT);
        let f = self.sectors[self.sector_at(x, y)].floor;
        let fog = self.spawn(x, y, f, MT_TELEPORT_FOG);
        self.sound(Src::Obj(fog), SFX_TELEPT);
        let z = if self.info[o.typ as usize].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILING } else { ONFLOOR };
        let n = self.spawn(x, y, z, o.typ);
        let q = &mut self.obj[n];
        q.spawn = t;
        q.angle = thing_angle(t.angle);
        if t.options & 8 != 0 {
            q.flags |= MF_AMBUSH;
        }
        q.reaction = 18;
        self.remove(m);
    }
    pub fn respawn_items(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(t, time)) = self.respawnque.front() else { return };
        if self.leveltime.wrapping_sub(time) < 30 * 35 {
            return;
        }
        let (x, y) = ((t.x as i32) << 16, (t.y as i32) << 16);
        let f = self.sectors[self.sector_at(x, y)].floor;
        let fog = self.spawn(x, y, f, MT_ITEM_FOG);
        self.sound(Src::Obj(fog), SFX_ITMBK);
        let Some(ty) = self.info.iter().position(|i| i.doomednum == t.typ as i32) else {
            fatal(format!("item to come back with unknown number {}", t.typ))
        };
        let z = if self.info[ty].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILING } else { ONFLOOR };
        let m = self.spawn(x, y, z, ty as i32);
        self.obj[m].spawn = t;
        self.obj[m].angle = thing_angle(t.angle);
        self.respawnque.pop_front();
    }
}
