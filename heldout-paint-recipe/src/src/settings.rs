//! Settings (chapter 01 §8, Views §1, Paint §5). Key values are Doom key codes.
use crate::input::*;

#[derive(Clone, Debug)]
pub struct Settings {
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
    pub key_dive: i32,
    pub key_view: i32,
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
    pub use_mouse: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouseb_dive: i32,
    pub mouseb_speed: i32,
    pub mouseb_use: i32,
    pub dclick_use: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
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
            key_dive: b'c' as i32,
            key_view: KEY_BACKSPACE,
            key_pause: KEY_PAUSE,
            key_spy: KEY_F12,
            key_demo_quit: b'q' as i32,
            key_weapon: [b'1' as i32, b'2' as i32, b'3' as i32, b'4' as i32, b'5' as i32, b'6' as i32, b'7' as i32, b'8' as i32],
            key_prevweapon: 0,
            key_nextweapon: 0,
            use_mouse: 1,
            mouseb_fire: 0,
            mouseb_strafe: -1,
            mouseb_forward: 2,
            mouseb_dive: 1,
            mouseb_speed: 3,
            mouseb_use: -1,
            dclick_use: 1,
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
        }
    }
}

/// Scan code (chapter 01 §8.1) → key code.
pub fn scan_to_key(sc: i32) -> i32 {
    const ROW: &[(i32, i32)] = &[
        (1, KEY_ESCAPE), (12, b'-' as i32), (13, b'=' as i32), (14, KEY_BACKSPACE), (15, KEY_TAB), (26, b'[' as i32), (27, b']' as i32),
        (28, KEY_ENTER), (29, KEY_RCTRL), (39, b';' as i32), (40, b'\'' as i32), (41, b'`' as i32), (42, KEY_RSHIFT), (54, KEY_RSHIFT),
        (43, b'\\' as i32), (51, b',' as i32), (52, b'.' as i32), (53, b'/' as i32), (55, b'*' as i32), (56, KEY_RALT), (57, b' ' as i32),
        (58, KEY_CAPSLOCK), (69, KEY_PAUSE), (70, KEY_SCRLCK), (71, KEY_HOME), (72, KEY_UPARROW), (73, KEY_PGUP), (74, b'-' as i32),
        (75, KEY_LEFTARROW), (76, b'5' as i32), (77, KEY_RIGHTARROW), (78, b'+' as i32), (79, KEY_END), (80, KEY_DOWNARROW), (81, KEY_PGDN),
        (82, KEY_INS), (83, KEY_DEL), (87, KEY_F11), (88, KEY_F12), (126, KEY_PRTSCR),
    ];
    if let Some(&(_, k)) = ROW.iter().find(|(s, _)| *s == sc) {
        return k;
    }
    match sc {
        2..=10 => b'1' as i32 + sc - 2,
        11 => b'0' as i32,
        16..=25 => b"qwertyuiop"[(sc - 16) as usize] as i32,
        30..=38 => b"asdfghjkl"[(sc - 30) as usize] as i32,
        44..=50 => b"zxcvbnm"[(sc - 44) as usize] as i32,
        59..=68 => KEY_F1 + sc - 59,
        _ => 0,
    }
}

pub fn key_to_scan(k: i32) -> i32 {
    for sc in 1..128 {
        if sc != 42 && sc != 74 && sc != 76 && scan_to_key(sc) == k && k != 0 {
            return sc;
        }
    }
    0
}

fn parse_num(v: &str) -> Option<i32> {
    let v = v.trim();
    if let Some(h) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        return i32::from_str_radix(h, 16).ok();
    }
    if v.len() > 1 && v.starts_with('0') {
        return i32::from_str_radix(&v[1..], 8).ok();
    }
    v.parse().ok()
}

impl Settings {
    fn keys_mut(&mut self) -> Vec<(&'static str, &mut i32, bool)> {
        let mut v: Vec<(&'static str, &mut i32, bool)> = vec![
            ("mouse_sensitivity", &mut self.mouse_sensitivity, false),
            ("sfx_volume", &mut self.sfx_volume, false),
            ("music_volume", &mut self.music_volume, false),
            ("show_messages", &mut self.show_messages, false),
            ("key_right", &mut self.key_right, true),
            ("key_left", &mut self.key_left, true),
            ("key_up", &mut self.key_up, true),
            ("key_down", &mut self.key_down, true),
            ("key_strafeleft", &mut self.key_strafeleft, true),
            ("key_straferight", &mut self.key_straferight, true),
            ("key_fire", &mut self.key_fire, true),
            ("key_use", &mut self.key_use, true),
            ("key_strafe", &mut self.key_strafe, true),
            ("key_speed", &mut self.key_speed, true),
            ("key_dive", &mut self.key_dive, true),
            ("key_view", &mut self.key_view, true),
            ("key_pause", &mut self.key_pause, true),
            ("key_spy", &mut self.key_spy, true),
            ("key_demo_quit", &mut self.key_demo_quit, true),
            ("use_mouse", &mut self.use_mouse, false),
            ("mouseb_fire", &mut self.mouseb_fire, false),
            ("mouseb_strafe", &mut self.mouseb_strafe, false),
            ("mouseb_forward", &mut self.mouseb_forward, false),
            ("mouseb_dive", &mut self.mouseb_dive, false),
            ("mouseb_speed", &mut self.mouseb_speed, false),
            ("mouseb_use", &mut self.mouseb_use, false),
            ("dclick_use", &mut self.dclick_use, false),
            ("screenblocks", &mut self.screenblocks, false),
            ("detaillevel", &mut self.detaillevel, false),
            ("snd_channels", &mut self.snd_channels, false),
            ("usegamma", &mut self.usegamma, false),
            ("key_prevweapon", &mut self.key_prevweapon, true),
            ("key_nextweapon", &mut self.key_nextweapon, true),
        ];
        for (i, k) in self.key_weapon.iter_mut().enumerate() {
            const N: [&str; 8] = ["key_weapon1", "key_weapon2", "key_weapon3", "key_weapon4", "key_weapon5", "key_weapon6", "key_weapon7", "key_weapon8"];
            v.push((N[i], k, true));
        }
        v
    }

    pub fn load(path: &str) -> Settings {
        let mut s = Settings::default();
        let Ok(text) = std::fs::read_to_string(path) else { return s };
        for line in text.lines() {
            let line = line.trim_end_matches(|c: char| !c.is_ascii_graphic());
            let mut it = line.splitn(2, char::is_whitespace);
            let (Some(name), Some(val)) = (it.next(), it.next()) else { continue };
            let val = val.trim();
            if val.is_empty() {
                continue;
            }
            if let Some(n) = name.strip_prefix("chatmacro") {
                if let Ok(i) = n.parse::<usize>() {
                    if i < 10 {
                        s.chatmacros[i] = val.trim_matches('"').to_string();
                    }
                }
                continue;
            }
            let Some(num) = parse_num(val) else { continue };
            for (n, r, is_key) in s.keys_mut() {
                if n == name {
                    *r = if is_key { if (0..128).contains(&num) { scan_to_key(num) } else { 0 } } else { num };
                }
            }
        }
        s
    }

    pub fn save(&mut self, path: &str) {
        let mut out = String::new();
        let macros = self.chatmacros.clone();
        for (n, r, is_key) in self.keys_mut() {
            let v = if is_key { key_to_scan(*r) } else { *r };
            out.push_str(&format!("{:<30}{}\n", n, v));
        }
        for (i, m) in macros.iter().enumerate() {
            out.push_str(&format!("{:<30}\"{}\"\n", format!("chatmacro{}", i), m));
        }
        let _ = std::fs::write(path, out);
    }
}
