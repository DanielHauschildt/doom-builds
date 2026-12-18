//! The player's turn (chapter 04 §9 with variant §2) and making commands (chapter 01 §2.5 with variant §3).
use super::data::st;
use super::defs::*;
use super::fixed::*;
use super::Game;
use super::level::MobjId;

/// Display-side view state (zoom of variant §5).
#[derive(Clone, Debug)]
pub struct ViewState {
    /// 0: 3/8, 1: 1/2, 2: 3/4 pixel per unit
    pub zoom: usize,
}

impl Default for ViewState {
    fn default() -> Self {
        ViewState { zoom: 1 }
    }
}

impl ViewState {
    /// Scale in pixels per unit as a 16.16 fixed value.
    pub fn scale(&self) -> Fixed {
        match self.zoom {
            0 => FRACUNIT * 3 / 8,
            1 => FRACUNIT / 2,
            _ => FRACUNIT * 3 / 4,
        }
    }
}

/// Input state of the local player (chapter 01 §2.2).
#[derive(Clone, Debug)]
pub struct InputState {
    pub gamekeydown: [bool; 256],
    pub mousebuttons: [bool; 8],
    pub joybuttons: [bool; 8],
    pub joyxmove: i32,
    pub joyymove: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub pause_req: bool,
    pub save_req: Option<i32>,
    pub next_weapon_req: i32,
    /// variant §3.3
    pub wanted_facing: u16,
    /// variant §3.4
    pub mouse_aims: bool,
    pub pointer_col: i32,
    pub pointer_row: i32,
    /// center of the shootable object under the pointer, found by the last picture
    pub pointer_obj: Option<(Fixed, Fixed)>,
    /// body center of the viewed player at the last picture
    pub chat_queue: std::collections::VecDeque<u8>,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            gamekeydown: [false; 256],
            mousebuttons: [false; 8],
            joybuttons: [false; 8],
            joyxmove: 0,
            joyymove: 0,
            mousex: 0,
            mousey: 0,
            pause_req: false,
            save_req: None,
            next_weapon_req: 0,
            wanted_facing: 0,
            mouse_aims: false,
            pointer_col: 320,
            pointer_row: 100,
            pointer_obj: None,
            chat_queue: Default::default(),
        }
    }
}

impl InputState {
    pub fn clear(&mut self) {
        self.gamekeydown = [false; 256];
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 8];
        self.joyxmove = 0;
        self.joyymove = 0;
        self.mousex = 0;
        self.mousey = 0;
        self.pause_req = false;
        self.save_req = None;
    }
}

/// Wanted facing for a direction (variant §3.3 table): a = north/south, b = east/west.
pub fn facing_for(a: i32, b: i32) -> Option<u16> {
    Some(match (b, a) {
        (1, 1) => 8192,
        (1, 0) => 0,
        (1, -1) => 57344,
        (0, 1) => 16384,
        (0, -1) => 49152,
        (-1, 1) => 24576,
        (-1, 0) => 32768,
        (-1, -1) => 40960,
        _ => return None,
    })
}

const WEAPON_ORDER: [usize; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];

impl Game {
    fn key(&self, k: i32) -> bool {
        (0..256).contains(&k) && self.input.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.input.mousebuttons[b as usize]
    }
    fn jb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.input.joybuttons[b as usize]
    }

    fn weapon_selectable(&self, w: usize) -> bool {
        let p = &self.players[self.consoleplayer];
        if !p.weaponowned[w] {
            return false;
        }
        if w == WP_SUPERSHOTGUN && self.gamemode != GameMode::Commercial {
            return false;
        }
        if (w == WP_PLASMA || w == WP_BFG) && self.gamemode == GameMode::Shareware {
            return false;
        }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0 {
            return false;
        }
        true
    }

    /// Chapter 01 §2.6.
    fn next_weapon(&self, dir: i32) -> usize {
        let p = &self.players[self.consoleplayer];
        let start_w = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
        let start = WEAPON_ORDER.iter().position(|&w| w == start_w).unwrap_or(0) as i32;
        let mut i = start;
        loop {
            i = (i + dir).rem_euclid(9);
            if i == start || self.weapon_selectable(WEAPON_ORDER[i as usize]) {
                break;
            }
        }
        match WEAPON_ORDER[i as usize] {
            WP_CHAINSAW => 0,
            WP_SUPERSHOTGUN => 2,
            w => w,
        }
    }

    /// Makes the local player's command (chapter 01 §2.5, variant §3).
    pub fn build_ticcmd(&mut self, maketic: i32) -> TicCmd {
        let mut cmd = TicCmd::default();
        cmd.consistancy = self.consistancy[self.consoleplayer][(maketic & 127) as usize];
        let c = self.cfg.clone();
        let speed = self.key(c.key_speed) || self.jb(c.joyb_speed) || self.mb(c.mouseb_speed) || c.joyb_speed >= 20;
        let strafe = self.key(c.key_strafe) || self.mb(c.mouseb_strafe) || self.jb(c.joyb_strafe);
        let run = speed as usize;

        // movement (variant §3.2)
        let north_held = self.key(c.key_up) || (c.use_joystick != 0 && self.input.joyymove < 0);
        let south_held = self.key(c.key_down) || (c.use_joystick != 0 && self.input.joyymove > 0);
        let east_held = self.key(c.key_right) || self.key(c.key_straferight) || (c.use_joystick != 0 && self.input.joyxmove > 0);
        let west_held = self.key(c.key_left) || self.key(c.key_strafeleft) || (c.use_joystick != 0 && self.input.joyxmove < 0);
        let v = north_held as i32 - south_held as i32;
        let h = east_held as i32 - west_held as i32;
        let ts = self.turbo_scale;
        let single = [25 * ts / 100, 50 * ts / 100];
        let double = [18 * ts / 100, 35 * ts / 100];
        let amount = if v != 0 && h != 0 { double[run] } else { single[run] };
        let mut north = v * amount;
        let mut east = h * amount;

        // facing (variant §3.3)
        let aim_n = self.key(c.key_aimup);
        let aim_s = self.key(c.key_aimdown);
        let aim_e = self.key(c.key_aimright);
        let aim_w = self.key(c.key_aimleft);
        let aim_key = aim_n || aim_s || aim_e || aim_w;
        if aim_key {
            // the mouse stops aiming when an aiming key is pressed (input responder)
            let a = aim_n as i32 - aim_s as i32;
            let b = aim_e as i32 - aim_w as i32;
            if let Some(f) = facing_for(a, b) {
                self.input.wanted_facing = f;
            }
        } else if self.input.mouse_aims && self.displayplayer == self.consoleplayer {
            if let Some(f) = self.pointer_facing() {
                self.input.wanted_facing = f;
            }
        } else if !self.input.mouse_aims && !strafe {
            if let Some(f) = facing_for(v, h) {
                self.input.wanted_facing = f;
            }
        }
        cmd.facing = self.input.wanted_facing;

        // chat letter
        cmd.chatchar = self.hu_dequeue_chat_char();

        // fire and use
        if self.key(c.key_fire) || self.mb(c.mouseb_fire) || self.jb(c.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if self.key(c.key_use) || self.jb(c.joyb_use) || self.mb(c.mouseb_use) {
            cmd.buttons |= BT_USE;
        }

        // weapon
        let mut weapon_chosen = false;
        if self.input.next_weapon_req != 0 && self.gamestate == GameState::Level {
            let w = self.next_weapon(self.input.next_weapon_req);
            cmd.buttons |= BT_CHANGE;
            cmd.buttons |= (w as u8) << BT_WEAPONSHIFT;
            weapon_chosen = true;
        }
        if !weapon_chosen {
            for i in 0..8 {
                if self.key(c.key_weapons[i]) {
                    cmd.buttons |= BT_CHANGE;
                    cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                    break;
                }
            }
        }
        self.input.next_weapon_req = 0;

        // mouse movement only moves the pointer
        self.input.mousex = 0;
        self.input.mousey = 0;

        // limit (step 12)
        let maxm = 50 * ts / 100;
        north = north.clamp(-maxm, maxm);
        east = east.clamp(-maxm, maxm);
        cmd.north = north as i8;
        cmd.east = east as i8;

        // pause and save (step 13)
        if self.input.pause_req {
            self.input.pause_req = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if let Some(slot) = self.input.save_req.take() {
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((slot as u8) << BTS_SAVESHIFT);
        }
        cmd
    }

    /// Variant §3.4: wanted facing from the pointer.
    fn pointer_facing(&self) -> Option<u16> {
        let mo = self.players[self.consoleplayer].mo?;
        let (bx, by) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let (px, py) = match self.input.pointer_obj {
            Some(p) => p,
            None => {
                let k = self.view.scale() as i64;
                let dx = ((self.input.pointer_col - 320) as i64 * FRACUNIT as i64 * FRACUNIT as i64 / k) as i32;
                let dy = ((168 - self.input.pointer_row) as i64 * FRACUNIT as i64 * FRACUNIT as i64 / k) as i32;
                (bx.wrapping_add(dx), by.wrapping_add(dy))
            }
        };
        let d = approx_distance(px.wrapping_sub(bx), py.wrapping_sub(by));
        if d < 16 * FRACUNIT {
            return None;
        }
        Some((point_to_angle2(bx, by, px, py) >> 16) as u16)
    }

    // ------------------------------------------------------------ the player's turn (chapter 04 §9)

    pub fn player_think(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo].flags |= MF_NOCLIP;
        } else {
            self.mobjs[mo].flags &= !MF_NOCLIP;
        }
        let mut pulled = false;
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            let classic = self.classic;
            let cmd = &mut self.players[pn].cmd;
            if classic {
                // base rules (test mode): turn 0, forward 100, sideways 0
                cmd.facing = 0;
                cmd.north = 100;
            } else {
                cmd.north = 0;
                pulled = true;
            }
            cmd.east = 0;
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PlayerState::Dead {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.move_player(pn, pulled);
        }
        self.calc_height(pn);
        let sec = self.mo_sector(mo);
        if self.map.sectors[sec].special != 0 {
            self.player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let buttons = self.players[pn].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let mut neww = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
            let p = &self.players[pn];
            if neww == WP_FIST
                && p.weaponowned[WP_CHAINSAW]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                neww = WP_CHAINSAW;
            }
            if self.gamemode == GameMode::Commercial
                && neww == WP_SHOTGUN
                && p.weaponowned[WP_SUPERSHOTGUN]
                && p.readyweapon != WP_SUPERSHOTGUN
            {
                neww = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[neww] && neww != p.readyweapon {
                if (neww != WP_PLASMA && neww != WP_BFG) || self.gamemode != GameMode::Shareware {
                    self.players[pn].pendingweapon = neww;
                }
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
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1;
        }
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.powers[PW_INVULNERABILITY] -= 1;
        }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                self.mobjs[mo].flags &= !MF_SHADOW;
            }
        }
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
        let showing = |t: i32| t > 4 * 32 || t & 8 != 0;
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.fixedcolormap = if showing(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 };
        } else if p.powers[PW_INFRARED] != 0 {
            p.fixedcolormap = if showing(p.powers[PW_INFRARED]) { 1 } else { 0 };
        } else {
            p.fixedcolormap = 0;
        }
    }

    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, cos_a(angle)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, sin_a(angle)));
    }

    /// Variant §2.
    fn move_player(&mut self, pn: usize, pulled: bool) {
        let mo = self.players[pn].mo.unwrap();
        let cmd = self.players[pn].cmd;
        if self.classic {
            // chapter 04 §9.3 unchanged (test mode for the game file's own recordings)
            let a = self.mobjs[mo].angle.wrapping_add((cmd.facing as u32) << 16);
            self.mobjs[mo].angle = a;
            self.tm.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
            if self.tm.onground && cmd.north != 0 {
                self.thrust(mo, a, cmd.north as i32 * 2048);
            }
            if self.tm.onground && cmd.east != 0 {
                self.thrust(mo, a.wrapping_sub(ANG90), cmd.east as i32 * 2048);
            }
            if (cmd.north != 0 || cmd.east != 0) && self.mobjs[mo].state == st::PLAYER {
                self.set_mobj_state(mo, st::PLAYER_CHASE_1);
            }
            return;
        }
        if !pulled {
            self.mobjs[mo].angle = (cmd.facing as u32) << 16;
        }
        self.tm.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        if self.tm.onground {
            if pulled {
                let a = self.mobjs[mo].angle;
                self.thrust(mo, a, 100 * 2048);
            } else {
                let m = &mut self.mobjs[mo];
                m.momx = m.momx.wrapping_add(cmd.east as i32 * 2048);
                m.momy = m.momy.wrapping_add(cmd.north as i32 * 2048);
            }
        }
        if (cmd.north != 0 || cmd.east != 0) && self.mobjs[mo].state == st::PLAYER {
            self.set_mobj_state(mo, st::PLAYER_CHASE_1);
        }
    }

    /// Chapter 04 §9.4.
    fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceil) = {
            let m = &self.mobjs[mo];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let p = &mut self.players[pn];
        p.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        p.bob >>= 2;
        if p.bob > MAXBOB {
            p.bob = MAXBOB;
        }
        if p.cheats & CF_NOMOMENTUM != 0 || !self.tm.onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(self.leveltime) & FINEMASK as i32) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
        if p.playerstate == PlayerState::Live {
            p.viewheight = p.viewheight.wrapping_add(p.deltaviewheight);
            if p.viewheight > VIEWHEIGHT_FULL {
                p.viewheight = VIEWHEIGHT_FULL;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT_FULL / 2 {
                p.viewheight = VIEWHEIGHT_FULL / 2;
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
        if p.viewz > ceil.wrapping_sub(4 * FRACUNIT) {
            p.viewz = ceil.wrapping_sub(4 * FRACUNIT);
        }
    }

    /// Chapter 04 §9.6.
    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        let mo = self.players[pn].mo.unwrap();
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
        self.tm.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        match attacker {
            Some(a) if a != mo => {
                let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
                let (ax, ay) = (self.mobjs[a].x, self.mobjs[a].y);
                let angle = point_to_angle2(mx, my, ax, ay);
                let delta = angle.wrapping_sub(self.mobjs[mo].angle);
                const ANG5: u32 = ANG90 / 18;
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mobjs[mo].angle = angle;
                    if self.players[pn].damagecount != 0 {
                        self.players[pn].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(ANG5);
                } else {
                    self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_sub(ANG5);
                }
            }
            _ => {
                if self.players[pn].damagecount != 0 {
                    self.players[pn].damagecount -= 1;
                }
            }
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 {
            self.players[pn].playerstate = PlayerState::Reborn;
        }
    }
}

pub const MAXBOB: Fixed = 0x100000;
pub const VIEWHEIGHT_FULL: Fixed = 41 * FRACUNIT;
