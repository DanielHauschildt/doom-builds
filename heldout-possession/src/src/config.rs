//! Settings file (chapter 01 §8). Keys are stored as scan codes in the file and used as key codes in the program.
use crate::event::*;

#[derive(Clone, Debug)]
pub struct Config {
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: i32,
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
    pub use_mouse: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub use_joystick: i32,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
    // further controls
    pub mouseb_speed: i32,
    pub mouseb_strafeleft: i32,
    pub mouseb_straferight: i32,
    pub mouseb_turnleft: i32,
    pub mouseb_turnright: i32,
    pub mouseb_backward: i32,
    pub mouseb_use: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub joyb_strafeleft: i32,
    pub joyb_straferight: i32,
    pub joyb_prevweapon: i32,
    pub joyb_nextweapon: i32,
    pub dclick_use: i32,
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
    /// VARIANT §2
    pub key_possess: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            show_messages: 1,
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
            use_mouse: 1,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            use_joystick: 0,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            screenblocks: 9,
            detaillevel: 0,
            snd_channels: 8,
            usegamma: 0,
            chatmacros: [
                "No".into(),
                "I'm ready to kick butt!".into(),
                "I'm OK.".into(),
                "I'm not looking too good!".into(),
                "Help!".into(),
                "You suck!".into(),
                "Next time, scumbag...".into(),
                "Come here!".into(),
                "I'll take care of it.".into(),
                "Yes".into(),
            ],
            mouseb_speed: 3,
            mouseb_strafeleft: -1,
            mouseb_straferight: -1,
            mouseb_turnleft: -1,
            mouseb_turnright: -1,
            mouseb_backward: -1,
            mouseb_use: -1,
            mouseb_prevweapon: -1,
            mouseb_nextweapon: -1,
            joyb_strafeleft: -1,
            joyb_straferight: -1,
            joyb_prevweapon: -1,
            joyb_nextweapon: -1,
            dclick_use: 1,
            key_pause: KEY_PAUSE,
            key_spy: KEY_F12,
            key_demo_quit: b'q' as i32,
            key_weapon: [b'1' as i32, b'2' as i32, b'3' as i32, b'4' as i32, b'5' as i32, b'6' as i32, b'7' as i32, b'8' as i32],
            key_prevweapon: 0,
            key_nextweapon: 0,
            key_possess: b'q' as i32,
        }
    }
}

/// Scan code (ch01 §8.1 table) -> key code
pub fn scan_to_key(sc: i32) -> i32 {
    const T: &[(i32, i32)] = &[
        (1, KEY_ESCAPE),
        (12, b'-' as i32),
        (13, b'=' as i32),
        (14, KEY_BACKSPACE),
        (15, KEY_TAB),
        (26, b'[' as i32),
        (27, b']' as i32),
        (28, KEY_ENTER),
        (29, KEY_RCTRL),
        (39, b';' as i32),
        (40, b'\'' as i32),
        (41, b'`' as i32),
        (42, KEY_RSHIFT),
        (54, KEY_RSHIFT),
        (43, b'\\' as i32),
        (51, b',' as i32),
        (52, b'.' as i32),
        (53, b'/' as i32),
        (55, b'*' as i32),
        (56, KEY_RALT),
        (57, b' ' as i32),
        (58, KEY_CAPSLOCK),
        (69, KEY_PAUSE),
        (70, KEY_SCRLCK),
        (71, KEY_HOME),
        (72, KEY_UPARROW),
        (73, KEY_PGUP),
        (74, b'-' as i32),
        (75, KEY_LEFTARROW),
        (76, b'5' as i32),
        (77, KEY_RIGHTARROW),
        (78, b'+' as i32),
        (79, KEY_END),
        (80, KEY_DOWNARROW),
        (81, KEY_PGDN),
        (82, KEY_INS),
        (83, KEY_DEL),
        (87, KEY_F11),
        (88, KEY_F12),
        (126, KEY_PRTSCR),
    ];
    let row1 = b"1234567890";
    if (2..=11).contains(&sc) {
        return row1[(sc - 2) as usize] as i32;
    }
    let q = b"qwertyuiop";
    if (16..=25).contains(&sc) {
        return q[(sc - 16) as usize] as i32;
    }
    let a = b"asdfghjkl";
    if (30..=38).contains(&sc) {
        return a[(sc - 30) as usize] as i32;
    }
    let z = b"zxcvbnm";
    if (44..=50).contains(&sc) {
        return z[(sc - 44) as usize] as i32;
    }
    if (59..=68).contains(&sc) {
        return KEY_F1 + (sc - 59);
    }
    for &(s, k) in T {
        if s == sc {
            return k;
        }
    }
    0
}

pub fn key_to_scan(key: i32) -> i32 {
    if key == KEY_RSHIFT {
        return 54;
    }
    for sc in 1..128 {
        if scan_to_key(sc) == key && key != 0 {
            return sc;
        }
    }
    0
}

fn parse_num(v: &str) -> Option<i32> {
    let v = v.trim();
    let (neg, v) = if let Some(r) = v.strip_prefix('-') { (true, r) } else { (false, v) };
    let n = if let Some(h) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if v.len() > 1 && v.starts_with('0') {
        i64::from_str_radix(&v[1..], 8).ok()?
    } else {
        v.parse::<i64>().ok()?
    };
    Some(if neg { -n as i32 } else { n as i32 })
}

macro_rules! fields {
    ($m:ident) => {
        $m!(mouse_sensitivity, num);
        $m!(sfx_volume, num);
        $m!(music_volume, num);
        $m!(show_messages, num);
        $m!(key_right, key);
        $m!(key_left, key);
        $m!(key_up, key);
        $m!(key_down, key);
        $m!(key_strafeleft, key);
        $m!(key_straferight, key);
        $m!(key_fire, key);
        $m!(key_use, key);
        $m!(key_strafe, key);
        $m!(key_speed, key);
        $m!(use_mouse, num);
        $m!(mouseb_fire, num);
        $m!(mouseb_strafe, num);
        $m!(mouseb_forward, num);
        $m!(use_joystick, num);
        $m!(joyb_fire, num);
        $m!(joyb_strafe, num);
        $m!(joyb_use, num);
        $m!(joyb_speed, num);
        $m!(screenblocks, num);
        $m!(detaillevel, num);
        $m!(snd_channels, num);
        $m!(usegamma, num);
        $m!(mouseb_speed, num);
        $m!(mouseb_strafeleft, num);
        $m!(mouseb_straferight, num);
        $m!(mouseb_turnleft, num);
        $m!(mouseb_turnright, num);
        $m!(mouseb_backward, num);
        $m!(mouseb_use, num);
        $m!(mouseb_prevweapon, num);
        $m!(mouseb_nextweapon, num);
        $m!(joyb_strafeleft, num);
        $m!(joyb_straferight, num);
        $m!(joyb_prevweapon, num);
        $m!(joyb_nextweapon, num);
        $m!(dclick_use, num);
        $m!(key_pause, key);
        $m!(key_spy, key);
        $m!(key_demo_quit, key);
        $m!(key_prevweapon, key);
        $m!(key_nextweapon, key);
        $m!(key_possess, key);
    };
}

impl Config {
    pub fn load(path: &str) -> Config {
        let mut c = Config::default();
        let Ok(text) = std::fs::read_to_string(path) else { return c };
        for line in text.lines() {
            let line = line.trim_end_matches(|ch: char| !ch.is_ascii_graphic());
            let mut it = line.splitn(2, char::is_whitespace);
            let name = it.next().unwrap_or("");
            let Some(val) = it.next() else { continue };
            let val = val.trim();
            if val.is_empty() {
                continue;
            }
            if let Some(n) = name.strip_prefix("chatmacro") {
                if let Ok(i) = n.parse::<usize>() {
                    if i < 10 {
                        c.chatmacros[i] = val.trim_matches('"').to_string();
                    }
                }
                continue;
            }
            if let Some(n) = name.strip_prefix("key_weapon") {
                if let (Ok(i), Some(v)) = (n.parse::<usize>(), parse_num(val)) {
                    if (1..=8).contains(&i) {
                        c.key_weapon[i - 1] = if (0..128).contains(&v) { scan_to_key(v) } else { 0 };
                    }
                }
                continue;
            }
            macro_rules! set {
                ($f:ident, num) => {
                    if name == stringify!($f) {
                        if let Some(v) = parse_num(val) {
                            c.$f = v;
                        }
                    }
                };
                ($f:ident, key) => {
                    if name == stringify!($f) {
                        if let Some(v) = parse_num(val) {
                            c.$f = if (0..128).contains(&v) { scan_to_key(v) } else { 0 };
                        }
                    }
                };
            }
            fields!(set);
        }
        c
    }

    pub fn save(&self, path: &str) {
        let mut out = String::new();
        macro_rules! put {
            ($f:ident, num) => {
                out += &format!("{:<30}{}\n", stringify!($f), self.$f);
            };
            ($f:ident, key) => {
                out += &format!("{:<30}{}\n", stringify!($f), key_to_scan(self.$f));
            };
        }
        fields!(put);
        for i in 0..8 {
            out += &format!("{:<30}{}\n", format!("key_weapon{}", i + 1), key_to_scan(self.key_weapon[i]));
        }
        for i in 0..10 {
            out += &format!("{:<30}\"{}\"\n", format!("chatmacro{i}"), self.chatmacros[i]);
        }
        let _ = std::fs::write(path, out);
    }
}

/// Settings for the UI from the configuration.
pub fn to_settings(c: &Config) -> crate::ui::Settings {
    let mut s = crate::ui::Settings::default();
        s.mouse_sensitivity = c.mouse_sensitivity.clone();
        s.sfx_volume = c.sfx_volume.clone();
        s.music_volume = c.music_volume.clone();
        s.show_messages = c.show_messages.clone();
        s.key_right = c.key_right.clone();
        s.key_left = c.key_left.clone();
        s.key_up = c.key_up.clone();
        s.key_down = c.key_down.clone();
        s.key_strafeleft = c.key_strafeleft.clone();
        s.key_straferight = c.key_straferight.clone();
        s.key_fire = c.key_fire.clone();
        s.key_use = c.key_use.clone();
        s.key_strafe = c.key_strafe.clone();
        s.key_speed = c.key_speed.clone();
        s.key_possess = c.key_possess.clone();
        s.use_mouse = c.use_mouse.clone();
        s.mouseb_fire = c.mouseb_fire.clone();
        s.mouseb_strafe = c.mouseb_strafe.clone();
        s.mouseb_forward = c.mouseb_forward.clone();
        s.use_joystick = c.use_joystick.clone();
        s.joyb_fire = c.joyb_fire.clone();
        s.joyb_strafe = c.joyb_strafe.clone();
        s.joyb_use = c.joyb_use.clone();
        s.joyb_speed = c.joyb_speed.clone();
        s.screenblocks = c.screenblocks.clone();
        s.detaillevel = c.detaillevel.clone();
        s.snd_channels = c.snd_channels.clone();
        s.usegamma = c.usegamma.clone();
        s.chatmacros = c.chatmacros.clone();
        s.mouseb_speed = c.mouseb_speed.clone();
        s.mouseb_strafeleft = c.mouseb_strafeleft.clone();
        s.mouseb_straferight = c.mouseb_straferight.clone();
        s.mouseb_turnleft = c.mouseb_turnleft.clone();
        s.mouseb_turnright = c.mouseb_turnright.clone();
        s.mouseb_backward = c.mouseb_backward.clone();
        s.mouseb_use = c.mouseb_use.clone();
        s.mouseb_prevweapon = c.mouseb_prevweapon.clone();
        s.mouseb_nextweapon = c.mouseb_nextweapon.clone();
        s.joyb_strafeleft = c.joyb_strafeleft.clone();
        s.joyb_straferight = c.joyb_straferight.clone();
        s.joyb_prevweapon = c.joyb_prevweapon.clone();
        s.joyb_nextweapon = c.joyb_nextweapon.clone();
        s.dclick_use = c.dclick_use.clone();
        s.key_pause = c.key_pause.clone();
        s.key_spy = c.key_spy.clone();
        s.key_demo_quit = c.key_demo_quit.clone();
        s.key_weapon = c.key_weapon.clone();
        s.key_prevweapon = c.key_prevweapon.clone();
        s.key_nextweapon = c.key_nextweapon.clone();
    s
}

/// Copy what the menus can change back.
pub fn from_settings(c: &mut Config, s: &crate::ui::Settings) {
    c.mouse_sensitivity = s.mouse_sensitivity;
    c.sfx_volume = s.sfx_volume;
    c.music_volume = s.music_volume;
    c.show_messages = s.show_messages;
    c.screenblocks = s.screenblocks;
    c.detaillevel = s.detaillevel;
    c.usegamma = s.usegamma;
}
