//! Pickups, damage and death (spec/07 sections 3-6).
use crate::game::Game;
use crate::math::*;
use crate::mobj::*;
use crate::tables::*;
use crate::types::*;

const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    fn p_give_ammo(&mut self, pn: usize, ammo: usize, num: i32) -> bool {
        if ammo >= 4 {
            return false;
        }
        let dbl = self.gameskill == 0 || self.gameskill == 4;
        let p = &mut self.players[pn];
        if p.ammo[ammo] == p.maxammo[ammo] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if dbl {
            num <<= 1;
        }
        let old = p.ammo[ammo];
        p.ammo[ammo] = (old + num).min(p.maxammo[ammo]);
        if old != 0 {
            return true;
        }
        let r = p.readyweapon;
        match ammo {
            0 if r == WP_FIST => {
                p.pendingweapon = if p.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL };
            }
            1 if (r == WP_FIST || r == WP_PISTOL) && p.weaponowned[WP_SHOTGUN] => p.pendingweapon = WP_SHOTGUN,
            2 if (r == WP_FIST || r == WP_PISTOL) && p.weaponowned[WP_PLASMA] => p.pendingweapon = WP_PLASMA,
            3 if r == WP_FIST && p.weaponowned[WP_MISSILE] => p.pendingweapon = WP_MISSILE,
            _ => {}
        }
        true
    }

    fn p_give_weapon(&mut self, pn: usize, w: usize, dropped: bool) -> bool {
        let ammo = WEAPONINFO[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[w] {
                return false;
            }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[w] = true;
            self.p_give_ammo(pn, ammo, if self.deathmatch != 0 { 5 } else { 2 });
            self.players[pn].pendingweapon = w;
            if pn == self.consoleplayer {
                self.s_start(Origin::None, sfx_wpnup);
            }
            return false;
        }
        let gaveammo = ammo != 5 && self.p_give_ammo(pn, ammo, if dropped { 1 } else { 2 });
        let p = &mut self.players[pn];
        let gaveweapon = !p.weaponowned[w];
        if gaveweapon {
            p.weaponowned[w] = true;
            p.pendingweapon = w;
        }
        gaveweapon || gaveammo
    }

    fn p_give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= 100 {
            return false;
        }
        p.health = (p.health + num).min(100);
        self.mo[p.mo].health = p.health;
        true
    }

    fn p_give_armor(&mut self, pn: usize, t: i32) -> bool {
        let p = &mut self.players[pn];
        if p.armorpoints >= t * 100 {
            return false;
        }
        p.armortype = t;
        p.armorpoints = t * 100;
        true
    }

    pub fn p_give_power(&mut self, pn: usize, pw: usize) -> bool {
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
                self.p_give_body(pn, 100);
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

    pub fn p_touch_special_thing(&mut self, sp: usize, toucher: usize) {
        let delta = self.mo[sp].z - self.mo[toucher].z;
        if delta > self.mo[toucher].height || delta < -8 * FRACUNIT {
            return;
        }
        if self.mo[toucher].health <= 0 {
            return;
        }
        let pn = self.mo[toucher].player;
        if pn == NIL {
            panic!("P_TouchSpecialThing: toucher is not a player");
        }
        let dropped = self.mo[sp].flags & MF_DROPPED != 0;
        let powersound = if self.ver > Ver::V12 { sfx_getpow } else { sfx_itemup };
        let mut sound = sfx_itemup;
        let msg;
        macro_rules! need {
            ($e:expr) => {
                if !$e {
                    return;
                }
            };
        }
        match self.mo[sp].sprite {
            SPR_ARM1 => {
                need!(self.p_give_armor(pn, 1));
                msg = "GOTARMOR";
            }
            SPR_ARM2 => {
                need!(self.p_give_armor(pn, 2));
                msg = "GOTMEGA";
            }
            SPR_BON1 => {
                let p = &mut self.players[pn];
                p.health = (p.health + 1).min(200);
                self.mo[p.mo].health = p.health;
                msg = "GOTHTHBONUS";
            }
            SPR_BON2 => {
                let p = &mut self.players[pn];
                p.armorpoints = (p.armorpoints + 1).min(200);
                if p.armortype == 0 {
                    p.armortype = 1;
                }
                msg = "GOTARMBONUS";
            }
            SPR_SOUL => {
                let p = &mut self.players[pn];
                p.health = (p.health + 100).min(200);
                self.mo[p.mo].health = p.health;
                msg = "GOTSUPER";
                sound = powersound;
            }
            SPR_MEGA => {
                need!(self.mode == GameMode::Commercial);
                let p = &mut self.players[pn];
                p.health = 200;
                self.mo[p.mo].health = 200;
                self.p_give_armor(pn, 2);
                msg = "GOTMSPHERE";
                sound = powersound;
            }
            s @ (SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU) => {
                let (card, m) = match s {
                    SPR_BKEY => (0, "GOTBLUECARD"),
                    SPR_YKEY => (1, "GOTYELWCARD"),
                    SPR_RKEY => (2, "GOTREDCARD"),
                    SPR_BSKU => (3, "GOTBLUESKUL"),
                    SPR_YSKU => (4, "GOTYELWSKUL"),
                    _ => (5, "GOTREDSKULL"),
                };
                if !self.players[pn].cards[card] {
                    self.msg(pn, m);
                    self.players[pn].bonuscount = BONUSADD;
                    self.players[pn].cards[card] = true;
                }
                if self.netgame {
                    return;
                }
                msg = "";
            }
            SPR_STIM => {
                need!(self.p_give_body(pn, 10));
                msg = "GOTSTIM";
            }
            SPR_MEDI => {
                need!(self.p_give_body(pn, 25));
                msg = if self.players[pn].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" };
            }
            s @ (SPR_PINV | SPR_PSTR | SPR_PINS | SPR_SUIT | SPR_PMAP | SPR_PVIS) => {
                let (pw, m) = match s {
                    SPR_PINV => (PW_INVULNERABILITY, "GOTINVUL"),
                    SPR_PSTR => (PW_STRENGTH, "GOTBERSERK"),
                    SPR_PINS => (PW_INVISIBILITY, "GOTINVIS"),
                    SPR_SUIT => (PW_IRONFEET, "GOTSUIT"),
                    SPR_PMAP => (PW_ALLMAP, "GOTMAP"),
                    _ => (PW_INFRARED, "GOTVISOR"),
                };
                need!(self.p_give_power(pn, pw));
                if pw == PW_STRENGTH && self.players[pn].readyweapon != WP_FIST {
                    self.players[pn].pendingweapon = WP_FIST;
                }
                msg = m;
                sound = powersound;
            }
            SPR_CLIP => {
                need!(self.p_give_ammo(pn, 0, if dropped { 0 } else { 1 }));
                msg = "GOTCLIP";
            }
            SPR_AMMO => {
                need!(self.p_give_ammo(pn, 0, 5));
                msg = "GOTCLIPBOX";
            }
            SPR_ROCK => {
                need!(self.p_give_ammo(pn, 3, 1));
                msg = "GOTROCKET";
            }
            SPR_BROK => {
                need!(self.p_give_ammo(pn, 3, 5));
                msg = "GOTROCKBOX";
            }
            SPR_CELL => {
                need!(self.p_give_ammo(pn, 2, 1));
                msg = "GOTCELL";
            }
            SPR_CELP => {
                need!(self.p_give_ammo(pn, 2, 5));
                msg = "GOTCELLBOX";
            }
            SPR_SHEL => {
                need!(self.p_give_ammo(pn, 1, 1));
                msg = "GOTSHELLS";
            }
            SPR_SBOX => {
                need!(self.p_give_ammo(pn, 1, 5));
                msg = "GOTSHELLBOX";
            }
            SPR_BPAK => {
                let p = &mut self.players[pn];
                if !p.backpack {
                    for a in &mut p.maxammo {
                        *a *= 2;
                    }
                    p.backpack = true;
                }
                for i in 0..4 {
                    self.p_give_ammo(pn, i, 1);
                }
                msg = "GOTBACKPACK";
            }
            s @ (SPR_BFUG | SPR_MGUN | SPR_CSAW | SPR_LAUN | SPR_PLAS | SPR_SHOT | SPR_SGN2) => {
                let (w, d, m) = match s {
                    SPR_BFUG => (WP_BFG, false, "GOTBFG9000"),
                    SPR_MGUN => (WP_CHAINGUN, dropped, "GOTCHAINGUN"),
                    SPR_CSAW => (WP_CHAINSAW, false, "GOTCHAINSAW"),
                    SPR_LAUN => (WP_MISSILE, false, "GOTLAUNCHER"),
                    SPR_PLAS => (WP_PLASMA, false, "GOTPLASMA"),
                    SPR_SHOT => (WP_SHOTGUN, dropped, "GOTSHOTGUN"),
                    _ => (WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
                };
                need!(self.p_give_weapon(pn, w, d));
                msg = m;
                sound = sfx_wpnup;
            }
            _ => panic!("P_SpecialThing: Unknown gettable thing"),
        }
        if !msg.is_empty() {
            self.msg(pn, msg);
        }
        if self.mo[sp].flags & MF_COUNTITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.p_remove_mobj(sp);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.s_start(Origin::None, sound);
        }
    }

    fn p_kill_mobj(&mut self, source: usize, t: usize) {
        let info = self.mobjinfo[self.mo[t].typ];
        let mo = &mut self.mo[t];
        mo.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if mo.typ != MT_SKULL {
            mo.flags &= !MF_NOGRAVITY;
        }
        mo.flags |= MF_CORPSE | MF_DROPOFF;
        mo.height >>= 2;
        let tp = mo.player;
        let countkill = mo.flags & MF_COUNTKILL != 0;
        let sp = if source != NIL { self.mo[source].player } else { NIL };
        if sp != NIL {
            if countkill {
                self.players[sp].killcount += 1;
            }
            if tp != NIL {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && countkill {
            self.players[0].killcount += 1;
        }
        if tp != NIL {
            if source == NIL {
                self.players[tp].frags[tp] += 1;
            }
            self.mo[t].flags &= !MF_SOLID;
            self.players[tp].playerstate = PState::Dead;
            self.p_drop_weapon(tp);
            if tp == self.consoleplayer && self.am.active {
                self.am_stop();
            }
        }
        let gib = self.mo[t].health < -info.spawnhealth && info.xdeathstate != S_NULL;
        self.p_set_mobj_state(t, if gib { info.xdeathstate } else { info.deathstate });
        let r = self.p_random() & 3;
        let mo = &mut self.mo[t];
        mo.tics = (mo.tics - r).max(1);
        if self.ver == Ver::Chex {
            return;
        }
        let item = match mo.typ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (mo.x, mo.y);
        let n = self.p_spawn_mobj(x, y, ONFLOORZ, item);
        self.mo[n].flags |= MF_DROPPED;
    }

    pub fn p_damage_mobj(&mut self, t: usize, inflictor: usize, source: usize, damage: i32) {
        let mut damage = damage;
        let mo = &mut self.mo[t];
        if mo.flags & MF_SHOOTABLE == 0 || mo.health <= 0 {
            return;
        }
        if mo.flags & MF_SKULLFLY != 0 {
            mo.momx = 0;
            mo.momy = 0;
            mo.momz = 0;
        }
        let pn = mo.player;
        let flags = mo.flags;
        let info = self.mobjinfo[mo.typ];
        if pn != NIL && self.gameskill == 0 {
            damage >>= 1;
        }
        if inflictor != NIL && flags & MF_NOCLIP == 0 {
            let sp = if source != NIL { self.mo[source].player } else { NIL };
            if sp == NIL || self.players[sp].readyweapon != WP_CHAINSAW {
                let (ix, iy, iz) = (self.mo[inflictor].x, self.mo[inflictor].y, self.mo[inflictor].z);
                let mo = &self.mo[t];
                let mut ang = point_to_angle2(ix, iy, mo.x, mo.y);
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / info.mass;
                if damage < 40
                    && damage > mo.health
                    && mo.z - iz > 64 * FRACUNIT
                    && self.p_random() & 1 != 0
                {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let a = (ang >> 19) as usize;
                let mo = &mut self.mo[t];
                mo.momx += fixed_mul(thrust, finecosine(a));
                mo.momy += fixed_mul(thrust, finesine(a));
            }
        }
        if pn != NIL {
            if self.sectors[self.mo_sector(t)].special == 11 && damage >= self.mo[t].health {
                damage = self.mo[t].health - 1;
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
        self.mo[t].health -= damage;
        if self.mo[t].health <= 0 {
            self.p_kill_mobj(source, t);
            return;
        }
        if self.p_random() < info.painchance && self.mo[t].flags & MF_SKULLFLY == 0 {
            self.mo[t].flags |= MF_JUSTHIT;
            self.p_set_mobj_state(t, info.painstate);
        }
        self.mo[t].reactiontime = 0;
        if (self.mo[t].threshold == 0 || self.mo[t].typ == MT_VILE)
            && source != NIL
            && (source != t || self.ver < Ver::V15)
            && self.mo[source].typ != MT_VILE
        {
            let mo = &mut self.mo[t];
            mo.target = source;
            mo.threshold = 100;
            if mo.state == info.spawnstate && info.seestate != S_NULL {
                self.p_set_mobj_state(t, info.seestate);
            }
        }
    }
}
