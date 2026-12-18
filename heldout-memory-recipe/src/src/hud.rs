// hu_stuff.c: message line and automap title
use crate::defs::*;
use crate::game::Game;

const HU_MSGTIMEOUT: i32 = 4 * TICRATE;

#[derive(Default)]
pub struct Hud {
    pub message: String,
    pub message_on: bool,
    pub message_counter: i32,
    pub show_messages: bool,
}

impl Game {
    pub fn hu_start(&mut self) {
        self.hu.message_on = false;
        self.hu.message.clear();
        self.hu.message_counter = 0;
    }

    pub fn hu_ticker(&mut self) {
        if self.hu.message_counter > 0 {
            self.hu.message_counter -= 1;
            if self.hu.message_counter == 0 {
                self.hu.message_on = false;
            }
        }
        let pn = self.consoleplayer;
        if let Some(msg) = self.players[pn].message.take() {
            if self.hu.show_messages {
                self.hu.message = msg;
                self.hu.message_on = true;
                self.hu.message_counter = HU_MSGTIMEOUT;
            }
        }
    }

    pub fn level_name(&self) -> String {
        if self.commercial() {
            let m = self.gamemap;
            let n = self.iwad_name.to_ascii_lowercase();
            let key = if n.contains("plutonia") { format!("PHUSTR_{}", m) } else if n.contains("tnt") { format!("THUSTR_{}", m) } else { format!("HUSTR_{}", m) };
            self.s(&key)
        } else {
            self.s(&format!("HUSTR_E{}M{}", self.gameepisode, self.gamemap))
        }
    }

    pub fn hu_drawer(&mut self) {
        if self.hu.message_on {
            let m = self.hu.message.clone();
            self.write_text(0, 0, &m);
        }
        if self.automapactive {
            let name = self.level_name();
            let h = self.patch_size("STCFN065").1 + 1;
            self.write_text(0, 167 - h, &name);
        }
    }
}
