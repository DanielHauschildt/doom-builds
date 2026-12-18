//! Input reports and command building (01 §2). Keys are scan codes (01 §8.1).
use crate::defs::*;
use crate::game::*;

pub const SC_ESC: usize = 1;
pub const SC_ENTER: usize = 28;
pub const SC_CTRL: usize = 29;
pub const SC_SHIFT: usize = 54;
pub const SC_ALT: usize = 56;
pub const SC_SPACE: usize = 57;
pub const SC_UP: usize = 72;
pub const SC_LEFT: usize = 75;
pub const SC_RIGHT: usize = 77;
pub const SC_DOWN: usize = 80;
pub const SC_COMMA: usize = 51;
pub const SC_PERIOD: usize = 52;
pub const SC_PAUSE: usize = 69;
pub const SC_F12: usize = 88;
pub const SC_TAB: usize = 15;
pub const SC_BACKSPACE: usize = 14;
pub const SC_MINUS: usize = 12;
pub const SC_EQUALS: usize = 13;
pub const SC_Y: usize = 21;
pub const SC_N: usize = 49;

/// ASCII of a scan code (lower case), for cheats, menus and text entry.
pub fn scan_to_ascii(sc: usize) -> u8 {
    const ROW: &[(usize, &[u8])] = &[(2, b"1234567890-="), (16, b"qwertyuiop[]"), (30, b"asdfghjkl;'`"), (43, b"\\zxcvbnm,./")];
    for (start, chars) in ROW {
        if sc >= *start && sc < start + chars.len() { return chars[sc - start]; }
    }
    match sc { 57 => b' ', 28 => 13, 1 => 27, 14 => 8, 15 => 9, _ => 0 }
}

#[derive(Clone)]
pub struct InputState {
    pub keydown: [bool; 256],
    pub mousebuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub next_weapon: i32,
    pub sendpause_req: bool,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            keydown: [false; 256], mousebuttons: [false; 8], mousex: 0, mousey: 0, turnheld: 0, next_weapon: 0, sendpause_req: false,
            dclicktime: 0, dclickstate: false, dclicks: 0, dclicktime2: 0, dclickstate2: false, dclicks2: 0,
        }
    }
}

impl Game {
    pub fn input_clear(&mut self) {
        self.input = InputState::default();
    }
    pub fn input_demo_quit_held(&self) -> bool { self.input.keydown[16] }

    /// 01 §2.6: the next weapon choice.
    fn next_weapon_number(&self, dir: i32) -> i32 {
        const ORDER: [i32; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
        let p = &self.players[self.consoleplayer];
        let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
        let start = ORDER.iter().position(|&w| w == cur).unwrap_or(0) as i32;
        let mut i = start;
        loop {
            i = (i + dir).rem_euclid(9);
            if i == start { break; }
            let w = ORDER[i as usize];
            if !p.weaponowned[w as usize] { continue; }
            if w == WP_SUPERSHOTGUN && !self.is_doom2() { continue; }
            if (w == WP_PLASMA || w == WP_BFG) && self.mode == GameMode::Shareware { continue; }
            if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 { continue; }
            break;
        }
        let w = ORDER[i as usize];
        match w { WP_CHAINSAW => 0, WP_SUPERSHOTGUN => 2, _ => w }
    }

    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let k = self.input.keydown;
        let tics = self.opts.ticdup;
        let turbo = self.opts.turbo;
        let fwd = [25 * turbo / 100, 50 * turbo / 100];
        let side = [24 * turbo / 100, 40 * turbo / 100];
        let mb = self.input.mousebuttons;
        let strafe = k[SC_ALT] || mb[1];
        let speed = k[SC_SHIFT] as usize;
        let mut forward = 0i32;
        let mut sidem = 0i32;
        let mut turn = 0i32;
        if k[SC_RIGHT] || k[SC_LEFT] { self.input.turnheld += tics; } else { self.input.turnheld = 0; }
        let tspeed = if self.input.turnheld < 6 { 320 } else if speed == 1 { 1280 } else { 640 };
        if strafe {
            if k[SC_RIGHT] { sidem += side[speed]; }
            if k[SC_LEFT] { sidem -= side[speed]; }
        } else {
            if k[SC_RIGHT] { turn -= tspeed; }
            if k[SC_LEFT] { turn += tspeed; }
        }
        if k[SC_UP] { forward += fwd[speed]; }
        if k[SC_DOWN] { forward -= fwd[speed]; }
        if k[SC_PERIOD] { sidem += side[speed]; }
        if k[SC_COMMA] { sidem -= side[speed]; }
        if k[SC_CTRL] || mb[0] { cmd.buttons |= BT_ATTACK; }
        if k[SC_SPACE] {
            cmd.buttons |= BT_USE;
            self.input.dclicks = 0;
        }
        if self.input.next_weapon != 0 && self.gamestate == GameState::Level {
            let n = self.next_weapon_number(self.input.next_weapon);
            cmd.buttons |= BT_CHANGE | ((n as u8) << 3);
        } else {
            for i in 0..8 {
                if k[2 + i] {
                    cmd.buttons |= BT_CHANGE | ((i as u8) << 3);
                    break;
                }
            }
        }
        self.input.next_weapon = 0;
        if mb[2] { forward += fwd[speed]; }
        // double clicks
        let bstrafe = mb[2];
        if bstrafe != self.input.dclickstate && self.input.dclicktime > 1 {
            self.input.dclickstate = bstrafe;
            if bstrafe { self.input.dclicks += 1; }
            if self.input.dclicks == 2 { cmd.buttons |= BT_USE; self.input.dclicks = 0; } else { self.input.dclicktime = 0; }
        } else {
            self.input.dclicktime += tics;
            if self.input.dclicktime > 20 { self.input.dclicks = 0; self.input.dclickstate = false; }
        }
        let b2 = mb[1];
        if b2 != self.input.dclickstate2 && self.input.dclicktime2 > 1 {
            self.input.dclickstate2 = b2;
            if b2 { self.input.dclicks2 += 1; }
            if self.input.dclicks2 == 2 { cmd.buttons |= BT_USE; self.input.dclicks2 = 0; } else { self.input.dclicktime2 = 0; }
        } else {
            self.input.dclicktime2 += tics;
            if self.input.dclicktime2 > 20 { self.input.dclicks2 = 0; self.input.dclickstate2 = false; }
        }
        forward += self.input.mousey;
        if strafe { sidem += self.input.mousex * 2; } else { turn -= self.input.mousex * 8; }
        self.input.mousex = 0;
        self.input.mousey = 0;
        let maxm = fwd[1];
        forward = forward.clamp(-maxm, maxm);
        sidem = sidem.clamp(-maxm, maxm);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = sidem as i8;
        cmd.angleturn = turn as i16;
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if self.sendsave {
            self.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if self.demorecording || self.opts.shorttics {
            let desired = cmd.angleturn.wrapping_add(self.carry_turn);
            let rounded = ((desired as i32 + 128) & 0xff00) as i16;
            self.carry_turn = desired.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }
}
