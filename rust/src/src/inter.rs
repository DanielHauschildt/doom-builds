//! Item pickups, damage and death (spec chapter 07 §3-6).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

pub const BONUSADD: i32 = 6;
pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;
pub const BASETHRESHOLD: i32 = 100;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    pub fn p_give_ammo(&mut self, pn: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if ammo > NUMAMMO {
            panic!("P_GiveAmmo: bad type {}", ammo);
        }
        let p = &mut self.players[pn];
        if p.ammo[ammo] == p.maxammo[ammo] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if self.gameskill == SK_BABY || self.gameskill == SK_NIGHTMARE {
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
        let o = p.weaponowned;
        match ammo {
            AM_CLIP => {
                if p.readyweapon == WP_FIST {
                    p.pendingweapon = if o[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && o[WP_SHOTGUN as usize] {
                    p.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && o[WP_PLASMA as usize] {
                    p.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if p.readyweapon == WP_FIST && o[WP_MISSILE as usize] {
                    p.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    pub fn p_give_weapon(&mut self, pn: usize, weapon: i32, dropped: bool) -> bool {
        let w = weapon as usize;
        let am = WEAPONINFO[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[w] {
                return false;
            }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[w] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.p_give_ammo(pn, am, n);
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer {
                self.start_sound(SoundOrigin::None, sfx_wpnup);
            }
            return false;
        }
        let gaveammo = if am != AM_NOAMMO { self.p_give_ammo(pn, am, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[pn].weaponowned[w] {
            false
        } else {
            self.players[pn].weaponowned[w] = true;
            self.players[pn].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn p_give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= MAXHEALTH {
            return false;
        }
        p.health += num;
        if p.health > MAXHEALTH {
            p.health = MAXHEALTH;
        }
        let h = p.health;
        let mo = p.mo.unwrap();
        self.mobjs[mo].health = h;
        true
    }

    pub fn p_give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = armortype * 100;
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
            PW_INVULNERABILITY => self.players[pn].powers[power] = INVULNTICS,
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                let mo = self.players[pn].mo.unwrap();
                self.mobjs[mo].flags |= MF_SHADOW;
            }
            PW_INFRARED => self.players[pn].powers[power] = INFRATICS,
            PW_IRONFEET => self.players[pn].powers[power] = IRONTICS,
            PW_STRENGTH => {
                self.p_give_body(pn, 100);
                self.players[pn].powers[power] = 1;
            }
            _ => {
                if self.players[pn].powers[power] != 0 {
                    return false;
                }
                self.players[pn].powers[power] = 1;
            }
        }
        true
    }

    fn set_msg(&mut self, pn: usize, id: &str) {
        let s = self.strings.get(id).cloned().unwrap_or_else(|| id.to_string());
        self.players[pn].message = Some(s);
    }

    pub fn p_touch_special_thing(&mut self, special: usize, toucher: usize) {
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        let mut sound = sfx_itemup;
        let Some(pn) = self.mobjs[toucher].player else { return };
        if self.mobjs[toucher].health <= 0 {
            return;
        }
        let sflags = self.mobjs[special].flags;
        let dropped = sflags & MF_DROPPED != 0;
        let spr = SPRNAMES[self.mobjs[special].sprite as usize];
        macro_rules! fail_if {
            ($e:expr) => {
                if !$e {
                    return;
                }
            };
        }
        let card = |s: &str| -> Option<(usize, &'static str)> {
            match s {
                "BKEY" => Some((0, "GOTBLUECARD")),
                "YKEY" => Some((1, "GOTYELWCARD")),
                "RKEY" => Some((2, "GOTREDCARD")),
                "BSKU" => Some((3, "GOTBLUESKUL")),
                "YSKU" => Some((4, "GOTYELWSKUL")),
                "RSKU" => Some((5, "GOTREDSKULL")),
                _ => None,
            }
        };
        if let Some((c, msg)) = card(spr) {
            if !self.players[pn].cards[c] {
                self.set_msg(pn, msg);
            }
            self.p_give_card(pn, c);
            if self.netgame {
                return;
            }
        } else {
            match spr {
                "ARM1" => {
                    fail_if!(self.p_give_armor(pn, 1));
                    self.set_msg(pn, "GOTARMOR");
                }
                "ARM2" => {
                    fail_if!(self.p_give_armor(pn, 2));
                    self.set_msg(pn, "GOTMEGA");
                }
                "BON1" => {
                    let p = &mut self.players[pn];
                    p.health += 1;
                    if p.health > 200 {
                        p.health = 200;
                    }
                    let h = p.health;
                    self.mobjs[toucher].health = h;
                    self.set_msg(pn, "GOTHTHBONUS");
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
                    self.set_msg(pn, "GOTARMBONUS");
                }
                "SOUL" => {
                    let p = &mut self.players[pn];
                    p.health += 100;
                    if p.health > 200 {
                        p.health = 200;
                    }
                    let h = p.health;
                    self.mobjs[toucher].health = h;
                    self.set_msg(pn, "GOTSUPER");
                    sound = sfx_getpow;
                }
                "MEGA" => {
                    if self.gamemode != GameMode::Commercial {
                        return;
                    }
                    self.players[pn].health = 200;
                    self.mobjs[toucher].health = 200;
                    self.p_give_armor(pn, 2);
                    self.set_msg(pn, "GOTMSPHERE");
                    sound = sfx_getpow;
                }
                "STIM" => {
                    fail_if!(self.p_give_body(pn, 10));
                    self.set_msg(pn, "GOTSTIM");
                }
                "MEDI" => {
                    fail_if!(self.p_give_body(pn, 25));
                    if self.players[pn].health < 25 {
                        self.set_msg(pn, "GOTMEDINEED");
                    } else {
                        self.set_msg(pn, "GOTMEDIKIT");
                    }
                }
                "PINV" | "PSTR" | "PINS" | "SUIT" | "PMAP" | "PVIS" => {
                    let (pw, msg) = match spr {
                        "PINV" => (PW_INVULNERABILITY, "GOTINVUL"),
                        "PSTR" => (PW_STRENGTH, "GOTBERSERK"),
                        "PINS" => (PW_INVISIBILITY, "GOTINVIS"),
                        "SUIT" => (PW_IRONFEET, "GOTSUIT"),
                        "PMAP" => (PW_ALLMAP, "GOTMAP"),
                        _ => (PW_INFRARED, "GOTVISOR"),
                    };
                    fail_if!(self.p_give_power(pn, pw));
                    if pw == PW_STRENGTH && self.players[pn].readyweapon != WP_FIST {
                        self.players[pn].pendingweapon = WP_FIST;
                    }
                    self.set_msg(pn, msg);
                    sound = sfx_getpow;
                }
                "CLIP" => {
                    fail_if!(self.p_give_ammo(pn, AM_CLIP, if dropped { 0 } else { 1 }));
                    self.set_msg(pn, "GOTCLIP");
                }
                "AMMO" => {
                    fail_if!(self.p_give_ammo(pn, AM_CLIP, 5));
                    self.set_msg(pn, "GOTCLIPBOX");
                }
                "ROCK" => {
                    fail_if!(self.p_give_ammo(pn, AM_MISL, 1));
                    self.set_msg(pn, "GOTROCKET");
                }
                "BROK" => {
                    fail_if!(self.p_give_ammo(pn, AM_MISL, 5));
                    self.set_msg(pn, "GOTROCKBOX");
                }
                "CELL" => {
                    fail_if!(self.p_give_ammo(pn, AM_CELL, 1));
                    self.set_msg(pn, "GOTCELL");
                }
                "CELP" => {
                    fail_if!(self.p_give_ammo(pn, AM_CELL, 5));
                    self.set_msg(pn, "GOTCELLBOX");
                }
                "SHEL" => {
                    fail_if!(self.p_give_ammo(pn, AM_SHELL, 1));
                    self.set_msg(pn, "GOTSHELLS");
                }
                "SBOX" => {
                    fail_if!(self.p_give_ammo(pn, AM_SHELL, 5));
                    self.set_msg(pn, "GOTSHELLBOX");
                }
                "BPAK" => {
                    if !self.players[pn].backpack {
                        for i in 0..NUMAMMO {
                            self.players[pn].maxammo[i] *= 2;
                        }
                        self.players[pn].backpack = true;
                    }
                    for i in 0..NUMAMMO {
                        self.p_give_ammo(pn, i, 1);
                    }
                    self.set_msg(pn, "GOTBACKPACK");
                }
                "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                    let (w, d, msg) = match spr {
                        "BFUG" => (WP_BFG, false, "GOTBFG9000"),
                        "MGUN" => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                        "CSAW" => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                        "LAUN" => (WP_MISSILE, false, "GOTLAUNCHER"),
                        "PLAS" => (WP_PLASMA, false, "GOTPLASMA"),
                        "SHOT" => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                        _ => (WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
                    };
                    fail_if!(self.p_give_weapon(pn, w, d));
                    self.set_msg(pn, msg);
                    sound = sfx_wpnup;
                }
                _ => panic!("P_SpecialThing: Unknown gettable thing"),
            }
        }
        if sflags & MF_COUNTITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.p_remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    pub fn p_kill_mobj(&mut self, source: Option<usize>, target: usize) {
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
            self.players[tp].playerstate = PST_DEAD;
            self.p_drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.automapactive = false;
            }
        }
        let info = self.mobjinfo[self.mobjs[target].type_];
        if self.mobjs[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.p_set_mobj_state(target, info.xdeathstate as usize);
        } else {
            self.p_set_mobj_state(target, info.deathstate as usize);
        }
        let r = self.p_random() & 3;
        self.mobjs[target].tics -= r;
        if self.mobjs[target].tics < 1 {
            self.mobjs[target].tics = 1;
        }
        let item = match self.mobjs[target].type_ {
            t if t == MT_WOLFSS || t == MT_POSSESSED => MT_CLIP,
            t if t == MT_SHOTGUY => MT_SHOTGUN,
            t if t == MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mobjs[target].x, self.mobjs[target].y);
        let mo = self.p_spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    pub fn p_damage_mobj(&mut self, target: usize, inflictor: Option<usize>, source: Option<usize>, damage: i32) {
        let mut damage = damage;
        if self.mobjs[target].flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.mobjs[target].health <= 0 {
            return;
        }
        if self.mobjs[target].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[target];
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let player = self.mobjs[target].player;
        if player.is_some() && self.gameskill == SK_BABY {
            damage >>= 1;
        }
        let info = self.mobjinfo[self.mobjs[target].type_];
        if let Some(inf) = inflictor {
            let saw = match source {
                Some(s) => match self.mobjs[s].player {
                    Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                    None => false,
                },
                None => false,
            };
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !saw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / info.mass;
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = (ang >> ANGLETOFINESHIFT) as usize;
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(pn) = player {
            let sec = self.mo_sector(target);
            if self.lv.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
            }
            let p = &mut self.players[pn];
            if damage < 1000 && ((p.cheats & CF_GODMODE) != 0 || p.powers[PW_INVULNERABILITY] != 0) {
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
        if self.p_random() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.p_set_mobj_state(target, info.painstate as usize);
        }
        self.mobjs[target].reactiontime = 0;
        let t = &self.mobjs[target];
        if (t.threshold == 0 || t.type_ == MT_VILE) && source.is_some() && source != Some(target) && self.mobjs[source.unwrap()].type_ != MT_VILE {
            let t = &mut self.mobjs[target];
            t.target = source;
            t.threshold = BASETHRESHOLD;
            if t.state == info.spawnstate as usize && info.seestate != 0 {
                self.p_set_mobj_state(target, info.seestate as usize);
            }
        }
    }
}
