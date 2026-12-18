//! Items, damage and death (chapter 07 §4-§7, VARIANT §5).
use crate::fixed::*;
use crate::game::mobj::*;
use crate::game::types::*;
use crate::game::{Game, UiEvent};
use crate::tables::*;

const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const BONUSADD: i32 = 6;

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO { return false; }
        if !(0..4).contains(&ammo) { crate::fatal(&format!("P_GiveAmmo: bad type {}", ammo)); }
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
            AM_CLIP => if pl.readyweapon == WP_FIST { pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL }; },
            AM_SHELL => if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN as usize] { pl.pendingweapon = WP_SHOTGUN; },
            AM_CELL => if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_PLASMA as usize] { pl.pendingweapon = WP_PLASMA; },
            AM_MISL => if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE as usize] { pl.pendingweapon = WP_MISSILE; },
            _ => {}
        }
        true
    }

    fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.info.weapons[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon as usize] { return false; }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon as usize] = true;
            self.give_ammo(p, ammo, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer { self.start_sound(None, SFX_WPNUP); }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon as usize] { false } else {
            self.players[p].weaponowned[weapon as usize] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    fn give_body(&mut self, p: usize, num: i32) -> bool {
        if self.players[p].health >= 100 { return false; }
        let pl = &mut self.players[p];
        pl.health += num;
        if pl.health > 100 { pl.health = 100; }
        let h = pl.health;
        if let Some(mo) = pl.mo { self.mo_mut(mo).health = h; }
        true
    }

    fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
        let hits = armortype * 100;
        let pl = &mut self.players[p];
        if pl.armorpoints >= hits { return false; }
        pl.armortype = armortype; pl.armorpoints = hits;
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
                if let Some(mo) = self.players[p].mo { self.mo_mut(mo).flags |= MF_SHADOWED; }
                true
            }
            PW_INFRARED => { self.players[p].powers[power] = INFRATICS; true }
            PW_IRONFEET => { self.players[p].powers[power] = IRONTICS; true }
            PW_STRENGTH => { self.give_body(p, 100); self.players[p].powers[power] = 1; true }
            _ => { if self.players[p].powers[power] != 0 { return false; } self.players[p].powers[power] = 1; true }
        }
    }

    /// Touching an item (07 §5).
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let (sz, sprite, sflags) = { let m = self.mo(special); (m.z, m.sprite, m.flags) };
        let (tz, th, thealth, tplayer) = { let m = self.mo(toucher); (m.z, m.height, m.health, m.player) };
        let delta = sz.wrapping_sub(tz);
        if delta > th || delta < -8 * FRACUNIT { return; }
        let Some(p) = tplayer else { return };
        if thealth <= 0 { return; }
        let mut sound = SFX_ITEMUP;
        let name = SPRITE_NAMES.get(sprite as usize).copied().unwrap_or("");
        let dropped = sflags & MF_DROPPED != 0;
        let msg: &str;
        macro_rules! req { ($e:expr) => { if !$e { return; } } }
        match name {
            "ARM1" => { req!(self.give_armor(p, 1)); msg = "GOTARMOR"; }
            "ARM2" => { req!(self.give_armor(p, 2)); msg = "GOTMEGA"; }
            "BON1" => {
                let pl = &mut self.players[p]; pl.health += 1; if pl.health > 200 { pl.health = 200; }
                let h = pl.health; self.mo_mut(toucher).health = h; msg = "GOTHTHBONUS";
            }
            "BON2" => {
                let pl = &mut self.players[p]; pl.armorpoints += 1; if pl.armorpoints > 200 { pl.armorpoints = 200; }
                if pl.armortype == 0 { pl.armortype = 1; } msg = "GOTARMBONUS";
            }
            "SOUL" => {
                let pl = &mut self.players[p]; pl.health += 100; if pl.health > 200 { pl.health = 200; }
                let h = pl.health; self.mo_mut(toucher).health = h; msg = "GOTSUPER"; sound = SFX_GETPOW;
            }
            "MEGA" => {
                if !self.commercial() { return; }
                self.players[p].health = 200; self.mo_mut(toucher).health = 200;
                self.give_armor(p, 2); msg = "GOTMSPHERE"; sound = SFX_GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match name { "BKEY" => (0, "GOTBLUECARD"), "YKEY" => (1, "GOTYELWCARD"), "RKEY" => (2, "GOTREDCARD"),
                    "BSKU" => (3, "GOTBLUESKUL"), "YSKU" => (4, "GOTYELWSKUL"), _ => (5, "GOTREDSKULL") };
                if !self.players[p].cards[card] { self.players[p].message = Some(self.info.by_patch(m)); }
                self.give_card(p, card);
                if self.netgame { return; }
                msg = "";
            }
            "STIM" => { req!(self.give_body(p, 10)); msg = "GOTSTIM"; }
            "MEDI" => { req!(self.give_body(p, 25)); msg = if self.players[p].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" }; }
            "PINV" => { req!(self.give_power(p, PW_INVULNERABILITY)); msg = "GOTINVUL"; sound = SFX_GETPOW; }
            "PSTR" => {
                req!(self.give_power(p, PW_STRENGTH)); msg = "GOTBERSERK";
                if self.players[p].readyweapon != WP_FIST { self.players[p].pendingweapon = WP_FIST; }
                sound = SFX_GETPOW;
            }
            "PINS" => { req!(self.give_power(p, PW_INVISIBILITY)); msg = "GOTINVIS"; sound = SFX_GETPOW; }
            "SUIT" => { req!(self.give_power(p, PW_IRONFEET)); msg = "GOTSUIT"; sound = SFX_GETPOW; }
            "PMAP" => { req!(self.give_power(p, PW_ALLMAP)); msg = "GOTMAP"; sound = SFX_GETPOW; }
            "PVIS" => { req!(self.give_power(p, PW_INFRARED)); msg = "GOTVISOR"; sound = SFX_GETPOW; }
            "CLIP" => { req!(self.give_ammo(p, AM_CLIP as i32, if dropped { 0 } else { 1 })); msg = "GOTCLIP"; }
            "AMMO" => { req!(self.give_ammo(p, AM_CLIP as i32, 5)); msg = "GOTCLIPBOX"; }
            "ROCK" => { req!(self.give_ammo(p, AM_MISL as i32, 1)); msg = "GOTROCKET"; }
            "BROK" => { req!(self.give_ammo(p, AM_MISL as i32, 5)); msg = "GOTROCKBOX"; }
            "CELL" => { req!(self.give_ammo(p, AM_CELL as i32, 1)); msg = "GOTCELL"; }
            "CELP" => { req!(self.give_ammo(p, AM_CELL as i32, 5)); msg = "GOTCELLBOX"; }
            "SHEL" => { req!(self.give_ammo(p, AM_SHELL as i32, 1)); msg = "GOTSHELLS"; }
            "SBOX" => { req!(self.give_ammo(p, AM_SHELL as i32, 5)); msg = "GOTSHELLBOX"; }
            "BPAK" => {
                if !self.players[p].backpack { for i in 0..4 { self.players[p].maxammo[i] *= 2; } self.players[p].backpack = true; }
                for i in 0..4 { self.give_ammo(p, i, 1); }
                msg = "GOTBACKPACK";
            }
            "BFUG" => { req!(self.give_weapon(p, WP_BFG, false)); msg = "GOTBFG9000"; sound = SFX_WPNUP; }
            "MGUN" => { req!(self.give_weapon(p, WP_CHAINGUN, dropped)); msg = "GOTCHAINGUN"; sound = SFX_WPNUP; }
            "CSAW" => { req!(self.give_weapon(p, WP_CHAINSAW, false)); msg = "GOTCHAINSAW"; sound = SFX_WPNUP; }
            "LAUN" => { req!(self.give_weapon(p, WP_MISSILE, false)); msg = "GOTLAUNCHER"; sound = SFX_WPNUP; }
            "PLAS" => { req!(self.give_weapon(p, WP_PLASMA, false)); msg = "GOTPLASMA"; sound = SFX_WPNUP; }
            "SHOT" => { req!(self.give_weapon(p, WP_SHOTGUN, dropped)); msg = "GOTSHOTGUN"; sound = SFX_WPNUP; }
            "SGN2" => { req!(self.give_weapon(p, WP_SUPERSHOTGUN, dropped)); msg = "GOTSHOTGUN2"; sound = SFX_WPNUP; }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() { self.players[p].message = Some(self.info.by_patch(msg)); }
        if sflags & MF_COUNTS_AS_ITEM != 0 { self.players[p].itemcount += 1; }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer { self.start_sound(None, sound); }
    }

    /// Death (07 §7).
    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let m = self.mo_mut(target);
            m.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if m.typ != MT_LOST_SOUL { m.flags &= !MF_NO_GRAVITY; }
            m.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
            m.height >>= 2;
        }
        let (tflags, tplayer, ttyp) = { let m = self.mo(target); (m.flags, m.player, m.typ) };
        let splayer = source.and_then(|s| self.mo(s).player);
        if let Some(sp) = splayer {
            if tflags & MF_COUNTS_AS_KILL != 0 { self.players[sp].killcount += 1; }
            if let Some(tp) = tplayer { self.players[sp].frags[tp] += 1; }
        } else if !self.netgame && tflags & MF_COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() { self.players[tp].frags[tp] += 1; }
            self.mo_mut(target).flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.drop_weapon(tp);
            if tp == self.consoleplayer { self.ui_events.push(UiEvent::AutomapStop); }
        }
        let info = self.info.mobjinfo[ttyp];
        if self.mo(target).health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.rng.p() & 3;
        { let m = self.mo_mut(target); m.tics -= r; if m.tics < 1 { m.tics = 1; } }
        let item = match ttyp { MT_SS_SOLDIER | MT_ZOMBIEMAN => MT_CLIP, MT_SHOTGUN_GUY => MT_SHOTGUN_PICKUP, MT_CHAINGUNNER => MT_CHAINGUN_PICKUP, _ => return };
        let (x, y) = { let m = self.mo(target); (m.x, m.y) };
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mo_mut(mo).flags |= MF_DROPPED;
    }

    /// Dealing damage (07 §6, VARIANT §5).
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        let (tflags, thealth) = { let m = self.mo(target); (m.flags, m.health) };
        if tflags & MF_SHOOTABLE == 0 { return; }
        if thealth <= 0 { return; }
        // VARIANT §5: attacks from behind on an unaware monster
        if let (Some(src), Some(cause)) = (source, inflictor) {
            if self.stealth && self.mo(src).player.is_some() && self.mo(target).player.is_none() {
                let (state, tgt, tx, ty, ta) = { let m = self.mo(target); (m.state, m.target, m.x, m.y, m.angle) };
                if self.info.states[state as usize].action == Action::LookForATarget && tgt.is_none() {
                    let (cx, cy) = { let m = self.mo(cause); (m.x, m.y) };
                    let d = point_to_angle2(tx, ty, cx, cy).wrapping_sub(ta);
                    if d > ANG90 && d < ANG270 {
                        if self.trace { println!("[stealth] tic {} backstab: mobj {} type {} damage {} x3 = {}", self.lvl().leveltime, target, self.mo(target).typ, damage, damage.wrapping_mul(3)); }
                        damage = damage.wrapping_mul(3);
                    }
                }
            }
        }
        if tflags & MF_CHARGING != 0 { let m = self.mo_mut(target); m.momx = 0; m.momy = 0; m.momz = 0; }
        let player = self.mo(target).player;
        if player.is_some() && self.gameskill == 0 { damage >>= 1; }
        if let Some(inf) = inflictor {
            let chainsaw = source.and_then(|s| self.mo(s).player).map(|sp| self.players[sp].readyweapon == WP_CHAINSAW).unwrap_or(false);
            if self.mo(target).flags & MF_NO_CLIPPING == 0 && !chainsaw {
                let (ix, iy, iz) = { let m = self.mo(inf); (m.x, m.y, m.z) };
                let (tx, ty, tz, th, ttyp) = { let m = self.mo(target); (m.x, m.y, m.z, m.health, m.typ) };
                let mut ang = point_to_angle2(ix, iy, tx, ty);
                let mass = self.info.mobjinfo[ttyp].mass;
                let mut thrust = if mass != 0 { damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass } else { 0 };
                if damage < 40 && damage > th && tz.wrapping_sub(iz) > 64 * FRACUNIT && (self.rng.p() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = fine(ang);
                let m = self.mo_mut(target);
                m.momx = m.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                m.momy = m.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(p) = player {
            let sec = { let m = self.mo(target); self.map().subsectors[m.subsector].sector };
            let th = self.mo(target).health;
            if self.map().sectors[sec].special == 11 && damage >= th { damage = th - 1; }
            if damage < 1000 && (self.players[p].cheats & CF_GODMODE != 0 || self.players[p].powers[PW_INVULNERABILITY] != 0) { return; }
            let pl = &mut self.players[p];
            if pl.armortype != 0 {
                let mut saved = if pl.armortype == 1 { damage / 3 } else { damage / 2 };
                if pl.armorpoints <= saved { saved = pl.armorpoints; pl.armortype = 0; }
                pl.armorpoints -= saved;
                damage -= saved;
            }
            pl.health -= damage;
            if pl.health < 0 { pl.health = 0; }
            pl.attacker = source;
            pl.damagecount += damage;
            if pl.damagecount > 100 { pl.damagecount = 100; }
        }
        let h = self.mo(target).health.wrapping_sub(damage);
        self.mo_mut(target).health = h;
        if h <= 0 { self.kill_mobj(source, target); return; }
        let ttyp = self.mo(target).typ;
        let info = self.info.mobjinfo[ttyp];
        if self.rng.p() < info.painchance && self.mo(target).flags & MF_CHARGING == 0 {
            self.mo_mut(target).flags |= MF_JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mo_mut(target).reactiontime = 0;
        let (thr, ttyp) = { let m = self.mo(target); (m.threshold, m.typ) };
        if let Some(src) = source {
            if (thr == 0 || ttyp == MT_ARCH_VILE) && src != target && self.mo(src).typ != MT_ARCH_VILE {
                self.set_target(target, Some(src));
                self.mo_mut(target).threshold = 100;
                if self.mo(target).state == info.spawnstate && info.seestate != 0 {
                    self.set_mobj_state(target, info.seestate);
                }
            }
        }
    }
}
