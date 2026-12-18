//! Items, damage and death (chapter 07 §4 to §7).
use super::types::*;
use super::Game;
use crate::data::*;
use crate::fixed::*;
use crate::level::*;

pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
pub const BONUSADD: i32 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pickup {
    None,
    Arm1,
    Arm2,
    Bon1,
    Bon2,
    Soul,
    Mega,
    Bkey,
    Ykey,
    Rkey,
    Bsku,
    Ysku,
    Rsku,
    Stim,
    Medi,
    Pinv,
    Pstr,
    Pins,
    Suit,
    Pmap,
    Pvis,
    Clip,
    Ammo,
    Rock,
    Brok,
    Cell,
    Celp,
    Shel,
    Sbox,
    Bpak,
    Bfug,
    Mgun,
    Csaw,
    Laun,
    Plas,
    Shot,
    Sgn2,
}

pub fn pickup_table() -> Vec<Pickup> {
    use Pickup::*;
    let map: [(usize, Pickup); 36] = [
        (MT_GREEN_ARMOR, Arm1),
        (MT_BLUE_ARMOR, Arm2),
        (MT_HEALTH_BONUS, Bon1),
        (MT_ARMOR_BONUS, Bon2),
        (MT_SOULSPHERE, Soul),
        (MT_MEGASPHERE, Mega),
        (MT_BLUE_KEYCARD, Bkey),
        (MT_YELLOW_KEYCARD, Ykey),
        (MT_RED_KEYCARD, Rkey),
        (MT_BLUE_SKULL_KEY, Bsku),
        (MT_YELLOW_SKULL_KEY, Ysku),
        (MT_RED_SKULL_KEY, Rsku),
        (MT_STIMPACK, Stim),
        (MT_MEDIKIT, Medi),
        (MT_INVULNERABILITY, Pinv),
        (MT_BERSERK_PACK, Pstr),
        (MT_PARTIAL_INVISIBILITY, Pins),
        (MT_RADIATION_SUIT, Suit),
        (MT_COMPUTER_MAP, Pmap),
        (MT_LIGHT_VISOR, Pvis),
        (MT_CLIP, Clip),
        (MT_BOX_OF_BULLETS, Ammo),
        (MT_ROCKET_PICKUP, Rock),
        (MT_BOX_OF_ROCKETS, Brok),
        (MT_ENERGY_CELL, Cell),
        (MT_CELL_PACK, Celp),
        (MT_SHELLS, Shel),
        (MT_BOX_OF_SHELLS, Sbox),
        (MT_BACKPACK, Bpak),
        (MT_BFG_PICKUP, Bfug),
        (MT_CHAINGUN_PICKUP, Mgun),
        (MT_CHAINSAW_PICKUP, Csaw),
        (MT_ROCKET_LAUNCHER_PICKUP, Laun),
        (MT_PLASMA_RIFLE_PICKUP, Plas),
        (MT_SHOTGUN_PICKUP, Shot),
        (MT_SUPER_SHOTGUN_PICKUP, Sgn2),
    ];
    let mut v = vec![Pickup::None; SPRNAMES.len()];
    for (t, p) in map {
        let spr = STATES[MOBJINFO[t].spawnstate as usize].sprite as usize;
        v[spr] = p;
    }
    v
}

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: usize, num: i32) -> bool {
        if ammo >= 4 {
            return false;
        }
        let pl = &mut self.players[p];
        if pl.ammo[ammo] == pl.maxammo[ammo] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 {
            num <<= 1;
        }
        let oldammo = pl.ammo[ammo];
        pl.ammo[ammo] += num;
        if pl.ammo[ammo] > pl.maxammo[ammo] {
            pl.ammo[ammo] = pl.maxammo[ammo];
        }
        if oldammo != 0 {
            return true;
        }
        match ammo {
            AM_CLIP => {
                if pl.readyweapon == WP_FIST {
                    pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN] {
                    pl.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_PLASMA] {
                    pl.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    pub fn give_weapon(&mut self, p: usize, weapon: usize, dropped: bool) -> bool {
        let ammo = self.defs.weapons[weapon].ammo as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon] = true;
            if self.deathmatch != 0 {
                self.give_ammo(p, ammo, 5);
            } else {
                self.give_ammo(p, ammo, 2);
            }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound(SoundOrigin::None, SFX_WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo < 4 { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon] {
            false
        } else {
            self.players[p].weaponowned[weapon] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= 100 {
            return false;
        }
        pl.health += num;
        if pl.health > 100 {
            pl.health = 100;
        }
        let h = pl.health;
        let mo = pl.mo;
        self.mobjs[mo as usize].health = h;
        true
    }

    pub fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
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

    pub fn set_message(&mut self, p: usize, key: &str) {
        let t = self.defs.text(key).to_string();
        self.players[p].message = Some(t);
    }

    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let sp = self.mobjs[special as usize].clone();
        let to = self.mobjs[toucher as usize].clone();
        let delta = sp.z.wrapping_sub(to.z);
        if delta > to.height || delta < -8 * FRACUNIT {
            return;
        }
        let Some(p) = to.player else { return };
        if to.health <= 0 {
            return;
        }
        let mut sound = SFX_ITEMUP;
        let kind = self.pickups.get(sp.sprite as usize).copied().unwrap_or(Pickup::None);
        let dropped = sp.flags & MF_DROPPED != 0;
        use Pickup::*;
        let msg: &str = match kind {
            Arm1 => {
                if !self.give_armor(p, 1) {
                    return;
                }
                "pickup green armor"
            }
            Arm2 => {
                if !self.give_armor(p, 2) {
                    return;
                }
                "pickup blue armor"
            }
            Bon1 => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                self.mobjs[pl.mo as usize].health = h;
                "pickup health bonus"
            }
            Bon2 => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > 200 {
                    pl.armorpoints = 200;
                }
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                "pickup armor bonus"
            }
            Soul => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                self.mobjs[pl.mo as usize].health = h;
                sound = SFX_GETPOW;
                "pickup soulsphere"
            }
            Mega => {
                if !self.commercial() {
                    return;
                }
                let pl = &mut self.players[p];
                pl.health = 200;
                self.mobjs[pl.mo as usize].health = 200;
                self.give_armor(p, 2);
                sound = SFX_GETPOW;
                "pickup megasphere"
            }
            Bkey | Ykey | Rkey | Bsku | Ysku | Rsku => {
                let (card, key) = match kind {
                    Bkey => (0, "pickup blue keycard"),
                    Ykey => (1, "pickup yellow keycard"),
                    Rkey => (2, "pickup red keycard"),
                    Bsku => (3, "pickup blue skull key"),
                    Ysku => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !self.players[p].cards[card] {
                    self.set_message(p, key);
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
                ""
            }
            Stim => {
                if !self.give_body(p, 10) {
                    return;
                }
                "pickup stimpack"
            }
            Medi => {
                if !self.give_body(p, 25) {
                    return;
                }
                if self.players[p].health < 25 {
                    "pickup medikit when badly hurt"
                } else {
                    "pickup medikit"
                }
            }
            Pinv => {
                if !self.give_power(p, PW_INVULNERABILITY) {
                    return;
                }
                sound = SFX_GETPOW;
                "pickup invulnerability"
            }
            Pstr => {
                if !self.give_power(p, PW_STRENGTH) {
                    return;
                }
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = SFX_GETPOW;
                "pickup berserk pack"
            }
            Pins => {
                if !self.give_power(p, PW_INVISIBILITY) {
                    return;
                }
                sound = SFX_GETPOW;
                "pickup partial invisibility"
            }
            Suit => {
                if !self.give_power(p, PW_IRONFEET) {
                    return;
                }
                sound = SFX_GETPOW;
                "pickup radiation suit"
            }
            Pmap => {
                if !self.give_power(p, PW_ALLMAP) {
                    return;
                }
                sound = SFX_GETPOW;
                "pickup computer map"
            }
            Pvis => {
                if !self.give_power(p, PW_INFRARED) {
                    return;
                }
                sound = SFX_GETPOW;
                "pickup light visor"
            }
            Clip => {
                if !self.give_ammo(p, AM_CLIP, if dropped { 0 } else { 1 }) {
                    return;
                }
                "pickup clip"
            }
            Ammo => {
                if !self.give_ammo(p, AM_CLIP, 5) {
                    return;
                }
                "pickup box of bullets"
            }
            Rock => {
                if !self.give_ammo(p, AM_MISL, 1) {
                    return;
                }
                "pickup rocket"
            }
            Brok => {
                if !self.give_ammo(p, AM_MISL, 5) {
                    return;
                }
                "pickup box of rockets"
            }
            Cell => {
                if !self.give_ammo(p, AM_CELL, 1) {
                    return;
                }
                "pickup energy cell"
            }
            Celp => {
                if !self.give_ammo(p, AM_CELL, 5) {
                    return;
                }
                "pickup cell pack"
            }
            Shel => {
                if !self.give_ammo(p, AM_SHELL, 1) {
                    return;
                }
                "pickup shells"
            }
            Sbox => {
                if !self.give_ammo(p, AM_SHELL, 5) {
                    return;
                }
                "pickup box of shells"
            }
            Bpak => {
                if !self.players[p].backpack {
                    for i in 0..4 {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(p, i, 1);
                }
                "pickup backpack"
            }
            Bfug | Mgun | Csaw | Laun | Plas | Shot | Sgn2 => {
                let (w, d, key) = match kind {
                    Bfug => (WP_BFG, false, "pickup BFG"),
                    Mgun => (WP_CHAINGUN, dropped, "pickup chaingun"),
                    Csaw => (WP_CHAINSAW, false, "pickup chainsaw"),
                    Laun => (WP_MISSILE, false, "pickup rocket launcher"),
                    Plas => (WP_PLASMA, false, "pickup plasma rifle"),
                    Shot => (WP_SHOTGUN, dropped, "pickup shotgun"),
                    _ => (WP_SUPERSHOTGUN, dropped, "pickup super shotgun"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                sound = SFX_WPNUP;
                key
            }
            Pickup::None => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        };
        if !msg.is_empty() {
            self.set_message(p, msg);
        }
        if sp.flags & MF_COUNTS_AS_ITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    pub fn kill_mobj(&mut self, source: MobjId, target: MobjId) {
        {
            let t = &mut self.mobjs[target as usize];
            t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if t.type_ != MT_LOST_SOUL {
                t.flags &= !MF_NO_GRAVITY;
            }
            t.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target as usize].flags;
        let tplayer = self.mobjs[target as usize].player;
        let splayer = if source != NOMOBJ { self.mobjs[source as usize].player } else { None };
        if let Some(sp) = splayer {
            if tflags & MF_COUNTS_AS_KILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = tplayer {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && tflags & MF_COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source == NOMOBJ {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target as usize].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let t = self.mobjs[target as usize].type_;
        let info = self.defs.mobjinfo[t];
        if self.mobjs[target as usize].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        {
            let m = &mut self.mobjs[target as usize];
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        if self.version == 11 {
            return;
        }
        let item = match t {
            MT_SS_SOLDIER | MT_ZOMBIEMAN => MT_CLIP,
            MT_SHOTGUN_GUY => MT_SHOTGUN_PICKUP,
            MT_CHAINGUNNER => MT_CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (self.mobjs[target as usize].x, self.mobjs[target as usize].y);
        let mo = self.spawn_mobj(x, y, super::mobj::ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: MobjId, inflictor: MobjId, source: MobjId, mut damage: i32) {
        let t = self.mobjs[target as usize].clone();
        if t.flags & MF_SHOOTABLE == 0 {
            return;
        }
        if t.health <= 0 {
            return;
        }
        if t.flags & MF_CHARGING != 0 {
            let m = &mut self.mobjs[target as usize];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let player = t.player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        let saw = source != NOMOBJ
            && match self.mobjs[source as usize].player {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
        if inflictor != NOMOBJ && t.flags & MF_NO_CLIPPING == 0 && !saw {
            let inf = self.mobjs[inflictor as usize].clone();
            let mut ang = point_to_angle2(inf.x, inf.y, t.x, t.y);
            let mass = self.defs.mobjinfo[t.type_].mass;
            let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
            if damage < 40 && damage > t.health && t.z.wrapping_sub(inf.z) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let m = &mut self.mobjs[target as usize];
            m.momx = m.momx.wrapping_add(fixed_mul(thrust, cos_ang(ang)));
            m.momy = m.momy.wrapping_add(fixed_mul(thrust, sin_ang(ang)));
        }
        if let Some(p) = player {
            let sec = self.level.subsectors[t.subsector].sector;
            if self.level.sectors[sec].special == 11 && damage >= t.health {
                damage = t.health - 1;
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
        self.mobjs[target as usize].health -= damage;
        if self.mobjs[target as usize].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.defs.mobjinfo[t.type_];
        let r = self.p_random();
        if r < info.painchance && self.mobjs[target as usize].flags & MF_CHARGING == 0 {
            self.mobjs[target as usize].flags |= MF_JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target as usize].reactiontime = 0;
        let (threshold, ttype) = (self.mobjs[target as usize].threshold, self.mobjs[target as usize].type_);
        if (threshold == 0 || ttype == MT_ARCH_VILE)
            && source != NOMOBJ
            && (source != target || self.version == 1)
            && self.mobjs[source as usize].type_ != MT_ARCH_VILE
        {
            let m = &mut self.mobjs[target as usize];
            m.target = source;
            m.threshold = 100;
            if m.state == info.spawnstate && info.seestate != 0 {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }
}
