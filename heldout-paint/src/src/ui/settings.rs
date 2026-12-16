//! The settings file (chapter 01 §8) and the numbers of keys.
use std::path::Path;

pub mod key {
    pub const RIGHT: u8 = 0xAE;
    pub const LEFT: u8 = 0xAC;
    pub const UP: u8 = 0xAD;
    pub const DOWN: u8 = 0xAF;
    pub const ESC: u8 = 27;
    pub const ENTER: u8 = 13;
    pub const TAB: u8 = 9;
    pub const F1: u8 = 0xBB;
    pub const F2: u8 = 0xBC;
    pub const F3: u8 = 0xBD;
    pub const F4: u8 = 0xBE;
    pub const F5: u8 = 0xBF;
    pub const F6: u8 = 0xC0;
    pub const F7: u8 = 0xC1;
    pub const F8: u8 = 0xC2;
    pub const F9: u8 = 0xC3;
    pub const F10: u8 = 0xC4;
    pub const F11: u8 = 0xD7;
    pub const F12: u8 = 0xD8;
    pub const BACK: u8 = 0x7F;
    pub const PAUSE: u8 = 0xFF;
    pub const SHIFT: u8 = 0xB6;
    pub const CTRL: u8 = 0x9D;
    pub const ALT: u8 = 0xB8;
    pub const CAPS: u8 = 0xBA;
    pub const SCROLL: u8 = 0xC6;
    pub const HOME: u8 = 0xC7;
    pub const END: u8 = 0xCF;
    pub const PGUP: u8 = 0xC9;
    pub const PGDN: u8 = 0xD1;
    pub const INS: u8 = 0xD2;
    pub const DEL: u8 = 0xD3;
    pub const PRINT: u8 = 0xD9;
}

/// Key for a scan code, 0 for none.
fn from_scan(n: i32) -> u8 {
    const ROWS: [(i32, &[u8]); 5] = [(2, b"1234567890-="), (16, b"qwertyuiop[]"), (30, b"asdfghjkl;'`"), (43, b"\\zxcvbnm,./"), (71, &[key::HOME, key::UP, key::PGUP, b'-', key::LEFT, 0, key::RIGHT, b'+', key::END, key::DOWN, key::PGDN, key::INS, key::DEL])];
    for (first, keys) in ROWS {
        if n >= first && n < first + keys.len() as i32 {
            return keys[(n - first) as usize];
        }
    }
    match n {
        1 => key::ESC,
        14 => key::BACK,
        15 => key::TAB,
        28 => key::ENTER,
        29 => key::CTRL,
        42 | 54 => key::SHIFT,
        55 => b'*',
        56 => key::ALT,
        57 => b' ',
        58 => key::CAPS,
        59..=68 => key::F1 + (n - 59) as u8,
        69 => key::PAUSE,
        70 => key::SCROLL,
        87 => key::F11,
        88 => key::F12,
        126 => key::PRINT,
        _ => 0,
    }
}
fn to_scan(k: u8) -> i32 {
    if k == key::SHIFT {
        return 54;
    }
    if k == 0 { 0 } else { (1..127).find(|&n| from_scan(n) == k).unwrap_or(0) }
}

#[derive(Clone, PartialEq)]
pub enum Value {
    Num(i32),
    Key(u8),
    Text(String),
}

pub struct Settings {
    v: Vec<(String, Value)>,
}

impl Settings {
    pub fn new(macros: Vec<String>) -> Settings {
        let mut v: Vec<(String, Value)> = vec![];
        for (n, d) in [
            ("mouse_sensitivity", 5), ("sfx_volume", 8), ("music_volume", 8), ("show_messages", 1), ("use_mouse", 1), ("mouseb_fire", 0), ("mouseb_strafe", -1),
            ("mouseb_forward", 2), ("mouseb_dive", 1), ("use_joystick", 0), ("joyb_fire", 0), ("joyb_strafe", 1), ("joyb_use", 3), ("joyb_speed", 2),
            ("screenblocks", 9), ("detaillevel", 0), ("snd_channels", 8), ("usegamma", 0), ("mouseb_speed", 3), ("mouseb_strafeleft", -1),
            ("mouseb_straferight", -1), ("mouseb_turnleft", -1), ("mouseb_turnright", -1), ("mouseb_backward", -1), ("mouseb_use", -1),
            ("mouseb_prevweapon", -1), ("mouseb_nextweapon", -1), ("joyb_strafeleft", -1), ("joyb_straferight", -1), ("joyb_prevweapon", -1),
            ("joyb_nextweapon", -1), ("dclick_use", 1), ("window_width", 1280), ("window_height", 960), ("fullscreen", 0),
        ] {
            v.push((n.into(), Value::Num(d)));
        }
        for (n, k) in [
            ("key_right", key::RIGHT), ("key_left", key::LEFT), ("key_up", key::UP), ("key_down", key::DOWN), ("key_strafeleft", b','),
            ("key_straferight", b'.'), ("key_fire", key::CTRL), ("key_use", b' '), ("key_strafe", key::ALT), ("key_speed", key::SHIFT), ("key_dive", b'c'),
            ("key_pause", key::PAUSE), ("key_spy", key::F12), ("key_demo_quit", b'q'), ("key_view", key::BACK), ("key_weapon1", b'1'), ("key_weapon2", b'2'),
            ("key_weapon3", b'3'), ("key_weapon4", b'4'), ("key_weapon5", b'5'), ("key_weapon6", b'6'), ("key_weapon7", b'7'), ("key_weapon8", b'8'),
            ("key_prevweapon", 0), ("key_nextweapon", 0),
        ] {
            v.push((n.into(), Value::Key(k)));
        }
        for (i, m) in macros.into_iter().enumerate() {
            v.push((format!("chatmacro{i}"), Value::Text(m)));
        }
        Settings { v }
    }
    pub fn num(&self, n: &str) -> i32 {
        self.v.iter().find(|v| v.0 == n).map_or(0, |v| if let Value::Num(n) = v.1 { n } else { 0 })
    }
    pub fn key(&self, n: &str) -> u8 {
        self.v.iter().find(|v| v.0 == n).map_or(0, |v| if let Value::Key(n) = v.1 { n } else { 0 })
    }
    pub fn text(&self, n: &str) -> String {
        self.v.iter().find(|v| v.0 == n).map_or(String::new(), |v| if let Value::Text(n) = &v.1 { n.clone() } else { String::new() })
    }
    pub fn set(&mut self, n: &str, to: i32) {
        if let Some(v) = self.v.iter_mut().find(|v| v.0 == n) {
            v.1 = Value::Num(to);
        }
    }
    pub fn read(&mut self, f: &Path) {
        let Ok(d) = std::fs::read(f) else { return };
        for l in String::from_utf8_lossy(&d).lines() {
            let Some((n, val)) = l.trim_start().split_once(char::is_whitespace) else { continue };
            let val = val.trim_start().trim_end_matches(|c: char| !(' '..='~').contains(&c)).trim_end();
            let Some(v) = self.v.iter_mut().find(|v| v.0 == n) else { continue };
            if val.is_empty() {
                continue;
            }
            let num = || {
                let (neg, s) = val.strip_prefix('-').map_or((false, val), |s| (true, s));
                let n = if let Some(h) = s.strip_prefix("0x").or(s.strip_prefix("0X")) {
                    i64::from_str_radix(h, 16)
                } else if s.len() > 1 && s.starts_with('0') {
                    i64::from_str_radix(&s[1..], 8)
                } else {
                    s.parse()
                };
                n.ok().map(|n| if neg { -n } else { n } as i32)
            };
            match &mut v.1 {
                Value::Text(t) => *t = val.trim_matches('"').to_string(),
                Value::Num(n) => *n = num().unwrap_or(*n),
                Value::Key(k) => *k = num().map_or(*k, |n| if (0..128).contains(&n) { from_scan(n) } else { 0 }),
            }
        }
    }
    /// Writes those settings that `pick` chooses.
    pub fn write(&self, f: &Path, pick: impl Fn(&str) -> bool) {
        let mut s = String::new();
        for (n, v) in self.v.iter().filter(|v| pick(&v.0)) {
            let t = match v {
                Value::Num(n) => n.to_string(),
                Value::Key(k) => to_scan(*k).to_string(),
                Value::Text(t) => format!("\"{t}\""),
            };
            s += &format!("{n:<29} {t}\n");
        }
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Err(e) = std::fs::write(f, s) {
            eprintln!("Cannot write {}: {e}", f.display());
        }
    }
    /// Does a setting belong to the second file, with the controls that the DOS version didn't have?
    pub fn extra(n: &str) -> bool {
        const OLD: [&str; 30] = [
            "mouse_sensitivity", "sfx_volume", "music_volume", "show_messages", "key_right", "key_left", "key_up", "key_down", "key_strafeleft", "key_straferight",
            "key_fire", "key_use", "key_strafe", "key_speed", "key_dive", "use_mouse", "mouseb_fire", "mouseb_strafe", "mouseb_forward", "mouseb_dive", "use_joystick",
            "joyb_fire", "joyb_strafe", "joyb_use", "joyb_speed", "screenblocks", "detaillevel", "snd_channels", "usegamma", "",
        ];
        !OLD.contains(&n) && !n.starts_with("chatmacro")
    }
}
