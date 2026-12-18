//! Items, damage and death (chapter 07 §4-§7).
use super::fixed::*;
use super::info::{mf, mt};
use super::*;

const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    /// §4.1
    pub fn give_ammo(&mut self, pn: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO || !(0..4).contains(&ammo) {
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
        let oldammo = p.ammo[a];
        p.ammo[a] += num;
        if p.ammo[a] > p.maxammo[a] {
            p.ammo[a] = p.maxammo[a];
        }
        if oldammo != 0 {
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

    /// §4.2
    pub fn give_weapon(&mut self, pn: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.info.weapons[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[weapon as usize] {
                return false;
            }
            self.players[pn].bonuscount += 6;
            self.players[pn].weaponowned[weapon as usize] = true;
            if self.deathmatch != 0 {
                self.give_ammo(pn, ammo, 5);
            } else {
                self.give_ammo(pn, ammo, 2);
            }
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer {
                let s = self.info.sfx_num("wpnup") as i32;
                self.s_start_sound(SndOrigin::None, s);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(pn, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon;
        if self.players[pn].weaponowned[weapon as usize] {
            gaveweapon = false;
        } else {
            gaveweapon = true;
            self.players[pn].weaponowned[weapon as usize] = true;
            self.players[pn].pendingweapon = weapon;
        }
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, pn: usize, num: i32) -> bool {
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
            self.lvl.mobjs[mo].health = h;
        }
        true
    }

    pub fn give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = armortype * 100;
        if p.armorpoints >= hits {
            return false;
        }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    pub fn give_card(&mut self, pn: usize, card: usize) {
        let p = &mut self.players[pn];
        if p.cards[card] {
            return;
        }
        p.bonuscount = 6;
        p.cards[card] = true;
    }

    pub fn give_power(&mut self, pn: usize, power: usize) -> bool {
        if power == PW_INVULNERABILITY {
            self.players[pn].powers[power] = 30 * 35;
            return true;
        }
        if power == PW_INVISIBILITY {
            self.players[pn].powers[power] = 60 * 35;
            if let Some(mo) = self.players[pn].mo {
                self.lvl.mobjs[mo].flags |= mf::SHADOW;
            }
            return true;
        }
        if power == PW_INFRARED {
            self.players[pn].powers[power] = 120 * 35;
            return true;
        }
        if power == PW_IRONFEET {
            self.players[pn].powers[power] = 60 * 35;
            return true;
        }
        if power == PW_STRENGTH {
            self.give_body(pn, 100);
            self.players[pn].powers[power] = 1;
            return true;
        }
        if self.players[pn].powers[power] != 0 {
            return false;
        }
        self.players[pn].powers[power] = 1;
        true
    }

    /// §5.1
    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let (sz, tz, th) = (self.lvl.mobjs[special].z, self.lvl.mobjs[toucher].z, self.lvl.mobjs[toucher].height);
        let delta = sz.wrapping_sub(tz);
        if delta > th || delta < -8 * FRACUNIT {
            return;
        }
        if self.lvl.mobjs[toucher].health <= 0 {
            return;
        }
        let Some(pn) = self.lvl.mobjs[toucher].player else { return };
        let sprite = self.lvl.mobjs[special].sprite;
        let sname = self.info.sprnames[sprite as usize].clone();
        let dropped = self.lvl.mobjs[special].flags & mf::DROPPED != 0;
        let mut sound = "itemup";
        let msg_key: &str;
        macro_rules! refuse {
            () => {
                return
            };
        }
        match sname.as_str() {
            "ARM1" => {
                if !self.give_armor(pn, 1) {
                    refuse!();
                }
                msg_key = "pickup green armor";
            }
            "ARM2" => {
                if !self.give_armor(pn, 2) {
                    refuse!();
                }
                msg_key = "pickup blue armor";
            }
            "BON1" => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.lvl.mobjs[mo].health = h;
                }
                msg_key = "pickup health bonus";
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
                msg_key = "pickup armor bonus";
            }
            "SOUL" => {
                let p = &mut self.players[pn];
                p.health += 100;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.lvl.mobjs[mo].health = h;
                }
                msg_key = "pickup soulsphere";
                sound = "getpow";
            }
            "MEGA" => {
                if !self.is_doom2() {
                    refuse!();
                }
                self.players[pn].health = 200;
                if let Some(mo) = self.players[pn].mo {
                    self.lvl.mobjs[mo].health = 200;
                }
                self.give_armor(pn, 2);
                msg_key = "pickup megasphere";
                sound = "getpow";
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, key) = match sname.as_str() {
                    "BKEY" => (0, "pickup blue keycard"),
                    "YKEY" => (1, "pickup yellow keycard"),
                    "RKEY" => (2, "pickup red keycard"),
                    "BSKU" => (3, "pickup blue skull key"),
                    "YSKU" => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !self.players[pn].cards[card] {
                    self.players[pn].message = Some(self.text(key));
                }
                self.give_card(pn, card);
                if self.netgame {
                    return;
                }
                self.finish_pickup(pn, special, "itemup");
                return;
            }
            "STIM" => {
                if !self.give_body(pn, 10) {
                    refuse!();
                }
                msg_key = "pickup stimpack";
            }
            "MEDI" => {
                if !self.give_body(pn, 25) {
                    refuse!();
                }
                msg_key = if self.players[pn].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
            }
            "PINV" => {
                if !self.give_power(pn, PW_INVULNERABILITY) {
                    refuse!();
                }
                msg_key = "pickup invulnerability";
                sound = "getpow";
            }
            "PSTR" => {
                if !self.give_power(pn, PW_STRENGTH) {
                    refuse!();
                }
                msg_key = "pickup berserk pack";
                if self.players[pn].readyweapon != WP_FIST {
                    self.players[pn].pendingweapon = WP_FIST;
                }
                sound = "getpow";
            }
            "PINS" => {
                if !self.give_power(pn, PW_INVISIBILITY) {
                    refuse!();
                }
                msg_key = "pickup partial invisibility";
                sound = "getpow";
            }
            "SUIT" => {
                if !self.give_power(pn, PW_IRONFEET) {
                    refuse!();
                }
                msg_key = "pickup radiation suit";
                sound = "getpow";
            }
            "PMAP" => {
                if !self.give_power(pn, PW_ALLMAP) {
                    refuse!();
                }
                msg_key = "pickup computer map";
                sound = "getpow";
            }
            "PVIS" => {
                if !self.give_power(pn, PW_INFRARED) {
                    refuse!();
                }
                msg_key = "pickup light visor";
                sound = "getpow";
            }
            "CLIP" => {
                if !self.give_ammo(pn, AM_CLIP as i32, if dropped { 0 } else { 1 }) {
                    refuse!();
                }
                msg_key = "pickup clip";
            }
            "AMMO" => {
                if !self.give_ammo(pn, AM_CLIP as i32, 5) {
                    refuse!();
                }
                msg_key = "pickup box of bullets";
            }
            "ROCK" => {
                if !self.give_ammo(pn, AM_MISL as i32, 1) {
                    refuse!();
                }
                msg_key = "pickup rocket";
            }
            "BROK" => {
                if !self.give_ammo(pn, AM_MISL as i32, 5) {
                    refuse!();
                }
                msg_key = "pickup box of rockets";
            }
            "CELL" => {
                if !self.give_ammo(pn, AM_CELL as i32, 1) {
                    refuse!();
                }
                msg_key = "pickup energy cell";
            }
            "CELP" => {
                if !self.give_ammo(pn, AM_CELL as i32, 5) {
                    refuse!();
                }
                msg_key = "pickup cell pack";
            }
            "SHEL" => {
                if !self.give_ammo(pn, AM_SHELL as i32, 1) {
                    refuse!();
                }
                msg_key = "pickup shells";
            }
            "SBOX" => {
                if !self.give_ammo(pn, AM_SHELL as i32, 5) {
                    refuse!();
                }
                msg_key = "pickup box of shells";
            }
            "BPAK" => {
                if !self.players[pn].backpack {
                    for i in 0..4 {
                        self.players[pn].maxammo[i] *= 2;
                    }
                    self.players[pn].backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(pn, i, 1);
                }
                msg_key = "pickup backpack";
            }
            "BFUG" => {
                if !self.give_weapon(pn, WP_BFG, false) {
                    refuse!();
                }
                msg_key = "pickup BFG";
                sound = "wpnup";
            }
            "MGUN" => {
                if !self.give_weapon(pn, WP_CHAINGUN, dropped) {
                    refuse!();
                }
                msg_key = "pickup chaingun";
                sound = "wpnup";
            }
            "CSAW" => {
                if !self.give_weapon(pn, WP_CHAINSAW, false) {
                    refuse!();
                }
                msg_key = "pickup chainsaw";
                sound = "wpnup";
            }
            "LAUN" => {
                if !self.give_weapon(pn, WP_MISSILE, false) {
                    refuse!();
                }
                msg_key = "pickup rocket launcher";
                sound = "wpnup";
            }
            "PLAS" => {
                if !self.give_weapon(pn, WP_PLASMA, false) {
                    refuse!();
                }
                msg_key = "pickup plasma rifle";
                sound = "wpnup";
            }
            "SHOT" => {
                if !self.give_weapon(pn, WP_SHOTGUN, dropped) {
                    refuse!();
                }
                msg_key = "pickup shotgun";
                sound = "wpnup";
            }
            "SGN2" => {
                if !self.give_weapon(pn, WP_SUPERSHOTGUN, dropped) {
                    refuse!();
                }
                msg_key = "pickup super shotgun";
                sound = "wpnup";
            }
            _ => self.fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if self.version == Version::V12 && sound == "getpow" {
            sound = "itemup";
        }
        self.players[pn].message = Some(self.text(msg_key));
        self.finish_pickup(pn, special, sound);
    }

    fn finish_pickup(&mut self, pn: usize, special: usize, sound: &str) {
        if self.lvl.mobjs[special].flags & mf::COUNTITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[pn].bonuscount += 6;
        if pn == self.consoleplayer {
            let s = self.info.sfx_num(sound) as i32;
            self.s_start_sound(SndOrigin::None, s);
        }
    }

    /// §7
    pub fn kill_mobj(&mut self, source: Option<usize>, target: usize) {
        {
            let t = &mut self.lvl.mobjs[target];
            t.flags &= !(mf::SHOOTABLE | mf::FLOAT | mf::SKULLFLY);
            if t.type_ != mt::SKULL {
                t.flags &= !mf::NOGRAVITY;
            }
            t.flags |= mf::CORPSE | mf::DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.lvl.mobjs[target].flags;
        let tplayer = self.lvl.mobjs[target].player;
        let src_player = source.and_then(|s| self.lvl.mobjs[s].player);
        if let Some(sp) = src_player {
            if tflags & mf::COUNTKILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = tplayer {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && tflags & mf::COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.lvl.mobjs[target].flags &= !mf::SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.ui_automap_active() {
                self.am_stop();
            }
        }
        let ty = self.lvl.mobjs[target].type_;
        let info = &self.info.mobjinfo[ty];
        let (xd, ds, sh) = (info.xdeathstate, info.deathstate, info.spawnhealth);
        if self.lvl.mobjs[target].health < -sh && xd != 0 {
            self.set_mobj_state(target, xd);
        } else {
            self.set_mobj_state(target, ds);
        }
        let r = self.p_random() & 3;
        {
            let t = &mut self.lvl.mobjs[target];
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        if self.version == Version::Chex {
            return;
        }
        let item = match ty {
            mt::WOLFSS | mt::POSSESSED => mt::CLIP,
            mt::SHOTGUY => mt::SHOTGUN,
            mt::CHAINGUY => mt::CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.lvl.mobjs[target].x, self.lvl.mobjs[target].y);
        let mo = self.spawn_mobj(x, y, mobj::ONFLOORZ, item);
        self.lvl.mobjs[mo].flags |= mf::DROPPED;
    }

    /// §6
    pub fn damage_mobj(&mut self, target: usize, inflictor: Option<usize>, source: Option<usize>, mut damage: i32) {
        {
            let t = &self.lvl.mobjs[target];
            if t.flags & mf::SHOOTABLE == 0 {
                return;
            }
            if t.health <= 0 {
                return;
            }
        }
        if self.lvl.mobjs[target].flags & mf::SKULLFLY != 0 {
            let t = &mut self.lvl.mobjs[target];
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let tplayer = self.lvl.mobjs[target].player;
        if tplayer.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        // push
        if let Some(inf) = inflictor {
            let noclip = self.lvl.mobjs[target].flags & mf::NOCLIP != 0;
            let saw = match source {
                Some(s) => match self.lvl.mobjs[s].player {
                    Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                    None => false,
                },
                None => false,
            };
            if !noclip && !saw {
                let (ix, iy, iz) = {
                    let i = &self.lvl.mobjs[inf];
                    (i.x, i.y, i.z)
                };
                let t = &self.lvl.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.info.mobjinfo[t.type_].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let f = fine(ang);
                let t = &mut self.lvl.mobjs[target];
                t.momx = t.momx.wrapping_add(fmul(thrust, finecosine(f)));
                t.momy = t.momy.wrapping_add(fmul(thrust, finesine(f)));
            }
        }
        if let Some(pn) = tplayer {
            let sec = self.lvl.subsectors[self.lvl.mobjs[target].subsector].sector;
            let th = self.lvl.mobjs[target].health;
            if self.lvl.sectors[sec].special == 11 && damage >= th {
                damage = th - 1;
            }
            let p = &self.players[pn];
            if damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
                return;
            }
            let p = &mut self.players[pn];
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
        self.lvl.mobjs[target].health -= damage;
        if self.lvl.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let r = self.p_random();
        let ty = self.lvl.mobjs[target].type_;
        if r < self.info.mobjinfo[ty].painchance && self.lvl.mobjs[target].flags & mf::SKULLFLY == 0 {
            self.lvl.mobjs[target].flags |= mf::JUSTHIT;
            let ps = self.info.mobjinfo[ty].painstate;
            self.set_mobj_state(target, ps);
        }
        self.lvl.mobjs[target].reactiontime = 0;
        let t = &self.lvl.mobjs[target];
        if t.threshold == 0 || t.type_ == mt::VILE {
            if let Some(s) = source {
                let self_ok = self.version <= Version::V12 || s != target;
                if self_ok && self.lvl.mobjs[s].type_ != mt::VILE {
                    let t = &mut self.lvl.mobjs[target];
                    t.target = Some(s);
                    t.threshold = 100;
                    let info = &self.info.mobjinfo[ty];
                    if t.state == info.spawnstate && info.seestate != 0 {
                        let ss = info.seestate;
                        self.set_mobj_state(target, ss);
                    }
                }
            }
        }
    }
}
