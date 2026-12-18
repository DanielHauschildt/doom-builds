//! Settings file (chapter 01 §8). OWNER: UI-A agent.
//!
//! `default.cfg` (or `-config <file>`) holds the settings of the DOS version; the further controls of §8.2 go
//! to `-extraconfig <file>` if given, otherwise into the same file.
use crate::game::Options;

const MACROS: [&str; 10] = [
    "No",
    "I'm ready to kick butt!",
    "I'm OK.",
    "I'm not looking too good!",
    "Help!",
    "You suck!",
    "Next time, scumbag...",
    "Come here!",
    "I'll take care of it.",
    "Yes",
];

#[derive(Debug, Clone)]
pub struct Config {
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub usegamma: i32,
    pub show_messages: bool,
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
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
    pub snd_channels: i32,
    pub chatmacros: [String; 10],
    // further controls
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
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            screenblocks: 9,
            detaillevel: 0,
            usegamma: 0,
            show_messages: true,
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            key_right: 77,
            key_left: 75,
            key_up: 72,
            key_down: 80,
            key_strafeleft: 51,
            key_straferight: 52,
            key_fire: 29,
            key_use: 57,
            key_strafe: 56,
            key_speed: 54,
            use_mouse: 1,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            use_joystick: 0,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            snd_channels: 8,
            chatmacros: MACROS.map(|s| s.to_string()),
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
            key_pause: 69,
            key_spy: 88,
            key_demo_quit: 16,
            key_weapon: [2, 3, 4, 5, 6, 7, 8, 9],
            key_prevweapon: 0,
            key_nextweapon: 0,
        }
    }
}

/// What kind a setting is.
enum Kind {
    Num,
    Key,
    Bool,
    Text,
}

/// Keyboard numbers listed in chapter 01 §8.1.
pub fn key_listed(k: i32) -> bool {
    matches!(k, 1..=83 | 87 | 88 | 126)
}

/// Reads a key number: Shift 42 counts as 54, anything not listed means "no key" (0).
fn norm_key(k: i32) -> i32 {
    if k == 42 {
        54
    } else if key_listed(k) {
        k
    } else {
        0
    }
}

/// Number of chapter 01 §8.1: decimal, hexadecimal after 0x, octal after a leading 0.
fn parse_num(s: &str) -> Option<i32> {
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
    Some((if neg { -v } else { v }) as i32)
}

impl Config {
    /// (name, kind, is a further control) of every setting, in file order.
    fn names() -> Vec<(String, bool)> {
        let mut v: Vec<(String, bool)> = [
            "mouse_sensitivity",
            "sfx_volume",
            "music_volume",
            "show_messages",
            "key_right",
            "key_left",
            "key_up",
            "key_down",
            "key_strafeleft",
            "key_straferight",
            "key_fire",
            "key_use",
            "key_strafe",
            "key_speed",
            "use_mouse",
            "mouseb_fire",
            "mouseb_strafe",
            "mouseb_forward",
            "use_joystick",
            "joyb_fire",
            "joyb_strafe",
            "joyb_use",
            "joyb_speed",
            "screenblocks",
            "detaillevel",
            "snd_channels",
            "usegamma",
        ]
        .iter()
        .map(|s| (s.to_string(), false))
        .collect();
        for i in 0..10 {
            v.push((format!("chatmacro{}", i), false));
        }
        for s in [
            "mouseb_speed",
            "mouseb_strafeleft",
            "mouseb_straferight",
            "mouseb_turnleft",
            "mouseb_turnright",
            "mouseb_backward",
            "mouseb_use",
            "mouseb_prevweapon",
            "mouseb_nextweapon",
            "joyb_strafeleft",
            "joyb_straferight",
            "joyb_prevweapon",
            "joyb_nextweapon",
            "dclick_use",
            "key_pause",
            "key_spy",
            "key_demo_quit",
        ] {
            v.push((s.to_string(), true));
        }
        for i in 1..=8 {
            v.push((format!("key_weapon{}", i), true));
        }
        v.push(("key_prevweapon".into(), true));
        v.push(("key_nextweapon".into(), true));
        v
    }

    fn kind(name: &str) -> Kind {
        if name.starts_with("chatmacro") {
            Kind::Text
        } else if name == "show_messages" {
            Kind::Bool
        } else if name.starts_with("key_") {
            Kind::Key
        } else {
            Kind::Num
        }
    }

    fn int_mut(&mut self, name: &str) -> Option<&mut i32> {
        Some(match name {
            "mouse_sensitivity" => &mut self.mouse_sensitivity,
            "sfx_volume" => &mut self.sfx_volume,
            "music_volume" => &mut self.music_volume,
            "key_right" => &mut self.key_right,
            "key_left" => &mut self.key_left,
            "key_up" => &mut self.key_up,
            "key_down" => &mut self.key_down,
            "key_strafeleft" => &mut self.key_strafeleft,
            "key_straferight" => &mut self.key_straferight,
            "key_fire" => &mut self.key_fire,
            "key_use" => &mut self.key_use,
            "key_strafe" => &mut self.key_strafe,
            "key_speed" => &mut self.key_speed,
            "use_mouse" => &mut self.use_mouse,
            "mouseb_fire" => &mut self.mouseb_fire,
            "mouseb_strafe" => &mut self.mouseb_strafe,
            "mouseb_forward" => &mut self.mouseb_forward,
            "use_joystick" => &mut self.use_joystick,
            "joyb_fire" => &mut self.joyb_fire,
            "joyb_strafe" => &mut self.joyb_strafe,
            "joyb_use" => &mut self.joyb_use,
            "joyb_speed" => &mut self.joyb_speed,
            "screenblocks" => &mut self.screenblocks,
            "detaillevel" => &mut self.detaillevel,
            "snd_channels" => &mut self.snd_channels,
            "usegamma" => &mut self.usegamma,
            "mouseb_speed" => &mut self.mouseb_speed,
            "mouseb_strafeleft" => &mut self.mouseb_strafeleft,
            "mouseb_straferight" => &mut self.mouseb_straferight,
            "mouseb_turnleft" => &mut self.mouseb_turnleft,
            "mouseb_turnright" => &mut self.mouseb_turnright,
            "mouseb_backward" => &mut self.mouseb_backward,
            "mouseb_use" => &mut self.mouseb_use,
            "mouseb_prevweapon" => &mut self.mouseb_prevweapon,
            "mouseb_nextweapon" => &mut self.mouseb_nextweapon,
            "joyb_strafeleft" => &mut self.joyb_strafeleft,
            "joyb_straferight" => &mut self.joyb_straferight,
            "joyb_prevweapon" => &mut self.joyb_prevweapon,
            "joyb_nextweapon" => &mut self.joyb_nextweapon,
            "dclick_use" => &mut self.dclick_use,
            "key_pause" => &mut self.key_pause,
            "key_spy" => &mut self.key_spy,
            "key_demo_quit" => &mut self.key_demo_quit,
            "key_prevweapon" => &mut self.key_prevweapon,
            "key_nextweapon" => &mut self.key_nextweapon,
            _ => {
                let n = name.strip_prefix("key_weapon")?.parse::<usize>().ok()?;
                if !(1..=8).contains(&n) {
                    return None;
                }
                &mut self.key_weapon[n - 1]
            }
        })
    }

    fn value_text(&mut self, name: &str) -> String {
        match Self::kind(name) {
            Kind::Text => {
                let i: usize = name[9..].parse().unwrap_or(0);
                format!("\"{}\"", self.chatmacros[i])
            }
            Kind::Bool => (self.show_messages as i32).to_string(),
            _ => self.int_mut(name).map(|v| v.to_string()).unwrap_or_default(),
        }
    }

    /// Sets one setting from the text of a line; unknown names and bad values are ignored.
    pub fn set(&mut self, name: &str, value: &str) {
        let quoted = value.len() >= 2 && value.starts_with('"') && value.ends_with('"');
        match Self::kind(name) {
            Kind::Text => {
                let Ok(i) = name[9..].parse::<usize>() else { return };
                if i < 10 && name.len() == 10 {
                    self.chatmacros[i] = if quoted { value[1..value.len() - 1].to_string() } else { value.to_string() };
                }
            }
            Kind::Bool => {
                if let Some(v) = parse_num(value) {
                    self.show_messages = v != 0;
                }
            }
            k => {
                if quoted {
                    return;
                }
                let Some(v) = parse_num(value) else { return };
                let is_key = matches!(k, Kind::Key);
                if let Some(slot) = self.int_mut(name) {
                    *slot = if is_key { norm_key(v) } else { v };
                }
            }
        }
    }

    /// Reads settings text (chapter 01 §8.1).
    pub fn parse(&mut self, text: &str) {
        for line in text.lines() {
            let line = line.trim_end_matches(|c: char| !(' '..='~').contains(&c) || c == ' ');
            let line = line.trim_start();
            let Some(sp) = line.find(|c: char| c.is_whitespace()) else { continue };
            let name = &line[..sp];
            let value = line[sp..].trim_start();
            if value.is_empty() {
                continue;
            }
            self.set(name, value);
        }
        self.clamp();
    }

    /// Keeps values the menus rely on inside their ranges.
    fn clamp(&mut self) {
        self.screenblocks = self.screenblocks.clamp(3, 11);
        self.detaillevel = self.detaillevel.clamp(0, 1);
        self.usegamma = self.usegamma.clamp(0, 4);
        self.mouse_sensitivity = self.mouse_sensitivity.clamp(0, 9);
        self.sfx_volume = self.sfx_volume.clamp(0, 15);
        self.music_volume = self.music_volume.clamp(0, 15);
    }

    /// Text of the file; `extra` selects the further controls (true), the DOS settings (false), or all (None).
    pub fn to_text(&mut self, extra: Option<bool>) -> String {
        let mut s = String::new();
        for (name, is_extra) in Self::names() {
            if let Some(e) = extra {
                if e != is_extra {
                    continue;
                }
            }
            let v = self.value_text(&name);
            let pad = if name.len() < 30 { 30 - name.len() } else { 1 };
            s.push_str(&name);
            s.push_str(&" ".repeat(pad));
            s.push_str(&v);
            s.push('\n');
        }
        s
    }

    /// The settings file: `-config <file>`, else `default.cfg` in the user's settings folder
    /// ($XDG_CONFIG_HOME/hordeforge, or ~/.config/hordeforge, or the current folder).
    pub fn path(opts: &Options) -> String {
        if let Some(p) = opts.value("-config") {
            return p;
        }
        let dir = if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
            format!("{}/hordeforge", x)
        } else if let Ok(h) = std::env::var("HOME") {
            format!("{}/.config/hordeforge", h)
        } else {
            ".".into()
        };
        format!("{}/default.cfg", dir)
    }

    /// Reads the settings at the start. A missing file is no error.
    pub fn load(opts: &Options) -> Config {
        let mut c = Config::default();
        if let Ok(t) = std::fs::read(Self::path(opts)) {
            c.parse(&String::from_utf8_lossy(&t));
        }
        if let Some(x) = opts.value("-extraconfig") {
            if let Ok(t) = std::fs::read(x) {
                c.parse(&String::from_utf8_lossy(&t));
            }
        }
        c
    }

    /// Writes the settings when the program ends normally.
    pub fn save(&mut self, opts: &Options) -> std::io::Result<()> {
        let path = Self::path(opts);
        if let Some(d) = std::path::Path::new(&path).parent() {
            if !d.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(d);
            }
        }
        match opts.value("-extraconfig") {
            Some(x) => {
                std::fs::write(&path, self.to_text(Some(false)))?;
                std::fs::write(x, self.to_text(Some(true)))
            }
            None => std::fs::write(&path, self.to_text(None)),
        }
    }
}

impl crate::game::Game {
    /// Reads the settings file (01 §8.1) and passes the volumes on to the sound. Call once at the start.
    pub fn ui_load_config(&mut self) {
        self.ui.cfg = Config::load(&self.opts);
        let (s, m) = (self.ui.cfg.sfx_volume, self.ui.cfg.music_volume);
        self.s_set_sfx_volume(s);
        self.s_set_music_volume(m);
    }
    /// Writes the settings file; call when the program ends normally.
    pub fn ui_save_config(&mut self) {
        let opts = self.opts.clone();
        if let Err(e) = self.ui.cfg.save(&opts) {
            eprintln!("can't write the settings: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.screenblocks = 7;
        c.show_messages = false;
        c.key_fire = 42; // stored as given, written back
        c.chatmacros[3] = "hello there".into();
        c.key_nextweapon = 19;
        c.mouseb_use = 4;
        let t = c.to_text(None);
        assert!(t.starts_with("mouse_sensitivity             5\n"));
        let mut d = Config::default();
        d.parse(&t);
        assert_eq!(d.screenblocks, 7);
        assert!(!d.show_messages);
        assert_eq!(d.key_fire, 54);
        assert_eq!(d.chatmacros[3], "hello there");
        assert_eq!(d.key_nextweapon, 19);
        assert_eq!(d.mouseb_use, 4);
        assert_eq!(d.to_text(None).replace("42", "54"), t.replace("42", "54"));
    }

    #[test]
    fn parse_rules() {
        let mut c = Config::default();
        c.parse("key_up 0x11\r\nkey_down 021\nfoo 3\nkey_left\nkey_right 200\nsfx_volume   3\x01\nchatmacro0 \"x y\"\n");
        assert_eq!(c.key_up, 17);
        assert_eq!(c.key_down, 17);
        assert_eq!(c.key_left, 75);
        assert_eq!(c.key_right, 0);
        assert_eq!(c.sfx_volume, 3);
        assert_eq!(c.chatmacros[0], "x y");
    }

    #[test]
    fn files() {
        let dir = std::env::temp_dir().join(format!("hf_cfg_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let main = dir.join("a.cfg").to_string_lossy().to_string();
        let extra = dir.join("b.cfg").to_string_lossy().to_string();
        let opts = Options { args: vec!["-config".into(), main.clone(), "-extraconfig".into(), extra.clone()] };
        let mut c = Config::default();
        c.usegamma = 3;
        c.dclick_use = 0;
        c.save(&opts).unwrap();
        let t = std::fs::read_to_string(&main).unwrap();
        assert!(t.contains("usegamma") && !t.contains("dclick_use"));
        let c2 = Config::load(&opts);
        assert_eq!(c2.usegamma, 3);
        assert_eq!(c2.dclick_use, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
