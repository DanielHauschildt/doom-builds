//! Pickups, damage and death (spec/07 §3-6).
use crate::fixed::*;
use crate::game::*;
use crate::sound::Origin;
use crate::tables::*;

const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    fn p_give_ammo(&mut self, p: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        let a = ammo as usize;
        let double = self.gameskill == SK_BABY || self.gameskill == SK_NIGHTMARE;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] {
            return false;
        }
        let mut n = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if double {
            n <<= 1;
        }
        let old = pl.ammo[a];
        pl.ammo[a] = (old + n).min(pl.maxammo[a]);
        if old != 0 {
            return true;
        }
        let own = |w: i32| pl.weaponowned[w as usize];
        let light = pl.readyweapon == WP_FIST || pl.readyweapon == WP_PISTOL;
        match ammo {
            AM_CLIP if pl.readyweapon == WP_FIST => {
                pl.pendingweapon = if own(WP_CHAINGUN) { WP_CHAINGUN } else { WP_PISTOL }
            }
            AM_SHELL if light && own(WP_SHOTGUN) => pl.pendingweapon = WP_SHOTGUN,
            AM_CELL if light && own(WP_PLASMA) => pl.pendingweapon = WP_PLASMA,
            AM_MISL if pl.readyweapon == WP_FIST && own(WP_MISSILE) => pl.pendingweapon = WP_MISSILE,
            _ => {}
        }
        true
    }
    fn p_give_weapon(&mut self, p: usize, w: i32, dropped: bool) -> bool {
        let ammo = WEAPONINFO[w as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[w as usize] {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[w as usize] = true;
            self.p_give_ammo(p, ammo, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[p].pendingweapon = w;
            if p == self.consoleplayer {
                self.s_start_sound(Origin::None, SFX_WPNUP);
            }
            return false;
        }
        let gaveammo = self.p_give_ammo(p, ammo, if dropped { 1 } else { 2 });
        let pl = &mut self.players[p];
        if pl.weaponowned[w as usize] {
            return gaveammo;
        }
        pl.weaponowned[w as usize] = true;
        pl.pendingweapon = w;
        true
    }
    fn p_give_body(&mut self, p: usize, n: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= 100 {
            return false;
        }
        pl.health = (pl.health + n).min(100);
        self.mobjs[pl.mo.unwrap()].health = pl.health;
        true
    }
    fn p_give_armor(&mut self, p: usize, t: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.armorpoints >= t * 100 {
            return false;
        }
        pl.armortype = t;
        pl.armorpoints = t * 100;
        true
    }
    pub fn p_give_power(&mut self, p: usize, power: usize) -> bool {
        let pl = &mut self.players[p];
        match power {
            PW_INVULNERABILITY => pl.powers[power] = 30 * 35,
            PW_INVISIBILITY => {
                pl.powers[power] = 60 * 35;
                self.mobjs[pl.mo.unwrap()].flags |= MF_SHADOW;
            }
            PW_INFRARED => pl.powers[power] = 120 * 35,
            PW_IRONFEET => pl.powers[power] = 60 * 35,
            PW_STRENGTH => {
                self.p_give_body(p, 100);
                self.players[p].powers[power] = 1;
            }
            _ => {
                if pl.powers[power] != 0 {
                    return false;
                }
                pl.powers[power] = 1;
            }
        }
        true
    }

    pub fn p_touch_special_thing(&mut self, sp: Mo, toucher: Mo) {
        let (s, t) = (&self.mobjs[sp], &self.mobjs[toucher]);
        let delta = s.z - t.z;
        if delta > t.height || delta < -8 * FRACUNIT || t.health <= 0 {
            return;
        }
        let Some(p) = t.player else { return };
        let dropped = s.flags & MF_DROPPED != 0;
        let countitem = s.flags & MF_COUNTITEM != 0;
        let mut sound = SFX_ITEMUP;
        let getpow = if self.version > Version::V12 { SFX_GETPOW } else { SFX_ITEMUP };
        let sprite = s.sprite;
        let bonus = |g: &mut Game, n: i32| {
            let pl = &mut g.players[p];
            pl.health = (pl.health + n).min(200);
            g.mobjs[pl.mo.unwrap()].health = pl.health;
        };
        let msg = match sprite {
            SPR_ARM1 | SPR_ARM2 => {
                let two = sprite == SPR_ARM2;
                if !self.p_give_armor(p, 1 + two as i32) {
                    return;
                }
                if two { "GOTMEGA" } else { "GOTARMOR" }
            }
            SPR_BON1 => {
                bonus(self, 1);
                "GOTHTHBONUS"
            }
            SPR_BON2 => {
                let pl = &mut self.players[p];
                pl.armorpoints = (pl.armorpoints + 1).min(200);
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                "GOTARMBONUS"
            }
            SPR_SOUL => {
                bonus(self, 100);
                sound = getpow;
                "GOTSUPER"
            }
            SPR_MEGA => {
                if !self.commercial() {
                    return;
                }
                self.players[p].health = 200;
                self.mobjs[self.players[p].mo.unwrap()].health = 200;
                self.p_give_armor(p, 2);
                sound = getpow;
                "GOTMSPHERE"
            }
            SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU => {
                let (card, m) = match sprite {
                    SPR_BKEY => (0, "GOTBLUECARD"),
                    SPR_YKEY => (1, "GOTYELWCARD"),
                    SPR_RKEY => (2, "GOTREDCARD"),
                    SPR_BSKU => (3, "GOTBLUESKUL"),
                    SPR_YSKU => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                let text = self.string(m);
                let pl = &mut self.players[p];
                if !pl.cards[card] {
                    pl.message = Some(text);
                    pl.bonuscount = BONUSADD;
                    pl.cards[card] = true;
                }
                if self.netgame {
                    return;
                }
                ""
            }
            SPR_STIM => {
                if !self.p_give_body(p, 10) {
                    return;
                }
                "GOTSTIM"
            }
            SPR_MEDI => {
                if !self.p_give_body(p, 25) {
                    return;
                }
                if self.players[p].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" }
            }
            SPR_PINV | SPR_PSTR | SPR_PINS | SPR_SUIT | SPR_PMAP | SPR_PVIS => {
                let (pw, m) = match sprite {
                    SPR_PINV => (PW_INVULNERABILITY, "GOTINVUL"),
                    SPR_PSTR => (PW_STRENGTH, "GOTBERSERK"),
                    SPR_PINS => (PW_INVISIBILITY, "GOTINVIS"),
                    SPR_SUIT => (PW_IRONFEET, "GOTSUIT"),
                    SPR_PMAP => (PW_ALLMAP, "GOTMAP"),
                    _ => (PW_INFRARED, "GOTVISOR"),
                };
                if !self.p_give_power(p, pw) {
                    return;
                }
                if pw == PW_STRENGTH && self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = getpow;
                m
            }
            SPR_CLIP | SPR_AMMO | SPR_ROCK | SPR_BROK | SPR_CELL | SPR_CELP | SPR_SHEL | SPR_SBOX => {
                let (a, n, m) = match sprite {
                    SPR_CLIP => (AM_CLIP, if dropped { 0 } else { 1 }, "GOTCLIP"),
                    SPR_AMMO => (AM_CLIP, 5, "GOTCLIPBOX"),
                    SPR_ROCK => (AM_MISL, 1, "GOTROCKET"),
                    SPR_BROK => (AM_MISL, 5, "GOTROCKBOX"),
                    SPR_CELL => (AM_CELL, 1, "GOTCELL"),
                    SPR_CELP => (AM_CELL, 5, "GOTCELLBOX"),
                    SPR_SHEL => (AM_SHELL, 1, "GOTSHELLS"),
                    _ => (AM_SHELL, 5, "GOTSHELLBOX"),
                };
                if !self.p_give_ammo(p, a, n) {
                    return;
                }
                m
            }
            SPR_BPAK => {
                let pl = &mut self.players[p];
                if !pl.backpack {
                    pl.maxammo.iter_mut().for_each(|a| *a *= 2);
                    pl.backpack = true;
                }
                for a in 0..4 {
                    self.p_give_ammo(p, a, 1);
                }
                "GOTBACKPACK"
            }
            SPR_BFUG | SPR_MGUN | SPR_CSAW | SPR_LAUN | SPR_PLAS | SPR_SHOT | SPR_SGN2 => {
                let (w, d, m) = match sprite {
                    SPR_BFUG => (WP_BFG, false, "GOTBFG9000"),
                    SPR_MGUN => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                    SPR_CSAW => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                    SPR_LAUN => (WP_MISSILE, false, "GOTLAUNCHER"),
                    SPR_PLAS => (WP_PLASMA, false, "GOTPLASMA"),
                    SPR_SHOT => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                    _ => (WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
                };
                if !self.p_give_weapon(p, w, d) {
                    return;
                }
                sound = SFX_WPNUP;
                m
            }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        };
        if !msg.is_empty() {
            self.players[p].message = Some(self.string(msg));
        }
        if countitem {
            self.players[p].itemcount += 1;
        }
        self.p_remove_mobj(sp);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.s_start_sound(Origin::None, sound);
        }
    }

    fn p_kill_mobj(&mut self, source: Option<Mo>, target: Mo) {
        let m = &mut self.mobjs[target];
        m.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if m.typ != MT_SKULL {
            m.flags &= !MF_NOGRAVITY;
        }
        m.flags |= MF_CORPSE | MF_DROPOFF;
        m.height >>= 2;
        let (flags, typ, health, tpl) = (m.flags, m.typ, m.health, m.player);
        if let Some(sp) = source.and_then(|s| self.mobjs[s].player) {
            if flags & MF_COUNTKILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(v) = tpl {
                self.players[sp].frags[v] += 1;
            }
        } else if !self.netgame && flags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(v) = tpl {
            if source.is_none() {
                self.players[v].frags[v] += 1;
            }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[v].playerstate = PST_DEAD;
            self.p_drop_weapon(v);
            if v == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let info = self.info[typ as usize];
        let st = if health < -info.spawnhealth && info.xdeathstate != 0 { info.xdeathstate } else { info.deathstate };
        self.p_set_mobj_state(target, st);
        self.shorten_tics(target, 3);
        if self.version == Version::Chex {
            return;
        }
        let item = match typ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mobjs[target].x, self.mobjs[target].y);
        let mo = self.p_spawn_mobj(x, y, MININT, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    pub fn p_damage_mobj(&mut self, target: Mo, inflictor: Option<Mo>, source: Option<Mo>, mut damage: i32) {
        let m = &mut self.mobjs[target];
        if m.flags & MF_SHOOTABLE == 0 || m.health <= 0 {
            return;
        }
        if m.flags & MF_SKULLFLY != 0 {
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let player = m.player;
        let info = self.info[m.typ as usize];
        if player.is_some() && self.gameskill == SK_BABY {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let saw = source
                .and_then(|s| self.mobjs[s].player)
                .is_some_and(|p| self.players[p].readyweapon == WP_CHAINSAW);
            if self.mobjs[target].flags & MF_NOCLIP == 0 && !saw {
                let (i, t) = (&self.mobjs[inf], &self.mobjs[target]);
                let mut ang = point_to_angle(i.x, i.y, t.x, t.y);
                let mut thrust = damage * (FRACUNIT >> 3) * 100 / info.mass;
                if damage < 40 && damage > t.health && t.z - i.z > 64 * FRACUNIT && self.p_random() & 1 != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust *= 4;
                }
                let t = &mut self.mobjs[target];
                t.momx += fixed_mul(thrust, cos(ang));
                t.momy += fixed_mul(thrust, sin(ang));
            }
        }
        if let Some(p) = player {
            let m = &self.mobjs[target];
            if self.sectors[self.mo_sector(target)].special == 11 && damage >= m.health {
                damage = m.health - 1;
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
            pl.health = (pl.health - damage).max(0);
            pl.attacker = source;
            pl.damagecount = (pl.damagecount + damage).min(100);
        }
        let m = &mut self.mobjs[target];
        m.health -= damage;
        if m.health <= 0 {
            self.p_kill_mobj(source, target);
            return;
        }
        if self.p_random() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.p_set_mobj_state(target, info.painstate);
        }
        let m = &mut self.mobjs[target];
        m.reactiontime = 0;
        let Some(src) = source else { return };
        let vile_src = self.mobjs[src].typ == MT_VILE;
        let m = &mut self.mobjs[target];
        if (m.threshold == 0 || m.typ == MT_VILE) && (src != target || self.version < Version::V15) && !vile_src {
            m.target = Some(src);
            m.threshold = 100;
            if m.state == info.spawnstate && info.seestate != S_NULL {
                self.p_set_mobj_state(target, info.seestate);
            }
        }
    }
}
