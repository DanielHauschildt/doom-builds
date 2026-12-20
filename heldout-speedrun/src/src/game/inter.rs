//! Getting things, touching items, damage and death (chapter 07 §4–§7).
use super::defs::*;
use super::fixed::*;
use super::level::MobjId;
use super::mobj::*;
use super::sound::sfx;
use super::tables::*;
use super::Game;

pub const BONUSADD: i32 = 6;
pub const BASETHRESHOLD: i32 = 100;
/// One load of each ammo kind (§0.2).
pub const CLIPAMMO: [i32; NUMAMMO] = [10, 4, 20, 1];
pub const MAXAMMO: [i32; NUMAMMO] = [200, 50, 300, 50];

pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;

impl Game {
    /// §4.1 P_GiveAmmo. `num` is in loads; 0 means half a load.
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if ammo < 0 || ammo as usize >= NUMAMMO {
            crate::fatal(&format!("P_GiveAmmo: bad type {}", ammo));
        }
        let a = ammo as usize;
        if self.players[p].ammo[a] == self.players[p].maxammo[a] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 {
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
        let own = pl.weaponowned;
        match ammo {
            AM_CLIP => {
                if rw == WP_FIST {
                    pl.pendingweapon = if own[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (rw == WP_FIST || rw == WP_PISTOL) && own[WP_SHOTGUN as usize] {
                    pl.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (rw == WP_FIST || rw == WP_PISTOL) && own[WP_PLASMA as usize] {
                    pl.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if rw == WP_FIST && own[WP_MISSILE as usize] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    /// §4.2 P_GiveWeapon
    pub fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let w = weapon as usize;
        let ammo = self.info.weapons[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[w] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[w] = true;
            let loads = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(p, ammo, loads);
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound(None, sfx("wpnup"));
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

    /// §4.3 P_GiveBody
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

    /// §4.3 P_GiveArmor
    pub fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
        let hits = armortype * 100;
        let pl = &mut self.players[p];
        if pl.armorpoints >= hits {
            return false;
        }
        pl.armortype = armortype;
        pl.armorpoints = hits;
        true
    }

    /// §4.3 P_GiveCard
    pub fn give_card(&mut self, p: usize, card: usize) {
        let pl = &mut self.players[p];
        if pl.cards[card] {
            return;
        }
        pl.bonuscount = BONUSADD;
        pl.cards[card] = true;
    }

    /// §4.3 P_GivePower
    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[p].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo].flags |= MF_SHADOWED;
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

    fn set_health_both(&mut self, p: usize, h: i32) {
        self.players[p].health = h;
        if let Some(mo) = self.players[p].mo {
            self.mobjs[mo].health = h;
        }
    }

    /// §5 P_TouchSpecialThing
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        let Some(p) = self.mobjs[toucher].player else { return };
        if self.mobjs[toucher].health <= 0 {
            return;
        }
        let getpow = if self.version == GameVersion::V12 { "itemup" } else { "getpow" };
        let mut sound = "itemup";
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let sprite = self.mobjs[special].sprite;
        let name = SPRNAMES.get(sprite as usize).copied().unwrap_or("");
        let msg: &str;
        macro_rules! req {
            ($e:expr) => {
                if !$e {
                    return;
                }
            };
        }
        match name {
            "ARM1" => {
                req!(self.give_armor(p, 1));
                msg = "GOTARMOR";
            }
            "ARM2" => {
                req!(self.give_armor(p, 2));
                msg = "GOTMEGA";
            }
            "BON1" => {
                let h = (self.players[p].health + 1).min(200);
                self.set_health_both(p, h);
                msg = "GOTHTHBONUS";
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
                msg = "GOTARMBONUS";
            }
            "SOUL" => {
                let h = (self.players[p].health + 100).min(200);
                self.set_health_both(p, h);
                msg = "GOTSUPER";
                sound = getpow;
            }
            "MEGA" => {
                req!(self.mode == GameMode::Commercial);
                self.set_health_both(p, 200);
                self.give_armor(p, 2);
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
                if !self.players[p].cards[card] {
                    let t = self.text(m);
                    self.message(p, t);
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
                self.finish_pickup(special, p, sound);
                return;
            }
            "STIM" => {
                req!(self.give_body(p, 10));
                msg = "GOTSTIM";
            }
            "MEDI" => {
                req!(self.give_body(p, 25));
                msg = if self.players[p].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            "PINV" => {
                req!(self.give_power(p, PW_INVULNERABILITY));
                msg = "GOTINVUL";
                sound = getpow;
            }
            "PSTR" => {
                req!(self.give_power(p, PW_STRENGTH));
                msg = "GOTBERSERK";
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = getpow;
            }
            "PINS" => {
                req!(self.give_power(p, PW_INVISIBILITY));
                msg = "GOTINVIS";
                sound = getpow;
            }
            "SUIT" => {
                req!(self.give_power(p, PW_IRONFEET));
                msg = "GOTSUIT";
                sound = getpow;
            }
            "PMAP" => {
                req!(self.give_power(p, PW_ALLMAP));
                msg = "GOTMAP";
                sound = getpow;
            }
            "PVIS" => {
                req!(self.give_power(p, PW_INFRARED));
                msg = "GOTVISOR";
                sound = getpow;
            }
            "CLIP" => {
                req!(self.give_ammo(p, AM_CLIP, if dropped { 0 } else { 1 }));
                msg = "GOTCLIP";
            }
            "AMMO" => {
                req!(self.give_ammo(p, AM_CLIP, 5));
                msg = "GOTCLIPBOX";
            }
            "ROCK" => {
                req!(self.give_ammo(p, AM_MISL, 1));
                msg = "GOTROCKET";
            }
            "BROK" => {
                req!(self.give_ammo(p, AM_MISL, 5));
                msg = "GOTROCKBOX";
            }
            "CELL" => {
                req!(self.give_ammo(p, AM_CELL, 1));
                msg = "GOTCELL";
            }
            "CELP" => {
                req!(self.give_ammo(p, AM_CELL, 5));
                msg = "GOTCELLBOX";
            }
            "SHEL" => {
                req!(self.give_ammo(p, AM_SHELL, 1));
                msg = "GOTSHELLS";
            }
            "SBOX" => {
                req!(self.give_ammo(p, AM_SHELL, 5));
                msg = "GOTSHELLBOX";
            }
            "BPAK" => {
                if !self.players[p].backpack {
                    for i in 0..NUMAMMO {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..NUMAMMO as i32 {
                    self.give_ammo(p, i, 1);
                }
                msg = "GOTBACKPACK";
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, m, usedrop) = match name {
                    "BFUG" => (WP_BFG, "GOTBFG9000", false),
                    "MGUN" => (WP_CHAINGUN, "GOTCHAINGUN", true),
                    "CSAW" => (WP_CHAINSAW, "GOTCHAINSAW", false),
                    "LAUN" => (WP_MISSILE, "GOTLAUNCHER", false),
                    "PLAS" => (WP_PLASMA, "GOTPLASMA", false),
                    "SHOT" => (WP_SHOTGUN, "GOTSHOTGUN", true),
                    _ => (WP_SUPERSHOTGUN, "GOTSHOTGUN2", true),
                };
                req!(self.give_weapon(p, w, usedrop && dropped));
                msg = m;
                sound = "wpnup";
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        let t = self.text(msg);
        self.message(p, t);
        self.finish_pickup(special, p, sound);
    }

    /// §5.1 steps 5 to 8.
    fn finish_pickup(&mut self, special: MobjId, p: usize, sound: &str) {
        if self.mobjs[special].flags & MF_COUNTS_AS_ITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound(None, sfx(sound));
        }
    }

    /// §7 P_KillMobj
    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if t.ty != MT_SKULL {
                t.flags &= !MF_NO_GRAVITY;
            }
            t.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target].flags;
        let tplayer = self.mobjs[target].player;
        match source.and_then(|s| self.mobjs[s].player) {
            Some(sp) => {
                if tflags & MF_COUNTS_AS_KILL != 0 {
                    self.players[sp].killcount += 1;
                }
                if let Some(tp) = tplayer {
                    self.players[sp].frags[tp] += 1;
                }
            }
            None => {
                if !self.netgame && tflags & MF_COUNTS_AS_KILL != 0 {
                    self.players[0].killcount += 1;
                }
            }
        }
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer {
                self.am_stop();
            }
        }
        let ty = self.mobjs[target].ty;
        let info = self.info.mobjinfo[ty];
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        let t = &mut self.mobjs[target];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
        if self.version == GameVersion::Chex {
            return;
        }
        let item = match ty {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mobjs[target].x, self.mobjs[target].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    /// §6 P_DamageMobj
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, damage: i32) {
        let mut damage = damage;
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.mobjs[target].health <= 0 {
            return;
        }
        if self.mobjs[target].flags & MF_CHARGING != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }

        // §6.1 push
        let chainsaw_attacker = source
            .and_then(|s| self.mobjs[s].player)
            .map(|sp| self.players[sp].readyweapon == WP_CHAINSAW)
            .unwrap_or(false);
        if let Some(inf) = inflictor {
            if self.mobjs[target].flags & MF_NO_CLIPPING == 0 && !chainsaw_attacker {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.info.mobjinfo[t.ty].mass;
                let prod = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
                // A mass of 0 would be a division by zero in the original.
                let mut thrust = if mass != 0 { prod.wrapping_div(mass) } else { 0 };
                if damage < 40
                    && damage > t.health
                    && t.z.wrapping_sub(iz) > 64 * FRACUNIT
                    && (self.p_random() & 1) != 0
                {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = fine(ang);
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }

        // §6.2 the player's part
        if let Some(p) = player {
            let ss = self.mobjs[target].subsector;
            let sec = self.lvl.subsectors[ss].sector;
            if self.lvl.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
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

        // pain
        let ty = self.mobjs[target].ty;
        let info = self.info.mobjinfo[ty];
        let r = self.p_random();
        if r < info.painchance && self.mobjs[target].flags & MF_CHARGING == 0 {
            self.mobjs[target].flags |= MF_JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target].reactiontime = 0;

        // revenge
        let t = &self.mobjs[target];
        if t.threshold == 0 || t.ty == MT_VILE {
            if let Some(s) = source {
                let self_ok = s != target || self.version == GameVersion::V12;
                if self_ok && self.mobjs[s].ty != MT_VILE {
                    let t = &mut self.mobjs[target];
                    t.target = Some(s);
                    t.threshold = BASETHRESHOLD;
                    if t.state == info.spawnstate && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }


}

#[allow(dead_code)]
fn _unused() -> usize {
    MAXAMMO.len()
}
