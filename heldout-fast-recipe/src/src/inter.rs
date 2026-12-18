// Items, damage and death (chapter 07 §4-7).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::mobj::ONFLOORZ;
use crate::sound::Origin;

const BONUSADD: i32 = 6;
pub const CLIPAMMO: [i32; NUMAMMO] = [10, 4, 20, 1];
pub const MAXAMMO: [i32; NUMAMMO] = [200, 50, 300, 50];

impl G {
    pub fn give_ammo(&mut self, pl: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if ammo >= NUMAMMO {
            crate::fatal(&format!("P_GiveAmmo: bad type {}", ammo));
        }
        let skill = self.gameskill;
        let p = &mut self.players[pl];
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
                    p.pendingweapon = if p.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_SHOTGUN as usize] {
                    p.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_PLASMA as usize] {
                    p.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if p.readyweapon == WP_FIST && p.weaponowned[WP_MISSILE as usize] {
                    p.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    fn give_weapon(&mut self, pl: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.t.weaponinfo[weapon as usize].ammo as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pl].weaponowned[weapon as usize] {
                return false;
            }
            self.players[pl].bonuscount += BONUSADD;
            self.players[pl].weaponowned[weapon as usize] = true;
            if self.deathmatch != 0 {
                self.give_ammo(pl, ammo, 5);
            } else {
                self.give_ammo(pl, ammo, 2);
            }
            self.players[pl].pendingweapon = weapon;
            if pl == self.consoleplayer {
                self.start_sound(Origin::None, SFX_WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(pl, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[pl].weaponowned[weapon as usize] {
            false
        } else {
            self.players[pl].weaponowned[weapon as usize] = true;
            self.players[pl].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, pl: usize, num: i32) -> bool {
        let maxh = 100;
        let p = &mut self.players[pl];
        if p.health >= maxh {
            return false;
        }
        p.health += num;
        if p.health > maxh {
            p.health = maxh;
        }
        let h = p.health;
        let mo = p.mo;
        self.mobjs[mo as usize].health = h;
        true
    }

    fn give_armor(&mut self, pl: usize, armortype: i32) -> bool {
        let hits = armortype * 100;
        let p = &mut self.players[pl];
        if p.armorpoints >= hits {
            return false;
        }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    fn give_card(&mut self, pl: usize, card: usize) {
        let p = &mut self.players[pl];
        if p.cards[card] {
            return;
        }
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    pub fn give_power(&mut self, pl: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[pl].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[pl].powers[power] = INVISTICS;
                let mo = self.players[pl].mo;
                self.mobjs[mo as usize].flags |= MF_SHADOWED;
                true
            }
            PW_INFRARED => {
                self.players[pl].powers[power] = INFRATICS;
                true
            }
            PW_IRONFEET => {
                self.players[pl].powers[power] = IRONTICS;
                true
            }
            PW_STRENGTH => {
                self.give_body(pl, 100);
                self.players[pl].powers[power] = 1;
                true
            }
            _ => {
                if self.players[pl].powers[power] != 0 {
                    return false;
                }
                self.players[pl].powers[power] = 1;
                true
            }
        }
    }

    pub fn touch_special_thing(&mut self, special: u32, toucher: u32) {
        let (sz, sprite, sflags) = {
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
        if tplayer < 0 {
            return;
        }
        let pl = tplayer as usize;
        let mut sound = SFX_ITEMUP;
        let dropped = sflags & MF_DROPPED != 0;
        let name = SPRNAMES.get(sprite as usize).copied().unwrap_or("");
        let msg: &str;
        match name {
            "ARM1" => {
                if !self.give_armor(pl, 1) {
                    return;
                }
                msg = "GOTARMOR";
            }
            "ARM2" => {
                if !self.give_armor(pl, 2) {
                    return;
                }
                msg = "GOTMEGA";
            }
            "BON1" => {
                let p = &mut self.players[pl];
                p.health += 1;
                if p.health > 200 {
                    p.health = 200;
                }
                let (h, mo) = (p.health, p.mo);
                self.mobjs[mo as usize].health = h;
                msg = "GOTHTHBONUS";
            }
            "BON2" => {
                let p = &mut self.players[pl];
                p.armorpoints += 1;
                if p.armorpoints > 200 {
                    p.armorpoints = 200;
                }
                if p.armortype == 0 {
                    p.armortype = 1;
                }
                msg = "GOTARMBONUS";
            }
            "SOUL" => {
                let p = &mut self.players[pl];
                p.health += 100;
                if p.health > 200 {
                    p.health = 200;
                }
                let (h, mo) = (p.health, p.mo);
                self.mobjs[mo as usize].health = h;
                msg = "GOTSUPER";
                sound = SFX_GETPOW;
            }
            "MEGA" => {
                if !self.commercial {
                    return;
                }
                self.players[pl].health = 200;
                let mo = self.players[pl].mo;
                self.mobjs[mo as usize].health = 200;
                self.give_armor(pl, 2);
                msg = "GOTMSPHERE";
                sound = SFX_GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match name {
                    "BKEY" => (0, "GOTBLUECARD"),
                    "YKEY" => (1, "GOTYELWCARD"),
                    "RKEY" => (2, "GOTREDCARD"),
                    "BSKU" => (3, "GOTBLUESKUL"),
                    "YSKU" => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                if !self.players[pl].cards[card] {
                    let t = self.text(m);
                    self.players[pl].message = Some(t);
                }
                self.give_card(pl, card);
                if self.netgame {
                    return;
                }
                msg = "";
            }
            "STIM" => {
                if !self.give_body(pl, 10) {
                    return;
                }
                msg = "GOTSTIM";
            }
            "MEDI" => {
                if !self.give_body(pl, 25) {
                    return;
                }
                msg = if self.players[pl].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            "PINV" => {
                if !self.give_power(pl, PW_INVULNERABILITY) {
                    return;
                }
                msg = "GOTINVUL";
                sound = SFX_GETPOW;
            }
            "PSTR" => {
                if !self.give_power(pl, PW_STRENGTH) {
                    return;
                }
                msg = "GOTBERSERK";
                if self.players[pl].readyweapon != WP_FIST {
                    self.players[pl].pendingweapon = WP_FIST;
                }
                sound = SFX_GETPOW;
            }
            "PINS" => {
                if !self.give_power(pl, PW_INVISIBILITY) {
                    return;
                }
                msg = "GOTINVIS";
                sound = SFX_GETPOW;
            }
            "SUIT" => {
                if !self.give_power(pl, PW_IRONFEET) {
                    return;
                }
                msg = "GOTSUIT";
                sound = SFX_GETPOW;
            }
            "PMAP" => {
                if !self.give_power(pl, PW_ALLMAP) {
                    return;
                }
                msg = "GOTMAP";
                sound = SFX_GETPOW;
            }
            "PVIS" => {
                if !self.give_power(pl, PW_INFRARED) {
                    return;
                }
                msg = "GOTVISOR";
                sound = SFX_GETPOW;
            }
            "CLIP" => {
                if !self.give_ammo(pl, AM_CLIP, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = "GOTCLIP";
            }
            "AMMO" => {
                if !self.give_ammo(pl, AM_CLIP, 5) {
                    return;
                }
                msg = "GOTCLIPBOX";
            }
            "ROCK" => {
                if !self.give_ammo(pl, AM_MISL, 1) {
                    return;
                }
                msg = "GOTROCKET";
            }
            "BROK" => {
                if !self.give_ammo(pl, AM_MISL, 5) {
                    return;
                }
                msg = "GOTROCKBOX";
            }
            "CELL" => {
                if !self.give_ammo(pl, AM_CELL, 1) {
                    return;
                }
                msg = "GOTCELL";
            }
            "CELP" => {
                if !self.give_ammo(pl, AM_CELL, 5) {
                    return;
                }
                msg = "GOTCELLBOX";
            }
            "SHEL" => {
                if !self.give_ammo(pl, AM_SHELL, 1) {
                    return;
                }
                msg = "GOTSHELLS";
            }
            "SBOX" => {
                if !self.give_ammo(pl, AM_SHELL, 5) {
                    return;
                }
                msg = "GOTSHELLBOX";
            }
            "BPAK" => {
                if !self.players[pl].backpack {
                    for i in 0..NUMAMMO {
                        self.players[pl].maxammo[i] *= 2;
                    }
                    self.players[pl].backpack = true;
                }
                for i in 0..NUMAMMO {
                    self.give_ammo(pl, i, 1);
                }
                msg = "GOTBACKPACK";
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, m, can_drop) = match name {
                    "BFUG" => (WP_BFG, "GOTBFG9000", false),
                    "MGUN" => (WP_CHAINGUN, "GOTCHAINGUN", true),
                    "CSAW" => (WP_CHAINSAW, "GOTCHAINSAW", false),
                    "LAUN" => (WP_MISSILE, "GOTLAUNCHER", false),
                    "PLAS" => (WP_PLASMA, "GOTPLASMA", false),
                    "SHOT" => (WP_SHOTGUN, "GOTSHOTGUN", true),
                    _ => (WP_SUPERSHOTGUN, "GOTSHOTGUN2", true),
                };
                if !self.give_weapon(pl, w, can_drop && dropped) {
                    return;
                }
                msg = m;
                sound = SFX_WPNUP;
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() {
            let t = self.text(msg);
            self.players[pl].message = Some(t);
        }
        if sflags & MF_COUNTS_AS_ITEM != 0 {
            self.players[pl].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[pl].bonuscount += BONUSADD;
        if pl == self.consoleplayer {
            self.start_sound(Origin::None, sound);
        }
    }

    pub fn kill_mobj(&mut self, source: u32, target: u32) {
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
        let splayer = if source != NONE { self.mobjs[source as usize].player } else { -1 };
        if source != NONE && splayer >= 0 {
            if tflags & MF_COUNTS_AS_KILL != 0 {
                self.players[splayer as usize].killcount += 1;
            }
            if tplayer >= 0 {
                self.players[splayer as usize].frags[tplayer as usize] += 1;
            }
        } else if !self.netgame && tflags & MF_COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if tplayer >= 0 {
            let tp = tplayer as usize;
            if source == NONE {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target as usize].flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            if std::env::var("DOOM_DEBUG").is_ok() {
                eprintln!("tic {} player {} died", self.gametic, tp);
            }
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                crate::am::stop(self);
            }
        }
        let ty = self.mobjs[target as usize].type_;
        let info = self.t.mobjinfo[ty as usize];
        if self.mobjs[target as usize].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.rng.p_random() & 3;
        {
            let t = &mut self.mobjs[target as usize];
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        let item = match ty {
            MT_SS_SOLDIER | MT_ZOMBIEMAN => MT_CLIP,
            MT_SHOTGUN_GUY => MT_SHOTGUN_PICKUP,
            MT_CHAINGUNNER => MT_CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (self.mobjs[target as usize].x, self.mobjs[target as usize].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: u32, inflictor: u32, source: u32, damage: i32) {
        let mut damage = damage;
        {
            let t = &mut self.mobjs[target as usize];
            if t.flags & MF_SHOOTABLE == 0 {
                return;
            }
            if t.health <= 0 {
                return;
            }
            if t.flags & MF_CHARGING != 0 {
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
            }
        }
        let tplayer = self.mobjs[target as usize].player;
        if tplayer >= 0 && self.gameskill == 0 {
            damage >>= 1;
        }
        // push
        let src_saw = source != NONE && {
            let sp = self.mobjs[source as usize].player;
            sp >= 0 && self.players[sp as usize].readyweapon == WP_CHAINSAW
        };
        if inflictor != NONE && self.mobjs[target as usize].flags & MF_NO_CLIPPING == 0 && !src_saw {
            let (ix, iy, iz) = {
                let i = &self.mobjs[inflictor as usize];
                (i.x, i.y, i.z)
            };
            let t = &self.mobjs[target as usize];
            let mut ang = point_to_angle2(ix, iy, t.x, t.y);
            let mass = self.t.mobjinfo[t.type_ as usize].mass;
            let mut thrust = if mass != 0 { damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass } else { 0 };
            if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT {
                if self.rng.p_random() & 1 != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
            }
            let a = (ang >> ANGLETOFINESHIFT) as usize;
            let t = &mut self.mobjs[target as usize];
            t.momx = t.momx.wrapping_add(fmul(thrust, finecosine(a)));
            t.momy = t.momy.wrapping_add(fmul(thrust, finesine(a)));
        }
        if tplayer >= 0 {
            let pl = tplayer as usize;
            let sec = self.subsectors[self.mobjs[target as usize].subsector as usize].sector;
            let th = self.mobjs[target as usize].health;
            if self.sectors[sec as usize].special == 11 && damage >= th {
                damage = th - 1;
            }
            let p = &mut self.players[pl];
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
        {
            let t = &mut self.mobjs[target as usize];
            t.health -= damage;
            if t.health <= 0 {
                self.kill_mobj(source, target);
                return;
            }
        }
        let ty = self.mobjs[target as usize].type_;
        let info = self.t.mobjinfo[ty as usize];
        let r = self.rng.p_random();
        if r < info.painchance && self.mobjs[target as usize].flags & MF_CHARGING == 0 {
            self.mobjs[target as usize].flags |= MF_JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target as usize].reactiontime = 0;
        let t = &self.mobjs[target as usize];
        if (t.threshold == 0 || t.type_ == MT_ARCH_VILE)
            && source != NONE
            && source != target
            && self.mobjs[source as usize].type_ != MT_ARCH_VILE
        {
            let t = &mut self.mobjs[target as usize];
            t.target = source;
            t.threshold = 100;
            if t.state == info.spawnstate && info.seestate != 0 {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }
}
