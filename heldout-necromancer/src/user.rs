//! Player movement and per-tic player logic (spec ch04 "Players").
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const ANG5: u32 = ANG90 / 18;

impl Game {
    fn thrust(&mut self, m: usize, angle: u32, mv: i32) {
        let a = fine(angle);
        let mo = &mut self.mo[m];
        mo.momx += fmul(mv, cos(a));
        mo.momy += fmul(mv, sin(a));
    }

    fn calc_height(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        let mo = &self.mo[p.mo];
        p.bob = ((fmul(mo.momx, mo.momx) + fmul(mo.momy, mo.momy)) >> 2).min(0x100000);
        if p.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            p.viewz = mo.z + p.viewheight;
            return;
        }
        let angle = (409 * self.leveltime) as usize & FINEMASK;
        let bob = fmul(p.bob / 2, sin(angle));
        if p.playerstate == PST_LIVE {
            p.viewheight += p.deltaviewheight;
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
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 {
                    p.deltaviewheight = 1;
                }
            }
        }
        p.viewz = (mo.z + p.viewheight + bob).min(mo.ceilingz - 4 * FRACUNIT);
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let m = self.players[pn].mo;
        self.mo[m].angle += ((cmd.angleturn as i32) << 16) as u32;
        let angle = self.mo[m].angle;
        self.onground = self.mo[m].z <= self.mo[m].floorz;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(m, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(m, angle - ANG90, cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mo[m].state == S_PLAY {
            self.set_mobj_state(m, S_PLAY_RUN1);
        }
    }

    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.viewheight > 6 * FRACUNIT {
            p.viewheight -= FRACUNIT;
        }
        if p.viewheight < 6 * FRACUNIT {
            p.viewheight = 6 * FRACUNIT;
        }
        p.deltaviewheight = 0;
        let m = p.mo;
        self.onground = self.mo[m].z <= self.mo[m].floorz;
        self.calc_height(pn);
        let p = &mut self.players[pn];
        let mut fade = true;
        if p.attacker != NIL && p.attacker != m {
            let a = self.mo[p.attacker];
            let mo = &mut self.mo[m];
            let angle = point_to_angle(mo.x, mo.y, a.x, a.y);
            let delta = angle - mo.angle;
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                mo.angle = angle;
            } else {
                fade = false;
                if delta < ANG180 {
                    mo.angle += ANG5;
                } else {
                    mo.angle -= ANG5;
                }
            }
        }
        if fade && p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.cmd.buttons & BT_USE != 0 {
            p.playerstate = PST_REBORN;
        }
    }

    pub fn player_think(&mut self, pn: usize) {
        let m = self.players[pn].mo;
        let p = &mut self.players[pn];
        let mo = &mut self.mo[m];
        if p.cheats & CF_NOCLIP != 0 {
            mo.flags |= MF_NOCLIP;
        } else {
            mo.flags &= !MF_NOCLIP;
        }
        if mo.flags & MF_JUSTATTACKED != 0 {
            p.cmd.angleturn = 0;
            p.cmd.forwardmove = 100;
            p.cmd.sidemove = 0;
            mo.flags &= !MF_JUSTATTACKED;
        }
        if p.playerstate == PST_DEAD {
            self.death_think(pn);
            return;
        }
        if mo.reactiontime != 0 {
            mo.reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        if self.lv.sectors[self.sec_of(m)].special != 0 {
            self.player_in_special_sector(pn);
        }
        let (commercial, shareware) = (self.commercial(), self.gamemode == SHAREWARE);
        let p = &mut self.players[pn];
        if p.cmd.buttons & BT_SPECIAL != 0 {
            p.cmd.buttons = 0;
        }
        if p.cmd.buttons & BT_CHANGE != 0 {
            let mut w = ((p.cmd.buttons & 0x38) >> 3) as i32;
            if w == WP_FIST
                && p.weaponowned[WP_CHAINSAW as usize]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                w = WP_CHAINSAW;
            }
            if commercial
                && w == WP_SHOTGUN
                && p.weaponowned[WP_SUPERSHOTGUN as usize]
                && p.readyweapon != WP_SUPERSHOTGUN
            {
                w = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[w as usize]
                && w != p.readyweapon
                && ((w != WP_PLASMA && w != WP_BFG) || !shareware)
            {
                p.pendingweapon = w;
            }
        }
        if p.cmd.buttons & BT_USE != 0 {
            if !p.usedown {
                self.use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            p.usedown = false;
        }
        self.move_psprites(pn);

        let p = &mut self.players[pn];
        let pw = &mut p.powers;
        if pw[PW_STRENGTH] != 0 {
            pw[PW_STRENGTH] += 1;
        }
        if pw[PW_INVULNERABILITY] != 0 {
            pw[PW_INVULNERABILITY] -= 1;
        }
        if pw[PW_INVISIBILITY] != 0 {
            pw[PW_INVISIBILITY] -= 1;
            if pw[PW_INVISIBILITY] == 0 {
                self.mo[p.mo].flags &= !MF_SHADOW;
            }
        }
        if pw[PW_INFRARED] != 0 {
            pw[PW_INFRARED] -= 1;
        }
        if pw[PW_IRONFEET] != 0 {
            pw[PW_IRONFEET] -= 1;
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        let on = |t: i32| t > 4 * 32 || t & 8 != 0;
        p.fixedcolormap = if pw[PW_INVULNERABILITY] != 0 {
            if on(pw[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if pw[PW_INFRARED] != 0 {
            on(pw[PW_INFRARED]) as i32
        } else {
            0
        };
    }
}
