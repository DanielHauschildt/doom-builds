//! Chapter 01 §2: key events and ticcmd building (keyboard only).
use crate::game::*;

pub const KEY_RIGHT: u8 = 0xAE;
pub const KEY_LEFT: u8 = 0xAC;
pub const KEY_UP: u8 = 0xAD;
pub const KEY_DOWN: u8 = 0xAF;
pub const KEY_ESC: u8 = 27;
pub const KEY_ENTER: u8 = 13;
pub const KEY_TAB: u8 = 9;
pub const KEY_BACKSPACE: u8 = 127;
pub const KEY_PAUSE: u8 = 0xFF;
pub const KEY_SHIFT: u8 = 0x80 + 0x36;
pub const KEY_CTRL: u8 = 0x80 + 0x1D;
pub const KEY_ALT: u8 = 0x80 + 0x38;
pub const KEY_F1: u8 = 0x80 + 0x3B;
pub const KEY_F11: u8 = 0x80 + 0x57;
pub const KEY_F12: u8 = 0x80 + 0x58;

pub struct Input { pub down: [bool; 256], turnheld: i32, pub forward: [i32; 2], pub side: [i32; 2] }
impl Default for Input { fn default() -> Self { Input { down: [false; 256], turnheld: 0, forward: [0x19, 0x32], side: [0x18, 0x28] } } }
impl Input {
    pub fn clear(&mut self) { self.down = [false; 256]; }
    pub fn set_turbo(&mut self, scale: i32) {
        let s = scale.clamp(10, 400);
        for v in self.forward.iter_mut().chain(self.side.iter_mut()) { *v = *v * s / 100; }
    }
    fn build(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let d = |k: u8| self.down[k as usize];
        let sp = d(KEY_SHIFT) as usize;
        self.turnheld = if d(KEY_RIGHT) || d(KEY_LEFT) { self.turnheld + 1 } else { 0 };
        let ts = if self.turnheld < 6 { 2 } else { sp };
        let (mut f, mut s, mut a) = (0, 0, 0i32);
        let turn = d(KEY_RIGHT) as i32 - d(KEY_LEFT) as i32;
        if d(KEY_ALT) { s += turn * self.side[sp]; } else { a -= turn * [640, 1280, 320][ts]; }
        f += (d(KEY_UP) as i32 - d(KEY_DOWN) as i32) * self.forward[sp];
        s += (d(b'.') as i32 - d(b',') as i32) * self.side[sp];
        if d(KEY_CTRL) { cmd.buttons |= BT_ATTACK; }
        if d(b' ') { cmd.buttons |= BT_USE; }
        if let Some(i) = (0..8u8).find(|i| d(b'1' + i)) { cmd.buttons |= BT_CHANGE | (i << 3); }
        let m = self.forward[1];
        cmd.forwardmove = f.max(-m).min(m) as i8;
        cmd.sidemove = s.max(-m).min(m) as i8;
        cmd.angleturn = a as i16;
        cmd
    }
}
impl Game {
    /// G_BuildTiccmd for the local player.
    pub fn build_ticcmd(&mut self) {
        let mut c = self.input.build();
        if self.sendpause { self.sendpause = false; c.buttons = BT_SPECIAL | 1; }
        if self.sendsave { self.sendsave = false; c.buttons = BT_SPECIAL | 2 | ((self.savegameslot as u8) << 2); }
        self.netcmd = c;
    }
    /// D_ProcessEvents for one key event.
    pub fn key_event(&mut self, down: bool, key: u8) {
        if self.menu_responder(down, key) { return; }
        if self.gamestate == GameState::Level && down && key == KEY_F12 && (self.singledemo || self.deathmatch == 0) {
            loop {
                self.displayplayer = (self.displayplayer + 1) & 3;
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer { break; }
            }
            return;
        }
        if self.gameaction == GameAction::Nothing && !self.singledemo && (self.demoplayback || self.gamestate == GameState::DemoScreen) {
            if down { self.start_control_panel(); }
            return;
        }
        if self.gamestate == GameState::Level {
            if down && key == KEY_ENTER { self.ui.hu.reshow(); return; }
            if down { self.cheat_key(key); }
            if self.am_responder(down, key) { return; }
        }
        if self.gamestate == GameState::Finale && down && self.cast_responder() { return; }
        if down && key == KEY_PAUSE { self.sendpause = true; return; }
        self.input.down[key as usize] = down;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec01_ticcmds() {
        let mut i = Input::default();
        i.down[KEY_RIGHT as usize] = true;
        for _ in 0..5 { assert_eq!(i.build().angleturn, -320); }
        assert_eq!(i.build().angleturn, -640);
        i.down[KEY_SHIFT as usize] = true;
        assert_eq!(i.build().angleturn, -1280);
        i.down[KEY_UP as usize] = true; i.down[KEY_ALT as usize] = true; i.down[b'.' as usize] = true; i.down[b'3' as usize] = true;
        let c = i.build();
        assert_eq!((c.forwardmove, c.sidemove, c.buttons), (50, 50, 0x14));
    }
}
