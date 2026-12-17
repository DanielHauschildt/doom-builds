// Items, damage and death (chapter 07 §4-§7).
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    pub fn give_ammo(&mut self, pn: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo < 0 || ammo as usize >= NUMAMMO {
            return false;
        }
        let a = ammo as usize;
        let skill = self.gameskill;
        let p = &mut self.players[pn];
        if p.ammo[a] == p.maxammo[a] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == 0 || skill == 4 {
            num <<= 1;
        }
        let old = p.ammo[a];
        p.ammo[a] += num;
        if p.ammo[a] > p.maxammo[a] {
            p.ammo[a] = p.maxammo[a];
        }
        if old != 0 {
            return true;
        }
        match a {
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

    fn give_weapon(&mut self, pn: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.weaponinfo[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[weapon as usize] {
                return false;
            }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[weapon as usize] = true;
            if self.deathmatch != 0 {
                self.give_ammo(pn, ammo, 5);
            } else {
                self.give_ammo(pn, ammo, 2);
            }
            self.players[pn].pendingweapon = weapon;
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO {
            if dropped { self.give_ammo(pn, ammo, 1) } else { self.give_ammo(pn, ammo, 2) }
        } else {
            false
        };
        let p = &mut self.players[pn];
        let gaveweapon = if p.weaponowned[weapon as usize] {
            false
        } else {
            p.weaponowned[weapon as usize] = true;
            p.pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    fn give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= MAXHEALTH {
            return false;
        }
        p.health += num;
        if p.health > MAXHEALTH {
            p.health = MAXHEALTH;
        }
        let h = p.health;
        let mo = p.mo;
        self.mom(mo).health = h;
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

    fn give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[pn].powers[power] = 30 * 35;
                true
            }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = 60 * 35;
                let mo = self.players[pn].mo;
                self.mom(mo).flags |= MF_SHADOWED;
                true
            }
            PW_INFRARED => {
                self.players[pn].powers[power] = 120 * 35;
                true
            }
            PW_IRONFEET => {
                self.players[pn].powers[power] = 60 * 35;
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

    pub fn touch_special_thing(&mut self, special: i32, toucher: i32) {
        let delta = self.mo(special).z.wrapping_sub(self.mo(toucher).z);
        if delta > self.mo(toucher).height || delta < -8 * FRACUNIT {
            return;
        }
        if self.mo(toucher).health <= 0 {
            return;
        }
        let pn = self.mo(toucher).player;
        if pn < 0 {
            return;
        }
        let pn = pn as usize;
        let sprite = self.mo(special).sprite;
        let dropped = self.mo(special).flags & MF_DROPPED != 0;
        let name = SPRNAMES[sprite as usize];
        let msg: &str;
        match name {
            "ARM1" => {
                if !self.give_armor(pn, 1) {
                    return;
                }
                msg = "GOTARMOR";
            }
            "ARM2" => {
                if !self.give_armor(pn, 2) {
                    return;
                }
                msg = "GOTMEGA";
            }
            "BON1" => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > 200 {
                    p.health = 200;
                }
                let (h, mo) = (p.health, p.mo);
                self.mom(mo).health = h;
                msg = "GOTHTHBONUS";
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
                msg = "GOTARMBONUS";
            }
            "SOUL" => {
                let p = &mut self.players[pn];
                p.health += 100;
                if p.health > 200 {
                    p.health = 200;
                }
                let (h, mo) = (p.health, p.mo);
                self.mom(mo).health = h;
                msg = "GOTSUPER";
            }
            "MEGA" => {
                if self.gamemode != GameMode::Commercial {
                    return;
                }
                self.players[pn].health = 200;
                let mo = self.players[pn].mo;
                self.mom(mo).health = 200;
                self.give_armor(pn, 2);
                msg = "GOTMSPHERE";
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
                if !self.players[pn].cards[card] {
                    self.players[pn].message = Some(self.text(m));
                }
                self.give_card(pn, card);
                if self.netgame {
                    return;
                }
                self.finish_pickup(pn, special);
                return;
            }
            "STIM" => {
                if !self.give_body(pn, 10) {
                    return;
                }
                msg = "GOTSTIM";
            }
            "MEDI" => {
                if !self.give_body(pn, 25) {
                    return;
                }
                msg = if self.players[pn].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            "PINV" => {
                if !self.give_power(pn, PW_INVULNERABILITY) {
                    return;
                }
                msg = "GOTINVUL";
            }
            "PSTR" => {
                if !self.give_power(pn, PW_STRENGTH) {
                    return;
                }
                msg = "GOTBERSERK";
                if self.players[pn].readyweapon != WP_FIST {
                    self.players[pn].pendingweapon = WP_FIST;
                }
            }
            "PINS" => {
                if !self.give_power(pn, PW_INVISIBILITY) {
                    return;
                }
                msg = "GOTINVIS";
            }
            "SUIT" => {
                if !self.give_power(pn, PW_IRONFEET) {
                    return;
                }
                msg = "GOTSUIT";
            }
            "PMAP" => {
                if !self.give_power(pn, PW_ALLMAP) {
                    return;
                }
                msg = "GOTMAP";
            }
            "PVIS" => {
                if !self.give_power(pn, PW_INFRARED) {
                    return;
                }
                msg = "GOTVISOR";
            }
            "CLIP" => {
                if !self.give_ammo(pn, AM_CLIP as i32, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = "GOTCLIP";
            }
            "AMMO" => {
                if !self.give_ammo(pn, AM_CLIP as i32, 5) {
                    return;
                }
                msg = "GOTCLIPBOX";
            }
            "ROCK" => {
                if !self.give_ammo(pn, AM_MISL as i32, 1) {
                    return;
                }
                msg = "GOTROCKET";
            }
            "BROK" => {
                if !self.give_ammo(pn, AM_MISL as i32, 5) {
                    return;
                }
                msg = "GOTROCKBOX";
            }
            "CELL" => {
                if !self.give_ammo(pn, AM_CELL as i32, 1) {
                    return;
                }
                msg = "GOTCELL";
            }
            "CELP" => {
                if !self.give_ammo(pn, AM_CELL as i32, 5) {
                    return;
                }
                msg = "GOTCELLBOX";
            }
            "SHEL" => {
                if !self.give_ammo(pn, AM_SHELL as i32, 1) {
                    return;
                }
                msg = "GOTSHELLS";
            }
            "SBOX" => {
                if !self.give_ammo(pn, AM_SHELL as i32, 5) {
                    return;
                }
                msg = "GOTSHELLBOX";
            }
            "BPAK" => {
                if !self.players[pn].backpack {
                    let p = &mut self.players[pn];
                    for i in 0..NUMAMMO {
                        p.maxammo[i] *= 2;
                    }
                    p.backpack = true;
                }
                for i in 0..NUMAMMO as i32 {
                    self.give_ammo(pn, i, 1);
                }
                msg = "GOTBACKPACK";
            }
            "BFUG" => {
                if !self.give_weapon(pn, WP_BFG, false) {
                    return;
                }
                msg = "GOTBFG9000";
            }
            "MGUN" => {
                if !self.give_weapon(pn, WP_CHAINGUN, dropped) {
                    return;
                }
                msg = "GOTCHAINGUN";
            }
            "CSAW" => {
                if !self.give_weapon(pn, WP_CHAINSAW, false) {
                    return;
                }
                msg = "GOTCHAINSAW";
            }
            "LAUN" => {
                if !self.give_weapon(pn, WP_MISSILE, false) {
                    return;
                }
                msg = "GOTLAUNCHER";
            }
            "PLAS" => {
                if !self.give_weapon(pn, WP_PLASMA, false) {
                    return;
                }
                msg = "GOTPLASMA";
            }
            "SHOT" => {
                if !self.give_weapon(pn, WP_SHOTGUN, dropped) {
                    return;
                }
                msg = "GOTSHOTGUN";
            }
            "SGN2" => {
                if !self.give_weapon(pn, WP_SUPERSHOTGUN, dropped) {
                    return;
                }
                msg = "GOTSHOTGUN2";
            }
            _ => crate::wad::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        self.players[pn].message = Some(self.text(msg));
        self.finish_pickup(pn, special);
    }

    fn finish_pickup(&mut self, pn: usize, special: i32) {
        if self.mo(special).flags & MF_COUNTS_AS_ITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
    }

    pub fn kill_mobj(&mut self, source: i32, target: i32) {
        {
            let t = self.mom(target);
            t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
            if t.type_ != MT_SKULL {
                t.flags &= !MF_NO_GRAVITY;
            }
            t.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
            t.height >>= 2;
        }
        let tflags = self.mo(target).flags;
        let tplayer = self.mo(target).player;
        if source != -1 && self.mo(source).player >= 0 {
            let sp = self.mo(source).player as usize;
            if tflags & MF_COUNTS_AS_KILL != 0 {
                self.players[sp].killcount += 1;
            }
            if tplayer >= 0 {
                self.players[sp].frags[tplayer as usize] += 1;
            }
        } else if !self.netgame && tflags & MF_COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if tplayer >= 0 {
            let tp = tplayer as usize;
            if source == -1 {
                self.players[tp].frags[tp] += 1;
            }
            self.mom(target).flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.drop_weapon(tp);
        }
        let info = self.mobjinfo[self.mo(target).type_];
        if self.mo(target).health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        {
            let t = self.mom(target);
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        let item = match self.mo(target).type_ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mo(target).x, self.mo(target).y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mom(mo).flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: i32, inflictor: i32, source: i32, mut damage: i32) {
        if self.mo(target).flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.mo(target).health <= 0 {
            return;
        }
        if self.mo(target).flags & MF_CHARGING != 0 {
            let t = self.mom(target);
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let tplayer = self.mo(target).player;
        if tplayer >= 0 && self.gameskill == 0 {
            damage >>= 1;
        }
        if inflictor != -1
            && self.mo(target).flags & MF_NO_CLIPPING == 0
            && (source == -1
                || self.mo(source).player < 0
                || self.players[self.mo(source).player as usize].readyweapon != WP_CHAINSAW)
        {
            let (ix, iy, iz) = (self.mo(inflictor).x, self.mo(inflictor).y, self.mo(inflictor).z);
            let t = self.mo(target);
            let mut ang = point_to_angle2(ix, iy, t.x, t.y);
            let mass = self.mobjinfo[t.type_].mass;
            let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
            if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let t = self.mom(target);
            t.momx = t.momx.wrapping_add(fixed_mul(thrust, cos_a(ang)));
            t.momy = t.momy.wrapping_add(fixed_mul(thrust, sin_a(ang)));
        }
        if tplayer >= 0 {
            let tp = tplayer as usize;
            let sec = self.mo(target).sector;
            if self.lv.sectors[sec as usize].special == 11 && damage >= self.mo(target).health {
                damage = self.mo(target).health - 1;
            }
            let p = &mut self.players[tp];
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
            let t = self.mom(target);
            t.health -= damage;
        }
        if self.mo(target).health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.mobjinfo[self.mo(target).type_];
        if self.p_random() < info.painchance && self.mo(target).flags & MF_CHARGING == 0 {
            self.mom(target).flags |= MF_JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mom(target).reactiontime = 0;
        let (thr, tty) = (self.mo(target).threshold, self.mo(target).type_);
        if (thr == 0 || tty == MT_VILE) && source != -1 && source != target && self.mo(source).type_ != MT_VILE {
            {
                let t = self.mom(target);
                t.target = source;
                t.threshold = 100;
            }
            if self.mo(target).state == info.spawnstate && info.seestate != 0 {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }
}
