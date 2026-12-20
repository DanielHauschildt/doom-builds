//! Input reports (chapter 01 §2.1). Keys use the codes below: printable
//! keys are their lower-case ASCII code, others have codes of their own.
pub const KEY_RIGHTARROW: i32 = 0xae;
pub const KEY_LEFTARROW: i32 = 0xac;
pub const KEY_UPARROW: i32 = 0xad;
pub const KEY_DOWNARROW: i32 = 0xaf;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_TAB: i32 = 9;
pub const KEY_F1: i32 = 0x80 + 0x3b;
pub const KEY_F2: i32 = 0x80 + 0x3c;
pub const KEY_F3: i32 = 0x80 + 0x3d;
pub const KEY_F4: i32 = 0x80 + 0x3e;
pub const KEY_F5: i32 = 0x80 + 0x3f;
pub const KEY_F6: i32 = 0x80 + 0x40;
pub const KEY_F7: i32 = 0x80 + 0x41;
pub const KEY_F8: i32 = 0x80 + 0x42;
pub const KEY_F9: i32 = 0x80 + 0x43;
pub const KEY_F10: i32 = 0x80 + 0x44;
pub const KEY_F11: i32 = 0x80 + 0x57;
pub const KEY_F12: i32 = 0x80 + 0x58;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_EQUALS: i32 = 0x3d;
pub const KEY_MINUS: i32 = 0x2d;
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
pub const KEY_CAPSLOCK: i32 = 0x80 + 0x3a;
pub const KEY_SCRLCK: i32 = 0x80 + 0x46;
pub const KEY_HOME: i32 = 0x80 + 0x47;
pub const KEY_PGUP: i32 = 0x80 + 0x49;
pub const KEY_END: i32 = 0x80 + 0x4f;
pub const KEY_PGDN: i32 = 0x80 + 0x51;
pub const KEY_INS: i32 = 0x80 + 0x52;
pub const KEY_DEL: i32 = 0x80 + 0x53;
pub const KEY_KP5: i32 = 0x80 + 0x4c;
pub const KEY_KPSTAR: i32 = 0x80 + 0x37;
pub const KEY_KPPLUS: i32 = 0x80 + 0x4e;
pub const KEY_KPMINUS: i32 = 0x80 + 0x4a;
pub const KEY_PRTSCR: i32 = 0x80 + 0x7e;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    /// buttons held (bit 0 left, 1 right, 2 middle, ...), movement right and forward
    Mouse { buttons: i32, dx: i32, dy: i32 },
    Joystick { buttons: i32, x: i32, y: i32, strafe: i32 },
    /// the window was closed
    Quit,
}

/// Scan code (chapter 01 §8.1) to key code.
pub fn scancode_to_key(sc: i32) -> i32 {
    const ROW1: &[u8] = b"1234567890-=";
    const ROW2: &[u8] = b"qwertyuiop[]";
    const ROW3: &[u8] = b"asdfghjkl;'`";
    const ROW4: &[u8] = b"\\zxcvbnm,./";
    match sc {
        1 => KEY_ESCAPE,
        2..=13 => ROW1[(sc - 2) as usize] as i32,
        14 => KEY_BACKSPACE,
        15 => KEY_TAB,
        16..=27 => ROW2[(sc - 16) as usize] as i32,
        28 => KEY_ENTER,
        29 => KEY_RCTRL,
        30..=41 => ROW3[(sc - 30) as usize] as i32,
        42 | 54 => KEY_RSHIFT,
        43..=53 => ROW4[(sc - 43) as usize] as i32,
        55 => KEY_KPSTAR,
        56 => KEY_RALT,
        57 => b' ' as i32,
        58 => KEY_CAPSLOCK,
        59..=68 => KEY_F1 + (sc - 59),
        69 => KEY_PAUSE,
        70 => KEY_SCRLCK,
        71 => KEY_HOME,
        72 => KEY_UPARROW,
        73 => KEY_PGUP,
        74 => KEY_KPMINUS,
        75 => KEY_LEFTARROW,
        76 => KEY_KP5,
        77 => KEY_RIGHTARROW,
        78 => KEY_KPPLUS,
        79 => KEY_END,
        80 => KEY_DOWNARROW,
        81 => KEY_PGDN,
        82 => KEY_INS,
        83 => KEY_DEL,
        87 => KEY_F11,
        88 => KEY_F12,
        126 => KEY_PRTSCR,
        _ => -1,
    }
}

/// Key code to scan code, for writing the settings.
pub fn key_to_scancode(key: i32) -> i32 {
    for sc in 0..128 {
        if sc == 42 {
            continue;
        }
        if scancode_to_key(sc) == key {
            return sc;
        }
    }
    0
}
