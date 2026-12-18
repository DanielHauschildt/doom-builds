//! The player's tic (04 §9) and starting values (04 §7.4).
use crate::fixed::*;
use crate::game::mobj::*;
use crate::game::types::*;
use crate::game::Game;
use crate::tables::*;

const ANG5: u32 = 0x038E38E3;

impl Game {
    /// Starting values of a player who waits to be reborn (04 §7.4).
    pub fn player_reborn(&mut self, pn: usize) {
        let (frags, k, i, s) = { let p = &self.players[pn]; (p.frags, p.killcount, p.itemcount, p.secretcount) };
        let mut p = Player::default();
        p.frags = frags; p.killcount = k; p.itemcount = i; p.secretcount = s;
        p.usedown = true; p.attackdown = true;
        p.playerstate = PST_LIVE;
        p.health = self.info.initial_health;
        p.readyweapon = WP_PISTOL; p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true; p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[AM_CLIP] = self.info.initial_bullets;
        p.maxammo = [200, 50, 300, 50];
        self.players[pn] = p;
    }

    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let an = fine(angle);
        let m = self.mo_mut(mo);
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(an)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(an)));
    }

    fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceilingz) = { let m = self.mo(mo); (m.momx, m.momy, m.z, m.ceilingz) };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        if bob > 16 * FRACUNIT { bob = 16 * FRACUNIT; }
        self.players[pn].bob = bob;
        if self.players[pn].cheats & CF_NOMOMENTUM != 0 || !self.g.onground {
            let vh = self.players[pn].viewheight;
            self.players[pn].viewz = z.wrapping_add(vh);
            return;
        }
        let lt = self.lvl().leveltime;
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(lt) & (FINEMASK as i32)) as usize;
        let bobv = fixed_mul(bob / 2, finesine(angle));
        let p = &mut self.players[pn];
        if p.playerstate == PST_LIVE {
            p.viewheight = p.viewheight.wrapping_add(p.deltaviewheight);
            if p.viewheight > VIEWHEIGHT { p.viewheight = VIEWHEIGHT; p.deltaviewheight = 0; }
            if p.viewheight < VIEWHEIGHT / 2 { p.viewheight = VIEWHEIGHT / 2; if p.deltaviewheight <= 0 { p.deltaviewheight = 1; } }
            if p.deltaviewheight != 0 {
                p.deltaviewheight = p.deltaviewheight.wrapping_add(FRACUNIT / 4);
                if p.deltaviewheight == 0 { p.deltaviewheight = 1; }
            }
        }
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bobv);
        if p.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) { p.viewz = ceilingz.wrapping_sub(4 * FRACUNIT); }
    }

    fn move_player(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let cmd = self.players[pn].cmd;
        {
            let m = self.mo_mut(mo);
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        }
        let (z, floorz, angle) = { let m = self.mo(mo); (m.z, m.floorz, m.angle) };
        self.g.onground = z <= floorz;
        if cmd.forwardmove != 0 && self.g.onground { self.thrust(mo, angle, (cmd.forwardmove as i32) * 2048); }
        if cmd.sidemove != 0 && self.g.onground { self.thrust(mo, angle.wrapping_sub(ANG90), (cmd.sidemove as i32) * 2048); }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mo(mo).state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        let mo = self.players[pn].mo.unwrap();
        {
            let p = &mut self.players[pn];
            if p.viewheight > 6 * FRACUNIT { p.viewheight -= FRACUNIT; }
            if p.viewheight < 6 * FRACUNIT { p.viewheight = 6 * FRACUNIT; }
            p.deltaviewheight = 0;
        }
        let (z, floorz) = { let m = self.mo(mo); (m.z, m.floorz) };
        self.g.onground = z <= floorz;
        self.calc_height(pn);
        match self.players[pn].attacker {
            Some(att) if att != mo => {
                let (mx, my, ma) = { let m = self.mo(mo); (m.x, m.y, m.angle) };
                let (ax, ay) = { let a = self.mo(att); (a.x, a.y) };
                let angle = point_to_angle2(mx, my, ax, ay);
                let delta = angle.wrapping_sub(ma);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mo_mut(mo).angle = angle;
                    if self.players[pn].damagecount != 0 { self.players[pn].damagecount -= 1; }
                } else if delta < ANG180 {
                    let m = self.mo_mut(mo); m.angle = m.angle.wrapping_add(ANG5);
                } else {
                    let m = self.mo_mut(mo); m.angle = m.angle.wrapping_sub(ANG5);
                }
            }
            _ => { if self.players[pn].damagecount != 0 { self.players[pn].damagecount -= 1; } }
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 { self.players[pn].playerstate = PST_REBORN; }
    }

    /// P_PlayerThink (04 §9.2).
    pub fn player_think(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        {
            let noclip = self.players[pn].cheats & CF_NOCLIP != 0;
            let m = self.mo_mut(mo);
            if noclip { m.flags |= MF_NO_CLIPPING; } else { m.flags &= !MF_NO_CLIPPING; }
        }
        if self.mo(mo).flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0; c.forwardmove = (0xc800i32 / 512) as i8; c.sidemove = 0;
            self.mo_mut(mo).flags &= !MF_JUST_ATTACKED;
        }
        if self.players[pn].playerstate == PST_DEAD { self.death_think(pn); return; }
        if self.mo(mo).reactiontime != 0 { self.mo_mut(mo).reactiontime -= 1; } else { self.move_player(pn); }
        self.calc_height(pn);
        let ss = self.mo(mo).subsector;
        let sec = self.map().subsectors[ss].sector;
        if self.map().sectors[sec].special != 0 { self.player_in_special_sector(pn); }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 { self.players[pn].cmd.buttons = 0; }
        let buttons = self.players[pn].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let mut nw = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            let p = &self.players[pn];
            if nw == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) { nw = WP_CHAINSAW; }
            if self.commercial() && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN { nw = WP_SUPERSHOTGUN; }
            if p.weaponowned[nw as usize] && nw != p.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.edition != crate::game::Edition::Shareware {
                    self.players[pn].pendingweapon = nw;
                }
            }
        }
        if buttons & BT_USE != 0 {
            if !self.players[pn].usedown { self.use_lines(pn); self.players[pn].usedown = true; }
        } else { self.players[pn].usedown = false; }
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 { p.powers[PW_STRENGTH] += 1; }
        if p.powers[PW_INVULNERABILITY] != 0 { p.powers[PW_INVULNERABILITY] -= 1; }
        let mut clear_shadow = false;
        if p.powers[PW_INVISIBILITY] != 0 { p.powers[PW_INVISIBILITY] -= 1; if p.powers[PW_INVISIBILITY] == 0 { clear_shadow = true; } }
        if p.powers[PW_INFRARED] != 0 { p.powers[PW_INFRARED] -= 1; }
        if p.powers[PW_IRONFEET] != 0 { p.powers[PW_IRONFEET] -= 1; }
        if p.damagecount != 0 { p.damagecount -= 1; }
        if p.bonuscount != 0 { p.bonuscount -= 1; }
        let showing = |t: i32| t > 4 * 32 || t & 8 != 0;
        p.fixedcolormap = if p.powers[PW_INVULNERABILITY] != 0 {
            if showing(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if p.powers[PW_INFRARED] != 0 {
            if showing(p.powers[PW_INFRARED]) { 1 } else { 0 }
        } else { 0 };
        if clear_shadow { self.mo_mut(mo).flags &= !MF_SHADOWED; }
    }
}
