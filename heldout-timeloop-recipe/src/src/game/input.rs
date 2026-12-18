//! Input events, settings and making commands (chapter 01 §2, §8).
use super::*;

// Key codes: printable keys are their lower-case ASCII code.
pub const KEY_RIGHTARROW: i32 = 0xae;
pub const KEY_LEFTARROW: i32 = 0xac;
pub const KEY_UPARROW: i32 = 0xad;
pub const KEY_DOWNARROW: i32 = 0xaf;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_TAB: i32 = 9;
pub const KEY_F1: i32 = 0x80 + 0x3b;
pub const KEY_F2: i32 = 0x80 + 0x3c;
pub const KEY_F3: i32 = 0x80 + 0x3d;
pub const KEY_F4: i32 = 0x80 + 0x3e;
pub const KEY_F5: i32 = 0x80 + 0x3f;
pub const KEY_F6: i32 = 0x80 + 0x40;
pub const KEY_F7: i32 = 0x80 + 0x41;
pub const KEY_F8: i32 = 0x80 + 0x42;
pub const KEY_F9: i32 = 0x80 + 0x43;
pub const KEY_F10: i32 = 0x80 + 0x44;
pub const KEY_F11: i32 = 0x80 + 0x57;
pub const KEY_F12: i32 = 0x80 + 0x58;
pub const KEY_BACKSPACE: i32 = 0x7f;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_EQUALS: i32 = 0x3d;
pub const KEY_MINUS: i32 = 0x2d;
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
pub const KEY_CAPSLOCK: i32 = 0x80 + 0x3a;
pub const KEY_SCRLCK: i32 = 0x80 + 0x46;
pub const KEY_HOME: i32 = 0x80 + 0x47;
pub const KEY_END: i32 = 0x80 + 0x4f;
pub const KEY_PGUP: i32 = 0x80 + 0x49;
pub const KEY_PGDN: i32 = 0x80 + 0x51;
pub const KEY_INS: i32 = 0x80 + 0x52;
pub const KEY_DEL: i32 = 0x80 + 0x53;
pub const KEY_PRTSCR: i32 = 0x80 + 0x59;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    /// buttons bit mask (bit 0 left, 1 right, 2 middle), movement right, movement forward
    Mouse { buttons: i32, dx: i32, dy: i32 },
    /// buttons bit mask, x and y axis (-1, 0, 1)
    Joystick { buttons: i32, x: i32, y: i32 },
}

#[derive(Clone)]
pub struct Settings {
    pub mouse_sensitivity: i32,
    pub show_messages: bool,
    pub key_right: i32,
    pub key_left: i32,
    pub key_up: i32,
    pub key_down: i32,
    pub key_strafeleft: i32,
    pub key_straferight: i32,
    pub key_fire: i32,
    pub key_use: i32,
    pub key_strafe: i32,
    pub key_speed: i32,
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
    pub use_mouse: bool,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouseb_speed: i32,
    pub mouseb_strafeleft: i32,
    pub mouseb_straferight: i32,
    pub mouseb_turnleft: i32,
    pub mouseb_turnright: i32,
    pub mouseb_backward: i32,
    pub mouseb_use: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub use_joystick: bool,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub joyb_strafeleft: i32,
    pub joyb_straferight: i32,
    pub joyb_prevweapon: i32,
    pub joyb_nextweapon: i32,
    pub dclick_use: bool,
    /// size of the view, 3 to 11
    pub screenblocks: i32,
    /// 0 high, 1 low
    pub detaillevel: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
    pub pitchshift: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mouse_sensitivity: 5,
            show_messages: true,
            key_right: KEY_RIGHTARROW,
            key_left: KEY_LEFTARROW,
            key_up: KEY_UPARROW,
            key_down: KEY_DOWNARROW,
            key_strafeleft: ',' as i32,
            key_straferight: '.' as i32,
            key_fire: KEY_RCTRL,
            key_use: ' ' as i32,
            key_strafe: KEY_RALT,
            key_speed: KEY_RSHIFT,
            key_pause: KEY_PAUSE,
            key_spy: KEY_F12,
            key_demo_quit: 'q' as i32,
            key_weapon: ['1' as i32, '2' as i32, '3' as i32, '4' as i32, '5' as i32, '6' as i32, '7' as i32, '8' as i32],
            key_prevweapon: 0,
            key_nextweapon: 0,
            use_mouse: true,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouseb_speed: 3,
            mouseb_strafeleft: -1,
            mouseb_straferight: -1,
            mouseb_turnleft: -1,
            mouseb_turnright: -1,
            mouseb_backward: -1,
            mouseb_use: -1,
            mouseb_prevweapon: -1,
            mouseb_nextweapon: -1,
            use_joystick: false,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            joyb_strafeleft: -1,
            joyb_straferight: -1,
            joyb_prevweapon: -1,
            joyb_nextweapon: -1,
            dclick_use: true,
            screenblocks: 9,
            detaillevel: 0,
            usegamma: 0,
            chatmacros: [
                "No".into(),
                "I'm ready to kick butt!".into(),
                "I'm OK.".into(),
                "I'm not looking too good!".into(),
                "Help!".into(),
                "You suck!".into(),
                "Next time, scumbag...".into(),
                "Come here!".into(),
                "I'll take care of it.".into(),
                "Yes".into(),
            ],
            pitchshift: false,
        }
    }
}

#[derive(Clone, Default)]
pub struct InputState {
    pub gamekeydown: Vec<bool>,
    pub mousebuttons: i32,
    pub joybuttons: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub turnheld: i32,
    pub dclickstate: bool,
    pub dclicktime: i32,
    pub dclicks: i32,
    pub dclickstate2: bool,
    pub dclicktime2: i32,
    pub dclicks2: i32,
    pub next_weapon: i32,
    pub demo_quit: bool,
    /// chat letters waiting to be sent
    pub chat_queue: std::collections::VecDeque<u8>,
}

impl InputState {
    pub fn clear_held(&mut self) {
        self.gamekeydown = vec![false; 256];
        self.mousebuttons = 0;
        self.joybuttons = 0;
        self.mousex = 0;
        self.mousey = 0;
        self.joyxmove = 0;
        self.joyymove = 0;
    }
    pub fn demo_quit_held(&self) -> bool {
        self.demo_quit
    }
    pub fn key(&self, k: i32) -> bool {
        k > 0 && (k as usize) < self.gamekeydown.len() && self.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        b >= 0 && self.mousebuttons & (1 << b) != 0
    }
    fn jb(&self, b: i32) -> bool {
        b >= 0 && self.joybuttons & (1 << b) != 0
    }
}

const WEAPON_ORDER: [(i32, i32); 9] = [
    (WP_FIST, 0),
    (WP_CHAINSAW, 0),
    (WP_PISTOL, 1),
    (WP_SHOTGUN, 2),
    (WP_SUPERSHOTGUN, 2),
    (WP_CHAINGUN, 3),
    (WP_MISSILE, 4),
    (WP_PLASMA, 5),
    (WP_BFG, 6),
];

impl Game {
    /// Chapter 01 §2.2: who gets a report. Returns true if used.
    pub fn responder(&mut self, ev: Event) -> bool {
        if self.input.gamekeydown.len() < 256 {
            self.input.gamekeydown = vec![false; 256];
        }
        if self.m_responder(ev) {
            return true;
        }
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev {
                if k == self.settings.key_spy && (self.deathmatch == 0 || self.singledemo) {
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
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } => buttons != 0,
                _ => false,
            };
            if open {
                self.m_start_control_panel();
                return true;
            }
            return false;
        }
        if self.gamestate == GameState::Level {
            if self.hu_responder(ev) {
                return true;
            }
            self.cheat_responder(ev);
            if self.am_responder(ev) {
                return true;
            }
        }
        if self.gamestate == GameState::Finale && self.f_responder(ev) {
            return true;
        }
        match ev {
            Event::KeyDown(k) => {
                if k == self.settings.key_pause {
                    self.sendpause = true;
                    return true;
                }
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = true;
                }
                if k == self.settings.key_demo_quit {
                    self.input.demo_quit = true;
                }
                if k == self.settings.key_prevweapon && k != 0 {
                    self.input.next_weapon = -1;
                } else if k == self.settings.key_nextweapon && k != 0 {
                    self.input.next_weapon = 1;
                }
                true
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = false;
                }
                if k == self.settings.key_demo_quit {
                    self.input.demo_quit = false;
                }
                false
            }
            Event::Mouse { buttons, dx, dy } => {
                let s = &self.settings;
                let newly = buttons & !self.input.mousebuttons;
                if s.mouseb_prevweapon >= 0 && newly & (1 << s.mouseb_prevweapon) != 0 {
                    self.input.next_weapon = -1;
                } else if s.mouseb_nextweapon >= 0 && newly & (1 << s.mouseb_nextweapon) != 0 {
                    self.input.next_weapon = 1;
                }
                self.input.mousebuttons = buttons;
                self.input.mousex = dx * (self.settings.mouse_sensitivity + 5) / 10;
                self.input.mousey = dy * (self.settings.mouse_sensitivity + 5) / 10;
                true
            }
            Event::Joystick { buttons, x, y } => {
                let s = &self.settings;
                let newly = buttons & !self.input.joybuttons;
                if s.joyb_prevweapon >= 0 && newly & (1 << s.joyb_prevweapon) != 0 {
                    self.input.next_weapon = -1;
                } else if s.joyb_nextweapon >= 0 && newly & (1 << s.joyb_nextweapon) != 0 {
                    self.input.next_weapon = 1;
                }
                self.input.joybuttons = buttons;
                self.input.joyxmove = x;
                self.input.joyymove = y;
                true
            }
        }
    }

    fn weapon_selectable(&self, w: i32) -> bool {
        let p = &self.players[self.consoleplayer];
        if !p.weaponowned[w as usize] {
            return false;
        }
        if w == WP_SUPERSHOTGUN && self.mode != Mode::Commercial {
            return false;
        }
        if (w == WP_PLASMA || w == WP_BFG) && self.mode == Mode::Shareware {
            return false;
        }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
            return false;
        }
        true
    }

    /// Chapter 01 §2.5: make the local player's command.
    pub fn build_ticcmd(&mut self) -> TicCmd {
        if self.input.gamekeydown.len() < 256 {
            self.input.gamekeydown = vec![false; 256];
        }
        let mut cmd = TicCmd::default();
        cmd.consistancy = self.consistancy[self.consoleplayer][(self.maketic as usize) % 128];
        let s = self.settings.clone();
        let inp = &self.input;
        let strafe = inp.key(s.key_strafe) || inp.mb(s.mouseb_strafe) || inp.jb(s.joyb_strafe);
        let speed = (inp.key(s.key_speed) || inp.jb(s.joyb_speed) || inp.mb(s.mouseb_speed) || s.joyb_speed >= 20) as usize;
        let turnkey = inp.key(s.key_right) || inp.key(s.key_left) || inp.mb(s.mouseb_turnleft) || inp.mb(s.mouseb_turnright);
        let mut forward = 0i32;
        let mut side = 0i32;
        let ticdup = self.ticdup.max(1);
        if self.input.joyxmove < 0 || self.input.joyxmove > 0 || turnkey {
            self.input.turnheld += ticdup;
        } else {
            self.input.turnheld = 0;
        }
        let tspeed = if self.input.turnheld < 6 { 2 } else { speed };
        const ANGLETURN: [i32; 3] = [640, 1280, 320];
        let inp = &self.input;
        let right = inp.key(s.key_right) || inp.mb(s.mouseb_turnright);
        let left = inp.key(s.key_left) || inp.mb(s.mouseb_turnleft);
        let mut angleturn = 0i32;
        if strafe {
            if right {
                side += self.sidemove[speed];
            }
            if left {
                side -= self.sidemove[speed];
            }
            if inp.joyxmove > 0 {
                side += self.sidemove[speed];
            }
            if inp.joyxmove < 0 {
                side -= self.sidemove[speed];
            }
        } else {
            if right {
                angleturn -= ANGLETURN[tspeed];
            }
            if left {
                angleturn += ANGLETURN[tspeed];
            }
            if inp.joyxmove > 0 {
                angleturn -= ANGLETURN[tspeed];
            }
            if inp.joyxmove < 0 {
                angleturn += ANGLETURN[tspeed];
            }
        }
        if inp.key(s.key_up) {
            forward += self.forwardmove[speed];
        }
        if inp.key(s.key_down) || inp.mb(s.mouseb_backward) {
            forward -= self.forwardmove[speed];
        }
        if inp.joyymove < 0 {
            forward += self.forwardmove[speed];
        }
        if inp.joyymove > 0 {
            forward -= self.forwardmove[speed];
        }
        if inp.key(s.key_straferight) || inp.jb(s.joyb_straferight) || inp.mb(s.mouseb_straferight) {
            side += self.sidemove[speed];
        }
        if inp.key(s.key_strafeleft) || inp.jb(s.joyb_strafeleft) || inp.mb(s.mouseb_strafeleft) {
            side -= self.sidemove[speed];
        }
        cmd.chatchar = self.input.chat_queue.pop_front().unwrap_or(0);
        let inp = &self.input;
        if inp.key(s.key_fire) || inp.mb(s.mouseb_fire) || inp.jb(s.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        let usebtn = inp.key(s.key_use) || inp.jb(s.joyb_use) || inp.mb(s.mouseb_use);
        if usebtn {
            cmd.buttons |= BT_USE;
            self.input.dclicks = 0;
        }
        // weapon
        if self.input.next_weapon != 0 && self.gamestate == GameState::Level && !self.demoplayback {
            let p = &self.players[self.consoleplayer];
            let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
            let start = WEAPON_ORDER.iter().position(|&(w, _)| w == cur).unwrap_or(0) as i32;
            let mut i = start;
            let dir = self.input.next_weapon;
            loop {
                i = (i + dir).rem_euclid(9);
                if i == start || self.weapon_selectable(WEAPON_ORDER[i as usize].0) {
                    break;
                }
            }
            cmd.buttons |= BT_CHANGE;
            cmd.buttons |= (WEAPON_ORDER[i as usize].1 as u8) << BT_WEAPONSHIFT;
        } else {
            for i in 0..8 {
                if self.input.key(s.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE;
                    cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                    break;
                }
            }
        }
        self.input.next_weapon = 0;
        let inp = &self.input;
        if inp.mb(s.mouseb_forward) {
            forward += self.forwardmove[speed];
        }
        if s.dclick_use {
            // forward button double click
            let bstate = inp.mb(s.mouseb_forward);
            let inp = &mut self.input;
            if bstate != inp.dclickstate && inp.dclicktime > 1 {
                inp.dclickstate = bstate;
                if bstate {
                    inp.dclicks += 1;
                }
                if inp.dclicks == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks = 0;
                } else {
                    inp.dclicktime = 0;
                }
            } else {
                inp.dclicktime += ticdup;
                if inp.dclicktime > 20 {
                    inp.dclicks = 0;
                    inp.dclickstate = false;
                }
            }
            let bstate2 = self.input.mb(s.mouseb_strafe) || self.input.jb(s.joyb_strafe);
            let inp = &mut self.input;
            if bstate2 != inp.dclickstate2 && inp.dclicktime2 > 1 {
                inp.dclickstate2 = bstate2;
                if bstate2 {
                    inp.dclicks2 += 1;
                }
                if inp.dclicks2 == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks2 = 0;
                } else {
                    inp.dclicktime2 = 0;
                }
            } else {
                inp.dclicktime2 += ticdup;
                if inp.dclicktime2 > 20 {
                    inp.dclicks2 = 0;
                    inp.dclickstate2 = false;
                }
            }
        }
        forward += self.input.mousey;
        if strafe {
            side += self.input.mousex * 2;
        } else {
            angleturn -= self.input.mousex * 8;
        }
        self.input.mousex = 0;
        self.input.mousey = 0;
        let maxplmove = self.forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if self.sendsave {
            self.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if self.demorecording || self.shorttics || self.timeloop.active {
            let desired = (cmd.angleturn as i16).wrapping_add(self.turn_carry);
            let rounded = ((desired as i32 + 128) & 0xff00) as i16;
            self.turn_carry = desired.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }
}
