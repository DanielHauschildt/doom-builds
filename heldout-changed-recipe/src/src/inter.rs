// Items, damage and death (chapter 07 §4-§7).
use crate::fixed::*;
use crate::game::*;
use crate::tables::{mt, sfx};

const BONUSADD: i32 = 8;

impl Game {
    /// loads 0 = half a load
    pub fn give_ammo(&mut self, p: usize, ammo: i32, loads: i32) -> bool {
        if ammo == AM_NOAMMO || !(0..4).contains(&ammo) {
            return false;
        }
        let a = ammo as usize;
        if self.players[p].ammo[a] == self.players[p].maxammo[a] {
            return false;
        }
        let ca = if crate::vanilla() { [10, 4, 20, 1][a] } else { CLIPAMMO[a] };
        let mut num = if loads != 0 { loads * ca } else { ca / 2 };
        if self.gameskill == 0 || self.gameskill == 4 {
            num <<= 1;
        }
        let pl = &mut self.players[p];
        let oldammo = pl.ammo[a];
        pl.ammo[a] += num;
        if pl.ammo[a] > pl.maxammo[a] {
            pl.ammo[a] = pl.maxammo[a];
        }
        if oldammo != 0 {
            return true;
        }
        match a {
            AM_CLIP => {
                if pl.readyweapon == WP_FIST {
                    pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN as usize] {
                    pl.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL) && pl.weaponowned[WP_PLASMA as usize] {
                    pl.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE as usize] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let wammo = self.info.weaponinfo[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon as usize] {
                return false;
            }
            self.players[p].bonuscount += if crate::vanilla() { 6 } else { BONUSADD };
            self.players[p].weaponowned[weapon as usize] = true;
            if self.deathmatch != 0 {
                self.give_ammo(p, wammo, 5);
            } else {
                self.give_ammo(p, wammo, 2);
            }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound(SoundOrigin::None, sfx::WPNUP);
            }
            return false;
        }
        let gaveammo = if wammo != AM_NOAMMO { self.give_ammo(p, wammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon as usize] {
            false
        } else {
            self.players[p].weaponowned[weapon as usize] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, p: usize, num: i32) -> bool {
        if self.players[p].health >= MAXHEALTH {
            return false;
        }
        self.players[p].health += num;
        if self.players[p].health > MAXHEALTH {
            self.players[p].health = MAXHEALTH;
        }
        if let Some(mo) = self.players[p].mo {
            self.mobjs[mo].health = self.players[p].health;
        }
        true
    }

    fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
        let hits = armortype * 100;
        if self.players[p].armorpoints >= hits {
            return false;
        }
        self.players[p].armortype = armortype;
        self.players[p].armorpoints = hits;
        true
    }

    fn give_card(&mut self, p: usize, card: usize) {
        if self.players[p].cards[card] {
            return;
        }
        self.players[p].bonuscount = if crate::vanilla() { 6 } else { BONUSADD };
        self.players[p].cards[card] = true;
    }

    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[p].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo].flags |= MF_SHADOW;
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
        let delta = self.mobjs[special].z.wrapping_sub(self.mobjs[toucher].z);
        if delta > self.mobjs[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        let mut sound = sfx::ITEMUP;
        let Some(p) = self.mobjs[toucher].player else { return };
        if self.mobjs[toucher].health <= 0 {
            return;
        }
        let dropped = self.mobjs[special].flags & MF_DROPPED != 0;
        let spr = crate::tables::SPRNAMES[self.mobjs[special].sprite as usize];
        let msg: &str;
        match spr {
            "ARM1" => {
                if !self.give_armor(p, 1) {
                    return;
                }
                msg = "pickup green armor";
            }
            "ARM2" => {
                if !self.give_armor(p, 2) {
                    return;
                }
                msg = "pickup blue armor";
            }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                if let Some(mo) = pl.mo {
                    self.mobjs[mo].health = h;
                }
                msg = "pickup health bonus";
            }
            "BON2" => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > 200 {
                    pl.armorpoints = 200;
                }
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                msg = "pickup armor bonus";
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                if let Some(mo) = pl.mo {
                    self.mobjs[mo].health = h;
                }
                msg = "pickup soulsphere";
                sound = sfx::GETPOW;
            }
            "MEGA" => {
                if !self.is_commercial() {
                    return;
                }
                self.players[p].health = 200;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo].health = 200;
                }
                self.give_armor(p, 2);
                msg = "pickup megasphere";
                sound = sfx::GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, m) = match spr {
                    "BKEY" => (0, "pickup blue keycard"),
                    "YKEY" => (1, "pickup yellow keycard"),
                    "RKEY" => (2, "pickup red keycard"),
                    "BSKU" => (3, "pickup blue skull key"),
                    "YSKU" => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !self.players[p].cards[card] {
                    self.players[p].message = Some(self.text(m));
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
                msg = "";
            }
            "STIM" => {
                if !self.give_body(p, if crate::vanilla() { 10 } else { 15 }) {
                    return;
                }
                msg = "pickup stimpack";
            }
            "MEDI" => {
                if !self.give_body(p, 25) {
                    return;
                }
                msg = if self.players[p].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
            }
            "PINV" => {
                if !self.give_power(p, PW_INVULNERABILITY) {
                    return;
                }
                msg = "pickup invulnerability";
                sound = sfx::GETPOW;
            }
            "PSTR" => {
                if !self.give_power(p, PW_STRENGTH) {
                    return;
                }
                msg = "pickup berserk pack";
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = sfx::GETPOW;
            }
            "PINS" => {
                if !self.give_power(p, PW_INVISIBILITY) {
                    return;
                }
                msg = "pickup partial invisibility";
                sound = sfx::GETPOW;
            }
            "SUIT" => {
                if !self.give_power(p, PW_IRONFEET) {
                    return;
                }
                msg = "pickup radiation suit";
                sound = sfx::GETPOW;
            }
            "PMAP" => {
                if !self.give_power(p, PW_ALLMAP) {
                    return;
                }
                msg = "pickup computer map";
                sound = sfx::GETPOW;
            }
            "PVIS" => {
                if !self.give_power(p, PW_INFRARED) {
                    return;
                }
                msg = "pickup light visor";
                sound = sfx::GETPOW;
            }
            "CLIP" => {
                if !self.give_ammo(p, AM_CLIP as i32, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = "pickup clip";
            }
            "AMMO" => {
                if !self.give_ammo(p, AM_CLIP as i32, 5) {
                    return;
                }
                msg = "pickup box of bullets";
            }
            "ROCK" => {
                if !self.give_ammo(p, AM_MISL as i32, 1) {
                    return;
                }
                msg = "pickup rocket";
            }
            "BROK" => {
                if !self.give_ammo(p, AM_MISL as i32, 5) {
                    return;
                }
                msg = "pickup box of rockets";
            }
            "CELL" => {
                if !self.give_ammo(p, AM_CELL as i32, 1) {
                    return;
                }
                msg = "pickup energy cell";
            }
            "CELP" => {
                if !self.give_ammo(p, AM_CELL as i32, 5) {
                    return;
                }
                msg = "pickup cell pack";
            }
            "SHEL" => {
                if !self.give_ammo(p, AM_SHELL as i32, 1) {
                    return;
                }
                msg = "pickup shells";
            }
            "SBOX" => {
                if !self.give_ammo(p, AM_SHELL as i32, 5) {
                    return;
                }
                msg = "pickup box of shells";
            }
            "BPAK" => {
                if !self.players[p].backpack {
                    for i in 0..4 {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(p, i, 1);
                }
                msg = "pickup backpack";
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, d, m) = match spr {
                    "BFUG" => (WP_BFG, false, "pickup BFG"),
                    "MGUN" => (WP_CHAINGUN, dropped, "pickup chaingun"),
                    "CSAW" => (WP_CHAINSAW, false, "pickup chainsaw"),
                    "LAUN" => (WP_MISSILE, false, "pickup rocket launcher"),
                    "PLAS" => (WP_PLASMA, false, "pickup plasma rifle"),
                    "SHOT" => (WP_SHOTGUN, dropped, "pickup shotgun"),
                    _ => (WP_SUPERSHOTGUN, dropped, "pickup super shotgun"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                msg = m;
                sound = sfx::WPNUP;
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() {
            self.players[p].message = Some(self.text(msg));
        }
        if self.mobjs[special].flags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += if crate::vanilla() { 6 } else { BONUSADD };
        if p == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    /// P_KillMobj
    fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.type_ != mt::LOST_SOUL {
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
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let info = self.info.mobjinfo[self.mobjs[target].type_];
        if self.mobjs[target].health < (if crate::vanilla() { -info.spawnhealth } else { -(info.spawnhealth / 2) }) && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.rng.p_random() & 3;
        self.mobjs[target].tics -= r;
        if self.mobjs[target].tics < 1 {
            self.mobjs[target].tics = 1;
        }
        if self.mission == Mission::Chex {
            return;
        }
        let item = match self.mobjs[target].type_ {
            mt::SS_SOLDIER | mt::ZOMBIEMAN => mt::CLIP,
            mt::SHOTGUN_GUY => mt::SHOTGUN_PICKUP,
            mt::CHAINGUNNER => mt::CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (self.mobjs[target].x, self.mobjs[target].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    /// P_DamageMobj
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        if self.debug_tics && self.mobjs[target].player.is_some() {
            eprintln!("  lt {} damage player {} by {:?} src {:?} amount {}", self.leveltime, self.mobjs[target].player.unwrap(), inflictor.map(|i| self.mobjs[i].type_), source.map(|i| self.mobjs[i].type_), damage);
        }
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
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let chainsaw = match source {
                Some(s) => match self.mobjs[s].player {
                    Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                    None => false,
                },
                None => false,
            };
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !chainsaw {
                let (ix, iy, iz) = (self.mobjs[inf].x, self.mobjs[inf].y, self.mobjs[inf].z);
                let t = &self.mobjs[target];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.info.mobjinfo[t.type_].mass;
                let mut thrust = if mass != 0 { damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass } else { 0 };
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.rng.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = fine(ang);
                let t = &mut self.mobjs[target];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(p) = player {
            let sec = self.mobj_sector(target);
            if self.lvl.sectors[sec].special == 11 && damage >= self.mobjs[target].health {
                damage = self.mobjs[target].health - 1;
            }
            if damage < 1000 && (self.players[p].cheats & CF_GODMODE != 0 || self.players[p].powers[PW_INVULNERABILITY] != 0) {
                return;
            }
            let pl = &mut self.players[p];
            if pl.armortype != 0 {
                let mut saved = if pl.armortype == 1 { if crate::vanilla() { damage / 3 } else { damage / 4 } } else { damage / 2 };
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
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let ty = self.mobjs[target].type_;
        let info = self.info.mobjinfo[ty];
        if self.rng.p_random() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target].reactiontime = 0;
        if self.mobjs[target].threshold == 0 || ty == mt::ARCH_VILE {
            if let Some(s) = source {
                if (s != target || self.version <= Version::V12) && self.mobjs[s].type_ != mt::ARCH_VILE {
                    self.mobjs[target].target = Some(s);
                    self.mobjs[target].threshold = if crate::vanilla() { 100 } else { 70 };
                    if self.mobjs[target].state == info.spawnstate && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
