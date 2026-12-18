// Items, damage, death (chapter 07 §4-§7).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::math::*;
use crate::tables::{mt, sfx, SPRNAMES};

pub const BONUSADD: i32 = 6;

impl Game {
    /// Text by its patch name (e.g. GOTARMOR), as patched.
    pub fn ptext(&self, patchname: &str) -> String {
        for (k, _t, p) in crate::tables::TEXTS.iter() {
            if *p == Some(patchname) {
                return self.text(k);
            }
        }
        patchname.to_string()
    }

    pub fn give_ammo(&mut self, pn: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if !(0..4).contains(&ammo) {
            crate::fatal(&format!("P_GiveAmmo: bad type {}", ammo));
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

    pub fn give_weapon(&mut self, pn: usize, weapon: i32, dropped: bool) -> bool {
        let w = weapon as usize;
        let ammo = self.weaponinfo[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[w] {
                return false;
            }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[w] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(pn, ammo, n);
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer {
                self.start_sound(SoundOrigin::None, sfx::WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(pn, ammo, if dropped { 1 } else { 2 }) } else { false };
        let p = &mut self.players[pn];
        let gaveweapon = if p.weaponowned[w] {
            false
        } else {
            p.weaponowned[w] = true;
            p.pendingweapon = weapon;
            true
        };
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
            self.mobjs[mo as usize].health = h;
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
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    pub fn give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[pn].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                if let Some(mo) = self.players[pn].mo {
                    self.mobjs[mo as usize].flags |= MF_SHADOW;
                }
                true
            }
            PW_INFRARED => {
                self.players[pn].powers[power] = INFRATICS;
                true
            }
            PW_IRONFEET => {
                self.players[pn].powers[power] = IRONTICS;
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

    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let (sz, ssprite, sflags) = {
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
        let mut sound = sfx::ITEMUP;
        if thealth <= 0 {
            return;
        }
        let pn = match tplayer {
            Some(p) => p,
            None => return,
        };
        let name = SPRNAMES.get(ssprite as usize).copied().unwrap_or("");
        let dropped = sflags & MF_DROPPED != 0;
        let msg: Option<&str>;
        match name {
            "ARM1" => {
                if !self.give_armor(pn, 1) {
                    return;
                }
                msg = Some("GOTARMOR");
            }
            "ARM2" => {
                if !self.give_armor(pn, 2) {
                    return;
                }
                msg = Some("GOTMEGA");
            }
            "BON1" => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.mobjs[mo as usize].health = h;
                }
                msg = Some("GOTHTHBONUS");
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
                msg = Some("GOTARMBONUS");
            }
            "SOUL" => {
                let p = &mut self.players[pn];
                p.health += 100;
                if p.health > 200 {
                    p.health = 200;
                }
                let h = p.health;
                if let Some(mo) = p.mo {
                    self.mobjs[mo as usize].health = h;
                }
                msg = Some("GOTSUPER");
                sound = sfx::GETPOW;
            }
            "MEGA" => {
                if !self.is_commercial() {
                    return;
                }
                let p = &mut self.players[pn];
                p.health = 200;
                if let Some(mo) = p.mo {
                    self.mobjs[mo as usize].health = 200;
                }
                self.give_armor(pn, 2);
                msg = Some("GOTMSPHERE");
                sound = sfx::GETPOW;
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
                    self.players[pn].message = Some(self.ptext(m));
                }
                self.give_card(pn, card);
                if self.netgame {
                    return;
                }
                msg = None;
            }
            "STIM" => {
                if !self.give_body(pn, 10) {
                    return;
                }
                msg = Some("GOTSTIM");
            }
            "MEDI" => {
                if !self.give_body(pn, 25) {
                    return;
                }
                msg = Some(if self.players[pn].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" });
            }
            "PINV" => {
                self.give_power(pn, PW_INVULNERABILITY);
                msg = Some("GOTINVUL");
                sound = sfx::GETPOW;
            }
            "PSTR" => {
                self.give_power(pn, PW_STRENGTH);
                msg = Some("GOTBERSERK");
                if self.players[pn].readyweapon != WP_FIST {
                    self.players[pn].pendingweapon = WP_FIST;
                }
                sound = sfx::GETPOW;
            }
            "PINS" => {
                self.give_power(pn, PW_INVISIBILITY);
                msg = Some("GOTINVIS");
                sound = sfx::GETPOW;
            }
            "SUIT" => {
                self.give_power(pn, PW_IRONFEET);
                msg = Some("GOTSUIT");
                sound = sfx::GETPOW;
            }
            "PMAP" => {
                if !self.give_power(pn, PW_ALLMAP) {
                    return;
                }
                msg = Some("GOTMAP");
                sound = sfx::GETPOW;
            }
            "PVIS" => {
                self.give_power(pn, PW_INFRARED);
                msg = Some("GOTVISOR");
                sound = sfx::GETPOW;
            }
            "CLIP" => {
                if !self.give_ammo(pn, AM_CLIP as i32, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = Some("GOTCLIP");
            }
            "AMMO" => {
                if !self.give_ammo(pn, AM_CLIP as i32, 5) {
                    return;
                }
                msg = Some("GOTCLIPBOX");
            }
            "ROCK" => {
                if !self.give_ammo(pn, AM_MISL as i32, 1) {
                    return;
                }
                msg = Some("GOTROCKET");
            }
            "BROK" => {
                if !self.give_ammo(pn, AM_MISL as i32, 5) {
                    return;
                }
                msg = Some("GOTROCKBOX");
            }
            "CELL" => {
                if !self.give_ammo(pn, AM_CELL as i32, 1) {
                    return;
                }
                msg = Some("GOTCELL");
            }
            "CELP" => {
                if !self.give_ammo(pn, AM_CELL as i32, 5) {
                    return;
                }
                msg = Some("GOTCELLBOX");
            }
            "SHEL" => {
                if !self.give_ammo(pn, AM_SHELL as i32, 1) {
                    return;
                }
                msg = Some("GOTSHELLS");
            }
            "SBOX" => {
                if !self.give_ammo(pn, AM_SHELL as i32, 5) {
                    return;
                }
                msg = Some("GOTSHELLBOX");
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
                msg = Some("GOTBACKPACK");
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, m, d) = match name {
                    "BFUG" => (WP_BFG, "GOTBFG9000", false),
                    "MGUN" => (WP_CHAINGUN, "GOTCHAINGUN", dropped),
                    "CSAW" => (WP_CHAINSAW, "GOTCHAINSAW", false),
                    "LAUN" => (WP_MISSILE, "GOTLAUNCHER", false),
                    "PLAS" => (WP_PLASMA, "GOTPLASMA", false),
                    "SHOT" => (WP_SHOTGUN, "GOTSHOTGUN", dropped),
                    _ => (WP_SUPERSHOTGUN, "GOTSHOTGUN2", dropped),
                };
                if !self.give_weapon(pn, w, d) {
                    return;
                }
                msg = Some(m);
                sound = sfx::WPNUP;
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if let Some(m) = msg {
            self.players[pn].message = Some(self.ptext(m));
        }
        if sflags & MF_COUNTITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target as usize];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.type_ != mt::MT_LOST_SOUL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target as usize].flags;
        let tplayer = self.mobjs[target as usize].player;
        let splayer = source.and_then(|s| self.mobjs[s as usize].player);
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
            self.mobjs[target as usize].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let t = &self.mobjs[target as usize];
        let info = self.mobjinfo[t.type_];
        if t.health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        let t = &mut self.mobjs[target as usize];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
        if self.version == GameVersion::Chex {
            return;
        }
        let item = match t.type_ {
            mt::MT_SS_SOLDIER | mt::MT_ZOMBIEMAN => mt::MT_CLIP,
            mt::MT_SHOTGUN_GUY => mt::MT_SHOTGUN_PICKUP,
            mt::MT_CHAINGUNNER => mt::MT_CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (t.x, t.y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, damage: i32) {
        let mut damage = damage;
        {
            let t = &mut self.mobjs[target as usize];
            if t.flags & MF_SHOOTABLE == 0 {
                return;
            }
            if t.health <= 0 {
                return;
            }
            if t.flags & MF_SKULLFLY != 0 {
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
            }
        }
        let player = self.mobjs[target as usize].player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let tnoclip = self.mobjs[target as usize].flags & MF_NOCLIP != 0;
            let saw = match source.and_then(|s| self.mobjs[s as usize].player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if !tnoclip && !saw {
                let (ix, iy, iz) = (self.mobjs[inf as usize].x, self.mobjs[inf as usize].y, self.mobjs[inf as usize].z);
                let t = &self.mobjs[target as usize];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mass = self.mobjinfo[t.type_].mass;
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
                thrust = if mass != 0 { thrust.wrapping_div(mass) } else { 0 };
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = fine(ang);
                let t = &mut self.mobjs[target as usize];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(pn) = player {
            let t = &self.mobjs[target as usize];
            if self.level.sectors[t.sector].special == 11 && damage >= t.health {
                damage = t.health - 1;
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
        {
            let t = &mut self.mobjs[target as usize];
            t.health = t.health.wrapping_sub(damage);
            if t.health <= 0 {
                self.kill_mobj(source, target);
                return;
            }
        }
        let r = self.p_random();
        let t = &self.mobjs[target as usize];
        let info = self.mobjinfo[t.type_];
        if r < info.painchance && t.flags & MF_SKULLFLY == 0 {
            self.mobjs[target as usize].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        let t = &mut self.mobjs[target as usize];
        t.reactiontime = 0;
        let ver12 = self.version == GameVersion::V1_2;
        if t.threshold == 0 || t.type_ == mt::MT_ARCH_VILE {
            if let Some(s) = source {
                if (s != target || ver12) && self.mobjs[s as usize].type_ != mt::MT_ARCH_VILE {
                    let t = &mut self.mobjs[target as usize];
                    t.target = Some(s);
                    t.threshold = 100;
                    if t.state == info.spawnstate && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
