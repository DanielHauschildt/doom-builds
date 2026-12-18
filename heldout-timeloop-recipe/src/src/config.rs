//! The settings file (chapter 01 §8).
use crate::game::input::*;
use crate::game::Game;

/// Doom key code for a keyboard number (scan code), 0 for none.
pub fn scan_to_key(s: i32) -> i32 {
    const ROW: &[(i32, i32)] = &[
        (1, KEY_ESCAPE), (12, '-' as i32), (13, '=' as i32), (14, KEY_BACKSPACE), (15, KEY_TAB), (26, '[' as i32),
        (27, ']' as i32), (28, KEY_ENTER), (29, KEY_RCTRL), (39, ';' as i32), (40, '\'' as i32), (41, '`' as i32),
        (42, KEY_RSHIFT), (43, '\\' as i32), (51, ',' as i32), (52, '.' as i32), (53, '/' as i32), (54, KEY_RSHIFT),
        (55, '*' as i32), (56, KEY_RALT), (57, ' ' as i32), (58, KEY_CAPSLOCK), (69, KEY_PAUSE), (70, KEY_SCRLCK),
        (71, KEY_HOME), (72, KEY_UPARROW), (73, KEY_PGUP), (74, '-' as i32), (75, KEY_LEFTARROW), (76, 0x80 + 76),
        (77, KEY_RIGHTARROW), (78, '+' as i32), (79, KEY_END), (80, KEY_DOWNARROW), (81, KEY_PGDN), (82, KEY_INS),
        (83, KEY_DEL), (87, KEY_F11), (88, KEY_F12), (126, KEY_PRTSCR),
    ];
    for &(sc, k) in ROW {
        if sc == s {
            return k;
        }
    }
    match s {
        2..=10 => '1' as i32 + (s - 2),
        11 => '0' as i32,
        16..=25 => b"qwertyuiop"[(s - 16) as usize] as i32,
        30..=38 => b"asdfghjkl"[(s - 30) as usize] as i32,
        44..=50 => b"zxcvbnm"[(s - 44) as usize] as i32,
        59..=68 => KEY_F1 + (s - 59),
        _ => 0,
    }
}

pub fn key_to_scan(k: i32) -> i32 {
    if k == 0 {
        return 0;
    }
    for s in 1..128 {
        if scan_to_key(s) == k {
            return if k == KEY_RSHIFT { 54 } else { s };
        }
    }
    0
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

pub fn default_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let dir = format!("{}/.config/loopwright", home);
    let _ = std::fs::create_dir_all(&dir);
    format!("{}/default.cfg", dir)
}

macro_rules! key_settings {
    ($m:ident) => {
        $m!("key_right", key_right);
        $m!("key_left", key_left);
        $m!("key_up", key_up);
        $m!("key_down", key_down);
        $m!("key_strafeleft", key_strafeleft);
        $m!("key_straferight", key_straferight);
        $m!("key_fire", key_fire);
        $m!("key_use", key_use);
        $m!("key_strafe", key_strafe);
        $m!("key_speed", key_speed);
        $m!("key_pause", key_pause);
        $m!("key_spy", key_spy);
        $m!("key_demo_quit", key_demo_quit);
        $m!("key_prevweapon", key_prevweapon);
        $m!("key_nextweapon", key_nextweapon);
    };
}
macro_rules! num_settings {
    ($m:ident) => {
        $m!("mouse_sensitivity", mouse_sensitivity);
        $m!("mouseb_fire", mouseb_fire);
        $m!("mouseb_strafe", mouseb_strafe);
        $m!("mouseb_forward", mouseb_forward);
        $m!("mouseb_speed", mouseb_speed);
        $m!("mouseb_strafeleft", mouseb_strafeleft);
        $m!("mouseb_straferight", mouseb_straferight);
        $m!("mouseb_turnleft", mouseb_turnleft);
        $m!("mouseb_turnright", mouseb_turnright);
        $m!("mouseb_backward", mouseb_backward);
        $m!("mouseb_use", mouseb_use);
        $m!("mouseb_prevweapon", mouseb_prevweapon);
        $m!("mouseb_nextweapon", mouseb_nextweapon);
        $m!("joyb_fire", joyb_fire);
        $m!("joyb_strafe", joyb_strafe);
        $m!("joyb_use", joyb_use);
        $m!("joyb_speed", joyb_speed);
        $m!("joyb_strafeleft", joyb_strafeleft);
        $m!("joyb_straferight", joyb_straferight);
        $m!("joyb_prevweapon", joyb_prevweapon);
        $m!("joyb_nextweapon", joyb_nextweapon);
        $m!("screenblocks", screenblocks);
        $m!("detaillevel", detaillevel);
        $m!("usegamma", usegamma);
    };
}

pub fn load(g: &mut Game, path: &str) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    for line in text.lines() {
        let line: String = line.chars().filter(|c| !c.is_control()).collect();
        let mut it = line.trim_start().splitn(2, char::is_whitespace);
        let (Some(name), Some(val)) = (it.next(), it.next()) else { continue };
        let val = val.trim();
        if val.is_empty() {
            continue;
        }
        let s = &mut g.settings;
        let n = parse_num(val);
        macro_rules! k {
            ($n:expr, $f:ident) => {
                if name == $n {
                    if let Some(v) = n {
                        s.$f = if (0..128).contains(&v) { scan_to_key(v) } else { 0 };
                    }
                }
            };
        }
        key_settings!(k);
        macro_rules! nn {
            ($n:expr, $f:ident) => {
                if name == $n {
                    if let Some(v) = n {
                        s.$f = v;
                    }
                }
            };
        }
        num_settings!(nn);
        for i in 0..8 {
            if name == format!("key_weapon{}", i + 1) {
                if let Some(v) = n {
                    s.key_weapon[i] = scan_to_key(v);
                }
            }
        }
        for i in 0..10 {
            if name == format!("chatmacro{}", i) {
                s.chatmacros[i] = val.trim_matches('"').to_string();
            }
        }
        match name {
            "show_messages" => s.show_messages = n.unwrap_or(1) != 0,
            "use_mouse" => s.use_mouse = n.unwrap_or(1) != 0,
            "use_joystick" => s.use_joystick = n.unwrap_or(0) != 0,
            "dclick_use" => s.dclick_use = n.unwrap_or(1) != 0,
            "snd_pitchshift" => s.pitchshift = n.unwrap_or(0) != 0,
            "sfx_volume" => g.snd.sfx_volume = n.unwrap_or(8).clamp(0, 15),
            "music_volume" => g.snd.music_volume = n.unwrap_or(8).clamp(0, 15),
            "snd_channels" => {
                let c = n.unwrap_or(8).clamp(1, 64) as usize;
                g.snd.channels = vec![None; c];
            }
            _ => {}
        }
    }
    g.settings.screenblocks = g.settings.screenblocks.clamp(3, 11);
    g.settings.detaillevel = g.settings.detaillevel.clamp(0, 1);
    g.settings.usegamma = g.settings.usegamma.clamp(0, 4);
}

pub fn save(g: &Game, path: &str) {
    let mut out = String::new();
    let mut line = |name: &str, val: String| {
        let pad = if name.len() < 30 { 30 - name.len() } else { 1 };
        out.push_str(&format!("{}{}{}\n", name, " ".repeat(pad), val));
    };
    let s = &g.settings;
    line("mouse_sensitivity", s.mouse_sensitivity.to_string());
    line("sfx_volume", g.snd.sfx_volume.to_string());
    line("music_volume", g.snd.music_volume.to_string());
    line("show_messages", (s.show_messages as i32).to_string());
    macro_rules! k {
        ($n:expr, $f:ident) => {
            line($n, key_to_scan(s.$f).to_string());
        };
    }
    key_settings!(k);
    for i in 0..8 {
        line(&format!("key_weapon{}", i + 1), key_to_scan(s.key_weapon[i]).to_string());
    }
    line("use_mouse", (s.use_mouse as i32).to_string());
    line("use_joystick", (s.use_joystick as i32).to_string());
    line("dclick_use", (s.dclick_use as i32).to_string());
    macro_rules! nn {
        ($n:expr, $f:ident) => {
            line($n, s.$f.to_string());
        };
    }
    num_settings!(nn);
    line("snd_channels", g.snd.channels.len().to_string());
    line("snd_pitchshift", (s.pitchshift as i32).to_string());
    for i in 0..10 {
        line(&format!("chatmacro{}", i), format!("\"{}\"", s.chatmacros[i]));
    }
    let _ = std::fs::write(path, out);
}
