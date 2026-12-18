// Input events, key codes and making commands (chapter 01 §2).
use crate::defs::*;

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
pub const KEY_BACKSPACE: i32 = 127;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvType {
    KeyDown,
    KeyUp,
    Mouse,
    Joystick,
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub kind: EvType,
    /// key code, or button bits
    pub data1: i32,
    /// mouse x / joystick x
    pub data2: i32,
    /// mouse y / joystick y
    pub data3: i32,
    /// joystick strafe axis
    pub data4: i32,
}

impl Event {
    pub fn key(down: bool, key: i32) -> Event {
        Event { kind: if down { EvType::KeyDown } else { EvType::KeyUp }, data1: key, data2: 0, data3: 0, data4: 0 }
    }
}

/// DOS scan code -> key code (for the settings file)
pub fn scan_to_key(sc: i32) -> i32 {
    const T: [i32; 128] = [
        0, 27, b'1' as i32, b'2' as i32, b'3' as i32, b'4' as i32, b'5' as i32, b'6' as i32, b'7' as i32, b'8' as i32, b'9' as i32, b'0' as i32, b'-' as i32,
        b'=' as i32, KEY_BACKSPACE, 9, b'q' as i32, b'w' as i32, b'e' as i32, b'r' as i32, b't' as i32, b'y' as i32, b'u' as i32, b'i' as i32, b'o' as i32,
        b'p' as i32, b'[' as i32, b']' as i32, 13, KEY_RCTRL, b'a' as i32, b's' as i32, b'd' as i32, b'f' as i32, b'g' as i32, b'h' as i32, b'j' as i32,
        b'k' as i32, b'l' as i32, b';' as i32, b'\'' as i32, b'`' as i32, KEY_RSHIFT, b'\\' as i32, b'z' as i32, b'x' as i32, b'c' as i32, b'v' as i32,
        b'b' as i32, b'n' as i32, b'm' as i32, b',' as i32, b'.' as i32, b'/' as i32, KEY_RSHIFT, b'*' as i32, KEY_RALT, b' ' as i32, KEY_CAPSLOCK,
        KEY_F1, KEY_F2, KEY_F3, KEY_F4, KEY_F5, KEY_F6, KEY_F7, KEY_F8, KEY_F9, KEY_F10, KEY_PAUSE, KEY_SCRLCK, KEY_HOME, KEY_UPARROW, KEY_PGUP, KEY_MINUS,
        KEY_LEFTARROW, b'5' as i32, KEY_RIGHTARROW, b'+' as i32, KEY_END, KEY_DOWNARROW, KEY_PGDN, KEY_INS, KEY_DEL, 0, 0, 0, KEY_F11, KEY_F12,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, KEY_PRTSCR, 0,
    ];
    if (0..128).contains(&sc) {
        T[sc as usize]
    } else {
        0
    }
}

pub fn key_to_scan(key: i32) -> i32 {
    if key == KEY_RSHIFT {
        return 54;
    }
    for sc in 0..128 {
        if scan_to_key(sc) == key {
            return sc;
        }
    }
    0
}

#[derive(Clone, Debug)]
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
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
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
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub joyb_strafeleft: i32,
    pub joyb_straferight: i32,
    pub joyb_prevweapon: i32,
    pub joyb_nextweapon: i32,
    pub use_mouse: bool,
    pub use_joystick: bool,
    pub mouse_sensitivity: i32,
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
            key_pause: KEY_PAUSE,
            key_spy: KEY_F12,
            key_demo_quit: b'q' as i32,
            key_weapon: [b'1' as i32, b'2' as i32, b'3' as i32, b'4' as i32, b'5' as i32, b'6' as i32, b'7' as i32, b'8' as i32],
            key_prevweapon: 0,
            key_nextweapon: 0,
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
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            joyb_strafeleft: -1,
            joyb_straferight: -1,
            joyb_prevweapon: -1,
            joyb_nextweapon: -1,
            use_mouse: true,
            use_joystick: false,
            mouse_sensitivity: 5,
            dclick_use: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct InputState {
    pub b: Bindings,
    pub gamekeydown: [bool; 256],
    pub mousebuttons: [bool; 8],
    pub joybuttons: [bool; 16],
    pub mousex: i32,
    pub mousey: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub joystrafemove: i32,
    pub turnheld: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub next_weapon: i32, // -1 prev, 1 next, 0 none
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub angleturn: [i32; 3],
    pub carry: i16,
    pub ticdup: i32,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            b: Bindings::default(),
            gamekeydown: [false; 256],
            mousebuttons: [false; 8],
            joybuttons: [false; 16],
            mousex: 0,
            mousey: 0,
            joyxmove: 0,
            joyymove: 0,
            joystrafemove: 0,
            turnheld: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            next_weapon: 0,
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
            angleturn: [640, 1280, 320],
            carry: 0,
            ticdup: 1,
        }
    }
}

impl InputState {
    pub fn clear(&mut self) {
        self.gamekeydown = [false; 256];
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 16];
        self.mousex = 0;
        self.mousey = 0;
        self.joyxmove = 0;
        self.joyymove = 0;
        self.joystrafemove = 0;
    }
    fn key(&self, k: i32) -> bool {
        (0..256).contains(&k) && self.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.mousebuttons[b as usize]
    }
    fn jb(&self, b: i32) -> bool {
        (0..16).contains(&b) && self.joybuttons[b as usize]
    }

    /// the player's controls part of the responder (§2.2 step 6)
    pub fn responder(&mut self, ev: &Event, sendpause: &mut bool) -> bool {
        match ev.kind {
            EvType::KeyDown => {
                if ev.data1 == self.b.key_pause {
                    *sendpause = true;
                    return true;
                }
                if ev.data1 == self.b.key_prevweapon && ev.data1 != 0 {
                    self.next_weapon = -1;
                } else if ev.data1 == self.b.key_nextweapon && ev.data1 != 0 {
                    self.next_weapon = 1;
                }
                if (0..256).contains(&ev.data1) {
                    self.gamekeydown[ev.data1 as usize] = true;
                }
                true
            }
            EvType::KeyUp => {
                if (0..256).contains(&ev.data1) {
                    self.gamekeydown[ev.data1 as usize] = false;
                }
                false
            }
            EvType::Mouse => {
                let old = self.mousebuttons;
                for i in 0..8 {
                    self.mousebuttons[i] = ev.data1 & (1 << i) != 0;
                }
                let s = self.b.mouse_sensitivity + 5;
                self.mousex = ev.data2 * s / 10;
                self.mousey = ev.data3 * s / 10;
                let pressed = |b: i32| (0..8).contains(&b) && self.mousebuttons[b as usize] && !old[b as usize];
                if pressed(self.b.mouseb_prevweapon) {
                    self.next_weapon = -1;
                } else if pressed(self.b.mouseb_nextweapon) {
                    self.next_weapon = 1;
                }
                true
            }
            EvType::Joystick => {
                let old = self.joybuttons;
                for i in 0..16 {
                    self.joybuttons[i] = ev.data1 & (1 << i) != 0;
                }
                self.joyxmove = ev.data2;
                self.joyymove = ev.data3;
                self.joystrafemove = ev.data4;
                let pressed = |b: i32| (0..16).contains(&b) && self.joybuttons[b as usize] && !old[b as usize];
                if pressed(self.b.joyb_prevweapon) {
                    self.next_weapon = -1;
                } else if pressed(self.b.joyb_nextweapon) {
                    self.next_weapon = 1;
                }
                true
            }
        }
    }
}

pub struct CmdContext<'a> {
    pub level_shown: bool,
    pub player: Option<&'a Player>,
    pub commercial: bool,
    pub shareware: bool,
    pub lowres_turn: bool,
    pub chatchar: u8,
    pub sendpause: &'a mut bool,
    pub sendsave: &'a mut bool,
    pub savegameslot: i32,
    pub consistancy: i16,
}

/// next/previous weapon (§2.6); returns the weapon number for the command
fn next_weapon_number(p: &Player, dir: i32, commercial: bool, shareware: bool) -> i32 {
    // order: fist, chainsaw, pistol, shotgun, super shotgun, chaingun, rocket, plasma, bfg
    const ORDER: [i32; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
    let can = |w: i32| -> bool {
        if !p.weaponowned[w as usize] {
            return false;
        }
        if w == WP_SUPERSHOTGUN && !commercial {
            return false;
        }
        if (w == WP_PLASMA || w == WP_BFG) && shareware {
            return false;
        }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
            return false;
        }
        true
    };
    let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
    let start = ORDER.iter().position(|&w| w == cur).unwrap_or(0) as i32;
    let mut i = start;
    loop {
        i = (i + dir).rem_euclid(9);
        if i == start || can(ORDER[i as usize]) {
            break;
        }
    }
    let w = ORDER[i as usize];
    match w {
        WP_CHAINSAW => WP_FIST,
        WP_SUPERSHOTGUN => WP_SHOTGUN,
        _ => w,
    }
}

impl InputState {
    pub fn build_ticcmd(&mut self, ctx: CmdContext) -> TicCmd {
        let mut cmd = TicCmd::default();
        cmd.consistancy = ctx.consistancy;
        let b = self.b.clone();
        let strafe = self.key(b.key_strafe) || self.mb(b.mouseb_strafe) || self.jb(b.joyb_strafe);
        let speed = (self.key(b.key_speed) || self.jb(b.joyb_speed) || self.mb(b.mouseb_speed) || b.joyb_speed >= 20) as usize;
        let mut forward = 0i32;
        let mut side = 0i32;
        let turnkeys = self.key(b.key_right) || self.key(b.key_left) || self.mb(b.mouseb_turnleft) || self.mb(b.mouseb_turnright);
        if self.joyxmove < 0 || self.joyxmove > 0 || turnkeys {
            self.turnheld += self.ticdup;
        } else {
            self.turnheld = 0;
        }
        let tspeed = if self.turnheld < 6 { 2 } else { speed };
        let mut angleturn = 0i32;
        let right = self.key(b.key_right) || self.mb(b.mouseb_turnright);
        let left = self.key(b.key_left) || self.mb(b.mouseb_turnleft);
        if strafe {
            if right {
                side += self.sidemove[speed];
            }
            if left {
                side -= self.sidemove[speed];
            }
            if self.joyxmove > 0 {
                side += self.sidemove[speed];
            }
            if self.joyxmove < 0 {
                side -= self.sidemove[speed];
            }
        } else {
            if right {
                angleturn -= self.angleturn[tspeed];
            }
            if left {
                angleturn += self.angleturn[tspeed];
            }
            if self.joyxmove > 0 {
                angleturn -= self.angleturn[tspeed];
            }
            if self.joyxmove < 0 {
                angleturn += self.angleturn[tspeed];
            }
        }
        if self.key(b.key_up) {
            forward += self.forwardmove[speed];
        }
        if self.key(b.key_down) || self.mb(b.mouseb_backward) {
            forward -= self.forwardmove[speed];
        }
        if self.joyymove < 0 {
            forward += self.forwardmove[speed];
        }
        if self.joyymove > 0 {
            forward -= self.forwardmove[speed];
        }
        if self.key(b.key_straferight) || self.mb(b.mouseb_straferight) || self.jb(b.joyb_straferight) {
            side += self.sidemove[speed];
        }
        if self.key(b.key_strafeleft) || self.mb(b.mouseb_strafeleft) || self.jb(b.joyb_strafeleft) {
            side -= self.sidemove[speed];
        }
        if self.joystrafemove < 0 {
            side -= self.sidemove[speed];
        }
        if self.joystrafemove > 0 {
            side += self.sidemove[speed];
        }
        cmd.chatchar = ctx.chatchar;
        if self.key(b.key_fire) || self.mb(b.mouseb_fire) || self.jb(b.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if self.key(b.key_use) || self.jb(b.joyb_use) || self.mb(b.mouseb_use) {
            cmd.buttons |= BT_USE;
            self.dclicks = 0;
        }
        // weapon
        let mut done = false;
        if self.next_weapon != 0 && ctx.level_shown {
            if let Some(p) = ctx.player {
                let w = next_weapon_number(p, self.next_weapon, ctx.commercial, ctx.shareware);
                cmd.buttons |= BT_CHANGE;
                cmd.buttons |= (w as u8) << BT_WEAPONSHIFT;
                done = true;
            }
        }
        if !done {
            for i in 0..8 {
                if self.key(b.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE;
                    cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                    break;
                }
            }
        }
        self.next_weapon = 0;
        // mouse
        if self.mb(b.mouseb_forward) {
            forward += self.forwardmove[speed];
        }
        if b.dclick_use {
            // forward button double click
            let bstrafe = self.mb(b.mouseb_forward);
            if bstrafe != self.dclickstate && self.dclicktime > 1 {
                self.dclickstate = bstrafe;
                if self.dclickstate {
                    self.dclicks += 1;
                }
                if self.dclicks == 2 {
                    cmd.buttons |= BT_USE;
                    self.dclicks = 0;
                } else {
                    self.dclicktime = 0;
                }
            } else {
                self.dclicktime += self.ticdup;
                if self.dclicktime > 20 {
                    self.dclicks = 0;
                    self.dclickstate = false;
                }
            }
            let bstrafe = self.mb(b.mouseb_strafe) || self.jb(b.joyb_strafe);
            if bstrafe != self.dclickstate2 && self.dclicktime2 > 1 {
                self.dclickstate2 = bstrafe;
                if self.dclickstate2 {
                    self.dclicks2 += 1;
                }
                if self.dclicks2 == 2 {
                    cmd.buttons |= BT_USE;
                    self.dclicks2 = 0;
                } else {
                    self.dclicktime2 = 0;
                }
            } else {
                self.dclicktime2 += self.ticdup;
                if self.dclicktime2 > 20 {
                    self.dclicks2 = 0;
                    self.dclickstate2 = false;
                }
            }
        }
        forward += self.mousey;
        if strafe {
            side += self.mousex * 2;
        } else {
            angleturn -= self.mousex * 8;
        }
        self.mousex = 0;
        self.mousey = 0;
        let maxplmove = self.forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if *ctx.sendpause {
            *ctx.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if *ctx.sendsave {
            *ctx.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((ctx.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if ctx.lowres_turn {
            let desired = cmd.angleturn.wrapping_add(self.carry);
            let rounded = (desired as i32 + 128) & 0xff00;
            let rounded = rounded as i16;
            self.carry = desired.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }
}
