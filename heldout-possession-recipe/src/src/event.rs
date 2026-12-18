//! Reports from keyboard, mouse and joystick (chapter 01 §2.1), already translated by the platform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// scan code (chapter 01 §8.1) and the unshifted character (0 if none)
    KeyDown(u8, u8),
    KeyUp(u8, u8),
    /// buttons held (bit 0 left, 1 right, 2 middle, ...), movement right and forward
    Mouse(u8, i32, i32),
    /// buttons held, x and y axis (-1, 0, 1)
    Joystick(u8, i32, i32),
}
