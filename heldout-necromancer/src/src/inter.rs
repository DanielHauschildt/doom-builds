//! Pickups, damage and death (spec ch07 §3-§6, ch17.2/17.4/17.5).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    fn give_ammo(&mut self, pn: usize, am: usize, num: i32) -> bool {
        if am >= 4 {
            return false;
        }
        let p = &mut self.players[pn];
        if p.ammo[am] == p.maxammo[am] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[am] } else { CLIPAMMO[am] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 {
            num <<= 1;
        }
        let old = p.ammo[am];
        p.ammo[am] = (old + num).min(p.maxammo[am]);
        if old != 0 {
            return true;
        }
        let own = |w: i32| p.weaponowned[w as usize];
        let low = p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL;
        match am {
            AM_CLIP if p.readyweapon == WP_FIST => {
                p.pendingweapon = if own(WP_CHAINGUN) { WP_CHAINGUN } else { WP_PISTOL };
            }
            AM_SHELL if low && own(WP_SHOTGUN) => p.pendingweapon = WP_SHOTGUN,
            AM_CELL if low && own(WP_PLASMA) => p.pendingweapon = WP_PLASMA,
            AM_MISL if p.readyweapon == WP_FIST && own(WP_MISSILE) => p.pendingweapon = WP_MISSILE,
            _ => {}
        }
        true
    }

    fn give_weapon(&mut self, pn: usize, w: i32, dropped: bool) -> bool {
        let am = WEAPONINFO[w as usize].ammo as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            let p = &mut self.players[pn];
            if p.weaponowned[w as usize] {
                return false;
            }
            p.bonuscount += BONUSADD;
            p.weaponowned[w as usize] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(pn, am, n);
            self.players[pn].pendingweapon = w;
            if pn == self.consoleplayer {
                self.s_start(Org::Null, sfx_wpnup);
            }
            return false;
        }
        let gaveammo = self.give_ammo(pn, am, if dropped { 1 } else { 2 });
        let p = &mut self.players[pn];
        let gaveweapon = !p.weaponowned[w as usize];
        if gaveweapon {
            p.weaponowned[w as usize] = true;
            p.pendingweapon = w;
        }
        gaveweapon || gaveammo
    }

    fn give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= 100 {
            return false;
        }
        p.health = (p.health + num).min(100);
        self.mo[p.mo].health = p.health;
        true
    }

    fn give_armor(&mut self, pn: usize, typ: i32) -> bool {
        let p = &mut self.players[pn];
        if p.armorpoints >= typ * 100 {
            return false;
        }
        p.armortype = typ;
        p.armorpoints = typ * 100;
        true
    }

    pub fn give_power(&mut self, pn: usize, pw: usize) -> bool {
        let p = &mut self.players[pn];
        match pw {
            PW_INVULNERABILITY => p.powers[pw] = 30 * 35,
            PW_INVISIBILITY => {
                p.powers[pw] = 60 * 35;
                self.mo[p.mo].flags |= MF_SHADOW;
            }
            PW_INFRARED => p.powers[pw] = 120 * 35,
            PW_IRONFEET => p.powers[pw] = 60 * 35,
            PW_STRENGTH => {
                self.give_body(pn, 100);
                self.players[pn].powers[pw] = 1;
            }
            _ => {
                if p.powers[pw] != 0 {
                    return false;
                }
                p.powers[pw] = 1;
            }
        }
        true
    }

    fn msg(&mut self, pn: usize, name: &str) {
        self.players[pn].message = Some(self.s(name));
    }

    pub fn touch_special_thing(&mut self, sp: usize, toucher: usize) {
        let (s, t) = (self.mo[sp], self.mo[toucher]);
        let delta = s.z - t.z;
        if delta > t.height || delta < -8 * FRACUNIT {
            return;
        }
        if t.health <= 0 || t.player == NIL {
            return;
        }
        let pn = t.player;
        let dropped = s.flags & MF_DROPPED != 0;
        let getpow = if self.gameversion > EXE_1_2 { sfx_getpow } else { sfx_itemup };
        let mut sound = sfx_itemup;
        let name = SPRNAMES[s.sprite as usize];
        // (success, message)
        let (ok, text) = match name {
            "ARM1" => (self.give_armor(pn, 1), "GOTARMOR"),
            "ARM2" => (self.give_armor(pn, 2), "GOTMEGA"),
            "BON1" => {
                let p = &mut self.players[pn];
                p.health = (p.health + 1).min(200);
                self.mo[p.mo].health = p.health;
                (true, "GOTHTHBONUS")
            }
            "BON2" => {
                let p = &mut self.players[pn];
                p.armorpoints = (p.armorpoints + 1).min(200);
                if p.armortype == 0 {
                    p.armortype = 1;
                }
                (true, "GOTARMBONUS")
            }
            "SOUL" => {
                let p = &mut self.players[pn];
                p.health = (p.health + 100).min(200);
                self.mo[p.mo].health = p.health;
                sound = getpow;
                (true, "GOTSUPER")
            }
            "MEGA" => {
                if !self.commercial() {
                    return;
                }
                let p = &mut self.players[pn];
                p.health = 200;
                self.mo[p.mo].health = 200;
                self.give_armor(pn, 2);
                sound = getpow;
                (true, "GOTMSPHERE")
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (c, text) = match name {
                    "BKEY" => (0, "GOTBLUECARD"),
                    "YKEY" => (1, "GOTYELWCARD"),
                    "RKEY" => (2, "GOTREDCARD"),
                    "BSKU" => (3, "GOTBLUESKUL"),
                    "YSKU" => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                if !self.players[pn].cards[c] {
                    self.msg(pn, text);
                    self.players[pn].bonuscount = BONUSADD;
                    self.players[pn].cards[c] = true;
                }
                if self.netgame {
                    return;
                }
                (true, "")
            }
            "STIM" => (self.give_body(pn, 10), "GOTSTIM"),
            "MEDI" => {
                let ok = self.give_body(pn, 25);
                (ok, if self.players[pn].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" })
            }
            "PINV" | "PINS" | "SUIT" | "PMAP" | "PVIS" => {
                let (p, text) = match name {
                    "PINV" => (PW_INVULNERABILITY, "GOTINVUL"),
                    "PINS" => (PW_INVISIBILITY, "GOTINVIS"),
                    "SUIT" => (PW_IRONFEET, "GOTSUIT"),
                    "PMAP" => (PW_ALLMAP, "GOTMAP"),
                    _ => (PW_INFRARED, "GOTVISOR"),
                };
                sound = getpow;
                (self.give_power(pn, p), text)
            }
            "PSTR" => {
                self.give_power(pn, PW_STRENGTH);
                let p = &mut self.players[pn];
                if p.readyweapon != WP_FIST {
                    p.pendingweapon = WP_FIST;
                }
                sound = getpow;
                (true, "GOTBERSERK")
            }
            "CLIP" => (self.give_ammo(pn, AM_CLIP, !dropped as i32), "GOTCLIP"),
            "AMMO" => (self.give_ammo(pn, AM_CLIP, 5), "GOTCLIPBOX"),
            "ROCK" => (self.give_ammo(pn, AM_MISL, 1), "GOTROCKET"),
            "BROK" => (self.give_ammo(pn, AM_MISL, 5), "GOTROCKBOX"),
            "CELL" => (self.give_ammo(pn, AM_CELL, 1), "GOTCELL"),
            "CELP" => (self.give_ammo(pn, AM_CELL, 5), "GOTCELLBOX"),
            "SHEL" => (self.give_ammo(pn, AM_SHELL, 1), "GOTSHELLS"),
            "SBOX" => (self.give_ammo(pn, AM_SHELL, 5), "GOTSHELLBOX"),
            "BPAK" => {
                let p = &mut self.players[pn];
                if !p.backpack {
                    for m in p.maxammo.iter_mut() {
                        *m *= 2;
                    }
                    p.backpack = true;
                }
                for i in 0..4 {
                    self.give_ammo(pn, i, 1);
                }
                (true, "GOTBACKPACK")
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, d, text) = match name {
                    "BFUG" => (WP_BFG, false, "GOTBFG9000"),
                    "MGUN" => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                    "CSAW" => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                    "LAUN" => (WP_MISSILE, false, "GOTLAUNCHER"),
                    "PLAS" => (WP_PLASMA, false, "GOTPLASMA"),
                    "SHOT" => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                    _ => (WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
                };
                sound = sfx_wpnup;
                (self.give_weapon(pn, w, d), text)
            }
            _ => panic!("P_SpecialThing: Unknown gettable thing"),
        };
        if !ok {
            return;
        }
        if !text.is_empty() {
            self.msg(pn, text);
        }
        if s.flags & MF_COUNTITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.remove_mobj(sp);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.s_start(Org::Null, sound);
        }
    }

    fn kill_mobj(&mut self, source: usize, target: usize) {
        let t = &mut self.mo[target];
        if !cfg!(feature = "basegame") {
            t.movecount = 0; // ch17.2
        }
        t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if t.typ != MT_SKULL {
            t.flags &= !MF_NOGRAVITY;
        }
        t.flags |= MF_CORPSE | MF_DROPOFF;
        t.height >>= 2;
        let t = *t;
        let counts = t.flags & MF_COUNTKILL != 0;
        let sp = if source != NIL { self.mo[source].player } else { NIL };
        if sp != NIL {
            if counts {
                self.players[sp].killcount += 1;
            }
            if t.player != NIL {
                self.players[sp].frags[t.player] += 1;
            }
        } else if !self.netgame && counts {
            self.players[0].killcount += 1;
        }
        if t.player != NIL {
            if source == NIL {
                self.players[t.player].frags[t.player] += 1;
            }
            self.mo[target].flags &= !MF_SOLID;
            self.players[t.player].playerstate = PST_DEAD;
            self.drop_weapon(t.player);
            if t.player == self.consoleplayer && self.am.active {
                self.am_stop();
            }
        }
        let info = *self.info(target);
        if t.health < -info.spawnhealth && info.xdeathstate != S_NULL {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        self.sub_tics(target);
        // ch17.5: thralls drop nothing; ch16 S8: neither does Chex
        if t.is_thrall() || self.gameversion == EXE_CHEX {
            return;
        }
        let item = match t.typ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mo[target].x, self.mo[target].y);
        let m = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mo[m].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: usize, inflictor: usize, source: usize, mut damage: i32) {
        let t = &self.mo[target];
        if t.flags & MF_SHOOTABLE == 0 || t.health <= 0 {
            return;
        }
        // ch17.4: thralls hurt neither players nor each other
        if source != NIL && self.mo[source].is_thrall() && (t.player != NIL || t.is_thrall()) {
            return;
        }
        let t = &mut self.mo[target];
        if t.flags & MF_SKULLFLY != 0 {
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let t = *t;
        let info = *self.info(target);
        let pn = t.player;
        if pn != NIL && self.gameskill == 0 {
            damage >>= 1;
        }
        let saw = source != NIL && {
            let sp = self.mo[source].player;
            sp != NIL && self.players[sp].readyweapon == WP_CHAINSAW
        };
        if inflictor != NIL && t.flags & MF_NOCLIP == 0 && !saw {
            let i = self.mo[inflictor];
            let mut ang = point_to_angle(i.x, i.y, t.x, t.y);
            let mut thrust = damage * (FRACUNIT >> 3) * 100 / info.mass;
            if damage < 40 && damage > t.health && t.z - i.z > 64 * FRACUNIT && self.p_random() & 1 != 0 {
                ang += ANG180;
                thrust *= 4;
            }
            let a = fine(ang);
            let m = &mut self.mo[target];
            m.momx += fmul(thrust, cos(a));
            m.momy += fmul(thrust, sin(a));
        }
        if pn != NIL {
            if self.lv.sectors[self.sec_of(target)].special == 11 && damage >= t.health {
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
            p.health = (p.health - damage).max(0);
            p.attacker = source;
            p.damagecount = (p.damagecount + damage).min(100);
        }
        self.mo[target].health -= damage;
        if self.mo[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        if self.p_random() < info.painchance && self.mo[target].flags & MF_SKULLFLY == 0 {
            self.mo[target].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mo[target].reactiontime = 0;
        let tm = &self.mo[target];
        if (tm.threshold == 0 || tm.typ == MT_VILE)
            && source != NIL
            && (source != target || self.gameversion < EXE_1_5)
            && self.mo[source].typ != MT_VILE
            && !(tm.is_thrall() && (self.mo[source].player != NIL || self.mo[source].is_thrall()))
        {
            let idle = tm.state == info.spawnstate;
            self.mo[target].target = source;
            self.mo[target].threshold = 100;
            if idle && info.seestate != S_NULL {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }
}
