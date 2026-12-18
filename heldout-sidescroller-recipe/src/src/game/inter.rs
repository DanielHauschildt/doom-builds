//! Items, damage and death (chapter 07 §4-§7).
#![allow(dead_code)]
use super::*;

const BONUSADD: i32 = 6;
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO { return false; }
        if !(0..4).contains(&ammo) { crate::fatal(&format!("P_GiveAmmo: bad type {ammo}")); }
        let a = ammo as usize;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] { return false; }
        let mut n = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 { n <<= 1; }
        let old = pl.ammo[a];
        pl.ammo[a] += n;
        if pl.ammo[a] > pl.maxammo[a] { pl.ammo[a] = pl.maxammo[a]; }
        if old != 0 { return true; }
        match a {
            0 => if pl.readyweapon == WP_FIST { pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL }; },
            1 => if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN as usize] { pl.pendingweapon = WP_SHOTGUN; },
            2 => if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_PLASMA as usize] { pl.pendingweapon = WP_PLASMA; },
            _ => if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE as usize] { pl.pendingweapon = WP_MISSILE; },
        }
        true
    }

    pub fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let w = weapon as usize;
        let ammo = self.weaponinfo[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[w] { return false; }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[w] = true;
            if self.deathmatch != 0 { self.give_ammo(p, ammo, 5); } else { self.give_ammo(p, ammo, 2); }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer { self.start_sound(None, sound_num("wpnup")); }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[w] { false } else {
            self.players[p].weaponowned[w] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= MAXHEALTH { return false; }
        pl.health += num;
        if pl.health > MAXHEALTH { pl.health = MAXHEALTH; }
        let h = pl.health;
        if let Some(mo) = pl.mo { self.mobjs[mo].health = h; }
        true
    }

    pub fn give_armor(&mut self, p: usize, t: i32) -> bool {
        let pl = &mut self.players[p];
        let hits = t * 100;
        if pl.armorpoints >= hits { return false; }
        pl.armortype = t;
        pl.armorpoints = hits;
        true
    }

    fn give_card(&mut self, p: usize, card: usize) {
        let pl = &mut self.players[p];
        if pl.cards[card] { return; }
        pl.bonuscount = BONUSADD;
        pl.cards[card] = true;
    }

    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => { self.players[p].powers[power] = INVULNTICS; true }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(mo) = self.players[p].mo { self.mobjs[mo].flags |= MF_SHADOW; }
                true
            }
            PW_INFRARED => { self.players[p].powers[power] = INFRATICS; true }
            PW_IRONFEET => { self.players[p].powers[power] = IRONTICS; true }
            PW_STRENGTH => { self.give_body(p, 100); self.players[p].powers[power] = 1; true }
            _ => {
                if self.players[p].powers[power] != 0 { return false; }
                self.players[p].powers[power] = 1;
                true
            }
        }
    }

    pub fn set_msg(&mut self, p: usize, key: &str) {
        let t = self.text(key);
        self.players[p].message = Some(t);
    }

    pub fn touch_special_thing(&mut self, special: Mid, toucher: Mid) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT { return; }
        let mut sound = sound_num("itemup");
        let p = match self.mobjs[toucher].player { Some(p) => p, None => return };
        if self.mobjs[toucher].health <= 0 { return; }
        let spr = crate::data::SPRITE_NAMES[self.mobjs[special].sprite as usize];
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let getpow = sound_num("getpow");
        let wpnup = sound_num("wpnup");
        match spr {
            "ARM1" => { if !self.give_armor(p, 1) { return; } self.set_msg(p, "pickup green armor"); }
            "ARM2" => { if !self.give_armor(p, 2) { return; } self.set_msg(p, "pickup blue armor"); }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 { pl.health = 200; }
                let h = pl.health;
                if let Some(mo) = pl.mo { self.mobjs[mo].health = h; }
                self.set_msg(p, "pickup health bonus");
            }
            "BON2" => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > 200 { pl.armorpoints = 200; }
                if pl.armortype == 0 { pl.armortype = 1; }
                self.set_msg(p, "pickup armor bonus");
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 { pl.health = 200; }
                let h = pl.health;
                if let Some(mo) = pl.mo { self.mobjs[mo].health = h; }
                self.set_msg(p, "pickup soulsphere");
                sound = getpow;
            }
            "MEGA" => {
                if !self.doom2 { return; }
                self.players[p].health = 200;
                if let Some(mo) = self.players[p].mo { self.mobjs[mo].health = 200; }
                self.give_armor(p, 2);
                self.set_msg(p, "pickup megasphere");
                sound = getpow;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, key) = match spr {
                    "BKEY" => (0, "pickup blue keycard"),
                    "YKEY" => (1, "pickup yellow keycard"),
                    "RKEY" => (2, "pickup red keycard"),
                    "BSKU" => (3, "pickup blue skull key"),
                    "YSKU" => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !self.players[p].cards[card] { self.set_msg(p, key); }
                self.give_card(p, card);
                if self.netgame { return; }
            }
            "STIM" => { if !self.give_body(p, 10) { return; } self.set_msg(p, "pickup stimpack"); }
            "MEDI" => {
                if !self.give_body(p, 25) { return; }
                if self.players[p].health < 25 { self.set_msg(p, "pickup medikit when badly hurt"); } else { self.set_msg(p, "pickup medikit"); }
            }
            "PINV" => { if !self.give_power(p, PW_INVULNERABILITY) { return; } self.set_msg(p, "pickup invulnerability"); sound = getpow; }
            "PSTR" => {
                if !self.give_power(p, PW_STRENGTH) { return; }
                self.set_msg(p, "pickup berserk pack");
                if self.players[p].readyweapon != WP_FIST { self.players[p].pendingweapon = WP_FIST; }
                sound = getpow;
            }
            "PINS" => { if !self.give_power(p, PW_INVISIBILITY) { return; } self.set_msg(p, "pickup partial invisibility"); sound = getpow; }
            "SUIT" => { if !self.give_power(p, PW_IRONFEET) { return; } self.set_msg(p, "pickup radiation suit"); sound = getpow; }
            "PMAP" => { if !self.give_power(p, PW_ALLMAP) { return; } self.set_msg(p, "pickup computer map"); sound = getpow; }
            "PVIS" => { if !self.give_power(p, PW_INFRARED) { return; } self.set_msg(p, "pickup light visor"); sound = getpow; }
            "CLIP" => { if !self.give_ammo(p, 0, if dropped { 0 } else { 1 }) { return; } self.set_msg(p, "pickup clip"); }
            "AMMO" => { if !self.give_ammo(p, 0, 5) { return; } self.set_msg(p, "pickup box of bullets"); }
            "ROCK" => { if !self.give_ammo(p, 3, 1) { return; } self.set_msg(p, "pickup rocket"); }
            "BROK" => { if !self.give_ammo(p, 3, 5) { return; } self.set_msg(p, "pickup box of rockets"); }
            "CELL" => { if !self.give_ammo(p, 2, 1) { return; } self.set_msg(p, "pickup energy cell"); }
            "CELP" => { if !self.give_ammo(p, 2, 5) { return; } self.set_msg(p, "pickup cell pack"); }
            "SHEL" => { if !self.give_ammo(p, 1, 1) { return; } self.set_msg(p, "pickup shells"); }
            "SBOX" => { if !self.give_ammo(p, 1, 5) { return; } self.set_msg(p, "pickup box of shells"); }
            "BPAK" => {
                if !self.players[p].backpack {
                    for i in 0..4 { self.players[p].maxammo[i] *= 2; }
                    self.players[p].backpack = true;
                }
                for i in 0..4 { self.give_ammo(p, i, 1); }
                self.set_msg(p, "pickup backpack");
            }
            "BFUG" => { if !self.give_weapon(p, WP_BFG, false) { return; } self.set_msg(p, "pickup BFG"); sound = wpnup; }
            "MGUN" => { if !self.give_weapon(p, WP_CHAINGUN, dropped) { return; } self.set_msg(p, "pickup chaingun"); sound = wpnup; }
            "CSAW" => { if !self.give_weapon(p, WP_CHAINSAW, false) { return; } self.set_msg(p, "pickup chainsaw"); sound = wpnup; }
            "LAUN" => { if !self.give_weapon(p, WP_MISSILE, false) { return; } self.set_msg(p, "pickup rocket launcher"); sound = wpnup; }
            "PLAS" => { if !self.give_weapon(p, WP_PLASMA, false) { return; } self.set_msg(p, "pickup plasma rifle"); sound = wpnup; }
            "SHOT" => { if !self.give_weapon(p, WP_SHOTGUN, dropped) { return; } self.set_msg(p, "pickup shotgun"); sound = wpnup; }
            "SGN2" => { if !self.give_weapon(p, WP_SUPERSHOTGUN, dropped) { return; } self.set_msg(p, "pickup super shotgun"); sound = wpnup; }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if self.mobjs[special].flags & MF_COUNTITEM != 0 { self.players[p].itemcount += 1; }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer { self.start_sound(None, sound); }
    }

    pub fn kill_mobj(&mut self, source: Option<Mid>, target: Mid) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.typ != MT_SKULL { t.flags &= !MF_NOGRAVITY; }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target].flags;
        let tplayer = self.mobjs[target].player;
        let splayer = source.and_then(|s| self.mobjs[s].player);
        if let Some(sp) = splayer {
            if tflags & MF_COUNTKILL != 0 { self.players[sp].killcount += 1; }
            if let Some(tp) = tplayer { self.players[sp].frags[tp] += 1; }
        } else if !self.netgame && tflags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() { self.players[tp].frags[tp] += 1; }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.ui.automap.active { self.automap_stop(); }
        }
        let info = *self.info(target);
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate as usize);
        } else {
            self.set_mobj_state(target, info.deathstate as usize);
        }
        let r = self.rng.p() & 3;
        self.mobjs[target].tics -= r;
        if self.mobjs[target].tics < 1 { self.mobjs[target].tics = 1; }
        let item = match self.mobjs[target].typ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mobjs[target].x, self.mobjs[target].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: Mid, inflictor: Option<Mid>, source: Option<Mid>, mut damage: i32) {
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 { return; }
        if self.mobjs[target].health <= 0 { return; }
        if self.mobjs[target].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0; t.momy = 0; t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == 0 { damage >>= 1; }
        if let Some(inf) = inflictor {
            let saw = match source.and_then(|s| self.mobjs[s].player) { Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW, None => false };
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !saw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.mobjinfo[t.typ].mass;
                let mut thrust = if mass != 0 { damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass } else { 0 };
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.rng.p() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                if let Some(p) = self.is_route_body(target) {
                    // VARIANT §2.4
                    let pa = self.route_piece_angle(p);
                    let d = fmul(thrust, cos_a(ang.wrapping_sub(pa)));
                    self.players[p].rspeed = self.players[p].rspeed.wrapping_add(d);
                } else {
                    let t = &mut self.mobjs[target];
                    t.momx = t.momx.wrapping_add(fmul(thrust, cos_a(ang)));
                    t.momy = t.momy.wrapping_add(fmul(thrust, sin_a(ang)));
                }
            }
        }
        if let Some(p) = player {
            let sec = self.sector_of(target);
            if self.lv.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
            }
            let pl = &mut self.players[p];
            if damage < 1000 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVULNERABILITY] != 0) { return; }
            if pl.armortype != 0 {
                let mut saved = if pl.armortype == 1 { damage / 3 } else { damage / 2 };
                if pl.armorpoints <= saved {
                    saved = pl.armorpoints;
                    pl.armortype = 0;
                }
                pl.armorpoints -= saved;
                damage -= saved;
            }
            pl.health -= damage;
            if pl.health < 0 { pl.health = 0; }
            pl.attacker = source;
            pl.damagecount += damage;
            if pl.damagecount > 100 { pl.damagecount = 100; }
        }
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = *self.info(target);
        if self.rng.p() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate as usize);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if (t.threshold == 0 || t.typ == MT_VILE) {
            if let Some(s) = source {
                if s != target && self.mobjs[s].typ != MT_VILE {
                    self.mobjs[target].target = Some(s);
                    self.mobjs[target].threshold = 100;
                    if self.mobjs[target].state == info.spawnstate as usize && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate as usize);
                    }
                }
            }
        }
    }
}
