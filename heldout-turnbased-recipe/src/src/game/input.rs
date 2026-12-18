//! Making the local player's command (chapter 01 §2) and the settings file (§8).
//! Keys are numbered with the classic key codes below; the window part translates its keys.

use super::*;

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
pub const KEY_PRTSCR: i32 = 0x80 + 0x59;
pub const KEY_HOME: i32 = 0x80 + 0x47;
pub const KEY_END: i32 = 0x80 + 0x4f;
pub const KEY_PGUP: i32 = 0x80 + 0x49;
pub const KEY_PGDN: i32 = 0x80 + 0x51;
pub const KEY_INS: i32 = 0x80 + 0x52;
pub const KEY_DEL: i32 = 0x80 + 0x53;
pub const KEYP_MINUS: i32 = KEY_MINUS;
pub const KEYP_PLUS: i32 = 0x80 + 0x4e;
pub const KEYP_MULTIPLY: i32 = b'*' as i32;
pub const KEYP_5: i32 = 0x80 + 0x4c;

/// Scan code (settings file) to key code.
pub fn scancode_to_key(sc: i32) -> i32 {
    const ROW: &[u8] = b"\x00\x1b1234567890-=\x7f\tqwertyuiop[]\r\x00asdfghjkl;'`\x00\\zxcvbnm,./";
    match sc {
        1..=53 => {
            let c = ROW[sc as usize] as i32;
            match sc {
                29 => KEY_RCTRL,
                42 => KEY_RSHIFT,
                _ => c,
            }
        }
        54 => KEY_RSHIFT,
        55 => KEYP_MULTIPLY,
        56 => KEY_RALT,
        57 => b' ' as i32,
        58 => KEY_CAPSLOCK,
        59..=68 => KEY_F1 + (sc - 59),
        69 => KEY_PAUSE,
        70 => KEY_SCRLCK,
        71 => KEY_HOME,
        72 => KEY_UPARROW,
        73 => KEY_PGUP,
        74 => KEYP_MINUS,
        75 => KEY_LEFTARROW,
        76 => KEYP_5,
        77 => KEY_RIGHTARROW,
        78 => KEYP_PLUS,
        79 => KEY_END,
        80 => KEY_DOWNARROW,
        81 => KEY_PGDN,
        82 => KEY_INS,
        83 => KEY_DEL,
        87 => KEY_F11,
        88 => KEY_F12,
        126 => KEY_PRTSCR,
        _ => 0,
    }
}

pub fn key_to_scancode(key: i32) -> i32 {
    if key == KEY_RSHIFT {
        return 54;
    }
    for sc in 1..128 {
        if scancode_to_key(sc) == key && key != 0 {
            return sc;
        }
    }
    0
}

/// The settings of chapter 01 §8.2 and those of the variant.
#[derive(Clone, Debug)]
pub struct Config {
    pub values: Vec<(String, String)>,
}

pub const DEFAULTS: &[(&str, &str)] = &[
    ("mouse_sensitivity", "5"),
    ("sfx_volume", "8"),
    ("music_volume", "8"),
    ("show_messages", "1"),
    ("key_right", "77"),
    ("key_left", "75"),
    ("key_up", "72"),
    ("key_down", "80"),
    ("key_strafeleft", "51"),
    ("key_straferight", "52"),
    ("key_fire", "29"),
    ("key_use", "57"),
    ("key_strafe", "56"),
    ("key_speed", "54"),
    ("key_wait", "44"),
    ("use_mouse", "1"),
    ("mouseb_fire", "0"),
    ("mouseb_strafe", "1"),
    ("mouseb_forward", "2"),
    ("use_joystick", "0"),
    ("joyb_fire", "0"),
    ("joyb_strafe", "1"),
    ("joyb_use", "3"),
    ("joyb_speed", "2"),
    ("screenblocks", "9"),
    ("detaillevel", "0"),
    ("snd_channels", "8"),
    ("usegamma", "0"),
    ("chatmacro0", "\"No\""),
    ("chatmacro1", "\"I'm ready to kick butt!\""),
    ("chatmacro2", "\"I'm OK.\""),
    ("chatmacro3", "\"I'm not looking too good!\""),
    ("chatmacro4", "\"Help!\""),
    ("chatmacro5", "\"You suck!\""),
    ("chatmacro6", "\"Next time, scumbag...\""),
    ("chatmacro7", "\"Come here!\""),
    ("chatmacro8", "\"I'll take care of it.\""),
    ("chatmacro9", "\"Yes\""),
    ("mouseb_speed", "3"),
    ("mouseb_strafeleft", "-1"),
    ("mouseb_straferight", "-1"),
    ("mouseb_turnleft", "-1"),
    ("mouseb_turnright", "-1"),
    ("mouseb_backward", "-1"),
    ("mouseb_use", "-1"),
    ("mouseb_prevweapon", "-1"),
    ("mouseb_nextweapon", "-1"),
    ("joyb_strafeleft", "-1"),
    ("joyb_straferight", "-1"),
    ("joyb_prevweapon", "-1"),
    ("joyb_nextweapon", "-1"),
    ("dclick_use", "1"),
    ("key_pause", "69"),
    ("key_spy", "88"),
    ("key_demo_quit", "16"),
    ("key_weapon1", "2"),
    ("key_weapon2", "3"),
    ("key_weapon3", "4"),
    ("key_weapon4", "5"),
    ("key_weapon5", "6"),
    ("key_weapon6", "7"),
    ("key_weapon7", "8"),
    ("key_weapon8", "9"),
    ("key_prevweapon", "0"),
    ("key_nextweapon", "0"),
    ("snd_pitchshift", "0"),
    ("snd_musicdevice", "3"),
    ("fullscreen", "0"),
    ("window_scale", "3"),
    ("mouse_grab", "1"),
];

pub fn parse_number(s: &str) -> Option<i32> {
    let s = s.trim();
    let (neg, s) = if let Some(r) = s.strip_prefix('-') { (true, r) } else { (false, s) };
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if s.len() > 1 && s.starts_with('0') {
        i64::from_str_radix(&s[1..], 8).ok()?
    } else {
        s.parse::<i64>().ok()?
    };
    Some(if neg { -v as i32 } else { v as i32 })
}

impl Config {
    pub fn defaults() -> Config {
        Config { values: DEFAULTS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
    }

    pub fn load(path: &str) -> Config {
        let mut c = Config::defaults();
        if let Ok(text) = std::fs::read(path) {
            let text = String::from_utf8_lossy(&text);
            for line in text.lines() {
                let line = line.trim_end_matches(|ch: char| !ch.is_ascii_graphic());
                let mut it = line.splitn(2, |ch: char| ch.is_whitespace());
                let name = it.next().unwrap_or("").trim();
                let value = it.next().unwrap_or("").trim();
                if name.is_empty() || value.is_empty() {
                    continue;
                }
                if let Some(e) = c.values.iter_mut().find(|(n, _)| n == name) {
                    e.1 = value.to_string();
                }
            }
        }
        c
    }

    pub fn save(&self, path: &str) {
        let mut s = String::new();
        for (n, v) in &self.values {
            let pad = if n.len() < 30 { 30 - n.len() } else { 1 };
            s.push_str(n);
            for _ in 0..pad {
                s.push(' ');
            }
            s.push_str(v);
            s.push('\n');
        }
        let _ = std::fs::write(path, s);
    }

    pub fn get_str(&self, name: &str) -> String {
        let v = self.values.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone()).unwrap_or_default();
        v.trim_matches('"').to_string()
    }

    pub fn get(&self, name: &str) -> i32 {
        parse_number(&self.get_str(name)).unwrap_or(0)
    }

    pub fn set(&mut self, name: &str, v: i32) {
        if let Some(e) = self.values.iter_mut().find(|(n, _)| n == name) {
            e.1 = v.to_string();
        } else {
            self.values.push((name.to_string(), v.to_string()));
        }
    }

    pub fn key(&self, name: &str) -> i32 {
        let sc = self.get(name);
        if !(0..=127).contains(&sc) {
            return 0;
        }
        scancode_to_key(sc)
    }
}

/// Everything needed to make commands.
#[derive(Clone, Debug)]
pub struct InputState {
    pub gamekeydown: Vec<bool>,
    pub mousebuttons: [bool; 8],
    pub joybuttons: [bool; 8],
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
    pub sendpause: bool,
    pub sendsave: bool,
    pub next_weapon: i32,
    pub carry: i16,
    pub shorttics: bool,
    pub ticdup: i32,
    pub turbo_scale: i32,
    // bindings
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
    pub key_wait: i32,
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapons: [i32; 8],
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
    pub dclick_use: bool,
    pub use_mouse: bool,
    pub use_joystick: bool,
    pub mouse_sensitivity: i32,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
}

pub const ANGLETURN: [i32; 3] = [640, 1280, 320];

impl InputState {
    pub fn from_config(c: &Config) -> InputState {
        let mut ws = [0; 8];
        for (i, w) in ws.iter_mut().enumerate() {
            *w = c.key(&format!("key_weapon{}", i + 1));
        }
        InputState {
            gamekeydown: vec![false; 512],
            mousebuttons: [false; 8],
            joybuttons: [false; 8],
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
            sendpause: false,
            sendsave: false,
            next_weapon: 0,
            carry: 0,
            shorttics: false,
            ticdup: 1,
            turbo_scale: 100,
            key_right: c.key("key_right"),
            key_left: c.key("key_left"),
            key_up: c.key("key_up"),
            key_down: c.key("key_down"),
            key_strafeleft: c.key("key_strafeleft"),
            key_straferight: c.key("key_straferight"),
            key_fire: c.key("key_fire"),
            key_use: c.key("key_use"),
            key_strafe: c.key("key_strafe"),
            key_speed: c.key("key_speed"),
            key_wait: c.key("key_wait"),
            key_pause: c.key("key_pause"),
            key_spy: c.key("key_spy"),
            key_demo_quit: c.key("key_demo_quit"),
            key_weapons: ws,
            key_prevweapon: c.key("key_prevweapon"),
            key_nextweapon: c.key("key_nextweapon"),
            mouseb_fire: c.get("mouseb_fire"),
            mouseb_strafe: c.get("mouseb_strafe"),
            mouseb_forward: c.get("mouseb_forward"),
            mouseb_speed: c.get("mouseb_speed"),
            mouseb_strafeleft: c.get("mouseb_strafeleft"),
            mouseb_straferight: c.get("mouseb_straferight"),
            mouseb_turnleft: c.get("mouseb_turnleft"),
            mouseb_turnright: c.get("mouseb_turnright"),
            mouseb_backward: c.get("mouseb_backward"),
            mouseb_use: c.get("mouseb_use"),
            mouseb_prevweapon: c.get("mouseb_prevweapon"),
            mouseb_nextweapon: c.get("mouseb_nextweapon"),
            joyb_fire: c.get("joyb_fire"),
            joyb_strafe: c.get("joyb_strafe"),
            joyb_use: c.get("joyb_use"),
            joyb_speed: c.get("joyb_speed"),
            joyb_strafeleft: c.get("joyb_strafeleft"),
            joyb_straferight: c.get("joyb_straferight"),
            joyb_prevweapon: c.get("joyb_prevweapon"),
            joyb_nextweapon: c.get("joyb_nextweapon"),
            dclick_use: c.get("dclick_use") != 0,
            use_mouse: c.get("use_mouse") != 0,
            use_joystick: c.get("use_joystick") != 0,
            mouse_sensitivity: c.get("mouse_sensitivity"),
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
        }
    }

    pub fn set_turbo(&mut self, scale: i32) {
        self.turbo_scale = scale;
        self.forwardmove = [0x19 * scale / 100, 0x32 * scale / 100];
        self.sidemove = [0x18 * scale / 100, 0x28 * scale / 100];
    }

    fn key(&self, k: i32) -> bool {
        k > 0 && (k as usize) < self.gamekeydown.len() && self.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        b >= 0 && (b as usize) < 8 && self.mousebuttons[b as usize]
    }
    fn jb(&self, b: i32) -> bool {
        b >= 0 && (b as usize) < 8 && self.joybuttons[b as usize]
    }

    /// Everything counts as released (chapter 01 §4.2 step 5).
    pub fn reset(&mut self) {
        for k in self.gamekeydown.iter_mut() {
            *k = false;
        }
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 8];
        self.mousex = 0;
        self.mousey = 0;
        self.joyxmove = 0;
        self.joyymove = 0;
        self.joystrafemove = 0;
        self.sendpause = false;
        self.sendsave = false;
    }
}

/// Weapon order for next/previous (chapter 01 §2.6).
const WEAPON_ORDER: [(i32, i32); 9] = [
    (WP_FIST, WP_FIST),
    (WP_CHAINSAW, WP_FIST),
    (WP_PISTOL, WP_PISTOL),
    (WP_SHOTGUN, WP_SHOTGUN),
    (WP_SUPERSHOTGUN, WP_SHOTGUN),
    (WP_CHAINGUN, WP_CHAINGUN),
    (WP_MISSILE, WP_MISSILE),
    (WP_PLASMA, WP_PLASMA),
    (WP_BFG, WP_BFG),
];

/// A report from the devices, already in key codes.
#[derive(Clone, Copy, Debug)]
pub enum InputEvent {
    KeyDown(i32),
    KeyUp(i32),
    Mouse { buttons: u8, dx: i32, dy: i32 },
    Joystick { buttons: u8, x: i32, y: i32, strafe: i32 },
}

impl Game {
    fn weapon_selectable(&self, w: i32) -> bool {
        let p = &self.players[self.consoleplayer];
        if self.gamemode != GameMode::Commercial && w == WP_SUPERSHOTGUN {
            return false;
        }
        if self.gamemode == GameMode::Shareware && (w == WP_PLASMA || w == WP_BFG) {
            return false;
        }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
            return false;
        }
        p.weaponowned[w as usize]
    }

    fn next_weapon(&self, dir: i32) -> i32 {
        let p = &self.players[self.consoleplayer];
        let cur = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
        let start = WEAPON_ORDER.iter().position(|w| w.0 == cur).unwrap_or(0) as i32;
        let mut i = start;
        loop {
            i = (i + dir).rem_euclid(WEAPON_ORDER.len() as i32);
            if i == start || self.weapon_selectable(WEAPON_ORDER[i as usize].0) {
                break;
            }
        }
        WEAPON_ORDER[i as usize].1
    }

    /// The player's controls (§2.2 step 6). Returns true if the report was used.
    pub fn input_responder(&mut self, ev: InputEvent) -> bool {
        let inp = &mut self.input;
        match ev {
            InputEvent::KeyDown(k) => {
                if k == inp.key_pause {
                    inp.sendpause = true;
                    return true;
                }
                if k == inp.key_prevweapon && k != 0 {
                    inp.next_weapon = -1;
                } else if k == inp.key_nextweapon && k != 0 {
                    inp.next_weapon = 1;
                }
                if (k as usize) < inp.gamekeydown.len() {
                    inp.gamekeydown[k as usize] = true;
                }
                true
            }
            InputEvent::KeyUp(k) => {
                if (k as usize) < inp.gamekeydown.len() {
                    inp.gamekeydown[k as usize] = false;
                }
                false
            }
            InputEvent::Mouse { buttons, dx, dy } => {
                for i in 0..8 {
                    let down = buttons & (1 << i) != 0;
                    if down && !inp.mousebuttons[i] {
                        if i as i32 == inp.mouseb_prevweapon {
                            inp.next_weapon = -1;
                        } else if i as i32 == inp.mouseb_nextweapon {
                            inp.next_weapon = 1;
                        }
                    }
                    inp.mousebuttons[i] = down;
                }
                inp.mousex = dx * (inp.mouse_sensitivity + 5) / 10;
                inp.mousey = dy * (inp.mouse_sensitivity + 5) / 10;
                true
            }
            InputEvent::Joystick { buttons, x, y, strafe } => {
                for i in 0..8 {
                    inp.joybuttons[i] = buttons & (1 << i) != 0;
                }
                inp.joyxmove = x;
                inp.joyymove = y;
                inp.joystrafemove = strafe;
                true
            }
        }
    }

    /// Chapter 01 §2.5.
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let in_level = self.gamestate == GameState::Level;
        let next_weapon_target = if self.input.next_weapon != 0 && in_level && self.players[self.consoleplayer].mo.is_some() {
            Some(self.next_weapon(self.input.next_weapon))
        } else {
            None
        };
        let recording_rounding = self.gl.demorecording || self.input.shorttics;
        let inp = &mut self.input;
        let strafe = inp.key(inp.key_strafe) || inp.mb(inp.mouseb_strafe) || inp.jb(inp.joyb_strafe);
        let speed = (inp.key(inp.key_speed) || inp.jb(inp.joyb_speed) || inp.mb(inp.mouseb_speed) || inp.joyb_speed >= 20) as usize;
        let mut forward = 0i32;
        let mut side = 0i32;
        let turn_right = inp.key(inp.key_right) || inp.mb(inp.mouseb_turnright);
        let turn_left = inp.key(inp.key_left) || inp.mb(inp.mouseb_turnleft);
        if inp.joyxmove < 0 || inp.joyxmove > 0 || turn_right || turn_left {
            inp.turnheld += inp.ticdup;
        } else {
            inp.turnheld = 0;
        }
        let tspeed = if inp.turnheld < 6 { 2 } else { speed };
        let mut angleturn = 0i32;
        if strafe {
            if turn_right {
                side += inp.sidemove[speed];
            }
            if turn_left {
                side -= inp.sidemove[speed];
            }
            if inp.joyxmove > 0 {
                side += inp.sidemove[speed];
            }
            if inp.joyxmove < 0 {
                side -= inp.sidemove[speed];
            }
        } else {
            if turn_right {
                angleturn -= ANGLETURN[tspeed];
            }
            if turn_left {
                angleturn += ANGLETURN[tspeed];
            }
            if inp.joyxmove > 0 {
                angleturn -= ANGLETURN[tspeed];
            }
            if inp.joyxmove < 0 {
                angleturn += ANGLETURN[tspeed];
            }
        }
        if inp.key(inp.key_up) {
            forward += inp.forwardmove[speed];
        }
        if inp.key(inp.key_down) || inp.mb(inp.mouseb_backward) {
            forward -= inp.forwardmove[speed];
        }
        if inp.joyymove < 0 {
            forward += inp.forwardmove[speed];
        }
        if inp.joyymove > 0 {
            forward -= inp.forwardmove[speed];
        }
        if inp.key(inp.key_straferight) || inp.mb(inp.mouseb_straferight) || inp.jb(inp.joyb_straferight) || inp.joystrafemove > 0 {
            side += inp.sidemove[speed];
        }
        if inp.key(inp.key_strafeleft) || inp.mb(inp.mouseb_strafeleft) || inp.jb(inp.joyb_strafeleft) || inp.joystrafemove < 0 {
            side -= inp.sidemove[speed];
        }
        if inp.key(inp.key_fire) || inp.mb(inp.mouseb_fire) || inp.jb(inp.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if inp.key(inp.key_use) || inp.jb(inp.joyb_use) || inp.mb(inp.mouseb_use) {
            cmd.buttons |= BT_USE;
            inp.dclicks = 0;
        }
        if inp.key(inp.key_wait) {
            cmd.buttons |= BT_WAIT;
        }
        // weapon
        if let Some(w) = next_weapon_target {
            cmd.buttons |= BT_CHANGE;
            cmd.buttons |= (w as u8) << BT_WEAPONSHIFT;
        } else {
            for i in 0..8 {
                if inp.key(inp.key_weapons[i]) {
                    cmd.buttons |= BT_CHANGE;
                    cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                    break;
                }
            }
        }
        inp.next_weapon = 0;
        if inp.mb(inp.mouseb_forward) {
            forward += inp.forwardmove[speed];
        }
        // double clicks
        if inp.dclick_use {
            let bstrafe = inp.mb(inp.mouseb_strafe) || inp.jb(inp.joyb_strafe);
            let bforward = inp.mb(inp.mouseb_forward);
            if bforward != inp.dclickstate && inp.dclicktime > 1 {
                inp.dclickstate = bforward;
                if inp.dclickstate {
                    inp.dclicks += 1;
                }
                if inp.dclicks == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks = 0;
                } else {
                    inp.dclicktime = 0;
                }
            } else {
                inp.dclicktime += inp.ticdup;
                if inp.dclicktime > 20 {
                    inp.dclicks = 0;
                    inp.dclickstate = false;
                }
            }
            if bstrafe != inp.dclickstate2 && inp.dclicktime2 > 1 {
                inp.dclickstate2 = bstrafe;
                if inp.dclickstate2 {
                    inp.dclicks2 += 1;
                }
                if inp.dclicks2 == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks2 = 0;
                } else {
                    inp.dclicktime2 = 0;
                }
            } else {
                inp.dclicktime2 += inp.ticdup;
                if inp.dclicktime2 > 20 {
                    inp.dclicks2 = 0;
                    inp.dclickstate2 = false;
                }
            }
        }
        forward += inp.mousey;
        if strafe {
            side += inp.mousex * 2;
        } else {
            angleturn -= inp.mousex * 8;
        }
        inp.mousex = 0;
        inp.mousey = 0;
        let maxplmove = inp.forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if inp.sendpause {
            inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if inp.sendsave {
            inp.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.gl.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if recording_rounding {
            let desired = cmd.angleturn.wrapping_add(inp.carry);
            let rounded = (desired as i32 + 128) & 0xff00;
            inp.carry = desired.wrapping_sub(rounded as i16);
            cmd.angleturn = rounded as i16;
        }
        cmd
    }

    /// Change of the viewed player (chapter 01 §2.3).
    pub fn spy_key(&mut self) {
        if self.gamestate != GameState::Level || (self.deathmatch != 0 && !self.gl.singledemo) {
            return;
        }
        loop {
            self.displayplayer = (self.displayplayer + 1) % MAXPLAYERS;
            if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                break;
            }
        }
    }
}
