//! Items, damage and death (spec chapter 07 sections 4 to 7).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const AMMO_CLIP: usize = 0;
const AMMO_SHELL: usize = 1;
const AMMO_CELL: usize = 2;
const AMMO_MISL: usize = 3;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const NOAMMO: i32 = 5;

impl Game {
    /// `loads` 0 means half a load.
    fn give_ammo(&mut self, p: usize, a: usize, loads: i32) -> bool {
        let skill = self.skill;
        let pl = &mut self.players[p];
        if pl.ammo[a] == pl.maxammo[a] {
            return false;
        }
        let mut n = if loads != 0 { loads * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if skill == 0 || skill == 4 {
            n <<= 1;
        }
        let old = pl.ammo[a];
        pl.ammo[a] += n;
        if pl.ammo[a] > pl.maxammo[a] {
            pl.ammo[a] = pl.maxammo[a];
        }
        if old != 0 {
            return true;
        }
        let r = pl.readyweapon;
        match a {
            AMMO_CLIP if r == WP_FIST => pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL },
            AMMO_SHELL if (r == WP_FIST || r == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN] => pl.pendingweapon = WP_SHOTGUN,
            AMMO_CELL if (r == WP_FIST || r == WP_PISTOL) && pl.weaponowned[WP_PLASMA] => pl.pendingweapon = WP_PLASMA,
            AMMO_MISL if r == WP_FIST && pl.weaponowned[WP_MISSILE] => pl.pendingweapon = WP_MISSILE,
            _ => {}
        }
        true
    }

    /// Returns true if the item is used up.
    fn give_weapon(&mut self, p: usize, w: usize, dropped: bool) -> bool {
        let am = self.weapons[w].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[p].weaponowned[w] {
                return false;
            }
            self.players[p].bonuscount += 6;
            self.players[p].weaponowned[w] = true;
            if am != NOAMMO {
                self.give_ammo(p, am as usize, if self.deathmatch != 0 { 5 } else { 2 });
            }
            self.players[p].pendingweapon = w;
            if p == self.consoleplayer {
                self.sound_none(SFX_WPNUP);
            }
            return false;
        }
        let gave = am != NOAMMO && self.give_ammo(p, am as usize, if dropped { 1 } else { 2 });
        let new = !self.players[p].weaponowned[w];
        if new {
            self.players[p].weaponowned[w] = true;
            self.players[p].pendingweapon = w;
        }
        new || gave
    }

    fn give_body(&mut self, p: usize, n: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.health >= 100 {
            return false;
        }
        pl.health = (pl.health + n).min(100);
        let h = pl.health;
        let m = pl.mo.unwrap();
        self.mm(m).health = h;
        true
    }

    fn give_armor(&mut self, p: usize, class: i32) -> bool {
        let pl = &mut self.players[p];
        if pl.armorpoints >= class * 100 {
            return false;
        }
        pl.armortype = class;
        pl.armorpoints = class * 100;
        true
    }

    pub fn give_power(&mut self, p: usize, pw: usize) -> bool {
        match pw {
            PW_INVUL => self.players[p].powers[pw] = 30 * 35,
            PW_INVIS => {
                self.players[p].powers[pw] = 60 * 35;
                let m = self.players[p].mo.unwrap();
                self.mm(m).flags |= MF_SHADOWED;
            }
            PW_INFRARED => self.players[p].powers[pw] = 120 * 35,
            PW_IRONFEET => self.players[p].powers[pw] = 60 * 35,
            PW_STRENGTH => {
                self.give_body(p, 100);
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

    fn set_health(&mut self, p: usize, h: i32) {
        self.players[p].health = h;
        let m = self.players[p].mo.unwrap();
        self.mm(m).health = h;
    }

    pub fn touch_special(&mut self, special: Id, toucher: Id) {
        let (s, t) = (self.m(special), self.m(toucher));
        let d = s.z.wrapping_sub(t.z);
        if d > t.height || d < -8 * FRACUNIT || t.health <= 0 {
            return;
        }
        let p = match t.player {
            Some(p) => p,
            None => return,
        };
        let dropped = s.flags & MF_DROPPED != 0;
        let mut sound = SFX_ITEMUP;
        let mut gotmsg: Option<&str> = None;
        match s.sprite {
            SPR_ARM1 => {
                if !self.give_armor(p, 1) { return; }
                gotmsg = Some("pickup green armor");
            }
            SPR_ARM2 => {
                if !self.give_armor(p, 2) { return; }
                gotmsg = Some("pickup blue armor");
            }
            SPR_BON1 => {
                let h = (self.players[p].health + 1).min(200);
                self.set_health(p, h);
                gotmsg = Some("pickup health bonus");
            }
            SPR_BON2 => {
                let pl = &mut self.players[p];
                pl.armorpoints = (pl.armorpoints + 1).min(200);
                if pl.armortype == 0 {
                    pl.armortype = 1;
                }
                gotmsg = Some("pickup armor bonus");
            }
            SPR_SOUL => {
                let h = (self.players[p].health + 100).min(200);
                self.set_health(p, h);
                gotmsg = Some("pickup soulsphere");
                sound = SFX_GETPOW;
            }
            SPR_MEGA => {
                if !self.commercial() { return; }
                self.set_health(p, 200);
                self.give_armor(p, 2);
                gotmsg = Some("pickup megasphere");
                sound = SFX_GETPOW;
            }
            spr @ (SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU) => {
                let (k, t) = match spr {
                    SPR_BKEY => (0, "pickup blue keycard"),
                    SPR_YKEY => (1, "pickup yellow keycard"),
                    SPR_RKEY => (2, "pickup red keycard"),
                    SPR_BSKU => (3, "pickup blue skull key"),
                    SPR_YSKU => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !self.players[p].cards[k] {
                    self.msg(p, t);
                    self.players[p].bonuscount = 6;
                    self.players[p].cards[k] = true;
                }
                if self.netgame { return; }
            }
            SPR_STIM => {
                if !self.give_body(p, 10) { return; }
                gotmsg = Some("pickup stimpack");
            }
            SPR_MEDI => {
                if !self.give_body(p, 25) { return; }
                gotmsg = Some(if self.players[p].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" });
            }
            SPR_PINV => {
                if !self.give_power(p, PW_INVUL) { return; }
                gotmsg = Some("pickup invulnerability");
                sound = SFX_GETPOW;
            }
            SPR_PSTR => {
                if !self.give_power(p, PW_STRENGTH) { return; }
                gotmsg = Some("pickup berserk pack");
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = SFX_GETPOW;
            }
            SPR_PINS => {
                if !self.give_power(p, PW_INVIS) { return; }
                gotmsg = Some("pickup partial invisibility");
                sound = SFX_GETPOW;
            }
            SPR_SUIT => {
                if !self.give_power(p, PW_IRONFEET) { return; }
                gotmsg = Some("pickup radiation suit");
                sound = SFX_GETPOW;
            }
            SPR_PMAP => {
                if !self.give_power(p, PW_ALLMAP) { return; }
                gotmsg = Some("pickup computer map");
                sound = SFX_GETPOW;
            }
            SPR_PVIS => {
                if !self.give_power(p, PW_INFRARED) { return; }
                gotmsg = Some("pickup light visor");
                sound = SFX_GETPOW;
            }
            spr @ (SPR_CLIP | SPR_AMMO | SPR_ROCK | SPR_BROK | SPR_CELL | SPR_CELP | SPR_SHEL | SPR_SBOX) => {
                let (a, n, t) = match spr {
                    SPR_CLIP => (AMMO_CLIP, if dropped { 0 } else { 1 }, "pickup clip"),
                    SPR_AMMO => (AMMO_CLIP, 5, "pickup box of bullets"),
                    SPR_ROCK => (AMMO_MISL, 1, "pickup rocket"),
                    SPR_BROK => (AMMO_MISL, 5, "pickup box of rockets"),
                    SPR_CELL => (AMMO_CELL, 1, "pickup energy cell"),
                    SPR_CELP => (AMMO_CELL, 5, "pickup cell pack"),
                    SPR_SHEL => (AMMO_SHELL, 1, "pickup shells"),
                    _ => (AMMO_SHELL, 5, "pickup box of shells"),
                };
                if !self.give_ammo(p, a, n) { return; }
                gotmsg = Some(t);
            }
            SPR_BPAK => {
                let pl = &mut self.players[p];
                if !pl.backpack {
                    for m in pl.maxammo.iter_mut() {
                        *m *= 2;
                    }
                    pl.backpack = true;
                }
                for a in 0..4 {
                    self.give_ammo(p, a, 1);
                }
                gotmsg = Some("pickup backpack");
            }
            spr @ (SPR_BFUG | SPR_MGUN | SPR_CSAW | SPR_LAUN | SPR_PLAS | SPR_SHOT | SPR_SGN2) => {
                let (w, d, t) = match spr {
                    SPR_BFUG => (WP_BFG, false, "pickup BFG"),
                    SPR_MGUN => (WP_CHAINGUN, dropped, "pickup chaingun"),
                    SPR_CSAW => (WP_CHAINSAW, false, "pickup chainsaw"),
                    SPR_LAUN => (WP_MISSILE, false, "pickup rocket launcher"),
                    SPR_PLAS => (WP_PLASMA, false, "pickup plasma rifle"),
                    SPR_SHOT => (WP_SHOTGUN, dropped, "pickup shotgun"),
                    _ => (WP_SUPERSHOTGUN, dropped, "pickup super shotgun"),
                };
                if !self.give_weapon(p, w, d) { return; }
                gotmsg = Some(t);
                sound = SFX_WPNUP;
            }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if let Some(t) = gotmsg {
            self.msg(p, t);
        }
        if self.m(special).flags & MF_COUNTS_AS_ITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[p].bonuscount += 6;
        if p == self.consoleplayer {
            self.sound_none(sound);
        }
    }

    fn kill_mobj(&mut self, source: Option<Id>, target: Id) {
        let t = self.mm(target);
        t.flags &= !(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
        if t.typ != MT_LOST_SOUL {
            t.flags &= !MF_NO_GRAVITY;
        }
        t.flags |= MF_CORPSE | MF_CROSSES_LEDGES;
        t.height >>= 2;
        let (tflags, tplayer, typ) = (t.flags, t.player, t.typ);
        let counts = tflags & MF_COUNTS_AS_KILL != 0;
        match source.and_then(|s| self.m(s).player) {
            Some(sp) => {
                if counts {
                    self.players[sp].killcount += 1;
                }
                if let Some(tp) = tplayer {
                    self.players[sp].frags[tp] += 1;
                }
            }
            None => {
                if !self.netgame && counts {
                    self.players[0].killcount += 1;
                }
            }
        }
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mm(target).flags &= !MF_SOLID;
            self.players[tp].life = Life::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.am.active {
                self.am_stop();
            }
        }
        let i = self.infos[typ];
        if self.m(target).health < -i.spawnhealth && i.xdeathstate != 0 {
            self.set_state(target, i.xdeathstate);
        } else {
            self.set_state(target, i.deathstate);
        }
        self.shorten(target);
        let item = match typ {
            MT_SS_SOLDIER | MT_ZOMBIEMAN => MT_CLIP,
            MT_SHOTGUN_GUY => MT_SHOTGUN_PICKUP,
            MT_CHAINGUNNER => MT_CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (self.m(target).x, self.m(target).y);
        let d = self.spawn_mobj(x, y, crate::mobj::ONFLOOR, item);
        self.mm(d).flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: Id, inflictor: Option<Id>, source: Option<Id>, damage: i32) {
        let mut damage = damage;
        let t = self.mm(target);
        if t.flags & MF_SHOOTABLE == 0 || t.health <= 0 {
            return;
        }
        if t.flags & MF_CHARGING != 0 {
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let player = t.player;
        if player.is_some() && self.skill == 0 {
            damage >>= 1;
        }
        let i = *self.info(target);
        if let Some(inf) = inflictor {
            let saw = source.and_then(|s| self.m(s).player).is_some_and(|p| self.players[p].readyweapon == WP_CHAINSAW);
            if self.m(target).flags & MF_NO_CLIPPING == 0 && !saw {
                let (ix, iy, iz) = (self.m(inf).x, self.m(inf).y, self.m(inf).z);
                let t = self.m(target);
                let mut an = point_to_angle2(ix, iy, t.x, t.y);
                let mut th = damage.wrapping_mul(8192).wrapping_mul(100) / i.mass;
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && self.rnd() & 1 != 0 {
                    an = an.wrapping_add(ANG180);
                    th = th.wrapping_mul(4);
                }
                let t = self.mm(target);
                t.momx = t.momx.wrapping_add(fmul(th, cos_a(an)));
                t.momy = t.momy.wrapping_add(fmul(th, sin_a(an)));
            }
        }
        if let Some(p) = player {
            let t = self.m(target);
            if self.sectors[t.sector].special == 11 && damage >= t.health {
                damage = t.health - 1;
            }
            let pl = &mut self.players[p];
            if damage < 1000 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVUL] != 0) {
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
        let t = self.mm(target);
        t.health = t.health.wrapping_sub(damage);
        if t.health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        if self.rnd() < i.painchance && self.m(target).flags & MF_CHARGING == 0 {
            self.mm(target).flags |= MF_JUST_HURT;
            self.set_state(target, i.painstate);
        }
        self.mm(target).reactiontime = 0;
        let t = self.m(target);
        if t.threshold == 0 || t.typ == MT_ARCH_VILE {
            if let Some(s) = source {
                if s != target && self.m(s).typ != MT_ARCH_VILE {
                    let t = self.mm(target);
                    t.target = Some(s);
                    t.threshold = 100;
                    if t.state == i.spawnstate && i.seestate != 0 {
                        self.set_state(target, i.seestate);
                    }
                }
            }
        }
    }
}
