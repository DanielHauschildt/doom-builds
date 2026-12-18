//! Items, damage and death (chapter 07 §4-7).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const BONUSADD: i32 = 6;

fn spr(name: &str) -> i32 {
    SPRNAMES.iter().position(|&s| s == name).unwrap() as i32
}

impl Game {
    pub fn give_ammo(&mut self, pn: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO { return false; }
        if ammo < 0 || ammo as usize >= NUMAMMO { fatal(&format!("P_GiveAmmo: bad type {}", ammo)); }
        let a = ammo as usize;
        let skill = self.gameskill;
        let p = &mut self.players[pn];
        if p.ammo[a] == p.maxammo[a] { return false; }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == 0 || skill == 4 { num <<= 1; }
        let old = p.ammo[a];
        p.ammo[a] += num;
        if p.ammo[a] > p.maxammo[a] { p.ammo[a] = p.maxammo[a]; }
        if old != 0 { return true; }
        match ammo {
            AM_CLIP => {
                if p.readyweapon == WP_FIST {
                    p.pendingweapon = if p.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_SHOTGUN as usize] { p.pendingweapon = WP_SHOTGUN; }
            }
            AM_CELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_PLASMA as usize] { p.pendingweapon = WP_PLASMA; }
            }
            AM_MISL => {
                if p.readyweapon == WP_FIST && p.weaponowned[WP_MISSILE as usize] { p.pendingweapon = WP_MISSILE; }
            }
            _ => {}
        }
        true
    }

    pub fn give_weapon(&mut self, pn: usize, weapon: i32, dropped: bool) -> bool {
        let w = weapon as usize;
        let ammo = self.weaponinfo[w].ammo;
        if self.opts.netgame && self.opts.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[w] { return false; }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[w] = true;
            if self.opts.deathmatch != 0 { self.give_ammo(pn, ammo, 5); } else { self.give_ammo(pn, ammo, 2); }
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer { self.start_sound(SoundOrigin::None, SFX_WPNUP); }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(pn, ammo, if dropped { 1 } else { 2 }) } else { false };
        let p = &mut self.players[pn];
        let gaveweapon = if p.weaponowned[w] { false } else {
            p.weaponowned[w] = true;
            p.pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= 100 { return false; }
        p.health += num;
        if p.health > 100 { p.health = 100; }
        let h = p.health;
        if let Some(mo) = p.mo { self.mobjs[mo].health = h; }
        true
    }

    pub fn give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = armortype * 100;
        if p.armorpoints >= hits { return false; }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    fn give_card(&mut self, pn: usize, card: usize) {
        let p = &mut self.players[pn];
        if p.cards[card] { return; }
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    pub fn give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => { self.players[pn].powers[power] = INVULNTICS; true }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                if let Some(mo) = self.players[pn].mo { self.mobjs[mo].flags |= MF_SHADOWED; }
                true
            }
            PW_INFRARED => { self.players[pn].powers[power] = INFRATICS; true }
            PW_IRONFEET => { self.players[pn].powers[power] = IRONTICS; true }
            PW_STRENGTH => {
                self.give_body(pn, 100);
                self.players[pn].powers[power] = 1;
                true
            }
            _ => {
                if self.players[pn].powers[power] != 0 { return false; }
                self.players[pn].powers[power] = 1;
                true
            }
        }
    }

    /// Touching an item (07 §5).
    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT { return; }
        let mut sound = SFX_ITEMUP;
        let pn = match self.mobjs[toucher].player { Some(p) => p, None => return };
        if self.mobjs[toucher].health <= 0 { return; }
        let sprite = self.mobjs[special].sprite;
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let s = |n: &str| spr(n);
        let msg: usize;
        if sprite == s("ARM1") {
            if !self.give_armor(pn, 1) { return; }
            msg = T_PICKUP_GREEN_ARMOR;
        } else if sprite == s("ARM2") {
            if !self.give_armor(pn, 2) { return; }
            msg = T_PICKUP_BLUE_ARMOR;
        } else if sprite == s("BON1") {
            let p = &mut self.players[pn];
            p.health += 1;
            if p.health > 200 { p.health = 200; }
            let h = p.health;
            if let Some(mo) = p.mo { self.mobjs[mo].health = h; }
            msg = T_PICKUP_HEALTH_BONUS;
        } else if sprite == s("BON2") {
            let p = &mut self.players[pn];
            p.armorpoints += 1;
            if p.armorpoints > 200 { p.armorpoints = 200; }
            if p.armortype == 0 { p.armortype = 1; }
            msg = T_PICKUP_ARMOR_BONUS;
        } else if sprite == s("SOUL") {
            let p = &mut self.players[pn];
            p.health += 100;
            if p.health > 200 { p.health = 200; }
            let h = p.health;
            if let Some(mo) = p.mo { self.mobjs[mo].health = h; }
            msg = T_PICKUP_SOULSPHERE;
            sound = SFX_GETPOW;
        } else if sprite == s("MEGA") {
            if !self.is_doom2() { return; }
            self.players[pn].health = 200;
            if let Some(mo) = self.players[pn].mo { self.mobjs[mo].health = 200; }
            self.give_armor(pn, 2);
            msg = T_PICKUP_MEGASPHERE;
            sound = SFX_GETPOW;
        } else if let Some((card, m)) = [("BKEY", IT_BLUECARD, T_PICKUP_BLUE_KEYCARD), ("YKEY", IT_YELLOWCARD, T_PICKUP_YELLOW_KEYCARD), ("RKEY", IT_REDCARD, T_PICKUP_RED_KEYCARD), ("BSKU", IT_BLUESKULL, T_PICKUP_BLUE_SKULL_KEY), ("YSKU", IT_YELLOWSKULL, T_PICKUP_YELLOW_SKULL_KEY), ("RSKU", IT_REDSKULL, T_PICKUP_RED_SKULL_KEY)]
            .iter().find(|(n, _, _)| sprite == s(n)).map(|(_, c, m)| (*c, *m)) {
            if !self.players[pn].cards[card] { self.players[pn].message = Some(self.txt(m)); }
            self.give_card(pn, card);
            if self.opts.netgame { return; }
            return self.finish_pickup(special, pn, sound, None);
        } else if sprite == s("STIM") {
            if !self.give_body(pn, 10) { return; }
            msg = T_PICKUP_STIMPACK;
        } else if sprite == s("MEDI") {
            if !self.give_body(pn, 25) { return; }
            msg = if self.players[pn].health < 25 { T_PICKUP_MEDIKIT_WHEN_BADLY_HURT } else { T_PICKUP_MEDIKIT };
        } else if sprite == s("PINV") {
            if !self.give_power(pn, PW_INVULNERABILITY) { return; }
            msg = T_PICKUP_INVULNERABILITY;
            sound = SFX_GETPOW;
        } else if sprite == s("PSTR") {
            if !self.give_power(pn, PW_STRENGTH) { return; }
            msg = T_PICKUP_BERSERK_PACK;
            if self.players[pn].readyweapon != WP_FIST { self.players[pn].pendingweapon = WP_FIST; }
            sound = SFX_GETPOW;
        } else if sprite == s("PINS") {
            if !self.give_power(pn, PW_INVISIBILITY) { return; }
            msg = T_PICKUP_PARTIAL_INVISIBILITY;
            sound = SFX_GETPOW;
        } else if sprite == s("SUIT") {
            if !self.give_power(pn, PW_IRONFEET) { return; }
            msg = T_PICKUP_RADIATION_SUIT;
            sound = SFX_GETPOW;
        } else if sprite == s("PMAP") {
            if !self.give_power(pn, PW_ALLMAP) { return; }
            msg = T_PICKUP_COMPUTER_MAP;
            sound = SFX_GETPOW;
        } else if sprite == s("PVIS") {
            if !self.give_power(pn, PW_INFRARED) { return; }
            msg = T_PICKUP_LIGHT_VISOR;
            sound = SFX_GETPOW;
        } else if sprite == s("CLIP") {
            if !self.give_ammo(pn, AM_CLIP, if dropped { 0 } else { 1 }) { return; }
            msg = T_PICKUP_CLIP;
        } else if sprite == s("AMMO") {
            if !self.give_ammo(pn, AM_CLIP, 5) { return; }
            msg = T_PICKUP_BOX_OF_BULLETS;
        } else if sprite == s("ROCK") {
            if !self.give_ammo(pn, AM_MISL, 1) { return; }
            msg = T_PICKUP_ROCKET;
        } else if sprite == s("BROK") {
            if !self.give_ammo(pn, AM_MISL, 5) { return; }
            msg = T_PICKUP_BOX_OF_ROCKETS;
        } else if sprite == s("CELL") {
            if !self.give_ammo(pn, AM_CELL, 1) { return; }
            msg = T_PICKUP_ENERGY_CELL;
        } else if sprite == s("CELP") {
            if !self.give_ammo(pn, AM_CELL, 5) { return; }
            msg = T_PICKUP_CELL_PACK;
        } else if sprite == s("SHEL") {
            if !self.give_ammo(pn, AM_SHELL, 1) { return; }
            msg = T_PICKUP_SHELLS;
        } else if sprite == s("SBOX") {
            if !self.give_ammo(pn, AM_SHELL, 5) { return; }
            msg = T_PICKUP_BOX_OF_SHELLS;
        } else if sprite == s("BPAK") {
            if !self.players[pn].backpack {
                for i in 0..NUMAMMO { self.players[pn].maxammo[i] *= 2; }
                self.players[pn].backpack = true;
            }
            for i in 0..NUMAMMO as i32 { self.give_ammo(pn, i, 1); }
            msg = T_PICKUP_BACKPACK;
        } else if let Some((w, m, usedrop)) = [("BFUG", WP_BFG, T_PICKUP_BFG, false), ("MGUN", WP_CHAINGUN, T_PICKUP_CHAINGUN, true), ("CSAW", WP_CHAINSAW, T_PICKUP_CHAINSAW, false), ("LAUN", WP_MISSILE, T_PICKUP_ROCKET_LAUNCHER, false), ("PLAS", WP_PLASMA, T_PICKUP_PLASMA_RIFLE, false), ("SHOT", WP_SHOTGUN, T_PICKUP_SHOTGUN, true), ("SGN2", WP_SUPERSHOTGUN, T_PICKUP_SUPER_SHOTGUN, true)]
            .iter().find(|(n, _, _, _)| sprite == s(n)).map(|(_, w, m, d)| (*w, *m, *d)) {
            if !self.give_weapon(pn, w, usedrop && dropped) { return; }
            msg = m;
            sound = SFX_WPNUP;
        } else {
            fatal("P_SpecialThing: Unknown gettable thing");
        }
        self.finish_pickup(special, pn, sound, Some(msg));
    }

    fn finish_pickup(&mut self, special: usize, pn: usize, sound: i32, msg: Option<usize>) {
        if let Some(m) = msg { self.players[pn].message = Some(self.txt(m)); }
        if self.mobjs[special].flags & MF_COUNTS_AS_ITEM != 0 { self.players[pn].itemcount += 1; }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        // 07 §5.2 / 16.6: version 1.2 plays `itemup` for the `getpow` items.
        let sound = if sound == SFX_GETPOW && self.version == GameVersion::V1_2 { SFX_ITEMUP } else { sound };
        if pn == self.consoleplayer { self.start_sound(SoundOrigin::None, sound); }
    }

    /// Death (07 §7).
    pub fn kill_mobj(&mut self, source: Option<usize>, target: usize) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if t.type_ != MT_LOST_SOUL { t.flags &= !MF_NO_GRAVITY; }
            t.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target].flags;
        let tplayer = self.mobjs[target].player;
        let splayer = source.and_then(|s| self.mobjs[s].player);
        if let Some(sp) = splayer {
            if tflags & MF_COUNTS_AS_KILL != 0 { self.players[sp].killcount += 1; }
            if let Some(tp) = tplayer { self.players[sp].frags[tp] += 1; }
        } else if !self.opts.netgame && tflags & MF_COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() { self.players[tp].frags[tp] += 1; }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            if crate::trace_on() { eprintln!("[tic {}] player {} died (leveltime {})", self.gametic, tp, self.leveltime); }
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive { self.am_stop(); }
        }
        let info = self.mobjinfo[self.mobjs[target].type_ as usize];
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        let t = &mut self.mobjs[target];
        t.tics -= r;
        if t.tics < 1 { t.tics = 1; }
        if self.version == GameVersion::Chex { return; }
        let item = match t.type_ {
            MT_SS_SOLDIER | MT_ZOMBIEMAN => MT_CLIP,
            MT_SHOTGUN_GUY => MT_SHOTGUN_PICKUP,
            MT_CHAINGUNNER => MT_CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (t.x, t.y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    /// Dealing damage (07 §6).
    pub fn damage_mobj(&mut self, target: usize, inflictor: Option<usize>, source: Option<usize>, mut damage: i32) {
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 { return; }
        if self.mobjs[target].health <= 0 { return; }
        if self.mobjs[target].flags & MF_CHARGING != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == 0 { damage >>= 1; }
        if let Some(inf) = inflictor {
            let src_chainsaw = match source.and_then(|s| self.mobjs[s].player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if self.mobjs[target].flags & MF_NO_CLIPPING == 0 && !src_chainsaw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.mobjinfo[t.type_ as usize].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
                thrust = if mass != 0 { thrust.wrapping_div(mass) } else { 0 };
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = fine(ang);
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(pn) = player {
            let sec = self.sector_of(target);
            if self.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
            }
            let p = &mut self.players[pn];
            if damage < 1000 && ((p.cheats & CF_GODMODE) != 0 || p.powers[PW_INVULNERABILITY] != 0) { return; }
            if p.armortype != 0 {
                let mut saved = if p.armortype == 1 { damage / 3 } else { damage / 2 };
                if p.armorpoints <= saved {
                    saved = p.armorpoints;
                    p.armortype = 0;
                }
                p.armorpoints -= saved;
                damage -= saved;
            }
            p.health -= damage;
            if p.health < 0 { p.health = 0; }
            p.attacker = source;
            p.damagecount += damage;
            if p.damagecount > 100 { p.damagecount = 100; }
        }
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.mobjinfo[self.mobjs[target].type_ as usize];
        if self.p_random() < info.painchance && self.mobjs[target].flags & MF_CHARGING == 0 {
            self.mobjs[target].flags |= MF_JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if t.threshold == 0 || t.type_ == MT_ARCH_VILE {
            if let Some(src) = source {
                if (src != target || self.version <= GameVersion::V1_2) && self.mobjs[src].type_ != MT_ARCH_VILE {
                    let t = &mut self.mobjs[target];
                    t.target = Some(src);
                    t.threshold = 100;
                    if t.state == info.spawnstate && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
