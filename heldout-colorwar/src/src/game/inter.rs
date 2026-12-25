//! Items, damage, surrender and being covered (chapter 07 §4 to §7; §3.2, §4, §6 of the variant).
use super::*;
use sound::Org;

impl Game {
    /// Fills the tank. False if it was full.
    fn give_paint(&mut self, n: usize, amount: i32) -> bool {
        let p = &mut self.players[n];
        if p.ammo[0] >= p.maxammo[0] {
            return false;
        }
        p.ammo[0] = (p.ammo[0] + amount).min(p.maxammo[0]);
        true
    }

    fn give_weapon(&mut self, n: usize, w: usize, dropped: bool) -> bool {
        if w == WP_BFG {
            if self.players[n].storm >= 100 || self.edition == Edition::Shareware {
                return false;
            }
            self.players[n].storm = 100;
            return true;
        }
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[n].owned[w] {
                return false;
            }
            self.players[n].bonuscount += 6;
            self.players[n].owned[w] = true;
            self.give_paint(n, 40);
            self.players[n].pending = w;
            if n == self.consoleplayer {
                self.sound(Org::None, sfx::WPNUP);
            }
            return false;
        }
        let a = self.give_paint(n, if dropped { 20 } else { 40 });
        let new = !self.players[n].owned[w];
        if new {
            self.players[n].owned[w] = true;
            self.players[n].pending = w;
        }
        a || new
    }

    fn give_body(&mut self, n: usize, num: i32) -> bool {
        if self.players[n].health >= 100 {
            return false;
        }
        let h = (self.players[n].health + num).min(100);
        self.set_health(n, h);
        true
    }
    fn set_health(&mut self, n: usize, h: i32) {
        self.players[n].health = h;
        let m = self.players[n].mo;
        self.mo[m].health = h;
    }

    fn give_armor(&mut self, n: usize, class: i32) -> bool {
        let p = &mut self.players[n];
        if p.armorpoints >= class * 100 {
            return false;
        }
        p.armortype = class;
        p.armorpoints = class * 100;
        true
    }

    pub fn give_power(&mut self, n: usize, w: usize) -> bool {
        let t = match w {
            PW_INVULN => 30 * 35,
            PW_INVIS => {
                let m = self.players[n].mo;
                self.mo[m].flags |= MF_SHADOW;
                60 * 35
            }
            PW_VISOR => 120 * 35,
            PW_SUIT => 60 * 35,
            PW_STRENGTH => {
                self.give_body(n, 100);
                1
            }
            _ => {
                if self.players[n].powers[w] != 0 {
                    return false;
                }
                1
            }
        };
        self.players[n].powers[w] = t;
        true
    }

    pub fn touch_special(&mut self, special: usize, toucher: usize) {
        let s = &self.mo[special];
        let t = &self.mo[toucher];
        let delta = s.z - t.z;
        if delta > t.height || delta < -8 * FU || t.health <= 0 || t.player < 0 {
            return;
        }
        let n = t.player as usize;
        let dropped = s.flags & MF_DROPPED != 0;
        let mut snd = sfx::ITEMUP;
        let spr = tables::SPRITES[s.sprite as usize];
        let small = if dropped { 10 } else { 20 };
        let msg = match spr {
            "ARM1" => { if !self.give_armor(n, 1) { return } "green armor" }
            "ARM2" => { if !self.give_armor(n, 2) { return } "blue armor" }
            "BON1" => { let h = (self.players[n].health + 1).min(200); self.set_health(n, h); "health bonus" }
            "BON2" => {
                let p = &mut self.players[n];
                p.armorpoints = (p.armorpoints + 1).min(200);
                if p.armortype == 0 { p.armortype = 1 }
                "armor bonus"
            }
            "SOUL" => { let h = (self.players[n].health + 100).min(200); self.set_health(n, h); snd = sfx::GETPOW; "soulsphere" }
            "MEGA" => {
                if !self.doom2() { return }
                self.set_health(n, 200);
                self.give_armor(n, 2);
                snd = sfx::GETPOW;
                "megasphere"
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (k, t) = match spr {
                    "BKEY" => (0, "blue keycard"),
                    "YKEY" => (1, "yellow keycard"),
                    "RKEY" => (2, "red keycard"),
                    "BSKU" => (3, "blue skull key"),
                    "YSKU" => (4, "yellow skull key"),
                    _ => (5, "red skull key"),
                };
                if !self.players[n].cards[k] {
                    self.players[n].message = Some(self.text(&format!("pickup {t}")));
                    self.players[n].bonuscount = 6;
                    self.players[n].cards[k] = true;
                }
                if self.netgame { return }
                ""
            }
            "STIM" => { if !self.give_body(n, 10) { return } "stimpack" }
            "MEDI" => {
                if !self.give_body(n, 25) { return }
                if self.players[n].health < 25 { "medikit when badly hurt" } else { "medikit" }
            }
            "PINV" => { self.give_power(n, PW_INVULN); snd = sfx::GETPOW; "invulnerability" }
            "PSTR" => {
                self.give_power(n, PW_STRENGTH);
                if self.players[n].ready != WP_FIST { self.players[n].pending = WP_FIST }
                snd = sfx::GETPOW;
                "berserk pack"
            }
            "PINS" => { self.give_power(n, PW_INVIS); snd = sfx::GETPOW; "partial invisibility" }
            "SUIT" => { self.give_power(n, PW_SUIT); snd = sfx::GETPOW; "radiation suit" }
            "PMAP" => { if !self.give_power(n, PW_ALLMAP) { return } snd = sfx::GETPOW; "computer map" }
            "PVIS" => { self.give_power(n, PW_VISOR); snd = sfx::GETPOW; "light visor" }
            "CLIP" => { if !self.give_paint(n, small) { return } "clip" }
            "AMMO" => { if !self.give_paint(n, 80) { return } "box of bullets" }
            "ROCK" => { if !self.give_paint(n, small) { return } "rocket" }
            "BROK" => { if !self.give_paint(n, 80) { return } "box of rockets" }
            "CELL" => { if !self.give_paint(n, small) { return } "energy cell" }
            "CELP" => { if !self.give_paint(n, 80) { return } "cell pack" }
            "SHEL" => { if !self.give_paint(n, small) { return } "shells" }
            "SBOX" => { if !self.give_paint(n, 80) { return } "box of shells" }
            "BPAK" => {
                let p = &mut self.players[n];
                if !p.backpack {
                    for a in p.maxammo.iter_mut() { *a *= 2 }
                    p.backpack = true;
                }
                p.ammo[0] = p.maxammo[0];
                "backpack"
            }
            "BFUG" | "MGUN" | "CSAW" | "LAUN" | "PLAS" | "SHOT" | "SGN2" => {
                let (w, t, d) = match spr {
                    "BFUG" => (WP_BFG, "BFG", false),
                    "MGUN" => (WP_CHAINGUN, "chaingun", dropped),
                    "CSAW" => (WP_CHAINSAW, "chainsaw", false),
                    "LAUN" => (WP_MISSILE, "rocket launcher", false),
                    "PLAS" => (WP_PLASMA, "plasma rifle", false),
                    "SHOT" => (WP_SHOTGUN, "shotgun", dropped),
                    _ => (WP_SUPERSHOTGUN, "super shotgun", dropped),
                };
                if !self.give_weapon(n, w, d) { return }
                snd = sfx::WPNUP;
                t
            }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        };
        if !msg.is_empty() {
            self.players[n].message = Some(self.text(&format!("pickup {msg}")));
        }
        if self.mo[special].flags & MF_COUNTITEM != 0 {
            self.players[n].items += 1;
        }
        self.remove_mobj(special);
        self.players[n].bonuscount += 6;
        if n == self.consoleplayer {
            self.sound(Org::None, snd);
        }
    }

    // ---- damage (§6) ----

    /// Counts as a monster: everything that counts as a kill, and lost souls.
    #[inline]
    pub fn is_monster_type(&self, ty: usize) -> bool {
        ty == mt::LOST_SOUL || self.info[ty].flags & MF_COUNTKILL != 0
    }

    pub fn damage_mobj(&mut self, t: usize, inflictor: usize, source: usize, damage: i32) {
        let mut damage = damage;
        let o = &self.mo[t];
        if o.flags & MF_SHOOTABLE == 0 || o.health <= 0 {
            return;
        }
        let pl = o.player;
        if pl >= 0 && self.players[pl as usize].mo != t {
            return; // extra bodies can't be hurt
        }
        if o.flags & MF_SKULLFLY != 0 {
            let o = &mut self.mo[t];
            o.momx = 0;
            o.momy = 0;
            o.momz = 0;
        }
        if pl >= 0 && self.skill == 0 {
            damage >>= 1;
        }
        let chainsaw = source != NONE && self.mo[source].player >= 0 && self.players[self.mo[source].player as usize].ready == WP_CHAINSAW;
        if inflictor != NONE && self.mo[t].flags & MF_NOCLIP == 0 && !chainsaw {
            let (i, o) = (&self.mo[inflictor], &self.mo[t]);
            let mut an = angle_to(i.x, i.y, o.x, o.y);
            let mut thrust = damage.wrapping_mul(FU >> 3).wrapping_mul(100) / self.info[o.ty].mass;
            if damage < 40 && damage > o.health && o.z.wrapping_sub(i.z) > 64 * FU && self.rnd() & 1 != 0 {
                an = an.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let o = &mut self.mo[t];
            o.momx = o.momx.wrapping_add(fmul(thrust, cos(an)));
            o.momy = o.momy.wrapping_add(fmul(thrust, sin(an)));
        }
        if pl >= 0 {
            let n = pl as usize;
            if self.sectors[self.mo[t].sector].special == 11 && damage >= self.mo[t].health {
                damage = self.mo[t].health - 1;
            }
            let p = &mut self.players[n];
            if p.protect != 0 || (damage < 1000 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULN] != 0)) {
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
            if p.health == 0 {
                self.frag(n, source);
                self.cover_player(n);
                return;
            }
        }
        self.mo[t].health -= damage;
        if self.mo[t].health <= 0 {
            if self.is_monster_type(self.mo[t].ty) {
                self.surrender(t, inflictor, source);
            } else {
                self.kill_mobj(source, t);
            }
            return;
        }
        let ty = self.mo[t].ty;
        if self.rnd() < self.info[ty].painchance && self.mo[t].flags & MF_SKULLFLY == 0 {
            self.mo[t].flags |= MF_JUSTHIT;
            self.set_state(t, self.info[ty].pain as usize);
        }
        self.mo[t].reactiontime = 0;
        if (self.mo[t].threshold == 0 || ty == mt::ARCH_VILE) && source != NONE && source != t && self.mo[source].ty != mt::ARCH_VILE {
            self.mo[t].target = source;
            self.mo[t].threshold = 100;
            if self.mo[t].state == self.info[ty].spawn as usize && self.info[ty].see != 0 {
                self.set_state(t, self.info[ty].see as usize);
            }
        }
    }

    fn frag(&mut self, victim: usize, source: usize) {
        if source == NONE {
            self.players[victim].frags[victim] += 1;
        } else if self.mo[source].player >= 0 {
            let s = self.mo[source].player as usize;
            self.players[s].frags[victim] += 1;
        }
    }

    fn credit(&mut self, t: usize, source: usize) {
        if self.mo[t].flags & MF_COUNTKILL == 0 {
            return;
        }
        if source != NONE && self.mo[source].player >= 0 {
            let n = self.mo[source].player as usize;
            self.players[n].kills += 1;
        } else if !self.netgame {
            self.players[0].kills += 1;
        }
    }

    /// A monster with no health left surrenders instead of dying (§4.1 of the variant).
    fn surrender(&mut self, t: usize, inflictor: usize, source: usize) {
        let o = &mut self.mo[t];
        o.health = 0;
        o.flags &= !(MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY | MF_NOGRAVITY | MF_SHADOW);
        o.flags |= MF_DROPOFF;
        o.momx = 0;
        o.momy = 0;
        o.target = NONE;
        let ty = o.ty;
        self.credit(t, source);
        let s = self.info[ty].pain as usize;
        let d = self.pat.states[s];
        let o = &mut self.mo[t];
        o.state = s;
        o.tics = -1;
        o.sprite = d.sprite as i32;
        o.frame = d.frame;
        o.flags |= MF_SURRENDERED;
        let ps = self.info[ty].painsound;
        if ps != 0 {
            self.sound(Org::Mobj(t), ps as i32);
        }
        if source != NONE && self.mo[source].player >= 0 {
            let storm = self.paint.storm_ray || (inflictor != NONE && self.mo[inflictor].ty == mt::BFG_SHOT);
            let owner = if storm { -1 } else { self.mo[source].player };
            let (x, y) = (self.mo[t].x, self.mo[t].y);
            self.splat(x, y, 64, false, owner);
        }
        self.drop_item(t);
        if ty == mt::COMMANDER_KEEN {
            self.last_keen(t);
        } else {
            self.last_boss(t);
        }
    }

    fn drop_item(&mut self, t: usize) {
        let item = match self.mo[t].ty {
            mt::ZOMBIEMAN | mt::SS_SOLDIER => mt::CLIP,
            mt::SHOTGUN_GUY => mt::SHOTGUN_PICKUP,
            mt::CHAINGUNNER => mt::CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (self.mo[t].x, self.mo[t].y);
        let m = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mo[m].flags |= MF_DROPPED;
    }

    /// The death of everything that isn't a monster or a player, such as barrels.
    fn kill_mobj(&mut self, source: usize, t: usize) {
        let o = &mut self.mo[t];
        o.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY | MF_NOGRAVITY);
        o.flags |= MF_CORPSE | MF_DROPOFF;
        o.height >>= 2;
        let ty = o.ty;
        self.credit(t, source);
        let i = &self.info[ty];
        let s = if self.mo[t].health < -i.health && i.gib != 0 { i.gib } else { i.death };
        self.set_state(t, s as usize);
        self.shorten(t, 3);
        self.drop_item(t);
    }

    /// The player's health is 0: back to the start (§6 of the variant).
    fn cover_player(&mut self, n: usize) {
        let m = self.players[n].mo;
        self.players[n].protect = 105;
        let (x, y) = (self.mo[m].x, self.mo[m].y);
        self.splat(x, y, 96, true, -1);
        let p = &mut self.players[n];
        p.health = 100;
        p.ammo[0] = p.maxammo[0];
        self.mo[m].health = 100;
        self.mo[m].target = NONE;
        let saved = self.tm.clone();
        let mut start = self.playerstarts[n];
        if self.deathmatch != 0 && !self.dmstarts.is_empty() {
            for _ in 0..20 {
                let i = self.rnd() as usize % self.dmstarts.len();
                start = self.dmstarts[i];
                if self.check_position(m, (start[0] as i32) << 16, (start[1] as i32) << 16) {
                    break;
                }
            }
        }
        self.arrive(m, (start[0] as i32) << 16, (start[1] as i32) << 16, mobj::thing_angle(start[2]));
        self.tm = saved;
        let (x, y) = (self.mo[m].x, self.mo[m].y);
        self.splat(x, y, 64, false, -1);
        self.players[n].covered += 1;
        if n == self.consoleplayer {
            self.ev.covered += 1;
        }
    }
}
