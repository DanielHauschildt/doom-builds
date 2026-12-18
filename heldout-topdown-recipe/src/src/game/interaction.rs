//! Items, damage and death (chapter 07 §4–7).
use super::data::{mt, sfx};
use super::defs::*;
use super::fixed::*;
use super::sound::Origin;
use super::Game;
use super::level::MobjId;

const CLIPAMMO: [i32; NUMAMMO] = [10, 4, 20, 1];
pub const MAXAMMO: [i32; NUMAMMO] = [200, 50, 300, 50];

impl Game {
    fn give_ammo(&mut self, pn: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if ammo >= NUMAMMO {
            super::mobj::fatal_error(format!("P_GiveAmmo: bad type {}", ammo));
        }
        let skill = self.gameskill;
        let p = &mut self.players[pn];
        if p.ammo[ammo] == p.maxammo[ammo] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if skill == 0 || skill == 4 {
            num <<= 1;
        }
        let oldammo = p.ammo[ammo];
        p.ammo[ammo] += num;
        if p.ammo[ammo] > p.maxammo[ammo] {
            p.ammo[ammo] = p.maxammo[ammo];
        }
        if oldammo != 0 {
            return true;
        }
        match ammo {
            AM_CLIP => {
                if p.readyweapon == WP_FIST {
                    p.pendingweapon = if p.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_SHOTGUN] {
                    p.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_PLASMA] {
                    p.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if p.readyweapon == WP_FIST && p.weaponowned[WP_MISSILE] {
                    p.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    fn give_weapon(&mut self, pn: usize, weapon: usize, dropped: bool) -> bool {
        let ammo = self.weaponinfo[weapon].ammo as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[weapon] {
                return false;
            }
            let p = &mut self.players[pn];
            p.bonuscount += BONUSADD;
            p.weaponowned[weapon] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(pn, ammo, n);
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer {
                self.start_sound(Origin::None, sfx::WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO {
            self.give_ammo(pn, ammo, if dropped { 1 } else { 2 })
        } else {
            false
        };
        let p = &mut self.players[pn];
        let gaveweapon = if p.weaponowned[weapon] {
            false
        } else {
            p.weaponowned[weapon] = true;
            p.pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    fn give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= MAXHEALTH {
            return false;
        }
        p.health += num;
        if p.health > MAXHEALTH {
            p.health = MAXHEALTH;
        }
        let h = p.health;
        if let Some(mo) = p.mo {
            self.mobjs[mo].health = h;
        }
        true
    }

    fn give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = armortype * 100;
        if p.armorpoints >= hits {
            return false;
        }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    fn give_card(&mut self, pn: usize, card: usize) {
        let p = &mut self.players[pn];
        if p.cards[card] {
            return;
        }
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    pub fn give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[pn].powers[power] = INVULNTICS;
                return true;
            }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                if let Some(mo) = self.players[pn].mo {
                    self.mobjs[mo].flags |= MF_SHADOW;
                }
                return true;
            }
            PW_INFRARED => {
                self.players[pn].powers[power] = INFRATICS;
                return true;
            }
            PW_IRONFEET => {
                self.players[pn].powers[power] = IRONTICS;
                return true;
            }
            PW_STRENGTH => {
                self.give_body(pn, 100);
                self.players[pn].powers[power] = 1;
                return true;
            }
            _ => {}
        }
        if self.players[pn].powers[power] != 0 {
            return false;
        }
        self.players[pn].powers[power] = 1;
        true
    }

    /// Chapter 07 §5.
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        if self.mobjs[toucher].health <= 0 {
            return;
        }
        let Some(pn) = self.mobjs[toucher].player else { return };
        let mut sound = sfx::ITEMUP;
        let getpow = if self.gameversion == GameVersion::V1_2 { sfx::ITEMUP } else { sfx::GETPOW };
        let sprite = self.mobjs[special].sprite as usize;
        let name = super::data::SPRITE_NAMES.get(sprite).copied().unwrap_or("");
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let msg: &str;
        macro_rules! refuse_if {
            ($e:expr) => {
                if $e {
                    return;
                }
            };
        }
        match name {
            "ARM1" => {
                refuse_if!(!self.give_armor(pn, 1));
                msg = "GOTARMOR";
            }
            "ARM2" => {
                refuse_if!(!self.give_armor(pn, 2));
                msg = "GOTMEGA";
            }
            "BON1" => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.mobjs[mo].health = h;
                }
                msg = "GOTHTHBONUS";
            }
            "BON2" => {
                let p = &mut self.players[pn];
                p.armorpoints += 1;
                if p.armorpoints > 200 {
                    p.armorpoints = 200;
                }
                if p.armortype == 0 {
                    p.armortype = 1;
                }
                msg = "GOTARMBONUS";
            }
            "SOUL" => {
                let p = &mut self.players[pn];
                p.health += 100;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.mobjs[mo].health = h;
                }
                msg = "GOTSUPER";
                sound = getpow;
            }
            "MEGA" => {
                refuse_if!(self.gamemode != GameMode::Commercial);
                let p = &mut self.players[pn];
                p.health = 200;
                if let Some(mo) = p.mo {
                    self.mobjs[mo].health = 200;
                }
                self.give_armor(pn, 2);
                msg = "GOTMSPHERE";
                sound = getpow;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match name {
                    "BKEY" => (IT_BLUECARD, "GOTBLUECARD"),
                    "YKEY" => (IT_YELLOWCARD, "GOTYELWCARD"),
                    "RKEY" => (IT_REDCARD, "GOTREDCARD"),
                    "BSKU" => (IT_BLUESKULL, "GOTBLUESKUL"),
                    "YSKU" => (IT_YELLOWSKULL, "GOTYELWSKUL"),
                    _ => (IT_REDSKULL, "GOTREDSKULL"),
                };
                if !self.players[pn].cards[card] {
                    self.players[pn].message = Some(self.text(m));
                }
                self.give_card(pn, card);
                if self.netgame {
                    return;
                }
                self.finish_pickup(pn, special, sound, None);
                return;
            }
            "STIM" => {
                refuse_if!(!self.give_body(pn, 10));
                msg = "GOTSTIM";
            }
            "MEDI" => {
                refuse_if!(!self.give_body(pn, 25));
                msg = if self.players[pn].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            "PINV" => {
                refuse_if!(!self.give_power(pn, PW_INVULNERABILITY));
                msg = "GOTINVUL";
                sound = getpow;
            }
            "PSTR" => {
                refuse_if!(!self.give_power(pn, PW_STRENGTH));
                msg = "GOTBERSERK";
                if self.players[pn].readyweapon != WP_FIST {
                    self.players[pn].pendingweapon = WP_FIST;
                }
                sound = getpow;
            }
            "PINS" => {
                refuse_if!(!self.give_power(pn, PW_INVISIBILITY));
                msg = "GOTINVIS";
                sound = getpow;
            }
            "SUIT" => {
                refuse_if!(!self.give_power(pn, PW_IRONFEET));
                msg = "GOTSUIT";
                sound = getpow;
            }
            "PMAP" => {
                refuse_if!(!self.give_power(pn, PW_ALLMAP));
                msg = "GOTMAP";
                sound = getpow;
            }
            "PVIS" => {
                refuse_if!(!self.give_power(pn, PW_INFRARED));
                msg = "GOTVISOR";
                sound = getpow;
            }
            "CLIP" => {
                refuse_if!(!self.give_ammo(pn, AM_CLIP, if dropped { 0 } else { 1 }));
                msg = "GOTCLIP";
            }
            "AMMO" => {
                refuse_if!(!self.give_ammo(pn, AM_CLIP, 5));
                msg = "GOTCLIPBOX";
            }
            "ROCK" => {
                refuse_if!(!self.give_ammo(pn, AM_MISL, 1));
                msg = "GOTROCKET";
            }
            "BROK" => {
                refuse_if!(!self.give_ammo(pn, AM_MISL, 5));
                msg = "GOTROCKBOX";
            }
            "CELL" => {
                refuse_if!(!self.give_ammo(pn, AM_CELL, 1));
                msg = "GOTCELL";
            }
            "CELP" => {
                refuse_if!(!self.give_ammo(pn, AM_CELL, 5));
                msg = "GOTCELLBOX";
            }
            "SHEL" => {
                refuse_if!(!self.give_ammo(pn, AM_SHELL, 1));
                msg = "GOTSHELLS";
            }
            "SBOX" => {
                refuse_if!(!self.give_ammo(pn, AM_SHELL, 5));
                msg = "GOTSHELLBOX";
            }
            "BPAK" => {
                let p = &mut self.players[pn];
                if !p.backpack {
                    for i in 0..NUMAMMO {
                        p.maxammo[i] *= 2;
                    }
                    p.backpack = true;
                }
                for i in 0..NUMAMMO {
                    self.give_ammo(pn, i, 1);
                }
                msg = "GOTBACKPACK";
            }
            "BFUG" => {
                refuse_if!(!self.give_weapon(pn, WP_BFG, false));
                msg = "GOTBFG9000";
                sound = sfx::WPNUP;
            }
            "MGUN" => {
                refuse_if!(!self.give_weapon(pn, WP_CHAINGUN, dropped));
                msg = "GOTCHAINGUN";
                sound = sfx::WPNUP;
            }
            "CSAW" => {
                refuse_if!(!self.give_weapon(pn, WP_CHAINSAW, false));
                msg = "GOTCHAINSAW";
                sound = sfx::WPNUP;
            }
            "LAUN" => {
                refuse_if!(!self.give_weapon(pn, WP_MISSILE, false));
                msg = "GOTLAUNCHER";
                sound = sfx::WPNUP;
            }
            "PLAS" => {
                refuse_if!(!self.give_weapon(pn, WP_PLASMA, false));
                msg = "GOTPLASMA";
                sound = sfx::WPNUP;
            }
            "SHOT" => {
                refuse_if!(!self.give_weapon(pn, WP_SHOTGUN, dropped));
                msg = "GOTSHOTGUN";
                sound = sfx::WPNUP;
            }
            "SGN2" => {
                refuse_if!(!self.give_weapon(pn, WP_SUPERSHOTGUN, dropped));
                msg = "GOTSHOTGUN2";
                sound = sfx::WPNUP;
            }
            _ => super::mobj::fatal_error("P_SpecialThing: Unknown gettable thing".into()),
        }
        self.finish_pickup(pn, special, sound, Some(msg));
    }

    fn finish_pickup(&mut self, pn: usize, special: MobjId, sound: usize, msg: Option<&str>) {
        if let Some(m) = msg {
            self.players[pn].message = Some(self.text(m));
        }
        if self.mobjs[special].flags & MF_COUNTITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.start_sound(Origin::None, sound);
        }
    }

    /// Chapter 07 §7.
    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.kind != mt::LOST_SOUL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let countkill = self.mobjs[target].flags & MF_COUNTKILL != 0;
        let tplayer = self.mobjs[target].player;
        if let Some(sp) = source.and_then(|s| self.mobjs[s].player) {
            if countkill {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = tplayer {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && countkill {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.am.active {
                self.am_stop();
            }
        }
        let info = self.mobjinfo[self.mobjs[target].kind];
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate as usize);
        } else {
            self.set_mobj_state(target, info.deathstate as usize);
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
        let item = match t.kind {
            mt::SS_SOLDIER | mt::ZOMBIEMAN => mt::CLIP,
            mt::SHOTGUN_GUY => mt::SHOTGUN_PICKUP,
            mt::CHAINGUNNER => mt::CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (t.x, t.y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    /// Chapter 07 §6.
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
        let tplayer = self.mobjs[target].player;
        if tplayer.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let saw_attacker = source
                .and_then(|s| self.mobjs[s].player)
                .map(|sp| self.players[sp].readyweapon == WP_CHAINSAW)
                .unwrap_or(false);
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !saw_attacker {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.mobjinfo[t.kind].mass;
                let mut thrust = if mass != 0 {
                    damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass
                } else {
                    0
                };
                if damage < 40
                    && damage > t.health
                    && t.z.wrapping_sub(iz) > 64 * FRACUNIT
                    && self.rng.p_random() & 1 != 0
                {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, cos_a(ang)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, sin_a(ang)));
            }
        }
        if let Some(pn) = tplayer {
            let sec = self.mo_sector(target);
            if self.map.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
            }
            let p = &self.players[pn];
            if damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
                return;
            }
            let p = &mut self.players[pn];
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
            if p.health < 0 {
                p.health = 0;
            }
            p.attacker = source;
            p.damagecount += damage;
            if p.damagecount > 100 {
                p.damagecount = 100;
            }
        }
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let painchance = self.mobjinfo[self.mobjs[target].kind].painchance;
        if self.rng.p_random() < painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            let ps = self.mobjinfo[self.mobjs[target].kind].painstate as usize;
            self.set_mobj_state(target, ps);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if t.threshold == 0 || t.kind == mt::ARCH_VILE {
            if let Some(s) = source {
                let self_ok = s != target || self.gameversion == GameVersion::V1_2;
                if self_ok && self.mobjs[s].kind != mt::ARCH_VILE {
                    let t = &mut self.mobjs[target];
                    t.target = Some(s);
                    t.threshold = BASETHRESHOLD;
                    let info = self.mobjinfo[t.kind];
                    if t.state == info.spawnstate as usize && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate as usize);
                    }
                }
            }
        }
    }
}
