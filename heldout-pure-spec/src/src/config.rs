//! The settings file (spec chapter 01 section 8).
use crate::input::key_of_scancode;
use std::collections::HashMap;

const DEFAULTS: &[(&str, &str)] = &[
    ("mouse_sensitivity", "5"), ("sfx_volume", "8"), ("music_volume", "8"), ("show_messages", "1"), ("key_right", "77"),
    ("key_left", "75"), ("key_up", "72"), ("key_down", "80"), ("key_strafeleft", "51"), ("key_straferight", "52"),
    ("key_fire", "29"), ("key_use", "57"), ("key_strafe", "56"), ("key_speed", "54"), ("use_mouse", "1"),
    ("mouseb_fire", "0"), ("mouseb_strafe", "1"), ("mouseb_forward", "2"), ("use_joystick", "0"), ("joyb_fire", "0"),
    ("joyb_strafe", "1"), ("joyb_use", "3"), ("joyb_speed", "2"), ("screenblocks", "9"), ("detaillevel", "0"),
    ("snd_channels", "8"), ("usegamma", "0"), ("chatmacro0", "\"No\""), ("chatmacro1", "\"I'm ready to kick butt!\""),
    ("chatmacro2", "\"I'm OK.\""), ("chatmacro3", "\"I'm not looking too good!\""), ("chatmacro4", "\"Help!\""),
    ("chatmacro5", "\"You suck!\""), ("chatmacro6", "\"Next time, scumbag...\""), ("chatmacro7", "\"Come here!\""),
    ("chatmacro8", "\"I'll take care of it.\""), ("chatmacro9", "\"Yes\""), ("mouseb_speed", "3"), ("mouseb_strafeleft", "-1"),
    ("mouseb_straferight", "-1"), ("mouseb_turnleft", "-1"), ("mouseb_turnright", "-1"), ("mouseb_backward", "-1"),
    ("mouseb_use", "-1"), ("mouseb_prevweapon", "-1"), ("mouseb_nextweapon", "-1"), ("dclick_use", "1"), ("key_pause", "69"),
    ("key_spy", "88"), ("key_demo_quit", "16"), ("key_weapon1", "2"), ("key_weapon2", "3"), ("key_weapon3", "4"),
    ("key_weapon4", "5"), ("key_weapon5", "6"), ("key_weapon6", "7"), ("key_weapon7", "8"), ("key_weapon8", "9"),
    ("key_prevweapon", "0"), ("key_nextweapon", "0"), ("snd_pitchshift", "0"), ("fullscreen", "0"),
];

pub struct Config {
    values: HashMap<&'static str, String>,
    keys: HashMap<&'static str, u8>,
    nums: HashMap<&'static str, i32>,
    pub path: Option<String>,
}

fn parse_num(s: &str) -> i32 {
    let (neg, d) = match s.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, s),
    };
    let v = if let Some(h) = d.strip_prefix("0x").or(d.strip_prefix("0X")) {
        i64::from_str_radix(h, 16)
    } else if d.len() > 1 && d.starts_with('0') {
        i64::from_str_radix(d, 8)
    } else {
        d.parse()
    }
    .unwrap_or(0);
    (if neg { -v } else { v }) as i32
}

impl Default for Config {
    fn default() -> Config {
        let mut c = Config { values: HashMap::new(), keys: HashMap::new(), nums: HashMap::new(), path: None };
        for &(n, v) in DEFAULTS {
            c.put(n, v.to_string());
        }
        c
    }
}

impl Config {
    fn put(&mut self, name: &'static str, v: String) {
        let n = parse_num(&v);
        self.nums.insert(name, n);
        self.keys.insert(name, key_of_scancode(n));
        self.values.insert(name, v);
    }
    pub fn load(&mut self, path: &str) {
        self.path = Some(path.to_string());
        let t = match std::fs::read(path) {
            Ok(t) => String::from_utf8_lossy(&t).into_owned(),
            Err(_) => return,
        };
        for l in t.lines() {
            if let Some((n, v)) = l.split_once(char::is_whitespace) {
                let v = v.trim();
                if v.is_empty() {
                    continue;
                }
                if let Some(d) = DEFAULTS.iter().find(|d| d.0 == n) {
                    self.put(d.0, v.to_string());
                }
            }
        }
    }
    pub fn save(&self) {
        if let Some(p) = &self.path {
            if let Some(d) = std::path::Path::new(p).parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let t: String = DEFAULTS.iter().map(|d| format!("{:<29} {}\n", d.0, self.values[d.0])).collect();
            let _ = std::fs::write(p, t);
        }
    }
    pub fn num(&self, name: &str) -> i32 {
        self.nums.get(name).copied().unwrap_or(-1)
    }
    pub fn key(&self, name: &str) -> u8 {
        self.keys.get(name).copied().unwrap_or(0)
    }
    pub fn text(&self, name: &str) -> String {
        self.values.get(name).map(|s| s.trim_matches('"').to_string()).unwrap_or_default()
    }
    pub fn set(&mut self, name: &str, v: i32) {
        if let Some(d) = DEFAULTS.iter().find(|d| d.0 == name) {
            self.put(d.0, v.to_string());
        }
    }
}
