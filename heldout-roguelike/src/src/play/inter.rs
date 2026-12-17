//! Items, damage and death (chapter 07 §4-7).
use crate::level::MobjId;
use super::map::sfx;
use super::world::*;
use crate::data::SPRITE_NAMES;
use crate::fixed::*;
use crate::info::*;

const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl World {
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if !(0..4).contains(&ammo) {
            crate::fatal(&format!("P_GiveAmmo: bad type {}", ammo));
        }
        let a = ammo as usize;
        let skill = self.gameskill;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == 0 || skill == 4 {
            num <<= 1;
        }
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
            _ => {
                if pl.readyweapon == WP_FIST && pl.weaponowned[WP_MISSILE as usize] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
        }
        true
    }

    fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.info.weapons[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon as usize] {
                return false;
            }
            self.players[p].bonuscount += 6;
            self.players[p].weaponowned[weapon as usize] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(p, ammo, n);
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound(SoundOrigin::None, sfx::WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let pl = &mut self.players[p];
        let gaveweapon = if pl.weaponowned[weapon as usize] {
            false
        } else {
            pl.weaponowned[weapon as usize] = true;
            pl.pendingweapon = weapon;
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
        if let Some(mo) = pl.mo {
            self.mom(mo).health = h;
        }
        true
    }

    fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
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
        pl.bonuscount = 6;
        pl.cards[card] = true;
    }

    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[p].powers[power] = 1050;
                true
            }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = 2100;
                if let Some(mo) = self.players[p].mo {
                    self.mom(mo).flags |= MF_SHADOW;
                }
                true
            }
            PW_INFRARED => {
                self.players[p].powers[power] = 4200;
                true
            }
            PW_IRONFEET => {
                self.players[p].powers[power] = 2100;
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

    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let s = self.mo(special).clone();
        let t = self.mo(toucher).clone();
        let delta = s.z.wrapping_sub(t.z);
        if delta > t.height || delta < -8 * FRACUNIT {
            return;
        }
        let mut sound = sfx::ITEMUP;
        let Some(p) = t.player else { return };
        if t.health <= 0 {
            return;
        }
        let dropped = s.flags & MF_DROPPED != 0;
        let name = SPRITE_NAMES.get(s.sprite as usize).copied().unwrap_or("");
        let msg: &str;
        macro_rules! ammo {
            ($a:expr, $n:expr, $m:expr) => {{
                if !self.give_ammo(p, $a, $n) {
                    return;
                }
                msg = $m;
            }};
        }
        macro_rules! power {
            ($pw:expr, $m:expr) => {{
                if !self.give_power(p, $pw) {
                    return;
                }
                msg = $m;
                sound = sfx::GETPOW;
            }};
        }
        macro_rules! card {
            ($c:expr, $m:expr) => {{
                if !self.players[p].cards[$c] {
                    self.players[p].message = Some(self.info.text($m).to_string());
                }
                self.give_card(p, $c);
                if self.netgame {
                    return;
                }
                msg = "";
            }};
        }
        macro_rules! weapon {
            ($w:expr, $d:expr, $m:expr) => {{
                if !self.give_weapon(p, $w, $d) {
                    return;
                }
                msg = $m;
                sound = sfx::WPNUP;
            }};
        }
        match name {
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
                self.mom(toucher).health = h;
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
                self.mom(toucher).health = h;
                msg = "pickup soulsphere";
                sound = sfx::GETPOW;
            }
            "MEGA" => {
                if self.gamemode != GameMode::Commercial {
                    return;
                }
                self.players[p].health = 200;
                self.mom(toucher).health = 200;
                self.give_armor(p, 2);
                msg = "pickup megasphere";
                sound = sfx::GETPOW;
            }
            "BKEY" => card!(0, "pickup blue keycard"),
            "YKEY" => card!(1, "pickup yellow keycard"),
            "RKEY" => card!(2, "pickup red keycard"),
            "BSKU" => card!(3, "pickup blue skull key"),
            "YSKU" => card!(4, "pickup yellow skull key"),
            "RSKU" => card!(5, "pickup red skull key"),
            "STIM" => {
                if !self.give_body(p, 10) {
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
            "PINV" => power!(PW_INVULNERABILITY, "pickup invulnerability"),
            "PSTR" => {
                power!(PW_STRENGTH, "pickup berserk pack");
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
            }
            "PINS" => power!(PW_INVISIBILITY, "pickup partial invisibility"),
            "SUIT" => power!(PW_IRONFEET, "pickup radiation suit"),
            "PMAP" => power!(PW_ALLMAP, "pickup computer map"),
            "PVIS" => power!(PW_INFRARED, "pickup light visor"),
            "CLIP" => ammo!(AM_CLIP as i32, if dropped { 0 } else { 1 }, "pickup clip"),
            "AMMO" => ammo!(AM_CLIP as i32, 5, "pickup box of bullets"),
            "ROCK" => ammo!(AM_MISL as i32, 1, "pickup rocket"),
            "BROK" => ammo!(AM_MISL as i32, 5, "pickup box of rockets"),
            "CELL" => ammo!(AM_CELL as i32, 1, "pickup energy cell"),
            "CELP" => ammo!(AM_CELL as i32, 5, "pickup cell pack"),
            "SHEL" => ammo!(AM_SHELL as i32, 1, "pickup shells"),
            "SBOX" => ammo!(AM_SHELL as i32, 5, "pickup box of shells"),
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
            "BFUG" => weapon!(WP_BFG, false, "pickup BFG"),
            "MGUN" => weapon!(WP_CHAINGUN, dropped, "pickup chaingun"),
            "CSAW" => weapon!(WP_CHAINSAW, false, "pickup chainsaw"),
            "LAUN" => weapon!(WP_MISSILE, false, "pickup rocket launcher"),
            "PLAS" => weapon!(WP_PLASMA, false, "pickup plasma rifle"),
            "SHOT" => weapon!(WP_SHOTGUN, dropped, "pickup shotgun"),
            "SGN2" => weapon!(WP_SUPERSHOTGUN, dropped, "pickup super shotgun"),
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() {
            self.players[p].message = Some(self.info.text(msg).to_string());
        }
        if s.flags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += 6;
        if p == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = self.mom(target);
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.ty != mt::SKULL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let t = self.mo(target).clone();
        let splayer = source.and_then(|s| self.mo(s).player);
        if let Some(sp) = splayer {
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
            self.mom(target).flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.drop_weapon(tp);
            if tp == self.consoleplayer {
                self.autmap_close_request = true;
            }
        }
        let info = self.info.mobjinfo[t.ty];
        if t.health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        {
            let m = self.mom(target);
            m.tics -= r;
            if m.tics < 1 {
                m.tics = 1;
            }
        }
        let item = match t.ty {
            mt::WOLFSS | mt::POSSESSED => mt::CLIP,
            mt::SHOTGUY => mt::SHOTGUN,
            mt::CHAINGUY => mt::CHAINGUN,
            _ => return,
        };
        if self.version == Version::Chex {
            return;
        }
        let (x, y) = (self.mo(target).x, self.mo(target).y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mom(mo).flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        let t = self.mo(target).clone();
        if t.flags & MF_SHOOTABLE == 0 {
            return;
        }
        if t.health <= 0 {
            return;
        }
        if t.flags & MF_SKULLFLY != 0 {
            let m = self.mom(target);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let player = t.player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let chainsaw = match source.and_then(|s| self.mo(s).player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if t.flags & MF_NOCLIP == 0 && !chainsaw {
                let i = self.mo(inf).clone();
                let mut ang = point_to_angle2(i.x, i.y, t.x, t.y);
                let mass = self.info.mobjinfo[t.ty].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
                if damage < 40 && damage > t.health && t.z.wrapping_sub(i.z) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let an = fine(ang);
                let m = self.mom(target);
                m.momx = m.momx.wrapping_add(fixed_mul(thrust, finecosine(an)));
                m.momy = m.momy.wrapping_add(fixed_mul(thrust, finesine(an)));
            }
        }
        if let Some(p) = player {
            let sec = self.mobj_sector(target);
            let th = self.mo(target).health;
            if self.level.sectors[sec].special == 11 && damage >= th {
                damage = th - 1;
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
        let h = self.mo(target).health - damage;
        self.mom(target).health = h;
        if h <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.info.mobjinfo[self.mo(target).ty];
        if self.p_random() < info.painchance && self.mo(target).flags & MF_SKULLFLY == 0 {
            self.mom(target).flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mom(target).reactiontime = 0;
        let t = self.mo(target).clone();
        if (t.threshold == 0 || t.ty == mt::VILE) {
            if let Some(src) = source {
                if src != target && self.mo(src).ty != mt::VILE {
                    let m = self.mom(target);
                    m.target = Some(src);
                    m.threshold = 100;
                    if m.state == info.spawnstate && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
