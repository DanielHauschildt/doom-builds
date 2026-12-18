//! Items, damage and death (chapter 07 §4-7) with the variant's rules (VARIANT §4, §5).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::wad::fatal;

const BONUSADD: i32 = 6;

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo < 0 || ammo as usize >= NUMAMMO { return false; }
        let a = ammo as usize;
        if self.players[p].ammo[a] == self.players[p].maxammo[a] { return false; }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 { num <<= 1; }
        let pl = &mut self.players[p];
        let oldammo = pl.ammo[a];
        pl.ammo[a] += num;
        if pl.ammo[a] > pl.maxammo[a] { pl.ammo[a] = pl.maxammo[a]; }
        if oldammo != 0 { return true; }
        match a {
            AM_CLIP => { if pl.readyweapon == WP_FIST { pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL }; } }
            AM_SHELL => { if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN] { pl.pendingweapon = WP_SHOTGUN; } }
            AM_CELL => { if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_PLASMA] { pl.pendingweapon = WP_PLASMA; } }
            AM_MISL => { if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE] { pl.pendingweapon = WP_MISSILE; } }
            _ => {}
        }
        true
    }

    fn give_weapon(&mut self, p: usize, weapon: usize, dropped: bool) -> bool {
        let am = self.weaponinfo[weapon].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon] { return false; }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon] = true;
            if self.deathmatch != 0 { self.give_ammo(p, am, 5); } else { self.give_ammo(p, am, 2); }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer { self.start_sound(SoundOrigin::None, SFX_WPNUP); }
            return false;
        }
        let gaveammo = if am != AM_NOAMMO { self.give_ammo(p, am, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon] { false } else {
            self.players[p].weaponowned[weapon] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        if self.players[p].health >= MAXHEALTH { return false; }
        self.players[p].health += num;
        if self.players[p].health > MAXHEALTH { self.players[p].health = MAXHEALTH; }
        let h = self.players[p].health;
        if let Some(m) = self.players[p].mo { self.mobjs[m].health = h; }
        true
    }

    fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
        let hits = armortype * 100;
        if self.players[p].armorpoints >= hits { return false; }
        self.players[p].armortype = armortype;
        self.players[p].armorpoints = hits;
        true
    }

    fn give_card(&mut self, p: usize, card: usize) {
        if self.players[p].cards[card] { return; }
        self.players[p].bonuscount = BONUSADD;
        self.players[p].cards[card] = true;
    }

    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => { self.players[p].powers[power] = INVULNTICS; true }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(m) = self.players[p].mo { self.mobjs[m].flags |= MF_SHADOW; }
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

    /// P_TouchSpecialThing
    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT { return; }
        let Some(p) = self.mobjs[toucher].player else { return; };
        if self.mobjs[toucher].health <= 0 { return; }
        let mut sound = SFX_ITEMUP;
        let spr = SPRNAMES[self.mobjs[special].sprite as usize];
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let msg: &str;
        macro_rules! req { ($e:expr) => { if !$e { return; } } }
        match spr {
            "ARM1" => { req!(self.give_armor(p, 1)); msg = "pickup green armor"; }
            "ARM2" => { req!(self.give_armor(p, 2)); msg = "pickup blue armor"; }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 { pl.health = 200; }
                let h = pl.health;
                self.mobjs[toucher].health = h;
                msg = "pickup health bonus";
            }
            "BON2" => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > 200 { pl.armorpoints = 200; }
                if pl.armortype == 0 { pl.armortype = 1; }
                msg = "pickup armor bonus";
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 { pl.health = 200; }
                let h = pl.health;
                self.mobjs[toucher].health = h;
                msg = "pickup soulsphere";
                sound = SFX_GETPOW;
            }
            "MEGA" => {
                if self.gamemode != GameMode::Commercial { return; }
                self.players[p].health = 200;
                self.mobjs[toucher].health = 200;
                self.give_armor(p, 2);
                msg = "pickup megasphere";
                sound = SFX_GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match spr {
                    "BKEY" => (IT_BLUECARD, "pickup blue keycard"),
                    "YKEY" => (IT_YELLOWCARD, "pickup yellow keycard"),
                    "RKEY" => (IT_REDCARD, "pickup red keycard"),
                    "BSKU" => (IT_BLUESKULL, "pickup blue skull key"),
                    "YSKU" => (IT_YELLOWSKULL, "pickup yellow skull key"),
                    _ => (IT_REDSKULL, "pickup red skull key"),
                };
                if !self.players[p].cards[card] { self.players[p].message = Some(self.text(m)); }
                self.give_card(p, card);
                if self.netgame { return; }
                self.finish_pickup(p, special, sound);
                return;
            }
            "STIM" => { req!(self.give_body(p, 10)); msg = "pickup stimpack"; }
            "MEDI" => {
                req!(self.give_body(p, 25));
                msg = if self.players[p].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
            }
            "PINV" => { req!(self.give_power(p, PW_INVULNERABILITY)); msg = "pickup invulnerability"; sound = SFX_GETPOW; }
            "PSTR" => {
                req!(self.give_power(p, PW_STRENGTH));
                msg = "pickup berserk pack";
                if self.players[p].readyweapon != WP_FIST { self.players[p].pendingweapon = WP_FIST; }
                sound = SFX_GETPOW;
            }
            "PINS" => { req!(self.give_power(p, PW_INVISIBILITY)); msg = "pickup partial invisibility"; sound = SFX_GETPOW; }
            "SUIT" => { req!(self.give_power(p, PW_IRONFEET)); msg = "pickup radiation suit"; sound = SFX_GETPOW; }
            "PMAP" => { req!(self.give_power(p, PW_ALLMAP)); msg = "pickup computer map"; sound = SFX_GETPOW; }
            "PVIS" => { req!(self.give_power(p, PW_INFRARED)); msg = "pickup light visor"; sound = SFX_GETPOW; }
            "CLIP" => { req!(self.give_ammo(p, AM_CLIP as i32, if dropped { 0 } else { 1 })); msg = "pickup clip"; }
            "AMMO" => { req!(self.give_ammo(p, AM_CLIP as i32, 5)); msg = "pickup box of bullets"; }
            "ROCK" => { req!(self.give_ammo(p, AM_MISL as i32, 1)); msg = "pickup rocket"; }
            "BROK" => { req!(self.give_ammo(p, AM_MISL as i32, 5)); msg = "pickup box of rockets"; }
            "CELL" => { req!(self.give_ammo(p, AM_CELL as i32, 1)); msg = "pickup energy cell"; }
            "CELP" => { req!(self.give_ammo(p, AM_CELL as i32, 5)); msg = "pickup cell pack"; }
            "SHEL" => { req!(self.give_ammo(p, AM_SHELL as i32, 1)); msg = "pickup shells"; }
            "SBOX" => { req!(self.give_ammo(p, AM_SHELL as i32, 5)); msg = "pickup box of shells"; }
            "BPAK" => {
                if !self.players[p].backpack {
                    for i in 0..NUMAMMO { self.players[p].maxammo[i] *= 2; }
                    self.players[p].backpack = true;
                }
                for i in 0..NUMAMMO { self.give_ammo(p, i as i32, 1); }
                msg = "pickup backpack";
            }
            "BFUG" => { req!(self.give_weapon(p, WP_BFG, false)); msg = "pickup BFG"; sound = SFX_WPNUP; }
            "MGUN" => { req!(self.give_weapon(p, WP_CHAINGUN, dropped)); msg = "pickup chaingun"; sound = SFX_WPNUP; }
            "CSAW" => { req!(self.give_weapon(p, WP_CHAINSAW, false)); msg = "pickup chainsaw"; sound = SFX_WPNUP; }
            "LAUN" => { req!(self.give_weapon(p, WP_MISSILE, false)); msg = "pickup rocket launcher"; sound = SFX_WPNUP; }
            "PLAS" => { req!(self.give_weapon(p, WP_PLASMA, false)); msg = "pickup plasma rifle"; sound = SFX_WPNUP; }
            "SHOT" => { req!(self.give_weapon(p, WP_SHOTGUN, dropped)); msg = "pickup shotgun"; sound = SFX_WPNUP; }
            "SGN2" => { req!(self.give_weapon(p, WP_SUPERSHOTGUN, dropped)); msg = "pickup super shotgun"; sound = SFX_WPNUP; }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        }
        self.players[p].message = Some(self.text(msg));
        self.finish_pickup(p, special, sound);
    }

    fn finish_pickup(&mut self, p: usize, special: usize, sound: usize) {
        if self.mobjs[special].flags & MF_COUNTITEM != 0 { self.players[p].itemcount += 1; }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer { self.start_sound(SoundOrigin::None, sound); }
    }

    /// P_KillMobj
    pub fn kill_mobj(&mut self, source: Option<usize>, target: usize) {
        if self.mobjs[target].player.is_some() { self.trace(&format!("player mobj {} died, src {:?} type {:?}", target, source, source.map(|s| self.mobjs[s].type_))); }
        if self.variant { self.mobjs[target].movecount = 0; }
        if Game::vtrace_on() {
            let t = &self.mobjs[target];
            self.vtrace(format_args!("death {} type {} thrall {} by {:?} rnd {}", target, t.type_, t.flags & MF_THRALL != 0, source, self.rng.prndindex));
        }
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.type_ != MT_LOSTSOUL { t.flags &= !MF_NOGRAVITY; }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target].flags;
        let tplayer = self.mobjs[target].player;
        if let Some(sp) = source.and_then(|s| self.mobjs[s].player) {
            if tflags & MF_COUNTKILL != 0 { self.players[sp].killcount += 1; }
            if let Some(tp) = tplayer { self.players[sp].frags[tp] += 1; }
        } else if !self.netgame && tflags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() { self.players[tp].frags[tp] += 1; }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive { self.am_stop(); }
        }
        let info = *self.info(target);
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        {
            let t = &mut self.mobjs[target];
            t.tics -= r;
            if t.tics < 1 { t.tics = 1; }
        }
        if self.variant && self.mobjs[target].flags & MF_THRALL != 0 {
            self.vtrace(format_args!("nodrop {} type {} rnd {}", target, self.mobjs[target].type_, self.rng.prndindex));
            return;
        }
        if self.gameversion == GameVersion::Chex { return; }
        let item = match self.mobjs[target].type_ {
            MT_SSSOLDIER | MT_ZOMBIEMAN => MT_CLIP,
            MT_SHOTGUNGUY => MT_SHOTGUNPICKUP,
            MT_CHAINGUNNER => MT_CHAINGUNPICKUP,
            _ => return,
        };
        let (x, y) = (self.mobjs[target].x, self.mobjs[target].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
        self.vtrace(format_args!("drop {} item {} from {}", mo, item, target));
    }

    /// P_DamageMobj
    pub fn damage_mobj(&mut self, target: usize, inflictor: Option<usize>, source: Option<usize>, damage: i32) {
        let mut damage = damage;
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 { return; }
        if self.mobjs[target].health <= 0 { return; }
        if self.variant {
            if let Some(s) = source {
                if self.mobjs[s].flags & MF_THRALL != 0 && (self.mobjs[target].player.is_some() || self.mobjs[target].flags & MF_THRALL != 0) {
                    self.vtrace(format_args!("noharm src {} victim {} (player {}) dmg {}", s, target, self.mobjs[target].player.is_some(), damage));
                    return;
                }
            }
        }
        if self.mobjs[target].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0; t.momy = 0; t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == 0 { damage >>= 1; }
        if let Some(inf) = inflictor {
            let chainsaw = match source.and_then(|s| self.mobjs[s].player) { Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW, None => false };
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !chainsaw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.mobjinfo[t.type_].mass;
                let mut thrust = if mass != 0 { damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass } else { 0 };
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let fi = fineidx(ang);
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(fi)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(fi)));
            }
        }
        if let Some(p) = player {
            let sec = self.mo_sector(target);
            if self.level.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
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
        let pc = self.info(target).painchance;
        if self.p_random() < pc && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            let ps = self.info(target).painstate;
            self.set_mobj_state(target, ps);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if (t.threshold == 0 || t.type_ == MT_ARCHVILE) {
            if let Some(s) = source {
                if s != target && self.mobjs[s].type_ != MT_ARCHVILE {
                    let friend = self.variant && self.mobjs[target].flags & MF_THRALL != 0 && (self.mobjs[s].player.is_some() || self.mobjs[s].flags & MF_THRALL != 0);
                    if friend {
                        self.vtrace(format_args!("norevenge thrall {} hurt by {} keeps target {:?}", target, s, self.mobjs[target].target));
                    }
                    if !friend {
                        self.mobjs[target].target = Some(s);
                        self.mobjs[target].threshold = 100;
                        let info = *self.info(target);
                        if self.mobjs[target].state == info.spawnstate && info.seestate != 0 {
                            self.set_mobj_state(target, info.seestate);
                        }
                    }
                }
            }
        }
    }
}
