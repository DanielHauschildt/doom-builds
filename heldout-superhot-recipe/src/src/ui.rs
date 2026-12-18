// Presentation state shared by status bar, messages, automap, menus (spec chapter 10).
use crate::game::*;

#[derive(Default)]
pub struct UiState {
    pub screenshot_wanted: bool,
    pub st: crate::stbar::StState,
    pub hu: crate::hud::HuState,
    pub am: crate::automap::AmState,
    pub wi: crate::wi::WiState,
    pub fin: crate::finale::FinState,
    pub menu: crate::menu::MenuState,
    pub deh_names: Vec<(String, String)>,
    pub cheat_override: Vec<(String, Vec<u8>)>,
}

impl Game {
    pub fn ui_init(&mut self) {
        self.st_init();
        self.hu_init();
    }

    pub fn clear_input(&mut self) {
        self.localcmds = Default::default();
    }
}

impl UiState {
    pub fn fin_flat_override(&self, name: &str) -> Option<String> {
        self.deh_names.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
    }
}
