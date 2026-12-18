//! Items, damage and death (chapter 07 §4-§7).
use super::mobj::*;
use super::*;
use crate::data::*;
use crate::sound::*;

const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    pub fn give_ammo(&mut self, pn: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo >= 4 {
            return false;
        }
        let skill = self.skill;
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
        let am = self.d.weaponinfo[weapon].ammo as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[weapon] {
                return false;
            }
            let p = &mut self.players[pn];
            p.bonuscount += BONUSADD;
            p.weaponowned[weapon] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(pn, am, n);
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer {
                self.start_sound_none(SFX_WPNUP);
            }
            return false;
        }
        let gaveammo = if am != AM_NOAMMO && am < 4 { self.give_ammo(pn, am, if dropped { 1 } else { 2 }) } else { false };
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
        if p.health >= 100 {
            return false;
        }
        p.health += num;
        if p.health > 100 {
            p.health = 100;
        }
        let h = p.health;
        if let Some(mo) = p.mo {
            self.mobjs[mo as usize].health = h;
        }
        true
    }

    fn give_armor(&mut self, pn: usize, t: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = t * 100;
        if p.armorpoints >= hits {
            return false;
        }
        p.armortype = t;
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
                true
            }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                if let Some(mo) = self.players[pn].mo {
                    self.mobjs[mo as usize].flags |= MF_SHADOWED;
                }
                true
            }
            PW_INFRARED => {
                self.players[pn].powers[power] = INFRATICS;
                true
            }
            PW_IRONFEET => {
                self.players[pn].powers[power] = IRONTICS;
                true
            }
            PW_STRENGTH => {
                self.give_body(pn, 100);
                self.players[pn].powers[power] = 1;
                true
            }
            _ => {
                if self.players[pn].powers[power] != 0 {
                    return false;
                }
                self.players[pn].powers[power] = 1;
                true
            }
        }
    }

    /// §5.1 P_TouchSpecialThing
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let (sz, ssprite, sflags) = {
            let s = &self.mobjs[special as usize];
            (s.z, s.sprite, s.flags)
        };
        let (tz, th, thealth, tplayer) = {
            let t = &self.mobjs[toucher as usize];
            (t.z, t.height, t.health, t.player)
        };
        let delta = sz.wrapping_sub(tz);
        if delta > th || delta < -8 * FRACUNIT {
            return;
        }
        if thealth <= 0 {
            return;
        }
        let pn = match tplayer {
            Some(p) => p,
            None => return,
        };
        let getpow = if self.version == Version::V12 { SFX_ITEMUP } else { SFX_GETPOW };
        let mut sound = SFX_ITEMUP;
        let dropped = sflags & MF_DROPPED != 0;
        let name = SPRNAMES[ssprite as usize];
        let msg: &str;
        match name {
            "ARM1" => {
                if !self.give_armor(pn, 1) {
                    return;
                }
                msg = "pickup green armor";
            }
            "ARM2" => {
                if !self.give_armor(pn, 2) {
                    return;
                }
                msg = "pickup blue armor";
            }
            "BON1" => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.mobjs[mo as usize].health = h;
                }
                msg = "pickup health bonus";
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
                msg = "pickup armor bonus";
            }
            "SOUL" => {
                let p = &mut self.players[pn];
                p.health += 100;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.mobjs[mo as usize].health = h;
                }
                msg = "pickup soulsphere";
                sound = getpow;
            }
            "MEGA" => {
                if self.mode != Mode::Commercial {
                    return;
                }
                let p = &mut self.players[pn];
                p.health = 200;
                if let Some(mo) = p.mo {
                    self.mobjs[mo as usize].health = 200;
                }
                self.give_armor(pn, 2);
                msg = "pickup megasphere";
                sound = getpow;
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
                if !self.players[pn].cards[card] {
                    self.players[pn].message = Some(self.text(m));
                }
                self.give_card(pn, card);
                if self.netgame {
                    return;
                }
                return self.finish_pickup(pn, special, sflags, sound);
            }
            "STIM" => {
                if !self.give_body(pn, 10) {
                    return;
                }
                msg = "pickup stimpack";
            }
            "MEDI" => {
                if !self.give_body(pn, 25) {
                    return;
                }
                msg = if self.players[pn].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
            }
            "PINV" | "PSTR" | "PINS" | "SUIT" | "PMAP" | "PVIS" => {
                let (pw, m) = match name {
                    "PINV" => (PW_INVULNERABILITY, "pickup invulnerability"),
                    "PSTR" => (PW_STRENGTH, "pickup berserk pack"),
                    "PINS" => (PW_INVISIBILITY, "pickup partial invisibility"),
                    "SUIT" => (PW_IRONFEET, "pickup radiation suit"),
                    "PMAP" => (PW_ALLMAP, "pickup computer map"),
                    _ => (PW_INFRARED, "pickup light visor"),
                };
                if !self.give_power(pn, pw) {
                    return;
                }
                if pw == PW_STRENGTH && self.players[pn].readyweapon != WP_FIST {
                    self.players[pn].pendingweapon = WP_FIST;
                }
                msg = m;
                sound = getpow;
            }
            "CLIP" => {
                if !self.give_ammo(pn, AM_CLIP, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = "pickup clip";
            }
            "AMMO" => {
                if !self.give_ammo(pn, AM_CLIP, 5) {
                    return;
                }
                msg = "pickup box of bullets";
            }
            "ROCK" => {
                if !self.give_ammo(pn, AM_MISL, 1) {
                    return;
                }
                msg = "pickup rocket";
            }
            "BROK" => {
                if !self.give_ammo(pn, AM_MISL, 5) {
                    return;
                }
                msg = "pickup box of rockets";
            }
            "CELL" => {
                if !self.give_ammo(pn, AM_CELL, 1) {
                    return;
                }
                msg = "pickup energy cell";
            }
            "CELP" => {
                if !self.give_ammo(pn, AM_CELL, 5) {
                    return;
                }
                msg = "pickup cell pack";
            }
            "SHEL" => {
                if !self.give_ammo(pn, AM_SHELL, 1) {
                    return;
                }
                msg = "pickup shells";
            }
            "SBOX" => {
                if !self.give_ammo(pn, AM_SHELL, 5) {
                    return;
                }
                msg = "pickup box of shells";
            }
            "BPAK" => {
                let p = &mut self.players[pn];
                if !p.backpack {
                    for i in 0..4 {
                        p.maxammo[i] *= 2;
                    }
                    p.backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(pn, i, 1);
                }
                msg = "pickup backpack";
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, m, can_drop) = match name {
                    "BFUG" => (WP_BFG, "pickup BFG", false),
                    "MGUN" => (WP_CHAINGUN, "pickup chaingun", true),
                    "CSAW" => (WP_CHAINSAW, "pickup chainsaw", false),
                    "LAUN" => (WP_MISSILE, "pickup rocket launcher", false),
                    "PLAS" => (WP_PLASMA, "pickup plasma rifle", false),
                    "SHOT" => (WP_SHOTGUN, "pickup shotgun", true),
                    _ => (WP_SUPERSHOTGUN, "pickup super shotgun", true),
                };
                if !self.give_weapon(pn, w, can_drop && dropped) {
                    return;
                }
                msg = m;
                sound = SFX_WPNUP;
            }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        }
        self.players[pn].message = Some(self.text(msg));
        self.finish_pickup(pn, special, sflags, sound);
    }

    fn finish_pickup(&mut self, pn: usize, special: MobjId, sflags: u32, sound: i32) {
        if sflags & MF_COUNTSASITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.start_sound_none(sound);
        }
    }

    /// §7 P_KillMobj
    fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target as usize];
            t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if t.type_ != MT_SKULL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_CROSSESLEDGES;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target as usize].flags;
        let tplayer = self.mobjs[target as usize].player;
        let splayer = source.and_then(|s| self.mobjs[s as usize].player);
        if let Some(sp) = splayer {
            if tflags & MF_COUNTSASKILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = tplayer {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && tflags & MF_COUNTSASKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target as usize].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer {
                self.automap_stop();
            }
        }
        let ty = self.mobjs[target as usize].type_;
        let info = self.d.mobjinfo[ty];
        if self.mobjs[target as usize].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        {
            let t = &mut self.mobjs[target as usize];
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        if self.version == Version::Chex {
            return;
        }
        let item = match ty {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mobjs[target as usize].x, self.mobjs[target as usize].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= MF_DROPPED;
    }

    /// §6 P_DamageMobj
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        {
            let t = &mut self.mobjs[target as usize];
            if t.flags & MF_SHOOTABLE == 0 || t.health <= 0 {
                return;
            }
            if t.flags & MF_CHARGING != 0 {
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
            }
        }
        let tplayer = self.mobjs[target as usize].player;
        if tplayer.is_some() && self.skill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let tflags = self.mobjs[target as usize].flags;
            let saw = match source.and_then(|s| self.mobjs[s as usize].player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if tflags & MF_NOCLIPPING == 0 && !saw {
                let (ix, iy, iz) = {
                    let i = &self.mobjs[inf as usize];
                    (i.x, i.y, i.z)
                };
                let (tx, ty, tz, th, ttype) = {
                    let t = &self.mobjs[target as usize];
                    (t.x, t.y, t.z, t.health, t.type_)
                };
                let mut ang = point_to_angle2(ix, iy, tx, ty);
                let mass = self.d.mobjinfo[ttype].mass;
                let prod = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
                let mut thrust = if mass != 0 { prod.wrapping_div(mass) } else { 0 };
                if damage < 40 && damage > th && tz.wrapping_sub(iz) > 64 * FRACUNIT && self.p_random() & 1 != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let t = &mut self.mobjs[target as usize];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, cos_a(ang)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, sin_a(ang)));
            }
        }
        if let Some(pn) = tplayer {
            let (thealth, ss) = {
                let t = &self.mobjs[target as usize];
                (t.health, t.subsector)
            };
            if self.sectors[self.subsectors[ss].sector].special == 11 && damage >= thealth {
                damage = thealth - 1;
            }
            let p = &mut self.players[pn];
            if damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
                return;
            }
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
        let h = {
            let t = &mut self.mobjs[target as usize];
            t.health = t.health.wrapping_sub(damage);
            t.health
        };
        if h <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let ttype = self.mobjs[target as usize].type_;
        let info = self.d.mobjinfo[ttype];
        if self.p_random() < info.painchance && self.mobjs[target as usize].flags & MF_CHARGING == 0 {
            self.mobjs[target as usize].flags |= MF_JUSTHURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target as usize].reactiontime = 0;
        let t = &self.mobjs[target as usize];
        if t.threshold == 0 || t.type_ == MT_VILE {
            if let Some(s) = source {
                let self_ok = self.version < Version::V15 || s != target;
                if self_ok && self.mobjs[s as usize].type_ != MT_VILE {
                    let t = &mut self.mobjs[target as usize];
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
