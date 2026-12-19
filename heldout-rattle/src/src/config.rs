// The settings file (chapter 01 §8).
use crate::game::*;
use crate::input::*;

const CHAT_DEFAULTS: [&str; 10] = [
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

pub struct Config {
    pub file: String,
    pub extra_file: String,
    pub chatmacros: Vec<String>,
    pub use_joystick: i32,
    pub joyb: [i32; 8],
}

impl Config {
    pub fn new() -> Config {
        Config {
            file: "default.cfg".to_string(),
            extra_file: String::new(),
            chatmacros: CHAT_DEFAULTS.iter().map(|s| s.to_string()).collect(),
            use_joystick: 0,
            joyb: [0, 1, 3, 2, -1, -1, -1, -1],
        }
    }
}

fn parse_num(s: &str) -> Option<i32> {
    let s = s.trim();
    let (neg, s) = if let Some(r) = s.strip_prefix('-') { (true, r) } else { (false, s) };
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if s.len() > 1 && s.starts_with('0') {
        i64::from_str_radix(&s[1..], 8).ok()?
    } else {
        s.parse::<i64>().ok()?
    };
    let v = if neg { -v } else { v };
    Some(v as i32)
}

fn key_from_cfg(v: i32) -> i32 {
    if v < 0 || v > 127 {
        return -1;
    }
    scan_to_key(v)
}

impl Game {
    /// Name, value pairs of all settings as they would be written.
    fn settings_main(&self) -> Vec<(String, String)> {
        let c = &self.inp.ctl;
        let k = |v: i32| -> String { if v < 0 { "0".to_string() } else { key_to_scan(v).to_string() } };
        let mut v: Vec<(String, String)> = vec![
            ("mouse_sensitivity".into(), c.mouse_sensitivity.to_string()),
            ("sfx_volume".into(), self.snd.sfx_volume.to_string()),
            ("music_volume".into(), self.snd.music_volume.to_string()),
            ("show_messages".into(), (self.ui.show_messages as i32).to_string()),
            ("key_right".into(), k(c.key_right)),
            ("key_left".into(), k(c.key_left)),
            ("key_up".into(), k(c.key_up)),
            ("key_down".into(), k(c.key_down)),
            ("key_strafeleft".into(), k(c.key_strafeleft)),
            ("key_straferight".into(), k(c.key_straferight)),
            ("key_fire".into(), k(c.key_fire)),
            ("key_use".into(), k(c.key_use)),
            ("key_strafe".into(), k(c.key_strafe)),
            ("key_speed".into(), k(c.key_speed)),
            ("use_mouse".into(), (c.use_mouse as i32).to_string()),
            ("mouseb_fire".into(), c.mouseb_fire.to_string()),
            ("mouseb_strafe".into(), c.mouseb_strafe.to_string()),
            ("mouseb_forward".into(), c.mouseb_forward.to_string()),
            ("use_joystick".into(), self.cfg.use_joystick.to_string()),
            ("joyb_fire".into(), self.cfg.joyb[0].to_string()),
            ("joyb_strafe".into(), self.cfg.joyb[1].to_string()),
            ("joyb_use".into(), self.cfg.joyb[2].to_string()),
            ("joyb_speed".into(), self.cfg.joyb[3].to_string()),
            ("screenblocks".into(), self.menu.screenblocks.to_string()),
            ("detaillevel".into(), self.menu.detail.to_string()),
            ("snd_channels".into(), self.snd.numchannels.to_string()),
            ("usegamma".into(), self.ui.usegamma.to_string()),
        ];
        for i in 0..10 {
            v.push((format!("chatmacro{}", i), format!("\"{}\"", self.cfg.chatmacros[i])));
        }
        v
    }

    fn settings_extra(&self) -> Vec<(String, String)> {
        let c = &self.inp.ctl;
        let k = |v: i32| -> String { if v < 0 { "0".to_string() } else { key_to_scan(v).to_string() } };
        let mut v: Vec<(String, String)> = vec![
            ("mouseb_speed".into(), c.mouseb_speed.to_string()),
            ("mouseb_strafeleft".into(), c.mouseb_strafeleft.to_string()),
            ("mouseb_straferight".into(), c.mouseb_straferight.to_string()),
            ("mouseb_turnleft".into(), c.mouseb_turnleft.to_string()),
            ("mouseb_turnright".into(), c.mouseb_turnright.to_string()),
            ("mouseb_backward".into(), c.mouseb_backward.to_string()),
            ("mouseb_use".into(), c.mouseb_use.to_string()),
            ("mouseb_prevweapon".into(), c.mouseb_prevweapon.to_string()),
            ("mouseb_nextweapon".into(), c.mouseb_nextweapon.to_string()),
            ("dclick_use".into(), (c.dclick_use as i32).to_string()),
            ("key_pause".into(), k(c.key_pause)),
            ("key_spy".into(), k(c.key_spy)),
            ("key_demo_quit".into(), k(c.key_demo_quit)),
            ("key_prevweapon".into(), k(c.key_prevweapon)),
            ("key_nextweapon".into(), k(c.key_nextweapon)),
        ];
        for i in 0..8 {
            v.push((format!("key_weapon{}", i + 1), k(c.key_weapon[i])));
        }
        v
    }

    fn apply_setting(&mut self, name: &str, val: &str) {
        if name.starts_with("chatmacro") {
            if let Ok(i) = name[9..].parse::<usize>() {
                if i < 10 {
                    self.cfg.chatmacros[i] = val.to_string();
                }
            }
            return;
        }
        let n = match parse_num(val) {
            Some(n) => n,
            None => return,
        };
        let c = &mut self.inp.ctl;
        match name {
            "mouse_sensitivity" => c.mouse_sensitivity = n,
            "sfx_volume" => self.snd.sfx_volume = n,
            "music_volume" => self.snd.music_volume = n,
            "show_messages" => self.ui.show_messages = n != 0,
            "key_right" => c.key_right = key_from_cfg(n),
            "key_left" => c.key_left = key_from_cfg(n),
            "key_up" => c.key_up = key_from_cfg(n),
            "key_down" => c.key_down = key_from_cfg(n),
            "key_strafeleft" => c.key_strafeleft = key_from_cfg(n),
            "key_straferight" => c.key_straferight = key_from_cfg(n),
            "key_fire" => c.key_fire = key_from_cfg(n),
            "key_use" => c.key_use = key_from_cfg(n),
            "key_strafe" => c.key_strafe = key_from_cfg(n),
            "key_speed" => c.key_speed = key_from_cfg(n),
            "use_mouse" => c.use_mouse = n != 0,
            "mouseb_fire" => c.mouseb_fire = n,
            "mouseb_strafe" => c.mouseb_strafe = n,
            "mouseb_forward" => c.mouseb_forward = n,
            "mouseb_speed" => c.mouseb_speed = n,
            "mouseb_strafeleft" => c.mouseb_strafeleft = n,
            "mouseb_straferight" => c.mouseb_straferight = n,
            "mouseb_turnleft" => c.mouseb_turnleft = n,
            "mouseb_turnright" => c.mouseb_turnright = n,
            "mouseb_backward" => c.mouseb_backward = n,
            "mouseb_use" => c.mouseb_use = n,
            "mouseb_prevweapon" => c.mouseb_prevweapon = n,
            "mouseb_nextweapon" => c.mouseb_nextweapon = n,
            "dclick_use" => c.dclick_use = n != 0,
            "key_pause" => c.key_pause = key_from_cfg(n),
            "key_spy" => c.key_spy = key_from_cfg(n),
            "key_demo_quit" => c.key_demo_quit = key_from_cfg(n),
            "key_prevweapon" => c.key_prevweapon = key_from_cfg(n),
            "key_nextweapon" => c.key_nextweapon = key_from_cfg(n),
            "use_joystick" => self.cfg.use_joystick = n,
            "joyb_fire" => self.cfg.joyb[0] = n,
            "joyb_strafe" => self.cfg.joyb[1] = n,
            "joyb_use" => self.cfg.joyb[2] = n,
            "joyb_speed" => {
                self.cfg.joyb[3] = n;
                c.joyb_speed = n;
            }
            "screenblocks" => self.menu.screenblocks = n,
            "detaillevel" => self.menu.detail = n,
            "snd_channels" => self.snd.numchannels = n.max(1).min(16) as usize,
            "usegamma" => self.ui.usegamma = n,
            _ => {
                if let Some(d) = name.strip_prefix("key_weapon") {
                    if let Ok(i) = d.parse::<usize>() {
                        if i >= 1 && i <= 8 {
                            c.key_weapon[i - 1] = key_from_cfg(n);
                        }
                    }
                }
            }
        }
    }

    fn load_settings_file(&mut self, file: &str) {
        let data = match std::fs::read(file) {
            Ok(d) => d,
            Err(_) => return,
        };
        let text: String = data.iter().map(|&b| b as char).collect();
        for line in text.lines() {
            let line = line.trim_start();
            let mut it = line.splitn(2, |c: char| c == ' ' || c == '\t');
            let name = match it.next() {
                Some(n) => n,
                None => continue,
            };
            let rest = match it.next() {
                Some(r) => r,
                None => continue,
            };
            let mut val: &str = rest.trim_start();
            val = val.trim_end_matches(|c: char| (c as u32) < 32 || (c as u32) > 126 || c == ' ');
            if val.is_empty() {
                continue;
            }
            let v = if val.starts_with('"') {
                let inner = &val[1..];
                inner.strip_suffix('"').unwrap_or(inner).to_string()
            } else {
                val.to_string()
            };
            self.apply_setting(name, &v);
        }
    }

    pub fn m_load_defaults(&mut self, args: &crate::Args) {
        if let Some(f) = args.val("-config") {
            self.cfg.file = f;
        }
        if let Some(f) = args.val("-extraconfig") {
            self.cfg.extra_file = f;
        } else {
            self.cfg.extra_file = "hellgate.cfg".to_string();
        }
        let f = self.cfg.file.clone();
        self.load_settings_file(&f);
        let e = self.cfg.extra_file.clone();
        self.load_settings_file(&e);
        self.menu.screenblocks = self.menu.screenblocks.max(3).min(11);
        self.menu.detail = self.menu.detail & 1;
        self.ui.usegamma = self.ui.usegamma.max(0).min(4);
        self.snd.sfx_volume = self.snd.sfx_volume.max(0).min(15);
        self.snd.music_volume = self.snd.music_volume.max(0).min(15);
        self.inp.ctl.mouse_sensitivity = self.inp.ctl.mouse_sensitivity.max(0).min(9);
        let (b, d) = (self.menu.screenblocks, self.menu.detail);
        self.r_set_view_size(b, d);
    }

    pub fn m_save_defaults(&mut self) {
        if self.cfg.file.is_empty() {
            return;
        }
        let write = |file: &str, v: Vec<(String, String)>| {
            let mut out = String::new();
            for (n, val) in v.iter() {
                out.push_str(n);
                let pad = if n.len() < 30 { 30 - n.len() } else { 1 };
                for _ in 0..pad {
                    out.push(' ');
                }
                out.push_str(val);
                out.push('\n');
            }
            let _ = std::fs::write(file, out);
        };
        let f = self.cfg.file.clone();
        write(&f, self.settings_main());
        let e = self.cfg.extra_file.clone();
        if !e.is_empty() {
            write(&e, self.settings_extra());
        }
    }
}
