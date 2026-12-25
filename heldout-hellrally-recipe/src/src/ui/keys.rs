//! Key codes of the engine (as in the original: ASCII for printable keys).
pub const RIGHT: i32 = 0xae;
pub const LEFT: i32 = 0xac;
pub const UP: i32 = 0xad;
pub const DOWN: i32 = 0xaf;
pub const ESCAPE: i32 = 27;
pub const ENTER: i32 = 13;
pub const TAB: i32 = 9;
pub const BACKSPACE: i32 = 127;
pub const PAUSE: i32 = 0xff;
pub const F1: i32 = 0x80 + 0x3b;
pub const F2: i32 = 0x80 + 0x3c;
pub const F3: i32 = 0x80 + 0x3d;
pub const F4: i32 = 0x80 + 0x3e;
pub const F5: i32 = 0x80 + 0x3f;
pub const F6: i32 = 0x80 + 0x40;
pub const F7: i32 = 0x80 + 0x41;
pub const F8: i32 = 0x80 + 0x42;
pub const F9: i32 = 0x80 + 0x43;
pub const F10: i32 = 0x80 + 0x44;
pub const F11: i32 = 0x80 + 0x57;
pub const F12: i32 = 0x80 + 0x58;
pub const RSHIFT: i32 = 0x80 + 0x36;
pub const RCTRL: i32 = 0x80 + 0x1d;
pub const RALT: i32 = 0x80 + 0x38;
pub const MINUS: i32 = b'-' as i32;
pub const EQUALS: i32 = b'=' as i32;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    /// buttons bitmask (1 left, 2 right, 4 middle), movement right and forward
    Mouse { buttons: i32, dx: i32, dy: i32 },
    Quit,
}
