//! Objects (chapter 04)
use crate::data::*;
use crate::fatal;
use crate::game::*;

pub const ONFLOOR: i32 = i32::MIN;
pub const ONCEILING: i32 = i32::MAX;
pub const T_SKULL: usize = 18;
pub const T_ROCKET: usize = 33;
pub const T_PUFF: usize = 37;
pub const T_BLOOD: usize = 38;
pub const T_TFOG: usize = 39;
pub const T_IFOG: usize = 40;
pub const T_TELEPORTMAN: i32 = 41;
pub const T_EXTRABFG: usize = 42;

impl Game {
    pub fn info(&self, m: usize) -> &ThingType {
        &self.d.things[self.mobjs[m].typ as usize]
    }
    /// The object enters a state (§2). False if it was removed.
    pub fn set_state(&mut self, m: usize, st: i32) -> bool {
        let mut st = st;
        let mut n = 0;
        loop {
            if st == 0 {
                self.mobjs[m].state = 0;
                self.remove_mobj(m);
                return false;
            }
            let s = &self.d.states[st as usize];
            let (act, next) = (s.act, s.next);
            let mo = &mut self.mobjs[m];
            mo.state = st;
            mo.tics = s.tics;
            mo.sprite = s.sprite;
            mo.frame = s.frame;
            if act != Act::None {
                self.mobj_action(m, act);
            }
            st = next;
            if self.mobjs[m].tics != 0 {
                return true;
            }
            n += 1;
            if n > 1_000_000 {
                fatal("P_SetMobjState: endless chain of states");
            }
        }
    }

    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, typ: usize) -> usize {
        let info = &self.d.things[typ];
        let (radius, height, flags, health) = (info.radius, info.height, info.flags, info.health);
        let reaction = if self.skill != 4 { info.reaction } else { 0 };
        let st = info.spawnstate;
        let lastlook = self.rnd() % 4;
        let s = &self.d.states[st as usize];
        let m = self.mobjs.len();
        self.mobjs.push(Mobj {
            removed: false,
            typ: typ as i32,
            x,
            y,
            z: 0,
            angle: 0,
            momx: 0,
            momy: 0,
            momz: 0,
            floorz: 0,
            ceilingz: 0,
            radius,
            height,
            health,
            state: st,
            tics: s.tics,
            sprite: s.sprite,
            frame: s.frame,
            flags,
            movedir: 0,
            movecount: 0,
            reaction,
            threshold: 0,
            lastlook,
            target: NONE,
            tracer: NONE,
            player: NONE,
            spawnpoint: MapThing::default(),
            snext: NONE,
            sprev: NONE,
            bnext: NONE,
            bprev: NONE,
            subsector: 0,
            sector: 0,
        });
        self.set_position(m);
        let sec = &self.l.sectors[self.mobjs[m].sector];
        let (f, c) = (sec.floor, sec.ceil);
        let mo = &mut self.mobjs[m];
        mo.floorz = f;
        mo.ceilingz = c;
        mo.z = match z {
            ONFLOOR => f,
            ONCEILING => c.wrapping_sub(height),
            z => z,
        };
        self.thinkers.push(Thinker::Obj(m));
        m
    }

    pub fn remove_mobj(&mut self, m: usize) {
        if self.mobjs[m].removed {
            return;
        }
        let mo = &self.mobjs[m];
        if mo.flags & MF_SPECIAL != 0 && mo.flags & MF_DROPPED == 0 && mo.typ != 56 && mo.typ != 58 {
            self.itemque.push_back((mo.spawnpoint, self.leveltime));
            if self.itemque.len() > 127 {
                self.itemque.pop_front();
            }
        }
        self.unset_position(m);
        self.snd.stop(Org::Mobj(m as i32));
        self.mobjs[m].removed = true;
    }

    // ------------------------------------------------------------ turn (§4)
    pub fn mobj_thinker(&mut self, m: usize) {
        let mo = &self.mobjs[m];
        if mo.momx != 0 || mo.momy != 0 || mo.flags & MF_SKULLFLY != 0 {
            self.xy_movement(m);
            if self.mobjs[m].removed {
                return;
            }
        }
        let mo = &self.mobjs[m];
        if mo.z != mo.floorz || mo.momz != 0 {
            self.z_movement(m);
            if self.mobjs[m].removed {
                return;
            }
        }
        let mo = &mut self.mobjs[m];
        if mo.tics != -1 {
            mo.tics -= 1;
            if mo.tics == 0 {
                let n = self.d.states[mo.state as usize].next;
                self.set_state(m, n);
            }
        } else {
            if mo.flags & MF_COUNTKILL == 0 || !self.respawnmonsters {
                return;
            }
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

    fn xy_movement(&mut self, m: usize) {
        let mo = &mut self.mobjs[m];
        if mo.momx == 0 && mo.momy == 0 {
            if mo.flags & MF_SKULLFLY != 0 {
                mo.flags &= !MF_SKULLFLY;
                mo.momz = 0;
                let st = self.info(m).spawnstate;
                self.set_state(m, st);
            }
            return;
        }
        let player = mo.player;
        const MM: i32 = 30 * FU;
        mo.momx = mo.momx.clamp(-MM, MM);
        mo.momy = mo.momy.clamp(-MM, MM);
        let (mut xm, mut ym) = (mo.momx, mo.momy);
        loop {
            let mo = &self.mobjs[m];
            let (px, py);
            if xm > MM / 2 || ym > MM / 2 {
                px = mo.x.wrapping_add(xm / 2);
                py = mo.y.wrapping_add(ym / 2);
                xm >>= 1;
                ym >>= 1;
            } else {
                px = mo.x.wrapping_add(xm);
                py = mo.y.wrapping_add(ym);
                xm = 0;
                ym = 0;
            }
            if !self.try_move(m, px, py) {
                let mo = &self.mobjs[m];
                if mo.player != NONE {
                    self.slide_move(m);
                } else if mo.flags & MF_MISSILE != 0 {
                    if self.ceilingline != NONE {
                        let b = self.l.lines[self.ceilingline as usize].back;
                        if b != NONE && self.l.sectors[b as usize].ceilpic == self.skyflat {
                            self.remove_mobj(m);
                            return;
                        }
                    }
                    self.explode_missile(m);
                } else {
                    let mo = &mut self.mobjs[m];
                    mo.momx = 0;
                    mo.momy = 0;
                }
            }
            if xm == 0 && ym == 0 {
                break;
            }
        }
        let secfloor = self.l.sectors[self.mobjs[m].sector].floor;
        let mo = &mut self.mobjs[m];
        if player != NONE && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            mo.momx = 0;
            mo.momy = 0;
            return;
        }
        if mo.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || mo.z > mo.floorz {
            return;
        }
        let q = FU / 4;
        if mo.flags & MF_CORPSE != 0 && (mo.momx > q || mo.momx < -q || mo.momy > q || mo.momy < -q) && mo.floorz != secfloor {
            return;
        }
        const STOP: i32 = 0x1000;
        let still = player == NONE || {
            let c = &self.players[player as usize].cmd;
            c.forward == 0 && c.side == 0
        };
        if mo.momx > -STOP && mo.momx < STOP && mo.momy > -STOP && mo.momy < STOP && still {
            if player != NONE {
                let body = self.players[player as usize].mo as usize;
                if (150..154).contains(&self.mobjs[body].state) {
                    self.set_state(body, 149);
                }
            }
            let mo = &mut self.mobjs[m];
            mo.momx = 0;
            mo.momy = 0;
        } else {
            mo.momx = fmul(mo.momx, FRICTION);
            mo.momy = fmul(mo.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, m: usize) {
        let mo = &mut self.mobjs[m];
        if mo.player != NONE && mo.z < mo.floorz {
            let p = &mut self.players[mo.player as usize];
            p.viewheight = p.viewheight.wrapping_sub(mo.floorz.wrapping_sub(mo.z));
            p.deltaviewheight = (41 * FU).wrapping_sub(p.viewheight) >> 3;
        }
        mo.z = mo.z.wrapping_add(mo.momz);
        if mo.flags & MF_FLOAT != 0 && mo.target != NONE && mo.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let (x, y, z, h, t) = (mo.x, mo.y, mo.z, mo.height, mo.target as usize);
            let tg = &self.mobjs[t];
            let dist = aprox(x.wrapping_sub(tg.x), y.wrapping_sub(tg.y));
            let delta = tg.z.wrapping_add(h >> 1).wrapping_sub(z);
            let mo = &mut self.mobjs[m];
            if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                mo.z -= 4 * FU;
            } else if delta > 0 && dist < delta.wrapping_mul(3) {
                mo.z += 4 * FU;
            }
        }
        let mo = &mut self.mobjs[m];
        if mo.z <= mo.floorz {
            if self.ultimate && mo.flags & MF_SKULLFLY != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.momz < 0 {
                if mo.player != NONE && mo.momz < -8 * FU {
                    self.players[mo.player as usize].deltaviewheight = mo.momz >> 3;
                    self.sound(Org::Mobj(m as i32), "oof");
                }
                self.mobjs[m].momz = 0;
            }
            let mo = &mut self.mobjs[m];
            mo.z = mo.floorz;
            if !self.ultimate && mo.flags & MF_SKULLFLY != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0 {
                self.explode_missile(m);
                return;
            }
        } else if mo.flags & MF_NOGRAVITY == 0 {
            if mo.momz == 0 {
                mo.momz = -2 * GRAVITY;
            } else {
                mo.momz = mo.momz.wrapping_sub(GRAVITY);
            }
        }
        let mo = &mut self.mobjs[m];
        if mo.z.wrapping_add(mo.height) > mo.ceilingz {
            if mo.momz > 0 {
                mo.momz = 0;
            }
            mo.z = mo.ceilingz.wrapping_sub(mo.height);
            if mo.flags & MF_SKULLFLY != 0 {
                mo.momz = mo.momz.wrapping_neg();
            }
            if mo.flags & MF_MISSILE != 0 && mo.flags & MF_NOCLIP == 0 {
                self.explode_missile(m);
            }
        }
    }

    // ------------------------------------------------------------ placing (§5)
    pub fn map_angle(a: i16) -> u32 {
        ANG45.wrapping_mul((a as i32 / 45) as u32)
    }
    pub fn type_for_ednum(&self, n: i32) -> usize {
        self.d.things.iter().position(|t| t.ednum == n).unwrap_or_else(|| fatal(&format!("P_SpawnMapThing: Unknown type {n}")))
    }
    pub fn spawn_map_thing(&mut self, mt: &MapThing) {
        if mt.typ == 11 {
            if self.dmstarts.len() < 10 {
                self.dmstarts.push(*mt);
            }
            return;
        }
        if mt.typ <= 0 {
            return;
        }
        if mt.typ <= 4 {
            self.playerstarts[mt.typ as usize - 1] = *mt;
            if self.deathmatch == 0 {
                self.spawn_player(mt.typ as usize - 1, mt);
            }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 {
            return;
        }
        let bit: i32 = match self.skill {
            0 => 1,
            4 => 4,
            s if s < 0 => 1 << 30,
            s => 1 << (s - 1),
        };
        if mt.options as i32 & bit == 0 {
            return;
        }
        let t = self.type_for_ednum(mt.typ as i32);
        let fl = self.d.things[t].flags;
        if self.deathmatch != 0 && fl & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (t == T_SKULL || fl & MF_COUNTKILL != 0) {
            return;
        }
        let z = if fl & MF_SPAWNCEILING != 0 { ONCEILING } else { ONFLOOR };
        let m = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, t);
        self.mobjs[m].spawnpoint = *mt;
        if self.mobjs[m].tics > 0 {
            let r = self.rnd();
            let mo = &mut self.mobjs[m];
            mo.tics = 1 + r % mo.tics;
        }
        let mo = &mut self.mobjs[m];
        if mo.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if mo.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        mo.angle = Self::map_angle(mt.angle);
        if mt.options & 8 != 0 {
            mo.flags |= MF_AMBUSH;
        }
    }

    // ------------------------------------------------------------ missiles, puffs, blood (§6)
    pub fn shorten(&mut self, m: usize) {
        let r = self.rnd() & 3;
        let mo = &mut self.mobjs[m];
        mo.tics -= r;
        if mo.tics < 1 {
            mo.tics = 1;
        }
    }
    pub fn explode_missile(&mut self, m: usize) {
        let ds = self.info(m).deathstate;
        let mo = &mut self.mobjs[m];
        mo.momx = 0;
        mo.momy = 0;
        mo.momz = 0;
        self.set_state(m, ds);
        self.shorten(m);
        self.mobjs[m].flags &= !MF_MISSILE;
        let s = self.info(m).deathsound;
        if s != 0 {
            self.start_sound(Org::Mobj(m as i32), s);
        }
    }
    fn check_missile_spawn(&mut self, m: usize) {
        self.shorten(m);
        let mo = &mut self.mobjs[m];
        mo.x = mo.x.wrapping_add(mo.momx >> 1);
        mo.y = mo.y.wrapping_add(mo.momy >> 1);
        mo.z = mo.z.wrapping_add(mo.momz >> 1);
        let (x, y) = (mo.x, mo.y);
        if !self.try_move(m, x, y) {
            self.explode_missile(m);
        }
    }
    /// dest < 0: an unshadowed object at 0, 0, 0
    pub fn spawn_missile(&mut self, src: usize, dest: i32, typ: usize) -> usize {
        let s = &self.mobjs[src];
        let (sx, sy, sz) = (s.x, s.y, s.z);
        let (dx, dy, dz, shadow) = if dest >= 0 {
            let d = &self.mobjs[dest as usize];
            (d.x, d.y, d.z, d.flags & MF_SHADOW != 0)
        } else {
            (0, 0, 0, false)
        };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FU), typ);
        let ss = self.d.things[typ].seesound;
        if ss != 0 {
            self.start_sound(Org::Mobj(th as i32), ss);
        }
        self.mobjs[th].target = src as i32;
        let mut an = angle_to(sx, sy, dx, dy);
        if shadow {
            an = an.wrapping_add(self.spread(20) as u32);
        }
        let speed = self.d.things[typ].speed;
        let mut dist = aprox(dx.wrapping_sub(sx), dy.wrapping_sub(sy)) / speed;
        if dist < 1 {
            dist = 1;
        }
        let mo = &mut self.mobjs[th];
        mo.angle = an;
        mo.momx = fmul(speed, cosa(an));
        mo.momy = fmul(speed, sina(an));
        mo.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }
    pub fn spawn_player_missile(&mut self, src: usize, typ: usize) {
        let mut an = self.mobjs[src].angle;
        let range = 1024 * FU;
        let mut slope = self.aim_line_attack(src as i32, an, range);
        if self.linetarget == NONE {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(src as i32, an, range);
            if self.linetarget == NONE {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(src as i32, an, range);
            }
            if self.linetarget == NONE {
                an = self.mobjs[src].angle;
                slope = 0;
            }
        }
        let s = &self.mobjs[src];
        let (x, y, z) = (s.x, s.y, s.z.wrapping_add(32 * FU));
        let th = self.spawn_mobj(x, y, z, typ);
        let ss = self.d.things[typ].seesound;
        if ss != 0 {
            self.start_sound(Org::Mobj(th as i32), ss);
        }
        let speed = self.d.things[typ].speed;
        let mo = &mut self.mobjs[th];
        mo.target = src as i32;
        mo.angle = an;
        mo.momx = fmul(speed, cosa(an));
        mo.momy = fmul(speed, sina(an));
        mo.momz = fmul(speed, slope);
        self.check_missile_spawn(th);
    }
    pub fn spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let z = z.wrapping_add(self.spread(10));
        let th = self.spawn_mobj(x, y, z, T_PUFF);
        self.mobjs[th].momz = FU;
        self.shorten(th);
        if self.attackrange == 64 * FU {
            self.set_state(th, 95);
        }
    }
    pub fn spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let z = z.wrapping_add(self.spread(10));
        let th = self.spawn_mobj(x, y, z, T_BLOOD);
        self.mobjs[th].momz = 2 * FU;
        self.shorten(th);
        if (9..=12).contains(&damage) {
            self.set_state(th, 91);
        } else if damage < 9 {
            self.set_state(th, 92);
        }
    }

    // ------------------------------------------------------------ players' bodies (§7)
    pub fn spawn_player(&mut self, pn: usize, mt: &MapThing) {
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].life == Life::Reborn {
            self.player_reborn(pn);
        }
        let m = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, ONFLOOR, 0);
        let health = self.players[pn].health;
        let mo = &mut self.mobjs[m];
        if pn > 0 {
            mo.flags |= (pn as i32) << MF_TRANSSHIFT;
        }
        mo.angle = Self::map_angle(mt.angle);
        mo.player = pn as i32;
        mo.health = health;
        let p = &mut self.players[pn];
        p.mo = m as i32;
        p.life = Life::Live;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = 41 * FU;
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }
    fn player_reborn(&mut self, pn: usize) {
        let o = &self.players[pn];
        let mut p = Player { frags: o.frags, kills: o.kills, items: o.items, secrets: o.secrets, colormap: o.colormap, ..Default::default() };
        p.usedown = true;
        p.attackdown = true;
        p.health = 100;
        p.ready = 1;
        p.pending = 1;
        p.owned[0] = true;
        p.owned[1] = true;
        p.ammo[0] = 50;
        p.maxammo = [200, 50, 300, 50];
        self.players[pn] = p;
    }
    pub fn check_spot(&mut self, pn: usize, mt: &MapThing) -> bool {
        let (x, y) = ((mt.x as i32) << 16, (mt.y as i32) << 16);
        let mo = self.players[pn].mo;
        if mo == NONE {
            for i in 0..pn {
                if self.playeringame[i] && self.players[i].mo >= 0 {
                    let o = &self.mobjs[self.players[i].mo as usize];
                    if o.x == x && o.y == y {
                        return false;
                    }
                }
            }
            return true;
        }
        if !self.check_position(mo as usize, x, y) {
            return false;
        }
        self.bodyque.push(mo);
        if self.bodyque.len() > 32 {
            let old = self.bodyque[self.bodyque.len() - 33];
            self.remove_mobj(old as usize);
        }
        let sec = self.sector_at(x, y);
        let z = self.l.sectors[sec].floor;
        const SH: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let (a, b) = SH[(Self::map_angle(mt.angle) >> 29) as usize];
        let fog = self.spawn_mobj(x.wrapping_add(a), y.wrapping_add(b), z, T_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.sound(Org::Mobj(fog as i32), "telept");
        }
        true
    }
    pub fn deathmatch_spawn(&mut self, pn: usize, loading: bool) {
        let n = self.dmstarts.len();
        if n < 4 {
            fatal(&format!("Only {n} deathmatch spots, 4 required"));
        }
        for _ in 0..20 {
            let i = self.rnd() as usize % n;
            let mt = self.dmstarts[i];
            if self.check_spot(pn, &mt) {
                self.spawn_player(pn, &mt);
                return;
            }
        }
        let st = self.playerstarts[pn];
        if st.typ as usize == pn + 1 {
            self.spawn_player(pn, &st);
        } else if loading {
            fatal("no start for a player in deathmatch");
        }
    }

    // ------------------------------------------------------------ coming back (§8)
    fn nightmare_respawn(&mut self, m: usize) {
        let mt = self.mobjs[m].spawnpoint;
        let (x, y) = ((mt.x as i32) << 16, (mt.y as i32) << 16);
        if !self.check_position(m, x, y) {
            return;
        }
        let mo = &self.mobjs[m];
        let (ox, oy, typ) = (mo.x, mo.y, mo.typ as usize);
        let fl = self.l.sectors[mo.sector].floor;
        let f = self.spawn_mobj(ox, oy, fl, T_TFOG);
        self.sound(Org::Mobj(f as i32), "telept");
        let s = self.sector_at(x, y);
        let fl = self.l.sectors[s].floor;
        let f = self.spawn_mobj(x, y, fl, T_TFOG);
        self.sound(Org::Mobj(f as i32), "telept");
        let z = if self.d.things[typ].flags & MF_SPAWNCEILING != 0 { ONCEILING } else { ONFLOOR };
        let n = self.spawn_mobj(x, y, z, typ);
        let mo = &mut self.mobjs[n];
        mo.spawnpoint = mt;
        mo.angle = Self::map_angle(mt.angle);
        if mt.options & 8 != 0 {
            mo.flags |= MF_AMBUSH;
        }
        mo.reaction = 18;
        self.remove_mobj(m);
    }
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        let Some(&(mt, time)) = self.itemque.front() else { return };
        if self.leveltime.wrapping_sub(time) < 1050 {
            return;
        }
        let (x, y) = ((mt.x as i32) << 16, (mt.y as i32) << 16);
        let s = self.sector_at(x, y);
        let fl = self.l.sectors[s].floor;
        let f = self.spawn_mobj(x, y, fl, T_IFOG);
        self.sound(Org::Mobj(f as i32), "itmbk");
        let t = self.type_for_ednum(mt.typ as i32);
        let z = if self.d.things[t].flags & MF_SPAWNCEILING != 0 { ONCEILING } else { ONFLOOR };
        let n = self.spawn_mobj(x, y, z, t);
        self.mobjs[n].spawnpoint = mt;
        self.mobjs[n].angle = Self::map_angle(mt.angle);
        self.itemque.pop_front();
    }
}
