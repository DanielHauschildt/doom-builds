//! Items, damage and death (chapter 07 §4-§7), with VARIANT §6.
use super::*;
use super::mobj::*;
use crate::data::tables::*;

const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const BONUSADD: i32 = 6;

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo >= 4 { return false; }
        let pl = &mut self.players[p];
        if pl.ammo[ammo] == pl.maxammo[ammo] { return false; }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if self.skill == 0 || self.skill == 4 { num <<= 1; }
        let oldammo = pl.ammo[ammo];
        pl.ammo[ammo] += num;
        if pl.ammo[ammo] > pl.maxammo[ammo] { pl.ammo[ammo] = pl.maxammo[ammo]; }
        if oldammo != 0 { return true; }
        match ammo {
            AM_CLIP => if pl.readyweapon == WP_FIST { pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL }; },
            AM_SHELL => if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN] { pl.pendingweapon = WP_SHOTGUN; },
            AM_CELL => if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_PLASMA] { pl.pendingweapon = WP_PLASMA; },
            AM_MISL => if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE] { pl.pendingweapon = WP_MISSILE; },
            _ => {}
        }
        true
    }

    pub fn give_weapon(&mut self, p: usize, weapon: usize, dropped: bool) -> bool {
        let ammo = self.info.weapons[weapon].ammo as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon] { return false; }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon] = true;
            self.give_ammo(p, ammo, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer { self.start_sound(None, SFX_WPNUP); }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon] { false } else {
            self.players[p].weaponowned[weapon] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        if self.players[p].health >= 100 { return false; }
        self.players[p].health = (self.players[p].health + num).min(100);
        let h = self.players[p].health;
        if let Some(mo) = self.players[p].mo { self.mo_mut(mo).health = h; }
        true
    }

    fn give_armor(&mut self, p: usize, t: i32) -> bool {
        let hits = t * 100;
        if self.players[p].armorpoints >= hits { return false; }
        self.players[p].armortype = t;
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
            PW_INVULNERABILITY => { self.players[p].powers[power] = 30 * 35; true }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = 60 * 35;
                if let Some(mo) = self.players[p].mo { self.mo_mut(mo).flags |= MF_SHADOWED; }
                true
            }
            PW_INFRARED => { self.players[p].powers[power] = 120 * 35; true }
            PW_IRONFEET => { self.players[p].powers[power] = 60 * 35; true }
            PW_STRENGTH => { self.give_body(p, 100); self.players[p].powers[power] = 1; true }
            _ => { if self.players[p].powers[power] != 0 { return false; } self.players[p].powers[power] = 1; true }
        }
    }

    /// §5.1 touching an item.
    pub fn touch_special_thing(&mut self, special: Id, toucher: Id) {
        let delta = self.mo(special).z.wrapping_sub(self.mo(toucher).z);
        if delta > self.mo(toucher).height || delta < -8 * FRACUNIT { return; }
        let Some(p) = self.mo(toucher).player else { return };
        if self.mo(toucher).health <= 0 { return; }
        let mut sound = SFX_ITEMUP;
        let dropped = self.mo(special).flags & MF_DROPPED != 0;
        let spr = SPRITE_NAMES.get(self.mo(special).sprite as usize).copied().unwrap_or("");
        let msg: &str;
        match spr {
            "ARM1" => { if !self.give_armor(p, 1) { return; } msg = "pickup green armor"; }
            "ARM2" => { if !self.give_armor(p, 2) { return; } msg = "pickup blue armor"; }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health = (pl.health + 1).min(200);
                let h = pl.health;
                if let Some(mo) = self.players[p].mo { self.mo_mut(mo).health = h; }
                msg = "pickup health bonus";
            }
            "BON2" => {
                let pl = &mut self.players[p];
                pl.armorpoints = (pl.armorpoints + 1).min(200);
                if pl.armortype == 0 { pl.armortype = 1; }
                msg = "pickup armor bonus";
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health = (pl.health + 100).min(200);
                let h = pl.health;
                if let Some(mo) = self.players[p].mo { self.mo_mut(mo).health = h; }
                msg = "pickup soulsphere";
                sound = SFX_GETPOW;
            }
            "MEGA" => {
                if self.gamemode != GameMode::Commercial { return; }
                self.players[p].health = 200;
                if let Some(mo) = self.players[p].mo { self.mo_mut(mo).health = 200; }
                self.give_armor(p, 2);
                msg = "pickup megasphere";
                sound = SFX_GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match spr {
                    "BKEY" => (0, "pickup blue keycard"), "YKEY" => (1, "pickup yellow keycard"), "RKEY" => (2, "pickup red keycard"),
                    "BSKU" => (3, "pickup blue skull key"), "YSKU" => (4, "pickup yellow skull key"), _ => (5, "pickup red skull key"),
                };
                if !self.players[p].cards[card] { self.players[p].message = Some(self.info.text(m).to_string()); }
                self.give_card(p, card);
                if self.netgame { return; }
                self.finish_pickup(p, special, None, sound);
                return;
            }
            "STIM" => { if !self.give_body(p, 10) { return; } msg = "pickup stimpack"; }
            "MEDI" => {
                if !self.give_body(p, 25) { return; }
                msg = if self.players[p].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
            }
            "PINV" => { if !self.give_power(p, PW_INVULNERABILITY) { return; } msg = "pickup invulnerability"; sound = SFX_GETPOW; }
            "PSTR" => {
                if !self.give_power(p, PW_STRENGTH) { return; }
                msg = "pickup berserk pack";
                if self.players[p].readyweapon != WP_FIST { self.players[p].pendingweapon = WP_FIST; }
                sound = SFX_GETPOW;
            }
            "PINS" => { if !self.give_power(p, PW_INVISIBILITY) { return; } msg = "pickup partial invisibility"; sound = SFX_GETPOW; }
            "SUIT" => { if !self.give_power(p, PW_IRONFEET) { return; } msg = "pickup radiation suit"; sound = SFX_GETPOW; }
            "PMAP" => { if !self.give_power(p, PW_ALLMAP) { return; } msg = "pickup computer map"; sound = SFX_GETPOW; }
            "PVIS" => { if !self.give_power(p, PW_INFRARED) { return; } msg = "pickup light visor"; sound = SFX_GETPOW; }
            "CLIP" => { if !self.give_ammo(p, AM_CLIP, if dropped { 0 } else { 1 }) { return; } msg = "pickup clip"; }
            "AMMO" => { if !self.give_ammo(p, AM_CLIP, 5) { return; } msg = "pickup box of bullets"; }
            "ROCK" => { if !self.give_ammo(p, AM_MISL, 1) { return; } msg = "pickup rocket"; }
            "BROK" => { if !self.give_ammo(p, AM_MISL, 5) { return; } msg = "pickup box of rockets"; }
            "CELL" => { if !self.give_ammo(p, AM_CELL, 1) { return; } msg = "pickup energy cell"; }
            "CELP" => { if !self.give_ammo(p, AM_CELL, 5) { return; } msg = "pickup cell pack"; }
            "SHEL" => { if !self.give_ammo(p, AM_SHELL, 1) { return; } msg = "pickup shells"; }
            "SBOX" => { if !self.give_ammo(p, AM_SHELL, 5) { return; } msg = "pickup box of shells"; }
            "BPAK" => {
                if !self.players[p].backpack {
                    for i in 0..4 { self.players[p].maxammo[i] *= 2; }
                    self.players[p].backpack = true;
                }
                for i in 0..4 { self.give_ammo(p, i, 1); }
                msg = "pickup backpack";
            }
            "BFUG" => { if !self.give_weapon(p, WP_BFG, false) { return; } msg = "pickup BFG"; sound = SFX_WPNUP; }
            "MGUN" => { if !self.give_weapon(p, WP_CHAINGUN, dropped) { return; } msg = "pickup chaingun"; sound = SFX_WPNUP; }
            "CSAW" => { if !self.give_weapon(p, WP_CHAINSAW, false) { return; } msg = "pickup chainsaw"; sound = SFX_WPNUP; }
            "LAUN" => { if !self.give_weapon(p, WP_MISSILE, false) { return; } msg = "pickup rocket launcher"; sound = SFX_WPNUP; }
            "PLAS" => { if !self.give_weapon(p, WP_PLASMA, false) { return; } msg = "pickup plasma rifle"; sound = SFX_WPNUP; }
            "SHOT" => { if !self.give_weapon(p, WP_SHOTGUN, dropped) { return; } msg = "pickup shotgun"; sound = SFX_WPNUP; }
            "SGN2" => { if !self.give_weapon(p, WP_SUPERSHOTGUN, dropped) { return; } msg = "pickup super shotgun"; sound = SFX_WPNUP; }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        self.finish_pickup(p, special, Some(msg), sound);
    }

    fn finish_pickup(&mut self, p: usize, special: Id, msg: Option<&str>, sound: i32) {
        if let Some(m) = msg { self.players[p].message = Some(self.info.text(m).to_string()); }
        if self.mo(special).flags & MF_COUNTS_AS_ITEM != 0 { self.players[p].itemcount += 1; }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer { self.start_sound(None, sound); }
    }

    /// The player who gets the credit for an attacker (VARIANT §6: a host counts as the possessor's body).
    fn credit_player(&self, source: Option<Id>) -> Option<usize> {
        let s = source?;
        let m = self.mo(s);
        if let Some(p) = m.player { return Some(p); }
        m.possessor
    }

    /// §7 death.
    pub fn kill_mobj(&mut self, source: Option<Id>, target: Id) {
        {
            let t = self.mo_mut(target);
            t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if t.kind != MT_SKULL { t.flags &= !MF_NO_GRAVITY; }
            t.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
            t.height >>= 2;
        }
        let tflags = self.mo(target).flags;
        let tplayer = self.mo(target).player;
        if let Some(src) = source { if self.mo(src).possessor.is_some() { crate::evlog!("EV tic {} host #{} killed #{} kind {}", self.gametic, src, target, self.mo(target).kind); } }
        if self.mo(target).possessor.is_some() { crate::evlog!("EV tic {} host #{} died, source {:?}", self.gametic, target, source.map(|s| self.mo(s).kind)); }
        if let Some(sp) = self.credit_player(source) {
            if tflags & MF_COUNTS_AS_KILL != 0 { self.players[sp].killcount += 1; }
            if let Some(tp) = tplayer { self.players[sp].frags[tp] += 1; }
        } else if !self.netgame && tflags & MF_COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() { self.players[tp].frags[tp] += 1; }
            self.mo_mut(target).flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive { crate::ui::automap::stop(self); }
        }
        let info = self.info.things[self.mo(target).kind];
        if self.mo(target).health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate as usize);
        } else {
            self.set_mobj_state(target, info.deathstate as usize);
        }
        let r = self.rng.p() & 3;
        {
            let t = self.mo_mut(target);
            t.tics -= r;
            if t.tics < 1 { t.tics = 1; }
        }
        let item = match self.mo(target).kind {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => 0,
        };
        if item != 0 {
            let (x, y) = (self.mo(target).x, self.mo(target).y);
            let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
            self.mo_mut(mo).flags |= MF_DROPPED;
        }
        // VARIANT §7: the host died; the player who dies loses the host.
        self.possess_host_gone(target, true);
        if let Some(tp) = tplayer {
            if self.players[tp].host.is_some() { self.end_possession(tp); }
        }
    }

    /// §6 dealing damage.
    pub fn damage_mobj(&mut self, target: Id, inflictor: Option<Id>, source: Option<Id>, mut damage: i32) {
        if self.mo(target).flags & MF_SHOOTABLE == 0 { return; }
        if self.mo(target).health <= 0 { return; }
        if self.mo(target).flags & MF_CHARGING != 0 {
            let t = self.mo_mut(target);
            t.momx = 0; t.momy = 0; t.momz = 0;
        }
        let player = self.mo(target).player;
        let host_of = self.mo(target).possessor;
        if player.is_some() && self.skill == 0 { damage >>= 1; }
        if let Some(inf) = inflictor {
            let noclip = self.mo(target).flags & MF_NO_CLIPPING != 0;
            let saw = match source { Some(s) => match self.mo(s).player { Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW, None => false }, None => false };
            if !noclip && !saw {
                let (ix, iy, iz) = { let m = self.mo(inf); (m.x, m.y, m.z) };
                let (tx, ty, tz, th) = { let m = self.mo(target); (m.x, m.y, m.z, m.health) };
                let mut ang = point_to_angle2(ix, iy, tx, ty);
                let mass = self.info.things[self.mo(target).kind].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
                if damage < 40 && damage > th && tz.wrapping_sub(iz) > 64 * FRACUNIT && (self.rng.p() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let f = fine(ang);
                let t = self.mo_mut(target);
                t.momx = t.momx.wrapping_add(fmul(thrust, finecosine(f)));
                t.momy = t.momy.wrapping_add(fmul(thrust, finesine(f)));
            }
        }
        let mut body_hurt: Option<usize> = None;
        if let Some(p) = player {
            let sec = self.level.m.subsectors[self.mo(target).subsector].sector;
            if self.level.m.sectors[sec].special == 11 && damage >= self.mo(target).health {
                damage = self.mo(target).health - 1;
            }
            if damage < 1000 && (self.players[p].cheats & CF_GODMODE != 0 || self.players[p].powers[PW_INVULNERABILITY] != 0) {
                return;
            }
            let pl = &mut self.players[p];
            if pl.armortype != 0 {
                let mut saved = if pl.armortype == 1 { damage / 3 } else { damage / 2 };
                if pl.armorpoints <= saved { saved = pl.armorpoints; pl.armortype = 0; }
                pl.armorpoints -= saved;
                damage -= saved;
            }
            let before = pl.health;
            pl.health -= damage;
            if pl.health < 0 { pl.health = 0; }
            if pl.health < before { body_hurt = Some(p); }
            pl.attacker = source;
            pl.damagecount += damage;
            if pl.damagecount > 100 { pl.damagecount = 100; }
        }
        self.mo_mut(target).health -= damage;
        if self.mo(target).health <= 0 {
            self.kill_mobj(source, target);
        } else {
            let info = self.info.things[self.mo(target).kind];
            if self.rng.p() < info.painchance && self.mo(target).flags & MF_CHARGING == 0 {
                self.mo_mut(target).flags |= MF_JUST_HURT;
                self.set_mobj_state(target, info.painstate as usize);
            }
            self.mo_mut(target).reactiontime = 0;
            if host_of.is_none() {
                let t = self.mo(target);
                if (t.threshold == 0 || t.kind == MT_VILE) && source.is_some() && source != Some(target) && self.mo(source.unwrap()).kind != MT_VILE {
                    self.mo_mut(target).target = source;
                    self.mo_mut(target).threshold = 100;
                    let st = self.mo(target).state;
                    let info = self.info.things[self.mo(target).kind];
                    if st == info.spawnstate as usize && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate as usize);
                    }
                }
            }
        }
        // VARIANT §6: the host's wounds show on the player's screen.
        if let Some(p) = host_of {
            crate::evlog!("EV tic {} host #{} hurt {} by {:?} hp {} flash {}", self.gametic, target, damage, source.map(|s| self.mo(s).kind), self.mo(target).health, self.players[p].damagecount);
            let pl = &mut self.players[p];
            pl.damagecount = (pl.damagecount + damage).min(100);
            pl.attacker = source;
        }
        if let Some(p) = body_hurt {
            if self.players[p].host.is_some() { self.end_possession(p); }
        }
    }
}
