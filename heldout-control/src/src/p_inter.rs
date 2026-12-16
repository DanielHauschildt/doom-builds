//! Pickups, damage and death (p_inter.c).
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

static CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const BONUSADD: i32 = 6;
const BASETHRESHOLD: i32 = 100;


impl Game {
    pub fn message(&mut self, p: usize, key: &str) {
        self.players[p].message = self.res.strings.get(key).cloned();
    }

    /// num is the number of clip loads, not the individual count (0 = half clip).
    fn give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        let a = ammo as usize;
        let skill = self.gameskill;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] {
            return false;
        }
        let mut n = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == 0 || skill == 4 {
            n <<= 1; // double ammo in trainer mode, you'll need it in nightmare
        }
        let old = pl.ammo[a];
        pl.ammo[a] = (old + n).min(pl.maxammo[a]);
        // if non zero ammo, don't change up weapons: player was lower on purpose
        if old != 0 {
            return true;
        }
        let own = |w: i32| pl.weaponowned[w as usize];
        let low = pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL;
        let new = match a {
            AM_CLIP if pl.readyweapon == WP_FIST => Some(if own(WP_CHAINGUN) { WP_CHAINGUN } else { WP_PISTOL }),
            AM_SHELL if low && own(WP_SHOTGUN) => Some(WP_SHOTGUN),
            AM_CELL if low && own(WP_PLASMA) => Some(WP_PLASMA),
            AM_MISL if pl.readyweapon == WP_FIST && own(WP_MISSILE) => Some(WP_MISSILE),
            _ => None,
        };
        if let Some(w) = new {
            pl.pendingweapon = w;
        }
        true
    }

    fn give_weapon(&mut self, p: usize, w: i32, dropped: bool) -> bool {
        let ammo = WEAPONINFO[w as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            // leave placed weapons forever on net games
            if self.players[p].weaponowned[w as usize] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[w as usize] = true;
            self.give_ammo(p, ammo, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[p].pendingweapon = w;
            if p == self.consoleplayer {
                self.sound(Org::None, sfx_wpnup);
            }
            return false;
        }
        // give one clip with a dropped weapon, two clips with a found weapon
        let gaveammo = ammo != AM_NOAMMO && self.give_ammo(p, ammo, if dropped { 1 } else { 2 });
        let pl = &mut self.players[p];
        let gaveweapon = !pl.weaponowned[w as usize];
        if gaveweapon {
            pl.weaponowned[w as usize] = true;
            pl.pendingweapon = w;
        }
        gaveweapon || gaveammo
    }

    fn give_body(&mut self, p: usize, num: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= MAXHEALTH {
            return false;
        }
        pl.health = (pl.health + num).min(MAXHEALTH);
        self.m[pl.mo].health = pl.health;
        true
    }

    fn give_armor(&mut self, p: usize, typ: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.armorpoints >= typ * 100 {
            return false; // don't pick up
        }
        pl.armortype = typ;
        pl.armorpoints = typ * 100;
        true
    }

    fn give_power(&mut self, p: usize, pw: usize) -> bool {
        let tics = match pw {
            PW_INVULN => 30 * 35,
            PW_INVIS => {
                let mo = self.players[p].mo;
                self.m[mo].flags |= MF_SHADOW;
                60 * 35
            }
            PW_INFRARED => 120 * 35,
            PW_IRONFEET => 60 * 35,
            PW_STRENGTH => {
                self.give_body(p, 100);
                1
            }
            _ => {
                if self.players[p].powers[pw] != 0 {
                    return false; // already got it
                }
                1
            }
        };
        self.players[p].powers[pw] = tics;
        true
    }

    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let delta = self.m[special].z.wrapping_sub(self.m[toucher].z);
        if delta > self.m[toucher].height || delta < -8 * FU {
            return; // out of reach
        }
        // dead thing touching: can happen with a sliding player corpse
        if self.m[toucher].health <= 0 {
            return;
        }
        let p = self.m[toucher].player as usize;
        let dropped = self.m[special].flags & MF_DROPPED != 0;
        let mut sound = sfx_itemup;
        let name = SPRNAMES[self.m[special].sprite as usize];
        match name {
            "ARM1" | "ARM2" => {
                let green = name == "ARM1";
                if !self.give_armor(p, if green { 1 } else { 2 }) {
                    return;
                }
                self.message(p, if green { "GOTARMOR" } else { "GOTMEGA" });
            }
            "BON1" => {
                let pl = &mut self.players[p];
                pl.health = (pl.health + 1).min(200); // can go over 100%
                self.m[pl.mo].health = pl.health;
                self.message(p, "GOTHTHBONUS");
            }
            "BON2" => {
                let pl = &mut self.players[p];
                pl.armorpoints = (pl.armorpoints + 1).min(200);
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                self.message(p, "GOTARMBONUS");
            }
            "SOUL" => {
                let pl = &mut self.players[p];
                pl.health = (pl.health + 100).min(200);
                self.m[pl.mo].health = pl.health;
                self.message(p, "GOTSUPER");
                sound = sfx_getpow;
            }
            "MEGA" => {
                if !self.res.commercial {
                    return;
                }
                let pl = &mut self.players[p];
                pl.health = 200;
                self.m[pl.mo].health = pl.health;
                self.give_armor(p, 2);
                self.message(p, "GOTMSPHERE");
                sound = sfx_getpow;
            }
            // cards: leave cards for everyone
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (c, msg) = match name {
                    "BKEY" => (0, "GOTBLUECARD"),
                    "YKEY" => (1, "GOTYELWCARD"),
                    "RKEY" => (2, "GOTREDCARD"),
                    "BSKU" => (3, "GOTBLUESKUL"),
                    "YSKU" => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                if !self.players[p].cards[c] {
                    self.message(p, msg);
                    self.players[p].bonuscount = BONUSADD;
                    self.players[p].cards[c] = true;
                }
                if self.netgame {
                    return;
                }
            }
            "STIM" => {
                if !self.give_body(p, 10) {
                    return;
                }
                self.message(p, "GOTSTIM");
            }
            "MEDI" => {
                if !self.give_body(p, 25) {
                    return;
                }
                // sic: checked after the health was added
                let need = self.players[p].health < 25;
                self.message(p, if need { "GOTMEDINEED" } else { "GOTMEDIKIT" });
            }
            "PINV" | "PSTR" | "PINS" | "SUIT" | "PMAP" | "PVIS" => {
                let (pw, msg) = match name {
                    "PINV" => (PW_INVULN, "GOTINVUL"),
                    "PSTR" => (PW_STRENGTH, "GOTBERSERK"),
                    "PINS" => (PW_INVIS, "GOTINVIS"),
                    "SUIT" => (PW_IRONFEET, "GOTSUIT"),
                    "PMAP" => (PW_ALLMAP, "GOTMAP"),
                    _ => (PW_INFRARED, "GOTVISOR"),
                };
                if !self.give_power(p, pw) {
                    return;
                }
                self.message(p, msg);
                if pw == PW_STRENGTH && self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = sfx_getpow;
            }
            "CLIP" | "AMMO" | "ROCK" | "BROK" | "CELL" | "CELP" | "SHEL" | "SBOX" => {
                let (a, n, msg) = match name {
                    "CLIP" => (AM_CLIP, if dropped { 0 } else { 1 }, "GOTCLIP"),
                    "AMMO" => (AM_CLIP, 5, "GOTCLIPBOX"),
                    "ROCK" => (AM_MISL, 1, "GOTROCKET"),
                    "BROK" => (AM_MISL, 5, "GOTROCKBOX"),
                    "CELL" => (AM_CELL, 1, "GOTCELL"),
                    "CELP" => (AM_CELL, 5, "GOTCELLBOX"),
                    "SHEL" => (AM_SHELL, 1, "GOTSHELLS"),
                    _ => (AM_SHELL, 5, "GOTSHELLBOX"),
                };
                if !self.give_ammo(p, a as i32, n) {
                    return;
                }
                self.message(p, msg);
            }
            "BPAK" => {
                if !self.players[p].backpack {
                    for a in self.players[p].maxammo.iter_mut() {
                        *a *= 2;
                    }
                    self.players[p].backpack = true;
                }
                for a in 0..4 {
                    self.give_ammo(p, a, 1);
                }
                self.message(p, "GOTBACKPACK");
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, d, msg) = match name {
                    "BFUG" => (WP_BFG, false, "GOTBFG9000"),
                    "MGUN" => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                    "CSAW" => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                    "LAUN" => (WP_MISSILE, false, "GOTLAUNCHER"),
                    "PLAS" => (WP_PLASMA, false, "GOTPLASMA"),
                    "SHOT" => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                    _ => (WP_SSG, dropped, "GOTSHOTGUN2"),
                };
                if !self.give_weapon(p, w, d) {
                    return;
                }
                self.message(p, msg);
                sound = sfx_wpnup;
            }
            _ => panic!("P_SpecialThing: Unknown gettable thing"),
        }
        if self.m[special].flags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.sound(Org::None, sound);
        }
    }

    fn kill_mobj(&mut self, source: usize, target: usize) {
        let typ = self.m[target].typ;
        let info = self.res.mobjinfo[typ as usize];
        let m = &mut self.m[target];
        m.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if typ != MT_SKULL {
            m.flags &= !MF_NOGRAVITY;
        }
        m.flags |= MF_CORPSE | MF_DROPOFF;
        m.height >>= 2;
        let count = m.flags & MF_COUNTKILL != 0;
        let tp = m.player;
        let sp = if source != NIL { self.m[source].player } else { -1 };
        if sp >= 0 {
            // count for intermission
            if count {
                self.players[sp as usize].killcount += 1;
            }
            if tp >= 0 {
                self.players[sp as usize].frags[tp as usize] += 1;
            }
        } else if !self.netgame && count {
            // count all monster deaths, even those caused by other monsters
            self.players[0].killcount += 1;
        }
        if tp >= 0 {
            if source == NIL {
                self.players[tp as usize].frags[tp as usize] += 1;
            }
            self.m[target].flags &= !MF_SOLID;
            self.players[tp as usize].playerstate = PST_DEAD;
            self.drop_weapon(tp as usize);
        }
        let gib = self.m[target].health < -info.spawnhealth && info.xdeathstate != 0;
        self.set_mobj_state(target, if gib { info.xdeathstate } else { info.deathstate });
        self.shorten_tics(target, 3);
        // drop stuff
        let item = match typ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.m[target].x, self.m[target].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.m[mo].flags |= MF_DROPPED; // special versions of items
    }

    /// `inflictor` is the thing that caused the damage, `source` the thing to target after
    /// taking damage. Either may be NIL.
    pub fn damage_mobj(&mut self, target: usize, inflictor: usize, source: usize, mut damage: i32) {
        if self.m[target].flags & MF_SHOOTABLE == 0 || self.m[target].health <= 0 {
            return;
        }
        if self.m[target].flags & MF_SKULLFLY != 0 {
            let m = &mut self.m[target];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let info = self.res.mobjinfo[self.m[target].typ as usize];
        let player = self.m[target].player;
        if player >= 0 && self.gameskill == 0 {
            damage >>= 1; // take half damage in trainer mode
        }
        // kick away unless using the chainsaw
        if inflictor != NIL && self.m[target].flags & MF_NOCLIP == 0 && {
            let sp = if source != NIL { self.m[source].player } else { -1 };
            sp < 0 || self.players[sp as usize].readyweapon != WP_CHAINSAW
        } {
            let (i, t) = (&self.m[inflictor], &self.m[target]);
            let mut ang = point_to_angle2(i.x, i.y, t.x, t.y);
            let mut thrust = damage.wrapping_mul(FU >> 3).wrapping_mul(100) / info.mass;
            // make fall forwards sometimes
            if damage < 40 && damage > t.health && t.z.wrapping_sub(i.z) > 64 * FU && self.random() & 1 != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let m = &mut self.m[target];
            m.momx = m.momx.wrapping_add(fmul(thrust, fcos(fa(ang))));
            m.momy = m.momy.wrapping_add(fmul(thrust, fsin(fa(ang))));
        }
        // player specific
        if player >= 0 {
            let special = self.sectors[self.subsectors[self.m[target].subsector].sector].special;
            // end of game hell hack
            if special == 11 && damage >= self.m[target].health {
                damage = self.m[target].health - 1;
            }
            let p = &mut self.players[player as usize];
            // below certain threshold, ignore damage in GOD mode, or with INVUL power
            if damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULN] != 0) {
                return;
            }
            if p.armortype != 0 {
                let mut saved = if p.armortype == 1 { damage / 3 } else { damage / 2 };
                if p.armorpoints <= saved {
                    saved = p.armorpoints; // armor is used up
                    p.armortype = 0;
                }
                p.armorpoints -= saved;
                damage -= saved;
            }
            p.health = (p.health - damage).max(0);
            p.attacker = source;
            p.damagecount = (p.damagecount + damage).min(100);
        }
        // do the damage
        self.m[target].health -= damage;
        if self.m[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        if self.random() < info.painchance && self.m[target].flags & MF_SKULLFLY == 0 {
            self.m[target].flags |= MF_JUSTHIT; // fight back!
            self.set_mobj_state(target, info.painstate);
        }
        let m = &mut self.m[target];
        m.reactiontime = 0; // we're awake now...
        if (m.threshold == 0 || m.typ == MT_VILE)
            && source != NIL
            && source != target
            && self.m[source].typ != MT_VILE
        {
            // if not intent on another player, chase after this one
            let m = &mut self.m[target];
            m.target = source;
            m.threshold = BASETHRESHOLD;
            if m.state == info.spawnstate && info.seestate != S_NULL {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }
}

