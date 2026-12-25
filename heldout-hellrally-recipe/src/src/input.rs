//! Chapter 01 §2: turning held keys, mouse and buttons into commands. No SDL here.
use crate::game::*;
use crate::ui::keys::*;

pub struct Bindings {
    pub right: i32,
    pub left: i32,
    pub up: i32,
    pub down: i32,
    pub strafeleft: i32,
    pub straferight: i32,
    pub fire: i32,
    pub use_: i32,
    pub strafe: i32,
    pub speed: i32,
    pub pause: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouse_sensitivity: i32,
    pub dclick_use: bool,
}

impl Default for Bindings {
    fn default() -> Self {
        Bindings {
            right: RIGHT,
            left: LEFT,
            up: UP,
            down: DOWN,
            strafeleft: b',' as i32,
            straferight: b'.' as i32,
            fire: RCTRL,
            use_: b' ' as i32,
            strafe: RALT,
            speed: RSHIFT,
            pause: PAUSE,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouse_sensitivity: 5,
            dclick_use: true,
        }
    }
}

pub struct Input {
    pub keys: [bool; 256],
    pub mousebuttons: [bool; 3],
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub pause_request: bool,
    pub b: Bindings,
    dclick_state: bool,
    dclick_time: i32,
    dclick_count: i32,
    dclick_state2: bool,
    dclick_time2: i32,
    dclick_count2: i32,
    turn_carry: i16,
    pub turbo: i32,
    /// weapon keys 1..8 are read but racers have no weapons
    pub weapon_keys: bool,
    /// test driver: a command to use instead of the keys
    pub auto: Option<TicCmd>,
}

impl Input {
    pub fn new() -> Input {
        Input {
            keys: [false; 256],
            mousebuttons: [false; 3],
            mousex: 0,
            mousey: 0,
            turnheld: 0,
            pause_request: false,
            b: Bindings::default(),
            dclick_state: false,
            dclick_time: 0,
            dclick_count: 0,
            dclick_state2: false,
            dclick_time2: 0,
            dclick_count2: 0,
            turn_carry: 0,
            turbo: 100,
            weapon_keys: true,
            auto: None,
        }
    }

    pub fn mousebuttons_reset_if_none(&mut self) {}

    pub fn clear(&mut self) {
        self.keys = [false; 256];
        self.mousebuttons = [false; 3];
        self.mousex = 0;
        self.mousey = 0;
        self.pause_request = false;
    }

    /// §2.2 step 6
    pub fn responder(&mut self, ev: Event) -> bool {
        match ev {
            Event::KeyDown(k) => {
                if k == self.b.pause {
                    self.pause_request = true;
                    return true;
                }
                if (0..256).contains(&k) {
                    self.keys[k as usize] = true;
                }
                true
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.keys[k as usize] = false;
                }
                false
            }
            Event::Mouse { buttons, dx, dy } => {
                for i in 0..3 {
                    self.mousebuttons[i] = buttons & (1 << i) != 0;
                }
                self.mousex = dx * (self.b.mouse_sensitivity + 5) / 10;
                self.mousey = dy * (self.b.mouse_sensitivity + 5) / 10;
                true
            }
            Event::Quit => false,
        }
    }

    fn key(&self, k: i32) -> bool {
        (0..256).contains(&k) && self.keys[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        (0..3).contains(&b) && self.mousebuttons[b as usize]
    }

    /// §2.5
    pub fn build_cmd(&mut self, round_turn: bool) -> TicCmd {
        let mut cmd = TicCmd::default();
        let fwd = [25 * self.turbo / 100, 50 * self.turbo / 100];
        let side = [24 * self.turbo / 100, 40 * self.turbo / 100];
        let speed = self.key(self.b.speed) as usize;
        let strafe = self.key(self.b.strafe) || self.mb(self.b.mouseb_strafe);
        let right = self.key(self.b.right);
        let left = self.key(self.b.left);
        if right || left {
            self.turnheld += 1;
        } else {
            self.turnheld = 0;
        }
        let turnval: i32 = if self.turnheld < 6 { 320 } else if speed == 1 { 1280 } else { 640 };
        let mut forward = 0i32;
        let mut sidem = 0i32;
        let mut turn = 0i32;
        if strafe {
            if right {
                sidem += side[speed];
            }
            if left {
                sidem -= side[speed];
            }
        } else {
            if right {
                turn -= turnval;
            }
            if left {
                turn += turnval;
            }
        }
        if self.key(self.b.up) {
            forward += fwd[speed];
        }
        if self.key(self.b.down) {
            forward -= fwd[speed];
        }
        if self.key(self.b.straferight) {
            sidem += side[speed];
        }
        if self.key(self.b.strafeleft) {
            sidem -= side[speed];
        }
        if self.key(self.b.fire) || self.mb(self.b.mouseb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if self.key(self.b.use_) {
            cmd.buttons |= BT_USE;
            self.dclick_count = 0;
        }
        if self.weapon_keys {
            for i in 0..8 {
                if self.key(b'1' as i32 + i) {
                    cmd.buttons |= BT_CHANGE | ((i as u8) << 3);
                    break;
                }
            }
        }
        if self.mb(self.b.mouseb_forward) {
            forward += fwd[speed];
        }
        if self.b.dclick_use {
            let bstate = self.mb(self.b.mouseb_forward);
            if bstate != self.dclick_state && self.dclick_time > 1 {
                self.dclick_state = bstate;
                if bstate {
                    self.dclick_count += 1;
                }
                if self.dclick_count == 2 {
                    cmd.buttons |= BT_USE;
                    self.dclick_count = 0;
                } else {
                    self.dclick_time = 0;
                }
            } else {
                self.dclick_time += 1;
                if self.dclick_time > 20 {
                    self.dclick_count = 0;
                    self.dclick_state = false;
                }
            }
            let bstate2 = self.mb(self.b.mouseb_strafe);
            if bstate2 != self.dclick_state2 && self.dclick_time2 > 1 {
                self.dclick_state2 = bstate2;
                if bstate2 {
                    self.dclick_count2 += 1;
                }
                if self.dclick_count2 == 2 {
                    cmd.buttons |= BT_USE;
                    self.dclick_count2 = 0;
                } else {
                    self.dclick_time2 = 0;
                }
            } else {
                self.dclick_time2 += 1;
                if self.dclick_time2 > 20 {
                    self.dclick_count2 = 0;
                    self.dclick_state2 = false;
                }
            }
        }
        forward += self.mousey;
        if strafe {
            sidem += self.mousex * 2;
        } else {
            turn -= self.mousex * 8;
        }
        self.mousex = 0;
        self.mousey = 0;
        let max = fwd[1];
        forward = forward.clamp(-max, max);
        sidem = sidem.clamp(-max, max);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = sidem as i8;
        cmd.angleturn = turn as i16;
        if self.pause_request {
            self.pause_request = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if let Some(a) = self.auto.take() {
            cmd.forwardmove = a.forwardmove;
            cmd.angleturn = a.angleturn;
            cmd.buttons |= a.buttons;
        }
        if round_turn {
            let sum = cmd.angleturn.wrapping_add(self.turn_carry);
            let rounded = (((sum as i32 + 128) >> 8) << 8) as i16;
            self.turn_carry = sum.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }
}
