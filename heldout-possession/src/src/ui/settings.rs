//! Settings of chapter 01 §8 (+ VARIANT `key_possess`). The integrator loads/saves them; keys are held as
//! key codes of `event.rs` here, `scancode_to_key`/`key_to_scancode` convert for the file.
use crate::event::*;

#[derive(Clone, Debug)]
pub struct Settings {
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: i32,
    pub key_right: i32,
    pub key_left: i32,
    pub key_up: i32,
    pub key_down: i32,
    pub key_strafeleft: i32,
    pub key_straferight: i32,
    pub key_fire: i32,
    pub key_use: i32,
    pub key_strafe: i32,
    pub key_speed: i32,
    /// VARIANT §2: the possess key, default `q` (113)
    pub key_possess: i32,
    pub use_mouse: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub use_joystick: i32,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
    // further controls (§8.2)
    pub mouseb_speed: i32,
    pub mouseb_strafeleft: i32,
    pub mouseb_straferight: i32,
    pub mouseb_turnleft: i32,
    pub mouseb_turnright: i32,
    pub mouseb_backward: i32,
    pub mouseb_use: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub joyb_strafeleft: i32,
    pub joyb_straferight: i32,
    pub joyb_prevweapon: i32,
    pub joyb_nextweapon: i32,
    pub dclick_use: i32,
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapon: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
}

impl Default for Settings {
    fn default() -> Self {
        let m = ["No", "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", "Help!", "You suck!", "Next time, scumbag...", "Come here!", "I'll take care of it.", "Yes"];
        Settings {
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            show_messages: 1,
            key_right: KEY_RIGHTARROW,
            key_left: KEY_LEFTARROW,
            key_up: KEY_UPARROW,
            key_down: KEY_DOWNARROW,
            key_strafeleft: b',' as i32,
            key_straferight: b'.' as i32,
            key_fire: KEY_RCTRL,
            key_use: b' ' as i32,
            key_strafe: KEY_RALT,
            key_speed: KEY_RSHIFT,
            key_possess: b'q' as i32,
            use_mouse: 1,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            use_joystick: 0,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            screenblocks: 9,
            detaillevel: 0,
            snd_channels: 8,
            usegamma: 0,
            chatmacros: m.map(|s| s.to_string()),
            mouseb_speed: 3,
            mouseb_strafeleft: -1,
            mouseb_straferight: -1,
            mouseb_turnleft: -1,
            mouseb_turnright: -1,
            mouseb_backward: -1,
            mouseb_use: -1,
            mouseb_prevweapon: -1,
            mouseb_nextweapon: -1,
            joyb_strafeleft: -1,
            joyb_straferight: -1,
            joyb_prevweapon: -1,
            joyb_nextweapon: -1,
            dclick_use: 1,
            key_pause: KEY_PAUSE,
            key_spy: KEY_F12,
            key_demo_quit: b'q' as i32,
            key_weapon: [b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8'].map(|c| c as i32),
            key_prevweapon: -1,
            key_nextweapon: -1,
        }
    }
}

/// Keyboard number of the settings file (ch01 §8.1) to key code; None = "no key".
pub fn scancode_to_key(sc: i32) -> Option<i32> {
    const ROW: &[u8] = b"\x001234567890-=\x00\x00qwertyuiop[]\x00\x00asdfghjkl;'`\x00\\zxcvbnm,./";
    let k = match sc {
        1 => KEY_ESCAPE,
        14 => KEY_BACKSPACE,
        15 => KEY_TAB,
        28 => KEY_ENTER,
        29 => KEY_RCTRL,
        42 | 54 => KEY_RSHIFT,
        55 => b'*' as i32,
        56 => KEY_RALT,
        57 => b' ' as i32,
        58 => KEY_CAPSLOCK,
        59..=68 => KEY_F1 + (sc - 59),
        69 => KEY_PAUSE,
        70 => KEY_SCRLCK,
        71 => KEY_HOME,
        72 => KEY_UPARROW,
        73 => KEY_PGUP,
        74 => KEY_MINUS,
        75 => KEY_LEFTARROW,
        76 => b'5' as i32,
        77 => KEY_RIGHTARROW,
        78 => b'+' as i32,
        79 => KEY_END,
        80 => KEY_DOWNARROW,
        81 => KEY_PGDN,
        82 => KEY_INS,
        83 => KEY_DEL,
        87 => KEY_F11,
        88 => KEY_F12,
        126 => KEY_PRTSCR,
        s if (2..=53).contains(&s) && ROW[s as usize] != 0 => ROW[s as usize] as i32,
        _ => return None,
    };
    Some(k)
}

/// Key code to keyboard number for writing the settings file (0 if it has none).
pub fn key_to_scancode(key: i32) -> i32 {
    if key == KEY_RSHIFT {
        return 54;
    }
    if key == KEY_MINUS {
        return 12;
    }
    (1..128).find(|&sc| scancode_to_key(sc) == Some(key)).unwrap_or(0)
}
