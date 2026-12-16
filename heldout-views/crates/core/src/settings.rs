//! Chapter 01 §8: settings, and the numbers of keys.
/// Key numbers inside the program: small letters and signs are their character, the rest is below.
pub const KEY_TAB: i32 = 9;
pub const KEY_ENTER: i32 = 13;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_LEFT: i32 = 172;
pub const KEY_UP: i32 = 173;
pub const KEY_RIGHT: i32 = 174;
pub const KEY_DOWN: i32 = 175;
pub const KEY_CTRL: i32 = 157;
pub const KEY_SHIFT: i32 = 182;
pub const KEY_ALT: i32 = 184;
pub const KEY_CAPS: i32 = 186;
pub const KEY_F1: i32 = 187;
pub const KEY_F2: i32 = 188;
pub const KEY_F3: i32 = 189;
pub const KEY_F4: i32 = 190;
pub const KEY_F5: i32 = 191;
pub const KEY_F6: i32 = 192;
pub const KEY_F7: i32 = 193;
pub const KEY_F8: i32 = 194;
pub const KEY_F9: i32 = 195;
pub const KEY_F10: i32 = 196;
pub const KEY_F11: i32 = 215;
pub const KEY_F12: i32 = 216;
pub const KEY_HOME: i32 = 199;
pub const KEY_PGUP: i32 = 201;
pub const KEY_END: i32 = 207;
pub const KEY_PGDN: i32 = 209;
pub const KEY_INS: i32 = 210;
pub const KEY_DEL: i32 = 211;
pub const KEY_PAUSE: i32 = 255;
pub const KEY_SCROLL: i32 = 198;
pub const KEY_PRINT: i32 = 217;
pub const KEY_PAD5: i32 = 218;
pub const KEY_PADPLUS: i32 = 219;
pub const KEY_PADMUL: i32 = 220;

/// Scan codes 0 to 127 as key numbers, 0 for none.
const SCAN: [i32; 128] = {
    let mut t = [0i32; 128];
    let rows: [(usize, &[u8]); 4] = [(2, b"1234567890-="), (16, b"qwertyuiop[]"), (30, b"asdfghjkl;'`"), (43, b"\\zxcvbnm,./")];
    let mut r = 0;
    while r < 4 {
        let mut i = 0;
        while i < rows[r].1.len() {
            t[rows[r].0 + i] = rows[r].1[i] as i32;
            i += 1;
        }
        r += 1;
    }
    let rest = [
        (1, KEY_ESCAPE), (14, KEY_BACKSPACE), (15, KEY_TAB), (28, KEY_ENTER), (29, KEY_CTRL), (42, KEY_SHIFT), (54, KEY_SHIFT),
        (55, KEY_PADMUL), (56, KEY_ALT), (57, 32), (58, KEY_CAPS), (59, KEY_F1), (60, KEY_F2), (61, KEY_F3), (62, KEY_F4), (63, KEY_F5),
        (64, KEY_F6), (65, KEY_F7), (66, KEY_F8), (67, KEY_F9), (68, KEY_F10), (69, KEY_PAUSE), (70, KEY_SCROLL), (71, KEY_HOME),
        (72, KEY_UP), (73, KEY_PGUP), (74, 45), (75, KEY_LEFT), (76, KEY_PAD5), (77, KEY_RIGHT), (78, KEY_PADPLUS), (79, KEY_END),
        (80, KEY_DOWN), (81, KEY_PGDN), (82, KEY_INS), (83, KEY_DEL), (87, KEY_F11), (88, KEY_F12), (126, KEY_PRINT),
    ];
    let mut i = 0;
    while i < rest.len() {
        t[rest[i].0] = rest[i].1;
        i += 1;
    }
    t
};
fn to_scan(key: i32) -> i32 {
    match key {
        0 => 0,
        KEY_SHIFT => 54,
        45 => 12,
        _ => SCAN.iter().position(|&k| k == key).unwrap_or(0) as i32,
    }
}

macro_rules! settings {
    ($($n:ident $k:ident $d:expr;)*) => {
        #[derive(Clone, Debug)]
        pub struct Settings { $(pub $n: i32,)* pub chatmacro: [String; 10] }
        impl Default for Settings {
            fn default() -> Self {
                Settings { $($n: $d,)* chatmacro: std::array::from_fn(|i| crate::tables::TEXTS.iter().find(|t| t.0 == format!("chat macro {i}")).map_or(String::new(), |t| t.1.to_string())) }
            }
        }
        impl Settings {
            fn field(&mut self, name: &str) -> Option<(&mut i32, bool)> {
                match name { $(stringify!($n) => Some((&mut self.$n, stringify!($k) == "key")),)* _ => None }
            }
            fn all(&self) -> Vec<(&'static str, i32, bool)> { vec![$((stringify!($n), self.$n, stringify!($k) == "key"),)*] }
        }
    };
}
settings! {
    mouse_sensitivity num 5;
    sfx_volume num 8;
    music_volume num 8;
    show_messages num 1;
    key_right key KEY_RIGHT;
    key_left key KEY_LEFT;
    key_up key KEY_UP;
    key_down key KEY_DOWN;
    key_strafeleft key 44;
    key_straferight key 46;
    key_fire key KEY_CTRL;
    key_use key 32;
    key_strafe key KEY_ALT;
    key_speed key KEY_SHIFT;
    use_mouse num 1;
    mouseb_fire num 0;
    mouseb_strafe num 1;
    mouseb_forward num 2;
    use_joystick num 0;
    joyb_fire num 0;
    joyb_strafe num 1;
    joyb_use num 3;
    joyb_speed num 2;
    screenblocks num 9;
    detaillevel num 0;
    snd_channels num 8;
    usegamma num 0;
    snd_pitchshift num 0;
    mouseb_speed num 3;
    mouseb_strafeleft num -1;
    mouseb_straferight num -1;
    mouseb_turnleft num -1;
    mouseb_turnright num -1;
    mouseb_backward num -1;
    mouseb_use num -1;
    mouseb_prevweapon num -1;
    mouseb_nextweapon num -1;
    joyb_strafeleft num -1;
    joyb_straferight num -1;
    joyb_prevweapon num -1;
    joyb_nextweapon num -1;
    dclick_use num 1;
    key_pause key KEY_PAUSE;
    key_spy key KEY_F12;
    key_demo_quit key 113;
    key_weapon1 key 49;
    key_weapon2 key 50;
    key_weapon3 key 51;
    key_weapon4 key 52;
    key_weapon5 key 53;
    key_weapon6 key 54;
    key_weapon7 key 55;
    key_weapon8 key 56;
    key_prevweapon key 0;
    key_nextweapon key 0;
}
impl Settings {
    pub fn read(&mut self, text: &str) {
        for l in text.lines() {
            let l = l.trim_end_matches(|c: char| !(' '..='~').contains(&c));
            let Some((name, v)) = l.split_once(|c: char| c.is_ascii_whitespace()) else { continue };
            let v = v.trim_start();
            if v.is_empty() {
                continue;
            }
            if let Some(n) = name.strip_prefix("chatmacro").and_then(|n| n.parse::<usize>().ok()).filter(|&n| n < 10) {
                self.chatmacro[n] = v.trim_start_matches('"').trim_end_matches('"').to_string();
                continue;
            }
            let n = number(v);
            if let Some((f, key)) = self.field(name) {
                *f = if key { SCAN.get(n as usize).copied().unwrap_or(0) } else { n };
            }
        }
        self.sfx_volume = self.sfx_volume.clamp(0, 15);
        self.music_volume = self.music_volume.clamp(0, 15);
        self.screenblocks = self.screenblocks.clamp(3, 11);
        self.detaillevel = self.detaillevel.clamp(0, 1);
        self.usegamma = self.usegamma.clamp(0, 4);
        self.mouse_sensitivity = self.mouse_sensitivity.clamp(0, 1000);
    }
    pub fn write(&self) -> String {
        let mut s = String::new();
        for (n, v, key) in self.all() {
            s += &format!("{n:<29} {}\n", if key { to_scan(v) } else { v });
        }
        for (i, m) in self.chatmacro.iter().enumerate() {
            s += &format!("{:<29} \"{m}\"\n", format!("chatmacro{i}"));
        }
        s
    }
}
/// Decimal, hexadecimal after 0x, octal after a leading 0.
pub fn number(s: &str) -> i32 {
    let s = s.trim();
    let (neg, s) = match s.strip_prefix('-') { Some(r) => (true, r), None => (false, s.strip_prefix('+').unwrap_or(s)) };
    let (radix, d) = if let Some(r) = s.strip_prefix("0x").or(s.strip_prefix("0X")) { (16, r) } else if s.len() > 1 && s.starts_with('0') { (8, &s[1..]) } else { (10, s) };
    let mut n = 0i64;
    for c in d.chars() {
        let Some(v) = c.to_digit(radix) else { break };
        n = (n * radix as i64 + v as i64).min(1 << 40);
    }
    (if neg { -n } else { n }) as i32
}
