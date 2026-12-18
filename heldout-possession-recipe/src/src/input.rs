//! Keys, settings and making commands (chapter 01 §2, §8; VARIANT §2). No SDL here:
//! the platform layer translates its events into scan codes (chapter 01 §8.1).
use crate::game::*;

pub mod sc {
    pub const ESCAPE: u8 = 1;
    pub const MINUS: u8 = 12;
    pub const EQUALS: u8 = 13;
    pub const BACKSPACE: u8 = 14;
    pub const TAB: u8 = 15;
    pub const Q: u8 = 16;
    pub const ENTER: u8 = 28;
    pub const CTRL: u8 = 29;
    pub const SHIFT: u8 = 54;
    pub const ALT: u8 = 56;
    pub const SPACE: u8 = 57;
    pub const CAPSLOCK: u8 = 58;
    pub const F1: u8 = 59;
    pub const F10: u8 = 68;
    pub const PAUSE: u8 = 69;
    pub const HOME: u8 = 71;
    pub const UP: u8 = 72;
    pub const PGUP: u8 = 73;
    pub const KP_MINUS: u8 = 74;
    pub const LEFT: u8 = 75;
    pub const RIGHT: u8 = 77;
    pub const KP_PLUS: u8 = 78;
    pub const END: u8 = 79;
    pub const DOWN: u8 = 80;
    pub const PGDN: u8 = 81;
    pub const INSERT: u8 = 82;
    pub const DELETE: u8 = 83;
    pub const F11: u8 = 87;
    pub const F12: u8 = 88;
    pub const PRINTSCREEN: u8 = 126;
}

/// Unshifted character of each scan code (0 = none).
pub fn scan_char(s: u8) -> u8 {
    const T: &[u8; 58] = b"\0\x1b1234567890-=\x08\tqwertyuiop[]\r\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
    match s {
        0..=57 => T[s as usize],
        74 => b'-',
        78 => b'+',
        _ => 0,
    }
}

/// Character with shift held.
pub fn shift_char(c: u8) -> u8 {
    match c {
        b'a'..=b'z' => c - 32,
        b'1' => b'!', b'2' => b'@', b'3' => b'#', b'4' => b'$', b'5' => b'%', b'6' => b'^', b'7' => b'&', b'8' => b'*', b'9' => b'(', b'0' => b')',
        b'-' => b'_', b'=' => b'+', b'[' => b'{', b']' => b'}', b';' => b':', b'\'' => b'"', b'`' => b'~', b'\\' => b'|', b',' => b'<', b'.' => b'>', b'/' => b'?',
        _ => c,
    }
}

pub fn key_name_to_scan(n: &str) -> Option<u8> {
    let n = n.to_ascii_lowercase();
    let named = match n.as_str() {
        "escape" | "esc" => Some(sc::ESCAPE), "enter" | "return" => Some(sc::ENTER), "ctrl" => Some(sc::CTRL), "shift" => Some(sc::SHIFT),
        "alt" => Some(sc::ALT), "space" => Some(sc::SPACE), "tab" => Some(sc::TAB), "backspace" => Some(sc::BACKSPACE),
        "up" => Some(sc::UP), "down" => Some(sc::DOWN), "left" => Some(sc::LEFT), "right" => Some(sc::RIGHT),
        "pause" => Some(sc::PAUSE), "f12" => Some(sc::F12), "f11" => Some(sc::F11), "home" => Some(sc::HOME), "end" => Some(sc::END),
        "pgup" => Some(sc::PGUP), "pgdn" => Some(sc::PGDN), "insert" => Some(sc::INSERT), "delete" => Some(sc::DELETE),
        "minus" => Some(sc::MINUS), "equals" => Some(sc::EQUALS), "comma" => Some(51), "period" => Some(52),
        _ => None,
    };
    if named.is_some() { return named; }
    if let Some(f) = n.strip_prefix('f') { if let Ok(k) = f.parse::<u8>() { if (1..=10).contains(&k) { return Some(sc::F1 + k - 1); } } }
    if n.len() == 1 {
        let c = n.as_bytes()[0];
        return (1..128u8).find(|&s| scan_char(s) == c);
    }
    n.parse::<u8>().ok()
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: i32,
    pub key_right: i32, pub key_left: i32, pub key_up: i32, pub key_down: i32,
    pub key_strafeleft: i32, pub key_straferight: i32,
    pub key_fire: i32, pub key_use: i32, pub key_strafe: i32, pub key_speed: i32,
    pub key_possess: i32,
    pub use_mouse: i32,
    pub mouseb_fire: i32, pub mouseb_strafe: i32, pub mouseb_forward: i32,
    pub use_joystick: i32,
    pub joyb_fire: i32, pub joyb_strafe: i32, pub joyb_use: i32, pub joyb_speed: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
    pub mouseb_speed: i32,
    pub mouseb_strafeleft: i32, pub mouseb_straferight: i32, pub mouseb_turnleft: i32, pub mouseb_turnright: i32,
    pub mouseb_backward: i32, pub mouseb_use: i32, pub mouseb_prevweapon: i32, pub mouseb_nextweapon: i32,
    pub joyb_strafeleft: i32, pub joyb_straferight: i32, pub joyb_prevweapon: i32, pub joyb_nextweapon: i32,
    pub dclick_use: i32,
    pub key_pause: i32, pub key_spy: i32, pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32, pub key_nextweapon: i32,
    pub snd_pitchshift: i32,
    pub mouse_grab: i32,
    pub window_scale: i32,
    pub fullscreen: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mouse_sensitivity: 5, sfx_volume: 8, music_volume: 8, show_messages: 1,
            key_right: 77, key_left: 75, key_up: 72, key_down: 80, key_strafeleft: 51, key_straferight: 52,
            key_fire: 29, key_use: 57, key_strafe: 56, key_speed: 54, key_possess: 16,
            use_mouse: 1, mouseb_fire: 0, mouseb_strafe: 1, mouseb_forward: 2,
            use_joystick: 0, joyb_fire: 0, joyb_strafe: 1, joyb_use: 3, joyb_speed: 2,
            screenblocks: 9, detaillevel: 0, snd_channels: 8, usegamma: 0,
            chatmacros: ["No", "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", "Help!", "You suck!", "Next time, scumbag...", "Come here!", "I'll take care of it.", "Yes"].map(String::from),
            mouseb_speed: 3, mouseb_strafeleft: -1, mouseb_straferight: -1, mouseb_turnleft: -1, mouseb_turnright: -1,
            mouseb_backward: -1, mouseb_use: -1, mouseb_prevweapon: -1, mouseb_nextweapon: -1,
            joyb_strafeleft: -1, joyb_straferight: -1, joyb_prevweapon: -1, joyb_nextweapon: -1,
            dclick_use: 1,
            // The possess key takes q (VARIANT §2), so ending a recording has no key by default.
            key_pause: 69, key_spy: 88, key_demo_quit: 0,
            key_weapon: [2, 3, 4, 5, 6, 7, 8, 9],
            key_prevweapon: 0, key_nextweapon: 0,
            snd_pitchshift: 0, mouse_grab: 1, window_scale: 3, fullscreen: 0,
        }
    }
}

macro_rules! int_settings {
    ($($n:ident),*) => {
        fn int_field(&mut self, name: &str) -> Option<&mut i32> {
            match name { $(stringify!($n) => Some(&mut self.$n),)* _ => None }
        }
        fn int_names() -> &'static [&'static str] { &[$(stringify!($n)),*] }
    };
}

impl Settings {
    int_settings!(mouse_sensitivity, sfx_volume, music_volume, show_messages, key_right, key_left, key_up, key_down,
        key_strafeleft, key_straferight, key_fire, key_use, key_strafe, key_speed, key_possess, use_mouse, mouseb_fire, mouseb_strafe,
        mouseb_forward, use_joystick, joyb_fire, joyb_strafe, joyb_use, joyb_speed, screenblocks, detaillevel, snd_channels,
        usegamma, mouseb_speed, mouseb_strafeleft, mouseb_straferight, mouseb_turnleft, mouseb_turnright, mouseb_backward,
        mouseb_use, mouseb_prevweapon, mouseb_nextweapon, joyb_strafeleft, joyb_straferight, joyb_prevweapon, joyb_nextweapon,
        dclick_use, key_pause, key_spy, key_demo_quit, key_prevweapon, key_nextweapon, snd_pitchshift, mouse_grab, window_scale, fullscreen);

    pub fn load(path: &str) -> Settings {
        let mut s = Settings::default();
        let Ok(text) = std::fs::read_to_string(path) else { return s };
        for line in text.lines() {
            let line = line.trim_end_matches(|c: char| !(' '..='~').contains(&c));
            let mut it = line.splitn(2, char::is_whitespace);
            let Some(name) = it.next() else { continue };
            let Some(val) = it.next() else { continue };
            let val = val.trim();
            if val.is_empty() { continue; }
            if let Some(q) = val.strip_prefix('"') {
                let q = q.strip_suffix('"').unwrap_or(q);
                if let Some(n) = name.strip_prefix("chatmacro") { if let Ok(i) = n.parse::<usize>() { if i < 10 { s.chatmacros[i] = q.to_string(); } } }
                continue;
            }
            let v = if let Some(h) = val.strip_prefix("0x") { i64::from_str_radix(h, 16).ok() }
                else if val.len() > 1 && val.starts_with('0') { i64::from_str_radix(&val[1..], 8).ok() }
                else { val.parse::<i64>().ok() };
            let Some(v) = v else { continue };
            if let Some(n) = name.strip_prefix("key_weapon") { if let Ok(i) = n.parse::<usize>() { if (1..=8).contains(&i) { s.key_weapon[i - 1] = v as i32; } } continue; }
            if let Some(f) = s.int_field(name) { *f = v as i32; }
        }
        s
    }

    pub fn save(&self, path: &str) {
        let mut out = String::new();
        let mut c = self.clone();
        for n in Self::int_names() {
            let v = *c.int_field(n).unwrap();
            out.push_str(&format!("{:<29} {}\n", n, v));
        }
        for i in 0..8 { out.push_str(&format!("{:<29} {}\n", format!("key_weapon{}", i + 1), self.key_weapon[i])); }
        for i in 0..10 { out.push_str(&format!("{:<29} \"{}\"\n", format!("chatmacro{}", i), self.chatmacros[i])); }
        let _ = std::fs::write(path, out);
    }
}

fn key_ok(k: i32) -> Option<usize> { if (1..128).contains(&k) { Some(k as usize) } else { None } }

/// Held controls and the state needed to make commands.
pub struct InputState {
    pub keys: [bool; 256],
    pub mousebuttons: [bool; 8],
    pub joybuttons: [bool; 8],
    pub joyx: i32,
    pub joyy: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub dclicktime: i32, pub dclickstate: bool, pub dclicks: i32,
    pub dclicktime2: i32, pub dclickstate2: bool, pub dclicks2: i32,
    pub next_weapon: i32,
    pub carry: i16,
    pub chat_queue: std::collections::VecDeque<u8>,
    /// -shorttics or recording: round turning.
    pub lowres_turn: bool,
}

impl Default for InputState {
    fn default() -> Self {
        InputState { keys: [false; 256], mousebuttons: [false; 8], joybuttons: [false; 8], joyx: 0, joyy: 0, mousex: 0, mousey: 0,
            turnheld: 0, dclicktime: 0, dclickstate: false, dclicks: 0, dclicktime2: 0, dclickstate2: false, dclicks2: 0,
            next_weapon: 0, carry: 0, chat_queue: Default::default(), lowres_turn: false }
    }
}

const WEAPON_ORDER: [(usize, u8); 9] = [
    (WP_FIST, 0), (WP_CHAINSAW, 0), (WP_PISTOL, 1), (WP_SHOTGUN, 2), (WP_SUPERSHOTGUN, 2), (WP_CHAINGUN, 3), (WP_MISSILE, 4), (WP_PLASMA, 5), (WP_BFG, 6),
];

impl InputState {
    pub fn clear(&mut self) {
        self.keys = [false; 256];
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 8];
        self.joyx = 0; self.joyy = 0; self.mousex = 0; self.mousey = 0;
    }

    fn mb(&self, b: i32) -> bool { b >= 0 && (b as usize) < 8 && self.mousebuttons[b as usize] }
    fn jb(&self, b: i32) -> bool { b >= 0 && (b as usize) < 8 && self.joybuttons[b as usize] }
    fn key(&self, k: i32) -> bool { key_ok(k).map(|k| self.keys[k]).unwrap_or(false) }

    /// Mouse report: movement replaces unused movement (§2.2).
    pub fn mouse_motion(&mut self, s: &Settings, dx: i32, dy: i32) {
        self.mousex = dx * (s.mouse_sensitivity + 5) / 10;
        self.mousey = dy * (s.mouse_sensitivity + 5) / 10;
    }

    fn weapon_selectable(g: &Game, w: usize) -> bool {
        let p = &g.players[g.consoleplayer];
        if !p.weaponowned[w] { return false; }
        if w == WP_SUPERSHOTGUN && g.gamemode != GameMode::Commercial { return false; }
        if (w == WP_PLASMA || w == WP_BFG) && g.gamemode == GameMode::Shareware { return false; }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0 { return false; }
        true
    }

    fn next_weapon_num(g: &Game, dir: i32) -> u8 {
        let p = &g.players[g.consoleplayer];
        let cur = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
        let start = WEAPON_ORDER.iter().position(|w| w.0 == cur).unwrap_or(0) as i32;
        let mut i = start;
        loop {
            i = (i + dir).rem_euclid(9);
            if i == start || Self::weapon_selectable(g, WEAPON_ORDER[i as usize].0) { break; }
        }
        WEAPON_ORDER[i as usize].1
    }

    /// §2.5
    pub fn build_cmd(&mut self, g: &Game, s: &Settings, sendpause: &mut bool, sendsave: &mut bool) -> TicCmd {
        let mut cmd = TicCmd::default();
        let ticdup = g.ticdup;
        let strafe = self.key(s.key_strafe) || self.mb(s.mouseb_strafe) || self.jb(s.joyb_strafe);
        let speed = self.key(s.key_speed) || self.jb(s.joyb_speed) || self.mb(s.mouseb_speed) || s.joyb_speed >= 20;
        let speed = speed as usize;
        let ts = g.turbo_scale;
        let forwardmove = [25 * ts / 100, 50 * ts / 100];
        let sidemove = [24 * ts / 100, 40 * ts / 100];
        let angleturn = [640, 1280, 320];
        let mut forward = 0i32;
        let mut side = 0i32;
        let mut turn = 0i32;

        let turn_r = self.key(s.key_right) || self.mb(s.mouseb_turnright);
        let turn_l = self.key(s.key_left) || self.mb(s.mouseb_turnleft);
        if self.joyx != 0 || turn_r || turn_l { self.turnheld += ticdup; } else { self.turnheld = 0; }
        let tspeed = if self.turnheld < 6 { 2 } else { speed };

        if strafe {
            if turn_r { side += sidemove[speed]; }
            if turn_l { side -= sidemove[speed]; }
            if self.joyx > 0 { side += sidemove[speed]; }
            if self.joyx < 0 { side -= sidemove[speed]; }
        } else {
            if turn_r { turn -= angleturn[tspeed]; }
            if turn_l { turn += angleturn[tspeed]; }
            if self.joyx > 0 { turn -= angleturn[tspeed]; }
            if self.joyx < 0 { turn += angleturn[tspeed]; }
        }
        if self.key(s.key_up) { forward += forwardmove[speed]; }
        if self.key(s.key_down) || self.mb(s.mouseb_backward) { forward -= forwardmove[speed]; }
        if self.joyy < 0 { forward += forwardmove[speed]; }
        if self.joyy > 0 { forward -= forwardmove[speed]; }
        if self.key(s.key_straferight) || self.mb(s.mouseb_straferight) || self.jb(s.joyb_straferight) { side += sidemove[speed]; }
        if self.key(s.key_strafeleft) || self.mb(s.mouseb_strafeleft) || self.jb(s.joyb_strafeleft) { side -= sidemove[speed]; }

        cmd.chatchar = self.chat_queue.pop_front().unwrap_or(0);

        if self.key(s.key_fire) || self.mb(s.mouseb_fire) || self.jb(s.joyb_fire) { cmd.buttons |= BT_ATTACK; }
        if self.key(s.key_use) || self.jb(s.joyb_use) || self.mb(s.mouseb_use) {
            cmd.buttons |= BT_USE;
            self.dclicks = 0;
        }
        // VARIANT §2: possess button, like use
        if self.key(s.key_possess) { cmd.buttons |= BT_POSSESS; }

        if self.next_weapon != 0 && g.gamestate == GameState::Level {
            let w = Self::next_weapon_num(g, self.next_weapon);
            cmd.buttons |= BT_CHANGE | (w << BT_WEAPONSHIFT);
        } else {
            for i in 0..8 {
                if self.key(s.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE | ((i as u8) << BT_WEAPONSHIFT);
                    break;
                }
            }
        }
        self.next_weapon = 0;

        if self.mb(s.mouseb_forward) { forward += forwardmove[speed]; }

        if s.dclick_use != 0 {
            let bstate = self.mb(s.mouseb_forward);
            if bstate != self.dclickstate && self.dclicktime > 1 {
                self.dclickstate = bstate;
                if self.dclickstate { self.dclicks += 1; }
                if self.dclicks == 2 { cmd.buttons |= BT_USE; self.dclicks = 0; } else { self.dclicktime = 0; }
            } else {
                self.dclicktime += ticdup;
                if self.dclicktime > 20 { self.dclicks = 0; self.dclickstate = false; }
            }
            let bstate2 = self.mb(s.mouseb_strafe) || self.jb(s.joyb_strafe);
            if bstate2 != self.dclickstate2 && self.dclicktime2 > 1 {
                self.dclickstate2 = bstate2;
                if self.dclickstate2 { self.dclicks2 += 1; }
                if self.dclicks2 == 2 { cmd.buttons |= BT_USE; self.dclicks2 = 0; } else { self.dclicktime2 = 0; }
            } else {
                self.dclicktime2 += ticdup;
                if self.dclicktime2 > 20 { self.dclicks2 = 0; self.dclickstate2 = false; }
            }
        }

        forward += self.mousey;
        if strafe { side += self.mousex * 2; } else { turn -= self.mousex * 8; }
        self.mousex = 0;
        self.mousey = 0;

        let maxplmove = forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = turn as i16;

        if *sendpause {
            *sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if *sendsave {
            *sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | (((g.savegameslot as u8) << BTS_SAVESHIFT) & BTS_SAVEMASK);
        }
        if self.lowres_turn || g.demorecording {
            let desired = cmd.angleturn.wrapping_add(self.carry);
            let rounded = (desired as i32 + 128) as i16 as i32 & 0xff00;
            let rounded = rounded as i16;
            self.carry = desired.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }
}
