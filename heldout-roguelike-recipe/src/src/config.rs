//! The settings file `default.cfg` (chapter 01 §8). Settings never influence the game directly.
use crate::game::input::*;
use crate::game::Game;

/// Keyboard numbers (scan codes) of the file and the key codes of the game.
fn scan_to_key(s: i32) -> i32 {
    const ROW: &[u8] = b"\x001234567890-=";
    match s {
        1 => KEY_ESCAPE,
        2..=13 => ROW[s as usize - 1] as i32,
        14 => KEY_BACKSPACE,
        15 => KEY_TAB,
        16..=25 => b"qwertyuiop"[s as usize - 16] as i32,
        26 => b'[' as i32,
        27 => b']' as i32,
        28 => KEY_ENTER,
        29 => KEY_RCTRL,
        30..=38 => b"asdfghjkl"[s as usize - 30] as i32,
        39 => b';' as i32,
        40 => b'\'' as i32,
        41 => b'`' as i32,
        42 | 54 => KEY_RSHIFT,
        43 => b'\\' as i32,
        44..=50 => b"zxcvbnm"[s as usize - 44] as i32,
        51 => b',' as i32,
        52 => b'.' as i32,
        53 => b'/' as i32,
        55 => b'*' as i32,
        56 => KEY_RALT,
        57 => b' ' as i32,
        59..=68 => KEY_F1 + (s - 59),
        69 => KEY_PAUSE,
        72 => KEY_UPARROW,
        74 => KEY_MINUS,
        75 => KEY_LEFTARROW,
        77 => KEY_RIGHTARROW,
        78 => b'+' as i32,
        80 => KEY_DOWNARROW,
        87 => KEY_F11,
        88 => KEY_F12,
        58 | 70 | 71 | 73 | 76 | 79 | 81 | 82 | 83 | 126 => 0x80 + s,
        _ => 0,
    }
}

fn key_to_scan(k: i32) -> i32 {
    if k == KEY_RSHIFT {
        return 54;
    }
    if k == KEY_MINUS {
        return 12;
    }
    (1..128).find(|&s| scan_to_key(s) == k).unwrap_or(0)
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
    Some(if neg { -n } else { n } as i32)
}

pub fn default_path() -> String {
    let base = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .or_else(|| std::env::var("HOME").ok().map(|h| format!("{}/.config", h)))
        .unwrap_or_else(|| ".".to_string());
    format!("{}/doom-rs/default.cfg", base)
}

pub fn load(g: &mut Game, path: &str) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    for line in text.lines() {
        let line = line.trim_end_matches(|c: char| !c.is_ascii_graphic());
        let mut it = line.splitn(2, char::is_whitespace);
        let (Some(name), Some(val)) = (it.next(), it.next()) else { continue };
        let val = val.trim();
        if val.is_empty() || val.starts_with('"') {
            continue;
        }
        let Some(n) = parse_num(val) else { continue };
        let key = || if (0..128).contains(&n) { scan_to_key(n) } else { 0 };
        let b = &mut g.input.b;
        match name {
            "mouse_sensitivity" => g.mouse_sensitivity = n,
            "sfx_volume" => g.sfx_volume = n,
            "music_volume" => g.music_volume = n,
            "show_messages" => g.show_messages = n != 0,
            "key_right" => b.key_right = key(),
            "key_left" => b.key_left = key(),
            "key_up" => b.key_up = key(),
            "key_down" => b.key_down = key(),
            "key_strafeleft" => b.key_strafeleft = key(),
            "key_straferight" => b.key_straferight = key(),
            "key_fire" => b.key_fire = key(),
            "key_use" => b.key_use = key(),
            "key_strafe" => b.key_strafe = key(),
            "key_speed" => b.key_speed = key(),
            "mouseb_fire" => b.mouseb_fire = n,
            "mouseb_strafe" => b.mouseb_strafe = n,
            "mouseb_forward" => b.mouseb_forward = n,
            "mouseb_backward" => b.mouseb_backward = n,
            "joyb_fire" => b.joyb_fire = n,
            "joyb_strafe" => b.joyb_strafe = n,
            "joyb_use" => b.joyb_use = n,
            "joyb_speed" => b.joyb_speed = n,
            "dclick_use" => b.dclick_use = n != 0,
            "screenblocks" => g.screenblocks = n,
            "detaillevel" => g.detail_low = n != 0,
            "usegamma" => g.usegamma = n,
            _ => {}
        }
    }
    // values outside the ranges the menu allows would break drawing
    g.screenblocks = g.screenblocks.clamp(3, 11);
    g.usegamma = g.usegamma.clamp(0, 4);
    g.sfx_volume = g.sfx_volume.clamp(0, 15);
    g.music_volume = g.music_volume.clamp(0, 15);
    g.mouse_sensitivity = g.mouse_sensitivity.clamp(0, 9);
}

pub fn save(g: &Game, path: &str) {
    let b = &g.input.b;
    let mut v: Vec<(&str, String)> = vec![
        ("mouse_sensitivity", g.mouse_sensitivity.to_string()),
        ("sfx_volume", g.sfx_volume.to_string()),
        ("music_volume", g.music_volume.to_string()),
        ("show_messages", (g.show_messages as i32).to_string()),
    ];
    for (n, k) in [
        ("key_right", b.key_right),
        ("key_left", b.key_left),
        ("key_up", b.key_up),
        ("key_down", b.key_down),
        ("key_strafeleft", b.key_strafeleft),
        ("key_straferight", b.key_straferight),
        ("key_fire", b.key_fire),
        ("key_use", b.key_use),
        ("key_strafe", b.key_strafe),
        ("key_speed", b.key_speed),
    ] {
        v.push((n, key_to_scan(k).to_string()));
    }
    v.push(("use_mouse", "1".into()));
    v.push(("mouseb_fire", b.mouseb_fire.to_string()));
    v.push(("mouseb_strafe", b.mouseb_strafe.to_string()));
    v.push(("mouseb_forward", b.mouseb_forward.to_string()));
    v.push(("use_joystick", "0".into()));
    v.push(("joyb_fire", b.joyb_fire.to_string()));
    v.push(("joyb_strafe", b.joyb_strafe.to_string()));
    v.push(("joyb_use", b.joyb_use.to_string()));
    v.push(("joyb_speed", b.joyb_speed.to_string()));
    v.push(("screenblocks", g.screenblocks.to_string()));
    v.push(("detaillevel", (g.detail_low as i32).to_string()));
    v.push(("snd_channels", "8".into()));
    v.push(("usegamma", g.usegamma.to_string()));
    let mut out = String::new();
    for (n, val) in v {
        out.push_str(&format!("{:<29} {}\n", n, val));
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, out);
}
