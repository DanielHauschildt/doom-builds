//! SDL scancodes to the keyboard numbers of chapter 01 §8.1 (PC scan code set 1, by key position).
use sdl2::keyboard::Scancode as S;

pub fn scan_code(s: S) -> Option<u8> {
    Some(match s {
        S::Escape => 1,
        S::Num1 => 2, S::Num2 => 3, S::Num3 => 4, S::Num4 => 5, S::Num5 => 6,
        S::Num6 => 7, S::Num7 => 8, S::Num8 => 9, S::Num9 => 10, S::Num0 => 11,
        S::Minus => 12, S::Equals => 13, S::Backspace => 14, S::Tab => 15,
        S::Q => 16, S::W => 17, S::E => 18, S::R => 19, S::T => 20, S::Y => 21, S::U => 22, S::I => 23, S::O => 24, S::P => 25,
        S::LeftBracket => 26, S::RightBracket => 27, S::Return | S::KpEnter => 28,
        // both Ctrl keys count as one (§2.1)
        S::LCtrl | S::RCtrl => 29,
        S::A => 30, S::S => 31, S::D => 32, S::F => 33, S::G => 34, S::H => 35, S::J => 36, S::K => 37, S::L => 38,
        S::Semicolon => 39, S::Apostrophe => 40, S::Grave => 41,
        // both Shift keys are one key, written as 54
        S::LShift | S::RShift => 54,
        S::Backslash | S::NonUsBackslash => 43,
        S::Z => 44, S::X => 45, S::C => 46, S::V => 47, S::B => 48, S::N => 49, S::M => 50,
        S::Comma => 51, S::Period => 52, S::Slash | S::KpDivide => 53,
        S::KpMultiply => 55,
        S::LAlt | S::RAlt => 56,
        S::Space => 57, S::CapsLock => 58,
        S::F1 => 59, S::F2 => 60, S::F3 => 61, S::F4 => 62, S::F5 => 63, S::F6 => 64, S::F7 => 65, S::F8 => 66, S::F9 => 67, S::F10 => 68,
        S::Pause => 69, S::ScrollLock => 70,
        // gray keys share the numbers of the keypad keys at the same place (the original ignored the E0 prefix)
        S::Home | S::Kp7 => 71, S::Up | S::Kp8 => 72, S::PageUp | S::Kp9 => 73,
        S::KpMinus => 74, S::Left | S::Kp4 => 75, S::Kp5 => 76, S::Right | S::Kp6 => 77, S::KpPlus => 78,
        S::End | S::Kp1 => 79, S::Down | S::Kp2 => 80, S::PageDown | S::Kp3 => 81,
        S::Insert | S::Kp0 => 82, S::Delete | S::KpPeriod => 83,
        S::F11 => 87, S::F12 => 88, S::PrintScreen => 126,
        _ => return None,
    })
}
