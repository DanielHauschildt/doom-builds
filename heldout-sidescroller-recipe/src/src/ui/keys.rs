//! Key codes of the original (ASCII for printable keys) and the scan codes of the settings file.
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
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
pub const KEY_CAPSLOCK: i32 = 0x80 + 0x3a;
pub const KEY_SCRLCK: i32 = 0x80 + 0x46;
pub const KEY_HOME: i32 = 0x80 + 0x47;
pub const KEY_END: i32 = 0x80 + 0x4f;
pub const KEY_PGUP: i32 = 0x80 + 0x49;
pub const KEY_PGDN: i32 = 0x80 + 0x51;
pub const KEY_INS: i32 = 0x80 + 0x52;
pub const KEY_DEL: i32 = 0x80 + 0x53;
pub const KEY_PRTSCR: i32 = 0x80 + 0x59;

/// Scan code (chapter 01 §8.1) to key code. None for "no key".
pub fn scan_to_key(sc: i32) -> Option<i32> {
    let row = |s: &str, first: i32| -> Option<i32> { let i = sc - first; s.as_bytes().get(i as usize).map(|&b| b as i32) };
    Some(match sc {
        1 => KEY_ESCAPE,
        2..=11 => return row("1234567890", 2),
        12 => b'-' as i32, 13 => b'=' as i32, 14 => KEY_BACKSPACE, 15 => KEY_TAB,
        16..=25 => return row("qwertyuiop", 16),
        26 => b'[' as i32, 27 => b']' as i32, 28 => KEY_ENTER, 29 => KEY_RCTRL,
        30..=38 => return row("asdfghjkl", 30),
        39 => b';' as i32, 40 => b'\'' as i32, 41 => b'`' as i32, 42 | 54 => KEY_RSHIFT, 43 => b'\\' as i32,
        44..=50 => return row("zxcvbnm", 44),
        51 => b',' as i32, 52 => b'.' as i32, 53 => b'/' as i32, 55 => b'*' as i32, 56 => KEY_RALT, 57 => b' ' as i32,
        58 => KEY_CAPSLOCK, 59..=68 => KEY_F1 + (sc - 59), 69 => KEY_PAUSE, 70 => KEY_SCRLCK, 71 => KEY_HOME, 72 => KEY_UPARROW,
        73 => KEY_PGUP, 74 => b'-' as i32, 75 => KEY_LEFTARROW, 76 => b'5' as i32, 77 => KEY_RIGHTARROW, 78 => b'+' as i32, 79 => KEY_END,
        80 => KEY_DOWNARROW, 81 => KEY_PGDN, 82 => KEY_INS, 83 => KEY_DEL, 87 => KEY_F11, 88 => KEY_F12, 126 => KEY_PRTSCR,
        _ => return None,
    })
}

pub fn key_to_scan(k: i32) -> i32 {
    for sc in 0..128 { if sc == 42 { continue; } if scan_to_key(sc) == Some(k) { return sc; } }
    0
}
