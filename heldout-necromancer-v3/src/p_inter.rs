//! Pickups, damage and death (spec 07 §3-6, override 17.2, 17.4, 17.5).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const BONUSADD: i32 = 6;

impl Game {
    fn give_ammo(&mut self, pn: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO { return false; }
        let skill = self.gameskill;
        let p = &mut self.players[pn];
        if p.ammo[ammo] == p.maxammo[ammo] { return false; }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if skill == 0 || skill == 4 { num <<= 1; }
        let old = p.ammo[ammo];
        p.ammo[ammo] = (old + num).min(p.maxammo[ammo]);
        if old != 0 { return true; }
        let rw = p.readyweapon;
        match ammo {
            AM_CLIP => if rw == WP_FIST { p.pendingweapon = if p.weaponowned[3] { WP_CHAINGUN } else { WP_PISTOL }; },
            AM_SHELL => if (rw == WP_FIST || rw == WP_PISTOL) && p.weaponowned[2] { p.pendingweapon = WP_SHOTGUN; },
            AM_CELL => if (rw == WP_FIST || rw == WP_PISTOL) && p.weaponowned[5] { p.pendingweapon = WP_PLASMA; },
            _ => if rw == WP_FIST && p.weaponowned[4] { p.pendingweapon = WP_MISSILE; },
        }
        true
    }
    fn give_weapon(&mut self, pn: usize, w: i32, dropped: bool) -> bool {
        let ammo = WEAPONINFO[w as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[w as usize] { return false; }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[w as usize] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(pn, ammo, n);
            self.players[pn].pendingweapon = w;
            if pn == self.consoleplayer { self.start_sound(Origin::None, sfx_wpnup); }
            return false;
        }
        let gaveammo = ammo != AM_NOAMMO && self.give_ammo(pn, ammo, if dropped { 1 } else { 2 });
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
        if p.health >= 100 { return false; }
        p.health = (p.health + num).min(100);
        self.mobjs[p.mo].health = p.health;
        true
    }
    fn give_armor(&mut self, pn: usize, ty: i32) -> bool {
        let p = &mut self.players[pn];
        if p.armorpoints >= ty * 100 { return false; }
        p.armortype = ty;
        p.armorpoints = ty * 100;
        true
    }
    pub fn give_power(&mut self, pn: usize, pw: usize) -> bool {
        let t = match pw {
            PW_INVULNERABILITY => 30 * 35,
            PW_INVISIBILITY => {
                let mo = self.players[pn].mo;
                self.mobjs[mo].flags |= MF_SHADOW;
                60 * 35
            }
            PW_INFRARED => 120 * 35,
            PW_IRONFEET => 60 * 35,
            PW_STRENGTH => { self.give_body(pn, 100); 1 }
            _ => {
                if self.players[pn].powers[pw] != 0 { return false; }
                1
            }
        };
        self.players[pn].powers[pw] = t;
        true
    }

    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let sp = self.mobjs[special];
        let t = self.mobjs[toucher];
        let delta = sp.z - t.z;
        if delta > t.height || delta < -8 * FRACUNIT { return; }
        if t.health <= 0 { return; }
        let pn = t.player;
        let mut sound = sfx_itemup;
        let dropped = sp.flags & MF_DROPPED != 0;
        let mut msg = "";
        match sp.sprite {
            SPR_ARM1 => { if !self.give_armor(pn, 1) { return; } msg = "GOTARMOR" }
            SPR_ARM2 => { if !self.give_armor(pn, 2) { return; } msg = "GOTMEGA" }
            SPR_BON1 | SPR_SOUL => {
                let p = &mut self.players[pn];
                p.health = (p.health + if sp.sprite == SPR_BON1 { 1 } else { 100 }).min(200);
                self.mobjs[p.mo].health = p.health;
                if sp.sprite == SPR_BON1 { msg = "GOTHTHBONUS" } else { msg = "GOTSUPER"; sound = sfx_getpow }
            }
            SPR_BON2 => {
                let p = &mut self.players[pn];
                p.armorpoints = (p.armorpoints + 1).min(200);
                if p.armortype == 0 { p.armortype = 1; }
                msg = "GOTARMBONUS";
            }
            SPR_MEGA => {
                if self.gamemode != COMMERCIAL { return; }
                let p = &mut self.players[pn];
                p.health = 200;
                self.mobjs[p.mo].health = 200;
                self.give_armor(pn, 2);
                msg = "GOTMSPHERE";
                sound = sfx_getpow;
            }
            SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU => {
                let (c, s) = match sp.sprite {
                    SPR_BKEY => (0, "GOTBLUECARD"),
                    SPR_YKEY => (1, "GOTYELWCARD"),
                    SPR_RKEY => (2, "GOTREDCARD"),
                    SPR_BSKU => (3, "GOTBLUESKUL"),
                    SPR_YSKU => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                if !self.players[pn].cards[c] {
                    msg = s;
                    self.players[pn].bonuscount = BONUSADD;
                    self.players[pn].cards[c] = true;
                }
                if self.netgame {
                    if !msg.is_empty() { let m = self.s(msg); self.players[pn].message = Some(m); }
                    return;
                }
            }
            SPR_STIM => { if !self.give_body(pn, 10) { return; } msg = "GOTSTIM" }
            SPR_MEDI => {
                if !self.give_body(pn, 25) { return; }
                msg = if self.players[pn].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            SPR_PINV => { self.give_power(pn, PW_INVULNERABILITY); msg = "GOTINVUL"; sound = sfx_getpow }
            SPR_PSTR => {
                self.give_power(pn, PW_STRENGTH);
                msg = "GOTBERSERK";
                if self.players[pn].readyweapon != WP_FIST { self.players[pn].pendingweapon = WP_FIST; }
                sound = sfx_getpow;
            }
            SPR_PINS => { self.give_power(pn, PW_INVISIBILITY); msg = "GOTINVIS"; sound = sfx_getpow }
            SPR_SUIT => { self.give_power(pn, PW_IRONFEET); msg = "GOTSUIT"; sound = sfx_getpow }
            SPR_PMAP => { if !self.give_power(pn, PW_ALLMAP) { return; } msg = "GOTMAP"; sound = sfx_getpow }
            SPR_PVIS => { self.give_power(pn, PW_INFRARED); msg = "GOTVISOR"; sound = sfx_getpow }
            SPR_CLIP => { if !self.give_ammo(pn, AM_CLIP, if dropped { 0 } else { 1 }) { return; } msg = "GOTCLIP" }
            SPR_AMMO => { if !self.give_ammo(pn, AM_CLIP, 5) { return; } msg = "GOTCLIPBOX" }
            SPR_ROCK => { if !self.give_ammo(pn, AM_MISL, 1) { return; } msg = "GOTROCKET" }
            SPR_BROK => { if !self.give_ammo(pn, AM_MISL, 5) { return; } msg = "GOTROCKBOX" }
            SPR_CELL => { if !self.give_ammo(pn, AM_CELL, 1) { return; } msg = "GOTCELL" }
            SPR_CELP => { if !self.give_ammo(pn, AM_CELL, 5) { return; } msg = "GOTCELLBOX" }
            SPR_SHEL => { if !self.give_ammo(pn, AM_SHELL, 1) { return; } msg = "GOTSHELLS" }
            SPR_SBOX => { if !self.give_ammo(pn, AM_SHELL, 5) { return; } msg = "GOTSHELLBOX" }
            SPR_BPAK => {
                let p = &mut self.players[pn];
                if !p.backpack {
                    for m in p.maxammo.iter_mut() { *m *= 2; }
                    p.backpack = true;
                }
                for i in 0..4 { self.give_ammo(pn, i, 1); }
                msg = "GOTBACKPACK";
            }
            SPR_BFUG => { if !self.give_weapon(pn, WP_BFG, false) { return; } msg = "GOTBFG9000"; sound = sfx_wpnup }
            SPR_MGUN => { if !self.give_weapon(pn, WP_CHAINGUN, dropped) { return; } msg = "GOTCHAINGUN"; sound = sfx_wpnup }
            SPR_CSAW => { if !self.give_weapon(pn, WP_CHAINSAW, false) { return; } msg = "GOTCHAINSAW"; sound = sfx_wpnup }
            SPR_LAUN => { if !self.give_weapon(pn, WP_MISSILE, false) { return; } msg = "GOTLAUNCHER"; sound = sfx_wpnup }
            SPR_PLAS => { if !self.give_weapon(pn, WP_PLASMA, false) { return; } msg = "GOTPLASMA"; sound = sfx_wpnup }
            SPR_SHOT => { if !self.give_weapon(pn, WP_SHOTGUN, dropped) { return; } msg = "GOTSHOTGUN"; sound = sfx_wpnup }
            SPR_SGN2 => { if !self.give_weapon(pn, WP_SUPERSHOTGUN, dropped) { return; } msg = "GOTSHOTGUN2"; sound = sfx_wpnup }
            _ => panic!("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() { let m = self.s(msg); self.players[pn].message = Some(m); }
        if sp.flags & MF_COUNTITEM != 0 { self.players[pn].itemcount += 1; }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer { self.start_sound(Origin::None, sound); }
    }

    pub fn kill_mobj(&mut self, source: usize, target: usize) {
        if !cfg!(feature = "base-game") { self.mobjs[target].movecount = 0; } // override 17.2
        let ty = self.mobjs[target].ty;
        let m = &mut self.mobjs[target];
        m.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if ty != MT_SKULL { m.flags &= !MF_NOGRAVITY; }
        m.flags |= MF_CORPSE | MF_DROPOFF;
        m.height >>= 2;
        let m = *m;
        let srcpl = if source != NIL { self.mobjs[source].player } else { NIL };
        if srcpl != NIL {
            if m.flags & MF_COUNTKILL != 0 { self.players[srcpl].killcount += 1; }
            if m.player != NIL { self.players[srcpl].frags[m.player] += 1; }
        } else if !self.netgame && m.flags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if m.player != NIL {
            if source == NIL { self.players[m.player].frags[m.player] += 1; }
            self.mobjs[target].flags &= !MF_SOLID;
            self.players[m.player].playerstate = PST_DEAD;
            self.drop_weapon(m.player);
            if m.player == self.consoleplayer && self.automapactive { self.am_stop(); }
        }
        let info = *self.minfo(target);
        if m.health < -info.spawnhealth && info.xdeathstate != S_NULL {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        self.shorten_tics(target);
        if m.flags & MF_THRALL != 0 { return; } // override 17.5: no drop
        if self.gameversion == EXE_CHEX { return; }
        let item = match ty {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let m = self.mobjs[target];
        let mo = self.spawn_mobj(m.x, m.y, ONFLOORZ, item);
        self.mobjs[mo].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: usize, inflictor: usize, source: usize, mut damage: i32) {
        let t = self.mobjs[target];
        if t.flags & MF_SHOOTABLE == 0 || t.health <= 0 { return; }
        // Override 17.4: thralls cannot hurt players or other thralls.
        if source != NIL && self.is_thrall(source) && (t.player != NIL || t.flags & MF_THRALL != 0) { return; }
        if t.flags & MF_SKULLFLY != 0 {
            let m = &mut self.mobjs[target];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let info = *self.minfo(target);
        let pn = t.player;
        if pn != NIL && self.gameskill == 0 { damage >>= 1; }
        let srcpl = if source != NIL { self.mobjs[source].player } else { NIL };
        if inflictor != NIL && t.flags & MF_NOCLIP == 0 && (srcpl == NIL || self.players[srcpl].readyweapon != WP_CHAINSAW) {
            let inf = self.mobjs[inflictor];
            let mut ang = point_to_angle(inf.x, inf.y, t.x, t.y);
            let mut thrust = damage * (FRACUNIT >> 3) * 100 / info.mass;
            if damage < 40 && damage > t.health && t.z - inf.z > 64 * FRACUNIT && self.p_random() & 1 != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust *= 4;
            }
            let m = &mut self.mobjs[target];
            m.momx += fmul(thrust, fcos(ang));
            m.momy += fmul(thrust, fsin(ang));
        }
        if pn != NIL {
            if self.sectors[self.sector_of(target)].special == 11 && damage >= t.health { damage = t.health - 1; }
            let p = &mut self.players[pn];
            if damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) { return; }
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
        self.mobjs[target].health -= damage;
        if self.mobjs[target].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        if self.p_random() < info.painchance && self.mobjs[target].flags & MF_SKULLFLY == 0 {
            self.mobjs[target].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[target].reactiontime = 0;
        if (self.mobjs[target].threshold == 0 || t.ty == MT_VILE)
            && source != NIL
            && (source != target || self.gameversion < EXE_DOOM_1_5)
            && self.mobjs[source].ty != MT_VILE
            && !(self.is_thrall(target) && (srcpl != NIL || self.is_thrall(source)))
        {
            let m = &mut self.mobjs[target];
            m.target = source;
            m.threshold = 100;
            if m.state == info.spawnstate && info.seestate != S_NULL { self.set_mobj_state(target, info.seestate); }
        }
    }
}
