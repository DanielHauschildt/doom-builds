//! Objects: states, creation, physics, starts (chapter 04).
use super::map::i16le;
use super::*;

const GRAVITY: i32 = FU;
const MAXMOVE: i32 = 30 * FU;
const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xE800;

impl Game {
    pub fn mobj_by_doomednum(&self, n: i32) -> Option<usize> {
        self.info.iter().position(|i| i.doomednum == n)
    }

    /// Enters a state. Returns false if the object was removed.
    pub fn set_state(&mut self, m: usize, state: usize) -> bool {
        if self.mo[m].flags & MF_SURRENDERED != 0 {
            return true; // it stays in its pain state until the level ends
        }
        let mut s = state;
        let mut count = 0;
        loop {
            if s == 0 {
                self.mo[m].state = 0;
                self.remove_mobj(m);
                return false;
            }
            let d = self.pat.states[s];
            let o = &mut self.mo[m];
            o.state = s;
            o.tics = d.tics;
            o.sprite = d.sprite as i32;
            o.frame = d.frame;
            if d.act != Act::None {
                self.mobj_action(m, d.act);
            }
            if self.mo[m].tics != 0 {
                return !self.mo[m].removed;
            }
            s = d.next as usize;
            count += 1;
            if count > 1_000_000 {
                fatal("P_SetMobjState: Infinite state cycle detected!");
            }
        }
    }

    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, ty: usize) -> usize {
        let i = self.info[ty];
        let reaction = if self.skill != 4 { i.reaction } else { 0 };
        let lastlook = self.rnd() % 4;
        let s = self.pat.states[i.spawn as usize];
        let m = self.mo.len();
        self.mo.push(Mobj {
            x, y, ty,
            radius: i.radius, height: i.height, flags: i.flags, health: i.health, reactiontime: reaction, lastlook,
            state: i.spawn as usize, tics: s.tics, sprite: s.sprite as i32, frame: s.frame,
            player: -1, target: NONE, tracer: NONE, snext: NONE, sprev: NONE, bnext: NONE, bprev: NONE,
            ..Default::default()
        });
        self.set_thing_position(m);
        let sec = &self.sectors[self.mo[m].sector];
        let o = &mut self.mo[m];
        o.floorz = sec.floor;
        o.ceilingz = sec.ceil;
        o.z = if z == ONFLOORZ { o.floorz } else if z == ONCEILINGZ { o.ceilingz - i.height } else { z };
        self.thinkers.push(Thinker::Mobj(m));
        m
    }

    pub fn remove_mobj(&mut self, m: usize) {
        if self.mo[m].removed {
            return;
        }
        let o = &self.mo[m];
        if o.flags & MF_SPECIAL != 0 && o.flags & MF_DROPPED == 0 && o.ty != mt::INVULNERABILITY && o.ty != mt::PARTIAL_INVISIBILITY {
            let e = (o.spawn, self.leveltime);
            if self.itemque.len() >= 127 {
                self.itemque.pop_front();
            }
            self.itemque.push_back(e);
        }
        self.unset_thing_position(m);
        self.stop_sound(sound::Org::Mobj(m));
        self.mo[m].removed = true;
    }

    /// Shortens the first duration by a draw.
    pub fn shorten(&mut self, m: usize, mask: i32) {
        let r = self.rnd() & mask;
        let o = &mut self.mo[m];
        o.tics -= r;
        if o.tics < 1 {
            o.tics = 1;
        }
    }

    pub fn explode_missile(&mut self, m: usize) {
        self.paint_explosion(m);
        let o = &mut self.mo[m];
        o.momx = 0;
        o.momy = 0;
        o.momz = 0;
        let ty = o.ty;
        self.set_state(m, self.info[ty].death as usize);
        self.shorten(m, 3);
        self.mo[m].flags &= !MF_MISSILE;
        let s = self.info[ty].deathsound;
        if s != 0 {
            self.sound(sound::Org::Mobj(m), s as i32);
        }
    }

    fn xy_movement(&mut self, m: usize) {
        let (momx, momy) = (self.mo[m].momx, self.mo[m].momy);
        if momx == 0 && momy == 0 {
            if self.mo[m].flags & MF_SKULLFLY != 0 {
                let o = &mut self.mo[m];
                o.flags &= !MF_SKULLFLY;
                o.momx = 0;
                o.momy = 0;
                o.momz = 0;
                let s = self.info[o.ty].spawn as usize;
                self.set_state(m, s);
            }
            return;
        }
        let player = self.mo[m].player;
        let mut xm = momx.clamp(-MAXMOVE, MAXMOVE);
        let mut ym = momy.clamp(-MAXMOVE, MAXMOVE);
        self.mo[m].momx = xm;
        self.mo[m].momy = ym;
        let half = MAXMOVE / 2;
        loop {
            let (px, py);
            if xm > half || ym > half || (player >= 0 && (xm < -half || ym < -half)) {
                px = self.mo[m].x + xm / 2;
                py = self.mo[m].y + ym / 2;
                xm >>= 1;
                ym >>= 1;
            } else {
                px = self.mo[m].x + xm;
                py = self.mo[m].y + ym;
                xm = 0;
                ym = 0;
            }
            if !self.try_move(m, px, py) {
                if player >= 0 {
                    self.slide_move(m);
                } else if self.mo[m].flags & MF_MISSILE != 0 {
                    let cl = self.tm.ceilingline;
                    if cl != NONE && self.lines[cl].back != NONE && self.sectors[self.lines[cl].back].ceilpic == self.res.skyflat {
                        self.remove_mobj(m);
                        return;
                    }
                    self.explode_missile(m);
                } else {
                    self.mo[m].momx = 0;
                    self.mo[m].momy = 0;
                }
            }
            if xm == 0 && ym == 0 {
                break;
            }
        }
        if player >= 0 && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            self.mo[m].momx = 0;
            self.mo[m].momy = 0;
            return;
        }
        let o = &self.mo[m];
        if o.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || o.z > o.floorz {
            return;
        }
        if o.flags & MF_CORPSE != 0
            && (o.momx > FU / 4 || o.momx < -FU / 4 || o.momy > FU / 4 || o.momy < -FU / 4)
            && o.floorz != self.sectors[o.sector].floor
        {
            return;
        }
        let still = player < 0 || {
            let c = &self.players[player as usize].cmd;
            c.forward == 0 && c.side == 0
        };
        if o.momx > -STOPSPEED && o.momx < STOPSPEED && o.momy > -STOPSPEED && o.momy < STOPSPEED && still {
            if player >= 0 {
                let b = self.players[player as usize].mo;
                if b != NONE && (st::PLAYER_CHASE_1..st::PLAYER_CHASE_1 + 4).contains(&self.mo[b].state) {
                    self.set_state(b, st::PLAYER);
                }
            }
            self.mo[m].momx = 0;
            self.mo[m].momy = 0;
        } else {
            let o = &mut self.mo[m];
            o.momx = fmul(o.momx, FRICTION);
            o.momy = fmul(o.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, m: usize) {
        let pl = self.mo[m].player;
        if pl >= 0 && self.mo[m].z < self.mo[m].floorz {
            let d = self.mo[m].floorz - self.mo[m].z;
            let p = &mut self.players[pl as usize];
            p.viewheight -= d;
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        self.mo[m].z += self.mo[m].momz;
        let o = &self.mo[m];
        if o.flags & MF_FLOAT != 0 && o.target != NONE && o.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let t = &self.mo[o.target];
            let dist = approx_dist(o.x - t.x, o.y - t.y);
            let delta = t.z + (o.height >> 1) - o.z;
            if delta < 0 && dist < -(delta * 3) {
                self.mo[m].z -= 4 * FU;
            } else if delta > 0 && dist < delta * 3 {
                self.mo[m].z += 4 * FU;
            }
        }
        let ultimate = self.version >= Version::Ultimate;
        let o = &mut self.mo[m];
        if o.z <= o.floorz {
            if ultimate && o.flags & MF_SKULLFLY != 0 {
                o.momz = -o.momz;
            }
            if o.momz < 0 {
                if pl >= 0 && o.momz < -GRAVITY * 8 {
                    self.players[pl as usize].deltaviewheight = o.momz >> 3;
                    self.sound(sound::Org::Mobj(m), sfx::OOF);
                }
                self.mo[m].momz = 0;
            }
            let o = &mut self.mo[m];
            o.z = o.floorz;
            if !ultimate && o.flags & MF_SKULLFLY != 0 {
                o.momz = -o.momz;
            }
            if o.flags & MF_MISSILE != 0 && o.flags & MF_NOCLIP == 0 {
                self.explode_missile(m);
                return;
            }
        } else if o.flags & MF_NOGRAVITY == 0 {
            if o.momz == 0 {
                o.momz = -GRAVITY * 2;
            } else {
                o.momz -= GRAVITY;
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
                self.explode_missile(m);
            }
        }
    }

    /// An object's turn (§4).
    pub fn mobj_turn(&mut self, m: usize) {
        let o = &self.mo[m];
        if o.momx != 0 || o.momy != 0 || o.flags & MF_SKULLFLY != 0 {
            self.xy_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        self.paint_flight(m);
        let o = &self.mo[m];
        if o.z != o.floorz || o.momz != 0 {
            self.z_movement(m);
            if self.mo[m].removed {
                return;
            }
        }
        if self.mo[m].tics != -1 {
            self.mo[m].tics -= 1;
            if self.mo[m].tics == 0 {
                let n = self.pat.states[self.mo[m].state].next as usize;
                self.set_state(m, n);
            }
        } else {
            let o = &mut self.mo[m];
            if o.flags & MF_COUNTKILL == 0 || o.flags & MF_SURRENDERED != 0 || !self.respawnmonsters {
                return;
            }
            o.movecount += 1;
            if o.movecount < 12 * 35 || self.leveltime & 31 != 0 || self.rnd() > 4 {
                return;
            }
            self.nightmare_respawn(m);
        }
    }

    fn nightmare_respawn(&mut self, m: usize) {
        let s = self.mo[m].spawn;
        let (x, y) = ((s[0] as i32) << 16, (s[1] as i32) << 16);
        if !self.check_position(m, x, y) {
            return;
        }
        let o = &self.mo[m];
        let (ox, oy, ofl, ty) = (o.x, o.y, self.sectors[o.sector].floor, o.ty);
        let f = self.spawn_mobj(ox, oy, ofl, mt::TELEPORT_FOG);
        self.sound(sound::Org::Mobj(f), sfx::TELEPT);
        let fl = self.sectors[self.sector_at(x, y)].floor;
        let f = self.spawn_mobj(x, y, fl, mt::TELEPORT_FOG);
        self.sound(sound::Org::Mobj(f), sfx::TELEPT);
        let z = if self.info[ty].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ty);
        let o = &mut self.mo[n];
        o.spawn = s;
        o.angle = thing_angle(s[2]);
        if s[4] & 8 != 0 {
            o.flags |= MF_AMBUSH;
        }
        o.reactiontime = 18;
        self.remove_mobj(m);
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(s, time)) = self.itemque.front() else { return };
        if self.leveltime - time < 30 * 35 {
            return;
        }
        let (x, y) = ((s[0] as i32) << 16, (s[1] as i32) << 16);
        let fl = self.sectors[self.sector_at(x, y)].floor;
        let f = self.spawn_mobj(x, y, fl, mt::ITEM_FOG);
        self.sound(sound::Org::Mobj(f), sfx::ITMBK);
        let ty = self.mobj_by_doomednum(s[3] as i32).unwrap_or_else(|| fatal("P_RespawnSpecials: Failed to find mobj type"));
        let z = if self.info[ty].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ty);
        self.mo[n].spawn = s;
        self.mo[n].angle = thing_angle(s[2]);
        self.itemque.pop_front();
    }

    // ---- puffs, blood, missiles (§6) ----

    pub fn spawn_puff(&mut self, x: i32, y: i32, z: i32) -> usize {
        let z = z + (self.subrnd() << 10);
        let m = self.spawn_mobj(x, y, z, mt::BULLET_PUFF);
        self.mo[m].momz = FU;
        self.shorten(m, 3);
        if self.attackrange == 64 * FU {
            self.set_state(m, st::BULLET_PUFF_3);
        }
        m
    }
    pub fn spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) -> usize {
        let z = z + (self.subrnd() << 10);
        let m = self.spawn_mobj(x, y, z, mt::BLOOD);
        self.mo[m].momz = 2 * FU;
        self.shorten(m, 3);
        if (9..=12).contains(&damage) {
            self.set_state(m, st::BLOOD_2);
        } else if damage < 9 {
            self.set_state(m, st::BLOOD_3);
        }
        m
    }
    fn check_missile_spawn(&mut self, m: usize) {
        self.shorten(m, 3);
        let o = &mut self.mo[m];
        o.x += o.momx >> 1;
        o.y += o.momy >> 1;
        o.z += o.momz >> 1;
        let (x, y) = (o.x, o.y);
        if !self.try_move(m, x, y) {
            self.explode_missile(m);
        }
    }
    /// Position, flags and so on of the target; a missing one stands unshadowed at 0, 0, 0.
    pub fn target_or_origin(&self, t: usize) -> Mobj {
        if t == NONE { Mobj::default() } else { self.mo[t].clone() }
    }
    pub fn spawn_missile(&mut self, src: usize, dest: usize, ty: usize) -> usize {
        let (sx, sy, sz) = (self.mo[src].x, self.mo[src].y, self.mo[src].z);
        let m = self.spawn_mobj(sx, sy, sz + 32 * FU, ty);
        let snd = self.info[ty].seesound;
        if snd != 0 {
            self.sound(sound::Org::Mobj(m), snd as i32);
        }
        self.mo[m].target = src;
        let d = self.target_or_origin(dest);
        let mut an = angle_to(sx, sy, d.x, d.y);
        if d.flags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.subrnd() << 20) as u32);
        }
        let speed = self.info[ty].speed;
        let dist = (approx_dist(d.x - sx, d.y - sy) / speed).max(1);
        let o = &mut self.mo[m];
        o.angle = an;
        o.momx = fmul(speed, cos(an));
        o.momy = fmul(speed, sin(an));
        o.momz = (d.z - sz) / dist;
        self.check_missile_spawn(m);
        m
    }
    pub fn spawn_player_missile(&mut self, src: usize, ty: usize) {
        let mut an = self.mo[src].angle;
        let mut slope = self.aim_line_attack(src, an, 16 * 64 * FU);
        if self.linetarget == NONE {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(src, an, 16 * 64 * FU);
            if self.linetarget == NONE {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(src, an, 16 * 64 * FU);
            }
            if self.linetarget == NONE {
                an = self.mo[src].angle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mo[src].x, self.mo[src].y, self.mo[src].z + 32 * FU);
        let m = self.spawn_mobj(x, y, z, ty);
        let snd = self.info[ty].seesound;
        if snd != 0 {
            self.sound(sound::Org::Mobj(m), snd as i32);
        }
        let speed = self.info[ty].speed;
        let o = &mut self.mo[m];
        o.target = src;
        o.angle = an;
        o.momx = fmul(speed, cos(an));
        o.momy = fmul(speed, sin(an));
        o.momz = fmul(speed, slope);
        self.check_missile_spawn(m);
    }

    // ---- things of the map (§5) ----

    pub fn load_things(&mut self, d: &[u8]) {
        for c in d.chunks_exact(10) {
            let t = [i16le(c, 0), i16le(c, 2), i16le(c, 4), i16le(c, 6), i16le(c, 8)];
            if !self.doom2() && matches!(t[3], 64..=69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.spawn_map_thing(t);
        }
    }

    fn spawn_map_thing(&mut self, t: [i16; 5]) {
        if t[3] == 11 {
            if self.dmstarts.len() < 10 {
                self.dmstarts.push(t);
            }
            return;
        }
        if t[3] <= 0 {
            return;
        }
        if t[3] <= 4 {
            self.playerstarts[t[3] as usize - 1] = t;
            if self.deathmatch == 0 {
                self.spawn_player(t);
            }
            return;
        }
        if !self.netgame && t[4] & 16 != 0 {
            return;
        }
        let bit: i32 = match self.skill {
            0 => 1,
            4 => 4,
            s => 1i32.wrapping_shl((s - 1) as u32),
        };
        if t[4] as i32 & bit == 0 {
            return;
        }
        let ty = self
            .mobj_by_doomednum(t[3] as i32)
            .unwrap_or_else(|| fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", t[3], t[0], t[1])));
        let f = self.info[ty].flags;
        if self.deathmatch != 0 && f & MF_NOTDMATCH != 0 {
            return;
        }
        if self.opt.nomonsters && (ty == mt::LOST_SOUL || f & MF_COUNTKILL != 0) {
            return;
        }
        let z = if f & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let m = self.spawn_mobj((t[0] as i32) << 16, (t[1] as i32) << 16, z, ty);
        self.mo[m].spawn = t;
        if self.mo[m].tics > 0 {
            let r = self.rnd();
            self.mo[m].tics = 1 + r % self.mo[m].tics;
        }
        if f & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if f & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        self.mo[m].angle = thing_angle(t[2]);
        if t[4] & 8 != 0 {
            self.mo[m].flags |= MF_AMBUSH;
        }
    }

    // ---- players' bodies (§7) ----

    pub fn spawn_player(&mut self, t: [i16; 5]) {
        let n = t[3] as usize - 1;
        if !self.playeringame[n] {
            return;
        }
        if self.players[n].life == Life::Reborn {
            self.player_reborn(n);
        }
        let m = self.spawn_mobj((t[0] as i32) << 16, (t[1] as i32) << 16, ONFLOORZ, mt::PLAYER);
        self.mo[m].flags |= (n as u32) << MF_TRANSSHIFT;
        self.mo[m].angle = thing_angle(t[2]);
        self.mo[m].player = n as i32;
        self.mo[m].health = self.players[n].health;
        let p = &mut self.players[n];
        p.mo = m;
        p.life = Life::Alive;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(n);
        if self.deathmatch != 0 {
            self.players[n].cards = [true; 6];
        }
        if n == self.consoleplayer {
            self.ev.body_created += 1;
        }
        self.ev.teleported[n] += 1;
    }

    /// Starting values (§7.4, and §3.1 of the variant).
    pub fn player_reborn(&mut self, n: usize) {
        let o = &self.players[n];
        let mut p = Player { frags: o.frags, kills: o.kills, items: o.items, secrets: o.secrets, mo: o.mo, ..Default::default() };
        p.usedown = true;
        p.attackdown = true;
        p.life = Life::Alive;
        p.health = 100;
        p.ready = WP_PISTOL;
        p.pending = WP_PISTOL;
        p.owned[WP_FIST] = true;
        p.owned[WP_PISTOL] = true;
        p.owned[WP_BFG] = self.edition != Edition::Shareware;
        p.maxammo = [200, 50, 300, 50];
        p.ammo[0] = 200;
        self.players[n] = p;
    }

    /// Is this start free for the player? If so, the old body joins the queue and fog appears.
    fn check_spot(&mut self, n: usize, t: [i16; 5]) -> bool {
        let (x, y) = ((t[0] as i32) << 16, (t[1] as i32) << 16);
        let b = self.players[n].mo;
        if b == NONE {
            return !(0..n).any(|i| {
                let m = self.players[i].mo;
                self.playeringame[i] && m != NONE && self.mo[m].x == x && self.mo[m].y == y
            });
        }
        if !self.check_position(b, x, y) {
            return false;
        }
        if self.bodyque.len() >= 32 {
            let old = self.bodyque.remove(0);
            self.remove_mobj(old);
        }
        self.bodyque.push(b);
        const SHIFT: [(i32, i32); 8] = [
            (1310700, 500), (926460, 927160), (-500, 1310700), (-927160, 926460),
            (500, 876761216), (1311720, -1309700), (500, 500), (927160, 1311720),
        ];
        let s = SHIFT[((t[2] as i32 / 45) & 7) as usize];
        let fl = self.sectors[self.sector_at(x, y)].floor;
        let f = self.spawn_mobj(x + s.0, y + s.1, fl, mt::TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.sound(sound::Org::Mobj(f), sfx::TELEPT);
        }
        true
    }

    pub fn deathmatch_spawn(&mut self, n: usize) {
        let c = self.dmstarts.len();
        if c < 4 {
            fatal(&format!("Only {c} deathmatch spots, 4 required"));
        }
        for _ in 0..20 {
            let i = self.rnd() as usize % c;
            let mut t = self.dmstarts[i];
            if self.check_spot(n, t) {
                t[3] = n as i16 + 1;
                self.spawn_player(t);
                return;
            }
        }
        let t = self.playerstarts[n];
        if t[3] > 0 {
            self.spawn_player(t);
        } else if self.players[n].mo == NONE {
            fatal("No start for a player");
        }
    }

    /// Reborn in a network game (§7.2).
    pub fn reborn_netgame(&mut self, n: usize) {
        let b = self.players[n].mo;
        if b != NONE {
            self.mo[b].player = -1;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn(n);
            return;
        }
        let own = self.playerstarts[n];
        let mut spot = own;
        if !self.check_spot(n, own) {
            for i in 0..4 {
                let t = self.playerstarts[i];
                if self.check_spot(n, t) {
                    spot = t;
                    break;
                }
            }
        }
        spot[3] = n as i16 + 1;
        self.spawn_player(spot);
    }
}

pub fn thing_angle(a: i16) -> u32 {
    ((a as i32 / 45) as u32).wrapping_mul(ANG45)
}
