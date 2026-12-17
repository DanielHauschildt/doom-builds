// The player's tic (chapter 04 §9).
use crate::fixed::*;
use crate::game::*;
use crate::mobj::*;
use crate::tables::*;

const MAXBOB: Fixed = 0x100000;
const ANG5: u32 = 0x038E38E3;

impl Game {
    pub fn thrust(&mut self, pn: usize, angle: Angle, mv: Fixed) {
        let mo = self.players[pn].mo;
        let m = self.mom(mo);
        m.momx = m.momx.wrapping_add(fixed_mul(mv, cos_a(angle)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, sin_a(angle)));
    }

    pub fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        let (momx, momy, z, ceilingz) = {
            let m = self.mo(mo);
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let leveltime = self.leveltime;
        let onground = self.onground;
        let p = &mut self.players[pn];
        p.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        p.bob >>= 2;
        if p.bob > MAXBOB {
            p.bob = MAXBOB;
        }
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((8192 / 20) * leveltime as u32) & FINEMASK;
        let bob = fixed_mul(p.bob / 2, FINESINE[angle as usize]);
        if p.playerstate == PST_LIVE {
            p.viewheight = p.viewheight.wrapping_add(p.deltaviewheight);
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 {
                    p.deltaviewheight = 1;
                }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight = p.deltaviewheight.wrapping_add(FRACUNIT / 4);
                if p.deltaviewheight == 0 {
                    p.deltaviewheight = 1;
                }
            }
        }
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bob);
        if p.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
            p.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
        }
    }

    pub fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo;
        {
            let m = self.mom(mo);
            m.angle = m.angle.wrapping_add((cmd.angleturn as i32 as u32) << 16);
        }
        self.onground = self.mo(mo).z <= self.mo(mo).floorz;
        let angle = self.mo(mo).angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(pn, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(pn, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mo(mo).state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    pub fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        {
            let p = &mut self.players[pn];
            if p.viewheight > 6 * FRACUNIT {
                p.viewheight -= FRACUNIT;
            }
            if p.viewheight < 6 * FRACUNIT {
                p.viewheight = 6 * FRACUNIT;
            }
            p.deltaviewheight = 0;
        }
        let mo = self.players[pn].mo;
        self.onground = self.mo(mo).z <= self.mo(mo).floorz;
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        if attacker != -1 && attacker != mo {
            let (ax, ay) = (self.mo(attacker).x, self.mo(attacker).y);
            let (mx, my, mang) = (self.mo(mo).x, self.mo(mo).y, self.mo(mo).angle);
            let angle = point_to_angle2(mx, my, ax, ay);
            let delta = angle.wrapping_sub(mang);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                self.mom(mo).angle = angle;
                if self.players[pn].damagecount != 0 {
                    self.players[pn].damagecount -= 1;
                }
            } else if delta < ANG180 {
                self.mom(mo).angle = mang.wrapping_add(ANG5);
            } else {
                self.mom(mo).angle = mang.wrapping_sub(ANG5);
            }
        } else if self.players[pn].damagecount != 0 {
            self.players[pn].damagecount -= 1;
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 {
            self.players[pn].playerstate = PST_REBORN;
        }
    }

    pub fn player_think(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mom(mo).flags |= MF_NO_CLIPPING;
        } else {
            self.mom(mo).flags &= !MF_NO_CLIPPING;
        }
        if self.mo(mo).flags & MF_JUST_ATTACKED != 0 {
            let p = &mut self.players[pn];
            p.cmd.angleturn = 0;
            p.cmd.forwardmove = 100;
            p.cmd.sidemove = 0;
            self.mom(mo).flags &= !MF_JUST_ATTACKED;
        }
        if self.players[pn].playerstate == PST_DEAD {
            self.death_think(pn);
            return;
        }
        if self.mo(mo).reactiontime != 0 {
            self.mom(mo).reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        let sec = self.mo(mo).sector;
        if self.lv.sectors[sec as usize].special != 0 {
            self.player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let cmd = self.players[pn].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let p = &self.players[pn];
            let mut newweapon = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if newweapon == WP_FIST
                && p.weaponowned[WP_CHAINSAW as usize]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                newweapon = WP_CHAINSAW;
            }
            if self.gamemode == GameMode::Commercial
                && newweapon == WP_SHOTGUN
                && p.weaponowned[WP_SUPERSHOTGUN as usize]
                && p.readyweapon != WP_SUPERSHOTGUN
            {
                newweapon = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[newweapon as usize] && newweapon != p.readyweapon {
                if (newweapon != WP_PLASMA && newweapon != WP_BFG) || self.gamemode != GameMode::Shareware {
                    self.players[pn].pendingweapon = newweapon;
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
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1;
        }
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.powers[PW_INVULNERABILITY] -= 1;
        }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                let mo = p.mo;
                self.mobjs[mo as usize].flags &= !MF_SHADOWED;
            }
        }
        let p = &mut self.players[pn];
        if p.powers[PW_INFRARED] != 0 {
            p.powers[PW_INFRARED] -= 1;
        }
        if p.powers[PW_IRONFEET] != 0 {
            p.powers[PW_IRONFEET] -= 1;
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        if p.powers[PW_INVULNERABILITY] != 0 {
            let v = p.powers[PW_INVULNERABILITY];
            p.fixedcolormap = if v > 4 * 32 || (v & 8) != 0 { 32 } else { 0 };
        } else if p.powers[PW_INFRARED] != 0 {
            let v = p.powers[PW_INFRARED];
            p.fixedcolormap = if v > 4 * 32 || (v & 8) != 0 { 1 } else { 0 };
        } else {
            p.fixedcolormap = 0;
        }
    }

    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        let sec = self.mo(mo).sector as usize;
        if self.mo(mo).z != self.lv.sectors[sec].floorheight {
            return;
        }
        let lt = self.leveltime;
        match self.lv.sectors[sec].special {
            5 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, -1, -1, 10);
                }
            }
            7 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, -1, -1, 5);
                }
            }
            16 | 4 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if lt & 0x1f == 0 {
                        self.damage_mobj(mo, -1, -1, 20);
                    }
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.lv.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if lt & 0x1f == 0 {
                    self.damage_mobj(mo, -1, -1, 20);
                }
                if self.players[pn].health <= 10 {
                    self.exit_level();
                }
            }
            s => crate::wad::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }
}
