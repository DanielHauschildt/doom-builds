//! Settings file (chapter 01 §8).
use super::event::*;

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
    pub key_weapons: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
    /// the speedrun restart key (variant §2), Backspace
    pub key_restart: i32,
    pub fullscreen: i32,
    pub window_scale: i32,
    pub snd_pitchshift: i32,
}

impl Default for Config {
    fn default() -> Self {
        let macros = ["No", "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", "Help!", "You suck!",
            "Next time, scumbag...", "Come here!", "I'll take care of it.", "Yes"];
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
            chatmacros: macros.map(|s| s.to_string()),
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
            key_weapons: [b'1' as i32, b'2' as i32, b'3' as i32, b'4' as i32, b'5' as i32, b'6' as i32, b'7' as i32, b'8' as i32],
            key_prevweapon: -1,
            key_nextweapon: -1,
            key_restart: KEY_BACKSPACE,
            fullscreen: 0,
            window_scale: 3,
            snd_pitchshift: 0,
        }
    }
}

fn parse_num(s: &str) -> Option<i32> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok().map(|v| v as i32)
    } else if s.len() > 1 && s.starts_with('0') {
        i64::from_str_radix(&s[1..], 8).ok().map(|v| v as i32)
    } else {
        s.parse::<i64>().ok().map(|v| v as i32)
    }
}

impl Config {
    fn keys(&mut self) -> Vec<(&'static str, &mut i32)> {
        let [w1, w2, w3, w4, w5, w6, w7, w8] = &mut self.key_weapons;
        vec![
            ("key_right", &mut self.key_right), ("key_left", &mut self.key_left), ("key_up", &mut self.key_up),
            ("key_down", &mut self.key_down), ("key_strafeleft", &mut self.key_strafeleft),
            ("key_straferight", &mut self.key_straferight), ("key_fire", &mut self.key_fire), ("key_use", &mut self.key_use),
            ("key_strafe", &mut self.key_strafe), ("key_speed", &mut self.key_speed),
            ("key_pause", &mut self.key_pause), ("key_spy", &mut self.key_spy), ("key_demo_quit", &mut self.key_demo_quit),
            ("key_weapon1", w1), ("key_weapon2", w2), ("key_weapon3", w3), ("key_weapon4", w4),
            ("key_weapon5", w5), ("key_weapon6", w6), ("key_weapon7", w7), ("key_weapon8", w8),
            ("key_prevweapon", &mut self.key_prevweapon), ("key_nextweapon", &mut self.key_nextweapon),
            ("key_restart", &mut self.key_restart),
        ]
    }
    fn ints(&mut self) -> Vec<(&'static str, &mut i32)> {
        vec![
            ("mouse_sensitivity", &mut self.mouse_sensitivity), ("sfx_volume", &mut self.sfx_volume),
            ("music_volume", &mut self.music_volume), ("show_messages", &mut self.show_messages),
            ("use_mouse", &mut self.use_mouse), ("mouseb_fire", &mut self.mouseb_fire),
            ("mouseb_strafe", &mut self.mouseb_strafe), ("mouseb_forward", &mut self.mouseb_forward),
            ("use_joystick", &mut self.use_joystick), ("joyb_fire", &mut self.joyb_fire),
            ("joyb_strafe", &mut self.joyb_strafe), ("joyb_use", &mut self.joyb_use), ("joyb_speed", &mut self.joyb_speed),
            ("screenblocks", &mut self.screenblocks), ("detaillevel", &mut self.detaillevel),
            ("snd_channels", &mut self.snd_channels), ("usegamma", &mut self.usegamma),
            ("mouseb_speed", &mut self.mouseb_speed), ("mouseb_strafeleft", &mut self.mouseb_strafeleft),
            ("mouseb_straferight", &mut self.mouseb_straferight), ("mouseb_turnleft", &mut self.mouseb_turnleft),
            ("mouseb_turnright", &mut self.mouseb_turnright), ("mouseb_backward", &mut self.mouseb_backward),
            ("mouseb_use", &mut self.mouseb_use), ("mouseb_prevweapon", &mut self.mouseb_prevweapon),
            ("mouseb_nextweapon", &mut self.mouseb_nextweapon), ("joyb_strafeleft", &mut self.joyb_strafeleft),
            ("joyb_straferight", &mut self.joyb_straferight), ("joyb_prevweapon", &mut self.joyb_prevweapon),
            ("joyb_nextweapon", &mut self.joyb_nextweapon), ("dclick_use", &mut self.dclick_use),
            ("fullscreen", &mut self.fullscreen), ("window_scale", &mut self.window_scale),
            ("snd_pitchshift", &mut self.snd_pitchshift),
        ]
    }

    pub fn load(path: &str) -> Config {
        let mut c = Config::default();
        let text = match std::fs::read(path) {
            Ok(t) => String::from_utf8_lossy(&t).to_string(),
            Err(_) => return c,
        };
        for line in text.lines() {
            let line = line.trim_end_matches(|ch: char| (ch as u32) < 32 || ch as u32 > 126);
            let mut it = line.splitn(2, |ch: char| ch.is_whitespace());
            let name = it.next().unwrap_or("").trim();
            let val = it.next().unwrap_or("").trim();
            if name.is_empty() || val.is_empty() {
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
            let v = match parse_num(val.trim_matches('"')) {
                Some(v) => v,
                None => continue,
            };
            let mut done = false;
            for (k, r) in c.keys() {
                if k == name {
                    let key = if (0..128).contains(&v) { scancode_to_key(v) } else { -1 };
                    *r = key;
                    done = true;
                }
            }
            if !done {
                for (k, r) in c.ints() {
                    if k == name {
                        *r = v;
                    }
                }
            }
        }
        c
    }

    pub fn save(&mut self, path: &str) {
        let mut out = String::new();
        let pad = |n: &str| " ".repeat(30usize.saturating_sub(n.len()).max(1));
        let ints: Vec<(String, i32)> = self.ints().into_iter().map(|(k, v)| (k.to_string(), *v)).collect();
        let keys: Vec<(String, i32)> = self.keys().into_iter().map(|(k, v)| (k.to_string(), *v)).collect();
        for (k, v) in ints {
            out += &format!("{}{}{}\n", k, pad(&k), v);
        }
        for (k, v) in keys {
            let sc = if v < 0 { 0 } else { key_to_scancode(v) };
            out += &format!("{}{}{}\n", k, pad(&k), sc);
        }
        for i in 0..10 {
            let k = format!("chatmacro{}", i);
            out += &format!("{}{}\"{}\"\n", k, pad(&k), self.chatmacros[i]);
        }
        if let Some(dir) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, out);
    }
}
