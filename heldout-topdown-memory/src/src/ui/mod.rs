//! Everything around the level: menus, messages, status bar, intermission, finale, automap,
//! the melt. Drawn on the 320 x 200 screen, doubled. No SDL2 here.

pub mod automap;
pub mod finale;
pub mod hud;
pub mod menu;
pub mod stbar;
pub mod wi;
pub mod wipe;

/// Key codes as in the original game: lower case ASCII for letters and digits, these for others.
pub mod keys {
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
    pub const KEY_LALT: i32 = KEY_RALT;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    /// buttons: bit 0 left, bit 1 right, bit 2 middle; dx, dy as in the original (dy > 0 is up)
    Mouse { buttons: i32, dx: i32, dy: i32 },
    /// buttons, x axis (-1, 0, 1), y axis (-1 up, 0, 1 down)
    Joystick { buttons: i32, x: i32, y: i32 },
}

/// Settings of this computer (the config file), shared by the menu and the rest.
#[derive(Clone, Debug)]
pub struct Settings {
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: bool,
    pub screenblocks: i32,
    pub detail_low: bool,
    pub usegamma: i32,
    /// index into the zoom sizes 3/8, 1/2, 3/4 (default 1)
    pub zoom: usize,
    pub key_right: i32,
    pub key_left: i32,
    pub key_up: i32,
    pub key_down: i32,
    pub key_strafeleft: i32,
    pub key_straferight: i32,
    pub key_aimup: i32,
    pub key_aimdown: i32,
    pub key_aimleft: i32,
    pub key_aimright: i32,
    pub key_fire: i32,
    pub key_use: i32,
    pub key_strafe: i32,
    pub key_speed: i32,
    pub key_view: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub use_mouse: bool,
    pub use_joystick: bool,
    pub chat_macros: [String; 10],
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            show_messages: true,
            screenblocks: 10,
            detail_low: false,
            usegamma: 0,
            zoom: 1,
            key_right: 'd' as i32,
            key_left: 'a' as i32,
            key_up: 'w' as i32,
            key_down: 's' as i32,
            key_strafeleft: ',' as i32,
            key_straferight: '.' as i32,
            key_aimup: keys::KEY_UPARROW,
            key_aimdown: keys::KEY_DOWNARROW,
            key_aimleft: keys::KEY_LEFTARROW,
            key_aimright: keys::KEY_RIGHTARROW,
            key_fire: keys::KEY_RCTRL,
            key_use: ' ' as i32,
            key_strafe: keys::KEY_RALT,
            key_speed: keys::KEY_RSHIFT,
            key_view: keys::KEY_BACKSPACE,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            use_mouse: true,
            use_joystick: false,
            chat_macros: Default::default(),
        }
    }
}

/// Requests from the user interface to the program around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Quit,
    /// D_StartTitle: end the game and go back to the title loop
    StartTitle,
    /// the gamma level changed (settings.usegamma)
    GammaChanged,
    /// take a screenshot
    Screenshot,
}

/// Shared state of the user interface that several parts read.
#[derive(Default)]
pub struct UiShared {
    pub menuactive: bool,
    pub automapactive: bool,
    pub chat_on: bool,
    /// a message box (question) of the menu is open
    pub message_box: bool,
    pub requests: Vec<Request>,
    /// "inhelpscreens": a help page of the menu covers the screen
    pub inhelpscreens: bool,
}
