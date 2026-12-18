//! The player's tic (chapter 04 §9, with VARIANT §2.2 and §3).
#![allow(dead_code)]
use super::*;
use super::maputl::*;

const MAXBOB: i32 = 0x100000;
const ANG5: u32 = ANG90 / 18;

impl Game {
    pub fn player_think(&mut self, p: usize) {
        let mo = match self.players[p].mo { Some(m) => m, None => return };
        if self.players[p].cheats & CF_NOCLIP != 0 { self.mobjs[mo].flags |= MF_NOCLIP; } else { self.mobjs[mo].flags &= !MF_NOCLIP; }
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            // VARIANT §2.2: the chainsaw's pull
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = 0;
            c.sidemove = if self.players[p].backward { -100 } else { 100 };
            self.players[p].cmd.buttons &= !BT_JUMP;
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PST_DEAD {
            self.death_think(p);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        let mo = self.players[p].mo.unwrap();
        let sec = self.sector_of(mo);
        if self.lv.sectors[sec].special != 0 { self.player_in_special_sector(p); }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 { self.players[p].cmd.buttons = 0; }
        let buttons = self.players[p].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let pl = &self.players[p];
            let mut nw = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW as usize] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.mode == Mode::Commercial && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw as usize] && nw != pl.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.mode != Mode::Shareware {
                    self.players[p].pendingweapon = nw;
                }
            }
        }
        if buttons & BT_USE != 0 {
            if !self.players[p].usedown {
                self.use_lines(p);
                self.players[p].usedown = true;
            }
        } else {
            self.players[p].usedown = false;
        }
        self.move_psprites(p);
        let mo = self.players[p].mo.unwrap();
        let pl = &mut self.players[p];
        if pl.powers[PW_STRENGTH] != 0 { pl.powers[PW_STRENGTH] += 1; }
        if pl.powers[PW_INVULNERABILITY] != 0 { pl.powers[PW_INVULNERABILITY] -= 1; }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 { self.mobjs[mo].flags &= !MF_SHADOW; }
        }
        if pl.powers[PW_INFRARED] != 0 { pl.powers[PW_INFRARED] -= 1; }
        if pl.powers[PW_IRONFEET] != 0 { pl.powers[PW_IRONFEET] -= 1; }
        if pl.damagecount != 0 { pl.damagecount -= 1; }
        if pl.bonuscount != 0 { pl.bonuscount -= 1; }
        let iv = pl.powers[PW_INVULNERABILITY];
        let ir = pl.powers[PW_INFRARED];
        pl.fixedcolormap = if iv != 0 {
            if iv > 4 * 32 || iv & 8 != 0 { 32 } else { 0 }
        } else if ir != 0 {
            if ir > 4 * 32 || ir & 8 != 0 { 1 } else { 0 }
        } else { 0 };
    }

    /// VARIANT §2.2 (replaces chapter 04 §9.3).
    fn move_player(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let cmd = self.players[p].cmd;
        let side = cmd.sidemove as i32;
        if side > 0 { self.players[p].backward = false; }
        if side < 0 { self.players[p].backward = true; }
        if self.players[p].route.valid {
            let fa = self.facing_angle(p);
            self.mobjs[mo].angle = fa;
        }
        let m = &self.mobjs[mo];
        self.m.onground = m.z <= m.floorz;
        {
            let pl = &mut self.players[p];
            if self.m.onground {
                pl.rspeed = pl.rspeed.wrapping_add(side.wrapping_mul(2048)).clamp(-30 * FRACUNIT, 30 * FRACUNIT);
            } else {
                pl.rspeed = pl.rspeed.wrapping_add(side.wrapping_mul(512)).clamp(-16 * FRACUNIT, 16 * FRACUNIT);
            }
        }
        if side != 0 && self.mobjs[mo].state == super::mobj::S_PLAY {
            self.set_mobj_state(mo, super::mobj::S_PLAY_RUN1);
        }
        let pressed = cmd.buttons & BT_JUMP != 0 && cmd.buttons & BT_SPECIAL == 0;
        if pressed {
            if !self.players[p].jumpheld && self.m.onground {
                self.mobjs[mo].momz = 9 * FRACUNIT;
            }
            self.players[p].jumpheld = true;
        } else {
            self.players[p].jumpheld = false;
        }
    }

    pub fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (momx, momy, z, ceilingz) = { let m = &self.mobjs[mo]; (m.momx, m.momy, m.z, m.ceilingz) };
        let pl = &mut self.players[p];
        pl.bob = fmul(momx, momx).wrapping_add(fmul(momy, momy));
        pl.bob >>= 2;
        if pl.bob > MAXBOB { pl.bob = MAXBOB; }
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.m.onground {
            pl.viewz = z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = (409i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bob = fmul(pl.bob / 2, finesine(angle));
        if pl.playerstate == PST_LIVE {
            pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
            if pl.viewheight > VIEWHEIGHT {
                pl.viewheight = VIEWHEIGHT;
                pl.deltaviewheight = 0;
            }
            if pl.viewheight < VIEWHEIGHT / 2 {
                pl.viewheight = VIEWHEIGHT / 2;
                if pl.deltaviewheight <= 0 { pl.deltaviewheight = 1; }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight += FRACUNIT / 4;
                if pl.deltaviewheight == 0 { pl.deltaviewheight = 1; }
            }
        }
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bob);
        if pl.viewz > ceilingz - 4 * FRACUNIT { pl.viewz = ceilingz - 4 * FRACUNIT; }
    }

    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let mo = self.players[p].mo.unwrap();
        {
            let pl = &mut self.players[p];
            if pl.viewheight > 6 * FRACUNIT { pl.viewheight -= FRACUNIT; }
            if pl.viewheight < 6 * FRACUNIT { pl.viewheight = 6 * FRACUNIT; }
            pl.deltaviewheight = 0;
        }
        self.m.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(p);
        let att = self.players[p].attacker;
        match att {
            Some(a) if a != mo => {
                let (ax, ay) = (self.mobjs[a].x, self.mobjs[a].y);
                let m = &mut self.mobjs[mo];
                let angle = point_to_angle2(m.x, m.y, ax, ay);
                let delta = angle.wrapping_sub(m.angle);
                if delta < ANG5 || delta > 0u32.wrapping_sub(ANG5) {
                    m.angle = angle;
                    if self.players[p].damagecount != 0 { self.players[p].damagecount -= 1; }
                } else if delta < ANG180 {
                    m.angle = m.angle.wrapping_add(ANG5);
                } else {
                    m.angle = m.angle.wrapping_sub(ANG5);
                }
            }
            _ => { if self.players[p].damagecount != 0 { self.players[p].damagecount -= 1; } }
        }
        if self.players[p].cmd.buttons & BT_USE != 0 { self.players[p].playerstate = PST_REBORN; }
    }

    fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.sector_of(mo);
        if self.mobjs[mo].z != self.lv.sectors[sec].floorheight { return; }
        let lt = self.leveltime;
        match self.lv.sectors[sec].special {
            5 => if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 10); },
            7 => if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 5); },
            4 | 16 => {
                if self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p() < 5 {
                    if lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                }
            }
            9 => { self.players[p].secretcount += 1; self.lv.sectors[sec].special = 0; }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                if self.players[p].health <= 10 { self.exit_level(); }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {s}")),
        }
    }

    /// VARIANT §3: using replaces chapter 05 §10.
    fn use_lines(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let r = 64 * FRACUNIT;
        let b = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let mut best: Option<(i32, usize)> = None;
        for (i, l) in self.lv.lines.iter().enumerate() {
            if !super::spec::is_use_special(l.special) { continue; }
            if point_on_line_side(x, y, l) != 0 { continue; }
            if !box_touches_line(&b, l) { continue; }
            let mx = ((l.v1.x as i64 + l.v2.x as i64) >> 1) as i32;
            let my = ((l.v1.y as i64 + l.v2.y as i64) >> 1) as i32;
            let d = approx_distance(mx.wrapping_sub(x), my.wrapping_sub(y));
            if best.map(|(bd, _)| d < bd).unwrap_or(true) { best = Some((d, i)); }
        }
        if let Some((_, li)) = best {
            self.use_special_line(mo, li, 0);
        }
    }
}
