//! Items, damage and death (spec 07 §3-6).
use crate::fatal;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    fn p_give_ammo(&mut self, p: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO {
            return false;
        }
        let dbl = self.gameskill == SK_BABY || self.gameskill == SK_NIGHTMARE;
        let pl = &mut self.players[p];
        if pl.ammo[ammo] == pl.maxammo[ammo] {
            return false;
        }
        let mut n = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if dbl {
            n <<= 1;
        }
        let old = pl.ammo[ammo];
        pl.ammo[ammo] = (old + n).min(pl.maxammo[ammo]);
        if old != 0 {
            return true;
        }
        let own = |w: i32| pl.weaponowned[w as usize];
        let r = pl.readyweapon;
        match ammo {
            AM_CLIP if r == WP_FIST => pl.pendingweapon = if own(WP_CHAINGUN) { WP_CHAINGUN } else { WP_PISTOL },
            AM_SHELL if (r == WP_FIST || r == WP_PISTOL) && own(WP_SHOTGUN) => pl.pendingweapon = WP_SHOTGUN,
            AM_CELL if (r == WP_FIST || r == WP_PISTOL) && own(WP_PLASMA) => pl.pendingweapon = WP_PLASMA,
            AM_MISL if r == WP_FIST && own(WP_MISSILE) => pl.pendingweapon = WP_MISSILE,
            _ => {}
        }
        true
    }

    fn p_give_weapon(&mut self, p: usize, w: i32, dropped: bool) -> bool {
        let ammo = WEAPONINFO[w as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            let pl = &mut self.players[p];
            if pl.weaponowned[w as usize] {
                return false;
            }
            pl.bonuscount += BONUSADD;
            pl.weaponowned[w as usize] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.p_give_ammo(p, ammo, n);
            self.players[p].pendingweapon = w;
            if p == self.consoleplayer {
                self.sound(Org::None, sfx_wpnup);
            }
            return false;
        }
        let gaveammo = ammo != AM_NOAMMO && self.p_give_ammo(p, ammo, if dropped { 1 } else { 2 });
        let pl = &mut self.players[p];
        let gaveweapon = !pl.weaponowned[w as usize];
        if gaveweapon {
            pl.weaponowned[w as usize] = true;
            pl.pendingweapon = w;
        }
        gaveweapon || gaveammo
    }

    fn p_give_body(&mut self, p: usize, num: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= 100 {
            return false;
        }
        pl.health = (pl.health + num).min(100);
        self.mo[pl.mo].health = pl.health;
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

    pub fn p_give_power(&mut self, p: usize, pw: usize) -> bool {
        let mo = self.players[p].mo;
        match pw {
            PW_INVULNERABILITY => self.players[p].powers[pw] = 30 * 35,
            PW_INVISIBILITY => {
                self.players[p].powers[pw] = 60 * 35;
                self.mo[mo].flags |= MF_SHADOW;
            }
            PW_INFRARED => self.players[p].powers[pw] = 120 * 35,
            PW_IRONFEET => self.players[p].powers[pw] = 60 * 35,
            PW_STRENGTH => {
                self.p_give_body(p, 100);
                self.players[p].powers[pw] = 1;
            }
            _ => {
                if self.players[p].powers[pw] != 0 {
                    return false;
                }
                self.players[p].powers[pw] = 1;
            }
        }
        true
    }

    pub fn p_touch_special_thing(&mut self, sp: usize, toucher: usize) {
        let (s, t) = (&self.mo[sp], &self.mo[toucher]);
        let delta = s.z - t.z;
        if delta > t.height || delta < -8 * FRACUNIT {
            return;
        }
        let p = t.player;
        if t.health <= 0 || p == NIL {
            return;
        }
        let dropped = s.flags & MF_DROPPED != 0;
        let mut snd = sfx_itemup;
        let set_health = |g: &mut Game, h: i32| {
            g.players[p].health = h;
            let m = g.players[p].mo;
            g.mo[m].health = h;
        };
        let card = |c: usize| c;
        macro_rules! key {
            ($c:expr, $msg:expr) => {{
                let c = card($c);
                if !self.players[p].cards[c] {
                    self.players[p].message = Some(self.text($msg));
                    self.players[p].bonuscount = BONUSADD;
                    self.players[p].cards[c] = true;
                }
                if self.netgame {
                    return;
                }
                ""
            }};
        }
        macro_rules! need {
            ($e:expr, $msg:expr) => {{
                if !$e {
                    return;
                }
                $msg
            }};
        }
        macro_rules! weapon {
            ($w:expr, $d:expr, $msg:expr) => {{
                if !self.p_give_weapon(p, $w, $d) {
                    return;
                }
                snd = sfx_wpnup;
                $msg
            }};
        }
        macro_rules! power {
            ($w:expr, $msg:expr) => {{
                if !self.p_give_power(p, $w) {
                    return;
                }
                snd = sfx_getpow;
                $msg
            }};
        }
        let msg = match s.sprite {
            SPR_ARM1 => need!(self.p_give_armor(p, 1), "GOTARMOR"),
            SPR_ARM2 => need!(self.p_give_armor(p, 2), "GOTMEGA"),
            SPR_BON1 => {
                let h = (self.players[p].health + 1).min(200);
                set_health(self, h);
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
                let h = (self.players[p].health + 100).min(200);
                set_health(self, h);
                snd = sfx_getpow;
                "GOTSUPER"
            }
            SPR_MEGA => {
                if !self.commercial() {
                    return;
                }
                set_health(self, 200);
                self.p_give_armor(p, 2);
                snd = sfx_getpow;
                "GOTMSPHERE"
            }
            SPR_BKEY => key!(0, "GOTBLUECARD"),
            SPR_YKEY => key!(1, "GOTYELWCARD"),
            SPR_RKEY => key!(2, "GOTREDCARD"),
            SPR_BSKU => key!(3, "GOTBLUESKUL"),
            SPR_YSKU => key!(4, "GOTYELWSKUL"),
            SPR_RSKU => key!(5, "GOTREDSKULL"),
            SPR_STIM => need!(self.p_give_body(p, 10), "GOTSTIM"),
            SPR_MEDI => need!(
                self.p_give_body(p, 25),
                if self.players[p].health < 25 { "GOTMEDINEED" } else { "GOTMEDIKIT" }
            ),
            SPR_PINV => power!(PW_INVULNERABILITY, "GOTINVUL"),
            SPR_PSTR => {
                let m = power!(PW_STRENGTH, "GOTBERSERK");
                let pl = &mut self.players[p];
                if pl.readyweapon != WP_FIST {
                    pl.pendingweapon = WP_FIST;
                }
                m
            }
            SPR_PINS => power!(PW_INVISIBILITY, "GOTINVIS"),
            SPR_SUIT => power!(PW_IRONFEET, "GOTSUIT"),
            SPR_PMAP => power!(PW_ALLMAP, "GOTMAP"),
            SPR_PVIS => power!(PW_INFRARED, "GOTVISOR"),
            SPR_CLIP => need!(self.p_give_ammo(p, AM_CLIP, if dropped { 0 } else { 1 }), "GOTCLIP"),
            SPR_AMMO => need!(self.p_give_ammo(p, AM_CLIP, 5), "GOTCLIPBOX"),
            SPR_ROCK => need!(self.p_give_ammo(p, AM_MISL, 1), "GOTROCKET"),
            SPR_BROK => need!(self.p_give_ammo(p, AM_MISL, 5), "GOTROCKBOX"),
            SPR_CELL => need!(self.p_give_ammo(p, AM_CELL, 1), "GOTCELL"),
            SPR_CELP => need!(self.p_give_ammo(p, AM_CELL, 5), "GOTCELLBOX"),
            SPR_SHEL => need!(self.p_give_ammo(p, AM_SHELL, 1), "GOTSHELLS"),
            SPR_SBOX => need!(self.p_give_ammo(p, AM_SHELL, 5), "GOTSHELLBOX"),
            SPR_BPAK => {
                let pl = &mut self.players[p];
                if !pl.backpack {
                    for a in pl.maxammo.iter_mut() {
                        *a *= 2;
                    }
                    pl.backpack = true;
                }
                for i in 0..4 {
                    self.p_give_ammo(p, i, 1);
                }
                "GOTBACKPACK"
            }
            SPR_BFUG => weapon!(WP_BFG, false, "GOTBFG9000"),
            SPR_MGUN => weapon!(WP_CHAINGUN, dropped, "GOTCHAINGUN"),
            SPR_CSAW => weapon!(WP_CHAINSAW, false, "GOTCHAINSAW"),
            SPR_LAUN => weapon!(WP_MISSILE, false, "GOTLAUNCHER"),
            SPR_PLAS => weapon!(WP_PLASMA, false, "GOTPLASMA"),
            SPR_SHOT => weapon!(WP_SHOTGUN, dropped, "GOTSHOTGUN"),
            SPR_SGN2 => weapon!(WP_SUPERSHOTGUN, dropped, "GOTSHOTGUN2"),
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        };
        if !msg.is_empty() {
            self.players[p].message = Some(self.text(msg));
        }
        if self.mo[sp].flags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.p_remove_mobj(sp);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer {
            self.sound(Org::None, snd);
        }
    }

    fn p_kill_mobj(&mut self, source: usize, target: usize) {
        let sp = if source != NIL { self.mo[source].player } else { NIL };
        let o = &mut self.mo[target];
        o.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if o.typ != MT_SKULL {
            o.flags &= !MF_NOGRAVITY;
        }
        o.flags |= MF_CORPSE | MF_DROPOFF;
        o.height >>= 2;
        let typ = o.typ;
        let count = o.flags & MF_COUNTKILL != 0;
        let tp = o.player;
        if sp != NIL {
            if count {
                self.players[sp].killcount += 1;
            }
            if tp != NIL {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && count {
            self.players[0].killcount += 1;
        }
        if tp != NIL {
            if source == NIL {
                self.players[tp].frags[tp] += 1;
            }
            self.mo[target].flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.p_drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.am_stop();
            }
        }
        let info = self.mobjinfo[typ];
        let s = if self.mo[target].health < -info.spawnhealth && info.xdeathstate != 0 {
            info.xdeathstate
        } else {
            info.deathstate
        };
        self.p_set_mobj_state(target, s);
        self.tics_minus(target, 3);
        let item = match typ {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return,
        };
        let (x, y) = (self.mo[target].x, self.mo[target].y);
        let m = self.p_spawn_mobj(x, y, i32::MIN, item);
        self.mo[m].flags |= MF_DROPPED;
    }

    pub fn p_damage_mobj(&mut self, target: usize, inflictor: usize, source: usize, damage: i32) {
        let mut damage = damage;
        let o = &mut self.mo[target];
        if o.flags & MF_SHOOTABLE == 0 || o.health <= 0 {
            return;
        }
        if o.flags & MF_SKULLFLY != 0 {
            o.momx = 0;
            o.momy = 0;
            o.momz = 0;
        }
        let p = o.player;
        let typ = o.typ;
        let info = self.mobjinfo[typ];
        if p != NIL && self.gameskill == SK_BABY {
            damage >>= 1;
        }
        if inflictor != NIL && self.mo[target].flags & MF_NOCLIP == 0 {
            let saw = source != NIL && {
                let sp = self.mo[source].player;
                sp != NIL && self.players[sp].readyweapon == WP_CHAINSAW
            };
            if !saw {
                let (ix, iy, iz) = (self.mo[inflictor].x, self.mo[inflictor].y, self.mo[inflictor].z);
                let (tx, ty, tz, th) = {
                    let o = &self.mo[target];
                    (o.x, o.y, o.z, o.health)
                };
                let mut ang = point_to_angle2(ix, iy, tx, ty);
                let mut thrust = damage * (FRACUNIT >> 3) * 100 / info.mass;
                if damage < 40 && damage > th && tz - iz > 64 * FRACUNIT && self.p_random() & 1 != 0 {
                    ang += ANG180;
                    thrust *= 4;
                }
                let ang = ang >> 19;
                let o = &mut self.mo[target];
                o.momx += fmul(thrust, finecosine(ang));
                o.momy += fmul(thrust, finesine(ang));
            }
        }
        if p != NIL {
            let o = &self.mo[target];
            if self.sectors[self.subsectors[o.subsector].sector].special == 11 && damage >= o.health {
                damage = o.health - 1;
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
        let o = &mut self.mo[target];
        o.health -= damage;
        if o.health <= 0 {
            self.p_kill_mobj(source, target);
            return;
        }
        if self.p_random() < info.painchance && self.mo[target].flags & MF_SKULLFLY == 0 {
            self.mo[target].flags |= MF_JUSTHIT;
            self.p_set_mobj_state(target, info.painstate);
        }
        self.mo[target].reactiontime = 0;
        if (self.mo[target].threshold == 0 || typ == MT_VILE)
            && source != NIL
            && source != target
            && self.mo[source].typ != MT_VILE
        {
            let o = &mut self.mo[target];
            o.target = source;
            o.threshold = 100;
            if o.state == info.spawnstate && info.seestate != 0 {
                self.p_set_mobj_state(target, info.seestate);
            }
        }
    }
}
