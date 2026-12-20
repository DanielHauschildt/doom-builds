//! State and logic of the screens drawn over the game (chapter 10):
//! status bar, messages and chat, automap, menus, intermission, finale.
pub mod stbar;
pub mod hud;
pub mod automap;
pub mod menu;
pub mod wi;
pub mod finale;

#[derive(Clone, Default)]
pub struct Ui {
    pub st: stbar::StatusBar,
    pub hu: hud::Hud,
    pub am: automap::Automap,
    pub menu: menu::Menu,
    pub wi: wi::Intermission,
    pub f: finale::Finale,
    /// a changed view size or detail waits for the next picture
    pub setsizeneeded: bool,
    /// the next picture begins with a melt (finale end picture, cast)
    pub wipe_force: bool,
}

/// Real time in tics (35 per second), from the sound clock.
pub fn real_tics(g: &crate::game::Game) -> i64 {
    (g.sound.clock_ms * 35 / 1000) as i64
}
