//! Items, damage and death (chapter 07 §4-7).

use super::data::mt;
use super::fixed::*;
use super::mobj::*;
use super::*;

const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const BONUSADD: i32 = 6;

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo < 0 || ammo as usize >= NUMAMMO {
            return false;
        }
        let a = ammo as usize;
        let skill = self.gameskill;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == SK_BABY || skill == SK_NIGHTMARE {
            num <<= 1;
        }
        let oldammo = pl.ammo[a];
        pl.ammo[a] += num;
        if pl.ammo[a] > pl.maxammo[a] {
            pl.ammo[a] = pl.maxammo[a];
        }
        if oldammo != 0 {
            return true;
        }
        match a {
            AM_CLIP => {
                if pl.readyweapon == WP_FIST {
                    pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN as usize] {
                    pl.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_PLASMA as usize] {
                    pl.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE as usize] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let wa = self.info.weapons[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon as usize] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon as usize] = true;
            if self.deathmatch != 0 {
                self.give_ammo(p, wa, 5);
            } else {
                self.give_ammo(p, wa, 2);
            }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound(SoundOrigin::None, sfx::WPNUP);
            }
            return false;
        }
        let gaveammo = if wa != AM_NOAMMO { self.give_ammo(p, wa, if dropped { 1 } else { 2 }) } else { false };
        let pl = &mut self.players[p];
        let gaveweapon = if pl.weaponowned[weapon as usize] {
            false
        } else {
            pl.weaponowned[weapon as usize] = true;
            pl.pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= MAXHEALTH {
            return false;
        }
        pl.health += num;
        if pl.health > MAXHEALTH {
            pl.health = MAXHEALTH;
        }
        let h = pl.health;
        if let Some(mo) = pl.mo {
            self.mobjs[mo].health = h;
        }
        true
    }

    fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
        let pl = &mut self.players[p];
        let hits = armortype * 100;
        if pl.armorpoints >= hits {
            return false;
        }
        pl.armortype = armortype;
        pl.armorpoints = hits;
        true
    }

    fn give_card(&mut self, p: usize, card: usize) {
        let pl = &mut self.players[p];
        if pl.cards[card] {
            return;
        }
        pl.bonuscount = BONUSADD;
        pl.cards[card] = true;
    }

    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[p].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo].flags |= MF_SHADOW;
                }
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

    /// Touching an item (chapter 07 §5).
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        let p = match self.mobjs[toucher].player {
            Some(p) => p,
            None => return,
        };
        if self.mobjs[toucher].health <= 0 {
            return;
        }
        let mut sound = sfx::ITEMUP;
        let sprite = self.mobjs[special].sprite;
        let name = data::SPRITE_NAMES.get(sprite as usize).cloned().unwrap_or("");
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let msg: &str;
        match name {
            "ARM1" => {
                if !self.give_armor(p, 1) {
                    return;
                }
                msg = "pickup green armor";
            }
            "ARM2" => {
                if !self.give_armor(p, 2) {
                    return;
                }
                msg = "pickup blue armor";
            }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo].health = h;
                }
                msg = "pickup health bonus";
            }
            "BON2" => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > 200 {
                    pl.armorpoints = 200;
                }
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                msg = "pickup armor bonus";
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                if let Some(mo) = pl.mo {
                    self.mobjs[mo].health = h;
                }
                msg = "pickup soulsphere";
                sound = sfx::GETPOW;
            }
            "MEGA" => {
                if self.gamemode != GameMode::Commercial {
                    return;
                }
                self.players[p].health = 200;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo].health = 200;
                }
                self.give_armor(p, 2);
                msg = "pickup megasphere";
                sound = sfx::GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match name {
                    "BKEY" => (0, "pickup blue keycard"),
                    "YKEY" => (1, "pickup yellow keycard"),
                    "RKEY" => (2, "pickup red keycard"),
                    "BSKU" => (3, "pickup blue skull key"),
                    "YSKU" => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !self.players[p].cards[card] {
                    let t = self.text(m);
                    self.player_message(p, &t);
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
                msg = "";
            }
            "STIM" => {
                if !self.give_body(p, 10) {
                    return;
                }
                msg = "pickup stimpack";
            }
            "MEDI" => {
                if !self.give_body(p, 25) {
                    return;
                }
                msg = if self.players[p].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
            }
            "PINV" => {
                if !self.give_power(p, PW_INVULNERABILITY) {
                    return;
                }
                msg = "pickup invulnerability";
                sound = sfx::GETPOW;
            }
            "PSTR" => {
                if !self.give_power(p, PW_STRENGTH) {
                    return;
                }
                msg = "pickup berserk pack";
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = sfx::GETPOW;
            }
            "PINS" => {
                if !self.give_power(p, PW_INVISIBILITY) {
                    return;
                }
                msg = "pickup partial invisibility";
                sound = sfx::GETPOW;
            }
            "SUIT" => {
                if !self.give_power(p, PW_IRONFEET) {
                    return;
                }
                msg = "pickup radiation suit";
                sound = sfx::GETPOW;
            }
            "PMAP" => {
                if !self.give_power(p, PW_ALLMAP) {
                    return;
                }
                msg = "pickup computer map";
                sound = sfx::GETPOW;
            }
            "PVIS" => {
                if !self.give_power(p, PW_INFRARED) {
                    return;
                }
                msg = "pickup light visor";
                sound = sfx::GETPOW;
            }
            "CLIP" => {
                if !self.give_ammo(p, AM_CLIP as i32, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = "pickup clip";
            }
            "AMMO" => {
                if !self.give_ammo(p, AM_CLIP as i32, 5) {
                    return;
                }
                msg = "pickup box of bullets";
            }
            "ROCK" => {
                if !self.give_ammo(p, AM_MISL as i32, 1) {
                    return;
                }
                msg = "pickup rocket";
            }
            "BROK" => {
                if !self.give_ammo(p, AM_MISL as i32, 5) {
                    return;
                }
                msg = "pickup box of rockets";
            }
            "CELL" => {
                if !self.give_ammo(p, AM_CELL as i32, 1) {
                    return;
                }
                msg = "pickup energy cell";
            }
            "CELP" => {
                if !self.give_ammo(p, AM_CELL as i32, 5) {
                    return;
                }
                msg = "pickup cell pack";
            }
            "SHEL" => {
                if !self.give_ammo(p, AM_SHELL as i32, 1) {
                    return;
                }
                msg = "pickup shells";
            }
            "SBOX" => {
                if !self.give_ammo(p, AM_SHELL as i32, 5) {
                    return;
                }
                msg = "pickup box of shells";
            }
            "BPAK" => {
                if !self.players[p].backpack {
                    for i in 0..NUMAMMO {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..NUMAMMO {
                    self.give_ammo(p, i as i32, 1);
                }
                msg = "pickup backpack";
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, d, m) = match name {
                    "BFUG" => (WP_BFG, false, "pickup BFG"),
                    "MGUN" => (WP_CHAINGUN, dropped, "pickup chaingun"),
                    "CSAW" => (WP_CHAINSAW, false, "pickup chainsaw"),
                    "LAUN" => (WP_MISSILE, false, "pickup rocket launcher"),
                    "PLAS" => (WP_PLASMA, false, "pickup plasma rifle"),
                    "SHOT" => (WP_SHOTGUN, dropped, "pickup shotgun"),
                    _ => (WP_SUPERSHOTGUN, dropped, "pickup super shotgun"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                msg = m;
                sound = sfx::WPNUP;
            }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() {
            let t = self.text(msg);
            self.player_message(p, &t);
        }
        if self.mobjs[special].flags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    /// Death (chapter 07 §7).
    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.type_ != mt::LOST_SOUL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target].flags;
        let tplayer = self.mobjs[target].player;
        let splayer = source.and_then(|s| self.mobjs[s].player);
        if let Some(sp) = splayer {
            if tflags & MF_COUNTKILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = tplayer {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && tflags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer {
                self.automap_close_request = true;
            }
        }
        let info = self.info.mobjinfo[self.mobjs[target].type_];
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.rng.p_random() & 3;
        let t = &mut self.mobjs[target];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
        if self.gameversion == GameVersion::Chex {
            return;
        }
        let item = match t.type_ {
            mt::SS_SOLDIER | mt::ZOMBIEMAN => mt::CLIP,
            mt::SHOTGUN_GUY => mt::SHOTGUN_PICKUP,
            mt::CHAINGUNNER => mt::CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (t.x, t.y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    /// Dealing damage (chapter 07 §6).
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.mobjs[target].health <= 0 {
            return;
        }
        if self.mobjs[target].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == SK_BABY {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let saw = match source.and_then(|s| self.mobjs[s].player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !saw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.info.mobjinfo[t.type_].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.rng.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = fine(ang);
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(p) = player {
            let sec = self.mo_sector(target);
            if self.level.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
            }
            let pl = &mut self.players[p];
            if damage < 1000 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVULNERABILITY] != 0) {
                return;
            }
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
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.info.mobjinfo[self.mobjs[target].type_];
        if self.rng.p_random() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if (t.threshold == 0 || t.type_ == mt::ARCH_VILE) && source.is_some() {
            let s = source.unwrap();
            let self_ok = s != target || self.gameversion <= GameVersion::V1_2;
            if self_ok && self.mobjs[s].type_ != mt::ARCH_VILE {
                let t = &mut self.mobjs[target];
                t.target = Some(s);
                t.threshold = 100;
                if t.state == info.spawnstate && info.seestate != 0 {
                    self.set_mobj_state(target, info.seestate);
                }
            }
        }
    }
}
