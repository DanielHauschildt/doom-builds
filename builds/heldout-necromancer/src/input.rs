//! Events, key bindings and ticcmd building (spec ch01 §1.3, §2).
use crate::game::*;

pub const KEY_RIGHTARROW: u8 = 0xAE;
pub const KEY_LEFTARROW: u8 = 0xAC;
pub const KEY_UPARROW: u8 = 0xAD;
pub const KEY_DOWNARROW: u8 = 0xAF;
pub const KEY_ESCAPE: u8 = 27;
pub const KEY_ENTER: u8 = 13;
pub const KEY_TAB: u8 = 9;
pub const KEY_BACKSPACE: u8 = 127;
pub const KEY_PAUSE: u8 = 0xFF;
pub const KEY_RSHIFT: u8 = 0xB6;
pub const KEY_RCTRL: u8 = 0x9D;
pub const KEY_RALT: u8 = 0xB8;
pub const KEY_F1: u8 = 0xBB;
pub const KEY_F11: u8 = 0xD7;
pub const KEY_F12: u8 = 0xD8;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Key { down: bool, key: u8 },
    /// buttons, x delta (right), y delta (forward)
    Mouse { buttons: i32, dx: i32, dy: i32 },
}

/// (configuration name, default key)
pub const BINDINGS: [(&str, u8); 10] = [
    ("key_right", KEY_RIGHTARROW),
    ("key_left", KEY_LEFTARROW),
    ("key_up", KEY_UPARROW),
    ("key_down", KEY_DOWNARROW),
    ("key_strafeleft", b','),
    ("key_straferight", b'.'),
    ("key_fire", KEY_RCTRL),
    ("key_use", b' '),
    ("key_strafe", KEY_RALT),
    ("key_speed", KEY_RSHIFT),
];

pub struct Input {
    pub keydown: [bool; 256],
    /// in the order of BINDINGS
    pub keys: [u8; 10],
    buttons: i32,
    mouse: (i32, i32),
    turnheld: i32,
    forwardmove: [i32; 2],
    sidemove: [i32; 2],
}

impl Default for Input {
    fn default() -> Self {
        Input {
            keydown: [false; 256],
            keys: BINDINGS.map(|b| b.1),
            buttons: 0,
            mouse: (0, 0),
            turnheld: 0,
            forwardmove: [25, 50],
            sidemove: [24, 40],
        }
    }
}

impl Input {
    pub fn clear(&mut self) {
        self.keydown = [false; 256];
        self.buttons = 0;
        self.mouse = (0, 0);
    }
    pub fn set_turbo(&mut self, scale: i32) {
        for v in self.forwardmove.iter_mut().chain(&mut self.sidemove) {
            *v = *v * scale / 100;
        }
    }
}

impl Game {
    /// D_ProcessEvents for one event: the menu first, then the game.
    pub fn post_event(&mut self, ev: Event) {
        if !self.m_responder(ev) {
            self.g_responder(ev);
        }
    }

    fn g_responder(&mut self, ev: Event) {
        let keydown = match ev {
            Event::Key { down: true, key } => Some(key),
            _ => None,
        };
        let level = self.gamestate == Gs::Level;
        if level && keydown == Some(KEY_F12) && (self.singledemo || self.deathmatch == 0) {
            loop {
                self.displayplayer = (self.displayplayer + 1) & 3;
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                    return;
                }
            }
        }
        if self.gameaction == Ga::Nothing
            && !self.singledemo
            && (self.demoplayback || self.gamestate == Gs::DemoScreen)
        {
            if keydown.is_some() || matches!(ev, Event::Mouse { buttons, .. } if buttons != 0) {
                self.m_start_control_panel();
            }
            return;
        }
        if let (true, Event::Key { down, key }) = (level, ev) {
            if down {
                if key == KEY_ENTER {
                    self.hu_refresh();
                    return;
                }
                self.st_key(key);
            }
            if self.am_responder(down, key) {
                return;
            }
        }
        if self.gamestate == Gs::Finale && keydown.is_some() && self.f_responder() {
            return;
        }
        match ev {
            Event::Key { down: true, key: KEY_PAUSE } => self.sendpause = true,
            Event::Key { down, key } => self.input.keydown[key as usize] = down,
            Event::Mouse { buttons, dx, dy } => {
                let s = self.opts.mouse_sens + 5;
                self.input.buttons = buttons;
                self.input.mouse = (dx * s / 10, dy * s / 10);
            }
        }
    }

    /// G_BuildTiccmd
    pub fn build_ticcmd(&mut self) -> Ticcmd {
        let i = &mut self.input;
        let k = |n: usize| i.keydown[i.keys[n] as usize];
        let (right, left) = (k(0), k(1));
        let strafe = k(8) || i.buttons & 2 != 0;
        let speed = k(9) as usize;
        let (mut forward, mut side, mut turn) = (0i32, 0i32, 0i32);
        let held = if right || left { i.turnheld + 1 } else { 0 };
        let tspeed = if held < 6 { 320 } else { [640, 1280][speed] };
        let dir = right as i32 - left as i32;
        if strafe {
            side += dir * i.sidemove[speed];
        } else {
            turn -= dir * tspeed;
        }
        forward += (k(2) as i32 - k(3) as i32) * i.forwardmove[speed];
        side += (k(5) as i32 - k(4) as i32) * i.sidemove[speed];
        let mut c = Ticcmd::default();
        if k(6) || i.buttons & 1 != 0 {
            c.buttons |= BT_ATTACK;
        }
        if k(7) {
            c.buttons |= BT_USE;
        }
        if let Some(w) = (0..8u8).find(|w| i.keydown[(b'1' + w) as usize]) {
            c.buttons |= BT_CHANGE | (w << 3);
        }
        if i.buttons & 4 != 0 {
            forward += i.forwardmove[speed];
        }
        i.turnheld = held;
        forward += i.mouse.1;
        if strafe {
            side += i.mouse.0 * 2;
        } else {
            turn -= i.mouse.0 * 8;
        }
        i.mouse = (0, 0);
        let max = i.forwardmove[1];
        c.forwardmove = forward.min(max).max(-max) as i8;
        c.sidemove = side.min(max).max(-max) as i8;
        c.angleturn = turn as i16;
        if std::mem::take(&mut self.sendpause) {
            c.buttons = BT_SPECIAL | 1;
        }
        if std::mem::take(&mut self.sendsave) {
            c.buttons = BT_SPECIAL | 2 | ((self.savegameslot as u8) << 2);
        }
        c
    }
}
