//! Settings file (01 §8).
use crate::event::*;

/// Scan code (01 §8.1) -> internal key code.
pub fn scan_to_key(sc: i32) -> i32 {
    const ROW: &[(i32, i32)] = &[(1, KEY_ESCAPE), (12, b'-' as i32), (13, b'=' as i32), (14, KEY_BACKSPACE), (15, KEY_TAB), (26, b'[' as i32), (27, b']' as i32),
        (28, KEY_ENTER), (29, KEY_RCTRL), (39, b';' as i32), (40, b'\'' as i32), (41, b'`' as i32), (42, KEY_RSHIFT), (54, KEY_RSHIFT), (43, b'\\' as i32),
        (51, b',' as i32), (52, b'.' as i32), (53, b'/' as i32), (55, KEYP_MULTIPLY), (56, KEY_RALT), (57, b' ' as i32), (58, KEY_CAPSLOCK),
        (69, KEY_PAUSE), (70, KEY_SCRLCK), (71, KEY_HOME), (72, KEY_UPARROW), (73, KEY_PGUP), (74, KEYP_MINUS), (75, KEY_LEFTARROW), (76, KEYP_5),
        (77, KEY_RIGHTARROW), (78, KEYP_PLUS), (79, KEY_END), (80, KEY_DOWNARROW), (81, KEY_PGDN), (82, KEY_INS), (83, KEY_DEL),
        (87, KEY_F11), (88, KEY_F12), (126, KEY_PRTSCR)];
    for &(s, k) in ROW { if s == sc { return k; } }
    match sc {
        2..=10 => b'1' as i32 + sc - 2,
        11 => b'0' as i32,
        16..=25 => b"qwertyuiop"[(sc - 16) as usize] as i32,
        30..=38 => b"asdfghjkl"[(sc - 30) as usize] as i32,
        44..=50 => b"zxcvbnm"[(sc - 44) as usize] as i32,
        59..=68 => KEY_F1 + sc - 59,
        _ => -1,
    }
}
pub fn key_to_scan(k: i32) -> i32 { (0..128).find(|&s| scan_to_key(s) == k).unwrap_or(0) }

#[derive(Clone, Debug)]
pub struct Config {
    pub vals: Vec<(String, String)>,
}

pub const DEFAULTS: &[(&str, &str)] = &[
    ("mouse_sensitivity", "5"), ("sfx_volume", "8"), ("music_volume", "8"), ("show_messages", "1"),
    ("key_right", "77"), ("key_left", "75"), ("key_up", "72"), ("key_down", "80"), ("key_strafeleft", "51"), ("key_straferight", "52"),
    ("key_fire", "29"), ("key_use", "57"), ("key_strafe", "56"), ("key_speed", "54"),
    ("use_mouse", "1"), ("mouseb_fire", "0"), ("mouseb_strafe", "1"), ("mouseb_forward", "2"),
    ("use_joystick", "0"), ("joyb_fire", "0"), ("joyb_strafe", "1"), ("joyb_use", "3"), ("joyb_speed", "2"),
    ("screenblocks", "9"), ("detaillevel", "0"), ("snd_channels", "8"), ("usegamma", "0"),
    ("chatmacro0", "\"No\""), ("chatmacro1", "\"I'm ready to kick butt!\""), ("chatmacro2", "\"I'm OK.\""), ("chatmacro3", "\"I'm not looking too good!\""),
    ("chatmacro4", "\"Help!\""), ("chatmacro5", "\"You suck!\""), ("chatmacro6", "\"Next time, scumbag...\""), ("chatmacro7", "\"Come here!\""),
    ("chatmacro8", "\"I'll take care of it.\""), ("chatmacro9", "\"Yes\""),
    ("mouseb_speed", "3"), ("mouseb_strafeleft", "-1"), ("mouseb_straferight", "-1"), ("mouseb_turnleft", "-1"), ("mouseb_turnright", "-1"),
    ("mouseb_backward", "-1"), ("mouseb_use", "-1"), ("mouseb_prevweapon", "-1"), ("mouseb_nextweapon", "-1"),
    ("joyb_strafeleft", "-1"), ("joyb_straferight", "-1"), ("joyb_prevweapon", "-1"), ("joyb_nextweapon", "-1"), ("dclick_use", "1"),
    ("key_pause", "69"), ("key_spy", "88"), ("key_demo_quit", "16"),
    ("key_weapon1", "2"), ("key_weapon2", "3"), ("key_weapon3", "4"), ("key_weapon4", "5"), ("key_weapon5", "6"), ("key_weapon6", "7"), ("key_weapon7", "8"), ("key_weapon8", "9"),
    ("key_prevweapon", "0"), ("key_nextweapon", "0"),
];

fn parse_num(v: &str) -> Option<i32> {
    let v = v.trim();
    let (neg, v) = if let Some(r) = v.strip_prefix('-') { (true, r) } else { (false, v) };
    let n = if let Some(h) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) { i64::from_str_radix(h, 16).ok()? }
        else if v.len() > 1 && v.starts_with('0') { i64::from_str_radix(&v[1..], 8).ok()? } else { v.parse::<i64>().ok()? };
    Some(if neg { -(n as i32) } else { n as i32 })
}

impl Config {
    pub fn load(path: &str) -> Config {
        let mut vals: Vec<(String, String)> = DEFAULTS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                let line = line.trim_end_matches(|c: char| !c.is_ascii_graphic());
                let mut it = line.splitn(2, |c: char| c.is_whitespace());
                let (Some(name), Some(val)) = (it.next(), it.next()) else { continue };
                let val = val.trim();
                if val.is_empty() { continue; }
                if let Some(e) = vals.iter_mut().find(|(n, _)| n == name) { e.1 = val.to_string(); }
            }
        }
        Config { vals }
    }
    pub fn save(&self, path: &str) {
        let mut s = String::new();
        for (n, v) in &self.vals { s += &format!("{:<29} {}\n", n, v); }
        let _ = std::fs::write(path, s);
    }
    pub fn get(&self, name: &str) -> i32 { self.vals.iter().find(|(n, _)| n == name).and_then(|(_, v)| parse_num(v)).unwrap_or(0) }
    pub fn get_str(&self, name: &str) -> String {
        self.vals.iter().find(|(n, _)| n == name).map(|(_, v)| v.trim_matches('"').to_string()).unwrap_or_default()
    }
    pub fn set(&mut self, name: &str, v: i32) { if let Some(e) = self.vals.iter_mut().find(|(n, _)| n == name) { e.1 = v.to_string(); } }
    /// A key setting as internal key code (-1: no key).
    pub fn key(&self, name: &str) -> i32 { let s = self.get(name); if (0..128).contains(&s) { scan_to_key(s) } else { -1 } }
}
