//! The settings file (chapter 01 §8).
use super::flow::Args;
use super::Config;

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

impl Config {
    pub fn path(args: &Args) -> String {
        if let Some(c) = args.value("-config") {
            return c;
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        format!("{}/.doom-rs/default.cfg", home)
    }

    fn entries(&mut self) -> Vec<(&'static str, &mut i32)> {
        let mut v: Vec<(&'static str, &mut i32)> = vec![
            ("mouse_sensitivity", &mut self.mouse_sensitivity),
            ("sfx_volume", &mut self.sfx_volume),
            ("music_volume", &mut self.music_volume),
            ("show_messages", &mut self.show_messages),
            ("key_right", &mut self.key_right),
            ("key_left", &mut self.key_left),
            ("key_up", &mut self.key_up),
            ("key_down", &mut self.key_down),
            ("key_strafeleft", &mut self.key_strafeleft),
            ("key_straferight", &mut self.key_straferight),
            ("key_aimup", &mut self.key_aimup),
            ("key_aimdown", &mut self.key_aimdown),
            ("key_aimleft", &mut self.key_aimleft),
            ("key_aimright", &mut self.key_aimright),
            ("key_fire", &mut self.key_fire),
            ("key_use", &mut self.key_use),
            ("key_strafe", &mut self.key_strafe),
            ("key_speed", &mut self.key_speed),
            ("use_mouse", &mut self.use_mouse),
            ("mouseb_fire", &mut self.mouseb_fire),
            ("mouseb_strafe", &mut self.mouseb_strafe),
            ("mouseb_forward", &mut self.mouseb_forward),
            ("mouseb_speed", &mut self.mouseb_speed),
            ("mouseb_use", &mut self.mouseb_use),
            ("mouseb_prevweapon", &mut self.mouseb_prevweapon),
            ("mouseb_nextweapon", &mut self.mouseb_nextweapon),
            ("use_joystick", &mut self.use_joystick),
            ("joyb_fire", &mut self.joyb_fire),
            ("joyb_strafe", &mut self.joyb_strafe),
            ("joyb_use", &mut self.joyb_use),
            ("joyb_speed", &mut self.joyb_speed),
            ("screenblocks", &mut self.screenblocks),
            ("detaillevel", &mut self.detaillevel),
            ("snd_channels", &mut self.snd_channels),
            ("usegamma", &mut self.usegamma),
            ("key_pause", &mut self.key_pause),
            ("key_spy", &mut self.key_spy),
            ("key_demo_quit", &mut self.key_demo_quit),
            ("key_prevweapon", &mut self.key_prevweapon),
            ("key_nextweapon", &mut self.key_nextweapon),
            ("key_view", &mut self.key_view),
            ("dclick_use", &mut self.dclick_use),
        ];
        const W: [&str; 8] =
            ["key_weapon1", "key_weapon2", "key_weapon3", "key_weapon4", "key_weapon5", "key_weapon6", "key_weapon7", "key_weapon8"];
        for (i, k) in self.key_weapons.iter_mut().enumerate() {
            v.push((W[i], k));
        }
        v
    }

    pub fn load(args: &Args) -> Config {
        let mut c = Config::default();
        let Ok(text) = std::fs::read_to_string(Self::path(args)) else { return c };
        for line in text.lines() {
            let line: String = line.trim_end_matches(|ch: char| !ch.is_ascii_graphic()).to_string();
            let mut it = line.splitn(2, char::is_whitespace);
            let Some(name) = it.next() else { continue };
            let Some(val) = it.next() else { continue };
            let val = val.trim();
            if val.is_empty() {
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
            let Some(v) = parse_num(val) else { continue };
            for (n, r) in c.entries() {
                if n == name {
                    *r = v;
                }
            }
        }
        c
    }

    pub fn save(&mut self, args: &Args) {
        let path = Self::path(args);
        if let Some(d) = std::path::Path::new(&path).parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut out = String::new();
        let macros = self.chatmacros.clone();
        for (n, r) in self.entries() {
            out += &format!("{:<30}{}\n", n, *r);
        }
        for (i, m) in macros.iter().enumerate() {
            out += &format!("{:<30}\"{}\"\n", format!("chatmacro{}", i), m);
        }
        let _ = std::fs::write(path, out);
    }
}
