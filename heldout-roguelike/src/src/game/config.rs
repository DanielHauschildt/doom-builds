//! The settings file default.cfg (chapter 01 §8).
use super::*;
use crate::input::*;

/// Scan code → key code of chapter 01 §8.1.
fn scan_to_key(s: i32) -> Option<i32> {
    const ROW: &[(i32, &[u8])] = &[(2, b"1234567890-="), (16, b"qwertyuiop[]"), (30, b"asdfghjkl;'`"), (43, b"\\zxcvbnm,./")];
    for &(start, chars) in ROW {
        if s >= start && s < start + chars.len() as i32 {
            return Some(chars[(s - start) as usize] as i32);
        }
    }
    Some(match s {
        1 => KEY_ESCAPE,
        14 => KEY_BACKSPACE,
        15 => KEY_TAB,
        28 => KEY_ENTER,
        29 => KEY_RCTRL,
        42 | 54 => KEY_RSHIFT,
        55 => b'*' as i32,
        56 => KEY_RALT,
        57 => b' ' as i32,
        59..=68 => KEY_F1 + (s - 59),
        69 => KEY_PAUSE,
        72 => KEY_UPARROW,
        75 => KEY_LEFTARROW,
        77 => KEY_RIGHTARROW,
        80 => KEY_DOWNARROW,
        87 => KEY_F11,
        88 => KEY_F12,
        _ => return None,
    })
}

fn key_to_scan(k: i32) -> i32 {
    for s in 0..128 {
        if s == 42 {
            continue;
        }
        if scan_to_key(s) == Some(k) {
            return s;
        }
    }
    0
}

fn parse_num(v: &str) -> Option<i32> {
    let v = v.trim();
    if let Some(h) = v.strip_prefix("0x") {
        i32::from_str_radix(h, 16).ok()
    } else if v.len() > 1 && v.starts_with('0') {
        i32::from_str_radix(&v[1..], 8).ok()
    } else {
        v.parse().ok()
    }
}

impl Game {
    fn cfg_fields(&mut self) -> Vec<(&'static str, *mut i32, bool)> {
        let c = &mut self.input.cfg;
        let s = &mut self.settings;
        vec![
            ("key_right", &mut c.key_right as *mut i32, true),
            ("key_left", &mut c.key_left, true),
            ("key_up", &mut c.key_up, true),
            ("key_down", &mut c.key_down, true),
            ("key_strafeleft", &mut c.key_strafeleft, true),
            ("key_straferight", &mut c.key_straferight, true),
            ("key_fire", &mut c.key_fire, true),
            ("key_use", &mut c.key_use, true),
            ("key_strafe", &mut c.key_strafe, true),
            ("key_speed", &mut c.key_speed, true),
            ("mouseb_fire", &mut c.mouseb_fire, false),
            ("mouseb_strafe", &mut c.mouseb_strafe, false),
            ("mouseb_forward", &mut c.mouseb_forward, false),
            ("joyb_fire", &mut c.joyb_fire, false),
            ("joyb_strafe", &mut c.joyb_strafe, false),
            ("joyb_use", &mut c.joyb_use, false),
            ("joyb_speed", &mut c.joyb_speed, false),
            ("mouse_sensitivity", &mut s.mouse_sensitivity, false),
            ("sfx_volume", &mut s.sfx_volume, false),
            ("music_volume", &mut s.music_volume, false),
            ("screenblocks", &mut s.screenblocks, false),
            ("detaillevel", &mut s.detail, false),
            ("usegamma", &mut s.gamma, false),
        ]
    }

    pub fn load_config(&mut self, path: &str) {
        let Ok(text) = std::fs::read_to_string(path) else { return };
        let fields = self.cfg_fields();
        for line in text.lines() {
            let mut it = line.trim_end().splitn(2, char::is_whitespace);
            let (Some(name), Some(val)) = (it.next(), it.next()) else { continue };
            let val = val.trim().trim_matches('"');
            if name == "show_messages" {
                if let Some(v) = parse_num(val) {
                    self.settings.show_messages = v != 0;
                }
                continue;
            }
            for &(n, ptr, is_key) in &fields {
                if n == name {
                    if let Some(v) = parse_num(val) {
                        let v = if is_key { scan_to_key(v).unwrap_or(-1) } else { v };
                        unsafe { *ptr = v };
                    }
                }
            }
        }
        let s = &mut self.settings;
        s.screenblocks = s.screenblocks.clamp(3, 11);
        s.detail = s.detail.clamp(0, 1);
        s.gamma = s.gamma.clamp(0, 4);
        s.sfx_volume = s.sfx_volume.clamp(0, 15);
        s.music_volume = s.music_volume.clamp(0, 15);
        s.mouse_sensitivity = s.mouse_sensitivity.clamp(0, 9);
        self.disp.renderer.set_view_size(s.screenblocks, s.detail);
        let (sv, mv) = (s.sfx_volume, s.music_volume);
        if let Some(snd) = self.snd.as_mut() {
            snd.set_sfx_volume(sv);
            snd.set_music_volume(mv);
        }
    }

    pub fn save_config(&mut self, path: &str) {
        let mut out = String::new();
        let sm = self.settings.show_messages as i32;
        out += &format!("{:<30}{}\n", "show_messages", sm);
        for (n, ptr, is_key) in self.cfg_fields() {
            let v = unsafe { *ptr };
            let v = if is_key { key_to_scan(v) } else { v };
            out += &format!("{:<30}{}\n", n, v);
        }
        let _ = std::fs::write(path, out);
    }
}
