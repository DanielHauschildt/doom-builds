//! Events, responders, cheats and building commands (chapter 01 §2, §8, §9; chapter 12 §2, §3).
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvType { KeyDown, KeyUp, Mouse, Joystick }

/// An input report. For keys data1 is the key code below (letters and digits are their lower-case ASCII).
/// Mouse: data1 = buttons held (bit 0 left, 1 right, 2 middle), data2 = movement right, data3 = movement forward.
/// Joystick: data1 = buttons held, data2 = x axis (-1, 0, 1), data3 = y axis (-1 forward, 1 backward).
#[derive(Clone, Copy, Debug)]
pub struct Event { pub ty: EvType, pub data1: i32, pub data2: i32, pub data3: i32 }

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
pub const KEY_PGUP: i32 = 0x80 + 0x49;
pub const KEY_KEYPAD5: i32 = 0x80 + 0x4c;
pub const KEY_END: i32 = 0x80 + 0x4f;
pub const KEY_PGDN: i32 = 0x80 + 0x51;
pub const KEY_INS: i32 = 0x80 + 0x52;
pub const KEY_DEL: i32 = 0x80 + 0x53;
pub const KEY_PRTSCR: i32 = 0x80 + 0x7e;

/// "No key" / "no button".
pub const NOKEY: i32 = -1;

/// Keyboard numbers of the settings file (chapter 01 §8.1) and the key codes they stand for.
const SCANCODES: &[(i32, i32)] = &[
    (1, KEY_ESCAPE), (2, b'1' as i32), (3, b'2' as i32), (4, b'3' as i32), (5, b'4' as i32), (6, b'5' as i32),
    (7, b'6' as i32), (8, b'7' as i32), (9, b'8' as i32), (10, b'9' as i32), (11, b'0' as i32),
    (12, b'-' as i32), (13, b'=' as i32), (14, KEY_BACKSPACE), (15, KEY_TAB),
    (16, b'q' as i32), (17, b'w' as i32), (18, b'e' as i32), (19, b'r' as i32), (20, b't' as i32),
    (21, b'y' as i32), (22, b'u' as i32), (23, b'i' as i32), (24, b'o' as i32), (25, b'p' as i32),
    (26, b'[' as i32), (27, b']' as i32), (28, KEY_ENTER), (29, KEY_RCTRL),
    (30, b'a' as i32), (31, b's' as i32), (32, b'd' as i32), (33, b'f' as i32), (34, b'g' as i32),
    (35, b'h' as i32), (36, b'j' as i32), (37, b'k' as i32), (38, b'l' as i32),
    (39, b';' as i32), (40, b'\'' as i32), (41, b'`' as i32), (42, KEY_RSHIFT), (43, b'\\' as i32),
    (44, b'z' as i32), (45, b'x' as i32), (46, b'c' as i32), (47, b'v' as i32), (48, b'b' as i32),
    (49, b'n' as i32), (50, b'm' as i32), (51, b',' as i32), (52, b'.' as i32), (53, b'/' as i32),
    (54, KEY_RSHIFT), (55, b'*' as i32), (56, KEY_RALT), (57, b' ' as i32), (58, KEY_CAPSLOCK),
    (59, KEY_F1), (60, KEY_F2), (61, KEY_F3), (62, KEY_F4), (63, KEY_F5), (64, KEY_F6), (65, KEY_F7),
    (66, KEY_F8), (67, KEY_F9), (68, KEY_F10), (69, KEY_PAUSE), (70, KEY_SCRLCK),
    (71, KEY_HOME), (72, KEY_UPARROW), (73, KEY_PGUP), (74, KEY_MINUS), (75, KEY_LEFTARROW),
    (76, KEY_KEYPAD5), (77, KEY_RIGHTARROW), (78, b'+' as i32), (79, KEY_END), (80, KEY_DOWNARROW),
    (81, KEY_PGDN), (82, KEY_INS), (83, KEY_DEL), (87, KEY_F11), (88, KEY_F12), (126, KEY_PRTSCR),
];

fn scan_to_key(n: i64) -> i32 {
    if !(0..=127).contains(&n) { return NOKEY; }
    SCANCODES.iter().find(|(s, _)| *s as i64 == n).map(|(_, k)| *k).unwrap_or(NOKEY)
}

fn key_to_scan(k: i32) -> i32 {
    if k == KEY_RSHIFT { return 54; }
    SCANCODES.iter().find(|(_, kk)| *kk == k).map(|(s, _)| *s).unwrap_or(0)
}

/// Number by chapter 01 §8.1: decimal, hexadecimal after 0x, octal after a leading 0.
fn parse_number(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') { neg = b[i] == b'-'; i += 1; }
    let (radix, start) = if b.len() >= i + 2 && b[i] == b'0' && (b[i + 1] == b'x' || b[i + 1] == b'X') { (16, i + 2) }
        else if i < b.len() && b[i] == b'0' { (8, i) } else { (10, i) };
    let mut v: i64 = 0;
    let mut any = false;
    for &c in &b[start..] {
        let d = match (c as char).to_digit(radix) { Some(d) => d as i64, None => break };
        v = v.wrapping_mul(radix as i64).wrapping_add(d);
        any = true;
    }
    if !any { return None; }
    Some(if neg { -v } else { v })
}

/// The settings of chapter 01 §8.2 (sound volumes live in `g.snd`).
#[derive(Clone)]
pub struct Settings {
    pub mouse_sensitivity: i32,
    pub show_messages: i32,
    pub key_right: i32, pub key_left: i32, pub key_up: i32, pub key_down: i32,
    pub key_strafeleft: i32, pub key_straferight: i32,
    pub key_fire: i32, pub key_use: i32, pub key_strafe: i32, pub key_speed: i32,
    pub use_mouse: i32,
    pub mouseb_fire: i32, pub mouseb_strafe: i32, pub mouseb_forward: i32,
    pub use_joystick: i32,
    pub joyb_fire: i32, pub joyb_strafe: i32, pub joyb_use: i32, pub joyb_speed: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacro: [String; 10],
    // further controls
    pub mouseb_speed: i32,
    pub mouseb_strafeleft: i32, pub mouseb_straferight: i32, pub mouseb_turnleft: i32, pub mouseb_turnright: i32,
    pub mouseb_backward: i32, pub mouseb_use: i32, pub mouseb_prevweapon: i32, pub mouseb_nextweapon: i32,
    pub joyb_strafeleft: i32, pub joyb_straferight: i32, pub joyb_prevweapon: i32, pub joyb_nextweapon: i32,
    pub dclick_use: i32,
    pub key_pause: i32, pub key_spy: i32, pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32, pub key_nextweapon: i32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            mouse_sensitivity: 5, show_messages: 1,
            key_right: KEY_RIGHTARROW, key_left: KEY_LEFTARROW, key_up: KEY_UPARROW, key_down: KEY_DOWNARROW,
            key_strafeleft: b',' as i32, key_straferight: b'.' as i32,
            key_fire: KEY_RCTRL, key_use: b' ' as i32, key_strafe: KEY_RALT, key_speed: KEY_RSHIFT,
            use_mouse: 1, mouseb_fire: 0, mouseb_strafe: 1, mouseb_forward: 2,
            use_joystick: 0, joyb_fire: 0, joyb_strafe: 1, joyb_use: 3, joyb_speed: 2,
            screenblocks: 9, detaillevel: 0, snd_channels: 8, usegamma: 0,
            chatmacro: ["No", "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", "Help!", "You suck!",
                "Next time, scumbag...", "Come here!", "I'll take care of it.", "Yes"].map(|s| s.to_string()),
            mouseb_speed: 3,
            mouseb_strafeleft: -1, mouseb_straferight: -1, mouseb_turnleft: -1, mouseb_turnright: -1,
            mouseb_backward: -1, mouseb_use: -1, mouseb_prevweapon: -1, mouseb_nextweapon: -1,
            joyb_strafeleft: -1, joyb_straferight: -1, joyb_prevweapon: -1, joyb_nextweapon: -1,
            dclick_use: 1,
            key_pause: KEY_PAUSE, key_spy: KEY_F12, key_demo_quit: b'q' as i32,
            key_weapon: [b'1' as i32, b'2' as i32, b'3' as i32, b'4' as i32, b'5' as i32, b'6' as i32, b'7' as i32, b'8' as i32],
            key_prevweapon: NOKEY, key_nextweapon: NOKEY,
        }
    }
}

enum Val { Int(i32), Key(i32), Str(String) }

const MAIN_NAMES: &[&str] = &[
    "mouse_sensitivity", "sfx_volume", "music_volume", "show_messages",
    "key_right", "key_left", "key_up", "key_down", "key_strafeleft", "key_straferight",
    "key_fire", "key_use", "key_strafe", "key_speed",
    "use_mouse", "mouseb_fire", "mouseb_strafe", "mouseb_forward",
    "use_joystick", "joyb_fire", "joyb_strafe", "joyb_use", "joyb_speed",
    "screenblocks", "detaillevel", "snd_channels", "usegamma",
    "chatmacro0", "chatmacro1", "chatmacro2", "chatmacro3", "chatmacro4",
    "chatmacro5", "chatmacro6", "chatmacro7", "chatmacro8", "chatmacro9",
];
const EXTRA_NAMES: &[&str] = &[
    "mouseb_speed", "mouseb_strafeleft", "mouseb_straferight", "mouseb_turnleft", "mouseb_turnright",
    "mouseb_backward", "mouseb_use", "mouseb_prevweapon", "mouseb_nextweapon",
    "joyb_strafeleft", "joyb_straferight", "joyb_prevweapon", "joyb_nextweapon", "dclick_use",
    "key_pause", "key_spy", "key_demo_quit",
    "key_weapon1", "key_weapon2", "key_weapon3", "key_weapon4", "key_weapon5", "key_weapon6", "key_weapon7", "key_weapon8",
    "key_prevweapon", "key_nextweapon",
];

impl Settings {
    fn slot(&mut self, name: &str) -> Option<(&mut i32, bool)> {
        let s = self;
        Some(match name {
            "mouse_sensitivity" => (&mut s.mouse_sensitivity, false),
            "show_messages" => (&mut s.show_messages, false),
            "key_right" => (&mut s.key_right, true), "key_left" => (&mut s.key_left, true),
            "key_up" => (&mut s.key_up, true), "key_down" => (&mut s.key_down, true),
            "key_strafeleft" => (&mut s.key_strafeleft, true), "key_straferight" => (&mut s.key_straferight, true),
            "key_fire" => (&mut s.key_fire, true), "key_use" => (&mut s.key_use, true),
            "key_strafe" => (&mut s.key_strafe, true), "key_speed" => (&mut s.key_speed, true),
            "use_mouse" => (&mut s.use_mouse, false),
            "mouseb_fire" => (&mut s.mouseb_fire, false), "mouseb_strafe" => (&mut s.mouseb_strafe, false),
            "mouseb_forward" => (&mut s.mouseb_forward, false),
            "use_joystick" => (&mut s.use_joystick, false),
            "joyb_fire" => (&mut s.joyb_fire, false), "joyb_strafe" => (&mut s.joyb_strafe, false),
            "joyb_use" => (&mut s.joyb_use, false), "joyb_speed" => (&mut s.joyb_speed, false),
            "screenblocks" => (&mut s.screenblocks, false), "detaillevel" => (&mut s.detaillevel, false),
            "snd_channels" => (&mut s.snd_channels, false), "usegamma" => (&mut s.usegamma, false),
            "mouseb_speed" => (&mut s.mouseb_speed, false),
            "mouseb_strafeleft" => (&mut s.mouseb_strafeleft, false), "mouseb_straferight" => (&mut s.mouseb_straferight, false),
            "mouseb_turnleft" => (&mut s.mouseb_turnleft, false), "mouseb_turnright" => (&mut s.mouseb_turnright, false),
            "mouseb_backward" => (&mut s.mouseb_backward, false), "mouseb_use" => (&mut s.mouseb_use, false),
            "mouseb_prevweapon" => (&mut s.mouseb_prevweapon, false), "mouseb_nextweapon" => (&mut s.mouseb_nextweapon, false),
            "joyb_strafeleft" => (&mut s.joyb_strafeleft, false), "joyb_straferight" => (&mut s.joyb_straferight, false),
            "joyb_prevweapon" => (&mut s.joyb_prevweapon, false), "joyb_nextweapon" => (&mut s.joyb_nextweapon, false),
            "dclick_use" => (&mut s.dclick_use, false),
            "key_pause" => (&mut s.key_pause, true), "key_spy" => (&mut s.key_spy, true),
            "key_demo_quit" => (&mut s.key_demo_quit, true),
            "key_prevweapon" => (&mut s.key_prevweapon, true), "key_nextweapon" => (&mut s.key_nextweapon, true),
            _ => {
                if let Some(d) = name.strip_prefix("key_weapon") {
                    match d.parse::<usize>() { Ok(n) if (1..=8).contains(&n) => (&mut s.key_weapon[n - 1], true), _ => return None }
                } else { return None; }
            }
        })
    }
}

/// Progress of one cheat (chapter 01 §9.1).
#[derive(Clone, Default)]
pub struct Cheat {
    pub name: &'static str,
    code: Vec<u8>,
    params: bool,
    never: bool,
    p: usize,
    pub args: [u8; 2],
}

impl Cheat {
    fn new(name: &'static str, code: Vec<u8>) -> Cheat {
        let params = name == "idmus" || name == "idclev";
        // A shortened code of a cheat with digits never works (chapter 15 §5).
        let never = params && code.len() < name.len();
        Cheat { name, code, params, never, p: 0, args: [0; 2] }
    }
    /// Offers one key; true when the cheat is complete.
    fn check(&mut self, key: u8) -> bool {
        if self.never { return false; }
        let n = self.code.len();
        if self.params && self.p >= n {
            self.args[self.p - n] = key;
            self.p += 1;
        } else if self.p < n && self.code[self.p] == key {
            self.p += 1;
        } else {
            self.p = 0;
        }
        let end = n + if self.params { 2 } else { 0 };
        if self.p >= end {
            self.p = 0;
            return true;
        }
        false
    }
}

pub struct InputState {
    pub events: VecDeque<Event>,
    pub cfg: Settings,
    pub gamekeydown: [bool; 256],
    pub mousebuttons: [bool; 8],
    pub joybuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub sendpause: bool,
    /// Set by the saving code (G_SaveGame): the next command carries the save button with `g.savegameslot`.
    pub sendsave: bool,
    pub turnheld: i32,
    dclickstate: bool,
    dclicktime: i32,
    dclicks: i32,
    dclickstate2: bool,
    dclicktime2: i32,
    dclicks2: i32,
    next_weapon: i32,
    carry: i16,
    pub shorttics: bool,
    pub config_path: String,
    pub extra_config_path: Option<String>,
    pub cheats: Vec<Cheat>,
}

impl Default for InputState {
    fn default() -> InputState {
        InputState {
            events: VecDeque::new(), cfg: Settings::default(), gamekeydown: [false; 256], mousebuttons: [false; 8],
            joybuttons: [false; 8], mousex: 0, mousey: 0, joyxmove: 0, joyymove: 0, sendpause: false, sendsave: false,
            turnheld: 0, dclickstate: false, dclicktime: 0, dclicks: 0, dclickstate2: false, dclicktime2: 0, dclicks2: 0,
            next_weapon: 0, carry: 0, shorttics: false, config_path: String::new(), extra_config_path: None, cheats: Vec::new(),
        }
    }
}

impl InputState {
    /// Chapter 01 §4.2 step 5.
    pub fn clear_for_level(&mut self) {
        self.gamekeydown = [false; 256];
        self.joyxmove = 0;
        self.joyymove = 0;
        self.mousex = 0;
        self.mousey = 0;
        self.sendpause = false;
        self.sendsave = false;
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 8];
    }
    fn key(&self, k: i32) -> bool { (0..256).contains(&k) && self.gamekeydown[k as usize] }
    fn mb(&self, b: i32) -> bool { (0..8).contains(&b) && self.mousebuttons[b as usize] }
    fn jb(&self, b: i32) -> bool { (0..8).contains(&b) && self.joybuttons[b as usize] }
}

const CHEAT_ORDER: [&str; 17] = [
    "iddqd", "idfa", "idkfa", "idmus", "idspispopd", "idclip",
    "idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl",
    "idbehold", "idchoppers", "idmypos", "idclev", "iddt",
];

/// Weapon order of chapter 01 §2.6: (weapon, number in the command).
const WEAPON_ORDER: [(usize, usize); 9] = [
    (WP_FIST, WP_FIST), (WP_CHAINSAW, WP_FIST), (WP_PISTOL, WP_PISTOL), (WP_SHOTGUN, WP_SHOTGUN),
    (WP_SUPERSHOTGUN, WP_SHOTGUN), (WP_CHAINGUN, WP_CHAINGUN), (WP_MISSILE, WP_MISSILE), (WP_PLASMA, WP_PLASMA), (WP_BFG, WP_BFG),
];

impl Game {
    /// Reports wait in a ring of 64 places; when 64 wait, the ring counts as empty (chapter 01 §2.1).
    pub fn post_event(&mut self, ev: Event) {
        self.input.events.push_back(ev);
        if self.input.events.len() >= 64 { self.input.events.clear(); }
    }

    /// The program was started with -playdemo (not -timedemo).
    pub fn started_with_playdemo(&self) -> bool { self.singledemo && !self.timingdemo }


    /// Hands waiting events to the responders (menu first, then the game).
    pub fn d_process_events(&mut self) {
        if self.gamemode == GameMode::Commercial && self.wad.check_num("MAP01").is_none() {
            self.input.events.clear();
            return;
        }
        while let Some(ev) = self.input.events.pop_front() {
            if ev.ty == EvType::Mouse && self.input.cfg.use_mouse == 0 { continue; }
            if ev.ty == EvType::Joystick && self.input.cfg.use_joystick == 0 { continue; }
            if self.m_responder(&ev) { continue; }
            self.g_responder(&ev);
        }
        self.demo_quit_key = self.input.key(self.input.cfg.key_demo_quit);
    }

    /// G_Responder: chapter 01 §2.2 steps 2 to 6.
    fn g_responder(&mut self, ev: &Event) -> bool {
        // looking through another player's eyes
        if self.gamestate == GameState::Level && ev.ty == EvType::KeyDown && ev.data1 == self.input.cfg.key_spy
            && (self.started_with_playdemo() || self.deathmatch == 0) {
            loop {
                self.displayplayer += 1;
                if self.displayplayer == MAXPLAYERS { self.displayplayer = 0; }
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer { break; }
            }
            return true;
        }
        // the title loop
        if self.gameaction == GameAction::Nothing && !self.started_with_playdemo()
            && (self.demoplayback || self.gamestate == GameState::DemoScreen) {
            let opens = match ev.ty {
                EvType::KeyDown => true,
                EvType::Mouse | EvType::Joystick => ev.data1 != 0,
                EvType::KeyUp => false,
            };
            if opens { self.m_start_control_panel(); return true; }
            return false;
        }
        if self.gamestate == GameState::Level {
            if self.hu_responder(ev) { return true; }
            if ev.ty == EvType::KeyDown { self.st_cheat_responder(ev.data1); }
            if self.am_responder(ev) { return true; }
        }
        if self.gamestate == GameState::Finale {
            if self.f_responder(ev) { return true; }
        }
        let cfg = &self.input.cfg;
        match ev.ty {
            EvType::KeyDown => {
                if ev.data1 == cfg.key_pause {
                    self.input.sendpause = true;
                    return true;
                }
                if ev.data1 == cfg.key_prevweapon { self.input.next_weapon = -1; }
                else if ev.data1 == cfg.key_nextweapon { self.input.next_weapon = 1; }
                if (0..256).contains(&ev.data1) { self.input.gamekeydown[ev.data1 as usize] = true; }
                true
            }
            EvType::KeyUp => {
                if (0..256).contains(&ev.data1) { self.input.gamekeydown[ev.data1 as usize] = false; }
                false
            }
            EvType::Mouse => {
                let (prev, next) = (cfg.mouseb_prevweapon, cfg.mouseb_nextweapon);
                let sens = cfg.mouse_sensitivity;
                for b in 0..8 {
                    let down = ev.data1 & (1 << b) != 0;
                    if down && !self.input.mousebuttons[b] {
                        if b as i32 == prev { self.input.next_weapon = -1; } else if b as i32 == next { self.input.next_weapon = 1; }
                    }
                    self.input.mousebuttons[b] = down;
                }
                self.input.mousex = ev.data2.wrapping_mul(sens + 5) / 10;
                self.input.mousey = ev.data3.wrapping_mul(sens + 5) / 10;
                true
            }
            EvType::Joystick => {
                let (prev, next) = (cfg.joyb_prevweapon, cfg.joyb_nextweapon);
                for b in 0..8 {
                    let down = ev.data1 & (1 << b) != 0;
                    if down && !self.input.joybuttons[b] {
                        if b as i32 == prev { self.input.next_weapon = -1; } else if b as i32 == next { self.input.next_weapon = 1; }
                    }
                    self.input.joybuttons[b] = down;
                }
                self.input.joyxmove = ev.data2;
                self.input.joyymove = ev.data3;
                true
            }
        }
    }

    // ---------------- cheats (chapter 01 §9) ----------------

    fn cheats_ready(&mut self) {
        if !self.input.cheats.is_empty() { return; }
        for name in CHEAT_ORDER {
            let code = self.cheat_codes.get(name).cloned().unwrap_or_else(|| name.as_bytes().to_vec());
            self.input.cheats.push(Cheat::new(name, code));
        }
    }

    /// Offers a key to one cheat; true when it is complete. Its two digits (if any) are in the result.
    pub fn cheat_check(&mut self, name: &str, key: i32) -> Option<[u8; 2]> {
        self.cheats_ready();
        let c = self.input.cheats.iter_mut().find(|c| c.name == name)?;
        if c.check(key as u8) { Some(c.args) } else { None }
    }

    fn cheat_msg(&mut self, key: &str) {
        let t = self.text(key);
        let cp = self.consoleplayer;
        self.players[cp].message = Some(t);
    }

    /// The cheats of chapter 01 §9 (ST_Responder). Never keeps the key.
    pub fn st_cheat_responder(&mut self, key: i32) {
        if self.netgame { return; }
        let cp = self.consoleplayer;
        if self.gameskill != 4 {
            let noclip = if self.gamemode == GameMode::Commercial { "idclip" } else { "idspispopd" };
            if self.cheat_check("iddqd", key).is_some() {
                self.players[cp].cheats ^= CF_GODMODE;
                if self.players[cp].cheats & CF_GODMODE != 0 {
                    if let Some(m) = self.players[cp].mo { self.mobjs[m].health = 100; }
                    self.players[cp].health = 100;
                    self.cheat_msg("cheat god mode on");
                } else {
                    self.cheat_msg("cheat god mode off");
                }
            } else if self.cheat_check("idfa", key).is_some() {
                self.give_arsenal(cp);
                self.cheat_msg("cheat weapons");
            } else if self.cheat_check("idkfa", key).is_some() {
                self.give_arsenal(cp);
                self.players[cp].cards = [true; 6];
                self.cheat_msg("cheat weapons and keys");
            } else if let Some(args) = self.cheat_check("idmus", key) {
                self.cheat_music(args);
            } else if self.cheat_check(noclip, key).is_some() {
                self.players[cp].cheats ^= CF_NOCLIP;
                if self.players[cp].cheats & CF_NOCLIP != 0 { self.cheat_msg("cheat no clipping on"); } else { self.cheat_msg("cheat no clipping off"); }
            }
            const BEHOLD: [&str; 6] = ["idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl"];
            for (i, name) in BEHOLD.iter().enumerate() {
                if self.cheat_check(name, key).is_some() {
                    if self.players[cp].powers[i] == 0 {
                        self.give_power(cp, i);
                    } else if i != PW_STRENGTH {
                        self.players[cp].powers[i] = 1;
                    } else {
                        self.players[cp].powers[i] = 0;
                    }
                    self.cheat_msg("cheat power-up toggled");
                }
            }
            if self.cheat_check("idbehold", key).is_some() {
                self.cheat_msg("cheat power-up list");
            } else if self.cheat_check("idchoppers", key).is_some() {
                self.players[cp].weaponowned[WP_CHAINSAW] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.cheat_msg("cheat chainsaw");
            } else if self.cheat_check("idmypos", key).is_some() {
                let (a, x, y) = match self.players[cp].mo {
                    Some(m) => (self.mobjs[m].angle as u32, self.mobjs[m].x as u32, self.mobjs[m].y as u32),
                    None => (0, 0, 0),
                };
                let t = self.text("cheat position");
                let mut out = String::new();
                let mut vals = [a, x, y].into_iter();
                let mut rest = t.as_str();
                while let Some(pos) = rest.find("%x") {
                    out.push_str(&rest[..pos]);
                    match vals.next() { Some(v) => out.push_str(&format!("{:x}", v)), None => out.push_str("%x") }
                    rest = &rest[pos + 2..];
                }
                out.push_str(rest);
                self.players[cp].message = Some(out);
            }
        }
        if let Some(args) = self.cheat_check("idclev", key) {
            self.cheat_level(args);
        }
    }

    fn give_arsenal(&mut self, cp: usize) {
        let p = &mut self.players[cp];
        p.armorpoints = 200;
        p.armortype = 2;
        p.weaponowned = [true; NUMWEAPONS];
        for i in 0..NUMAMMO { p.ammo[i] = p.maxammo[i]; }
    }

    /// Chapter 01 §9.5.
    fn cheat_music(&mut self, args: [u8; 2]) {
        self.cheat_msg("cheat music");
        let a = args[0] as i32 - b'0' as i32;
        let b = args[1] as i32 - b'0' as i32;
        let runnin = MUSIC.iter().position(|m| *m == "runnin").unwrap() as i32;
        let e1m1 = MUSIC.iter().position(|m| *m == "e1m1").unwrap() as i32;
        let idx = if self.gamemode == GameMode::Commercial || self.gameversion < GameVersion::Ultimate {
            let n = 10 * a + b;
            if n > 35 && self.gameversion >= GameVersion::V1_8 { self.cheat_msg("cheat no such music"); return; }
            runnin + n - 1
        } else {
            let n = 9 * (a - 1) + (b - 1);
            if n > 31 { self.cheat_msg("cheat no such music"); return; }
            e1m1 + n
        };
        if idx < 1 || idx as usize >= MUSIC.len() { crate::wad::fatal(&format!("Bad music number {}", idx)); }
        self.start_music_by_name(MUSIC[idx as usize], true);
    }

    /// Chapter 01 §9.6.
    fn cheat_level(&mut self, args: [u8; 2]) {
        let a = args[0] as i32 - b'0' as i32;
        let b = args[1] as i32 - b'0' as i32;
        let (epsd, map) = if self.gamemode == GameMode::Commercial {
            let m = a * 10 + b;
            if !(1..=40).contains(&m) { return; }
            (1, m)
        } else {
            let maxep = if self.gameversion >= GameVersion::Ultimate { 4 } else { 3 };
            if a < 1 || a > maxep || !(1..=9).contains(&b) { return; }
            (a, b)
        };
        self.cheat_msg("cheat changing level");
        self.g_defered_init_new(self.gameskill, epsd, map);
    }

    // ---------------- commands (chapter 01 §2.5) ----------------

    fn weapon_selectable(&self, w: usize) -> bool {
        let p = &self.players[self.consoleplayer];
        if w == WP_SUPERSHOTGUN && self.gamemode != GameMode::Commercial { return false; }
        if (w == WP_PLASMA || w == WP_BFG) && self.gamemode == GameMode::Shareware { return false; }
        if !p.weaponowned[w] { return false; }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0 { return false; }
        true
    }

    /// Chapter 01 §2.6.
    fn next_weapon_number(&self, dir: i32) -> usize {
        let p = &self.players[self.consoleplayer];
        let w = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
        let n = WEAPON_ORDER.len() as i32;
        let mut i = WEAPON_ORDER.iter().position(|(ww, _)| *ww == w).unwrap_or(0) as i32;
        let start = i;
        loop {
            i = (i + dir + n) % n;
            if i == start || self.weapon_selectable(WEAPON_ORDER[i as usize].0) { break; }
        }
        WEAPON_ORDER[i as usize].1
    }

    /// Makes the local command for time step `maketic` (chapter 01 §2.5) into self.netcmds[consoleplayer].
    pub fn build_command(&mut self, maketic: i64) {
        let cp = self.consoleplayer;
        let mut cmd = TicCmd::default();
        cmd.consistancy = self.consistancy[cp][(maketic.rem_euclid(128)) as usize];
        let ticdup = self.ticdup;
        let scale = self.turbo_scale;
        let forwardmove = [25 * scale / 100, 50 * scale / 100];
        let sidemove = [24 * scale / 100, 40 * scale / 100];
        const ANGLETURN: [i32; 3] = [640, 1280, 320];

        let inp = &self.input;
        let c = &inp.cfg;
        let strafe = inp.key(c.key_strafe) || inp.mb(c.mouseb_strafe) || inp.jb(c.joyb_strafe);
        let speed = (inp.key(c.key_speed) || inp.jb(c.joyb_speed) || inp.mb(c.mouseb_speed) || c.joyb_speed >= 20) as usize;
        let right = inp.key(c.key_right) || inp.mb(c.mouseb_turnright);
        let left = inp.key(c.key_left) || inp.mb(c.mouseb_turnleft);
        let (jx, jy) = (inp.joyxmove, inp.joyymove);

        let mut forward: i32 = 0;
        let mut side: i32 = 0;
        let mut turn: i32 = 0;

        let turnheld = if jx != 0 || right || left { inp.turnheld + ticdup } else { 0 };
        let tspeed = if turnheld < 6 { 2 } else { speed };

        if strafe {
            if right { side += sidemove[speed]; }
            if left { side -= sidemove[speed]; }
            if jx > 0 { side += sidemove[speed]; }
            if jx < 0 { side -= sidemove[speed]; }
        } else {
            if right { turn -= ANGLETURN[tspeed]; }
            if left { turn += ANGLETURN[tspeed]; }
            if jx > 0 { turn -= ANGLETURN[tspeed]; }
            if jx < 0 { turn += ANGLETURN[tspeed]; }
        }
        if inp.key(c.key_up) { forward += forwardmove[speed]; }
        if inp.key(c.key_down) { forward -= forwardmove[speed]; }
        if jy < 0 { forward += forwardmove[speed]; }
        if jy > 0 { forward -= forwardmove[speed]; }
        if inp.key(c.key_straferight) || inp.mb(c.mouseb_straferight) || inp.jb(c.joyb_straferight) { side += sidemove[speed]; }
        if inp.key(c.key_strafeleft) || inp.mb(c.mouseb_strafeleft) || inp.jb(c.joyb_strafeleft) { side -= sidemove[speed]; }

        let fire = inp.key(c.key_fire) || inp.mb(c.mouseb_fire) || inp.jb(c.joyb_fire);
        let use_ = inp.key(c.key_use) || inp.jb(c.joyb_use) || inp.mb(c.mouseb_use);
        let weapon_keys = c.key_weapon;
        let mforward = inp.mb(c.mouseb_forward);
        let mbackward = inp.mb(c.mouseb_backward);
        let bstrafe = inp.mb(c.mouseb_strafe) || inp.jb(c.joyb_strafe);
        let dclick_use = c.dclick_use != 0;
        let next_weapon = inp.next_weapon;
        self.input.turnheld = turnheld;

        // 6. chat
        cmd.chatchar = self.hu_dequeue_chat_char();
        // 7. buttons
        if fire { cmd.buttons |= BT_ATTACK; }
        if use_ {
            cmd.buttons |= BT_USE;
            self.input.dclicks = 0;
        }
        // 8. weapon
        if self.gamestate == GameState::Level && next_weapon != 0 {
            let w = self.next_weapon_number(next_weapon);
            cmd.buttons |= BT_CHANGE | ((w as u8) << BT_WEAPONSHIFT);
        } else {
            for (i, &k) in weapon_keys.iter().enumerate() {
                if self.input.key(k) {
                    cmd.buttons |= BT_CHANGE | ((i as u8) << BT_WEAPONSHIFT);
                    break;
                }
            }
        }
        self.input.next_weapon = 0;
        // 9. mouse buttons
        if mforward { forward += forwardmove[speed]; }
        if mbackward { forward -= forwardmove[speed]; }
        // 10. double clicks
        if dclick_use {
            let inp = &mut self.input;
            if mforward != inp.dclickstate && inp.dclicktime > 1 {
                inp.dclickstate = mforward;
                if inp.dclickstate { inp.dclicks += 1; }
                if inp.dclicks == 2 { cmd.buttons |= BT_USE; inp.dclicks = 0; } else { inp.dclicktime = 0; }
            } else {
                inp.dclicktime += ticdup;
                if inp.dclicktime > 20 { inp.dclicks = 0; inp.dclickstate = false; }
            }
            if bstrafe != inp.dclickstate2 && inp.dclicktime2 > 1 {
                inp.dclickstate2 = bstrafe;
                if inp.dclickstate2 { inp.dclicks2 += 1; }
                if inp.dclicks2 == 2 { cmd.buttons |= BT_USE; inp.dclicks2 = 0; } else { inp.dclicktime2 = 0; }
            } else {
                inp.dclicktime2 += ticdup;
                if inp.dclicktime2 > 20 { inp.dclicks2 = 0; inp.dclickstate2 = false; }
            }
        }
        // 11. mouse movement
        forward = forward.wrapping_add(self.input.mousey);
        if strafe { side = side.wrapping_add(self.input.mousex.wrapping_mul(2)); }
        else { turn = turn.wrapping_sub(self.input.mousex.wrapping_mul(8)); }
        self.input.mousex = 0;
        self.input.mousey = 0;
        // 12. limits
        let maxplmove = forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = turn as i16;
        // 13. pause and save
        if self.input.sendpause {
            self.input.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if self.input.sendsave {
            self.input.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | (((self.savegameslot as u8) << BTS_SAVESHIFT) & BTS_SAVEMASK);
        }
        // 14. coarser turning while recording (chapter 12 §2)
        if self.demorecording || self.input.shorttics {
            let desired = cmd.angleturn.wrapping_add(self.input.carry);
            let rounded = (desired.wrapping_add(128) as u16 & 0xff00) as i16;
            cmd.angleturn = rounded;
            self.input.carry = desired.wrapping_sub(rounded);
        }
        self.netcmds[cp] = cmd;
    }

    // ---------------- settings (chapter 01 §8) ----------------

    fn default_config_path() -> String {
        let base = std::env::var("XDG_CONFIG_HOME").ok().filter(|s| !s.is_empty())
            .or_else(|| std::env::var("HOME").ok().map(|h| format!("{}/.config", h)))
            .unwrap_or_else(|| ".".to_string());
        format!("{}/necromancer/default.cfg", base)
    }

    fn read_settings_file(&mut self, path: &str) {
        let Ok(data) = std::fs::read(path) else { return; };
        let text = String::from_utf8_lossy(&data).to_string();
        for line in text.lines() {
            let line = line.trim_start();
            let Some(sp) = line.find(|c: char| c.is_whitespace()) else { continue; };
            let name = &line[..sp];
            let mut value = line[sp..].trim_start();
            value = value.trim_end_matches(|c: char| !(' '..='~').contains(&c) || c == ' ');
            if value.is_empty() { continue; }
            if let Some(n) = name.strip_prefix("chatmacro") {
                if let Ok(i) = n.parse::<usize>() {
                    if i < 10 {
                        let v = value.strip_prefix('"').unwrap_or(value);
                        let v = v.strip_suffix('"').unwrap_or(v);
                        self.input.cfg.chatmacro[i] = v.to_string();
                    }
                }
                continue;
            }
            if value.starts_with('"') { continue; }
            let Some(v) = parse_number(value) else { continue; };
            match name {
                "sfx_volume" => self.snd.sfx_volume = (v as i32).clamp(0, 15),
                "music_volume" => self.snd.music_volume = (v as i32).clamp(0, 15),
                _ => {
                    if let Some((slot, is_key)) = self.input.cfg.slot(name) {
                        *slot = if is_key { scan_to_key(v) } else { v as i32 };
                    }
                }
            }
        }
    }

    /// Reads the settings file (chapter 01 §8).
    pub fn load_settings(&mut self, args: &crate::args::Args) {
        self.snd.sfx_volume = 8;
        self.snd.music_volume = 8;
        self.input.shorttics = args.has("-shorttics");
        self.input.config_path = args.value("-config").unwrap_or_else(Self::default_config_path);
        self.input.extra_config_path = args.value("-extraconfig");
        let p = self.input.config_path.clone();
        self.read_settings_file(&p);
        if let Some(e) = self.input.extra_config_path.clone() { self.read_settings_file(&e); }
        let c = &mut self.input.cfg;
        c.screenblocks = c.screenblocks.clamp(3, 11);
        c.detaillevel = c.detaillevel.clamp(0, 1);
        c.usegamma = c.usegamma.clamp(0, 4);
        c.mouse_sensitivity = c.mouse_sensitivity.max(0);
        c.show_messages = (c.show_messages != 0) as i32;
        let (b, d, gm) = (c.screenblocks, c.detaillevel, c.usegamma);
        self.r_set_view_size(b, d);
        self.video.gamma = gm as usize;
    }

    fn setting_value(&mut self, name: &str) -> Option<Val> {
        match name {
            "sfx_volume" => return Some(Val::Int(self.snd.sfx_volume)),
            "music_volume" => return Some(Val::Int(self.snd.music_volume)),
            _ => {}
        }
        if let Some(n) = name.strip_prefix("chatmacro") {
            let i: usize = n.parse().ok()?;
            return Some(Val::Str(self.input.cfg.chatmacro[i].clone()));
        }
        let (slot, is_key) = self.input.cfg.slot(name)?;
        Some(if is_key { Val::Key(*slot) } else { Val::Int(*slot) })
    }

    fn settings_text(&mut self, names: &[&str]) -> String {
        let mut out = String::new();
        for name in names {
            let Some(v) = self.setting_value(name) else { continue; };
            let val = match v {
                Val::Int(i) => i.to_string(),
                Val::Key(k) => key_to_scan(k).to_string(),
                Val::Str(s) => format!("\"{}\"", s),
            };
            let pad = 30usize.saturating_sub(name.len()).max(1);
            out.push_str(name);
            out.push_str(&" ".repeat(pad));
            out.push_str(&val);
            out.push('\n');
        }
        out
    }

    /// Writes the settings file when the program ends normally (chapter 01 §8.1).
    pub fn save_settings(&mut self) {
        if self.input.config_path.is_empty() { return; }
        let path = self.input.config_path.clone();
        let text = match self.input.extra_config_path.clone() {
            Some(extra) => {
                let e = self.settings_text(EXTRA_NAMES);
                if let Some(dir) = std::path::Path::new(&extra).parent() { let _ = std::fs::create_dir_all(dir); }
                let _ = std::fs::write(&extra, e);
                self.settings_text(MAIN_NAMES)
            }
            None => {
                let mut t = self.settings_text(MAIN_NAMES);
                t.push_str(&self.settings_text(EXTRA_NAMES));
                t
            }
        };
        if let Some(dir) = std::path::Path::new(&path).parent() { let _ = std::fs::create_dir_all(dir); }
        let _ = std::fs::write(&path, text);
    }
}
