//! Chapter 07 §3-6: pickups, damage and death.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::sound::Origin;

const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    fn give_ammo(&mut self, p: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO { return false; }
        let pl = &mut self.players[p];
        if pl.ammo[ammo] == pl.maxammo[ammo] { return false; }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 { num <<= 1; }
        let old = pl.ammo[ammo];
        pl.ammo[ammo] = (old + num).min(pl.maxammo[ammo]);
        if old != 0 { return true; }
        let rw = pl.readyweapon;
        match ammo {
            AM_CLIP => if rw == WP_FIST { pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL }; },
            AM_SHELL => if rw == WP_FIST || rw == WP_PISTOL { if pl.weaponowned[WP_SHOTGUN] { pl.pendingweapon = WP_SHOTGUN; } },
            AM_CELL => if rw == WP_FIST || rw == WP_PISTOL { if pl.weaponowned[WP_PLASMA] { pl.pendingweapon = WP_PLASMA; } },
            _ => if rw == WP_FIST && pl.weaponowned[WP_MISSILE] { pl.pendingweapon = WP_MISSILE; },
        }
        true
    }
    fn give_weapon(&mut self, p: usize, w: usize, dropped: bool) -> bool {
        let ammo = WEAPONINFO[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[w] { return false; }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[w] = true;
            self.give_ammo(p, ammo, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[p].pendingweapon = w;
            if p == self.consoleplayer { self.start_sound(Origin::None, sfx_wpnup); }
            return false;
        }
        let gaveammo = ammo != AM_NOAMMO && self.give_ammo(p, ammo, if dropped { 1 } else { 2 });
        let pl = &mut self.players[p];
        let gave = !pl.weaponowned[w];
        if gave { pl.weaponowned[w] = true; pl.pendingweapon = w; }
        gave || gaveammo
    }
    fn give_body(&mut self, p: usize, num: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= 100 { return false; }
        pl.health = (pl.health + num).min(100);
        self.mobjs[pl.mo].health = pl.health;
        true
    }
    fn give_armor(&mut self, p: usize, typ: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.armorpoints >= typ * 100 { return false; }
        pl.armortype = typ; pl.armorpoints = typ * 100;
        true
    }
    pub fn give_power(&mut self, p: usize, pw: usize) -> bool {
        match pw {
            PW_INVULNERABILITY => self.players[p].powers[pw] = 30 * 35,
            PW_INVISIBILITY => { self.players[p].powers[pw] = 60 * 35; let m = self.players[p].mo; self.mobjs[m].flags |= MF_SHADOW; }
            PW_INFRARED => self.players[p].powers[pw] = 120 * 35,
            PW_IRONFEET => self.players[p].powers[pw] = 60 * 35,
            PW_STRENGTH => { self.give_body(p, 100); self.players[p].powers[pw] = 1; }
            _ => {
                if self.players[p].powers[pw] != 0 { return false; }
                self.players[p].powers[pw] = 1;
            }
        }
        true
    }
    pub fn touch_special_thing(&mut self, sp: usize, toucher: usize) {
        let s = self.mobjs[sp];
        let t = self.mobjs[toucher];
        let delta = s.z - t.z;
        if delta > t.height || delta < -8 * FRACUNIT { return; }
        if t.health <= 0 { return; }
        let p = t.player;
        if p == NIL { return; }
        let mut sound = sfx_itemup;
        let getpow = if self.version > Version::V1_2 { sfx_getpow } else { sfx_itemup };
        let dropped = s.flags & MF_DROPPED != 0;
        macro_rules! need { ($e:expr) => { if !$e { return; } }; }
        let msg = match s.sprite as usize {
            SPR_ARM1 => { need!(self.give_armor(p, 1)); "GOTARMOR" }
            SPR_ARM2 => { need!(self.give_armor(p, 2)); "GOTMEGA" }
            SPR_BON1 | SPR_SOUL => {
                let soul = s.sprite as usize == SPR_SOUL;
                let pl = &mut self.players[p];
                pl.health = (pl.health + if soul { 100 } else { 1 }).min(200);
                self.mobjs[pl.mo].health = pl.health;
                if soul { sound = getpow; "GOTSUPER" } else { "GOTHTHBONUS" }
            }
            SPR_BON2 => {
                let pl = &mut self.players[p];
                pl.armorpoints = (pl.armorpoints + 1).min(200);
                if pl.armortype == 0 { pl.armortype = 1; }
                "GOTARMBONUS"
            }
            SPR_MEGA => {
                need!(self.commercial());
                self.players[p].health = 200;
                let m = self.players[p].mo;
                self.mobjs[m].health = 200;
                self.give_armor(p, 2);
                sound = getpow; "GOTMSPHERE"
            }
            k @ (SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU) => {
                let (c, id) = match k {
                    SPR_BKEY => (0, "GOTBLUECARD"), SPR_YKEY => (1, "GOTYELWCARD"), SPR_RKEY => (2, "GOTREDCARD"),
                    SPR_BSKU => (3, "GOTBLUESKUL"), SPR_YSKU => (4, "GOTYELWSKUL"), _ => (5, "GOTREDSKULL"),
                };
                if !self.players[p].cards[c] {
                    self.set_message(p, id);
                    self.players[p].bonuscount = BONUSADD;
                    self.players[p].cards[c] = true;
                }
                if self.netgame { return; }
                ""
            }
            SPR_STIM => { need!(self.give_body(p, 10)); "GOTSTIM" }
            SPR_MEDI => { need!(self.give_body(p, 25)); if self.players[p].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" } }
            SPR_PINV => { need!(self.give_power(p, PW_INVULNERABILITY)); sound = getpow; "GOTINVUL" }
            SPR_PSTR => {
                need!(self.give_power(p, PW_STRENGTH));
                if self.players[p].readyweapon != WP_FIST { self.players[p].pendingweapon = WP_FIST; }
                sound = getpow; "GOTBERSERK"
            }
            SPR_PINS => { need!(self.give_power(p, PW_INVISIBILITY)); sound = getpow; "GOTINVIS" }
            SPR_SUIT => { need!(self.give_power(p, PW_IRONFEET)); sound = getpow; "GOTSUIT" }
            SPR_PMAP => { need!(self.give_power(p, PW_ALLMAP)); sound = getpow; "GOTMAP" }
            SPR_PVIS => { need!(self.give_power(p, PW_INFRARED)); sound = getpow; "GOTVISOR" }
            SPR_CLIP => { need!(self.give_ammo(p, AM_CLIP, !dropped as i32)); "GOTCLIP" }
            SPR_AMMO => { need!(self.give_ammo(p, AM_CLIP, 5)); "GOTCLIPBOX" }
            SPR_ROCK => { need!(self.give_ammo(p, AM_MISL, 1)); "GOTROCKET" }
            SPR_BROK => { need!(self.give_ammo(p, AM_MISL, 5)); "GOTROCKBOX" }
            SPR_CELL => { need!(self.give_ammo(p, AM_CELL, 1)); "GOTCELL" }
            SPR_CELP => { need!(self.give_ammo(p, AM_CELL, 5)); "GOTCELLBOX" }
            SPR_SHEL => { need!(self.give_ammo(p, AM_SHELL, 1)); "GOTSHELLS" }
            SPR_SBOX => { need!(self.give_ammo(p, AM_SHELL, 5)); "GOTSHELLBOX" }
            SPR_BPAK => {
                let pl = &mut self.players[p];
                if !pl.backpack { for a in pl.maxammo.iter_mut() { *a *= 2; } pl.backpack = true; }
                for i in 0..4 { self.give_ammo(p, i, 1); }
                "GOTBACKPACK"
            }
            SPR_BFUG => { need!(self.give_weapon(p, WP_BFG, false)); sound = sfx_wpnup; "GOTBFG9000" }
            SPR_MGUN => { need!(self.give_weapon(p, WP_CHAINGUN, dropped)); sound = sfx_wpnup; "GOTCHAINGUN" }
            SPR_CSAW => { need!(self.give_weapon(p, WP_CHAINSAW, false)); sound = sfx_wpnup; "GOTCHAINSAW" }
            SPR_LAUN => { need!(self.give_weapon(p, WP_MISSILE, false)); sound = sfx_wpnup; "GOTLAUNCHER" }
            SPR_PLAS => { need!(self.give_weapon(p, WP_PLASMA, false)); sound = sfx_wpnup; "GOTPLASMA" }
            SPR_SHOT => { need!(self.give_weapon(p, WP_SHOTGUN, dropped)); sound = sfx_wpnup; "GOTSHOTGUN" }
            SPR_SGN2 => { need!(self.give_weapon(p, WP_SUPERSHOTGUN, dropped)); sound = sfx_wpnup; "GOTSHOTGUN2" }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        };
        if !msg.is_empty() { self.set_message(p, msg); }
        if s.flags & MF_COUNTITEM != 0 { self.players[p].itemcount += 1; }
        self.remove_mobj(sp);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer { self.start_sound(Origin::None, sound); }
    }

    fn kill_mobj(&mut self, source: usize, target: usize) {
        let t = &mut self.mobjs[target];
        t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if t.typ != MT_SKULL { t.flags &= !MF_NOGRAVITY; }
        t.flags |= MF_CORPSE | MF_DROPOFF;
        t.height >>= 2;
        let t = *t;
        let sp = if source != NIL { self.mobjs[source].player } else { NIL };
        if sp != NIL {
            if t.flags & MF_COUNTKILL != 0 { self.players[sp].killcount += 1; }
            if t.player != NIL { self.players[sp].frags[t.player] += 1; }
        } else if !self.netgame && t.flags & MF_COUNTKILL != 0 { self.players[0].killcount += 1; }
        if t.player != NIL {
            if source == NIL { self.players[t.player].frags[t.player] += 1; }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[t.player].playerstate = PST_DEAD;
            self.drop_weapon(t.player);
            if t.player == self.consoleplayer && self.automapactive { self.am_stop(); }
        }
        let info = self.mobjinfo[t.typ];
        let st = if t.health < -info.spawnhealth && info.xdeathstate != S_NULL { info.xdeathstate } else { info.deathstate };
        self.set_mobj_state(target, st);
        self.random_tics(target, 3);
        if self.version == Version::Chex { return; }
        let item = match t.typ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let m = self.spawn_mobj(t.x, t.y, ONFLOORZ, item);
        self.mobjs[m].flags |= MF_DROPPED;
    }
    pub fn damage_mobj(&mut self, target: usize, inflictor: usize, source: usize, damage: i32) {
        let mut damage = damage;
        let t = &mut self.mobjs[target];
        if t.flags & MF_SHOOTABLE == 0 || t.health <= 0 { return; }
        if t.flags & MF_SKULLFLY != 0 { t.momx = 0; t.momy = 0; t.momz = 0; }
        let t = *t;
        let info = self.mobjinfo[t.typ];
        if t.player != NIL && self.gameskill == 0 { damage >>= 1; }
        let saw = source != NIL && self.mobjs[source].player != NIL && self.players[self.mobjs[source].player].readyweapon == WP_CHAINSAW;
        if inflictor != NIL && t.flags & MF_NOCLIP == 0 && !saw {
            let i = self.mobjs[inflictor];
            let mut ang = point_to_angle(i.x, i.y, t.x, t.y);
            let mut thrust = damage * (FRACUNIT >> 3) * 100 / info.mass;
            if damage < 40 && damage > t.health && t.z - i.z > 64 * FRACUNIT && self.p_random() & 1 != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust *= 4;
            }
            let t = &mut self.mobjs[target];
            t.momx += fixed_mul(thrust, acos(ang));
            t.momy += fixed_mul(thrust, asin(ang));
        }
        if t.player != NIL {
            if self.sectors[self.mobj_sector(target)].special == 11 && damage >= t.health { damage = t.health - 1; }
            let p = &mut self.players[t.player];
            if damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) { return; }
            if p.armortype != 0 {
                let mut saved = if p.armortype == 1 { damage / 3 } else { damage / 2 };
                if p.armorpoints <= saved { saved = p.armorpoints; p.armortype = 0; }
                p.armorpoints -= saved;
                damage -= saved;
            }
            p.health = (p.health - damage).max(0);
            p.attacker = source;
            p.damagecount = (p.damagecount + damage).min(100);
        }
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 { self.kill_mobj(source, target); return; }
        if self.p_random() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        let t = &mut self.mobjs[target];
        t.reactiontime = 0;
        if (t.threshold == 0 || t.typ == MT_VILE) && source != NIL && (source != target || self.version < Version::V1_5) && self.mobjs[source].typ != MT_VILE {
            let t = &mut self.mobjs[target];
            t.target = source;
            t.threshold = 100;
            if t.state == info.spawnstate && info.seestate != S_NULL { self.set_mobj_state(target, info.seestate); }
        }
    }
}
