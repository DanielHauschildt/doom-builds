// Event handling and ticcmd building (spec ch01 §2): G_Responder, G_BuildTiccmd, D_ProcessEvents
use crate::am::*;
use crate::defs::*;
use crate::game::*;
use crate::menu::*;

pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_F12: i32 = 0x80 + 0x58;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvType { KeyDown, KeyUp, Mouse }

#[derive(Clone, Copy, Debug)]
pub struct Event { pub ty: EvType, pub data1: i32, pub data2: i32, pub data3: i32 }

#[derive(Clone, Debug)]
pub struct InputState {
    pub gamekeydown: Vec<bool>,
    pub turnheld: i32,
    pub mousebuttons: [bool; 3],
    pub mousex: i32,
    pub mousey: i32,
    pub sendpause: bool,
    pub dclicktime: i32, pub dclickstate: bool, pub dclicks: i32,
    pub dclicktime2: i32, pub dclickstate2: bool, pub dclicks2: i32,
    pub key_right: i32, pub key_left: i32, pub key_up: i32, pub key_down: i32,
    pub key_strafeleft: i32, pub key_straferight: i32,
    pub key_fire: i32, pub key_use: i32, pub key_strafe: i32, pub key_speed: i32,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            gamekeydown: vec![false; 256], turnheld: 0, mousebuttons: [false; 3], mousex: 0, mousey: 0, sendpause: false,
            dclicktime: 0, dclickstate: false, dclicks: 0, dclicktime2: 0, dclickstate2: false, dclicks2: 0,
            key_right: KEY_RIGHTARROW, key_left: KEY_LEFTARROW, key_up: KEY_UPARROW, key_down: KEY_DOWNARROW,
            key_strafeleft: b',' as i32, key_straferight: b'.' as i32,
            key_fire: KEY_RCTRL, key_use: b' ' as i32, key_strafe: KEY_RALT, key_speed: KEY_RSHIFT,
        }
    }
}

const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
const SIDEMOVE: [i32; 2] = [0x18, 0x28];
const ANGLETURN: [i32; 3] = [640, 1280, 320];
const SLOWTURNTICS: i32 = 6;

impl Game {
    /// D_ProcessEvents for one event
    pub fn process_event(&mut self, ev: Event) {
        let eaten = match ev.ty {
            EvType::KeyDown => self.m_responder(ev.data1),
            EvType::Mouse => {
                if self.menuactive && ev.data1 & 1 != 0 { self.m_responder(KEY_ENTER) }
                else if self.menuactive && ev.data1 & 2 != 0 { self.m_responder(KEY_BACKSPACE) }
                else { false }
            }
            _ => false,
        };
        if !eaten { self.g_responder(ev); }
    }

    pub fn g_responder(&mut self, ev: Event) -> bool {
        if self.gamestate == GameState::Level && ev.ty == EvType::KeyDown && ev.data1 == KEY_F12 && (self.singledemo || self.deathmatch == 0) {
            loop {
                self.displayplayer += 1;
                if self.displayplayer == MAXPLAYERS { self.displayplayer = 0; }
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer { break; }
            }
            return true;
        }
        if self.gameaction == GameAction::Nothing && !self.singledemo && (self.demoplayback || self.gamestate == GameState::DemoScreen) {
            if ev.ty == EvType::KeyDown || (ev.ty == EvType::Mouse && ev.data1 != 0) {
                self.m_start_control_panel();
                return true;
            }
            return false;
        }
        if self.gamestate == GameState::Level {
            if ev.ty == EvType::KeyDown && !self.hu.chat_on && ev.data1 == KEY_ENTER {
                // HU_Responder: re-show last message
                self.hu.message_on = true;
                self.hu.message_counter = 140;
                return true;
            }
            if ev.ty == EvType::KeyDown { self.st_cheat_key(ev.data1); }
            if self.am_responder(ev.ty == EvType::KeyDown, ev.data1) { return true; }
        }
        if self.gamestate == GameState::Finale && self.fin.stage == 2 && ev.ty == EvType::KeyDown {
            if self.f_cast_responder() { return true; }
        }
        let inp = &mut self.input;
        match ev.ty {
            EvType::KeyDown => {
                if ev.data1 == KEY_PAUSE { inp.sendpause = true; return true; }
                if (0..256).contains(&ev.data1) { inp.gamekeydown[ev.data1 as usize] = true; }
                true
            }
            EvType::KeyUp => {
                if (0..256).contains(&ev.data1) { inp.gamekeydown[ev.data1 as usize] = false; }
                false
            }
            EvType::Mouse => {
                inp.mousebuttons = [ev.data1 & 1 != 0, ev.data1 & 2 != 0, ev.data1 & 4 != 0];
                let sens = self.mn.mouse_sensitivity;
                inp.mousex = ev.data2 * (sens + 5) / 10;
                inp.mousey = ev.data3 * (sens + 5) / 10;
                true
            }
        }
    }

    pub fn g_build_ticcmd(&mut self) -> TicCmd {
        let inp = &mut self.input;
        let mut cmd = TicCmd::default();
        let k = |inp: &InputState, key: i32| -> bool { (0..256).contains(&key) && inp.gamekeydown[key as usize] };
        let strafe = k(inp, inp.key_strafe) || inp.mousebuttons[1];
        let speed = k(inp, inp.key_speed) as usize;
        let mut forward = 0;
        let mut side = 0;
        if k(inp, inp.key_right) || k(inp, inp.key_left) { inp.turnheld += 1; } else { inp.turnheld = 0; }
        let tspeed = if inp.turnheld < SLOWTURNTICS { 2 } else { speed };
        let mut angleturn: i32 = 0;
        if strafe {
            if k(inp, inp.key_right) { side += SIDEMOVE[speed]; }
            if k(inp, inp.key_left) { side -= SIDEMOVE[speed]; }
        } else {
            if k(inp, inp.key_right) { angleturn -= ANGLETURN[tspeed]; }
            if k(inp, inp.key_left) { angleturn += ANGLETURN[tspeed]; }
        }
        if k(inp, inp.key_up) { forward += FORWARDMOVE[speed]; }
        if k(inp, inp.key_down) { forward -= FORWARDMOVE[speed]; }
        if k(inp, inp.key_straferight) { side += SIDEMOVE[speed]; }
        if k(inp, inp.key_strafeleft) { side -= SIDEMOVE[speed]; }
        if k(inp, inp.key_fire) || inp.mousebuttons[0] { cmd.buttons |= BT_ATTACK; }
        if k(inp, inp.key_use) { cmd.buttons |= BT_USE; inp.dclicks = 0; }
        for i in 0..(NUMWEAPONS - 1) {
            if inp.gamekeydown[b'1' as usize + i] {
                cmd.buttons |= BT_CHANGE | ((i as u8) << BT_WEAPONSHIFT);
                break;
            }
        }
        if inp.mousebuttons[2] { forward += FORWARDMOVE[speed]; }
        let mb = inp.mousebuttons[2];
        if mb != inp.dclickstate && inp.dclicktime > 1 {
            inp.dclickstate = mb;
            if mb { inp.dclicks += 1; }
            if inp.dclicks == 2 { cmd.buttons |= BT_USE; inp.dclicks = 0; } else { inp.dclicktime = 0; }
        } else {
            inp.dclicktime += 1;
            if inp.dclicktime > 20 { inp.dclicks = 0; inp.dclickstate = false; }
        }
        let bs = inp.mousebuttons[1];
        if bs != inp.dclickstate2 && inp.dclicktime2 > 1 {
            inp.dclickstate2 = bs;
            if bs { inp.dclicks2 += 1; }
            if inp.dclicks2 == 2 { cmd.buttons |= BT_USE; inp.dclicks2 = 0; } else { inp.dclicktime2 = 0; }
        } else {
            inp.dclicktime2 += 1;
            if inp.dclicktime2 > 20 { inp.dclicks2 = 0; inp.dclickstate2 = false; }
        }
        forward += inp.mousey;
        if strafe { side += inp.mousex * 2; } else { angleturn -= inp.mousex * 8; }
        inp.mousex = 0;
        inp.mousey = 0;
        let maxm = FORWARDMOVE[1];
        forward = forward.clamp(-maxm, maxm);
        side = side.clamp(-maxm, maxm);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if inp.sendpause {
            inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        cmd
    }
}
