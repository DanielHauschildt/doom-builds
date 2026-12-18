// Messages and map title (spec chapter 10 §2). Chat exists only in network games, which aren't supported.
use crate::game::*;

pub struct HuState {
    pub message_on: bool,
    pub message_counter: i32,
    pub protected: bool,
    pub priority_waiting: bool,
    pub showmessages: bool,
    pub line: String,
    pub lastmessage: String,
    pub title: String,
    pub font_height: i32,
}

impl Default for HuState {
    fn default() -> Self {
        HuState {
            message_on: false,
            message_counter: 0,
            protected: false,
            priority_waiting: false,
            showmessages: true,
            line: String::new(),
            lastmessage: String::new(),
            title: String::new(),
            font_height: 7,
        }
    }
}

impl Game {
    pub fn hu_init(&mut self) {
        if let Some(l) = self.wad.check_num_for_name("STCFN033") {
            self.ui.hu.font_height = crate::wad::rd_i16(self.wad.lump(l), 2);
        }
    }

    /// The local player's body was created.
    pub fn hu_start(&mut self) {
        let hu = &mut self.ui.hu;
        hu.message_on = false;
        hu.priority_waiting = false;
        hu.protected = false;
        hu.line.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = None;
        let key = match self.gamemission {
            GameMission::Doom => {
                if self.gameepisode == 5 {
                    "title episode 5".to_string()
                } else {
                    format!("title E{}M{}", self.gameepisode, self.gamemap)
                }
            }
            GameMission::Plutonia => format!("title Plutonia MAP{:02}", self.gamemap),
            GameMission::Tnt => format!("title TNT MAP{:02}", self.gamemap),
            _ => format!("title MAP{:02}", self.gamemap),
        };
        let t = if self.gamemode == GameMode::Commercial && self.gamemap >= 33 { String::new() } else { self.text_by_key(&key) };
        self.ui.hu.title = t;
    }

    /// Gives the local player a message with priority (messages on/off).
    pub fn hu_priority_message(&mut self, msg: String) {
        let cp = self.consoleplayer;
        self.players[cp].message = Some(msg);
        self.ui.hu.priority_waiting = true;
    }

    pub fn hu_ticker(&mut self) {
        let hu = &mut self.ui.hu;
        if hu.message_counter != 0 {
            hu.message_counter -= 1;
            if hu.message_counter == 0 {
                hu.message_on = false;
                hu.protected = false;
            }
        }
        if hu.showmessages || hu.priority_waiting {
            let cp = self.consoleplayer;
            if let Some(m) = self.players[cp].message.clone() {
                if !hu.protected || hu.priority_waiting {
                    hu.line = m.chars().take(80).collect();
                    hu.lastmessage = hu.line.clone();
                    self.players[cp].message = None;
                    hu.message_on = true;
                    hu.message_counter = 140;
                    hu.protected = hu.priority_waiting;
                    hu.priority_waiting = false;
                }
            }
        }
    }

    /// Enter: shows the last message again.
    pub fn hu_show_last(&mut self) {
        let hu = &mut self.ui.hu;
        hu.line = hu.lastmessage.clone();
        hu.message_on = true;
        hu.message_counter = 140;
    }

    /// Draws a text line at (x, y) in the small font (spec 10 §2.1).
    pub fn hu_draw_text(&mut self, x: i32, y: i32, text: &str) {
        let mut x = x;
        for ch in text.chars().take(80) {
            let c = ch.to_ascii_uppercase() as u32;
            if c != b' ' as u32 && (33..=95).contains(&c) {
                let name = format!("STCFN{:03}", c);
                let Some(l) = self.wad.check_num_for_name(&name) else {
                    x += 4;
                    continue;
                };
                let w = crate::wad::rd_i16(self.wad.lump(l), 0);
                if x + w > 320 {
                    break;
                }
                self.video.draw_patch_lump(&self.wad, x, y, l, false);
                x += w;
            } else {
                x += 4;
                if x >= 320 {
                    break;
                }
            }
        }
    }

    pub fn hu_drawer(&mut self) {
        if self.ui.hu.message_on {
            let l = self.ui.hu.line.clone();
            self.hu_draw_text(0, 0, &l);
        }
        if self.automapactive {
            let t = self.ui.hu.title.clone();
            let fh = self.ui.hu.font_height;
            self.hu_draw_text(0, 167 - fh, &t);
        }
    }

    /// Restores the border behind the message and chat lines (spec 10 §0.5).
    pub fn hu_erase(&mut self) {
        let r = &self.rend;
        if self.automapactive || r.viewwindowx == 0 {
            return;
        }
        let fh = self.ui.hu.font_height;
        let (vx, vy, vw, vh) = (r.viewwindowx as usize, r.viewwindowy, r.viewwidth as usize, r.viewheight);
        for line_y in [0, fh + 1] {
            for y in line_y..line_y + fh + 1 {
                if !(0..200).contains(&y) {
                    continue;
                }
                let o = y as usize * 320;
                let v = &mut self.video;
                if y < vy || y >= vy + vh {
                    v.screen[o..o + 320].copy_from_slice(&self.backscreen[o..o + 320]);
                } else {
                    v.screen[o..o + vx].copy_from_slice(&self.backscreen[o..o + vx]);
                    let s = (o + vx + vw).min(o + 320 - vx);
                    v.screen[s..s + vx].copy_from_slice(&self.backscreen[s..s + vx]);
                }
            }
        }
    }
}
