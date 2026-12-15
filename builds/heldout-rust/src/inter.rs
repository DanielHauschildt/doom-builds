// Items, damage, death (p_inter.c)
use crate::defs::*;
use crate::game::*;
use crate::info::*;

pub const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    pub fn give_ammo(&mut self, pn: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO { return false; }
        if ammo < 0 || ammo as usize >= NUMAMMO { crate::fatal(&format!("P_GiveAmmo: bad type {}", ammo)); }
        let a = ammo as usize;
        let skill = self.gameskill;
        let p = &mut self.players[pn];
        if p.ammo[a] == p.maxammo[a] { return false; }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == SK_BABY || skill == SK_NIGHTMARE { num <<= 1; }
        let old = p.ammo[a];
        p.ammo[a] += num;
        if p.ammo[a] > p.maxammo[a] { p.ammo[a] = p.maxammo[a]; }
        if old != 0 { return true; }
        let rw = p.readyweapon;
        let own = p.weaponowned;
        match ammo {
            AM_CLIP => if rw == WP_FIST { p.pendingweapon = if own[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL }; },
            AM_SHELL => if (rw == WP_FIST || rw == WP_PISTOL) && own[WP_SHOTGUN as usize] { p.pendingweapon = WP_SHOTGUN; },
            AM_CELL => if (rw == WP_FIST || rw == WP_PISTOL) && own[WP_PLASMA as usize] { p.pendingweapon = WP_PLASMA; },
            AM_MISL => if rw == WP_FIST && own[WP_MISSILE as usize] { p.pendingweapon = WP_MISSILE; },
            _ => {}
        }
        true
    }

    pub fn give_weapon(&mut self, pn: usize, weapon: i32, dropped: bool) -> bool {
        let w = weapon as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[w] { return false; }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[w] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(pn, WEAPONINFO[w].ammo, n);
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer { self.start_sound(SoundOrigin::None, sfx_wpnup); }
            return false;
        }
        let gaveammo = if WEAPONINFO[w].ammo != AM_NOAMMO {
            self.give_ammo(pn, WEAPONINFO[w].ammo, if dropped { 1 } else { 2 })
        } else { false };
        let gaveweapon = if self.players[pn].weaponowned[w] { false } else {
            self.players[pn].weaponowned[w] = true;
            self.players[pn].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= MAXHEALTH { return false; }
        p.health += num;
        if p.health > MAXHEALTH { p.health = MAXHEALTH; }
        let h = p.health;
        let mo = p.mo.unwrap();
        self.mobjs[mo].health = h;
        true
    }

    pub fn give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = armortype * 100;
        if p.armorpoints >= hits { return false; }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    pub fn give_card(&mut self, pn: usize, card: usize) {
        let p = &mut self.players[pn];
        if p.cards[card] { return; }
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    pub fn give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => { self.players[pn].powers[power] = INVULNTICS; true }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                let mo = self.players[pn].mo.unwrap();
                self.mobjs[mo].flags |= MF_SHADOW;
                true
            }
            PW_INFRARED => { self.players[pn].powers[power] = INFRATICS; true }
            PW_IRONFEET => { self.players[pn].powers[power] = IRONTICS; true }
            PW_STRENGTH => { self.give_body(pn, 100); self.players[pn].powers[power] = 1; true }
            _ => {
                if self.players[pn].powers[power] != 0 { return false; }
                self.players[pn].powers[power] = 1;
                true
            }
        }
    }

    fn set_msg(&mut self, pn: usize, key: &str) {
        let t = self.text(key);
        self.players[pn].message = Some(t);
    }

    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT { return; }
        let mut sound = sfx_itemup;
        let pn = match self.mobjs[toucher].player { Some(p) => p, None => return };
        if self.mobjs[toucher].health <= 0 { return; }
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let spr = self.mobjs[special].sprite;
        macro_rules! fail_if { ($e:expr) => { if !$e { return; } } }
        macro_rules! key { ($card:expr, $msg:expr) => {{
            if !self.players[pn].cards[$card] { self.set_msg(pn, $msg); }
            self.give_card(pn, $card);
            if self.netgame { return; }
        }} }
        match spr {
            SPR_ARM1 => { fail_if!(self.give_armor(pn, 1)); self.set_msg(pn, "GOTARMOR"); }
            SPR_ARM2 => { fail_if!(self.give_armor(pn, 2)); self.set_msg(pn, "GOTMEGA"); }
            SPR_BON1 => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > 200 { p.health = 200; }
                let h = p.health;
                let mo = p.mo.unwrap_or(toucher);
                self.mobjs[mo].health = h;
                self.set_msg(pn, "GOTHTHBONUS");
            }
            SPR_BON2 => {
                let p = &mut self.players[pn];
                p.armorpoints += 1;
                if p.armorpoints > 200 { p.armorpoints = 200; }
                if p.armortype == 0 { p.armortype = 1; }
                self.set_msg(pn, "GOTARMBONUS");
            }
            SPR_SOUL => {
                let p = &mut self.players[pn];
                p.health += 100;
                if p.health > 200 { p.health = 200; }
                let h = p.health;
                let mo = p.mo.unwrap_or(toucher);
                self.mobjs[mo].health = h;
                self.set_msg(pn, "GOTSUPER");
                sound = sfx_getpow;
            }
            SPR_MEGA => {
                if self.gamemode != GameMode::Commercial { return; }
                self.players[pn].health = 200;
                let mo = self.players[pn].mo.unwrap_or(toucher);
                self.mobjs[mo].health = 200;
                self.give_armor(pn, 2);
                self.set_msg(pn, "GOTMSPHERE");
                sound = sfx_getpow;
            }
            SPR_BKEY => key!(IT_BLUECARD, "GOTBLUECARD"),
            SPR_YKEY => key!(IT_YELLOWCARD, "GOTYELWCARD"),
            SPR_RKEY => key!(IT_REDCARD, "GOTREDCARD"),
            SPR_BSKU => key!(IT_BLUESKULL, "GOTBLUESKUL"),
            SPR_YSKU => key!(IT_YELLOWSKULL, "GOTYELWSKUL"),
            SPR_RSKU => key!(IT_REDSKULL, "GOTREDSKULL"),
            SPR_STIM => { fail_if!(self.give_body(pn, 10)); self.set_msg(pn, "GOTSTIM"); }
            SPR_MEDI => {
                fail_if!(self.give_body(pn, 25));
                if self.players[pn].health < 25 { self.set_msg(pn, "GOTMEDINEED"); } else { self.set_msg(pn, "GOTMEDIKIT"); }
            }
            SPR_PINV => { fail_if!(self.give_power(pn, PW_INVULNERABILITY)); self.set_msg(pn, "GOTINVUL"); sound = sfx_getpow; }
            SPR_PSTR => {
                fail_if!(self.give_power(pn, PW_STRENGTH));
                self.set_msg(pn, "GOTBERSERK");
                if self.players[pn].readyweapon != WP_FIST { self.players[pn].pendingweapon = WP_FIST; }
                sound = sfx_getpow;
            }
            SPR_PINS => { fail_if!(self.give_power(pn, PW_INVISIBILITY)); self.set_msg(pn, "GOTINVIS"); sound = sfx_getpow; }
            SPR_SUIT => { fail_if!(self.give_power(pn, PW_IRONFEET)); self.set_msg(pn, "GOTSUIT"); sound = sfx_getpow; }
            SPR_PMAP => { fail_if!(self.give_power(pn, PW_ALLMAP)); self.set_msg(pn, "GOTMAP"); sound = sfx_getpow; }
            SPR_PVIS => { fail_if!(self.give_power(pn, PW_INFRARED)); self.set_msg(pn, "GOTVISOR"); sound = sfx_getpow; }
            SPR_CLIP => { fail_if!(self.give_ammo(pn, AM_CLIP, if dropped { 0 } else { 1 })); self.set_msg(pn, "GOTCLIP"); }
            SPR_AMMO => { fail_if!(self.give_ammo(pn, AM_CLIP, 5)); self.set_msg(pn, "GOTCLIPBOX"); }
            SPR_ROCK => { fail_if!(self.give_ammo(pn, AM_MISL, 1)); self.set_msg(pn, "GOTROCKET"); }
            SPR_BROK => { fail_if!(self.give_ammo(pn, AM_MISL, 5)); self.set_msg(pn, "GOTROCKBOX"); }
            SPR_CELL => { fail_if!(self.give_ammo(pn, AM_CELL, 1)); self.set_msg(pn, "GOTCELL"); }
            SPR_CELP => { fail_if!(self.give_ammo(pn, AM_CELL, 5)); self.set_msg(pn, "GOTCELLBOX"); }
            SPR_SHEL => { fail_if!(self.give_ammo(pn, AM_SHELL, 1)); self.set_msg(pn, "GOTSHELLS"); }
            SPR_SBOX => { fail_if!(self.give_ammo(pn, AM_SHELL, 5)); self.set_msg(pn, "GOTSHELLBOX"); }
            SPR_BPAK => {
                if !self.players[pn].backpack {
                    for i in 0..NUMAMMO { self.players[pn].maxammo[i] *= 2; }
                    self.players[pn].backpack = true;
                }
                for i in 0..NUMAMMO as i32 { self.give_ammo(pn, i, 1); }
                self.set_msg(pn, "GOTBACKPACK");
            }
            SPR_BFUG => { fail_if!(self.give_weapon(pn, WP_BFG, false)); self.set_msg(pn, "GOTBFG9000"); sound = sfx_wpnup; }
            SPR_MGUN => { fail_if!(self.give_weapon(pn, WP_CHAINGUN, dropped)); self.set_msg(pn, "GOTCHAINGUN"); sound = sfx_wpnup; }
            SPR_CSAW => { fail_if!(self.give_weapon(pn, WP_CHAINSAW, false)); self.set_msg(pn, "GOTCHAINSAW"); sound = sfx_wpnup; }
            SPR_LAUN => { fail_if!(self.give_weapon(pn, WP_MISSILE, false)); self.set_msg(pn, "GOTLAUNCHER"); sound = sfx_wpnup; }
            SPR_PLAS => { fail_if!(self.give_weapon(pn, WP_PLASMA, false)); self.set_msg(pn, "GOTPLASMA"); sound = sfx_wpnup; }
            SPR_SHOT => { fail_if!(self.give_weapon(pn, WP_SHOTGUN, dropped)); self.set_msg(pn, "GOTSHOTGUN"); sound = sfx_wpnup; }
            SPR_SGN2 => { fail_if!(self.give_weapon(pn, WP_SUPERSHOTGUN, dropped)); self.set_msg(pn, "GOTSHOTGUN2"); sound = sfx_wpnup; }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if self.mobjs[special].flags & MF_COUNTITEM != 0 { self.players[pn].itemcount += 1; }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer { self.start_sound(SoundOrigin::None, sound); }
    }

    pub fn kill_mobj(&mut self, source: Option<usize>, target: usize) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.type_ != MT_SKULL { t.flags &= !MF_NOGRAVITY; }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tplayer = self.mobjs[target].player;
        let sp = source.and_then(|s| self.mobjs[s].player);
        if let Some(sp) = sp {
            if self.mobjs[target].flags & MF_COUNTKILL != 0 { self.players[sp].killcount += 1; }
            if let Some(tp) = tplayer { self.players[sp].frags[tp] += 1; }
        } else if !self.netgame && self.mobjs[target].flags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() { self.players[tp].frags[tp] += 1; }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive { self.am_stop(); }
        }
        let info = *self.info(target);
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != S_NULL {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        self.mobjs[target].tics -= r;
        if self.mobjs[target].tics < 1 { self.mobjs[target].tics = 1; }
        let item = match self.mobjs[target].type_ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mobjs[target].x, self.mobjs[target].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: usize, inflictor: Option<usize>, source: Option<usize>, mut damage: i32) {
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 { return; }
        if self.mobjs[target].health <= 0 { return; }
        if self.mobjs[target].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0; t.momy = 0; t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == SK_BABY { damage >>= 1; }
        if let Some(inf) = inflictor {
            let saw = match source.and_then(|s| self.mobjs[s].player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !saw {
                let mut ang = point_to_angle2(self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[target].x, self.mobjs[target].y);
                let mass = self.info(target).mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
                if damage < 40 && damage > self.mobjs[target].health
                    && self.mobjs[target].z.wrapping_sub(self.mobjs[inf].z) > 64 * FRACUNIT
                    && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = fine(ang);
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(pn) = player {
            let sec = self.sector_of(target);
            if self.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
            }
            let p = &mut self.players[pn];
            if damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) { return; }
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
            if p.health < 0 { p.health = 0; }
            p.attacker = source;
            p.damagecount += damage;
            if p.damagecount > 100 { p.damagecount = 100; }
        }
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let r = self.p_random();
        if r < self.info(target).painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            let ps = self.info(target).painstate;
            self.set_mobj_state(target, ps);
        }
        self.mobjs[target].reactiontime = 0;
        if (self.mobjs[target].threshold == 0 || self.mobjs[target].type_ == MT_VILE) {
            if let Some(s) = source {
                if s != target && self.mobjs[s].type_ != MT_VILE {
                    self.mobjs[target].target = Some(s);
                    self.mobjs[target].threshold = BASETHRESHOLD;
                    let info = *self.info(target);
                    if self.mobjs[target].state == info.spawnstate && info.seestate != S_NULL {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
