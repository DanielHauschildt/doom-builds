//! A player's tic (04 §9).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

const MAXBOB: i32 = 16 * FRACUNIT;
const ANG5: u32 = ANG90 / 18;

impl Game {
    fn thrust(&mut self, mo: usize, angle: Angle, mv: Fixed) {
        let a = fine(angle);
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceil) = { let m = &self.mobjs[mo]; (m.momx, m.momy, m.z, m.ceilingz) };
        let p = &mut self.players[pn];
        p.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        p.bob >>= 2;
        if p.bob > MAXBOB { p.bob = MAXBOB; }
        if p.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(self.leveltime) & FINEMASK as i32) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
        if p.playerstate == PST_LIVE {
            p.viewheight += p.deltaviewheight;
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
        if p.viewz > ceil.wrapping_sub(4 * FRACUNIT) { p.viewz = ceil.wrapping_sub(4 * FRACUNIT); }
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        if cmd.forwardmove != 0 && self.onground {
            let a = self.mobjs[mo].angle;
            self.thrust(mo, a, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            let a = self.mobjs[mo].angle.wrapping_sub(ANG90);
            self.thrust(mo, a, cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAYER {
            self.set_mobj_state(mo, S_PLAYER_CHASE_1);
        }
    }

    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.viewheight > 6 * FRACUNIT { p.viewheight -= FRACUNIT; }
        if p.viewheight < 6 * FRACUNIT { p.viewheight = 6 * FRACUNIT; }
        p.deltaviewheight = 0;
        let mo = p.mo.unwrap();
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(pn);
        let att = self.players[pn].attacker;
        match att {
            Some(a) if a != mo => {
                let (ax, ay) = (self.mobjs[a].x, self.mobjs[a].y);
                let m = &mut self.mobjs[mo];
                let angle = point_to_angle2(m.x, m.y, ax, ay);
                let delta = angle.wrapping_sub(m.angle);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    m.angle = angle;
                    let p = &mut self.players[pn];
                    if p.damagecount != 0 { p.damagecount -= 1; }
                } else if delta < ANG180 {
                    m.angle = m.angle.wrapping_add(ANG5);
                } else {
                    m.angle = m.angle.wrapping_sub(ANG5);
                }
            }
            _ => {
                let p = &mut self.players[pn];
                if p.damagecount != 0 { p.damagecount -= 1; }
            }
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 {
            self.players[pn].playerstate = PST_REBORN;
        }
    }

    pub fn player_think(&mut self, pn: usize) {
        let mo = match self.players[pn].mo { Some(m) => m, None => return };
        if self.players[pn].cheats & CF_NOCLIP != 0 { self.mobjs[mo].flags |= MF_NO_CLIPPING; } else { self.mobjs[mo].flags &= !MF_NO_CLIPPING; }
        if self.mobjs[mo].flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo].flags &= !MF_JUST_ATTACKED;
        }
        if self.players[pn].playerstate == PST_DEAD {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        let sec = self.sector_of(mo);
        if self.sectors[sec].special != 0 { self.player_in_special_sector(pn); }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 { self.players[pn].cmd.buttons = 0; }
        let cmd = self.players[pn].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let p = &mut self.players[pn];
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.mode == GameMode::Commercial && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw as usize] && nw != p.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.mode != GameMode::Shareware {
                    p.pendingweapon = nw;
                }
            }
        }
        if cmd.buttons & BT_USE != 0 {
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
                if let Some(m) = p.mo { self.mobjs[m].flags &= !MF_SHADOWED; }
            }
        }
        if p.powers[PW_INFRARED] != 0 { p.powers[PW_INFRARED] -= 1; }
        if p.powers[PW_IRONFEET] != 0 { p.powers[PW_IRONFEET] -= 1; }
        if p.damagecount != 0 { p.damagecount -= 1; }
        if p.bonuscount != 0 { p.bonuscount -= 1; }
        let inv = p.powers[PW_INVULNERABILITY];
        let ir = p.powers[PW_INFRARED];
        p.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || (inv & 8) != 0 { 32 } else { 0 }
        } else if ir != 0 {
            if ir > 4 * 32 || (ir & 8) != 0 { 1 } else { 0 }
        } else { 0 };
    }

    fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.sector_of(mo);
        if self.mobjs[mo].z != self.sectors[sec].floorheight { return; }
        match self.sectors[sec].special {
            5 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 10); }
            }
            7 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 5); }
            }
            16 | 4 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                if self.players[pn].health <= 10 { self.exit_level(); }
            }
            s => fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }
}
