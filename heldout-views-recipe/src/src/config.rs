//! The settings file (chapter 01 §8).
use crate::game::Game;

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

macro_rules! settings {
    ($g:ident, $f:ident) => {
        $f!("mouse_sensitivity", $g.ui.mouse_sensitivity, int);
        $f!("sfx_volume", $g.ui.menu.sfx_volume, int);
        $f!("music_volume", $g.ui.menu.music_volume, int);
        $f!("show_messages", $g.ui.show_messages, bool);
        $f!("key_right", $g.ctl.key_right, key);
        $f!("key_left", $g.ctl.key_left, key);
        $f!("key_up", $g.ctl.key_up, key);
        $f!("key_down", $g.ctl.key_down, key);
        $f!("key_strafeleft", $g.ctl.key_strafeleft, key);
        $f!("key_straferight", $g.ctl.key_straferight, key);
        $f!("key_fire", $g.ctl.key_fire, key);
        $f!("key_use", $g.ctl.key_use, key);
        $f!("key_strafe", $g.ctl.key_strafe, key);
        $f!("key_speed", $g.ctl.key_speed, key);
        $f!("use_mouse", $g.ctl.use_mouse, bool);
        $f!("mouseb_fire", $g.ctl.mouseb_fire, int);
        $f!("mouseb_strafe", $g.ctl.mouseb_strafe, int);
        $f!("mouseb_forward", $g.ctl.mouseb_forward, int);
        $f!("use_joystick", $g.ctl.use_joystick, bool);
        $f!("joyb_fire", $g.ctl.joyb_fire, int);
        $f!("joyb_strafe", $g.ctl.joyb_strafe, int);
        $f!("joyb_use", $g.ctl.joyb_use, int);
        $f!("joyb_speed", $g.ctl.joyb_speed, int);
        $f!("screenblocks", $g.ui.screenblocks, int);
        $f!("detaillevel", $g.ui.detail_low, bool);
        $f!("usegamma", $g.ui.usegamma, int);
        $f!("key_pause", $g.ctl.key_pause, key);
        $f!("key_spy", $g.ctl.key_spy, key);
        $f!("key_view", $g.ctl.key_view, key);
        $f!("key_demo_quit", $g.ctl.key_demo_quit, key);
        $f!("mouseb_speed", $g.ctl.mouseb_speed, int);
        $f!("mouseb_use", $g.ctl.mouseb_use, int);
        $f!("dclick_use", $g.ctl.dclick_use, bool);
    };
}

const VALID_KEYS: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35,
    36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68,
    69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 87, 88, 126,
];

pub fn load(g: &mut Game, path: &str) {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return,
    };
    for line in text.lines() {
        let line = line.trim_end_matches(|c: char| !c.is_ascii_graphic());
        let mut it = line.splitn(2, char::is_whitespace);
        let name = it.next().unwrap_or("");
        let value = it.next().unwrap_or("").trim();
        if value.is_empty() {
            continue;
        }
        if let Some(n) = name.strip_prefix("chatmacro") {
            if let Ok(i) = n.parse::<usize>() {
                if i < 10 {
                    g.ui.chatmacros[i] = value.trim_matches('"').to_string();
                }
            }
            continue;
        }
        let num = match parse_num(value) {
            Some(n) => n,
            None => continue,
        };
        macro_rules! set {
            ($n:expr, $field:expr, int) => {
                if name == $n {
                    $field = num;
                }
            };
            ($n:expr, $field:expr, bool) => {
                if name == $n {
                    $field = num != 0;
                }
            };
            ($n:expr, $field:expr, key) => {
                if name == $n {
                    let k = if num == 42 { 54 } else { num };
                    $field = if (0..128).contains(&k) && VALID_KEYS.contains(&(k as u8)) { k as u8 } else { 0 };
                }
            };
        }
        settings!(g, set);
    }
    g.ui.screenblocks = g.ui.screenblocks.clamp(3, 11);
    g.ui.usegamma = g.ui.usegamma.clamp(0, 4);
    g.ctl.mouse_sensitivity = g.ui.mouse_sensitivity;
    g.snd.sfx_volume = g.ui.menu.sfx_volume;
    g.snd.music_volume = g.ui.menu.music_volume;
    g.ui.setsizeneeded = true;
}

pub fn save(g: &Game, path: &str) {
    let mut out = String::new();
    macro_rules! put {
        ($n:expr, $field:expr, int) => {
            out += &format!("{:<30}{}\n", $n, $field);
        };
        ($n:expr, $field:expr, bool) => {
            out += &format!("{:<30}{}\n", $n, $field as i32);
        };
        ($n:expr, $field:expr, key) => {
            out += &format!("{:<30}{}\n", $n, $field);
        };
    }
    settings!(g, put);
    for (i, m) in g.ui.chatmacros.iter().enumerate() {
        out += &format!("{:<30}\"{}\"\n", format!("chatmacro{}", i), m);
    }
    let _ = std::fs::write(path, out);
}
