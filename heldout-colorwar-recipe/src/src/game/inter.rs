//! Items, damage, death (chapter 07 §4-§7) with the paint variant (surrender, covered).
use super::fixed::*;
use super::info::*;
use super::mobj::*;
use super::sound::Origin;
use super::*;

pub const BONUSADD: i32 = 6;
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

impl Game {
    pub fn is_monster_type(&self, ty: usize) -> bool {
        ty == mt::LOST_SOUL || self.mobjinfo[ty].flags & mf::COUNTS_AS_KILL != 0
    }

    fn give_ammo(&mut self, pn: usize, ammo: usize, num: i32) -> bool {
        if ammo == AM_NOAMMO || ammo > 3 {
            return false;
        }
        let p = &mut self.players[pn];
        if p.ammo[ammo] == p.maxammo[ammo] {
            return false;
        }
        let mut num = if num != 0 { num * CLIPAMMO[ammo] } else { CLIPAMMO[ammo] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 {
            num <<= 1;
        }
        let oldammo = p.ammo[ammo];
        p.ammo[ammo] += num;
        if p.ammo[ammo] > p.maxammo[ammo] {
            p.ammo[ammo] = p.maxammo[ammo];
        }
        if oldammo != 0 {
            return true;
        }
        match ammo {
            AM_CLIP => {
                if p.readyweapon == WP_FIST {
                    p.pendingweapon = if p.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL };
                }
            }
            AM_SHELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_SHOTGUN] {
                    p.pendingweapon = WP_SHOTGUN;
                }
            }
            AM_CELL => {
                if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_PLASMA] {
                    p.pendingweapon = WP_PLASMA;
                }
            }
            AM_MISL => {
                if p.readyweapon == WP_FIST && p.weaponowned[WP_MISSILE] {
                    p.pendingweapon = WP_MISSILE;
                }
            }
            _ => {}
        }
        true
    }

    /// Paint: fill the tank.
    pub fn give_paint(&mut self, pn: usize, amount: i32) -> bool {
        let p = &mut self.players[pn];
        if p.ammo[AM_CLIP] == p.maxammo[AM_CLIP] {
            return false;
        }
        p.ammo[AM_CLIP] = (p.ammo[AM_CLIP] + amount).min(p.maxammo[AM_CLIP]);
        true
    }

    fn give_weapon(&mut self, pn: usize, weapon: usize, dropped: bool) -> bool {
        let paint = self.variant_on;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[weapon] {
                return false;
            }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[weapon] = true;
            if paint {
                self.give_paint(pn, 40);
            } else {
                let a = self.weaponinfo[weapon].ammo;
                self.give_ammo(pn, a, if self.deathmatch != 0 { 5 } else { 2 });
            }
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer {
                self.start_sound(Origin::None, sfx::WPNUP);
            }
            return false;
        }
        let gaveammo = if paint {
            self.give_paint(pn, if dropped { 20 } else { 40 })
        } else if self.weaponinfo[weapon].ammo != AM_NOAMMO {
            let a = self.weaponinfo[weapon].ammo;
            self.give_ammo(pn, a, if dropped { 1 } else { 2 })
        } else {
            false
        };
        let p = &mut self.players[pn];
        let gaveweapon = if p.weaponowned[weapon] {
            false
        } else {
            p.weaponowned[weapon] = true;
            p.pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    pub fn give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= 100 {
            return false;
        }
        p.health = (p.health + num).min(100);
        let h = p.health;
        if let Some(mo) = p.mo {
            self.mobjs[mo as usize].health = h;
        }
        true
    }

    fn give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = armortype * 100;
        if p.armorpoints >= hits {
            return false;
        }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    fn give_card(&mut self, pn: usize, card: usize) {
        let p = &mut self.players[pn];
        if p.cards[card] {
            return;
        }
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    pub fn give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => {
                self.players[pn].powers[power] = INVULNTICS;
                true
            }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = INVISTICS;
                if let Some(mo) = self.players[pn].mo {
                    self.mobjs[mo as usize].flags |= mf::SHADOWED;
                }
                true
            }
            PW_INFRARED => {
                self.players[pn].powers[power] = INFRATICS;
                true
            }
            PW_IRONFEET => {
                self.players[pn].powers[power] = IRONTICS;
                true
            }
            PW_STRENGTH => {
                self.give_body(pn, 100);
                self.players[pn].powers[power] = 1;
                true
            }
            _ => {
                if self.players[pn].powers[power] != 0 {
                    return false;
                }
                self.players[pn].powers[power] = 1;
                true
            }
        }
    }

    /// Touching an item (§5).
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let (sz, sprite, sflags) = {
            let s = &self.mobjs[special as usize];
            (s.z, s.sprite, s.flags)
        };
        let t = &self.mobjs[toucher as usize];
        let delta = sz.wrapping_sub(t.z);
        if delta > t.height || delta < -8 * FRACUNIT {
            return;
        }
        let Some(pn) = t.player else { return };
        if t.health <= 0 {
            return;
        }
        let paint = self.variant_on;
        let dropped = sflags & mf::DROPPED != 0;
        let mut sound = sfx::ITEMUP;
        let msg: &str;
        macro_rules! refuse_if {
            ($c:expr) => {
                if $c {
                    return;
                }
            };
        }
        match sprite {
            spr::ARM1 => {
                refuse_if!(!self.give_armor(pn, 1));
                msg = "pickup green armor";
            }
            spr::ARM2 => {
                refuse_if!(!self.give_armor(pn, 2));
                msg = "pickup blue armor";
            }
            spr::BON1 => {
                let p = &mut self.players[pn];
                p.health = (p.health + 1).min(200);
                let h = p.health;
                self.mobjs[toucher as usize].health = h;
                msg = "pickup health bonus";
            }
            spr::BON2 => {
                let p = &mut self.players[pn];
                p.armorpoints = (p.armorpoints + 1).min(200);
                if p.armortype == 0 {
                    p.armortype = 1;
                }
                msg = "pickup armor bonus";
            }
            spr::SOUL => {
                let p = &mut self.players[pn];
                p.health = (p.health + 100).min(200);
                let h = p.health;
                self.mobjs[toucher as usize].health = h;
                msg = "pickup soulsphere";
                sound = sfx::GETPOW;
            }
            spr::MEGA => {
                refuse_if!(!self.commercial);
                self.players[pn].health = 200;
                self.mobjs[toucher as usize].health = 200;
                self.give_armor(pn, 2);
                msg = "pickup megasphere";
                sound = sfx::GETPOW;
            }
            spr::BKEY | spr::YKEY | spr::RKEY | spr::BSKU | spr::YSKU | spr::RSKU => {
                let (card, m) = match sprite {
                    spr::BKEY => (0, "pickup blue keycard"),
                    spr::YKEY => (1, "pickup yellow keycard"),
                    spr::RKEY => (2, "pickup red keycard"),
                    spr::BSKU => (3, "pickup blue skull key"),
                    spr::YSKU => (4, "pickup yellow skull key"),
                    _ => (5, "pickup red skull key"),
                };
                if !self.players[pn].cards[card] {
                    self.players[pn].message = Some(self.text(m));
                }
                self.give_card(pn, card);
                if self.netgame {
                    return;
                }
                return self.finish_pickup(pn, special, sflags, sound);
            }
            spr::STIM => {
                refuse_if!(!self.give_body(pn, 10));
                msg = "pickup stimpack";
            }
            spr::MEDI => {
                refuse_if!(!self.give_body(pn, 25));
                msg = if self.players[pn].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
            }
            spr::PINV => {
                refuse_if!(!self.give_power(pn, PW_INVULNERABILITY));
                msg = "pickup invulnerability";
                sound = sfx::GETPOW;
            }
            spr::PSTR => {
                refuse_if!(!self.give_power(pn, PW_STRENGTH));
                msg = "pickup berserk pack";
                if self.players[pn].readyweapon != WP_FIST {
                    self.players[pn].pendingweapon = WP_FIST;
                }
                sound = sfx::GETPOW;
            }
            spr::PINS => {
                refuse_if!(!self.give_power(pn, PW_INVISIBILITY));
                msg = "pickup partial invisibility";
                sound = sfx::GETPOW;
            }
            spr::SUIT => {
                refuse_if!(!self.give_power(pn, PW_IRONFEET));
                msg = "pickup radiation suit";
                sound = sfx::GETPOW;
            }
            spr::PMAP => {
                refuse_if!(!self.give_power(pn, PW_ALLMAP));
                msg = "pickup computer map";
                sound = sfx::GETPOW;
            }
            spr::PVIS => {
                refuse_if!(!self.give_power(pn, PW_INFRARED));
                msg = "pickup light visor";
                sound = sfx::GETPOW;
            }
            spr::CLIP | spr::AMMO | spr::ROCK | spr::BROK | spr::CELL | spr::CELP | spr::SHEL | spr::SBOX => {
                let (ammo, n, m, big) = match sprite {
                    spr::CLIP => (AM_CLIP, if dropped { 0 } else { 1 }, "pickup clip", false),
                    spr::AMMO => (AM_CLIP, 5, "pickup box of bullets", true),
                    spr::ROCK => (AM_MISL, 1, "pickup rocket", false),
                    spr::BROK => (AM_MISL, 5, "pickup box of rockets", true),
                    spr::CELL => (AM_CELL, 1, "pickup energy cell", false),
                    spr::CELP => (AM_CELL, 5, "pickup cell pack", true),
                    spr::SHEL => (AM_SHELL, 1, "pickup shells", false),
                    _ => (AM_SHELL, 5, "pickup box of shells", true),
                };
                if paint {
                    let amount = if big { 80 } else if dropped { 10 } else { 20 };
                    refuse_if!(!self.give_paint(pn, amount));
                } else {
                    refuse_if!(!self.give_ammo(pn, ammo, n));
                }
                msg = m;
            }
            spr::BPAK => {
                if !self.players[pn].backpack {
                    for i in 0..4 {
                        self.players[pn].maxammo[i] *= 2;
                    }
                    self.players[pn].backpack = true;
                }
                if paint {
                    let p = &mut self.players[pn];
                    p.ammo[AM_CLIP] = p.maxammo[AM_CLIP];
                } else {
                    for i in 0..4 {
                        self.give_ammo(pn, i, 1);
                    }
                }
                msg = "pickup backpack";
            }
            spr::BFUG => {
                if paint {
                    refuse_if!(self.gamemode == GameMode::Shareware);
                    refuse_if!(self.players[pn].storm >= 100);
                    self.pstat("bfg pickup");
                    self.players[pn].storm = 100;
                    self.players[pn].storm_points = 0;
                } else {
                    refuse_if!(!self.give_weapon(pn, WP_BFG, false));
                }
                msg = "pickup BFG";
                sound = sfx::WPNUP;
            }
            spr::MGUN | spr::CSAW | spr::LAUN | spr::PLAS | spr::SHOT | spr::SGN2 => {
                let (w, d, m) = match sprite {
                    spr::MGUN => (WP_CHAINGUN, dropped, "pickup chaingun"),
                    spr::CSAW => (WP_CHAINSAW, false, "pickup chainsaw"),
                    spr::LAUN => (WP_MISSILE, false, "pickup rocket launcher"),
                    spr::PLAS => (WP_PLASMA, false, "pickup plasma rifle"),
                    spr::SHOT => (WP_SHOTGUN, dropped, "pickup shotgun"),
                    _ => (WP_SUPERSHOTGUN, dropped, "pickup super shotgun"),
                };
                refuse_if!(!self.give_weapon(pn, w, d));
                msg = m;
                sound = sfx::WPNUP;
            }
            _ => fatal("P_SpecialThing: Unknown gettable thing"),
        }
        self.players[pn].message = Some(self.text(msg));
        self.finish_pickup(pn, special, sflags, sound);
    }

    fn finish_pickup(&mut self, pn: usize, special: MobjId, sflags: u32, sound: usize) {
        if sflags & mf::COUNTS_AS_ITEM != 0 {
            self.players[pn].itemcount += 1;
        }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer {
            self.start_sound(Origin::None, sound);
        }
    }

    /// Death (§7).
    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target as usize];
            t.flags &= !(mf::SHOOTABLE | mf::FLOATS | mf::CHARGING);
            if t.ty != mt::LOST_SOUL {
                t.flags &= !mf::NO_GRAVITY;
            }
            t.flags |= mf::CORPSE | mf::CROSSES_LEDGES;
            t.height >>= 2;
        }
        self.credit_kill(source, target);
        let tplayer = self.mobjs[target as usize].player;
        if let Some(tp) = tplayer {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target as usize].flags &= !mf::SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive {
                self.automapactive = false;
                self.events.push(GameEvent::AutomapClose);
            }
        }
        let t = &self.mobjs[target as usize];
        let info = self.mobjinfo[t.ty];
        if t.health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        let t = &mut self.mobjs[target as usize];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
        self.drop_item(target);
    }

    fn credit_kill(&mut self, source: Option<MobjId>, target: MobjId) {
        let tflags = self.mobjs[target as usize].flags;
        let tplayer = self.mobjs[target as usize].player;
        let sp = source.and_then(|s| self.mobjs[s as usize].player);
        if let Some(sp) = sp {
            if tflags & mf::COUNTS_AS_KILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = tplayer {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && tflags & mf::COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
    }

    fn drop_item(&mut self, target: MobjId) {
        let item = match self.mobjs[target as usize].ty {
            mt::SS_SOLDIER | mt::ZOMBIEMAN => mt::CLIP,
            mt::SHOTGUN_GUY => mt::SHOTGUN_PICKUP,
            mt::CHAINGUNNER => mt::CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (self.mobjs[target as usize].x, self.mobjs[target as usize].y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= mf::DROPPED;
    }

    /// Paint §4.1: a monster surrenders instead of dying.
    fn surrender(&mut self, source: Option<MobjId>, target: MobjId) {
        self.pstat("surrender");
        {
            let t = &mut self.mobjs[target as usize];
            t.health = 0;
            t.flags &= !(mf::SOLID | mf::SHOOTABLE | mf::FLOATS | mf::CHARGING | mf::NO_GRAVITY | mf::SHADOWED);
            t.flags |= mf::CROSSES_LEDGES | MF_SURRENDERED;
            t.momx = 0;
            t.momy = 0;
            t.target = None;
        }
        self.credit_kill(source, target);
        let ty = self.mobjs[target as usize].ty;
        let info = self.mobjinfo[ty];
        if info.painstate != 0 {
            let st = self.states[info.painstate];
            let t = &mut self.mobjs[target as usize];
            t.state = info.painstate;
            t.sprite = st.sprite as usize;
            t.frame = st.frame;
        }
        self.mobjs[target as usize].tics = -1;
        if info.painsound != 0 {
            self.start_sound(Origin::Mobj(target), info.painsound);
        }
        if let Some(s) = source {
            if let Some(sp) = self.mobjs[s as usize].player {
                let (x, y) = (self.mobjs[target as usize].x, self.mobjs[target as usize].y);
                let who = if self.paint.no_points { None } else { Some(sp) };
                self.splat(x, y, 64 * FRACUNIT, paint::YOURS, who);
            }
        }
        self.drop_item(target);
        if self.paint.boss_types.contains(&ty) {
            self.a_boss_death(target);
        }
        if ty == mt::COMMANDER_KEEN {
            self.a_keen_die(target);
        }
        self.paint.monster_change = true;
    }

    /// Dealing damage (§6).
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, mut damage: i32) {
        let paint = self.variant_on;
        if paint {
            if let Some(p) = self.mobjs[target as usize].player {
                if self.players[p].mo != Some(target) {
                    return; // extra bodies can't be hurt
                }
            }
        }
        {
            let t = &mut self.mobjs[target as usize];
            if t.flags & mf::SHOOTABLE == 0 {
                return;
            }
            if t.health <= 0 {
                return;
            }
            if t.flags & mf::CHARGING != 0 {
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
            }
        }
        let player = self.mobjs[target as usize].player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        let chainsaw_source = match source {
            Some(s) => match self.mobjs[s as usize].player {
                Some(sp) => self.players[sp].readyweapon == WP_CHAINSAW,
                None => false,
            },
            None => false,
        };
        if let Some(inf) = inflictor {
            if self.mobjs[target as usize].flags & mf::NO_CLIPPING == 0 && !chainsaw_source {
                let (ix, iy, iz) = (self.mobjs[inf as usize].x, self.mobjs[inf as usize].y, self.mobjs[inf as usize].z);
                let t = &self.mobjs[target as usize];
                let mut ang = point_to_angle2(ix, iy, t.x, t.y);
                let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / self.mobjinfo[t.ty].mass;
                if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let t = &mut self.mobjs[target as usize];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, cos_a(ang)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, sin_a(ang)));
            }
        }
        if let Some(pn) = player {
            let sec = self.mobjs[target as usize].sector(&self.level);
            if self.level.sectors[sec].special == 11 && damage >= self.mobjs[target as usize].health {
                damage = self.mobjs[target as usize].health - 1;
            }
            if paint && self.players[pn].protection != 0 {
                return;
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
            p.health -= damage;
            if p.health < 0 {
                p.health = 0;
            }
            p.attacker = source;
            p.damagecount += damage;
            if p.damagecount > 100 {
                p.damagecount = 100;
            }
            if paint && p.health == 0 && self.players[pn].mo == Some(target) {
                self.player_covered(pn, source);
                return;
            }
        }
        let t = &mut self.mobjs[target as usize];
        t.health -= damage;
        if t.health <= 0 {
            let ty = t.ty;
            if paint && self.is_monster_type(ty) {
                if inflictor.map(|i| self.mobjs[i as usize].ty) == Some(mt::BFG_SHOT) {
                    let old = self.paint.no_points;
                    self.paint.no_points = true;
                    self.surrender(source, target);
                    self.paint.no_points = old;
                    return;
                }
                self.surrender(source, target);
            } else {
                self.kill_mobj(source, target);
            }
            return;
        }
        let info = self.mobjinfo[self.mobjs[target as usize].ty];
        if self.p_random() < info.painchance && self.mobjs[target as usize].flags & mf::CHARGING == 0 {
            self.mobjs[target as usize].flags |= mf::JUST_HURT;
            self.set_mobj_state(target, info.painstate);
        }
        let t = &mut self.mobjs[target as usize];
        t.reactiontime = 0;
        if let Some(s) = source {
            let sty = self.mobjs[s as usize].ty;
            let t = &self.mobjs[target as usize];
            if (t.threshold == 0 || t.ty == mt::ARCH_VILE) && s != target && sty != mt::ARCH_VILE {
                let t = &mut self.mobjs[target as usize];
                t.target = Some(s);
                t.threshold = 100;
                if t.state == info.spawnstate && info.seestate != 0 {
                    self.set_mobj_state(target, info.seestate);
                }
            }
        }
    }

    /// Paint §6: the player is covered.
    fn player_covered(&mut self, pn: usize, source: Option<MobjId>) {
        self.pstat("covered");
        // frags as in §7 steps 2 and 3
        match source {
            Some(s) => {
                if let Some(sp) = self.mobjs[s as usize].player {
                    self.players[sp].frags[pn] += 1;
                }
            }
            None => self.players[pn].frags[pn] += 1,
        }
        let mo = self.players[pn].mo.unwrap();
        self.players[pn].protection = 105;
        let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        self.splat(x, y, 96 * FRACUNIT, paint::THEIRS, None);
        {
            let p = &mut self.players[pn];
            p.health = 100;
            p.ammo[AM_CLIP] = p.maxammo[AM_CLIP];
            p.covered_flash = 35;
        }
        {
            let m = &mut self.mobjs[mo as usize];
            m.health = 100;
            m.target = None;
        }
        // save results that outlive the rule
        let saved = (self.g.tmthing, self.g.tmflags, self.g.tmx, self.g.tmy, self.g.tmbbox, self.g.tmfloorz, self.g.tmceilingz, self.g.tmdropoffz, self.g.ceilingline, self.g.numspechit);
        let dest = self.covered_destination(pn, mo);
        let dx = (dest.x as i32) << FRACBITS;
        let dy = (dest.y as i32) << FRACBITS;
        let dang = ANG45.wrapping_mul((dest.angle as i32 / 45) as u32);
        let (oldx, oldy, oldz) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.z)
        };
        self.teleport_move(mo, dx, dy);
        {
            let fz = self.mobjs[mo as usize].floorz;
            self.mobjs[mo as usize].z = fz;
            let p = &mut self.players[pn];
            p.viewz = fz.wrapping_add(p.viewheight);
        }
        let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TELEPORT_FOG);
        self.start_sound(Origin::Mobj(fog), sfx::TELEPT);
        let nz = self.mobjs[mo as usize].z;
        let fog = self.spawn_mobj(dx.wrapping_add(20 * cos_a(dang)), dy.wrapping_add(20 * sin_a(dang)), nz, mt::TELEPORT_FOG);
        self.start_sound(Origin::Mobj(fog), sfx::TELEPT);
        {
            let m = &mut self.mobjs[mo as usize];
            m.reactiontime = 18;
            m.angle = dang;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        (self.g.tmthing, self.g.tmflags, self.g.tmx, self.g.tmy, self.g.tmbbox, self.g.tmfloorz, self.g.tmceilingz, self.g.tmdropoffz, self.g.ceilingline, self.g.numspechit) = saved;
        let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        self.splat(x, y, 64 * FRACUNIT, paint::YOURS, None);
        self.players[pn].covered += 1;
        self.paint.camera_reset = true;
    }

    fn covered_destination(&mut self, pn: usize, mo: MobjId) -> level::MapThing {
        if self.deathmatch != 0 && !self.deathmatchstarts.is_empty() {
            let n = self.deathmatchstarts.len() as i32;
            let mut last = self.deathmatchstarts[0];
            for _ in 0..20 {
                let i = self.p_random() % n;
                let s = self.deathmatchstarts[i as usize];
                last = s;
                let x = (s.x as i32) << FRACBITS;
                let y = (s.y as i32) << FRACBITS;
                if self.check_position(mo, x, y) {
                    return s;
                }
            }
            return last;
        }
        self.playerstarts[pn]
    }
}
