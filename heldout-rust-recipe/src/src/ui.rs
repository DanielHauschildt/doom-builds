//! State of everything drawn besides the 3D view (chapter 10).
use crate::game::*;

#[derive(Default)]
pub struct UiState {
    pub wi: crate::wi::WiData,
    pub finale: crate::finale::FinaleData,
    pub force_wipe: bool,
    pub border_count: i32,
    pub palette_reset: bool,
    pub backscreen: Vec<u8>,
    pub disp: crate::display::DispState,
    pub screenshot_wanted: bool,
    pub st: crate::st::StData,
    pub hu: crate::hu::HuData,
    pub am: crate::am::AmData,
    pub menu: crate::menu::MenuData,
}

impl UiState {
    pub fn level_start(&mut self) {}
    pub fn menu_inhelp(&self) -> bool { self.menu.inhelp }
}

impl Game {}
