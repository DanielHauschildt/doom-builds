// keyboard state and G_BuildTiccmd
use crate::defs::*;
use crate::game::Game;

pub const KEY_RIGHTARROW: i32 = 0xae;
pub const KEY_LEFTARROW: i32 = 0xac;
pub const KEY_UPARROW: i32 = 0xad;
pub const KEY_DOWNARROW: i32 = 0xaf;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_TAB: i32 = 9;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
pub const KEY_F1: i32 = 0x80 + 0x3b;
pub const KEY_EQUALS: i32 = 0x3d;
pub const KEY_MINUS: i32 = 0x2d;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event { KeyDown(i32), KeyUp(i32) }

pub struct InputState {
    pub netcmds: [TicCmd; MAXPLAYERS],
    pub gamekeydown: [bool; 256],
    pub turnheld: i32,
    pub sendpause: bool,
    pub quit_recording: bool,
    pub events: Vec<Event>,
    pub always_run: bool,
}

impl Default for InputState {
    fn default() -> Self {
        InputState { netcmds: [TicCmd::default(); MAXPLAYERS], gamekeydown: [false; 256], turnheld: 0, sendpause: false, quit_recording: false, events: Vec::new(), always_run: false }
    }
}

impl InputState {
    pub fn clear_keys(&mut self) {
        self.gamekeydown = [false; 256];
        self.turnheld = 0;
    }
    fn down(&self, k: i32) -> bool { (0..256).contains(&k) && self.gamekeydown[k as usize] }
}

const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
const SIDEMOVE: [i32; 2] = [0x18, 0x28];
const ANGLETURN: [i32; 3] = [640, 1280, 320];
const SLOWTURNTICS: i32 = 6;

impl Game {
    pub fn g_build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let inp = &mut self.input;
        let strafe = inp.down(KEY_RALT);
        let speed = (inp.down(KEY_RSHIFT) != inp.always_run) as usize;
        let mut forward = 0;
        let mut side = 0;
        if inp.down(KEY_RIGHTARROW) || inp.down(KEY_LEFTARROW) {
            inp.turnheld += 1;
        } else {
            inp.turnheld = 0;
        }
        let tspeed = if inp.turnheld < SLOWTURNTICS { 2 } else { speed };
        if strafe {
            if inp.down(KEY_RIGHTARROW) { side += SIDEMOVE[speed]; }
            if inp.down(KEY_LEFTARROW) { side -= SIDEMOVE[speed]; }
        } else {
            if inp.down(KEY_RIGHTARROW) { cmd.angleturn = cmd.angleturn.wrapping_sub(ANGLETURN[tspeed] as i16); }
            if inp.down(KEY_LEFTARROW) { cmd.angleturn = cmd.angleturn.wrapping_add(ANGLETURN[tspeed] as i16); }
        }
        if inp.down(KEY_UPARROW) || inp.down(b'w' as i32) { forward += FORWARDMOVE[speed]; }
        if inp.down(KEY_DOWNARROW) || inp.down(b's' as i32) { forward -= FORWARDMOVE[speed]; }
        if inp.down(b'.' as i32) || inp.down(b'd' as i32) { side += SIDEMOVE[speed]; }
        if inp.down(b',' as i32) || inp.down(b'a' as i32) { side -= SIDEMOVE[speed]; }
        if inp.down(KEY_RCTRL) { cmd.buttons |= BT_ATTACK; }
        if inp.down(b' ' as i32) || inp.down(b'e' as i32) { cmd.buttons |= BT_USE; }
        for i in 0..7 {
            if inp.down(b'1' as i32 + i) {
                cmd.buttons |= BT_CHANGE;
                cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                break;
            }
        }
        let maxplmove = FORWARDMOVE[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        if inp.sendpause {
            inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        cmd
    }

    /// G_Responder (game part); returns true if eaten
    pub fn g_responder(&mut self, ev: Event) -> bool {
        if self.gamestate == GameState::DemoScreen && !self.menuactive {
            if let Event::KeyDown(_) = ev {
                self.m_start_control_panel();
                return true;
            }
            return false;
        }
        if self.gamestate == GameState::Level {
            if self.am_responder(ev) { return true; }
        }
        if self.gamestate == GameState::Finale {
            if let Event::KeyDown(_) = ev {
                if self.f_cast_responder() { return true; }
            }
        }
        match ev {
            Event::KeyDown(k) => {
                if k == KEY_PAUSE {
                    self.input.sendpause = true;
                    return true;
                }
                if (0..256).contains(&k) { self.input.gamekeydown[k as usize] = true; }
                true
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) { self.input.gamekeydown[k as usize] = false; }
                false
            }
        }
    }
}
