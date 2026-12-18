// Items, damage and death (chapter 07 §4-7).
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::tables::{mf, mt, sfx, SPRITE_NAMES};

const BONUSADD: i32 = 6;
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const BASETHRESHOLD: i32 = 100;

impl Game {
    /// An object at 0,0,0 with height 0 that is in no list (for rays without a shooter).
    pub fn spawn_dummy(&mut self) -> MobjId {
        let mut m = self.mobjs[0].clone();
        m.x = 0;
        m.y = 0;
        m.z = 0;
        m.height = 0;
        m.radius = 0;
        m.removed = true;
        m.player = -1;
        m.snext = NONE;
        m.sprev = NONE;
        m.bnext = NONE;
        m.bprev = NONE;
        m.blockcell = -1;
        m.insector = usize::MAX;
        m.flags = mf::NOT_IN_SECTOR_LIST | mf::NOT_IN_BLOCKMAP;
        self.mobjs.push(m);
        (self.mobjs.len() - 1) as MobjId
    }

    fn set_message(&mut self, p: usize, name: &str) {
        let t = self.texts.get(name).to_string();
        self.players[p].message = Some(t);
    }

    pub fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        if !(0..4).contains(&ammo) {
            crate::fatal(&format!("P_GiveAmmo: bad type {ammo}"));
        }
        let a = ammo as usize;
        if self.players[p].ammo[a] == self.players[p].maxammo[a] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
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

    pub fn give_weapon(&mut self, p: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.weaponinfo[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[weapon as usize] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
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
        let pl = &mut self.players[p];
        if pl.health >= 100 {
            return false;
        }
        pl.health += num;
        if pl.health > 100 {
            pl.health = 100;
        }
        let h = pl.health;
        let mo = pl.mo;
        self.mo_mut(mo).health = h;
        true
    }

    pub fn give_armor(&mut self, p: usize, armortype: i32) -> bool {
        let pl = &mut self.players[p];
        let hits = armortype * 100;
        if pl.armorpoints >= hits {
            return false;
        }
        pl.armortype = armortype;
        pl.armorpoints = hits;
        true
    }

    pub fn give_card(&mut self, p: usize, card: usize) {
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
                let mo = self.players[p].mo;
                self.mo_mut(mo).flags |= mf::SHADOWED;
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

    /// Chapter 07 §5.1.
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let (sz, sflags, sprite) = {
            let s = self.mo(special);
            (s.z, s.flags, s.sprite)
        };
        let (tz, th, thealth, tplayer) = {
            let t = self.mo(toucher);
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
        let p = tplayer as usize;
        let mut sound = sfx::ITEMUP;
        let name = SPRITE_NAMES.get(sprite as usize).copied().unwrap_or("");
        let dropped = sflags & mf::DROPPED != 0;
        match name {
            "ARM1" => {
                if !self.give_armor(p, 1) {
                    return;
                }
                self.set_message(p, "GOTARMOR");
            }
            "ARM2" => {
                if !self.give_armor(p, 2) {
                    return;
                }
                self.set_message(p, "GOTMEGA");
            }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health += 1;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                self.mo_mut(toucher).health = h;
                self.set_message(p, "GOTHTHBONUS");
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
                self.set_message(p, "GOTARMBONUS");
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health += 100;
                if pl.health > 200 {
                    pl.health = 200;
                }
                let h = pl.health;
                self.mo_mut(toucher).health = h;
                self.set_message(p, "GOTSUPER");
                sound = sfx::GETPOW;
            }
            "MEGA" => {
                if self.gamemode != GameMode::Commercial {
                    return;
                }
                self.players[p].health = 200;
                self.mo_mut(toucher).health = 200;
                self.give_armor(p, 2);
                self.set_message(p, "GOTMSPHERE");
                sound = sfx::GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, msg) = match name {
                    "BKEY" => (0, "GOTBLUECARD"),
                    "YKEY" => (1, "GOTYELWCARD"),
                    "RKEY" => (2, "GOTREDCARD"),
                    "BSKU" => (3, "GOTBLUESKUL"),
                    "YSKU" => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                if !self.players[p].cards[card] {
                    self.set_message(p, msg);
                }
                self.give_card(p, card);
                if self.netgame {
                    return;
                }
            }
            "STIM" => {
                if !self.give_body(p, 10) {
                    return;
                }
                self.set_message(p, "GOTSTIM");
            }
            "MEDI" => {
                if !self.give_body(p, 25) {
                    return;
                }
                if self.players[p].health < 25 {
                    self.set_message(p, "GOTMEDINEED");
                } else {
                    self.set_message(p, "GOTMEDIKIT");
                }
            }
            "PINV" => {
                if !self.give_power(p, PW_INVULNERABILITY) {
                    return;
                }
                self.set_message(p, "GOTINVUL");
                sound = sfx::GETPOW;
            }
            "PSTR" => {
                if !self.give_power(p, PW_STRENGTH) {
                    return;
                }
                self.set_message(p, "GOTBERSERK");
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = sfx::GETPOW;
            }
            "PINS" => {
                if !self.give_power(p, PW_INVISIBILITY) {
                    return;
                }
                self.set_message(p, "GOTINVIS");
                sound = sfx::GETPOW;
            }
            "SUIT" => {
                if !self.give_power(p, PW_IRONFEET) {
                    return;
                }
                self.set_message(p, "GOTSUIT");
                sound = sfx::GETPOW;
            }
            "PMAP" => {
                if !self.give_power(p, PW_ALLMAP) {
                    return;
                }
                self.set_message(p, "GOTMAP");
                sound = sfx::GETPOW;
            }
            "PVIS" => {
                if !self.give_power(p, PW_INFRARED) {
                    return;
                }
                self.set_message(p, "GOTVISOR");
                sound = sfx::GETPOW;
            }
            "CLIP" => {
                if !self.give_ammo(p, AM_CLIP as i32, if dropped { 0 } else { 1 }) {
                    return;
                }
                self.set_message(p, "GOTCLIP");
            }
            "AMMO" => {
                if !self.give_ammo(p, AM_CLIP as i32, 5) {
                    return;
                }
                self.set_message(p, "GOTCLIPBOX");
            }
            "ROCK" => {
                if !self.give_ammo(p, AM_MISL as i32, 1) {
                    return;
                }
                self.set_message(p, "GOTROCKET");
            }
            "BROK" => {
                if !self.give_ammo(p, AM_MISL as i32, 5) {
                    return;
                }
                self.set_message(p, "GOTROCKBOX");
            }
            "CELL" => {
                if !self.give_ammo(p, AM_CELL as i32, 1) {
                    return;
                }
                self.set_message(p, "GOTCELL");
            }
            "CELP" => {
                if !self.give_ammo(p, AM_CELL as i32, 5) {
                    return;
                }
                self.set_message(p, "GOTCELLBOX");
            }
            "SHEL" => {
                if !self.give_ammo(p, AM_SHELL as i32, 1) {
                    return;
                }
                self.set_message(p, "GOTSHELLS");
            }
            "SBOX" => {
                if !self.give_ammo(p, AM_SHELL as i32, 5) {
                    return;
                }
                self.set_message(p, "GOTSHELLBOX");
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
                self.set_message(p, "GOTBACKPACK");
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, d, msg) = match name {
                    "BFUG" => (WP_BFG, false, "GOTBFG9000"),
                    "MGUN" => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                    "CSAW" => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                    "LAUN" => (WP_MISSILE, false, "GOTLAUNCHER"),
                    "PLAS" => (WP_PLASMA, false, "GOTPLASMA"),
                    "SHOT" => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                    _ => (WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                self.set_message(p, msg);
                sound = sfx::WPNUP;
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if sflags & mf::COUNTS_AS_ITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.start_sound(SoundOrigin::None, sound);
        }
    }

    /// Chapter 07 §7.
    pub fn kill_mobj(&mut self, source: MobjId, target: MobjId) {
        {
            let t = self.mo_mut(target);
            t.flags &= !(mf::SHOOTABLE | mf::FLOATS | mf::CHARGING);
            if t.type_ != mt::LOST_SOUL {
                t.flags &= !mf::NO_GRAVITY;
            }
            t.flags |= mf::CORPSE | mf::CROSSES_LEDGES;
            t.height >>= 2;
        }
        let tflags = self.mo(target).flags;
        let tplayer = self.mo(target).player;
        let splayer = if source != NONE { self.mo(source).player } else { -1 };
        if source != NONE && splayer >= 0 {
            if tflags & mf::COUNTS_AS_KILL != 0 {
                self.players[splayer as usize].killcount += 1;
            }
            if tplayer >= 0 {
                self.players[splayer as usize].frags[tplayer as usize] += 1;
            }
        } else if !self.netgame && tflags & mf::COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if tplayer >= 0 {
            let tp = tplayer as usize;
            if source == NONE {
                self.players[tp].frags[tp] += 1;
            }
            self.mo_mut(target).flags &= !mf::SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.automapactive = false;
                self.viewactive = true;
            }
        }
        let info = self.mobjinfo[self.mo(target).type_];
        if self.mo(target).health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        {
            let t = self.mo_mut(target);
            t.tics -= r;
            if t.tics < 1 {
                t.tics = 1;
            }
        }
        let item = match self.mo(target).type_ {
            mt::ZOMBIEMAN | mt::SS_SOLDIER => mt::CLIP,
            mt::SHOTGUN_GUY => mt::SHOTGUN_PICKUP,
            mt::CHAINGUNNER => mt::CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (self.mo(target).x, self.mo(target).y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mo_mut(mo).flags |= mf::DROPPED;
    }

    /// Chapter 07 §6.
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: MobjId, source: MobjId, mut damage: i32) {
        {
            let t = self.mo(target);
            if t.flags & mf::SHOOTABLE == 0 {
                return;
            }
            if t.health <= 0 {
                return;
            }
        }
        {
            let t = self.mo_mut(target);
            if t.flags & mf::CHARGING != 0 {
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
            }
        }
        let tplayer = self.mo(target).player;
        if tplayer >= 0 && self.gameskill == 0 {
            damage >>= 1;
        }
        let push_ok = inflictor != NONE
            && self.mo(target).flags & mf::NO_CLIPPING == 0
            && (source == NONE || {
                let sp = self.mo(source).player;
                sp < 0 || self.players[sp as usize].readyweapon != WP_CHAINSAW
            });
        if push_ok {
            let (ix, iy, iz) = {
                let i = self.mo(inflictor);
                (i.x, i.y, i.z)
            };
            let (tx, ty, tz, th, ttype) = {
                let t = self.mo(target);
                (t.x, t.y, t.z, t.health, t.type_)
            };
            let mut ang = point_to_angle2(ix, iy, tx, ty);
            let mass = self.mobjinfo[ttype].mass;
            let mut thrust = if mass != 0 {
                damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100).wrapping_div(mass)
            } else {
                0
            };
            if damage < 40 && damage > th && tz.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let a = fine(ang);
            let t = self.mo_mut(target);
            t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(a)));
            t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(a)));
        }
        if tplayer >= 0 {
            let tp = tplayer as usize;
            let sec = self.subsectors[self.mo(target).subsector].sector;
            let th = self.mo(target).health;
            if self.sectors[sec].special == 11 && damage >= th {
                damage = th - 1;
            }
            let pl = &mut self.players[tp];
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
        {
            let t = self.mo_mut(target);
            t.health -= damage;
            if t.health <= 0 {
                self.kill_mobj(source, target);
                return;
            }
        }
        let info = self.mobjinfo[self.mo(target).type_];
        if self.p_random() < info.painchance && self.mo(target).flags & mf::CHARGING == 0 {
            self.mo_mut(target).flags |= mf::JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mo_mut(target).reactiontime = 0;
        let (thr, ttype) = (self.mo(target).threshold, self.mo(target).type_);
        if (thr == 0 || ttype == mt::ARCH_VILE)
            && source != NONE
            && source != target
            && self.mo(source).type_ != mt::ARCH_VILE
        {
            let t = self.mo_mut(target);
            t.target = source;
            t.threshold = BASETHRESHOLD;
            if t.state == info.spawnstate && info.seestate != 0 {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }
}
