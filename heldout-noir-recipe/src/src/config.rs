// The settings file (chapter 01 §8).
use crate::input::{key_to_scan, scan_to_key, Bindings};

#[derive(Clone, Debug)]
pub struct Config {
    pub b: Bindings,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
    pub snd_pitchshift: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            b: Bindings::default(),
            sfx_volume: 8,
            music_volume: 8,
            show_messages: 1,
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
            snd_pitchshift: 0,
        }
    }
}

fn parse_num(s: &str) -> Option<i32> {
    let s = s.trim();
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if s.len() > 1 && s.starts_with('0') {
        i64::from_str_radix(&s[1..], 8).ok()?
    } else {
        s.parse::<i64>().ok()?
    };
    Some(if neg { -v } else { v } as i32)
}

pub fn default_path() -> String {
    let base = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .or_else(|| std::env::var("HOME").ok().map(|h| format!("{}/.config", h)))
        .unwrap_or_else(|| ".".into());
    format!("{}/umbra/default.cfg", base)
}

macro_rules! key_fields {
    ($m:ident) => {
        $m!(key_right, key_left, key_up, key_down, key_strafeleft, key_straferight, key_fire, key_use, key_strafe, key_speed, key_pause, key_spy, key_demo_quit, key_prevweapon, key_nextweapon)
    };
}
macro_rules! int_fields {
    ($m:ident) => {
        $m!(mouseb_fire, mouseb_strafe, mouseb_forward, mouseb_speed, mouseb_strafeleft, mouseb_straferight, mouseb_turnleft, mouseb_turnright, mouseb_backward, mouseb_use, mouseb_prevweapon, mouseb_nextweapon, joyb_fire, joyb_strafe, joyb_use, joyb_speed, joyb_strafeleft, joyb_straferight, joyb_prevweapon, joyb_nextweapon, mouse_sensitivity)
    };
}

impl Config {
    pub fn load(path: &str) -> Config {
        let mut c = Config::default();
        let text = match std::fs::read(path) {
            Ok(t) => t,
            Err(_) => return c,
        };
        let text: String = text.iter().map(|&b| b as char).collect();
        for line in text.lines() {
            let line = line.trim_end_matches(|ch: char| !(' '..='~').contains(&ch));
            let mut it = line.splitn(2, char::is_whitespace);
            let name = it.next().unwrap_or("").trim();
            let value = it.next().unwrap_or("").trim();
            if name.is_empty() || value.is_empty() {
                continue;
            }
            if let Some(s) = value.strip_prefix('"') {
                let s = s.strip_suffix('"').unwrap_or(s).to_string();
                if let Some(n) = name.strip_prefix("chatmacro") {
                    if let Ok(i) = n.parse::<usize>() {
                        if i < 10 {
                            c.chatmacros[i] = s;
                        }
                    }
                }
                continue;
            }
            let v = match parse_num(value) {
                Some(v) => v,
                None => continue,
            };
            let key = |v: i32| if (0..128).contains(&v) { scan_to_key(v) } else { 0 };
            macro_rules! k {
                ($($f:ident),*) => { $( if name == stringify!($f) { c.b.$f = key(v); continue; } )* };
            }
            key_fields!(k);
            macro_rules! n {
                ($($f:ident),*) => { $( if name == stringify!($f) { c.b.$f = v; continue; } )* };
            }
            int_fields!(n);
            for i in 0..8 {
                if name == format!("key_weapon{}", i + 1) {
                    c.b.key_weapon[i] = key(v);
                }
            }
            match name {
                "sfx_volume" => c.sfx_volume = v.clamp(0, 15),
                "music_volume" => c.music_volume = v.clamp(0, 15),
                "show_messages" => c.show_messages = v,
                "use_mouse" => c.b.use_mouse = v != 0,
                "use_joystick" => c.b.use_joystick = v != 0,
                "screenblocks" => c.screenblocks = v.clamp(3, 11),
                "detaillevel" => c.detaillevel = v.clamp(0, 1),
                "snd_channels" => c.snd_channels = v.clamp(1, 64),
                "usegamma" => c.usegamma = v.clamp(0, 4),
                "dclick_use" => c.b.dclick_use = v != 0,
                "snd_pitchshift" => c.snd_pitchshift = v,
                _ => {}
            }
        }
        c
    }

    pub fn save(&self, path: &str) {
        let mut out = String::new();
        let mut line = |name: &str, value: String| {
            let pad = if name.len() < 30 { 30 - name.len() } else { 1 };
            out.push_str(name);
            out.push_str(&" ".repeat(pad));
            out.push_str(&value);
            out.push('\n');
        };
        line("mouse_sensitivity", self.b.mouse_sensitivity.to_string());
        line("sfx_volume", self.sfx_volume.to_string());
        line("music_volume", self.music_volume.to_string());
        line("show_messages", self.show_messages.to_string());
        let b = &self.b;
        macro_rules! k {
            ($($f:ident),*) => { $( line(stringify!($f), key_to_scan(b.$f).to_string()); )* };
        }
        key_fields!(k);
        for i in 0..8 {
            line(&format!("key_weapon{}", i + 1), key_to_scan(b.key_weapon[i]).to_string());
        }
        line("use_mouse", (b.use_mouse as i32).to_string());
        line("use_joystick", (b.use_joystick as i32).to_string());
        macro_rules! n {
            ($($f:ident),*) => { $( line(stringify!($f), b.$f.to_string()); )* };
        }
        int_fields!(n);
        line("dclick_use", (b.dclick_use as i32).to_string());
        line("screenblocks", self.screenblocks.to_string());
        line("detaillevel", self.detaillevel.to_string());
        line("snd_channels", self.snd_channels.to_string());
        line("usegamma", self.usegamma.to_string());
        line("snd_pitchshift", self.snd_pitchshift.to_string());
        for i in 0..10 {
            line(&format!("chatmacro{}", i), format!("\"{}\"", self.chatmacros[i]));
        }
        if let Some(dir) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, out);
    }
}
