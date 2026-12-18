// Items, damage and death (spec chapter 07 §4-7).
use crate::data::sfx;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::mobj::ONFLOORZ;

pub const BONUSADD: i32 = 6;
pub const CLIPAMMO: [i32; NUMAMMO] = [10, 4, 20, 1];
pub const MAXAMMO: [i32; NUMAMMO] = [200, 50, 300, 50];

mod sp {
    pub const ARM1: i32 = 55;
    pub const ARM2: i32 = 56;
    pub const BON1: i32 = 60;
    pub const BON2: i32 = 61;
    pub const BKEY: i32 = 62;
    pub const RKEY: i32 = 63;
    pub const YKEY: i32 = 64;
    pub const BSKU: i32 = 65;
    pub const RSKU: i32 = 66;
    pub const YSKU: i32 = 67;
    pub const STIM: i32 = 68;
    pub const MEDI: i32 = 69;
    pub const SOUL: i32 = 70;
    pub const PINV: i32 = 71;
    pub const PSTR: i32 = 72;
    pub const PINS: i32 = 73;
    pub const MEGA: i32 = 74;
    pub const SUIT: i32 = 75;
    pub const PMAP: i32 = 76;
    pub const PVIS: i32 = 77;
    pub const CLIP: i32 = 78;
    pub const AMMO: i32 = 79;
    pub const ROCK: i32 = 80;
    pub const BROK: i32 = 81;
    pub const CELL: i32 = 82;
    pub const CELP: i32 = 83;
    pub const SHEL: i32 = 84;
    pub const SBOX: i32 = 85;
    pub const BPAK: i32 = 86;
    pub const BFUG: i32 = 87;
    pub const MGUN: i32 = 88;
    pub const CSAW: i32 = 89;
    pub const LAUN: i32 = 90;
    pub const PLAS: i32 = 91;
    pub const SHOT: i32 = 92;
    pub const SGN2: i32 = 93;
}

impl Game {
    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if ammo < 0 || ammo as usize >= NUMAMMO {
            fatal_error(&format!("P_GiveAmmo: bad type {}", ammo));
        }
        let a = ammo as usize;
        let skill = self.gameskill;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == 0 || skill == SK_NIGHTMARE {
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
        let rw = pl.readyweapon;
        match a {
            AM_CLIP => {
                if rw == WP_FIST {
                    pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (rw == WP_FIST || rw == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN as usize] {
                    pl.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (rw == WP_FIST || rw == WP_PISTOL) && pl.weaponowned[WP_PLASMA as usize] {
                    pl.pendingweapon = WP_PLASMA;
                }
            }
            _ => {
                if rw == WP_FIST && pl.weaponowned[WP_MISSILE as usize] {
                    pl.pendingweapon = WP_MISSILE;
                }
            }
        }
        true
    }

    fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.weaponinfo[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon as usize] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon as usize] = true;
            if self.deathmatch != 0 {
                self.give_ammo(p, ammo, 5);
            } else {
                self.give_ammo(p, ammo, 2);
            }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer {
                self.start_sound_mobj(None, sfx::WPNUP);
            }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO { self.give_ammo(p, ammo, if dropped { 1 } else { 2 }) } else { false };
        let gaveweapon = if self.players[p].weaponowned[weapon as usize] {
            false
        } else {
            self.players[p].weaponowned[weapon as usize] = true;
            self.players[p].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    fn give_body(&mut self, p: usize, num: i32) -> bool {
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
            self.mobjs[mo as usize].health = h;
        }
        true
    }

    fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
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

    pub fn give_power(&mut self, p: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[p].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[p].powers[power] = INVISTICS;
                if let Some(mo) = self.players[p].mo {
                    self.mobjs[mo as usize].flags |= MF_SHADOW;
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

    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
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
        let mut sound = sfx::ITEMUP;
        let p = match tplayer {
            Some(p) => p,
            None => return,
        };
        if thealth <= 0 {
            return;
        }
        let dropped = sflags & MF_DROPPED != 0;
        let msg: &str;
        match sprite {
            sp::ARM1 => {
                if !self.give_armor(p, 1) {
                    return;
                }
                msg = "GOTARMOR";
            }
            sp::ARM2 => {
                if !self.give_armor(p, 2) {
                    return;
                }
                msg = "GOTMEGA";
            }
            sp::BON1 => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                self.mobjs[toucher as usize].health = h;
                msg = "GOTHTHBONUS";
            }
            sp::BON2 => {
                let pl = &mut self.players[p];
                pl.armorpoints += 1;
                if pl.armorpoints > 200 {
                    pl.armorpoints = 200;
                }
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                msg = "GOTARMBONUS";
            }
            sp::SOUL => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                self.mobjs[toucher as usize].health = h;
                msg = "GOTSUPER";
                sound = sfx::GETPOW;
            }
            sp::MEGA => {
                if self.gamemode != GameMode::Commercial {
                    return;
                }
                self.players[p].health = 200;
                self.mobjs[toucher as usize].health = 200;
                self.give_armor(p, 2);
                msg = "GOTMSPHERE";
                sound = sfx::GETPOW;
            }
            sp::BKEY | sp::YKEY | sp::RKEY | sp::BSKU | sp::YSKU | sp::RSKU => {
                let (card, m) = match sprite {
                    sp::BKEY => (0, "GOTBLUECARD"),
                    sp::YKEY => (1, "GOTYELWCARD"),
                    sp::RKEY => (2, "GOTREDCARD"),
                    sp::BSKU => (3, "GOTBLUESKUL"),
                    sp::YSKU => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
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
            sp::STIM => {
                if !self.give_body(p, 10) {
                    return;
                }
                msg = "GOTSTIM";
            }
            sp::MEDI => {
                if !self.give_body(p, 25) {
                    return;
                }
                msg = if self.players[p].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            sp::PINV => {
                if !self.give_power(p, PW_INVULNERABILITY) {
                    return;
                }
                msg = "GOTINVUL";
                sound = sfx::GETPOW;
            }
            sp::PSTR => {
                if !self.give_power(p, PW_STRENGTH) {
                    return;
                }
                msg = "GOTBERSERK";
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = sfx::GETPOW;
            }
            sp::PINS => {
                if !self.give_power(p, PW_INVISIBILITY) {
                    return;
                }
                msg = "GOTINVIS";
                sound = sfx::GETPOW;
            }
            sp::SUIT => {
                if !self.give_power(p, PW_IRONFEET) {
                    return;
                }
                msg = "GOTSUIT";
                sound = sfx::GETPOW;
            }
            sp::PMAP => {
                if !self.give_power(p, PW_ALLMAP) {
                    return;
                }
                msg = "GOTMAP";
                sound = sfx::GETPOW;
            }
            sp::PVIS => {
                if !self.give_power(p, PW_INFRARED) {
                    return;
                }
                msg = "GOTVISOR";
                sound = sfx::GETPOW;
            }
            sp::CLIP => {
                if !self.give_ammo(p, AM_CLIP as i32, if dropped { 0 } else { 1 }) {
                    return;
                }
                msg = "GOTCLIP";
            }
            sp::AMMO => {
                if !self.give_ammo(p, AM_CLIP as i32, 5) {
                    return;
                }
                msg = "GOTCLIPBOX";
            }
            sp::ROCK => {
                if !self.give_ammo(p, AM_MISL as i32, 1) {
                    return;
                }
                msg = "GOTROCKET";
            }
            sp::BROK => {
                if !self.give_ammo(p, AM_MISL as i32, 5) {
                    return;
                }
                msg = "GOTROCKBOX";
            }
            sp::CELL => {
                if !self.give_ammo(p, AM_CELL as i32, 1) {
                    return;
                }
                msg = "GOTCELL";
            }
            sp::CELP => {
                if !self.give_ammo(p, AM_CELL as i32, 5) {
                    return;
                }
                msg = "GOTCELLBOX";
            }
            sp::SHEL => {
                if !self.give_ammo(p, AM_SHELL as i32, 1) {
                    return;
                }
                msg = "GOTSHELLS";
            }
            sp::SBOX => {
                if !self.give_ammo(p, AM_SHELL as i32, 5) {
                    return;
                }
                msg = "GOTSHELLBOX";
            }
            sp::BPAK => {
                if !self.players[p].backpack {
                    for i in 0..NUMAMMO {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for i in 0..NUMAMMO {
                    self.give_ammo(p, i as i32, 1);
                }
                msg = "GOTBACKPACK";
            }
            sp::BFUG | sp::MGUN | sp::CSAW | sp::LAUN | sp::PLAS | sp::SHOT | sp::SGN2 => {
                let (w, d, m) = match sprite {
                    sp::BFUG => (WP_BFG, false, "GOTBFG9000"),
                    sp::MGUN => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                    sp::CSAW => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                    sp::LAUN => (WP_MISSILE, false, "GOTLAUNCHER"),
                    sp::PLAS => (WP_PLASMA, false, "GOTPLASMA"),
                    sp::SHOT => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                    _ => (WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                msg = m;
                sound = sfx::WPNUP;
            }
            _ => fatal_error("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() {
            self.players[p].message = Some(self.text(msg));
        }
        if sflags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound_mobj(None, sound);
        }
    }

    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        let ti = target as usize;
        {
            let t = &mut self.mobjs[ti];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.typ != mt::SKULL {
                t.flags &= !MF_NOGRAVITY;
            }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.mobjs[ti].flags;
        let tplayer = self.mobjs[ti].player;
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
            self.mobjs[ti].flags &= !MF_SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let info = self.mobjinfo[self.mobjs[ti].typ as usize];
        if self.mobjs[ti].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.rng.p_random() & 3;
        {
            let t = &mut self.mobjs[ti];
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        if self.gamemission == GameMission::Chex {
            return;
        }
        let item = match self.mobjs[ti].typ {
            mt::WOLFSS | mt::POSSESSED => mt::CLIP,
            mt::SHOTGUY => mt::SHOTGUN,
            mt::CHAINGUY => mt::CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mobjs[ti].x, self.mobjs[ti].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        let ti = target as usize;
        if self.mobjs[ti].flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.mobjs[ti].health <= 0 {
            return;
        }
        if self.mobjs[ti].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[ti];
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let player = self.mobjs[ti].player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let saw = match source.and_then(|s| self.mobjs[s as usize].player) {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            };
            if self.mobjs[ti].flags & MF_NOCLIP == 0 && !saw {
                let (ix, iy, iz) = {
                    let i = &self.mobjs[inf as usize];
                    (i.x, i.y, i.z)
                };
                let mass = self.mobjinfo[self.mobjs[ti].typ as usize].mass;
                let t = &self.mobjs[ti];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
                thrust = if mass == 0 { 0 } else { thrust.wrapping_div(mass) };
                let (th, tz) = (t.health, t.z);
                if damage < 40 && damage > th && tz.wrapping_sub(iz) > 64 * FRACUNIT && (self.rng.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = (ang >> ANGLETOFINESHIFT) as usize;
                let t = &mut self.mobjs[ti];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
            }
        }
        if let Some(p) = player {
            let sec = self.level.subsectors[self.mobjs[ti].subsector].sector;
            if self.level.sectors[sec].special == 11 && damage >= self.mobjs[ti].health {
                damage = self.mobjs[ti].health - 1;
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
        self.mobjs[ti].health -= damage;
        if self.mobjs[ti].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.mobjinfo[self.mobjs[ti].typ as usize];
        if self.rng.p_random() < info.painchance && self.mobjs[ti].flags & MF_SKULLFLY == 0 {
            self.mobjs[ti].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[ti].reactiontime = 0;
        let ttyp = self.mobjs[ti].typ;
        if self.mobjs[ti].threshold == 0 || ttyp == mt::VILE {
            if let Some(s) = source {
                let self_ok = if self.gameversion <= EXE_DOOM_1_2 { true } else { s != target };
                if self_ok && self.mobjs[s as usize].typ != mt::VILE {
                    self.mobjs[ti].target = Some(s);
                    self.mobjs[ti].threshold = 100;
                    if self.mobjs[ti].state == info.spawnstate && info.seestate != 0 {
                        self.set_mobj_state(target, info.seestate);
                    }
                }
            }
        }
    }
}
