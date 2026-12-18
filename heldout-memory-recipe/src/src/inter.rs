// p_inter.c
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

pub const BONUSADD: i32 = 6;
pub const BASETHRESHOLD: i32 = 100;

impl Game {
    pub fn p_give_ammo(&mut self, pn: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo >= NUMAMMO {
            return false;
        }
        let p = &self.players[pn];
        if p.ammo[ammo] == p.maxammo[ammo] {
            return false;
        }
        let mut num = if num != 0 { num * self.clipammo[ammo] } else { self.clipammo[ammo] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 {
            num <<= 1;
        }
        let p = &mut self.players[pn];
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

    pub fn p_give_weapon(&mut self, pn: usize, weapon: usize, dropped: bool) -> bool {
        let ammo = self.weaponinfo[weapon].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[weapon] {
                return false;
            }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[weapon] = true;
            if self.deathmatch != 0 {
                self.p_give_ammo(pn, ammo, 5);
            } else {
                self.p_give_ammo(pn, ammo, 2);
            }
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer {
                self.s_start_sound(None, SFX_WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO {
            if dropped { self.p_give_ammo(pn, ammo, 1) } else { self.p_give_ammo(pn, ammo, 2) }
        } else {
            false
        };
        let gaveweapon = if self.players[pn].weaponowned[weapon] {
            false
        } else {
            self.players[pn].weaponowned[weapon] = true;
            self.players[pn].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn p_give_body(&mut self, pn: usize, num: i32) -> bool {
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
            self.mobjs[mo].health = h;
        }
        true
    }

    pub fn p_give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let hits = armortype * 100;
        let p = &mut self.players[pn];
        if p.armorpoints >= hits {
            return false;
        }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    pub fn p_give_card(&mut self, pn: usize, card: usize) {
        let p = &mut self.players[pn];
        if p.cards[card] {
            return;
        }
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    pub fn p_give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => { self.players[pn].powers[power] = INVULNTICS; return true; }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                if let Some(mo) = self.players[pn].mo { self.mobjs[mo].flags |= MF_SHADOW; }
                return true;
            }
            PW_INFRARED => { self.players[pn].powers[power] = INFRATICS; return true; }
            PW_IRONFEET => { self.players[pn].powers[power] = IRONTICS; return true; }
            PW_STRENGTH => {
                self.p_give_body(pn, 100);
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

    pub fn p_touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let delta = self.mobjs[special].z - self.mobjs[toucher].z;
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        let mut sound = SFX_ITEMUP;
        let Some(pn) = self.mobjs[toucher].player else { return };
        if self.mobjs[toucher].health <= 0 {
            return;
        }
        let sflags = self.mobjs[special].flags;
        let dropped = sflags & MF_DROPPED != 0;
        let msg: &str;
        match self.mobjs[special].sprite {
            SPR_ARM1 => {
                if !self.p_give_armor(pn, self.deh.green_armor_class) { return; }
                msg = "GOTARMOR";
            }
            SPR_ARM2 => {
                if !self.p_give_armor(pn, self.deh.blue_armor_class) { return; }
                msg = "GOTMEGA";
            }
            SPR_BON1 => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > self.deh.max_health { p.health = self.deh.max_health; }
                let h = p.health;
                self.mobjs[toucher].health = h;
                msg = "GOTHTHBONUS";
            }
            SPR_BON2 => {
                let p = &mut self.players[pn];
                p.armorpoints += 1;
                if p.armorpoints > self.deh.max_armor { p.armorpoints = self.deh.max_armor; }
                if p.armortype == 0 { p.armortype = 1; }
                msg = "GOTARMBONUS";
            }
            SPR_SOUL => {
                let p = &mut self.players[pn];
                p.health += self.deh.soulsphere_health;
                if p.health > self.deh.max_soulsphere { p.health = self.deh.max_soulsphere; }
                let h = p.health;
                self.mobjs[toucher].health = h;
                msg = "GOTSUPER";
                sound = SFX_GETPOW;
            }
            SPR_MEGA => {
                if !self.commercial() { return; }
                self.players[pn].health = self.deh.megasphere_health;
                self.mobjs[toucher].health = self.deh.megasphere_health;
                self.p_give_armor(pn, self.deh.blue_armor_class);
                msg = "GOTMSPHERE";
                sound = SFX_GETPOW;
            }
            SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU => {
                let (card, m) = match self.mobjs[special].sprite {
                    SPR_BKEY => (IT_BLUECARD, "GOTBLUECARD"),
                    SPR_YKEY => (IT_YELLOWCARD, "GOTYELWCARD"),
                    SPR_RKEY => (IT_REDCARD, "GOTREDCARD"),
                    SPR_BSKU => (IT_BLUESKULL, "GOTBLUESKUL"),
                    SPR_YSKU => (IT_YELLOWSKULL, "GOTYELWSKUL"),
                    _ => (IT_REDSKULL, "GOTREDSKULL"),
                };
                if !self.players[pn].cards[card] {
                    self.players[pn].message = Some(self.s(m));
                }
                self.p_give_card(pn, card);
                if self.netgame { return; }
                msg = "";
            }
            SPR_STIM => {
                if !self.p_give_body(pn, 10) { return; }
                msg = "GOTSTIM";
            }
            SPR_MEDI => {
                if !self.p_give_body(pn, 25) { return; }
                msg = if self.players[pn].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            SPR_PINV => {
                if !self.p_give_power(pn, PW_INVULNERABILITY) { return; }
                msg = "GOTINVUL"; sound = SFX_GETPOW;
            }
            SPR_PSTR => {
                if !self.p_give_power(pn, PW_STRENGTH) { return; }
                msg = "GOTBERSERK";
                if self.players[pn].readyweapon != WP_FIST { self.players[pn].pendingweapon = WP_FIST; }
                sound = SFX_GETPOW;
            }
            SPR_PINS => {
                if !self.p_give_power(pn, PW_INVISIBILITY) { return; }
                msg = "GOTINVIS"; sound = SFX_GETPOW;
            }
            SPR_SUIT => {
                if !self.p_give_power(pn, PW_IRONFEET) { return; }
                msg = "GOTSUIT"; sound = SFX_GETPOW;
            }
            SPR_PMAP => {
                if !self.p_give_power(pn, PW_ALLMAP) { return; }
                msg = "GOTMAP"; sound = SFX_GETPOW;
            }
            SPR_PVIS => {
                if !self.p_give_power(pn, PW_INFRARED) { return; }
                msg = "GOTVISOR"; sound = SFX_GETPOW;
            }
            SPR_CLIP => {
                if !self.p_give_ammo(pn, AM_CLIP, if dropped { 0 } else { 1 }) { return; }
                msg = "GOTCLIP";
            }
            SPR_AMMO => { if !self.p_give_ammo(pn, AM_CLIP, 5) { return; } msg = "GOTCLIPBOX"; }
            SPR_ROCK => { if !self.p_give_ammo(pn, AM_MISL, 1) { return; } msg = "GOTROCKET"; }
            SPR_BROK => { if !self.p_give_ammo(pn, AM_MISL, 5) { return; } msg = "GOTROCKBOX"; }
            SPR_CELL => { if !self.p_give_ammo(pn, AM_CELL, 1) { return; } msg = "GOTCELL"; }
            SPR_CELP => { if !self.p_give_ammo(pn, AM_CELL, 5) { return; } msg = "GOTCELLBOX"; }
            SPR_SHEL => { if !self.p_give_ammo(pn, AM_SHELL, 1) { return; } msg = "GOTSHELLS"; }
            SPR_SBOX => { if !self.p_give_ammo(pn, AM_SHELL, 5) { return; } msg = "GOTSHELLBOX"; }
            SPR_BPAK => {
                if !self.players[pn].backpack {
                    for i in 0..NUMAMMO { self.players[pn].maxammo[i] *= 2; }
                    self.players[pn].backpack = true;
                }
                for i in 0..NUMAMMO { self.p_give_ammo(pn, i, 1); }
                msg = "GOTBACKPACK";
            }
            SPR_BFUG => { if !self.p_give_weapon(pn, WP_BFG, false) { return; } msg = "GOTBFG9000"; sound = SFX_WPNUP; }
            SPR_MGUN => { if !self.p_give_weapon(pn, WP_CHAINGUN, dropped) { return; } msg = "GOTCHAINGUN"; sound = SFX_WPNUP; }
            SPR_CSAW => { if !self.p_give_weapon(pn, WP_CHAINSAW, false) { return; } msg = "GOTCHAINSAW"; sound = SFX_WPNUP; }
            SPR_LAUN => { if !self.p_give_weapon(pn, WP_MISSILE, false) { return; } msg = "GOTLAUNCHER"; sound = SFX_WPNUP; }
            SPR_PLAS => { if !self.p_give_weapon(pn, WP_PLASMA, false) { return; } msg = "GOTPLASMA"; sound = SFX_WPNUP; }
            SPR_SHOT => { if !self.p_give_weapon(pn, WP_SHOTGUN, dropped) { return; } msg = "GOTSHOTGUN"; sound = SFX_WPNUP; }
            SPR_SGN2 => { if !self.p_give_weapon(pn, WP_SUPERSHOTGUN, dropped) { return; } msg = "GOTSHOTGUN2"; sound = SFX_WPNUP; }
            _ => {
                eprintln!("P_SpecialThing: Unknown gettable thing");
                return;
            }
        }
        if !msg.is_empty() {
            self.players[pn].message = Some(self.s(msg));
        }
        if sflags & MF_COUNTITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.p_remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.s_start_sound(None, sound);
        }
    }

    pub fn p_kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.type_ != MT_SKULL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target].flags;
        let tplayer = self.mobjs[target].player;
        let splayer = source.and_then(|s| self.mobjs[s].player);
        if let Some(sp) = splayer {
            if tflags & MF_COUNTKILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = tplayer {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && tflags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.p_drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let info = self.mobjinfo[self.mobjs[target].type_];
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != S_NULL {
            self.p_set_mobj_state(target, info.xdeathstate);
        } else {
            self.p_set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        let t = &mut self.mobjs[target];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
        let item = match t.type_ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (t.x, t.y);
        let mo = self.p_spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    pub fn p_damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.mobjs[target].health <= 0 {
            return;
        }
        if self.mobjs[target].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0; t.momy = 0; t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let src_chainsaw = match source {
                Some(s) => match self.mobjs[s].player {
                    Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                    None => false,
                },
                None => false,
            };
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !src_chainsaw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.mobjinfo[t.type_].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
                if damage < 40 && damage > t.health && t.z - iz > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust *= 4;
                }
                let a = (ang >> ANGLETOFINESHIFT) as usize;
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(pn) = player {
            let sec = self.lv.subsectors[self.mobjs[target].subsector].sector;
            if self.lv.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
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
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.p_kill_mobj(source, target);
            return;
        }
        let info = self.mobjinfo[self.mobjs[target].type_];
        if self.p_random() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.p_set_mobj_state(target, info.painstate);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if t.threshold == 0 || t.type_ == MT_VILE {
            if let Some(s) = source {
                if s != target && self.mobjs[s].type_ != MT_VILE {
                    let t = &mut self.mobjs[target];
                    t.target = Some(s);
                    t.threshold = BASETHRESHOLD;
                    if t.state == info.spawnstate && info.seestate != S_NULL {
                        self.p_set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
