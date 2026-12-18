//! Input reports, who gets them (chapter 01 §2.2) and making a command (§2.5).
use super::types::*;
use super::*;

pub const KEY_RIGHTARROW: i32 = 0xae;
pub const KEY_LEFTARROW: i32 = 0xac;
pub const KEY_UPARROW: i32 = 0xad;
pub const KEY_DOWNARROW: i32 = 0xaf;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_TAB: i32 = 9;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_EQUALS: i32 = 0x3d;
pub const KEY_MINUS: i32 = 0x2d;
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    /// buttons (bit 0 left, 1 right, 2 middle), movement right, movement forward
    Mouse(i32, i32, i32),
    /// buttons, x axis (-1, 0, 1), y axis
    Joy(i32, i32, i32),
    /// next (1) or previous (-1) weapon
    WeaponCycle(i32),
    Quit,
}

#[derive(Clone)]
pub struct Bindings {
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
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouseb_backward: i32,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub dclick_use: bool,
}

impl Default for Bindings {
    fn default() -> Self {
        Bindings {
            key_right: KEY_RIGHTARROW,
            key_left: KEY_LEFTARROW,
            key_up: KEY_UPARROW,
            key_down: KEY_DOWNARROW,
            key_strafeleft: b',' as i32,
            key_straferight: b'.' as i32,
            key_fire: KEY_RCTRL,
            key_use: b' ' as i32,
            key_strafe: KEY_RALT,
            key_speed: KEY_RSHIFT,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouseb_backward: -1,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            dclick_use: true,
        }
    }
}

#[derive(Clone)]
pub struct InputState {
    pub b: Bindings,
    pub gamekeydown: [bool; 256],
    pub mousebuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub joybuttons: [bool; 8],
    pub joyxmove: i32,
    pub joyymove: i32,
    pub turnheld: i32,
    pub sendpause: bool,
    pub sendsave: bool,
    pub savegameslot: i32,
    pub next_weapon: i32,
    // double clicks
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub q_held: bool,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            b: Bindings::default(),
            gamekeydown: [false; 256],
            mousebuttons: [false; 8],
            mousex: 0,
            mousey: 0,
            joybuttons: [false; 8],
            joyxmove: 0,
            joyymove: 0,
            turnheld: 0,
            sendpause: false,
            sendsave: false,
            savegameslot: 0,
            next_weapon: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            q_held: false,
        }
    }
}

impl InputState {
    pub fn clear(&mut self) {
        self.gamekeydown = [false; 256];
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 8];
        self.mousex = 0;
        self.mousey = 0;
        self.joyxmove = 0;
        self.joyymove = 0;
        self.sendpause = false;
        self.sendsave = false;
    }
    fn key(&self, k: i32) -> bool {
        (0..256).contains(&k) && self.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.mousebuttons[b as usize]
    }
    fn jb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.joybuttons[b as usize]
    }
    pub fn quit_recording_key(&self) -> bool {
        self.gamekeydown[b'q' as usize]
    }
}

const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
const SIDEMOVE: [i32; 2] = [0x18, 0x28];
const ANGLETURN: [i32; 3] = [640, 1280, 320];

impl Game {
    /// Hands one report on (chapter 01 §2.2). Returns true if somebody used it.
    pub fn responder(&mut self, ev: Event) -> bool {
        if ev == Event::Quit {
            self.menu_quit_request();
            return true;
        }
        if let Event::WeaponCycle(d) = ev {
            self.input.next_weapon = d;
            return true;
        }
        if self.commercial() && !self.has_map01 {
            return true;
        }
        if self.menu_responder(ev) {
            return true;
        }
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(input::KEY_F12) = ev {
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
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse(b, _, _) | Event::Joy(b, _, _) => b != 0,
                _ => false,
            };
            if open {
                self.menu_start_control_panel();
                return true;
            }
            return false;
        }
        if self.gamestate == GameState::Level {
            if self.hu_responder(ev) {
                return true;
            }
            if self.st_responder(ev) {
                return true;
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
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = true;
                }
                if k == b'q' as i32 {
                    self.input.q_held = true;
                }
                true
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = false;
                }
                false
            }
            Event::Mouse(b, dx, dy) => {
                for i in 0..3 {
                    self.input.mousebuttons[i] = b & (1 << i) != 0;
                }
                self.input.mousex = dx * (self.mouse_sensitivity + 5) / 10;
                self.input.mousey = dy * (self.mouse_sensitivity + 5) / 10;
                true
            }
            Event::Joy(b, x, y) => {
                for i in 0..4 {
                    self.input.joybuttons[i] = b & (1 << i) != 0;
                }
                self.input.joyxmove = x;
                self.input.joyymove = y;
                true
            }
            _ => false,
        }
    }

    /// §2.6: the number of the next or previous weapon that can be chosen.
    fn cycle_weapon(&self, dir: i32) -> Option<usize> {
        const ORDER: [usize; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
        let p = &self.players[self.consoleplayer];
        let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
        let start = ORDER.iter().position(|&w| w == cur)?;
        let mut i = start;
        loop {
            i = (i as i32 + dir).rem_euclid(9) as usize;
            if i == start {
                return None;
            }
            let w = ORDER[i];
            let ok = p.weaponowned[w]
                && !(w == WP_SUPERSHOTGUN && !self.commercial())
                && !((w == WP_PLASMA || w == WP_BFG) && self.edition == Edition::Shareware)
                && !(w == WP_FIST && p.weaponowned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0);
            if ok {
                return Some(w);
            }
        }
    }

    /// Makes the command of the local player (§2.5).
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let tics = self.ticdup;
        let i = &self.input;
        let b = &i.b;
        let speed = i.key(b.key_speed) || i.jb(b.joyb_speed);
        let strafe = i.key(b.key_strafe) || i.mb(b.mouseb_strafe) || i.jb(b.joyb_strafe);
        let sp = speed as usize;
        let fwdmove = [FORWARDMOVE[0] * self.turbo_scale / 100, FORWARDMOVE[1] * self.turbo_scale / 100];
        let sidemove = [SIDEMOVE[0] * self.turbo_scale / 100, SIDEMOVE[1] * self.turbo_scale / 100];
        let turning = i.key(b.key_right) || i.key(b.key_left) || i.joyxmove != 0;
        let turnheld = if turning { i.turnheld + tics } else { 0 };
        let tspeed = if turnheld < 6 { 2 } else { sp };
        let (mut forward, mut side, mut turn) = (0i32, 0i32, 0i32);
        if strafe {
            if i.key(b.key_right) {
                side += sidemove[sp];
            }
            if i.key(b.key_left) {
                side -= sidemove[sp];
            }
            if i.joyxmove > 0 {
                side += sidemove[sp];
            }
            if i.joyxmove < 0 {
                side -= sidemove[sp];
            }
        } else {
            if i.key(b.key_right) {
                turn -= ANGLETURN[tspeed];
            }
            if i.key(b.key_left) {
                turn += ANGLETURN[tspeed];
            }
            if i.joyxmove > 0 {
                turn -= ANGLETURN[tspeed];
            }
            if i.joyxmove < 0 {
                turn += ANGLETURN[tspeed];
            }
        }
        if i.key(b.key_up) {
            forward += fwdmove[sp];
        }
        if i.key(b.key_down) {
            forward -= fwdmove[sp];
        }
        if i.joyymove < 0 {
            forward += fwdmove[sp];
        }
        if i.joyymove > 0 {
            forward -= fwdmove[sp];
        }
        if i.key(b.key_straferight) {
            side += sidemove[sp];
        }
        if i.key(b.key_strafeleft) {
            side -= sidemove[sp];
        }
        let mut buttons = 0u8;
        if i.key(b.key_fire) || i.mb(b.mouseb_fire) || i.jb(b.joyb_fire) {
            buttons |= BT_ATTACK;
        }
        let mut dclicks = i.dclicks;
        if i.key(b.key_use) || i.jb(b.joyb_use) {
            buttons |= BT_USE;
            dclicks = 0;
        }
        // weapon
        let cycle = i.next_weapon;
        if cycle != 0 && self.gamestate == GameState::Level {
            if let Some(w) = self.cycle_weapon(cycle) {
                let n = match w {
                    WP_CHAINSAW => 0,
                    WP_SUPERSHOTGUN => 2,
                    _ => w,
                };
                buttons |= BT_CHANGE | ((n as u8) << BT_WEAPONSHIFT);
            }
        } else {
            for k in 0..8 {
                if self.input.gamekeydown[(b'1' + k) as usize] {
                    buttons |= BT_CHANGE | (k << BT_WEAPONSHIFT);
                    break;
                }
            }
        }
        let i = &self.input;
        let b = &i.b;
        if i.mb(b.mouseb_forward) {
            forward += fwdmove[sp];
        }
        if i.mb(b.mouseb_backward) {
            forward -= fwdmove[sp];
        }
        // double clicks
        let (mut dct, mut dcs) = (i.dclicktime, i.dclickstate);
        let (mut dct2, mut dcs2, mut dclicks2) = (i.dclicktime2, i.dclickstate2, i.dclicks2);
        if b.dclick_use {
            let bstate = i.mb(b.mouseb_forward);
            if bstate != dcs && dct > 1 {
                dcs = bstate;
                if dcs {
                    dclicks += 1;
                }
                if dclicks == 2 {
                    buttons |= BT_USE;
                    dclicks = 0;
                } else {
                    dct = 0;
                }
            } else {
                dct += tics;
                if dct > 20 {
                    dclicks = 0;
                    dcs = false;
                }
            }
            let bstate2 = i.mb(b.mouseb_strafe) || i.jb(b.joyb_strafe);
            if bstate2 != dcs2 && dct2 > 1 {
                dcs2 = bstate2;
                if dcs2 {
                    dclicks2 += 1;
                }
                if dclicks2 == 2 {
                    buttons |= BT_USE;
                    dclicks2 = 0;
                } else {
                    dct2 = 0;
                }
            } else {
                dct2 += tics;
                if dct2 > 20 {
                    dclicks2 = 0;
                    dcs2 = false;
                }
            }
        }
        forward += i.mousey;
        if strafe {
            side += i.mousex * 2;
        } else {
            turn -= i.mousex * 8;
        }
        let maxp = fwdmove[1];
        forward = forward.clamp(-maxp, maxp);
        side = side.clamp(-maxp, maxp);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = turn as i16;
        cmd.buttons = buttons;
        let sendpause = i.sendpause;
        let sendsave = i.sendsave;
        let slot = i.savegameslot;
        let inp = &mut self.input;
        inp.turnheld = turnheld;
        inp.dclicktime = dct;
        inp.dclickstate = dcs;
        inp.dclicks = dclicks;
        inp.dclicktime2 = dct2;
        inp.dclickstate2 = dcs2;
        inp.dclicks2 = dclicks2;
        inp.mousex = 0;
        inp.mousey = 0;
        inp.next_weapon = 0;
        if sendpause {
            inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if sendsave {
            inp.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((slot as u8) << BTS_SAVESHIFT);
        }
        if self.demorecording {
            let sum = (cmd.angleturn as i16).wrapping_add(self.turn_carry);
            let rounded = ((sum as i32 + 128) & !255) as i16;
            self.turn_carry = sum.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }
}
