// Items, damage and death (chapter 07 §4-7).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::mobj::*;
use crate::tables::*;

pub const BONUSADD: i32 = 6;
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo < 0 || ammo as usize >= NUMAMMO {
            return false;
        }
        let a = ammo as usize;
        if self.players[p].ammo[a] == self.players[p].maxammo[a] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if self.gameskill == SK_BABY || self.gameskill == SK_NIGHTMARE {
            num <<= 1;
        }
        let pl = &mut self.players[p];
        let oldammo = pl.ammo[a];
        pl.ammo[a] += num;
        if pl.ammo[a] > pl.maxammo[a] {
            pl.ammo[a] = pl.maxammo[a];
        }
        if oldammo != 0 {
            return true;
        }
        let rw = pl.readyweapon;
        match ammo {
            AM_CLIP => {
                if rw == WP_FIST {
                    pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (rw == WP_FIST || rw == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN as usize] {
                    pl.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (rw == WP_FIST || rw == WP_PISTOL) && pl.weaponowned[WP_PLASMA as usize] {
                    pl.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if rw == WP_FIST && pl.weaponowned[WP_MISSILE as usize] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    pub fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let w = weapon as usize;
        let ammo = self.weaponinfo[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[w] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[w] = true;
            if self.deathmatch != 0 {
                self.give_ammo(p, ammo, 5);
            } else {
                self.give_ammo(p, ammo, 2);
            }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound_mobj(-1, SFX_WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[w] {
            false
        } else {
            self.players[p].weaponowned[w] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        if self.players[p].health >= 100 {
            return false;
        }
        self.players[p].health += num;
        if self.players[p].health > 100 {
            self.players[p].health = 100;
        }
        let mo = self.players[p].mo;
        self.mobjs[mo as usize].health = self.players[p].health;
        true
    }

    pub fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
        let hits = armortype * 100;
        if self.players[p].armorpoints >= hits {
            return false;
        }
        self.players[p].armortype = armortype;
        self.players[p].armorpoints = hits;
        true
    }

    fn give_card(&mut self, p: usize, card: usize) {
        if self.players[p].cards[card] {
            return;
        }
        self.players[p].bonuscount = BONUSADD;
        self.players[p].cards[card] = true;
    }

    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[p].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                let mo = self.players[p].mo;
                self.mobjs[mo as usize].flags |= MF_SHADOWED;
                true
            }
            PW_INFRARED => {
                self.players[p].powers[power] = INFRATICS;
                true
            }
            PW_IRONFEET => {
                self.players[p].powers[power] = IRONTICS;
                true
            }
            PW_STRENGTH => {
                self.give_body(p, 100);
                self.players[p].powers[power] = 1;
                true
            }
            _ => {
                if self.players[p].powers[power] != 0 {
                    return false;
                }
                self.players[p].powers[power] = 1;
                true
            }
        }
    }

    pub fn touch_special_thing(&mut self, special: i32, toucher: i32) {
        let s = self.mobjs[special as usize];
        let t = self.mobjs[toucher as usize];
        let delta = s.z.wrapping_sub(t.z);
        if delta > t.height || delta < -8 * FRACUNIT {
            return;
        }
        let mut sound = SFX_ITEMUP;
        if t.health <= 0 {
            return;
        }
        let p = t.player as usize;
        let getpow = if self.gameversion == EXE_1_2 { SFX_ITEMUP } else { SFX_GETPOW };
        let dropped = s.flags & MF_DROPPED != 0;
        let msg: usize;
        match s.sprite {
            SPR_ARM1 => {
                if !self.give_armor(p, 1) {
                    return;
                }
                msg = T_PICKUP_GREEN_ARMOR;
            }
            SPR_ARM2 => {
                if !self.give_armor(p, 2) {
                    return;
                }
                msg = T_PICKUP_BLUE_ARMOR;
            }
            SPR_BON1 => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                let mo = pl.mo;
                self.mobjs[mo as usize].health = h;
                msg = T_PICKUP_HEALTH_BONUS;
            }
            SPR_BON2 => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > 200 {
                    pl.armorpoints = 200;
                }
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                msg = T_PICKUP_ARMOR_BONUS;
            }
            SPR_SOUL => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                let mo = pl.mo;
                self.mobjs[mo as usize].health = h;
                msg = T_PICKUP_SOULSPHERE;
                sound = getpow;
            }
            SPR_MEGA => {
                if self.gamemode != COMMERCIAL {
                    return;
                }
                self.players[p].health = 200;
                let mo = self.players[p].mo;
                self.mobjs[mo as usize].health = 200;
                self.give_armor(p, 2);
                msg = T_PICKUP_MEGASPHERE;
                sound = getpow;
            }
            SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU => {
                let (card, m) = match s.sprite {
                    SPR_BKEY => (IT_BLUECARD, T_PICKUP_BLUE_KEYCARD),
                    SPR_YKEY => (IT_YELLOWCARD, T_PICKUP_YELLOW_KEYCARD),
                    SPR_RKEY => (IT_REDCARD, T_PICKUP_RED_KEYCARD),
                    SPR_BSKU => (IT_BLUESKULL, T_PICKUP_BLUE_SKULL_KEY),
                    SPR_YSKU => (IT_YELLOWSKULL, T_PICKUP_YELLOW_SKULL_KEY),
                    _ => (IT_REDSKULL, T_PICKUP_RED_SKULL_KEY),
                };
                if !self.players[p].cards[card] {
                    self.players[p].message = m as i32;
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
                msg = usize::MAX;
            }
            SPR_STIM => {
                if !self.give_body(p, 10) {
                    return;
                }
                msg = T_PICKUP_STIMPACK;
            }
            SPR_MEDI => {
                if !self.give_body(p, 25) {
                    return;
                }
                msg = if self.players[p].health < 25 { T_PICKUP_MEDIKIT_WHEN_BADLY_HURT } else { T_PICKUP_MEDIKIT };
            }
            SPR_PINV => {
                if !self.give_power(p, PW_INVULNERABILITY) {
                    return;
                }
                msg = T_PICKUP_INVULNERABILITY;
                sound = getpow;
            }
            SPR_PSTR => {
                if !self.give_power(p, PW_STRENGTH) {
                    return;
                }
                msg = T_PICKUP_BERSERK_PACK;
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = getpow;
            }
            SPR_PINS => {
                if !self.give_power(p, PW_INVISIBILITY) {
                    return;
                }
                msg = T_PICKUP_PARTIAL_INVISIBILITY;
                sound = getpow;
            }
            SPR_SUIT => {
                if !self.give_power(p, PW_IRONFEET) {
                    return;
                }
                msg = T_PICKUP_RADIATION_SUIT;
                sound = getpow;
            }
            SPR_PMAP => {
                if !self.give_power(p, PW_ALLMAP) {
                    return;
                }
                msg = T_PICKUP_COMPUTER_MAP;
                sound = getpow;
            }
            SPR_PVIS => {
                if !self.give_power(p, PW_INFRARED) {
                    return;
                }
                msg = T_PICKUP_LIGHT_VISOR;
                sound = getpow;
            }
            SPR_CLIP => {
                if !self.give_ammo(p, AM_CLIP, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = T_PICKUP_CLIP;
            }
            SPR_AMMO => {
                if !self.give_ammo(p, AM_CLIP, 5) {
                    return;
                }
                msg = T_PICKUP_BOX_OF_BULLETS;
            }
            SPR_ROCK => {
                if !self.give_ammo(p, AM_MISL, 1) {
                    return;
                }
                msg = T_PICKUP_ROCKET;
            }
            SPR_BROK => {
                if !self.give_ammo(p, AM_MISL, 5) {
                    return;
                }
                msg = T_PICKUP_BOX_OF_ROCKETS;
            }
            SPR_CELL => {
                if !self.give_ammo(p, AM_CELL, 1) {
                    return;
                }
                msg = T_PICKUP_ENERGY_CELL;
            }
            SPR_CELP => {
                if !self.give_ammo(p, AM_CELL, 5) {
                    return;
                }
                msg = T_PICKUP_CELL_PACK;
            }
            SPR_SHEL => {
                if !self.give_ammo(p, AM_SHELL, 1) {
                    return;
                }
                msg = T_PICKUP_SHELLS;
            }
            SPR_SBOX => {
                if !self.give_ammo(p, AM_SHELL, 5) {
                    return;
                }
                msg = T_PICKUP_BOX_OF_SHELLS;
            }
            SPR_BPAK => {
                if !self.players[p].backpack {
                    for i in 0..NUMAMMO {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..NUMAMMO {
                    self.give_ammo(p, i as i32, 1);
                }
                msg = T_PICKUP_BACKPACK;
            }
            SPR_BFUG => {
                if !self.give_weapon(p, WP_BFG, false) {
                    return;
                }
                msg = T_PICKUP_BFG;
                sound = SFX_WPNUP;
            }
            SPR_MGUN => {
                if !self.give_weapon(p, WP_CHAINGUN, dropped) {
                    return;
                }
                msg = T_PICKUP_CHAINGUN;
                sound = SFX_WPNUP;
            }
            SPR_CSAW => {
                if !self.give_weapon(p, WP_CHAINSAW, false) {
                    return;
                }
                msg = T_PICKUP_CHAINSAW;
                sound = SFX_WPNUP;
            }
            SPR_LAUN => {
                if !self.give_weapon(p, WP_MISSILE, false) {
                    return;
                }
                msg = T_PICKUP_ROCKET_LAUNCHER;
                sound = SFX_WPNUP;
            }
            SPR_PLAS => {
                if !self.give_weapon(p, WP_PLASMA, false) {
                    return;
                }
                msg = T_PICKUP_PLASMA_RIFLE;
                sound = SFX_WPNUP;
            }
            SPR_SHOT => {
                if !self.give_weapon(p, WP_SHOTGUN, dropped) {
                    return;
                }
                msg = T_PICKUP_SHOTGUN;
                sound = SFX_WPNUP;
            }
            SPR_SGN2 => {
                if !self.give_weapon(p, WP_SUPERSHOTGUN, dropped) {
                    return;
                }
                msg = T_PICKUP_SUPER_SHOTGUN;
                sound = SFX_WPNUP;
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if msg != usize::MAX {
            self.players[p].message = msg as i32;
        }
        if s.flags & MF_COUNTS_AS_ITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound_mobj(-1, sound);
        }
    }

    pub fn kill_mobj(&mut self, source: i32, target: i32) {
        let t = target as usize;
        self.mobjs[t].flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
        if self.mobjs[t].type_ != MT_LOST_SOUL {
            self.mobjs[t].flags &= !MF_NO_GRAVITY;
        }
        self.mobjs[t].flags |= MF_CORPSE | MF_CROSSES_LEDGES;
        self.mobjs[t].height >>= 2;
        let tplayer = self.mobjs[t].player;
        let splayer = if source >= 0 { self.mobjs[source as usize].player } else { -1 };
        if self.io.log_events && tplayer >= 0 {
            eprintln!("tic {}: player {} died (leveltime {})", self.gametic, tplayer, self.leveltime);
        }
        if splayer >= 0 {
            if self.mobjs[t].flags & MF_COUNTS_AS_KILL != 0 {
                self.players[splayer as usize].killcount += 1;
            }
            if tplayer >= 0 {
                self.players[splayer as usize].frags[tplayer as usize] += 1;
            }
        } else if !self.netgame && self.mobjs[t].flags & MF_COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if tplayer >= 0 {
            let tp = tplayer as usize;
            if source < 0 {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[t].flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let info = self.mobjinfo[self.mobjs[t].type_ as usize];
        if self.mobjs[t].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.rng.p() & 3;
        self.mobjs[t].tics -= r;
        if self.mobjs[t].tics < 1 {
            self.mobjs[t].tics = 1;
        }
        let item = match self.mobjs[t].type_ {
            MT_SS_SOLDIER | MT_ZOMBIEMAN => MT_CLIP,
            MT_SHOTGUN_GUY => MT_SHOTGUN_PICKUP,
            MT_CHAINGUNNER => MT_CHAINGUN_PICKUP,
            _ => return,
        };
        if self.gameversion == EXE_CHEX {
            return;
        }
        let (x, y) = (self.mobjs[t].x, self.mobjs[t].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: i32, inflictor: i32, source: i32, damage: i32) {
        let t = target as usize;
        let mut damage = damage;
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.mobjs[t].health <= 0 {
            return;
        }
        if self.mobjs[t].flags & MF_CHARGING != 0 {
            self.mobjs[t].momx = 0;
            self.mobjs[t].momy = 0;
            self.mobjs[t].momz = 0;
        }
        let player = self.mobjs[t].player;
        if player >= 0 && self.gameskill == SK_BABY {
            damage >>= 1;
        }
        let saw = source >= 0 && {
            let sp = self.mobjs[source as usize].player;
            sp >= 0 && self.players[sp as usize].readyweapon == WP_CHAINSAW
        };
        if inflictor >= 0 && self.mobjs[t].flags & MF_NO_CLIPPING == 0 && !saw {
            let inf = self.mobjs[inflictor as usize];
            let mut ang = point_to_angle2(inf.x, inf.y, self.mobjs[t].x, self.mobjs[t].y);
            let mass = self.mobjinfo[self.mobjs[t].type_ as usize].mass;
            let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
            thrust = if mass != 0 { thrust.wrapping_div(mass) } else { 0 };
            if damage < 40 && damage > self.mobjs[t].health && self.mobjs[t].z.wrapping_sub(inf.z) > 64 * FRACUNIT && (self.rng.p() & 1) != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let fa = fine_of(ang);
            self.mobjs[t].momx = self.mobjs[t].momx.wrapping_add(fixed_mul(thrust, finecosine(fa)));
            self.mobjs[t].momy = self.mobjs[t].momy.wrapping_add(fixed_mul(thrust, finesine(fa)));
        }
        if player >= 0 {
            let p = player as usize;
            let sec = self.mobjs[t].sector as usize;
            if self.sectors[sec].special == 11 && damage >= self.mobjs[t].health {
                damage = self.mobjs[t].health - 1;
            }
            if damage < 1000 && (self.players[p].cheats & CF_GODMODE != 0 || self.players[p].powers[PW_INVULNERABILITY] != 0) {
                return;
            }
            let pl = &mut self.players[p];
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
            if pl.health < 0 {
                pl.health = 0;
            }
            pl.attacker = source;
            pl.damagecount += damage;
            if pl.damagecount > 100 {
                pl.damagecount = 100;
            }
        }
        self.mobjs[t].health -= damage;
        if self.mobjs[t].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.mobjinfo[self.mobjs[t].type_ as usize];
        if self.rng.p() < info.painchance && self.mobjs[t].flags & MF_CHARGING == 0 {
            self.mobjs[t].flags |= MF_JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[t].reactiontime = 0;
        let src_ok = source >= 0 && (source != target || self.gameversion < EXE_1_5) && self.mobjs[source as usize].type_ != MT_ARCH_VILE;
        if (self.mobjs[t].threshold == 0 || self.mobjs[t].type_ == MT_ARCH_VILE) && src_ok {
            self.mobjs[t].target = source;
            self.mobjs[t].threshold = 100;
            if self.mobjs[t].state == info.spawnstate && info.seestate != 0 {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }
}
