// State of the user interface parts (status bar, messages, automap, menu, intermission, finale).
use crate::defs::GameState;

pub struct Ui {
    pub savegame_slot: i32,
    pub savedescription: String,
    pub want_screenshot: bool,
    pub automap_hides_view: bool,
    pub palette: i32,
    pub menu: crate::menu::MenuState,
    pub chat_on: bool,
    pub inhelpscreens: bool,
    pub inhelpscreensstate: bool,
    pub startplayer: usize,
    pub borderdrawcount: i32,
    pub menuactivestate: bool,
    pub viewactivestate: bool,
    pub oldgamestate: i32,
    pub wi: crate::wi::WiState,
    pub finale: crate::finale::FinaleState,
    pub st: crate::st::StState,
    pub hu: crate::hu::HuState,
    pub am: crate::am::AmState,
}

impl Ui {
    pub fn new() -> Self {
        Ui {
            savegame_slot: -1,
            savedescription: String::new(),
            want_screenshot: false,
            automap_hides_view: false,
            palette: 0,
            menu: crate::menu::MenuState::new(),
            chat_on: false,
            inhelpscreens: false,
            inhelpscreensstate: false,
            startplayer: 0,
            borderdrawcount: 0,
            menuactivestate: false,
            viewactivestate: false,
            oldgamestate: -1,
            wi: crate::wi::WiState::new(),
            finale: crate::finale::FinaleState::new(),
            st: crate::st::StState::new(),
            hu: crate::hu::HuState::new(),
            am: crate::am::AmState::new(),
        }
    }
    pub fn palette_reset(&mut self) {}
    pub fn on_level_start(&mut self, _gs: GameState) {}
}
