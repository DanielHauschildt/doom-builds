//! Player thinking (spec chapter 04, Players).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const MAXBOB: i32 = 0x100000;
const INVERSECOLORMAP: i32 = 32;
const ANG5: u32 = ANG90 / 18;

impl Game {
    fn p_thrust(&mut self, pn: usize, angle: u32, mv: i32) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let mo = self.players[pn].mo.unwrap();
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    fn p_calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo];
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
        if (p.cheats & CF_NOMOMENTUM) != 0 || !onground {
            p.viewz = z.wrapping_add(VIEWHEIGHT);
            if p.viewz > ceilingz - 4 * FRACUNIT {
                p.viewz = ceilingz - 4 * FRACUNIT;
            }
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((FINEANGLES / 20).wrapping_mul(leveltime) & FINEMASK) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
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
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bob);
        if p.viewz > ceilingz - 4 * FRACUNIT {
            p.viewz = ceilingz - 4 * FRACUNIT;
        }
    }

    fn p_move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        let angle = self.mobjs[mo].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.p_thrust(pn, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.p_thrust(pn, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAY {
            self.p_set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    fn p_death_think(&mut self, pn: usize) {
        self.p_move_psprites(pn);
        let p = &mut self.players[pn];
        if p.viewheight > 6 * FRACUNIT {
            p.viewheight -= FRACUNIT;
        }
        if p.viewheight < 6 * FRACUNIT {
            p.viewheight = 6 * FRACUNIT;
        }
        p.deltaviewheight = 0;
        let mo = p.mo.unwrap();
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.p_calc_height(pn);
        let attacker = self.players[pn].attacker;
        if let Some(att) = attacker.filter(|&a| a != mo) {
            let (ax, ay) = (self.mobjs[att].x, self.mobjs[att].y);
            let m = &mut self.mobjs[mo];
            let angle = point_to_angle2(m.x, m.y, ax, ay);
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                m.angle = angle;
                if self.players[pn].damagecount != 0 {
                    self.players[pn].damagecount -= 1;
                }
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

    pub fn p_player_think(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo].flags |= MF_NOCLIP;
        } else {
            self.mobjs[mo].flags &= !MF_NOCLIP;
        }
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = (0xC800 / 512) as i8;
            c.sidemove = 0;
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PST_DEAD {
            self.p_death_think(pn);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.p_move_player(pn);
        }
        self.p_calc_height(pn);
        let sec = self.mo_sector(mo);
        if self.lv.sectors[sec].special != 0 {
            self.p_player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let buttons = self.players[pn].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let p = &self.players[pn];
            let mut newweapon = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if newweapon == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                newweapon = WP_CHAINSAW;
            }
            if self.gamemode == GameMode::Commercial && newweapon == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                newweapon = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[newweapon as usize] && newweapon != p.readyweapon && ((newweapon != WP_PLASMA && newweapon != WP_BFG) || self.gamemode != GameMode::Shareware) {
                self.players[pn].pendingweapon = newweapon;
            }
        }
        if buttons & BT_USE != 0 {
            if !self.players[pn].usedown {
                self.p_use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            self.players[pn].usedown = false;
        }
        self.p_move_psprites(pn);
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
                let mo = p.mo.unwrap();
                self.mobjs[mo].flags &= !MF_SHADOW;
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
        let inv = p.powers[PW_INVULNERABILITY];
        let ir = p.powers[PW_INFRARED];
        p.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || (inv & 8) != 0 {
                INVERSECOLORMAP
            } else {
                0
            }
        } else if ir != 0 {
            if ir > 4 * 32 || (ir & 8) != 0 {
                1
            } else {
                0
            }
        } else {
            0
        };
    }

    // ---- UI tickers that do not affect game state (headless stubs) ----
    pub fn st_ticker(&mut self) {}
    pub fn wi_start(&mut self) {
        self.wi_count = 0;
    }
    pub fn wi_ticker(&mut self) {
        // minimal intermission: proceed after a fixed time (not needed for reference demos)
        self.wi_count += 1;
        if self.wi_count > 35 * 10 {
            self.g_world_done();
        }
    }
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GS_FINALE;
        self.viewactive = false;
        self.automapactive = false;
    }
    pub fn f_ticker(&mut self) {}
}
