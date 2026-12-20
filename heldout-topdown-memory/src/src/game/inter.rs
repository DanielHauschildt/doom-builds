//! Picking things up, damage and death (p_inter).

use super::*;

pub const BONUSADD: i32 = 6;
pub const BASETHRESHOLD: i32 = 100;

impl Game {
    fn msg(&mut self, p: usize, key: &str) {
        let s = self.info.s(key).to_string();
        self.players[p].message = Some(s);
    }

    /// P_GiveAmmo
    pub fn give_ammo(&mut self, p: usize, ammo: usize, mut num: i32) -> bool {
        if ammo >= 4 {
            return false;
        }
        let pl = &self.players[p];
        if pl.ammo[ammo] == pl.maxammo[ammo] {
            return false;
        }
        if num != 0 {
            num *= self.info.misc.clipammo[ammo];
        } else {
            num = self.info.misc.clipammo[ammo] / 2;
        }
        if self.gameskill == Skill::Baby || self.gameskill == Skill::Nightmare {
            num <<= 1;
        }
        let pl = &mut self.players[p];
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

    /// P_GiveWeapon
    pub fn give_weapon(&mut self, p: usize, weapon: usize, dropped: bool) -> bool {
        let ammo = self.info.weapons[weapon].ammo;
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
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon] {
            false
        } else {
            self.players[p].weaponowned[weapon] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    /// P_GiveBody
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
            self.mo_mut(mo).health = h;
        }
        true
    }

    /// P_GiveArmor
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

    fn give_card(&mut self, p: usize, card: usize) {
        let pl = &mut self.players[p];
        if pl.cards[card] {
            return;
        }
        pl.bonuscount = BONUSADD;
        pl.cards[card] = true;
    }

    /// P_GivePower
    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[p].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(mo) = self.players[p].mo {
                    self.mo_mut(mo).flags |= MF_SHADOW;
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

    /// P_TouchSpecialThing
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let s = self.mo(special).clone();
        let t = self.mo(toucher).clone();
        let delta = s.z - t.z;
        if delta > t.height || delta < -8 * FRACUNIT {
            return;
        }
        let Some(p) = t.player else { return };
        if t.health <= 0 {
            return;
        }
        let mut sound = SFX_ITEMUP;
        let dropped = s.flags & MF_DROPPED != 0;
        let misc = self.info.misc.clone();
        match s.sprite {
            SPR_ARM1 => {
                if !self.give_armor(p, misc.green_armor_class) {
                    return;
                }
                self.msg(p, "GOTARMOR");
            }
            SPR_ARM2 => {
                if !self.give_armor(p, misc.blue_armor_class) {
                    return;
                }
                self.msg(p, "GOTMEGA");
            }
            SPR_BON1 => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > misc.max_health {
                    pl.health = misc.max_health;
                }
                let h = pl.health;
                self.mo_mut(toucher).health = h;
                self.msg(p, "GOTHTHBONUS");
            }
            SPR_BON2 => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > misc.max_armor {
                    pl.armorpoints = misc.max_armor;
                }
                if pl.armortype == 0 {
                    pl.armortype = misc.green_armor_class;
                }
                self.msg(p, "GOTARMBONUS");
            }
            SPR_SOUL => {
                let pl = &mut self.players[p];
                pl.health += misc.soulsphere_health;
                if pl.health > misc.max_soulsphere {
                    pl.health = misc.max_soulsphere;
                }
                let h = pl.health;
                self.mo_mut(toucher).health = h;
                self.msg(p, "GOTSUPER");
                sound = SFX_GETPOW;
            }
            SPR_MEGA => {
                if !self.is_commercial() {
                    return;
                }
                self.players[p].health = misc.megasphere_health;
                self.mo_mut(toucher).health = misc.megasphere_health;
                self.give_armor(p, misc.blue_armor_class);
                self.msg(p, "GOTMSPHERE");
                sound = SFX_GETPOW;
            }
            SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU => {
                let (card, key) = match s.sprite {
                    SPR_BKEY => (IT_BLUECARD, "GOTBLUECARD"),
                    SPR_YKEY => (IT_YELLOWCARD, "GOTYELWCARD"),
                    SPR_RKEY => (IT_REDCARD, "GOTREDCARD"),
                    SPR_BSKU => (IT_BLUESKULL, "GOTBLUESKUL"),
                    SPR_YSKU => (IT_YELLOWSKULL, "GOTYELWSKUL"),
                    _ => (IT_REDSKULL, "GOTREDSKULL"),
                };
                if !self.players[p].cards[card] {
                    self.msg(p, key);
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
            }
            SPR_STIM => {
                if !self.give_body(p, 10) {
                    return;
                }
                self.msg(p, "GOTSTIM");
            }
            SPR_MEDI => {
                if !self.give_body(p, 25) {
                    return;
                }
                if self.players[p].health < 25 {
                    self.msg(p, "GOTMEDINEED");
                } else {
                    self.msg(p, "GOTMEDIKIT");
                }
            }
            SPR_PINV | SPR_PSTR | SPR_PINS | SPR_SUIT | SPR_PMAP | SPR_PVIS => {
                let (pw, key) = match s.sprite {
                    SPR_PINV => (PW_INVULNERABILITY, "GOTINVUL"),
                    SPR_PSTR => (PW_STRENGTH, "GOTBERSERK"),
                    SPR_PINS => (PW_INVISIBILITY, "GOTINVIS"),
                    SPR_SUIT => (PW_IRONFEET, "GOTSUIT"),
                    SPR_PMAP => (PW_ALLMAP, "GOTMAP"),
                    _ => (PW_INFRARED, "GOTVISOR"),
                };
                if !self.give_power(p, pw) {
                    return;
                }
                self.msg(p, key);
                if pw == PW_STRENGTH && self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = SFX_GETPOW;
            }
            SPR_CLIP => {
                if !self.give_ammo(p, AM_CLIP, if dropped { 0 } else { 1 }) {
                    return;
                }
                self.msg(p, "GOTCLIP");
            }
            SPR_AMMO | SPR_ROCK | SPR_BROK | SPR_CELL | SPR_CELP | SPR_SHEL | SPR_SBOX => {
                let (a, n, key) = match s.sprite {
                    SPR_AMMO => (AM_CLIP, 5, "GOTCLIPBOX"),
                    SPR_ROCK => (AM_MISL, 1, "GOTROCKET"),
                    SPR_BROK => (AM_MISL, 5, "GOTROCKBOX"),
                    SPR_CELL => (AM_CELL, 1, "GOTCELL"),
                    SPR_CELP => (AM_CELL, 5, "GOTCELLBOX"),
                    SPR_SHEL => (AM_SHELL, 1, "GOTSHELLS"),
                    _ => (AM_SHELL, 5, "GOTSHELLBOX"),
                };
                if !self.give_ammo(p, a, n) {
                    return;
                }
                self.msg(p, key);
            }
            SPR_BPAK => {
                if !self.players[p].backpack {
                    for i in 0..4 {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(p, i, 1);
                }
                self.msg(p, "GOTBACKPACK");
            }
            SPR_BFUG | SPR_MGUN | SPR_CSAW | SPR_LAUN | SPR_PLAS | SPR_SHOT | SPR_SGN2 => {
                let (w, d, key) = match s.sprite {
                    SPR_BFUG => (WP_BFG, false, "GOTBFG9000"),
                    SPR_MGUN => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                    SPR_CSAW => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                    SPR_LAUN => (WP_MISSILE, false, "GOTLAUNCHER"),
                    SPR_PLAS => (WP_PLASMA, false, "GOTPLASMA"),
                    SPR_SHOT => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                    _ => (WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                self.msg(p, key);
                sound = SFX_WPNUP;
            }
            _ => return,
        }
        if s.flags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    /// P_KillMobj
    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = self.mo_mut(target);
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.kind != MT_SKULL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let t = self.mo(target).clone();
        let src_player = source.and_then(|s| self.mo(s).player);
        if let Some(sp) = src_player {
            if t.flags & MF_COUNTKILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = t.player {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && t.flags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = t.player {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mo_mut(target).flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer {
                self.am_stop = true;
            }
        }
        let info = self.info.mobjinfo[t.kind];
        if t.health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        {
            let m = self.mo_mut(target);
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        let item = match t.kind {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let mo = self.spawn_mobj(t.x, t.y, ONFLOORZ, item);
        self.mo_mut(mo).flags |= MF_DROPPED;
    }

    /// P_DamageMobj
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        let t = self.mo(target).clone();
        if t.flags & MF_SHOOTABLE == 0 {
            return;
        }
        if t.health <= 0 {
            return;
        }
        if t.flags & MF_SKULLFLY != 0 {
            let m = self.mo_mut(target);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let player = t.player;
        if player.is_some() && self.gameskill == Skill::Baby {
            damage >>= 1;
        }
        let info = self.info.mobjinfo[t.kind];
        if let Some(inf) = inflictor {
            let saw = match source.and_then(|s| self.mo(s).player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if t.flags & MF_NOCLIP == 0 && !saw {
                let i = self.mo(inf).clone();
                let mut ang = point_to_angle2(i.x, i.y, t.x, t.y);
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / info.mass.max(1);
                if damage < 40 && damage > t.health && t.z - i.z > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let an = fine(ang);
                let m = self.mo_mut(target);
                m.momx = m.momx.wrapping_add(fixed_mul(thrust, finecosine(an)));
                m.momy = m.momy.wrapping_add(fixed_mul(thrust, finesine(an)));
            }
        }
        if let Some(p) = player {
            let sec = self.sector_of(target);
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
        self.mo_mut(target).health -= damage;
        if self.mo(target).health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        if self.p_random() < info.painchance && self.mo(target).flags & MF_SKULLFLY == 0 {
            self.mo_mut(target).flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mo_mut(target).reactiontime = 0;
        let t = self.mo(target).clone();
        if t.threshold == 0 || t.kind == MT_VILE {
            if let Some(s) = source {
                if s != target && self.mo(s).kind != MT_VILE {
                    let m = self.mo_mut(target);
                    m.target = Some(s);
                    m.threshold = BASETHRESHOLD;
                    if m.state == info.spawnstate && info.seestate != S_NULL {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
