// Input reports, who gets them, building commands, cheats (chapter 01 §2, §9).
use crate::defs::*;
use crate::dehacked::*;
use crate::game::*;
use crate::tables::*;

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

pub const EV_KEYDOWN: i32 = 0;
pub const EV_KEYUP: i32 = 1;
pub const EV_MOUSE: i32 = 2;
pub const EV_QUIT: i32 = 3;

#[derive(Clone, Copy)]
pub struct Event {
    pub type_: i32,
    pub data1: i32,
    pub data2: i32,
    pub data3: i32,
}

/// Scan codes of the settings file to key codes (chapter 01 §8.1).
pub fn scan_to_key(s: i32) -> i32 {
    let letters1 = b"qwertyuiop";
    let letters2 = b"asdfghjkl";
    let letters3 = b"zxcvbnm";
    match s {
        1 => KEY_ESCAPE,
        2..=10 => b'1' as i32 + (s - 2),
        11 => b'0' as i32,
        12 => b'-' as i32,
        13 => b'=' as i32,
        14 => KEY_BACKSPACE,
        15 => KEY_TAB,
        16..=25 => letters1[(s - 16) as usize] as i32,
        26 => b'[' as i32,
        27 => b']' as i32,
        28 => KEY_ENTER,
        29 => KEY_RCTRL,
        30..=38 => letters2[(s - 30) as usize] as i32,
        39 => b';' as i32,
        40 => b'\'' as i32,
        41 => b'`' as i32,
        42 | 54 => KEY_RSHIFT,
        43 => b'\\' as i32,
        44..=50 => letters3[(s - 44) as usize] as i32,
        51 => b',' as i32,
        52 => b'.' as i32,
        53 => b'/' as i32,
        55 => b'*' as i32,
        56 => KEY_RALT,
        57 => b' ' as i32,
        58 => KEY_CAPSLOCK,
        59..=68 => KEY_F1 + (s - 59),
        69 => KEY_PAUSE,
        70 => KEY_SCRLCK,
        71 => KEY_HOME,
        72 => KEY_UPARROW,
        73 => KEY_PGUP,
        74 => b'-' as i32,
        75 => KEY_LEFTARROW,
        76 => b'5' as i32,
        77 => KEY_RIGHTARROW,
        78 => b'+' as i32,
        79 => KEY_END,
        80 => KEY_DOWNARROW,
        81 => KEY_PGDN,
        82 => KEY_INS,
        83 => KEY_DEL,
        87 => KEY_F11,
        88 => KEY_F12,
        126 => KEY_PRTSCR,
        _ => -1,
    }
}

pub fn key_to_scan(k: i32) -> i32 {
    for s in 0..128 {
        if s == 42 {
            continue;
        }
        if scan_to_key(s) == k {
            return s;
        }
    }
    0
}

pub struct Controls {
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
    pub mouseb_backward: i32,
    pub mouseb_use: i32,
    pub mouseb_speed: i32,
    pub mouseb_strafeleft: i32,
    pub mouseb_straferight: i32,
    pub mouseb_turnleft: i32,
    pub mouseb_turnright: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub use_mouse: bool,
    pub mouse_sensitivity: i32,
    pub dclick_use: bool,
    pub joyb_speed: i32,
}

impl Controls {
    pub fn new() -> Controls {
        Controls {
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
            mouseb_backward: -1,
            mouseb_use: -1,
            mouseb_speed: 3,
            mouseb_strafeleft: -1,
            mouseb_straferight: -1,
            mouseb_turnleft: -1,
            mouseb_turnright: -1,
            mouseb_prevweapon: -1,
            mouseb_nextweapon: -1,
            use_mouse: true,
            mouse_sensitivity: 5,
            dclick_use: true,
            joyb_speed: 2,
        }
    }
}

pub struct InputState {
    pub ctl: Controls,
    pub events: Vec<Event>,
    pub gamekeydown: Vec<bool>,
    pub mousebuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub sendpause: bool,
    pub sendsave: bool,
    pub savegameslot: i32,
    pub next_weapon: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub cheat_pos: Vec<usize>,
    pub cheat_args: Vec<Vec<u8>>,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
}

impl InputState {
    pub fn new() -> InputState {
        InputState {
            ctl: Controls::new(),
            events: Vec::new(),
            gamekeydown: vec![false; 256],
            mousebuttons: [false; 8],
            mousex: 0,
            mousey: 0,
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
            cheat_pos: vec![0; 17],
            cheat_args: vec![Vec::new(); 17],
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
        }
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
    pub fn post_event(&mut self, ev: Event) {
        if self.inp.events.len() >= 63 {
            // the ring overflows: everything waiting is lost
            self.inp.events.clear();
            return;
        }
        self.inp.events.push(ev);
    }

    pub fn process_events(&mut self) {
        let evs = std::mem::take(&mut self.inp.events);
        for ev in evs.iter() {
            if ev.type_ == EV_QUIT {
                self.m_quit_request();
                continue;
            }
            if self.m_responder(ev) {
                continue;
            }
            self.g_responder(ev);
        }
    }

    fn g_responder(&mut self, ev: &Event) -> bool {
        if self.gamemode == COMMERCIAL && self.wad.check_num_for_name("MAP01") < 0 {
            return true;
        }
        // view of another player
        if self.gamestate == GS_LEVEL && ev.type_ == EV_KEYDOWN && ev.data1 == self.inp.ctl.key_spy && (self.io.playdemo_parm || self.deathmatch == 0) {
            loop {
                self.displayplayer = (self.displayplayer + 1) % MAXPLAYERS;
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                    break;
                }
            }
            return true;
        }
        // title loop: any key opens the menu
        if self.gameaction == GA_NOTHING && !self.io.playdemo_parm && (self.demoplayback || self.gamestate == GS_DEMOSCREEN) {
            if ev.type_ == EV_KEYDOWN || (ev.type_ == EV_MOUSE && ev.data1 != 0) {
                self.m_start_control_panel();
                return true;
            }
            return false;
        }
        if self.gamestate == GS_LEVEL {
            if self.hu_responder(ev) {
                return true;
            }
            self.cheat_responder(ev);
            if self.am_responder(ev) {
                return true;
            }
        }
        if self.gamestate == GS_FINALE && ev.type_ == EV_KEYDOWN {
            if self.cast_key() {
                return true;
            }
        }
        match ev.type_ {
            EV_KEYDOWN => {
                if ev.data1 == self.inp.ctl.key_pause {
                    self.inp.sendpause = true;
                } else if ev.data1 >= 0 && ev.data1 < 256 {
                    self.inp.gamekeydown[ev.data1 as usize] = true;
                }
                if ev.data1 == self.inp.ctl.key_prevweapon {
                    self.inp.next_weapon = -1;
                } else if ev.data1 == self.inp.ctl.key_nextweapon {
                    self.inp.next_weapon = 1;
                }
                true
            }
            EV_KEYUP => {
                if ev.data1 >= 0 && ev.data1 < 256 {
                    self.inp.gamekeydown[ev.data1 as usize] = false;
                }
                false
            }
            EV_MOUSE => {
                for b in 0..8 {
                    self.inp.mousebuttons[b] = ev.data1 & (1 << b) != 0;
                }
                let s = self.inp.ctl.mouse_sensitivity + 5;
                self.inp.mousex = ev.data2 * s / 10;
                self.inp.mousey = ev.data3 * s / 10;
                if self.inp.ctl.mouseb_prevweapon >= 0 && ev.data1 & (1 << self.inp.ctl.mouseb_prevweapon) != 0 {
                    self.inp.next_weapon = -1;
                } else if self.inp.ctl.mouseb_nextweapon >= 0 && ev.data1 & (1 << self.inp.ctl.mouseb_nextweapon) != 0 {
                    self.inp.next_weapon = 1;
                }
                true
            }
            _ => false,
        }
    }

    pub fn clear_input(&mut self) {
        for k in self.inp.gamekeydown.iter_mut() {
            *k = false;
        }
        self.inp.mousebuttons = [false; 8];
        self.inp.mousex = 0;
        self.inp.mousey = 0;
        self.inp.sendpause = false;
        self.inp.sendsave = false;
    }

    fn key(&self, k: i32) -> bool {
        k >= 0 && k < 256 && self.inp.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        b >= 0 && b < 8 && self.inp.mousebuttons[b as usize]
    }

    fn can_choose_weapon(&self, w: i32) -> bool {
        let p = &self.players[self.consoleplayer];
        if !p.weaponowned[w as usize] {
            return false;
        }
        if w == WP_SUPERSHOTGUN && self.gamemode != COMMERCIAL {
            return false;
        }
        if (w == WP_PLASMA || w == WP_BFG) && self.gamemode == SHAREWARE {
            return false;
        }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
            return false;
        }
        true
    }

    fn next_weapon_number(&self, dir: i32) -> i32 {
        let p = &self.players[self.consoleplayer];
        let cur = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
        let mut i = 0usize;
        for (k, w) in WEAPON_ORDER.iter().enumerate() {
            if w.0 == cur {
                i = k;
            }
        }
        let start = i;
        loop {
            i = ((i as i32 + dir).rem_euclid(9)) as usize;
            if i == start || self.can_choose_weapon(WEAPON_ORDER[i].0) {
                break;
            }
        }
        WEAPON_ORDER[i].1
    }

    /// Chapter 01 §2.5.
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let c = &self.inp.ctl;
        let strafe = self.key(c.key_strafe) || self.mb(c.mouseb_strafe);
        let speed = (self.key(c.key_speed) || self.mb(c.mouseb_speed) || c.joyb_speed >= 20) as usize;
        let mut forward: i32 = 0;
        let mut side: i32 = 0;
        let turnkey = self.key(c.key_right) || self.key(c.key_left) || self.mb(c.mouseb_turnleft) || self.mb(c.mouseb_turnright);
        if turnkey {
            self.inp.turnheld += 1;
        } else {
            self.inp.turnheld = 0;
        }
        let c = &self.inp.ctl;
        let tspeed = if self.inp.turnheld < 6 { 2 } else { speed };
        let angleturn = [640, 1280, 320];
        let mut turn: i32 = 0;
        let right = self.key(c.key_right) || self.mb(c.mouseb_turnright);
        let left = self.key(c.key_left) || self.mb(c.mouseb_turnleft);
        if strafe {
            if right {
                side += self.inp.sidemove[speed];
            }
            if left {
                side -= self.inp.sidemove[speed];
            }
        } else {
            if right {
                turn -= angleturn[tspeed];
            }
            if left {
                turn += angleturn[tspeed];
            }
        }
        if self.key(c.key_up) {
            forward += self.inp.forwardmove[speed];
        }
        if self.key(c.key_down) {
            forward -= self.inp.forwardmove[speed];
        }
        if self.key(c.key_straferight) || self.mb(c.mouseb_straferight) {
            side += self.inp.sidemove[speed];
        }
        if self.key(c.key_strafeleft) || self.mb(c.mouseb_strafeleft) {
            side -= self.inp.sidemove[speed];
        }
        cmd.chatchar = self.hu_dequeue_chat_char();
        let c = &self.inp.ctl;
        if self.key(c.key_fire) || self.mb(c.mouseb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        let usedown = self.key(c.key_use) || self.mb(c.mouseb_use);
        if usedown {
            cmd.buttons |= BT_USE;
            self.inp.dclicks = 0;
        }
        if self.gamestate == GS_LEVEL && self.inp.next_weapon != 0 {
            let n = self.next_weapon_number(self.inp.next_weapon);
            cmd.buttons |= BT_CHANGE;
            cmd.buttons |= (n as u8) << BT_WEAPONSHIFT;
        } else {
            let c = &self.inp.ctl;
            for i in 0..8 {
                if self.key(c.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE;
                    cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                    break;
                }
            }
        }
        self.inp.next_weapon = 0;
        let c = &self.inp.ctl;
        if self.mb(c.mouseb_forward) {
            forward += self.inp.forwardmove[speed];
        }
        if self.mb(c.mouseb_backward) {
            forward -= self.inp.forwardmove[speed];
        }
        if self.inp.ctl.dclick_use {
            // forward button double click
            let bstate = self.mb(self.inp.ctl.mouseb_forward);
            if bstate != self.inp.dclickstate && self.inp.dclicktime > 1 {
                self.inp.dclickstate = bstate;
                if bstate {
                    self.inp.dclicks += 1;
                }
                if self.inp.dclicks == 2 {
                    cmd.buttons |= BT_USE;
                    self.inp.dclicks = 0;
                } else {
                    self.inp.dclicktime = 0;
                }
            } else {
                self.inp.dclicktime += 1;
                if self.inp.dclicktime > 20 {
                    self.inp.dclicks = 0;
                    self.inp.dclickstate = false;
                }
            }
            let bstate = self.mb(self.inp.ctl.mouseb_strafe);
            if bstate != self.inp.dclickstate2 && self.inp.dclicktime2 > 1 {
                self.inp.dclickstate2 = bstate;
                if bstate {
                    self.inp.dclicks2 += 1;
                }
                if self.inp.dclicks2 == 2 {
                    cmd.buttons |= BT_USE;
                    self.inp.dclicks2 = 0;
                } else {
                    self.inp.dclicktime2 = 0;
                }
            } else {
                self.inp.dclicktime2 += 1;
                if self.inp.dclicktime2 > 20 {
                    self.inp.dclicks2 = 0;
                    self.inp.dclickstate2 = false;
                }
            }
        }
        forward += self.inp.mousey;
        if strafe {
            side += self.inp.mousex * 2;
        } else {
            turn -= self.inp.mousex * 0x8;
        }
        self.inp.mousex = 0;
        self.inp.mousey = 0;
        let maxplmove = self.inp.forwardmove[1];
        if forward > maxplmove {
            forward = maxplmove;
        } else if forward < -maxplmove {
            forward = -maxplmove;
        }
        if side > maxplmove {
            side = maxplmove;
        } else if side < -maxplmove {
            side = -maxplmove;
        }
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = turn as i16;
        if self.inp.sendpause {
            self.inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if self.inp.sendsave {
            self.inp.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.inp.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if self.demorecording {
            let t = (cmd.angleturn as i16).wrapping_add(self.turn_carry);
            let rounded = (((t as i32 + 128) as u32 & 0xff00) as u16) as i16;
            self.turn_carry = t.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }

    pub fn set_turbo(&mut self, scale: i32) {
        self.inp.forwardmove = [0x19 * scale / 100, 0x32 * scale / 100];
        self.inp.sidemove = [0x18 * scale / 100, 0x28 * scale / 100];
    }

    // ---------------- cheats (chapter 01 §9) ----------------

    /// Offers a key to one cheat. Returns true when the cheat is complete.
    fn cheat_check(&mut self, idx: usize, key: u8, nargs: usize) -> bool {
        let code = self.cheat_codes[idx].clone();
        let pos = self.inp.cheat_pos[idx];
        if pos < code.len() {
            if key == code[pos] {
                self.inp.cheat_pos[idx] += 1;
            } else {
                self.inp.cheat_pos[idx] = 0;
                self.inp.cheat_args[idx].clear();
                return false;
            }
            if self.inp.cheat_pos[idx] == code.len() && nargs == 0 {
                self.inp.cheat_pos[idx] = 0;
                return true;
            }
            return false;
        }
        // reading arguments
        self.inp.cheat_args[idx].push(key);
        if self.inp.cheat_args[idx].len() >= nargs {
            self.inp.cheat_pos[idx] = 0;
            return true;
        }
        false
    }

    fn cheat_empty_complete(&self, idx: usize) -> bool {
        self.cheat_codes[idx].is_empty()
    }

    pub fn cheat_key(&mut self, idx: usize, key: u8, nargs: usize) -> bool {
        if self.cheat_empty_complete(idx) {
            if nargs == 0 {
                return true;
            }
            // a shortened code with digits never works
            return false;
        }
        if nargs > 0 && self.cheat_codes[idx].len() < CHEAT_NAMES[idx].1.len() {
            return false;
        }
        self.cheat_check(idx, key, nargs)
    }

    fn cheat_responder(&mut self, ev: &Event) {
        if ev.type_ != EV_KEYDOWN {
            return;
        }
        if self.netgame {
            return;
        }
        let key = (ev.data1 & 0xff) as u8;
        self.cheat_feed(key);
    }

    pub fn cheat_feed(&mut self, key: u8) {
        if self.netgame {
            return;
        }
        let cp = self.consoleplayer;
        if self.gameskill != SK_NIGHTMARE {
            // group 1: first only
            if self.cheat_key(CH_GOD, key, 0) {
                self.players[cp].cheats ^= CF_GODMODE;
                if self.players[cp].cheats & CF_GODMODE != 0 {
                    let mo = self.players[cp].mo;
                    if mo >= 0 {
                        self.mobjs[mo as usize].health = 100;
                    }
                    self.players[cp].health = 100;
                    self.players[cp].message = T_CHEAT_GOD_MODE_ON as i32;
                } else {
                    self.players[cp].message = T_CHEAT_GOD_MODE_OFF as i32;
                }
            } else if self.cheat_key(CH_AMMO, key, 0) {
                self.cheat_give_all(false);
                self.players[cp].message = T_CHEAT_WEAPONS as i32;
            } else if self.cheat_key(CH_AMMOKEYS, key, 0) {
                self.cheat_give_all(true);
                self.players[cp].message = T_CHEAT_WEAPONS_AND_KEYS as i32;
            } else if self.cheat_key(CH_MUSIC, key, 2) {
                let a = self.inp.cheat_args[CH_MUSIC].clone();
                self.inp.cheat_args[CH_MUSIC].clear();
                self.players[cp].message = T_CHEAT_MUSIC as i32;
                let d0 = a[0] as i32 - b'0' as i32;
                let d1 = a[1] as i32 - b'0' as i32;
                if self.gamemode == COMMERCIAL || self.gameversion < EXE_ULTIMATE {
                    let n = d0 * 10 + d1;
                    if n > 35 && self.gameversion >= EXE_1_8 {
                        self.players[cp].message = T_CHEAT_NO_SUCH_MUSIC as i32;
                    } else {
                        let m = MUS_RUNNIN + n - 1;
                        if m < 1 {
                            crate::fatal("Bad music number");
                        }
                        self.change_music(m, true);
                    }
                } else {
                    let n = 9 * (d0 - 1) + (d1 - 1);
                    if n > 31 {
                        self.players[cp].message = T_CHEAT_NO_SUCH_MUSIC as i32;
                    } else {
                        let m = MUS_E1M1 + n;
                        if m < 1 {
                            crate::fatal("Bad music number");
                        }
                        self.change_music(m, true);
                    }
                }
            } else if self.cheat_key(if self.gamemode == COMMERCIAL { CH_NOCLIP2 } else { CH_NOCLIP1 }, key, 0) {
                self.players[cp].cheats ^= CF_NOCLIP;
                self.players[cp].message =
                    if self.players[cp].cheats & CF_NOCLIP != 0 { T_CHEAT_NO_CLIPPING_ON } else { T_CHEAT_NO_CLIPPING_OFF } as i32;
            }
            // group 2: all six
            let behold = [CH_BEHOLD_V, CH_BEHOLD_S, CH_BEHOLD_I, CH_BEHOLD_R, CH_BEHOLD_A, CH_BEHOLD_L];
            for (i, &c) in behold.iter().enumerate() {
                if self.cheat_key(c, key, 0) {
                    if self.players[cp].powers[i] == 0 {
                        self.give_power(cp, i);
                    } else if i != PW_STRENGTH {
                        self.players[cp].powers[i] = 1;
                    } else {
                        self.players[cp].powers[i] = 0;
                    }
                    self.players[cp].message = T_CHEAT_POWER_UP_TOGGLED as i32;
                }
            }
            // group 3: first only
            if self.cheat_key(CH_BEHOLD, key, 0) {
                self.players[cp].message = T_CHEAT_POWER_UP_LIST as i32;
            } else if self.cheat_key(CH_CHAINSAW, key, 0) {
                self.players[cp].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.players[cp].message = T_CHEAT_CHAINSAW as i32;
            } else if self.cheat_key(CH_MYPOS, key, 0) {
                let mo = self.players[cp].mo;
                if mo >= 0 {
                    let m = self.mobjs[mo as usize];
                    let t = self.text(T_CHEAT_POSITION);
                    let s = t
                        .replacen("%x", &format!("{:x}", m.angle), 1)
                        .replacen("%x", &format!("{:x}", m.x as u32), 1)
                        .replacen("%x", &format!("{:x}", m.y as u32), 1);
                    self.players[cp].message = -2;
                    self.players[cp].message_str = s;
                }
            }
        }
        // group 4: idclev
        if self.cheat_key(CH_CLEV, key, 2) {
            let a = self.inp.cheat_args[CH_CLEV].clone();
            self.inp.cheat_args[CH_CLEV].clear();
            let (mut epsd, mut map);
            if self.gamemode == COMMERCIAL {
                epsd = 0;
                map = (a[0] as i32 - b'0' as i32) * 10 + a[1] as i32 - b'0' as i32;
            } else {
                epsd = a[0] as i32 - b'0' as i32;
                map = a[1] as i32 - b'0' as i32;
            }
            if self.gameversion == EXE_CHEX {
                if epsd > 1 {
                    epsd = 1;
                }
                if map > 5 {
                    map = 5;
                }
            }
            if epsd < 1 && self.gamemode != COMMERCIAL {
                return;
            }
            if epsd > 4 && self.gamemode != COMMERCIAL {
                return;
            }
            if epsd == 4 && self.gameversion < EXE_ULTIMATE {
                return;
            }
            if map < 1 {
                return;
            }
            if self.gamemode == COMMERCIAL && map > 40 {
                return;
            }
            if self.gamemode != COMMERCIAL && map > 9 {
                return;
            }
            self.players[cp].message = T_CHEAT_CHANGING_LEVEL as i32;
            let sk = self.gameskill;
            self.defered_init_new(sk, epsd, map);
        }
    }

    fn cheat_give_all(&mut self, keys: bool) {
        let cp = self.consoleplayer;
        let p = &mut self.players[cp];
        p.armorpoints = 200;
        p.armortype = 2;
        for i in 0..NUMWEAPONS {
            p.weaponowned[i] = true;
        }
        for i in 0..NUMAMMO {
            p.ammo[i] = p.maxammo[i];
        }
        if keys {
            for i in 0..NUMCARDS {
                p.cards[i] = true;
            }
        }
    }

    pub fn change_music(&mut self, m: i32, looping: bool) {
        self.start_music(m, looping);
    }
}
