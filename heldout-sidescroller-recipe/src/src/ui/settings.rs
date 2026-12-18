//! The settings file `default.cfg` (chapter 01 §8).
use super::keys::*;

#[derive(Clone, Debug)]
pub struct Settings {
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: i32,
    pub key_right: i32, pub key_left: i32, pub key_up: i32, pub key_down: i32,
    pub key_strafeleft: i32, pub key_straferight: i32,
    pub key_fire: i32, pub key_use: i32, pub key_strafe: i32, pub key_speed: i32,
    pub use_mouse: i32,
    pub mouseb_fire: i32, pub mouseb_strafe: i32, pub mouseb_forward: i32,
    pub use_joystick: i32,
    pub joyb_fire: i32, pub joyb_strafe: i32, pub joyb_use: i32, pub joyb_speed: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
    // further controls
    pub mouseb_speed: i32,
    pub mouseb_use: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mouse_sensitivity: 5, sfx_volume: 8, music_volume: 8, show_messages: 1,
            key_right: KEY_RIGHTARROW, key_left: KEY_LEFTARROW, key_up: KEY_UPARROW, key_down: KEY_DOWNARROW,
            key_strafeleft: b',' as i32, key_straferight: b'.' as i32,
            key_fire: KEY_RCTRL, key_use: b' ' as i32, key_strafe: KEY_RALT, key_speed: KEY_RSHIFT,
            use_mouse: 1, mouseb_fire: 0, mouseb_strafe: 1, mouseb_forward: 2,
            use_joystick: 0, joyb_fire: 0, joyb_strafe: 1, joyb_use: 3, joyb_speed: 2,
            screenblocks: 9, detaillevel: 0, snd_channels: 8, usegamma: 0,
            chatmacros: ["No", "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", "Help!", "You suck!",
                "Next time, scumbag...", "Come here!", "I'll take care of it.", "Yes"].map(String::from),
            mouseb_speed: 3, mouseb_use: -1, mouseb_prevweapon: -1, mouseb_nextweapon: -1,
            key_pause: KEY_PAUSE, key_spy: KEY_F12, key_demo_quit: b'q' as i32,
            key_weapon: [b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8'].map(|c| c as i32),
            key_prevweapon: -1, key_nextweapon: -1,
        }
    }
}

fn parse_num(v: &str) -> Option<i32> {
    let v = v.trim();
    if let Some(h) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) { return i64::from_str_radix(h, 16).ok().map(|x| x as i32); }
    if v.len() > 1 && v.starts_with('0') { return i64::from_str_radix(&v[1..], 8).ok().map(|x| x as i32); }
    v.parse::<i64>().ok().map(|x| x as i32)
}

impl Settings {
    fn keys_mut(&mut self) -> Vec<(&'static str, &mut i32)> {
        let [w1, w2, w3, w4, w5, w6, w7, w8] = &mut self.key_weapon;
        vec![
            ("key_right", &mut self.key_right), ("key_left", &mut self.key_left), ("key_up", &mut self.key_up), ("key_down", &mut self.key_down),
            ("key_strafeleft", &mut self.key_strafeleft), ("key_straferight", &mut self.key_straferight),
            ("key_fire", &mut self.key_fire), ("key_use", &mut self.key_use), ("key_strafe", &mut self.key_strafe), ("key_speed", &mut self.key_speed),
            ("key_pause", &mut self.key_pause), ("key_spy", &mut self.key_spy), ("key_demo_quit", &mut self.key_demo_quit),
            ("key_weapon1", w1), ("key_weapon2", w2), ("key_weapon3", w3), ("key_weapon4", w4),
            ("key_weapon5", w5), ("key_weapon6", w6), ("key_weapon7", w7), ("key_weapon8", w8),
            ("key_prevweapon", &mut self.key_prevweapon), ("key_nextweapon", &mut self.key_nextweapon),
        ]
    }
    fn nums_mut(&mut self) -> Vec<(&'static str, &mut i32)> {
        vec![
            ("mouse_sensitivity", &mut self.mouse_sensitivity), ("sfx_volume", &mut self.sfx_volume), ("music_volume", &mut self.music_volume),
            ("show_messages", &mut self.show_messages), ("use_mouse", &mut self.use_mouse),
            ("mouseb_fire", &mut self.mouseb_fire), ("mouseb_strafe", &mut self.mouseb_strafe), ("mouseb_forward", &mut self.mouseb_forward),
            ("use_joystick", &mut self.use_joystick), ("joyb_fire", &mut self.joyb_fire), ("joyb_strafe", &mut self.joyb_strafe),
            ("joyb_use", &mut self.joyb_use), ("joyb_speed", &mut self.joyb_speed), ("screenblocks", &mut self.screenblocks),
            ("detaillevel", &mut self.detaillevel), ("snd_channels", &mut self.snd_channels), ("usegamma", &mut self.usegamma),
            ("mouseb_speed", &mut self.mouseb_speed), ("mouseb_use", &mut self.mouseb_use),
            ("mouseb_prevweapon", &mut self.mouseb_prevweapon), ("mouseb_nextweapon", &mut self.mouseb_nextweapon),
        ]
    }

    pub fn load(path: &str) -> Settings {
        let mut s = Settings::default();
        let Ok(text) = std::fs::read(path) else { return s };
        let text = String::from_utf8_lossy(&text).to_string();
        for line in text.lines() {
            let line = line.trim_end_matches(|c: char| c.is_control() || c == ' ');
            let mut it = line.splitn(2, |c: char| c.is_whitespace());
            let (Some(name), Some(val)) = (it.next(), it.next()) else { continue };
            let val = val.trim();
            if val.is_empty() { continue; }
            if let Some(i) = name.strip_prefix("chatmacro").and_then(|d| d.parse::<usize>().ok()) {
                if i < 10 { s.chatmacros[i] = val.trim_matches('"').to_string(); }
                continue;
            }
            let Some(n) = parse_num(val) else { continue };
            let mut done = false;
            for (k, r) in s.keys_mut() {
                if k == name { *r = scan_to_key(n).unwrap_or(-1); done = true; }
            }
            if done { continue; }
            for (k, r) in s.nums_mut() { if k == name { *r = n; } }
        }
        s.sfx_volume = s.sfx_volume.clamp(0, 15);
        s.music_volume = s.music_volume.clamp(0, 15);
        s.usegamma = s.usegamma.clamp(0, 4);
        s.screenblocks = s.screenblocks.clamp(3, 11);
        s.snd_channels = s.snd_channels.clamp(1, 32);
        s
    }

    pub fn save(&self, path: &str) {
        let mut c = self.clone();
        let mut out = String::new();
        let mut line = |name: &str, v: String| {
            out.push_str(name);
            let pad = 30usize.saturating_sub(name.len()).max(1);
            out.push_str(&" ".repeat(pad));
            out.push_str(&v);
            out.push('\n');
        };
        for (k, r) in c.nums_mut() { line(k, r.to_string()); }
        for (k, r) in c.keys_mut() { line(k, key_to_scan(*r).to_string()); }
        for (i, m) in self.chatmacros.iter().enumerate() { line(&format!("chatmacro{}", i), format!("\"{}\"", m)); }
        let _ = std::fs::write(path, out);
    }
}
