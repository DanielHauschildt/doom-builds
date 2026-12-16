//! Chapter 07 §4 to §7: getting things, damage and death.
use crate::math::*;
use crate::sound::Src;
use crate::tables::*;
use crate::weapon::AM_NONE;
use crate::*;

const LOAD: [i32; 4] = [10, 4, 20, 1];

impl Game {
    /// `loads` 0 means half a load.
    fn give_ammo(&mut self, i: usize, ammo: i32, loads: i32) -> bool {
        let dbl = self.skill == 0 || self.skill == 4;
        let Some(&load) = LOAD.get(ammo as usize) else { return false };
        let a = ammo as usize;
        let p = &mut self.players[i];
        if p.ammo[a] == p.maxammo[a] {
            return false;
        }
        let mut n = if loads != 0 { loads * load } else { load / 2 };
        if dbl {
            n <<= 1;
        }
        let old = p.ammo[a];
        p.ammo[a] = (old + n).min(p.maxammo[a]);
        if old != 0 {
            return true;
        }
        let w = p.weapon;
        match a {
            0 if w == 0 => p.pending = if p.owned[3] { 3 } else { 1 },
            1 if (w == 0 || w == 1) && p.owned[2] => p.pending = 2,
            2 if (w == 0 || w == 1) && p.owned[5] => p.pending = 5,
            3 if w == 0 && p.owned[4] => p.pending = 4,
            _ => {}
        }
        true
    }
    fn give_weapon(&mut self, i: usize, w: usize, dropped: bool) -> bool {
        let ammo = self.weapons[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[i].owned[w] {
                return false;
            }
            self.players[i].bonuscount += 6;
            self.players[i].owned[w] = true;
            let n = if self.deathmatch != 0 { 5 } else { 2 };
            self.give_ammo(i, ammo, n);
            self.players[i].pending = w as i32;
            if i == self.localplayer {
                self.sound(Src::None, SFX_WPNUP);
            }
            return false;
        }
        let got = ammo != AM_NONE && self.give_ammo(i, ammo, if dropped { 1 } else { 2 });
        let p = &mut self.players[i];
        let new = !p.owned[w];
        if new {
            p.owned[w] = true;
            p.pending = w as i32;
        }
        new || got
    }
    fn set_health(&mut self, i: usize, h: i32) {
        self.players[i].health = h;
        let m = self.players[i].mo;
        self.obj[m].health = h;
    }
    fn give_body(&mut self, i: usize, n: i32) -> bool {
        if self.players[i].health >= 100 {
            return false;
        }
        self.set_health(i, (self.players[i].health + n).min(100));
        true
    }
    fn give_armor(&mut self, i: usize, class: i32) -> bool {
        let p = &mut self.players[i];
        if p.armor >= class * 100 {
            return false;
        }
        p.armortype = class;
        p.armor = class * 100;
        true
    }
    pub fn give_power(&mut self, i: usize, w: usize) -> bool {
        let m = self.players[i].mo;
        let p = &mut self.players[i];
        match w {
            PW_INVULN => p.powers[w] = 1050,
            PW_INVIS => {
                p.powers[w] = 2100;
                self.obj[m].flags |= MF_SHADOWED;
            }
            PW_LIGHT => p.powers[w] = 4200,
            PW_SUIT => p.powers[w] = 2100,
            PW_STRENGTH => {
                self.give_body(i, 100);
                self.players[i].powers[w] = 1;
            }
            _ => {
                if p.powers[w] != 0 {
                    return false;
                }
                p.powers[w] = 1;
            }
        }
        true
    }
    /// §5.1
    pub fn touch_item(&mut self, item: Id, who: Id) {
        let (it, t) = (self.obj[item], self.obj[who]);
        let d = it.z.wrapping_sub(t.z);
        if d > t.height || d < -8 * U {
            return;
        }
        if t.health <= 0 || t.player < 0 {
            return;
        }
        let i = t.player as usize;
        let dropped = it.flags & MF_DROPPED != 0;
        let mut snd = SFX_ITEMUP;
        let pw = if self.version < Version::V15 { SFX_ITEMUP } else { SFX_GETPOW };
        let key = |g: &mut Game, k: usize, txt: &str| -> bool {
            if !g.players[i].keys[k] {
                g.say(i, txt);
                g.players[i].bonuscount = 6;
                g.players[i].keys[k] = true;
            }
            !g.netgame
        };
        let mut txt = "";
        let ok = match it.sprite {
            SPR_ARM1 => { txt = "pickup green armor"; self.give_armor(i, 1) }
            SPR_ARM2 => { txt = "pickup blue armor"; self.give_armor(i, 2) }
            SPR_BON1 => {
                txt = "pickup health bonus";
                self.set_health(i, (self.players[i].health + 1).min(200));
                true
            }
            SPR_BON2 => {
                txt = "pickup armor bonus";
                let p = &mut self.players[i];
                p.armor = (p.armor + 1).min(200);
                if p.armortype == 0 {
                    p.armortype = 1;
                }
                true
            }
            SPR_SOUL => {
                txt = "pickup soulsphere";
                snd = pw;
                self.set_health(i, (self.players[i].health + 100).min(200));
                true
            }
            SPR_MEGA => {
                txt = "pickup megasphere";
                snd = pw;
                if self.doom2() {
                    self.set_health(i, 200);
                    self.give_armor(i, 2);
                    true
                } else {
                    false
                }
            }
            SPR_BKEY => key(self, 0, "pickup blue keycard"),
            SPR_YKEY => key(self, 1, "pickup yellow keycard"),
            SPR_RKEY => key(self, 2, "pickup red keycard"),
            SPR_BSKU => key(self, 3, "pickup blue skull key"),
            SPR_YSKU => key(self, 4, "pickup yellow skull key"),
            SPR_RSKU => key(self, 5, "pickup red skull key"),
            SPR_STIM => { txt = "pickup stimpack"; self.give_body(i, 10) }
            SPR_MEDI => {
                let ok = self.give_body(i, 25);
                txt = if self.players[i].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
                ok
            }
            SPR_PINV => { txt = "pickup invulnerability"; snd = pw; self.give_power(i, PW_INVULN) }
            SPR_PSTR => {
                txt = "pickup berserk pack";
                snd = pw;
                self.give_power(i, PW_STRENGTH);
                if self.players[i].weapon != 0 {
                    self.players[i].pending = 0;
                }
                true
            }
            SPR_PINS => { txt = "pickup partial invisibility"; snd = pw; self.give_power(i, PW_INVIS) }
            SPR_SUIT => { txt = "pickup radiation suit"; snd = pw; self.give_power(i, PW_SUIT) }
            SPR_PMAP => { txt = "pickup computer map"; snd = pw; self.give_power(i, PW_MAP) }
            SPR_PVIS => { txt = "pickup light visor"; snd = pw; self.give_power(i, PW_LIGHT) }
            SPR_CLIP => { txt = "pickup clip"; self.give_ammo(i, 0, if dropped { 0 } else { 1 }) }
            SPR_AMMO => { txt = "pickup box of bullets"; self.give_ammo(i, 0, 5) }
            SPR_ROCK => { txt = "pickup rocket"; self.give_ammo(i, 3, 1) }
            SPR_BROK => { txt = "pickup box of rockets"; self.give_ammo(i, 3, 5) }
            SPR_CELL => { txt = "pickup energy cell"; self.give_ammo(i, 2, 1) }
            SPR_CELP => { txt = "pickup cell pack"; self.give_ammo(i, 2, 5) }
            SPR_SHEL => { txt = "pickup shells"; self.give_ammo(i, 1, 1) }
            SPR_SBOX => { txt = "pickup box of shells"; self.give_ammo(i, 1, 5) }
            SPR_BPAK => {
                txt = "pickup backpack";
                let p = &mut self.players[i];
                if !p.backpack {
                    for m in p.maxammo.iter_mut() {
                        *m *= 2;
                    }
                    p.backpack = true;
                }
                for a in 0..4 {
                    self.give_ammo(i, a, 1);
                }
                true
            }
            SPR_BFUG => { txt = "pickup BFG"; snd = SFX_WPNUP; self.give_weapon(i, 6, false) }
            SPR_MGUN => { txt = "pickup chaingun"; snd = SFX_WPNUP; self.give_weapon(i, 3, dropped) }
            SPR_CSAW => { txt = "pickup chainsaw"; snd = SFX_WPNUP; self.give_weapon(i, 7, false) }
            SPR_LAUN => { txt = "pickup rocket launcher"; snd = SFX_WPNUP; self.give_weapon(i, 4, false) }
            SPR_PLAS => { txt = "pickup plasma rifle"; snd = SFX_WPNUP; self.give_weapon(i, 5, false) }
            SPR_SHOT => { txt = "pickup shotgun"; snd = SFX_WPNUP; self.give_weapon(i, 2, dropped) }
            SPR_SGN2 => { txt = "pickup super shotgun"; snd = SFX_WPNUP; self.give_weapon(i, 8, dropped) }
            _ => fatal("a player touched an unknown item"),
        };
        if !ok {
            return;
        }
        if !txt.is_empty() {
            self.say(i, txt);
        }
        if it.flags & MF_COUNTS_AS_ITEM != 0 {
            self.players[i].items += 1;
        }
        self.remove(item);
        self.players[i].bonuscount += 6;
        if i == self.localplayer {
            self.sound(Src::None, snd);
        }
    }

    /// §6
    pub fn damage(&mut self, t: Id, cause: Id, attacker: Id, mut dmg: i32) {
        let o = self.obj[t];
        if o.flags & MF_SHOOTABLE == 0 || o.health <= 0 {
            return;
        }
        if o.flags & MF_CHARGING != 0 {
            let q = &mut self.obj[t];
            q.momx = 0;
            q.momy = 0;
            q.momz = 0;
        }
        if o.player >= 0 && self.skill == 0 {
            dmg >>= 1;
        }
        let inf = self.info[o.typ as usize];
        let saw = attacker != NIL && self.obj[attacker].player >= 0 && self.players[self.obj[attacker].player as usize].weapon == 7;
        if cause != NIL && o.flags & MF_NO_CLIPPING == 0 && !saw {
            let c = self.obj[cause];
            let mut an = point_to_angle(c.x, c.y, o.x, o.y);
            let mut th = idiv(dmg.wrapping_mul(8192).wrapping_mul(100), inf.mass);
            if dmg < 40 && dmg > o.health && o.z.wrapping_sub(c.z) > 64 * U && self.draw() & 1 != 0 {
                an = an.wrapping_add(ANG180);
                th = th.wrapping_mul(4);
            }
            let q = &mut self.obj[t];
            q.momx = q.momx.wrapping_add(fmul(th, cosine(an)));
            q.momy = q.momy.wrapping_add(fmul(th, sine(an)));
        }
        if o.player >= 0 {
            let p = &mut self.players[o.player as usize];
            if self.sectors[o.sector as usize].special == 11 && dmg >= o.health {
                dmg = o.health - 1;
            }
            if dmg < 1000 && (p.cheats & CF_GOD != 0 || p.powers[PW_INVULN] != 0) {
                return;
            }
            if p.armortype != 0 {
                let mut s = if p.armortype == 1 { dmg / 3 } else { dmg / 2 };
                if p.armor <= s {
                    s = p.armor;
                    p.armortype = 0;
                }
                p.armor -= s;
                dmg -= s;
            }
            p.health = (p.health - dmg).max(0);
            p.attacker = attacker;
            p.damagecount = (p.damagecount + dmg).min(100);
        }
        self.obj[t].health = self.obj[t].health.wrapping_sub(dmg);
        if self.obj[t].health <= 0 {
            self.kill(attacker, t);
            return;
        }
        if self.draw() < inf.painchance && self.obj[t].flags & MF_CHARGING == 0 {
            self.obj[t].flags |= MF_JUST_HURT;
            self.set_state(t, inf.pain);
        }
        self.obj[t].reaction = 0;
        let o = self.obj[t];
        if (o.threshold == 0 || o.typ == MT_ARCH_VILE)
            && attacker != NIL
            && (attacker != t || self.version < Version::V15)
            && self.obj[attacker].typ != MT_ARCH_VILE
        {
            self.obj[t].target = attacker;
            self.obj[t].threshold = 100;
            if o.state == inf.spawn && inf.see != 0 {
                self.set_state(t, inf.see);
            }
        }
    }
    /// §7
    fn kill(&mut self, attacker: Id, t: Id) {
        let q = &mut self.obj[t];
        q.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
        if q.typ != MT_LOST_SOUL {
            q.flags &= !MF_NO_GRAVITY;
        }
        q.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
        q.height >>= 2;
        let o = *q;
        let inf = self.info[o.typ as usize];
        let counts = o.flags & MF_COUNTS_AS_KILL != 0;
        let ap = if attacker != NIL { self.obj[attacker].player } else { -1 };
        if ap >= 0 {
            let p = &mut self.players[ap as usize];
            if counts {
                p.kills += 1;
            }
            if o.player >= 0 {
                p.frags[o.player as usize] += 1;
            }
        } else if !self.netgame && counts {
            self.players[0].kills += 1;
        }
        if o.player >= 0 {
            let i = o.player as usize;
            if attacker == NIL {
                self.players[i].frags[i] += 1;
            }
            self.obj[t].flags &= !MF_SOLID;
            self.players[i].life = 1;
            self.drop_weapon(i);
            if i == self.localplayer && self.am.active {
                self.am_stop();
            }
        }
        if self.obj[t].health < -inf.health && inf.xdeath != 0 {
            self.set_state(t, inf.xdeath);
        } else {
            self.set_state(t, inf.death);
        }
        self.smoke_shorten(t, 3);
        if self.version == Version::Chex {
            return;
        }
        let drop = match o.typ {
            MT_ZOMBIEMAN | MT_SS_SOLDIER => MT_CLIP,
            MT_SHOTGUN_GUY => MT_SHOTGUN_PICKUP,
            MT_CHAINGUNNER => MT_CHAINGUN_PICKUP,
            _ => return,
        };
        let o = self.obj[t];
        let m = self.spawn(o.x, o.y, crate::mobj::ONFLOOR, drop);
        self.obj[m].flags |= MF_DROPPED;
    }
}
