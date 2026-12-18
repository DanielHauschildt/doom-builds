//! Routing of input reports (chapter 01 §2.2, variant §3.4, §5).
use super::defs::*;
use super::{Event, Game};

pub const SC_ESCAPE: i32 = 1;
pub const SC_MINUS: i32 = 12;
pub const SC_EQUALS: i32 = 13;
pub const SC_BACKSPACE: i32 = 14;
pub const SC_TAB: i32 = 15;
pub const SC_ENTER: i32 = 28;
pub const SC_CTRL: i32 = 29;
pub const SC_SHIFT: i32 = 54;
pub const SC_ALT: i32 = 56;
pub const SC_SPACE: i32 = 57;
pub const SC_F1: i32 = 59;
pub const SC_F10: i32 = 68;
pub const SC_F11: i32 = 87;
pub const SC_F12: i32 = 88;
pub const SC_UP: i32 = 72;
pub const SC_LEFT: i32 = 75;
pub const SC_RIGHT: i32 = 77;
pub const SC_DOWN: i32 = 80;

/// The character of a key, without shift (lower case), if it has one.
pub fn scancode_char(sc: i32) -> Option<u8> {
    const ROW: &[(i32, u8)] = &[
        (2, b'1'),
        (3, b'2'),
        (4, b'3'),
        (5, b'4'),
        (6, b'5'),
        (7, b'6'),
        (8, b'7'),
        (9, b'8'),
        (10, b'9'),
        (11, b'0'),
        (12, b'-'),
        (13, b'='),
        (16, b'q'),
        (17, b'w'),
        (18, b'e'),
        (19, b'r'),
        (20, b't'),
        (21, b'y'),
        (22, b'u'),
        (23, b'i'),
        (24, b'o'),
        (25, b'p'),
        (26, b'['),
        (27, b']'),
        (30, b'a'),
        (31, b's'),
        (32, b'd'),
        (33, b'f'),
        (34, b'g'),
        (35, b'h'),
        (36, b'j'),
        (37, b'k'),
        (38, b'l'),
        (39, b';'),
        (40, b'\''),
        (41, b'`'),
        (43, b'\\'),
        (44, b'z'),
        (45, b'x'),
        (46, b'c'),
        (47, b'v'),
        (48, b'b'),
        (49, b'n'),
        (50, b'm'),
        (51, b','),
        (52, b'.'),
        (53, b'/'),
        (55, b'*'),
        (57, b' '),
        (74, b'-'),
        (78, b'+'),
    ];
    ROW.iter().find(|&&(k, _)| k == sc).map(|&(_, c)| c)
}

impl Game {
    /// Handles one input report (chapter 01 §2.2).
    pub fn responder(&mut self, ev: Event) {
        // 1. the menu
        if self.menu_responder(ev) {
            return;
        }
        if ev == Event::Quit {
            return;
        }
        // 2. view key (used up, does nothing: variant §5) and F12
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev {
                if k == self.cfg.key_view {
                    return;
                }
                if k == self.cfg.key_spy && (self.deathmatch == 0 || self.singledemo) {
                    loop {
                        self.displayplayer = (self.displayplayer + 1) % MAXPLAYERS;
                        if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                            break;
                        }
                    }
                    return;
                }
            }
        }
        // 3. title loop
        if self.gameaction == GameAction::Nothing
            && !self.singledemo
            && (self.demo.playback || self.gamestate == GameState::DemoScreen)
        {
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse { buttons, .. } => buttons != 0,
                Event::Joystick { buttons, .. } => buttons != 0,
                _ => false,
            };
            if open {
                self.menu_start_control_panel();
            }
            return;
        }
        // 4. chat, cheats, automap
        if self.gamestate == GameState::Level {
            if self.hu_responder(ev) {
                return;
            }
            if self.st_responder(ev) {
                return;
            }
            if self.am_responder(ev) {
                return;
            }
        }
        // 5. finale
        if self.gamestate == GameState::Finale && self.f_responder(ev) {
            return;
        }
        // 6. the player's controls
        let c = &self.cfg;
        match ev {
            Event::KeyDown(k) => {
                if k == c.key_pause {
                    self.input.pause_req = true;
                    return;
                }
                if k == c.key_aimup || k == c.key_aimdown || k == c.key_aimleft || k == c.key_aimright {
                    self.input.mouse_aims = false;
                }
                if k > 0 && k == c.key_prevweapon {
                    self.input.next_weapon_req = -1;
                } else if k > 0 && k == c.key_nextweapon {
                    self.input.next_weapon_req = 1;
                }
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = true;
                }
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = false;
                }
            }
            Event::Mouse { buttons, dx, dy } => {
                let mut pressed = false;
                for b in 0..8 {
                    let down = buttons & (1 << b) != 0;
                    if down && !self.input.mousebuttons[b] {
                        pressed = true;
                        if b as i32 == c.mouseb_prevweapon {
                            self.input.next_weapon_req = -1;
                        } else if b as i32 == c.mouseb_nextweapon {
                            self.input.next_weapon_req = 1;
                        }
                    }
                    self.input.mousebuttons[b] = down;
                }
                let sens = c.mouse_sensitivity;
                self.input.mousex = dx * (sens + 5) / 10;
                self.input.mousey = dy * (sens + 5) / 10;
                if dx != 0 || dy != 0 || pressed {
                    self.input.mouse_aims = true;
                }
                self.input.pointer_col = (self.input.pointer_col + dx).clamp(0, 639);
                self.input.pointer_row = (self.input.pointer_row - dy).clamp(0, 335);
            }
            Event::Joystick { buttons, x, y } => {
                for b in 0..8 {
                    self.input.joybuttons[b] = buttons & (1 << b) != 0;
                }
                self.input.joyxmove = x;
                self.input.joyymove = y;
            }
            Event::Quit => {}
        }
    }
}
