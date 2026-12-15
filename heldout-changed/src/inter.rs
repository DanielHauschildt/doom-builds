//! Items, damage, death (chapter 07 §4 to §7)
use crate::data::*;
use crate::fatal;
use crate::game::*;

impl Game {
    // ------------------------------------------------------------ getting things (§4)
    fn give_ammo(&mut self, p: usize, ammo: i32, loads: i32) -> bool {
        if !(0..4).contains(&ammo) {
            return false;
        }
        let a = ammo as usize;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] {
            return false;
        }
        let clip = [CLIP_LOAD, 4, 20, 1][a];
        let mut n = if loads != 0 { loads * clip } else { clip / 2 };
        if self.skill == 0 || self.skill == 4 {
            n <<= 1;
        }
        let old = pl.ammo[a];
        pl.ammo[a] = (old + n).min(pl.maxammo[a]);
        if old != 0 {
            return true;
        }
        match ammo {
            0 if pl.ready == 0 => pl.pending = if pl.owned[3] { 3 } else { 1 },
            1 if (pl.ready == 0 || pl.ready == 1) && pl.owned[2] => pl.pending = 2,
            2 if (pl.ready == 0 || pl.ready == 1) && pl.owned[5] => pl.pending = 5,
            3 if pl.ready == 0 && pl.owned[4] => pl.pending = 4,
            _ => {}
        }
        true
    }
    fn give_weapon(&mut self, p: usize, w: i32, dropped: bool) -> bool {
        let ammo = self.d.weapons[w as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].owned[w as usize] {
                return false;
            }
            self.players[p].bonuscount += BONUS_ADD;
            self.players[p].owned[w as usize] = true;
            self.give_ammo(p, ammo, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[p].pending = w;
            if p == self.consoleplayer {
                self.sound(Org::Nowhere, "wpnup");
            }
            return false;
        }
        let ga = self.give_ammo(p, ammo, if dropped { 1 } else { 2 });
        let pl = &mut self.players[p];
        let gw = !pl.owned[w as usize];
        if gw {
            pl.owned[w as usize] = true;
            pl.pending = w;
        }
        gw || ga
    }
    fn give_body(&mut self, p: usize, n: i32) -> bool {
        if self.players[p].health >= 100 {
            return false;
        }
        self.players[p].health = (self.players[p].health + n).min(100);
        self.sync_health(p);
        true
    }
    fn sync_health(&mut self, p: usize) {
        let mo = self.players[p].mo;
        if mo >= 0 {
            self.mobjs[mo as usize].health = self.players[p].health;
        }
    }
    fn give_armor(&mut self, p: usize, class: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.armor >= class * 100 {
            return false;
        }
        pl.armortype = class;
        pl.armor = class * 100;
        true
    }
    pub fn give_power(&mut self, p: usize, pw: usize) -> bool {
        match pw {
            PW_INVUL => self.players[p].powers[pw] = 1050,
            PW_INVIS => {
                self.players[p].powers[pw] = 2100;
                let mo = self.players[p].mo;
                self.mobjs[mo as usize].flags |= MF_SHADOW;
            }
            PW_INFRARED => self.players[p].powers[pw] = 4200,
            PW_IRONFEET => self.players[p].powers[pw] = 2100,
            PW_STRENGTH => {
                self.give_body(p, 100);
                self.players[p].powers[pw] = 1;
            }
            _ => {
                if self.players[p].powers[pw] != 0 {
                    return false;
                }
                self.players[p].powers[pw] = 1;
            }
        }
        true
    }

    // ------------------------------------------------------------ touching an item (§5)
    pub fn touch_special(&mut self, sp: usize, toucher: usize) {
        let (s, t) = (&self.mobjs[sp], &self.mobjs[toucher]);
        let delta = s.z.wrapping_sub(t.z);
        if delta > t.height || delta < -8 * FU {
            return;
        }
        if t.health <= 0 || t.player < 0 {
            return;
        }
        let p = t.player as usize;
        let dropped = s.flags & MF_DROPPED != 0;
        let sprite = s.sprite;
        let name = self.d.sprites[sprite as usize].clone();
        let mut snd = "itemup";
        let key;
        macro_rules! pl {
            () => {
                self.players[p]
            };
        }
        match name.as_str() {
            "ARM1" => {
                if !self.give_armor(p, 1) {
                    return;
                }
                key = "pickup green armor"
            }
            "ARM2" => {
                if !self.give_armor(p, 2) {
                    return;
                }
                key = "pickup blue armor"
            }
            "BON1" => {
                pl!().health = (pl!().health + 1).min(200);
                self.sync_health(p);
                key = "pickup health bonus"
            }
            "BON2" => {
                pl!().armor = (pl!().armor + 1).min(200);
                if pl!().armortype == 0 {
                    pl!().armortype = 1;
                }
                key = "pickup armor bonus"
            }
            "SOUL" => {
                pl!().health = (pl!().health + 100).min(200);
                self.sync_health(p);
                key = "pickup soulsphere";
                snd = "getpow"
            }
            "MEGA" => {
                if !self.doom2() {
                    return;
                }
                pl!().health = 200;
                self.sync_health(p);
                self.give_armor(p, 2);
                key = "pickup megasphere";
                snd = "getpow"
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (c, k) = match name.as_str() {
                    "BKEY" => (0, "pickup blue keycard"),
                    "YKEY" => (1, "pickup yellow keycard"),
                    "RKEY" => (2, "pickup red keycard"),
                    "BSKU" => (3, "pickup blue skull key"),
                    "YSKU" => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !pl!().cards[c] {
                    pl!().message = Some(self.d.text(k));
                    pl!().bonuscount = BONUS_ADD;
                    pl!().cards[c] = true;
                }
                if self.netgame {
                    return;
                }
                key = ""
            }
            "STIM" => {
                if !self.give_body(p, STIM) {
                    return;
                }
                key = "pickup stimpack"
            }
            "MEDI" => {
                if !self.give_body(p, 25) {
                    return;
                }
                key = if pl!().health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" }
            }
            "PINV" | "PSTR" | "PINS" | "SUIT" | "PMAP" | "PVIS" => {
                let (pw, k) = match name.as_str() {
                    "PINV" => (PW_INVUL, "pickup invulnerability"),
                    "PSTR" => (PW_STRENGTH, "pickup berserk pack"),
                    "PINS" => (PW_INVIS, "pickup partial invisibility"),
                    "SUIT" => (PW_IRONFEET, "pickup radiation suit"),
                    "PMAP" => (PW_ALLMAP, "pickup computer map"),
                    _ => (PW_INFRARED, "pickup light visor"),
                };
                if !self.give_power(p, pw) {
                    return;
                }
                if pw == PW_STRENGTH && pl!().ready != 0 {
                    pl!().pending = 0;
                }
                key = k;
                snd = "getpow"
            }
            "CLIP" | "AMMO" | "ROCK" | "BROK" | "CELL" | "CELP" | "SHEL" | "SBOX" => {
                let (a, n, k) = match name.as_str() {
                    "CLIP" => (0, if dropped { 0 } else { 1 }, "pickup clip"),
                    "AMMO" => (0, 5, "pickup box of bullets"),
                    "ROCK" => (3, 1, "pickup rocket"),
                    "BROK" => (3, 5, "pickup box of rockets"),
                    "CELL" => (2, 1, "pickup energy cell"),
                    "CELP" => (2, 5, "pickup cell pack"),
                    "SHEL" => (1, 1, "pickup shells"),
                    _ => (1, 5, "pickup box of shells"),
                };
                if !self.give_ammo(p, a, n) {
                    return;
                }
                key = k
            }
            "BPAK" => {
                if !pl!().backpack {
                    for i in 0..4 {
                        pl!().maxammo[i] *= 2;
                    }
                    pl!().backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(p, i, 1);
                }
                key = "pickup backpack"
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, d, k) = match name.as_str() {
                    "BFUG" => (6, false, "pickup BFG"),
                    "MGUN" => (3, dropped, "pickup chaingun"),
                    "CSAW" => (7, false, "pickup chainsaw"),
                    "LAUN" => (4, false, "pickup rocket launcher"),
                    "PLAS" => (5, false, "pickup plasma rifle"),
                    "SHOT" => (2, dropped, "pickup shotgun"),
                    _ => (8, dropped, "pickup super shotgun"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                key = k;
                snd = "wpnup"
            }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if !key.is_empty() {
            self.players[p].message = Some(self.d.text(key));
        }
        if self.mobjs[sp].flags & MF_COUNTITEM != 0 {
            self.players[p].items += 1;
        }
        self.remove_mobj(sp);
        self.players[p].bonuscount += BONUS_ADD;
        if p == self.consoleplayer {
            self.sound(Org::Nowhere, snd);
        }
    }

    // ------------------------------------------------------------ damage (§6)
    pub fn damage_mobj(&mut self, t: usize, inflictor: i32, source: i32, damage: i32) {
        let mut damage = damage;
        let mo = &mut self.mobjs[t];
        if mo.flags & MF_SHOOTABLE == 0 || mo.health <= 0 {
            return;
        }
        if mo.flags & MF_SKULLFLY != 0 {
            mo.momx = 0;
            mo.momy = 0;
            mo.momz = 0;
        }
        let pn = mo.player;
        if pn >= 0 && self.skill == 0 {
            damage >>= 1;
        }
        let saw = source >= 0 && {
            let sp = self.mobjs[source as usize].player;
            sp >= 0 && self.players[sp as usize].ready == 7
        };
        if inflictor >= 0 && self.mobjs[t].flags & MF_NOCLIP == 0 && !saw {
            let (ix, iy, iz) = {
                let i = &self.mobjs[inflictor as usize];
                (i.x, i.y, i.z)
            };
            let mass = self.info(t).mass;
            let (tx, ty, tz, th) = {
                let o = &self.mobjs[t];
                (o.x, o.y, o.z, o.health)
            };
            let mut ang = angle_to(ix, iy, tx, ty);
            let mut thrust = damage.wrapping_mul(FU >> 3).wrapping_mul(100) / mass;
            if damage < 40 && damage > th && tz.wrapping_sub(iz) > 64 * FU && self.rnd() & 1 != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let mo = &mut self.mobjs[t];
            mo.momx = mo.momx.wrapping_add(fmul(thrust, cosa(ang)));
            mo.momy = mo.momy.wrapping_add(fmul(thrust, sina(ang)));
        }
        if pn >= 0 {
            let p = pn as usize;
            if self.l.sectors[self.mobjs[t].sector].special == 11 && damage >= self.mobjs[t].health {
                damage = self.mobjs[t].health - 1;
            }
            let pl = &mut self.players[p];
            if damage < 1000 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVUL] != 0) {
                return;
            }
            if pl.armortype != 0 {
                let mut saved = if pl.armortype == 1 { damage / ARMOR1_DIV } else { damage / 2 };
                if pl.armor <= saved {
                    saved = pl.armor;
                    pl.armortype = 0;
                }
                pl.armor -= saved;
                damage -= saved;
            }
            pl.health = (pl.health - damage).max(0);
            pl.attacker = source;
            pl.damagecount = (pl.damagecount + damage).min(100);
        }
        let mo = &mut self.mobjs[t];
        mo.health = mo.health.wrapping_sub(damage);
        if mo.health <= 0 {
            self.kill_mobj(source, t);
            return;
        }
        let pc = self.info(t).painchance;
        if self.rnd() < pc && self.mobjs[t].flags & MF_SKULLFLY == 0 {
            self.mobjs[t].flags |= MF_JUSTHIT;
            let s = self.info(t).painstate;
            self.set_state(t, s);
        }
        self.mobjs[t].reaction = 0;
        let mo = &self.mobjs[t];
        if (mo.threshold == 0 || mo.typ == 3) && source >= 0 && source != t as i32 && self.mobjs[source as usize].typ != 3 {
            let (sp, see) = (self.info(t).spawnstate, self.info(t).seestate);
            let mo = &mut self.mobjs[t];
            mo.target = source;
            mo.threshold = LOYALTY;
            if mo.state == sp && see != 0 {
                self.set_state(t, see);
            }
        }
    }

    // ------------------------------------------------------------ death (§7)
    fn kill_mobj(&mut self, source: i32, t: usize) {
        let mo = &mut self.mobjs[t];
        mo.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if mo.typ != 18 {
            mo.flags &= !MF_NOGRAVITY;
        }
        mo.flags |= MF_CORPSE | MF_DROPOFF;
        mo.height >>= 2;
        let (fl, pn) = (mo.flags, mo.player);
        let sp = if source >= 0 { self.mobjs[source as usize].player } else { NONE };
        if sp >= 0 {
            if fl & MF_COUNTKILL != 0 {
                self.players[sp as usize].kills += 1;
            }
            if pn >= 0 {
                self.players[sp as usize].frags[pn as usize] += 1;
            }
        } else if !self.netgame && fl & MF_COUNTKILL != 0 {
            self.players[0].kills += 1;
        }
        if pn >= 0 {
            let p = pn as usize;
            if source < 0 {
                self.players[p].frags[p] += 1;
            }
            self.mobjs[t].flags &= !MF_SOLID;
            self.players[p].life = Life::Dead;
            self.drop_weapon(p);
            if p == self.consoleplayer && self.am.active {
                self.am_stop();
            }
        }
        let i = self.info(t);
        let (xd, d, h) = (i.xdeathstate, i.deathstate, i.health);
        let st = if self.mobjs[t].health < -(h / GIB_DIV) && xd != 0 { xd } else { d };
        self.set_state(t, st);
        self.shorten(t);
        let item = match self.mobjs[t].typ {
            1 | 23 => 63,
            2 => 77,
            10 => 73,
            _ => return,
        };
        let (x, y) = (self.mobjs[t].x, self.mobjs[t].y);
        let n = self.spawn_mobj(x, y, crate::mobj::ONFLOOR, item);
        self.mobjs[n].flags |= MF_DROPPED;
    }
}
