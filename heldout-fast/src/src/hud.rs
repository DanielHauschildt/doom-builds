// Messages (spec 10 §2) - logic part
use crate::game::Game;

#[derive(Clone, Default)]
pub struct HudState { pub message: Option<String>, pub message_counter: i32, pub message_on: bool, pub message_nottobefuckedwith: bool, pub message_dontfuckwithme: bool }

impl Game {
    pub fn hu_start(&mut self) {
        self.hud.message_on = false;
        self.hud.message = None;
    }
    pub fn hu_ticker(&mut self) {
        if self.hud.message_counter > 0 {
            self.hud.message_counter -= 1;
            if self.hud.message_counter == 0 { self.hud.message_on = false; }
        }
        let cp = self.consoleplayer;
        if let Some(m) = self.players[cp].message.take() {
            self.hud.message = Some(m);
            self.hud.message_on = true;
            self.hud.message_counter = 4 * 35;
        }
    }
    pub fn level_started_hook(&mut self) {}
}
