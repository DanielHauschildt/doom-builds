// Weapons, items, damage (spec 07) and the player's think (spec 04 §9)
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::tables::*;

const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const WEAPONTOP: Fixed = 32 * FRACUNIT;
const MELEERANGE: Fixed = 64 * FRACUNIT;
const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
const ANG5: u32 = ANG90 / 18;

impl Game {
    // ---------- psprites ----------
    pub fn set_psprite(&mut self, pn: usize, pos: usize, mut stnum: i32) {
        loop {
            if stnum == 0 {
                self.players[pn].psprites[pos].state = -1;
                break;
            }
            let st = self.states[stnum as usize];
            {
                let psp = &mut self.players[pn].psprites[pos];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.psprite_action(st.action, pn, pos);
                if self.players[pn].psprites[pos].state == -1 { break; }
            }
            let psp = &self.players[pn].psprites[pos];
            stnum = self.states[psp.state as usize].next;
            if psp.tics != 0 { break; }
        }
    }

    fn psprite_action(&mut self, a: Action, pn: usize, pos: usize) {
        use Action::*;
        match a {
            WeaponReady => self.a_weapon_ready(pn, pos),
            RaiseWeapon => self.a_raise(pn, pos),
            LowerWeapon => self.a_lower(pn, pos),
            Refire => self.a_refire_weapon(pn),
            CheckReload => { self.check_ammo(pn); }
            GunFlash => {
                let mo = self.players[pn].mo;
                self.set_mobj_state(mo, s::S_PLAYER_ATTACK_2);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
            }
            LightOff => self.players[pn].extralight = 0,
            Light1 => self.players[pn].extralight = 1,
            Light2 => self.players[pn].extralight = 2,
            Punch => self.a_punch(pn),
            Saw => self.a_saw(pn),
            FirePistol => {
                let mo = self.players[pn].mo;
                self.start_sound_mobj(mo, sfx::PISTOL);
                self.set_mobj_state(mo, s::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            FireShotgun => {
                let mo = self.players[pn].mo;
                self.start_sound_mobj(mo, sfx::SHOTGN);
                self.set_mobj_state(mo, s::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
                self.bullet_slope(mo);
                for _ in 0..7 { self.gun_shot(mo, false); }
            }
            FireSuperShotgun => {
                let mo = self.players[pn].mo;
                self.start_sound_mobj(mo, sfx::DSHTGN);
                self.set_mobj_state(mo, s::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 2);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let r1 = self.p_random(); let r2 = self.p_random();
                    let angle = self.mobjs[mo as usize].angle.wrapping_add(((r1 - r2) << 19) as u32);
                    let r1 = self.p_random(); let r2 = self.p_random();
                    let slope = self.bulletslope.wrapping_add((r1 - r2) << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            FireChaingun => {
                let mo = self.players[pn].mo;
                self.start_sound_mobj(mo, sfx::PISTOL);
                let ammo = self.weaponinfo[self.players[pn].readyweapon as usize].ammo;
                if ammo < 4 && self.players[pn].ammo[ammo as usize] == 0 { return; }
                self.set_mobj_state(mo, s::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                let off = self.players[pn].psprites[pos].state - s::S_CHAINGUN_FIRE_1;
                self.set_psprite(pn, 1, fs + off);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            OpenSuperShotgun => { let mo = self.players[pn].mo; self.start_sound_mobj(mo, sfx::DBOPN); }
            LoadSuperShotgun => { let mo = self.players[pn].mo; self.start_sound_mobj(mo, sfx::DBLOAD); }
            CloseSuperShotgun => {
                let mo = self.players[pn].mo;
                self.start_sound_mobj(mo, sfx::DBCLS);
                self.a_refire_weapon(pn);
            }
            FireRocket => {
                self.use_ammo(pn, 1);
                let mo = self.players[pn].mo;
                self.spawn_player_missile(mo, mt::MT_ROCKET);
            }
            FirePlasma => {
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(pn, 1, fs + r);
                let mo = self.players[pn].mo;
                self.spawn_player_missile(mo, mt::MT_PLASMA_SHOT);
            }
            BFGChargeSound => { let mo = self.players[pn].mo; self.start_sound_mobj(mo, sfx::BFG); }
            FireBFG => {
                self.use_ammo(pn, self.bfgcells);
                let mo = self.players[pn].mo;
                self.spawn_player_missile(mo, mt::MT_BFG_SHOT);
            }
            _ => {}
        }
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let ammo = self.weaponinfo[self.players[pn].readyweapon as usize].ammo;
        if (0..4).contains(&ammo) {
            self.players[pn].ammo[ammo as usize] -= n;
        }
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.psprites[0].state = -1;
        p.psprites[1].state = -1;
        p.pendingweapon = p.readyweapon;
        self.bring_up_weapon(pn);
    }

    fn bring_up_weapon(&mut self, pn: usize) {
        if self.players[pn].pendingweapon == WP_NOCHANGE {
            self.players[pn].pendingweapon = self.players[pn].readyweapon;
        }
        if self.players[pn].pendingweapon == WP_CHAINSAW {
            let mo = self.players[pn].mo;
            self.start_sound_mobj(mo, sfx::SAWUP);
        }
        let pw = self.players[pn].pendingweapon;
        let newstate = self.weaponinfo[pw as usize].upstate;
        self.players[pn].pendingweapon = WP_NOCHANGE;
        self.players[pn].psprites[0].sy = WEAPONBOTTOM;
        self.set_psprite(pn, 0, newstate);
    }

    fn check_ammo(&mut self, pn: usize) -> bool {
        let rw = self.players[pn].readyweapon;
        let ammo = self.weaponinfo[rw as usize].ammo;
        let count = if rw == WP_BFG { self.bfgcells } else if rw == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || (ammo < 4 && self.players[pn].ammo[ammo as usize] >= count) { return true; }
        let sw = self.shareware;
        let com = self.commercial;
        let p = &mut self.players[pn];
        p.pendingweapon = if p.weaponowned[WP_PLASMA as usize] && p.ammo[AM_CELL] != 0 && !sw { WP_PLASMA }
            else if p.weaponowned[WP_SUPERSHOTGUN as usize] && p.ammo[AM_SHELL] > 2 && com { WP_SUPERSHOTGUN }
            else if p.weaponowned[WP_CHAINGUN as usize] && p.ammo[AM_CLIP] != 0 { WP_CHAINGUN }
            else if p.weaponowned[WP_SHOTGUN as usize] && p.ammo[AM_SHELL] != 0 { WP_SHOTGUN }
            else if p.ammo[AM_CLIP] != 0 { WP_PISTOL }
            else if p.weaponowned[WP_CHAINSAW as usize] { WP_CHAINSAW }
            else if p.weaponowned[WP_MISSILE as usize] && p.ammo[AM_MISL] != 0 { WP_MISSILE }
            else if p.weaponowned[WP_BFG as usize] && p.ammo[AM_CELL] > 40 && !sw { WP_BFG }
            else { WP_FIST };
        let ds = self.weaponinfo[rw as usize].downstate;
        self.set_psprite(pn, 0, ds);
        false
    }

    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) { return; }
        let mo = self.players[pn].mo;
        self.set_mobj_state(mo, s::S_PLAYER_ATTACK_1);
        let st = self.weaponinfo[self.players[pn].readyweapon as usize].atkstate;
        self.set_psprite(pn, 0, st);
        let mo = self.players[pn].mo;
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, 0, ds);
    }

    fn a_weapon_ready(&mut self, pn: usize, pos: usize) {
        let mo = self.players[pn].mo;
        let mst = self.mobjs[mo as usize].state;
        if mst == s::S_PLAYER_ATTACK_1 || mst == s::S_PLAYER_ATTACK_2 {
            self.set_mobj_state(mo, s::S_PLAYER);
        }
        if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[pos].state == s::S_CHAINSAW_READY {
            self.start_sound_mobj(mo, sfx::SAWIDL);
        }
        if self.players[pn].pendingweapon != WP_NOCHANGE || self.players[pn].health == 0 {
            let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
            self.set_psprite(pn, 0, ds);
            return;
        }
        if self.players[pn].cmd.buttons & BT_ATTACK != 0 {
            let rw = self.players[pn].readyweapon;
            if !self.players[pn].attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
                self.players[pn].attackdown = true;
                self.fire_weapon(pn);
                return;
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let angle = ((128 * self.leveltime) as usize) & FINEMASK;
        let p = &mut self.players[pn];
        let bob = p.bob;
        p.psprites[pos].sx = FRACUNIT + fmul(bob, finecosine(angle));
        let angle = angle & (4096 - 1);
        p.psprites[pos].sy = WEAPONTOP + fmul(bob, finesine(angle));
    }

    fn a_refire_weapon(&mut self, pn: usize) {
        let p = &self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            self.players[pn].refire += 1;
            self.fire_weapon(pn);
        } else {
            self.players[pn].refire = 0;
            self.check_ammo(pn);
        }
    }

    fn a_lower(&mut self, pn: usize, pos: usize) {
        self.players[pn].psprites[pos].sy += 6 * FRACUNIT;
        if self.players[pn].psprites[pos].sy < WEAPONBOTTOM { return; }
        if self.players[pn].playerstate == PST_DEAD {
            self.players[pn].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[pn].health == 0 {
            self.set_psprite(pn, 0, 0);
            return;
        }
        self.players[pn].readyweapon = self.players[pn].pendingweapon;
        self.bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, pos: usize) {
        self.players[pn].psprites[pos].sy -= 6 * FRACUNIT;
        if self.players[pn].psprites[pos].sy > WEAPONTOP { return; }
        self.players[pn].psprites[pos].sy = WEAPONTOP;
        let rs = self.weaponinfo[self.players[pn].readyweapon as usize].readystate;
        self.set_psprite(pn, 0, rs);
    }

    fn a_punch(&mut self, pn: usize) {
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[pn].powers[PW_STRENGTH] != 0 { damage *= 10; }
        let mo = self.players[pn].mo;
        let r1 = self.p_random(); let r2 = self.p_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add(((r1 - r2) << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if self.linetarget != NIL {
            self.start_sound_mobj(mo, sfx::PUNCH);
            let lt = self.linetarget;
            let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
            let m = &mut self.mobjs[mo as usize];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let mo = self.players[pn].mo;
        let r1 = self.p_random(); let r2 = self.p_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add(((r1 - r2) << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        if self.linetarget == NIL {
            self.start_sound_mobj(mo, sfx::SAWFUL);
            return;
        }
        self.start_sound_mobj(mo, sfx::SAWHIT);
        let lt = self.linetarget;
        let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
        let m = &mut self.mobjs[mo as usize];
        let angle = point_to_angle2(m.x, m.y, lx, ly);
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if (d as i32) < -((ANG90 / 20) as i32) { m.angle = angle.wrapping_add(ANG90 / 21); }
            else { m.angle = m.angle.wrapping_sub(ANG90 / 20); }
        } else if d > ANG90 / 20 {
            m.angle = angle.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUSTATTACKED;
    }

    fn bullet_slope(&mut self, mo: u32) {
        let mut an = self.mobjs[mo as usize].angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: u32, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            let r1 = self.p_random(); let r2 = self.p_random();
            angle = angle.wrapping_add(((r1 - r2) << 18) as u32);
        }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    pub fn a_bfg_spray(&mut self, mo: u32) {
        let src = self.mobjs[mo as usize].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo as usize].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let lt = self.linetarget;
            if lt == NIL { continue; }
            let (x, y, z, h) = { let t = &self.mobjs[lt as usize]; (t.x, t.y, t.z, t.height) };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), mt::MT_BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 { damage += (self.p_random() & 7) + 1; }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            if psp.state != -1 && psp.tics != -1 {
                self.players[pn].psprites[i].tics -= 1;
                if self.players[pn].psprites[i].tics == 0 {
                    let next = self.states[psp.state as usize].next;
                    self.set_psprite(pn, i, next);
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[1].sx = p.psprites[0].sx;
        p.psprites[1].sy = p.psprites[0].sy;
    }

    // ---------- items ----------
    fn give_ammo(&mut self, pn: usize, ammo: i32, num: i32) -> bool {
        if ammo == AM_NOAMMO { return false; }
        if !(0..4).contains(&ammo) { crate::fatal(&format!("P_GiveAmmo: bad type {}", ammo)); }
        let a = ammo as usize;
        let p = &mut self.players[pn];
        if p.ammo[a] == p.maxammo[a] { return false; }
        let mut num = if num != 0 { num * CLIPAMMO[a] } else { CLIPAMMO[a] / 2 };
        if self.gameskill == 0 || self.gameskill == 4 { num <<= 1; }
        let oldammo = p.ammo[a];
        p.ammo[a] += num;
        if p.ammo[a] > p.maxammo[a] { p.ammo[a] = p.maxammo[a]; }
        if oldammo != 0 { return true; }
        match a {
            AM_CLIP => if p.readyweapon == WP_FIST {
                p.pendingweapon = if p.weaponowned[WP_CHAINGUN as usize] { WP_CHAINGUN } else { WP_PISTOL };
            },
            AM_SHELL => if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_SHOTGUN as usize] {
                p.pendingweapon = WP_SHOTGUN;
            },
            AM_CELL => if (p.readyweapon == WP_FIST || p.readyweapon == WP_PISTOL) && p.weaponowned[WP_PLASMA as usize] {
                p.pendingweapon = WP_PLASMA;
            },
            _ => if p.readyweapon == WP_FIST && p.weaponowned[WP_MISSILE as usize] {
                p.pendingweapon = WP_MISSILE;
            },
        }
        true
    }

    fn give_weapon(&mut self, pn: usize, weapon: i32, dropped: bool) -> bool {
        let ammo = self.weaponinfo[weapon as usize].ammo;
        if self.netgame && self.deathmatch != 2 && !dropped {
            if self.players[pn].weaponowned[weapon as usize] { return false; }
            self.players[pn].bonuscount += BONUSADD;
            self.players[pn].weaponowned[weapon as usize] = true;
            if self.deathmatch != 0 { self.give_ammo(pn, ammo, 5); } else { self.give_ammo(pn, ammo, 2); }
            self.players[pn].pendingweapon = weapon;
            if pn == self.consoleplayer { self.start_sound_global(sfx::WPNUP); }
            return false;
        }
        let gaveammo = if ammo != AM_NOAMMO {
            if dropped { self.give_ammo(pn, ammo, 1) } else { self.give_ammo(pn, ammo, 2) }
        } else { false };
        let gaveweapon = if self.players[pn].weaponowned[weapon as usize] { false } else {
            self.players[pn].weaponowned[weapon as usize] = true;
            self.players[pn].pendingweapon = weapon;
            true
        };
        gaveweapon || gaveammo
    }

    fn give_body(&mut self, pn: usize, num: i32) -> bool {
        let p = &mut self.players[pn];
        if p.health >= 100 { return false; }
        p.health += num;
        if p.health > 100 { p.health = 100; }
        let h = p.health;
        let mo = p.mo;
        self.mobjs[mo as usize].health = h;
        true
    }

    fn give_armor(&mut self, pn: usize, armortype: i32) -> bool {
        let p = &mut self.players[pn];
        let hits = armortype * 100;
        if p.armorpoints >= hits { return false; }
        p.armortype = armortype;
        p.armorpoints = hits;
        true
    }

    fn give_card(&mut self, pn: usize, card: usize) {
        let p = &mut self.players[pn];
        if p.cards[card] { return; }
        p.bonuscount = BONUSADD;
        p.cards[card] = true;
    }

    fn give_power(&mut self, pn: usize, power: usize) -> bool {
        match power {
            PW_INVULNERABILITY => { self.players[pn].powers[power] = 30 * 35; true }
            PW_INVISIBILITY => {
                self.players[pn].powers[power] = 60 * 35;
                let mo = self.players[pn].mo;
                self.mobjs[mo as usize].flags |= MF_SHADOW;
                true
            }
            PW_INFRARED => { self.players[pn].powers[power] = 120 * 35; true }
            PW_IRONFEET => { self.players[pn].powers[power] = 60 * 35; true }
            PW_STRENGTH => { self.give_body(pn, 100); self.players[pn].powers[power] = 1; true }
            _ => {
                if self.players[pn].powers[power] != 0 { return false; }
                self.players[pn].powers[power] = 1;
                true
            }
        }
    }

    fn set_message(&mut self, pn: usize, key: &str) {
        let t = self.text(key);
        self.players[pn].message = Some(t);
    }

    pub fn touch_special_thing(&mut self, special: u32, toucher: u32) {
        let (sz, sprite, sflags) = { let s = &self.mobjs[special as usize]; (s.z, s.sprite, s.flags) };
        let (tz, th, thealth, tplayer) = { let t = &self.mobjs[toucher as usize]; (t.z, t.height, t.health, t.player) };
        let delta = sz.wrapping_sub(tz);
        if delta > th || delta < -8 * FRACUNIT { return; }
        if thealth <= 0 { return; }
        if tplayer < 0 { return; }
        let pn = tplayer as usize;
        let mut sound = sfx::ITEMUP;
        let dropped = sflags & MF_DROPPED != 0;
        let name = SPRNAMES[sprite as usize];
        match name {
            "ARM1" => { if !self.give_armor(pn, 1) { return; } self.set_message(pn, "GOTARMOR"); }
            "ARM2" => { if !self.give_armor(pn, 2) { return; } self.set_message(pn, "GOTMEGA"); }
            "BON1" => {
                let p = &mut self.players[pn];
                p.health += 1;
                if p.health > self.maxhealth { p.health = self.maxhealth; }
                let (h, mo) = (p.health, p.mo);
                self.mobjs[mo as usize].health = h;
                self.set_message(pn, "GOTHTHBONUS");
            }
            "BON2" => {
                let p = &mut self.players[pn];
                p.armorpoints += 1;
                if p.armorpoints > self.maxarmor { p.armorpoints = self.maxarmor; }
                if p.armortype == 0 { p.armortype = 1; }
                self.set_message(pn, "GOTARMBONUS");
            }
            "SOUL" => {
                let p = &mut self.players[pn];
                p.health += self.soulsphere_health;
                if p.health > self.maxsoulsphere { p.health = self.maxsoulsphere; }
                let (h, mo) = (p.health, p.mo);
                self.mobjs[mo as usize].health = h;
                self.set_message(pn, "GOTSUPER");
                sound = sfx::GETPOW;
            }
            "MEGA" => {
                if !self.commercial { return; }
                let p = &mut self.players[pn];
                p.health = self.megasphere_health;
                let (h, mo) = (p.health, p.mo);
                self.mobjs[mo as usize].health = h;
                self.give_armor(pn, 2);
                self.set_message(pn, "GOTMSPHERE");
                sound = sfx::GETPOW;
            }
            "BKEY" | "YKEY" | "RKEY" | "BSKU" | "YSKU" | "RSKU" => {
                let (card, key) = match name {
                    "BKEY" => (0, "GOTBLUECARD"), "YKEY" => (1, "GOTYELWCARD"), "RKEY" => (2, "GOTREDCARD"),
                    "BSKU" => (3, "GOTBLUESKUL"), "YSKU" => (4, "GOTYELWSKUL"), _ => (5, "GOTREDSKULL"),
                };
                if !self.players[pn].cards[card] { self.set_message(pn, key); }
                self.give_card(pn, card);
                if self.netgame { return; }
            }
            "STIM" => { if !self.give_body(pn, 10) { return; } self.set_message(pn, "GOTSTIM"); }
            "MEDI" => {
                if !self.give_body(pn, 25) { return; }
                if self.players[pn].health < 25 { self.set_message(pn, "GOTMEDINEED"); } else { self.set_message(pn, "GOTMEDIKIT"); }
            }
            "PINV" => { if !self.give_power(pn, PW_INVULNERABILITY) { return; } self.set_message(pn, "GOTINVUL"); sound = sfx::GETPOW; }
            "PSTR" => {
                if !self.give_power(pn, PW_STRENGTH) { return; }
                self.set_message(pn, "GOTBERSERK");
                if self.players[pn].readyweapon != WP_FIST { self.players[pn].pendingweapon = WP_FIST; }
                sound = sfx::GETPOW;
            }
            "PINS" => { if !self.give_power(pn, PW_INVISIBILITY) { return; } self.set_message(pn, "GOTINVIS"); sound = sfx::GETPOW; }
            "SUIT" => { if !self.give_power(pn, PW_IRONFEET) { return; } self.set_message(pn, "GOTSUIT"); sound = sfx::GETPOW; }
            "PMAP" => { if !self.give_power(pn, PW_ALLMAP) { return; } self.set_message(pn, "GOTMAP"); sound = sfx::GETPOW; }
            "PVIS" => { if !self.give_power(pn, PW_INFRARED) { return; } self.set_message(pn, "GOTVISOR"); sound = sfx::GETPOW; }
            "CLIP" => {
                let ok = if dropped { self.give_ammo(pn, AM_CLIP as i32, 0) } else { self.give_ammo(pn, AM_CLIP as i32, 1) };
                if !ok { return; }
                self.set_message(pn, "GOTCLIP");
            }
            "AMMO" => { if !self.give_ammo(pn, AM_CLIP as i32, 5) { return; } self.set_message(pn, "GOTCLIPBOX"); }
            "ROCK" => { if !self.give_ammo(pn, AM_MISL as i32, 1) { return; } self.set_message(pn, "GOTROCKET"); }
            "BROK" => { if !self.give_ammo(pn, AM_MISL as i32, 5) { return; } self.set_message(pn, "GOTROCKBOX"); }
            "CELL" => { if !self.give_ammo(pn, AM_CELL as i32, 1) { return; } self.set_message(pn, "GOTCELL"); }
            "CELP" => { if !self.give_ammo(pn, AM_CELL as i32, 5) { return; } self.set_message(pn, "GOTCELLBOX"); }
            "SHEL" => { if !self.give_ammo(pn, AM_SHELL as i32, 1) { return; } self.set_message(pn, "GOTSHELLS"); }
            "SBOX" => { if !self.give_ammo(pn, AM_SHELL as i32, 5) { return; } self.set_message(pn, "GOTSHELLBOX"); }
            "BPAK" => {
                if !self.players[pn].backpack {
                    for i in 0..4 { self.players[pn].maxammo[i] *= 2; }
                    self.players[pn].backpack = true;
                }
                for i in 0..4 { self.give_ammo(pn, i, 1); }
                self.set_message(pn, "GOTBACKPACK");
            }
            "BFUG" => { if !self.give_weapon(pn, WP_BFG, false) { return; } self.set_message(pn, "GOTBFG9000"); sound = sfx::WPNUP; }
            "MGUN" => { if !self.give_weapon(pn, WP_CHAINGUN, dropped) { return; } self.set_message(pn, "GOTCHAINGUN"); sound = sfx::WPNUP; }
            "CSAW" => { if !self.give_weapon(pn, WP_CHAINSAW, false) { return; } self.set_message(pn, "GOTCHAINSAW"); sound = sfx::WPNUP; }
            "LAUN" => { if !self.give_weapon(pn, WP_MISSILE, false) { return; } self.set_message(pn, "GOTLAUNCHER"); sound = sfx::WPNUP; }
            "PLAS" => { if !self.give_weapon(pn, WP_PLASMA, false) { return; } self.set_message(pn, "GOTPLASMA"); sound = sfx::WPNUP; }
            "SHOT" => { if !self.give_weapon(pn, WP_SHOTGUN, dropped) { return; } self.set_message(pn, "GOTSHOTGUN"); sound = sfx::WPNUP; }
            "SGN2" => { if !self.give_weapon(pn, WP_SUPERSHOTGUN, dropped) { return; } self.set_message(pn, "GOTSHOTGUN2"); sound = sfx::WPNUP; }
            _ => crate::fatal("P_SpecialThing: Unknown gettable thing"),
        }
        if sflags & MF_COUNTITEM != 0 { self.players[pn].itemcount += 1; }
        self.remove_mobj(special);
        self.players[pn].bonuscount += BONUSADD;
        if pn == self.consoleplayer { self.start_sound_global(sound); }
    }

    // ---------- damage ----------
    pub fn kill_mobj(&mut self, source: u32, target: u32) {
        let ti = target as usize;
        {
            let t = &mut self.mobjs[ti];
            t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if t.typ != mt::MT_LOST_SOUL { t.flags &= !MF_NOGRAVITY; }
            t.flags |= MF_CORPSE | MF_DROPOFF;
            t.height >>= 2;
        }
        let tflags = self.mobjs[ti].flags;
        let tplayer = self.mobjs[ti].player;
        let splayer = if source != NIL { self.mobjs[source as usize].player } else { -1 };
        if splayer >= 0 {
            if tflags & MF_COUNTKILL != 0 { self.players[splayer as usize].killcount += 1; }
            if tplayer >= 0 { self.players[splayer as usize].frags[tplayer as usize] += 1; }
        } else if !self.netgame && tflags & MF_COUNTKILL != 0 {
            self.players[0].killcount += 1;
        }
        if tplayer >= 0 {
            let tp = tplayer as usize;
            if source == NIL { self.players[tp].frags[tp] += 1; }
            self.mobjs[ti].flags &= !MF_SOLID;
            self.players[tp].playerstate = PST_DEAD;
            self.drop_weapon(tp);
            if tp == self.consoleplayer && self.automapactive { self.automapactive = false; }
        }
        let info = self.mobjinfo[self.mobjs[ti].typ];
        if self.mobjs[ti].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.p_random() & 3;
        let t = &mut self.mobjs[ti];
        t.tics -= r;
        if t.tics < 1 { t.tics = 1; }
        let item = match t.typ {
            mt::MT_SS_SOLDIER | mt::MT_ZOMBIEMAN => mt::MT_CLIP,
            mt::MT_SHOTGUN_GUY => mt::MT_SHOTGUN_PICKUP,
            mt::MT_CHAINGUNNER => mt::MT_CHAINGUN_PICKUP,
            _ => return,
        };
        let (x, y) = (t.x, t.y);
        let mo = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.mobjs[mo as usize].flags |= MF_DROPPED;
    }

    pub fn damage_mobj(&mut self, target: u32, inflictor: u32, source: u32, mut damage: i32) {
        let ti = target as usize;
        if self.mobjs[ti].flags & MF_SHOOTABLE == 0 { return; }
        if self.mobjs[ti].health <= 0 { return; }
        if self.mobjs[ti].flags & MF_SKULLFLY != 0 {
            let t = &mut self.mobjs[ti];
            t.momx = 0; t.momy = 0; t.momz = 0;
        }
        let player = self.mobjs[ti].player;
        if player >= 0 && self.gameskill == 0 { damage >>= 1; }
        let chainsaw_src = source != NIL && {
            let sp = self.mobjs[source as usize].player;
            sp >= 0 && self.players[sp as usize].readyweapon == WP_CHAINSAW
        };
        if inflictor != NIL && self.mobjs[ti].flags & MF_NOCLIP == 0 && !chainsaw_src {
            let (ix, iy, iz) = { let i = &self.mobjs[inflictor as usize]; (i.x, i.y, i.z) };
            let t = &self.mobjs[ti];
            let mut ang = point_to_angle2(ix, iy, t.x, t.y);
            let mass = self.mobjinfo[t.typ].mass;
            let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
            if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let a = (ang >> ANGLETOFINESHIFT) as usize;
            let t = &mut self.mobjs[ti];
            t.momx = t.momx.wrapping_add(fmul(thrust, finecosine(a)));
            t.momy = t.momy.wrapping_add(fmul(thrust, finesine(a)));
        }
        if player >= 0 {
            let pn = player as usize;
            let sec = self.mobj_sector(target);
            if self.sectors[sec as usize].special == 11 && damage >= self.mobjs[ti].health {
                damage = self.mobjs[ti].health - 1;
            }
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
            p.health -= damage;
            if p.health < 0 { p.health = 0; }
            p.attacker = source;
            p.damagecount += damage;
            if p.damagecount > 100 { p.damagecount = 100; }
        }
        self.mobjs[ti].health -= damage;
        if self.mobjs[ti].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let info = self.mobjinfo[self.mobjs[ti].typ];
        if self.p_random() < info.painchance && self.mobjs[ti].flags & MF_SKULLFLY == 0 {
            self.mobjs[ti].flags |= MF_JUSTHIT;
            self.set_mobj_state(target, info.painstate);
        }
        self.mobjs[ti].reactiontime = 0;
        let t = &self.mobjs[ti];
        if (t.threshold == 0 || t.typ == mt::MT_ARCH_VILE) && source != NIL && source != target && self.mobjs[source as usize].typ != mt::MT_ARCH_VILE {
            let t = &mut self.mobjs[ti];
            t.target = source;
            t.threshold = 100;
            if t.state == info.spawnstate && info.seestate != 0 {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }

    // ---------- player think ----------
    pub fn player_think(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        let mi = mo as usize;
        if self.players[pn].cheats & CF_NOCLIP != 0 { self.mobjs[mi].flags |= MF_NOCLIP; } else { self.mobjs[mi].flags &= !MF_NOCLIP; }
        if self.mobjs[mi].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mi].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PST_DEAD {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mi].reactiontime != 0 {
            self.mobjs[mi].reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        let sec = self.mobj_sector(self.players[pn].mo);
        if self.sectors[sec as usize].special != 0 { self.player_in_special_sector(pn); }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 { self.players[pn].cmd.buttons = 0; }
        let buttons = self.players[pn].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let p = &mut self.players[pn];
            let mut nw = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.commercial && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw as usize] && nw != p.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || !self.shareware) {
                p.pendingweapon = nw;
            }
        }
        if buttons & BT_USE != 0 {
            if !self.players[pn].usedown {
                self.use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            self.players[pn].usedown = false;
        }
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 { p.powers[PW_STRENGTH] += 1; }
        if p.powers[PW_INVULNERABILITY] != 0 { p.powers[PW_INVULNERABILITY] -= 1; }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                let mo = p.mo;
                self.mobjs[mo as usize].flags &= !MF_SHADOW;
            }
        }
        let p = &mut self.players[pn];
        if p.powers[PW_INFRARED] != 0 { p.powers[PW_INFRARED] -= 1; }
        if p.powers[PW_IRONFEET] != 0 { p.powers[PW_IRONFEET] -= 1; }
        if p.damagecount != 0 { p.damagecount -= 1; }
        if p.bonuscount != 0 { p.bonuscount -= 1; }
        let inv = p.powers[PW_INVULNERABILITY];
        let inf = p.powers[PW_INFRARED];
        p.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 { 32 } else { 0 }
        } else if inf != 0 {
            if inf > 4 * 32 || inf & 8 != 0 { 1 } else { 0 }
        } else { 0 };
    }

    fn thrust(&mut self, mo: u32, angle: u32, mv: Fixed) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let m = &mut self.mobjs[mo as usize];
        m.momx = m.momx.wrapping_add(fmul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fmul(mv, finesine(a)));
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo;
        let mi = mo as usize;
        self.mobjs[mi].angle = self.mobjs[mi].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mobjs[mi].z <= self.mobjs[mi].floorz;
        let angle = self.mobjs[mi].angle;
        if cmd.forwardmove != 0 && self.onground { self.thrust(mo, angle, cmd.forwardmove as i32 * 2048); }
        if cmd.sidemove != 0 && self.onground { self.thrust(mo, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048); }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mi].state == s::S_PLAYER {
            self.set_mobj_state(mo, s::S_PLAYER_CHASE_1);
        }
    }

    fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        let (momx, momy, z, ceilingz) = { let m = &self.mobjs[mo as usize]; (m.momx, m.momy, m.z, m.ceilingz) };
        let leveltime = self.leveltime;
        let onground = self.onground;
        let p = &mut self.players[pn];
        p.bob = fmul(momx, momx).wrapping_add(fmul(momy, momy));
        p.bob >>= 2;
        if p.bob > 16 * FRACUNIT { p.bob = 16 * FRACUNIT; }
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((4096 / 10 * 1i32).wrapping_mul(leveltime) as usize) & FINEMASK;
        let bob = fmul(p.bob / 2, finesine(angle));
        if p.playerstate == PST_LIVE {
            p.viewheight = p.viewheight.wrapping_add(p.deltaviewheight);
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 { p.deltaviewheight = 1; }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 { p.deltaviewheight = 1; }
            }
        }
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bob);
        if p.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) { p.viewz = ceilingz.wrapping_sub(4 * FRACUNIT); }
    }

    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        {
            let p = &mut self.players[pn];
            if p.viewheight > 6 * FRACUNIT { p.viewheight -= FRACUNIT; }
            if p.viewheight < 6 * FRACUNIT { p.viewheight = 6 * FRACUNIT; }
            p.deltaviewheight = 0;
        }
        let mo = self.players[pn].mo;
        self.onground = self.mobjs[mo as usize].z <= self.mobjs[mo as usize].floorz;
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        if attacker != NIL && attacker != mo {
            let (ax, ay) = (self.mobjs[attacker as usize].x, self.mobjs[attacker as usize].y);
            let m = &mut self.mobjs[mo as usize];
            let angle = point_to_angle2(m.x, m.y, ax, ay);
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                m.angle = angle;
                if self.players[pn].damagecount != 0 { self.players[pn].damagecount -= 1; }
            } else if delta < ANG180 {
                m.angle = m.angle.wrapping_add(ANG5);
            } else {
                m.angle = m.angle.wrapping_sub(ANG5);
            }
        } else if self.players[pn].damagecount != 0 {
            self.players[pn].damagecount -= 1;
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 {
            self.players[pn].playerstate = PST_REBORN;
        }
    }
}
