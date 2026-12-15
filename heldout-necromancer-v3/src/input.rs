//! Keyboard/mouse state and G_BuildTiccmd, G_Responder (spec 01 §2).
use crate::game::*;
use crate::menu::*;

pub struct Input { keys: [bool; 256], turnheld: i32, pub mousebuttons: [bool; 3], mousex: i32, mousey: i32, pub sendpause: bool, pub sendsave: bool, pub sensitivity: i32 }
impl Default for Input {
    fn default() -> Input { Input { keys: [false; 256], turnheld: 0, mousebuttons: [false; 3], mousex: 0, mousey: 0, sendpause: false, sendsave: false, sensitivity: 5 } }
}
impl Input {
    /// Reset done by every level load.
    pub fn clear(&mut self) {
        self.keys = [false; 256];
        self.mousebuttons = [false; 3];
        self.mousex = 0;
        self.mousey = 0;
        self.sendpause = false;
        self.sendsave = false;
    }
    pub fn mouse(&mut self, buttons: [bool; 3], dx: i32, dy: i32) {
        self.mousebuttons = buttons;
        self.mousex += dx * (self.sensitivity + 5) / 10;
        self.mousey += dy * (self.sensitivity + 5) / 10;
    }
    fn k(&self, key: i32) -> bool { self.keys[key as usize] }
}

impl Game {
    pub fn build_ticcmd(&mut self) {
        let slot = self.savegameslot;
        let i = &mut self.input;
        let mut cmd = TicCmd::default();
        let (right, left) = (i.k(KEY_RIGHT), i.k(KEY_LEFT));
        let strafe = i.k(KEY_RALT) || i.mousebuttons[1];
        let speed = i.k(KEY_RSHIFT) as usize;
        let (fmove, smove, turn) = ([0x19, 0x32], [0x18, 0x28], [640, 1280, 320]);
        let (mut forward, mut side, mut angle) = (0i32, 0i32, 0i32);
        i.turnheld = if right || left { i.turnheld + 1 } else { 0 };
        let ts = if i.turnheld < 6 { 2 } else { speed };
        if strafe {
            if right { side += smove[speed]; }
            if left { side -= smove[speed]; }
        } else {
            if right { angle -= turn[ts]; }
            if left { angle += turn[ts]; }
        }
        if i.k(KEY_UP) { forward += fmove[speed]; }
        if i.k(KEY_DOWN) { forward -= fmove[speed]; }
        if i.k('.' as i32) { side += smove[speed]; }
        if i.k(',' as i32) { side -= smove[speed]; }
        if i.k(KEY_RCTRL) || i.mousebuttons[0] { cmd.buttons |= BT_ATTACK as u8; }
        if i.k(' ' as i32) { cmd.buttons |= BT_USE as u8; }
        if let Some(w) = (0..8).find(|w| i.k('1' as i32 + w)) { cmd.buttons |= (BT_CHANGE | w << 3) as u8; }
        if i.mousebuttons[2] { forward += fmove[speed]; }
        forward += i.mousey;
        if strafe { side += i.mousex * 2; } else { angle -= i.mousex * 8; }
        i.mousex = 0;
        i.mousey = 0;
        cmd.forward = forward.clamp(-0x32, 0x32) as i8;
        cmd.side = side.clamp(-0x32, 0x32) as i8;
        cmd.angleturn = angle as i16;
        if i.sendpause { i.sendpause = false; cmd.buttons = (BT_SPECIAL | 1) as u8; }
        if i.sendsave { i.sendsave = false; cmd.buttons = (BT_SPECIAL | 2 | slot << 2) as u8; }
        self.netcmd = cmd;
    }
    /// One key event: menu first, then the game.
    pub fn key_event(&mut self, down: bool, key: i32) {
        if down && self.m_responder(key) { return; }
        if self.gamestate == GS_LEVEL && down && key == KEY_F1 + 11 && (self.singledemo || self.deathmatch == 0) {
            loop {
                self.displayplayer = (self.displayplayer + 1) & 3;
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer { break; }
            }
            return;
        }
        if self.gameaction == GA::Nothing && !self.singledemo && (self.demoplayback || self.gamestate == GS_DEMOSCREEN) {
            if down { self.start_control_panel(); }
            return;
        }
        if self.gamestate == GS_LEVEL {
            if down {
                if self.hu_responder(key) { return; }
                self.st_responder(key as u8);
            }
            if self.am_responder(down, key) { return; }
        }
        if self.gamestate == GS_FINALE && down && self.f_responder() { return; }
        if down && key == KEY_PAUSE { self.input.sendpause = true; return; }
        self.input.keys[(key & 255) as usize] = down;
    }
}
