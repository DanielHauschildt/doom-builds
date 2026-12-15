//! Keys, mouse and the making of commands (spec chapter 01 section 2).
use crate::game::*;

pub const KEY_RIGHT: u8 = 0xae;
pub const KEY_LEFT: u8 = 0xac;
pub const KEY_UP: u8 = 0xad;
pub const KEY_DOWN: u8 = 0xaf;
pub const KEY_ESCAPE: u8 = 27;
pub const KEY_ENTER: u8 = 13;
pub const KEY_TAB: u8 = 9;
pub const KEY_BACKSPACE: u8 = 0x7f;
pub const KEY_PAUSE: u8 = 0xff;
pub const KEY_RSHIFT: u8 = 0xb6;
pub const KEY_RCTRL: u8 = 0x9d;
pub const KEY_RALT: u8 = 0xb8;
pub const KEY_F1: u8 = 0xbb;
pub const KEY_F11: u8 = 0xd7;
pub const KEY_F12: u8 = 0xd8;

/// Key code for a keyboard number (scan code).
pub fn key_of_scancode(n: i32) -> u8 {
    const PLAIN: &[u8] = b"\0\x1b1234567890-=\x7f\tqwertyuiop[]\r\0asdfghjkl;'`\0\\zxcvbnm,./";
    match n {
        29 => KEY_RCTRL,
        42 | 54 => KEY_RSHIFT,
        0..=53 => PLAIN[n as usize],
        55 => b'*',
        56 => KEY_RALT,
        57 => b' ',
        58 => 0xba,
        59..=68 => KEY_F1 + (n - 59) as u8,
        69 => KEY_PAUSE,
        70 => 0xc6,
        71 => 0xc7,
        72 => KEY_UP,
        73 => 0xc9,
        74 => b'-',
        75 => KEY_LEFT,
        76 => b'5',
        77 => KEY_RIGHT,
        78 => b'+',
        79 => 0xcf,
        80 => KEY_DOWN,
        81 => 0xd1,
        82 => 0xd2,
        83 => 0xd3,
        87 => KEY_F11,
        88 => KEY_F12,
        126 => 0xfe,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Down(u8),
    Up(u8),
    /// buttons, movement right, movement forward
    Mouse(i32, i32, i32),
}

#[derive(Default, Clone, Copy)]
struct Click { state: bool, time: i32, count: i32 }

pub struct Input {
    keys: [bool; 256],
    mousebuttons: i32,
    mousex: i32,
    mousey: i32,
    turnheld: i32,
    carry: i16,
    pub sendpause: bool,
    /// slot of a game that is to be saved
    pub sendsave: Option<i32>,
    nextweapon: i32,
    clicks: [Click; 2],
    pub turbo: [i32; 4],
}

impl Default for Input {
    fn default() -> Input {
        Input {
            keys: [false; 256], mousebuttons: 0, mousex: 0, mousey: 0, turnheld: 0, carry: 0, sendpause: false, sendsave: None,
            nextweapon: 0, clicks: Default::default(), turbo: [25, 50, 24, 40],
        }
    }
}

impl Input {
    pub fn clear(&mut self) {
        self.keys = [false; 256];
        self.mousebuttons = 0;
        self.mousex = 0;
        self.mousey = 0;
        self.sendpause = false;
        self.sendsave = None;
    }
    pub fn key_down(&self, k: u8) -> bool {
        k != 0 && self.keys[k as usize]
    }
}

impl Game {
    /// Gives a report to the first one that uses it.
    pub fn responder(&mut self, ev: Event) {
        if self.m_responder(ev) {
            return;
        }
        if let Event::Down(k) = ev {
            if self.phase == Phase::Level && k == self.cfg.key("key_spy") && (self.singledemo || self.deathmatch == 0) {
                loop {
                    self.displayplayer = (self.displayplayer + 1) & 3;
                    if self.ingame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                        return;
                    }
                }
            }
        }
        if self.pending == Pending::Nothing && !self.singledemo && (self.demoplayback || self.phase == Phase::Demo) {
            if matches!(ev, Event::Down(_)) || matches!(ev, Event::Mouse(b, _, _) if b != 0) {
                self.m_start_control();
            }
            return;
        }
        match self.phase {
            Phase::Level => {
                let (k, down) = match ev {
                    Event::Down(k) => (k, true),
                    Event::Up(k) => (k, false),
                    _ => (0, false),
                };
                if k != 0 {
                    if self.hu_responder(k, down) {
                        return;
                    }
                    if down {
                        self.cheat_key(k);
                    }
                    if self.am_responder(k, down) {
                        return;
                    }
                }
            }
            Phase::Finale => {
                if self.f_responder(matches!(ev, Event::Down(_))) {
                    return;
                }
            }
            _ => {}
        }
        match ev {
            Event::Down(k) => {
                if k == self.cfg.key("key_pause") {
                    self.input.sendpause = true;
                } else {
                    if k != 0 && k == self.cfg.key("key_prevweapon") {
                        self.input.nextweapon = -1;
                    } else if k != 0 && k == self.cfg.key("key_nextweapon") {
                        self.input.nextweapon = 1;
                    }
                    self.input.keys[k as usize] = true;
                }
            }
            Event::Up(k) => self.input.keys[k as usize] = false,
            Event::Mouse(b, x, y) => {
                let old = self.input.mousebuttons;
                let pressed = b & !old;
                for (n, d) in [("mouseb_prevweapon", -1), ("mouseb_nextweapon", 1)] {
                    let v = self.cfg.num(n);
                    if v >= 0 && pressed & (1 << v) != 0 {
                        self.input.nextweapon = d;
                    }
                }
                let s = self.cfg.num("mouse_sensitivity") + 5;
                self.input.mousebuttons = b;
                self.input.mousex = x * s / 10;
                self.input.mousey = y * s / 10;
            }
        }
    }

    fn can_choose(&self, w: usize) -> bool {
        let p = &self.players[self.consoleplayer];
        if w == WP_SUPERSHOTGUN && self.mission == Mission::Doom {
            return false;
        }
        if (w == WP_PLASMA || w == WP_BFG) && self.edition == Edition::Shareware {
            return false;
        }
        if !p.weaponowned[w] {
            return false;
        }
        !(w == WP_FIST && p.weaponowned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0)
    }

    /// Makes the local player's next command.
    pub fn build_cmd(&mut self) -> Cmd {
        let mut c = Cmd::default();
        let key = |g: &Game, n: &str| g.input.key_down(g.cfg.key(n));
        let but = |g: &Game, n: &str| {
            let b = g.cfg.num(n);
            (0..31).contains(&b) && g.input.mousebuttons & (1 << b) != 0
        };
        let strafe = key(self, "key_strafe") || but(self, "mouseb_strafe");
        let run = key(self, "key_speed") || but(self, "mouseb_speed") || self.cfg.num("joyb_speed") >= 20;
        let (mut fwd, mut side) = (0i32, 0i32);
        let [f0, f1, s0, s1] = self.input.turbo;
        let (fs, ss) = if run { (f1, s1) } else { (f0, s0) };
        let left = key(self, "key_left") || but(self, "mouseb_turnleft");
        let right = key(self, "key_right") || but(self, "mouseb_turnright");
        self.input.turnheld = if left || right { self.input.turnheld + 1 } else { 0 };
        let ts = if self.input.turnheld < 6 { 320 } else if run { 1280 } else { 640 };
        let mut turn = 0i32;
        if strafe {
            side += ss * (right as i32 - left as i32);
        } else {
            turn += ts * (left as i32 - right as i32);
        }
        if key(self, "key_up") {
            fwd += fs;
        }
        if key(self, "key_down") {
            fwd -= fs;
        }
        if key(self, "key_strafeleft") || but(self, "mouseb_strafeleft") {
            side -= ss;
        }
        if key(self, "key_straferight") || but(self, "mouseb_straferight") {
            side += ss;
        }
        c.chat = self.chat_char();
        if key(self, "key_fire") || but(self, "mouseb_fire") {
            c.buttons |= BT_ATTACK;
        }
        if key(self, "key_use") || but(self, "mouseb_use") {
            c.buttons |= BT_USE;
            self.input.clicks[0].count = 0;
        }
        let want = std::mem::take(&mut self.input.nextweapon);
        if want != 0 && self.phase == Phase::Level {
            const ORDER: [(usize, u8); 9] = [(0, 0), (7, 0), (1, 1), (2, 2), (8, 2), (3, 3), (4, 4), (5, 5), (6, 6)];
            let p = &self.players[self.consoleplayer];
            let cur = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
            let start = ORDER.iter().position(|o| o.0 == cur).unwrap_or(0);
            let mut i = start;
            loop {
                i = (i as i32 + want + 9) as usize % 9;
                if i == start || self.can_choose(ORDER[i].0) {
                    break;
                }
            }
            c.buttons |= BT_CHANGE | (ORDER[i].1 << 3);
        } else {
            for i in 0..8u8 {
                if key(self, &format!("key_weapon{}", i + 1)) {
                    c.buttons |= BT_CHANGE | (i << 3);
                    break;
                }
            }
        }
        if but(self, "mouseb_forward") {
            fwd += fs;
        }
        if but(self, "mouseb_backward") {
            fwd -= fs;
        }
        if self.cfg.num("dclick_use") != 0 {
            for (i, n) in ["mouseb_forward", "mouseb_strafe"].iter().enumerate() {
                let now = but(self, n);
                let k = &mut self.input.clicks[i];
                if now != k.state && k.time > 1 {
                    k.state = now;
                    if now {
                        k.count += 1;
                    }
                    if k.count == 2 {
                        c.buttons |= BT_USE;
                        k.count = 0;
                    } else {
                        k.time = 0;
                    }
                } else {
                    k.time += 1;
                    if k.time > 20 {
                        k.count = 0;
                        k.state = false;
                    }
                }
            }
        }
        fwd += self.input.mousey;
        if strafe {
            side += self.input.mousex * 2;
        } else {
            turn -= self.input.mousex * 8;
        }
        self.input.mousex = 0;
        self.input.mousey = 0;
        c.forward = fwd.clamp(-f1, f1) as i8;
        c.side = side.clamp(-f1, f1) as i8;
        c.turn = turn as i16;
        if self.input.sendpause {
            self.input.sendpause = false;
            c.buttons = BT_SPECIAL | 1;
        }
        if let Some(s) = self.input.sendsave.take() {
            c.buttons = BT_SPECIAL | 2 | (s << 2) as u8;
        }
        if self.demorecording || self.params.shorttics {
            let want = c.turn.wrapping_add(self.input.carry);
            c.turn = (want.wrapping_add(128) as u16 & 0xff00) as i16;
            self.input.carry = want.wrapping_sub(c.turn);
        }
        c
    }
}
