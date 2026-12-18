// Settings file (spec chapter 01 §8).
use crate::game::*;
use crate::input::*;

/// Keyboard numbers (scan codes) of the settings file and the keys they stand for.
fn scan_to_key(n: i32) -> Option<u8> {
    const ROW1: &[u8] = b"1234567890-=";
    const ROWQ: &[u8] = b"qwertyuiop[]";
    const ROWA: &[u8] = b"asdfghjkl;'`";
    const ROWZ: &[u8] = b"zxcvbnm,./";
    Some(match n {
        1 => KEY_ESCAPE,
        2..=13 => ROW1[(n - 2) as usize],
        14 => KEY_BACKSPACE,
        15 => KEY_TAB,
        16..=27 => ROWQ[(n - 16) as usize],
        28 => KEY_ENTER,
        29 => KEY_RCTRL,
        30..=41 => ROWA[(n - 30) as usize],
        42 | 54 => KEY_RSHIFT,
        43 => b'\\',
        44..=53 => ROWZ[(n - 44) as usize],
        55 => b'*',
        56 => KEY_RALT,
        57 => b' ',
        59..=68 => KEY_F1 + (n - 59) as u8,
        69 => KEY_PAUSE,
        72 => KEY_UPARROW,
        74 => b'-',
        75 => KEY_LEFTARROW,
        77 => KEY_RIGHTARROW,
        78 => b'+',
        80 => KEY_DOWNARROW,
        87 => KEY_F11,
        88 => KEY_F12,
        _ => return None,
    })
}

fn key_to_scan(k: u8) -> i32 {
    (0..128).find(|&n| n != 42 && scan_to_key(n) == Some(k)).unwrap_or(0)
}

fn parse_num(v: &str) -> Option<i32> {
    let v = v.trim();
    if let Some(h) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        i32::from_str_radix(h, 16).ok()
    } else if v.len() > 1 && v.starts_with('0') {
        i32::from_str_radix(&v[1..], 8).ok()
    } else {
        v.parse().ok()
    }
}

pub fn config_path(explicit: Option<String>) -> String {
    if let Some(p) = explicit {
        return p;
    }
    let base = std::env::var("XDG_CONFIG_HOME").ok().or_else(|| std::env::var("HOME").ok().map(|h| format!("{}/.config", h)));
    match base {
        Some(b) => {
            let d = format!("{}/hotfoot", b);
            let _ = std::fs::create_dir_all(&d);
            format!("{}/default.cfg", d)
        }
        None => "default.cfg".to_string(),
    }
}

impl Game {
    pub fn load_config(&mut self, path: &str) {
        let Ok(text) = std::fs::read(path) else { return };
        let text = String::from_utf8_lossy(&text);
        for line in text.lines() {
            let line = line.trim_end_matches(|c: char| !c.is_ascii_graphic());
            let mut it = line.splitn(2, char::is_whitespace);
            let name = it.next().unwrap_or("");
            let Some(value) = it.next() else { continue };
            let value = value.trim();
            if value.starts_with('"') {
                continue; // chat macros and other texts: not used here
            }
            let Some(v) = parse_num(value) else { continue };
            let key = || if (0..128).contains(&v) { scan_to_key(v) } else { None };
            let inp = &mut self.input;
            match name {
                "mouse_sensitivity" => inp.mouse_sensitivity = v,
                "sfx_volume" => self.snd.sfx_volume = v,
                "music_volume" => self.snd.music_volume = v,
                "show_messages" => self.ui.hu.showmessages = v != 0,
                "key_right" => inp.key_right = key().unwrap_or(0),
                "key_left" => inp.key_left = key().unwrap_or(0),
                "key_up" => inp.key_up = key().unwrap_or(0),
                "key_down" => inp.key_down = key().unwrap_or(0),
                "key_strafeleft" => inp.key_strafeleft = key().unwrap_or(0),
                "key_straferight" => inp.key_straferight = key().unwrap_or(0),
                "key_fire" => inp.key_fire = key().unwrap_or(0),
                "key_use" => inp.key_use = key().unwrap_or(0),
                "key_strafe" => inp.key_strafe = key().unwrap_or(0),
                "key_speed" => inp.key_speed = key().unwrap_or(0),
                "screenblocks" => self.ui.menu.screenblocks = v.clamp(3, 11),
                "detaillevel" => self.ui.menu.detail = v.clamp(0, 1),
                "snd_channels" => self.snd.numchannels = v.clamp(1, 16) as usize,
                "usegamma" => self.video.gamma = v.clamp(0, 4) as usize,
                _ => {}
            }
        }
    }

    pub fn save_config(&self, path: &str) {
        let inp = &self.input;
        let mut out = String::new();
        let mut put = |n: &str, v: String| {
            out.push_str(&format!("{:<30}{}\n", n, v));
        };
        put("mouse_sensitivity", inp.mouse_sensitivity.to_string());
        put("sfx_volume", self.snd.sfx_volume.to_string());
        put("music_volume", self.snd.music_volume.to_string());
        put("show_messages", (self.ui.hu.showmessages as i32).to_string());
        for (n, k) in [
            ("key_right", inp.key_right),
            ("key_left", inp.key_left),
            ("key_up", inp.key_up),
            ("key_down", inp.key_down),
            ("key_strafeleft", inp.key_strafeleft),
            ("key_straferight", inp.key_straferight),
            ("key_fire", inp.key_fire),
            ("key_use", inp.key_use),
            ("key_strafe", inp.key_strafe),
            ("key_speed", inp.key_speed),
        ] {
            put(n, key_to_scan(k).to_string());
        }
        put("screenblocks", self.ui.menu.screenblocks.to_string());
        put("detaillevel", self.ui.menu.detail.to_string());
        put("snd_channels", self.snd.numchannels.to_string());
        put("usegamma", self.video.gamma.to_string());
        let _ = std::fs::write(path, out);
    }
}
