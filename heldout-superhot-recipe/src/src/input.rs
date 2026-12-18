// Input reports and making commands (spec chapter 01 §2).
use crate::defs::*;
use crate::game::*;

pub const KEY_RIGHTARROW: u8 = 0xae;
pub const KEY_LEFTARROW: u8 = 0xac;
pub const KEY_UPARROW: u8 = 0xad;
pub const KEY_DOWNARROW: u8 = 0xaf;
pub const KEY_ESCAPE: u8 = 27;
pub const KEY_ENTER: u8 = 13;
pub const KEY_TAB: u8 = 9;
pub const KEY_F1: u8 = 0x80 + 0x3b;
pub const KEY_F2: u8 = 0x80 + 0x3c;
pub const KEY_F3: u8 = 0x80 + 0x3d;
pub const KEY_F4: u8 = 0x80 + 0x3e;
pub const KEY_F5: u8 = 0x80 + 0x3f;
pub const KEY_F6: u8 = 0x80 + 0x40;
pub const KEY_F7: u8 = 0x80 + 0x41;
pub const KEY_F8: u8 = 0x80 + 0x42;
pub const KEY_F9: u8 = 0x80 + 0x43;
pub const KEY_F10: u8 = 0x80 + 0x44;
pub const KEY_F11: u8 = 0x80 + 0x57;
pub const KEY_F12: u8 = 0x80 + 0x58;
pub const KEY_BACKSPACE: u8 = 127;
pub const KEY_PAUSE: u8 = 0xff;
pub const KEY_EQUALS: u8 = b'=';
pub const KEY_MINUS: u8 = b'-';
pub const KEY_RSHIFT: u8 = 0x80 + 0x36;
pub const KEY_RCTRL: u8 = 0x80 + 0x1d;
pub const KEY_RALT: u8 = 0x80 + 0x38;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    KeyDown(u8),
    KeyUp(u8),
    Mouse { buttons: u8, dx: i32, dy: i32 },
}

pub struct InputState {
    pub events: std::collections::VecDeque<Event>,
    pub gamekeydown: [bool; 256],
    pub mousebuttons: [bool; 3],
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub sendpause: bool,
    pub sendsave: bool,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub mouse_sensitivity: i32,
    pub key_right: u8,
    pub key_left: u8,
    pub key_up: u8,
    pub key_down: u8,
    pub key_strafeleft: u8,
    pub key_straferight: u8,
    pub key_fire: u8,
    pub key_use: u8,
    pub key_strafe: u8,
    pub key_speed: u8,
    pub carry: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            events: Default::default(),
            gamekeydown: [false; 256],
            mousebuttons: [false; 3],
            mousex: 0,
            mousey: 0,
            turnheld: 0,
            sendpause: false,
            sendsave: false,
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
            mouse_sensitivity: 5,
            key_right: KEY_RIGHTARROW,
            key_left: KEY_LEFTARROW,
            key_up: KEY_UPARROW,
            key_down: KEY_DOWNARROW,
            key_strafeleft: b',',
            key_straferight: b'.',
            key_fire: KEY_RCTRL,
            key_use: b' ',
            key_strafe: KEY_RALT,
            key_speed: KEY_RSHIFT,
            carry: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
        }
    }
}

impl Game {
    pub fn post_event(&mut self, ev: Event) {
        if self.input.events.len() >= 63 {
            self.input.events.clear();
            return;
        }
        self.input.events.push_back(ev);
    }

    /// Hands the waiting reports to their users (spec 01 §2.2).
    pub fn process_events(&mut self) {
        while let Some(ev) = self.input.events.pop_front() {
            if self.m_responder(ev) {
                continue;
            }
            self.g_responder(ev);
        }
    }

    fn g_responder(&mut self, ev: Event) -> bool {
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(KEY_F12) = ev {
                if self.singledemo || self.deathmatch == 0 {
                    loop {
                        self.displayplayer = (self.displayplayer + 1) % 4;
                        if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                            break;
                        }
                    }
                    return true;
                }
            }
        }
        if self.gameaction == GameAction::Nothing
            && !self.singledemo
            && (self.demoplayback || self.gamestate == GameState::DemoScreen)
        {
            match ev {
                Event::KeyDown(_) => {
                    self.m_start_control_panel();
                    return true;
                }
                Event::Mouse { buttons, .. } if buttons != 0 => {
                    self.m_start_control_panel();
                    return true;
                }
                _ => {}
            }
            return false;
        }
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev {
                if k == KEY_ENTER && !self.automapactive {
                    self.hu_show_last();
                    return true;
                }
                self.cheat_responder(k);
            }
            if self.am_responder(ev) {
                return true;
            }
        }
        if self.gamestate == GameState::Finale && self.f_responder(ev) {
            return true;
        }
        match ev {
            Event::KeyDown(k) => {
                if k == KEY_PAUSE {
                    self.input.sendpause = true;
                    return true;
                }
                self.input.gamekeydown[k as usize] = true;
                true
            }
            Event::KeyUp(k) => {
                self.input.gamekeydown[k as usize] = false;
                false
            }
            Event::Mouse { buttons, dx, dy } => {
                for i in 0..3 {
                    self.input.mousebuttons[i] = buttons & (1 << i) != 0;
                }
                let s = self.input.mouse_sensitivity + 5;
                self.input.mousex = dx * s / 10;
                self.input.mousey = dy * s / 10;
                true
            }
        }
    }

    fn f_responder(&mut self, ev: Event) -> bool {
        if self.ui.fin.stage == 2 {
            if let Event::KeyDown(_) = ev {
                self.f_cast_responder();
                return true;
            }
        }
        false
    }

    /// Makes the local player's command (spec 01 §2.5).
    pub fn build_ticcmd(&mut self) -> TicCmd {
        self.key_q_down = self.input.gamekeydown[b'q' as usize];
        let inp = &mut self.input;
        let mut cmd = TicCmd::default();
        let kd = |k: u8| inp.gamekeydown[k as usize];
        let strafe = kd(inp.key_strafe) || inp.mousebuttons[1];
        let speed = kd(inp.key_speed) as usize;
        let mut forward = 0i32;
        let mut side = 0i32;
        if kd(inp.key_right) || kd(inp.key_left) {
            inp.turnheld += 1;
        } else {
            inp.turnheld = 0;
        }
        let tspeed = if inp.turnheld < 6 { 2 } else { speed };
        const ANGLETURN: [i32; 3] = [640, 1280, 320];
        let mut angleturn = 0i32;
        if strafe {
            if kd(inp.key_right) {
                side += inp.sidemove[speed];
            }
            if kd(inp.key_left) {
                side -= inp.sidemove[speed];
            }
        } else {
            if kd(inp.key_right) {
                angleturn -= ANGLETURN[tspeed];
            }
            if kd(inp.key_left) {
                angleturn += ANGLETURN[tspeed];
            }
        }
        if kd(inp.key_up) {
            forward += inp.forwardmove[speed];
        }
        if kd(inp.key_down) {
            forward -= inp.forwardmove[speed];
        }
        if kd(inp.key_straferight) {
            side += inp.sidemove[speed];
        }
        if kd(inp.key_strafeleft) {
            side -= inp.sidemove[speed];
        }
        if kd(inp.key_fire) || inp.mousebuttons[0] {
            cmd.buttons |= BT_ATTACK;
        }
        if kd(inp.key_use) {
            cmd.buttons |= BT_USE;
            inp.dclicks = 0;
        }
        for i in 0..8u8 {
            if kd(b'1' + i) {
                cmd.buttons |= BT_CHANGE;
                cmd.buttons |= i << BT_WEAPONSHIFT;
                break;
            }
        }
        if inp.mousebuttons[2] {
            forward += inp.forwardmove[speed];
        }
        // double click of the forward mouse button
        let bstrafe = inp.mousebuttons[2];
        if bstrafe != inp.dclickstate && inp.dclicktime > 1 {
            inp.dclickstate = bstrafe;
            if inp.dclickstate {
                inp.dclicks += 1;
            }
            if inp.dclicks == 2 {
                cmd.buttons |= BT_USE;
                inp.dclicks = 0;
            } else {
                inp.dclicktime = 0;
            }
        } else {
            inp.dclicktime += 1;
            if inp.dclicktime > 20 {
                inp.dclicks = 0;
                inp.dclickstate = false;
            }
        }
        forward += inp.mousey;
        if strafe {
            side += inp.mousex * 2;
        } else {
            angleturn -= inp.mousex * 8;
        }
        inp.mousex = 0;
        inp.mousey = 0;
        let maxplmove = inp.forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if inp.sendpause {
            inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if inp.sendsave {
            inp.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if self.demorecording {
            // rounding of the turn for the recording
            let desired = cmd.angleturn as i16 as i32 + self.input.carry;
            let actual = ((desired + 128) & 0xff00) as i16 as i32;
            self.input.carry = (desired - actual) as i16 as i32;
            cmd.angleturn = actual as i16;
        }
        cmd
    }
}
