//! Menus, input, settings, messages, status bar, automap, intermission, finale (chapters 01 §2/§8/§9, 10).
//! Logic only; drawing lives in `crate::render`. No SDL here.
pub mod automap;
pub mod config;
pub mod finale;
pub mod hud;
pub mod input;
pub mod intermission;
pub mod menu;
pub mod stbar;

/// Keyboard numbers (scan codes) of chapter 01 §8.1. Keys without a number there use 128 + something.
pub mod keys {
    pub const ESCAPE: i32 = 1;
    pub const MINUS: i32 = 12;
    pub const EQUALS: i32 = 13;
    pub const BACKSPACE: i32 = 14;
    pub const TAB: i32 = 15;
    pub const ENTER: i32 = 28;
    pub const CTRL: i32 = 29;
    pub const SHIFT: i32 = 54;
    pub const ALT: i32 = 56;
    pub const SPACE: i32 = 57;
    pub const CAPSLOCK: i32 = 58;
    pub const F1: i32 = 59; // F1..F10 = 59..68
    pub const PAUSE: i32 = 69;
    pub const SCROLLLOCK: i32 = 70;
    pub const HOME: i32 = 71;
    pub const UP: i32 = 72;
    pub const PGUP: i32 = 73;
    pub const KP_MINUS: i32 = 74;
    pub const LEFT: i32 = 75;
    pub const KP_5: i32 = 76;
    pub const RIGHT: i32 = 77;
    pub const KP_PLUS: i32 = 78;
    pub const END: i32 = 79;
    pub const DOWN: i32 = 80;
    pub const PGDN: i32 = 81;
    pub const INSERT: i32 = 82;
    pub const DELETE: i32 = 83;
    pub const F11: i32 = 87;
    pub const F12: i32 = 88;
    pub const PRINTSCREEN: i32 = 126;
    /// unshifted US characters of scan codes 0..=127 (0 = none)
    pub fn ascii(code: i32) -> u8 {
        const ROW: &[(i32, &[u8])] = &[
            (2, b"1234567890-="),
            (16, b"qwertyuiop[]"),
            (30, b"asdfghjkl;'`"),
            (43, b"\\zxcvbnm,./"),
        ];
        for (start, s) in ROW {
            if code >= *start && code < start + s.len() as i32 {
                return s[(code - start) as usize];
            }
        }
        match code {
            57 => b' ',
            55 => b'*',
            28 => 13,
            14 => 8,
            15 => 9,
            1 => 27,
            _ => 0,
        }
    }
    /// the code of an unshifted US character, or None
    pub fn from_ascii(c: u8) -> Option<i32> {
        (0..128).find(|&k| ascii(k) == c.to_ascii_lowercase() && c != 0)
    }
}

/// A report from keyboard, mouse or joystick (chapter 01 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// key number (see `keys`), and the character typed with shift applied (0 if none)
    KeyDown { code: i32, ch: u8 },
    KeyUp { code: i32 },
    /// buttons bit 0 left, 1 right, 2 middle, ...; movement right and forward
    Mouse { buttons: i32, dx: i32, dy: i32 },
    Joystick { buttons: i32, x: i32, y: i32 },
}

#[derive(Debug, Default, Clone)]
pub struct UiState {
    pub menu: menu::MenuState,
    pub hud: hud::HudState,
    pub input: input::InputState,
    pub cfg: config::Config,
    pub st: stbar::StState,
    pub am: automap::AmState,
    pub wi: intermission::WiState,
    pub fin: finale::FinState,
}
