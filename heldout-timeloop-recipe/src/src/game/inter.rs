//! Items, damage and death (chapter 07 §4-§7) with the time-loop rules (variant §3.4-§3.6).
use super::mobj::*;
use super::*;
use crate::tables::*;

pub const BONUSADD: i32 = 6;
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    /// A player number > 0 while the time loop works is a ghost.
    pub fn is_ghost(&self, p: usize) -> bool {
        self.timeloop.active && p > 0
    }

    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if !(0..4).contains(&ammo) {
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
            _ => {
                if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE as usize] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
        }
        true
    }

    pub fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let am = self.info.weapons[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon as usize] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon as usize] = true;
            self.give_ammo(p, am, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound(sound::Origin::None, SFX_WPNUP);
            }
            return false;
        }
        let gaveammo = if am != AM_NOAMMO { self.give_ammo(p, am, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon as usize] {
            false
        } else {
            self.players[p].weaponowned[weapon as usize] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        if self.players[p].health >= 100 {
            return false;
        }
        self.players[p].health = (self.players[p].health + num).min(100);
        let h = self.players[p].health;
        if let Some(mo) = self.players[p].mo {
            self.mobjs[mo].health = h;
        }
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
            PW_INVULNERABILITY => self.players[p].powers[power] = INVULNTICS,
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo].flags |= MF_SHADOWED;
                }
            }
            PW_INFRARED => self.players[p].powers[power] = INFRATICS,
            PW_IRONFEET => self.players[p].powers[power] = IRONTICS,
            PW_STRENGTH => {
                self.give_body(p, 100);
                self.players[p].powers[power] = 1;
            }
            _ => {
                if self.players[p].powers[power] != 0 {
                    return false;
                }
                self.players[p].powers[power] = 1;
            }
        }
        true
    }

    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        if self.mobjs[toucher].health <= 0 {
            return;
        }
        let Some(p) = self.mobjs[toucher].player else { return };
        let ghost = self.is_ghost(p);
        let mark = if ghost { 1u8 << (p - 1) } else { 0 };
        if ghost && self.mobjs[special].ghostmarks & mark != 0 {
            return;
        }
        let getpow = if self.version == Version::V12 { SFX_ITEMUP } else { SFX_GETPOW };
        let mut sound = SFX_ITEMUP;
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let spr = SPRITE_NAMES.get(self.mobjs[special].sprite as usize).copied().unwrap_or("");
        let msg: &str;
        macro_rules! refuse {
            ($e:expr) => {
                if !$e {
                    return;
                }
            };
        }
        match spr {
            "ARM1" => {
                refuse!(self.give_armor(p, 1));
                msg = "GOTARMOR";
            }
            "ARM2" => {
                refuse!(self.give_armor(p, 2));
                msg = "GOTMEGA";
            }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health = (pl.health + 1).min(200);
                let h = pl.health;
                self.mobjs[toucher].health = h;
                msg = "GOTHTHBONUS";
            }
            "BON2" => {
                let pl = &mut self.players[p];
                pl.armorpoints = (pl.armorpoints + 1).min(200);
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                msg = "GOTARMBONUS";
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health = (pl.health + 100).min(200);
                let h = pl.health;
                self.mobjs[toucher].health = h;
                msg = "GOTSUPER";
                sound = getpow;
            }
            "MEGA" => {
                if self.mode != Mode::Commercial {
                    return;
                }
                self.players[p].health = 200;
                self.mobjs[toucher].health = 200;
                self.give_armor(p, 2);
                msg = "GOTMSPHERE";
                sound = getpow;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match spr {
                    "BKEY" => (0, "GOTBLUECARD"),
                    "YKEY" => (1, "GOTYELWCARD"),
                    "RKEY" => (2, "GOTREDCARD"),
                    "BSKU" => (3, "GOTBLUESKUL"),
                    "YSKU" => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                if ghost {
                    self.give_card(p, card);
                    self.mobjs[special].ghostmarks |= mark;
                    return;
                }
                if !self.players[p].cards[card] {
                    self.players[p].message = Some(self.info.text(m).to_string());
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
                msg = "";
            }
            "STIM" => {
                refuse!(self.give_body(p, 10));
                msg = "GOTSTIM";
            }
            "MEDI" => {
                refuse!(self.give_body(p, 25));
                msg = if self.players[p].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            "PINV" => {
                refuse!(self.give_power(p, PW_INVULNERABILITY));
                msg = "GOTINVUL";
                sound = getpow;
            }
            "PSTR" => {
                refuse!(self.give_power(p, PW_STRENGTH));
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                msg = "GOTBERSERK";
                sound = getpow;
            }
            "PINS" => {
                refuse!(self.give_power(p, PW_INVISIBILITY));
                msg = "GOTINVIS";
                sound = getpow;
            }
            "SUIT" => {
                refuse!(self.give_power(p, PW_IRONFEET));
                msg = "GOTSUIT";
                sound = getpow;
            }
            "PMAP" => {
                refuse!(self.give_power(p, PW_ALLMAP));
                msg = "GOTMAP";
                sound = getpow;
            }
            "PVIS" => {
                refuse!(self.give_power(p, PW_INFRARED));
                msg = "GOTVISOR";
                sound = getpow;
            }
            "CLIP" => {
                refuse!(self.give_ammo(p, AM_CLIP as i32, if dropped { 0 } else { 1 }));
                msg = "GOTCLIP";
            }
            "AMMO" => {
                refuse!(self.give_ammo(p, AM_CLIP as i32, 5));
                msg = "GOTCLIPBOX";
            }
            "ROCK" => {
                refuse!(self.give_ammo(p, AM_MISL as i32, 1));
                msg = "GOTROCKET";
            }
            "BROK" => {
                refuse!(self.give_ammo(p, AM_MISL as i32, 5));
                msg = "GOTROCKBOX";
            }
            "CELL" => {
                refuse!(self.give_ammo(p, AM_CELL as i32, 1));
                msg = "GOTCELL";
            }
            "CELP" => {
                refuse!(self.give_ammo(p, AM_CELL as i32, 5));
                msg = "GOTCELLBOX";
            }
            "SHEL" => {
                refuse!(self.give_ammo(p, AM_SHELL as i32, 1));
                msg = "GOTSHELLS";
            }
            "SBOX" => {
                refuse!(self.give_ammo(p, AM_SHELL as i32, 5));
                msg = "GOTSHELLBOX";
            }
            "BPAK" => {
                if !self.players[p].backpack {
                    for i in 0..4 {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(p, i, 1);
                }
                msg = "GOTBACKPACK";
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, m, d) = match spr {
                    "BFUG" => (WP_BFG, "GOTBFG9000", false),
                    "MGUN" => (WP_CHAINGUN, "GOTCHAINGUN", dropped),
                    "CSAW" => (WP_CHAINSAW, "GOTCHAINSAW", false),
                    "LAUN" => (WP_MISSILE, "GOTLAUNCHER", false),
                    "PLAS" => (WP_PLASMA, "GOTPLASMA", false),
                    "SHOT" => (WP_SHOTGUN, "GOTSHOTGUN", dropped),
                    _ => (WP_SUPERSHOTGUN, "GOTSHOTGUN2", dropped),
                };
                refuse!(self.give_weapon(p, w, d));
                msg = m;
                sound = SFX_WPNUP;
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if ghost {
            self.mobjs[special].ghostmarks |= mark;
            return;
        }
        if !msg.is_empty() {
            self.players[p].message = Some(self.info.text(msg).to_string());
        }
        if self.mobjs[special].flags & MF_COUNTSASITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound(sound::Origin::None, sound);
        }
    }

    pub fn kill_mobj(&mut self, source: MRef, target: usize) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if t.type_ != MT_LOSTSOUL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_CROSSESLEDGES;
            t.height >>= 2;
        }
        let countkill = self.mobjs[target].flags & MF_COUNTSASKILL != 0;
        let tplayer = self.mobjs[target].player;
        let splayer = source.and_then(|s| self.mobjs[s].player);
        if let Some(sp) = splayer {
            if countkill {
                if self.is_ghost(sp) {
                    self.players[0].killcount += 1;
                } else {
                    self.players[sp].killcount += 1;
                }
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
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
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
        if self.version == Version::Chex {
            return;
        }
        let item = match t.type_ {
            MT_ZOMBIEMAN | MT_SSSOLDIER => MT_CLIP,
            MT_SHOTGUNGUY => MT_SHOTGUNPICKUP,
            MT_CHAINGUNNER => MT_CHAINGUNPICKUP,
            _ => return,
        };
        let (x, y) = (t.x, t.y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: usize, inflictor: MRef, source: MRef, mut damage: i32) {
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 || self.mobjs[target].health <= 0 {
            return;
        }
        // variant §3.4: players don't hurt each other
        if let Some(s) = source {
            if self.different_player_bodies(s, target) {
                return;
            }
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
        if let Some(inf) = inflictor {
            let saw = match source.and_then(|s| self.mobjs[s].player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if self.mobjs[target].flags & MF_NOCLIPPING == 0 && !saw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.info.mobjinfo[t.type_].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT {
                    if self.rng.p_random() & 1 != 0 {
                        ang = ang.wrapping_add(ANG180);
                        thrust = thrust.wrapping_mul(4);
                    }
                }
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, cos_a(ang)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, sin_a(ang)));
            }
        }
        if let Some(p) = player {
            let sec = self.lev.subsectors[self.mobjs[target].subsector].sector;
            if self.lev.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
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
        if self.rng.p_random() < info.painchance && self.mobjs[target].flags & MF_CHARGING == 0 {
            self.mobjs[target].flags |= MF_JUSTHURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if t.threshold == 0 || t.type_ == MT_ARCHVILE {
            if let Some(s) = source {
                let selfok = self.version < Version::V15 || s != target;
                if selfok && self.mobjs[s].type_ != MT_ARCHVILE {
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
}
