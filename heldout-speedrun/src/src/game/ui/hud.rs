//! Messages and chat (chapter 10 §2).
use crate::game::defs::*;
use crate::game::event::*;
use crate::game::sound::sfx;
use crate::game::{Game, GameMission, GameMode, GameVersion};
use std::collections::VecDeque;

pub const HU_MAXLINELENGTH: usize = 80;
pub const HU_MSGTIMEOUT: i32 = 140;
pub const HU_BROADCAST: u8 = 5;
const QUEUESIZE: usize = 128;

#[derive(Clone, Default)]
pub struct Hud {
    /// the line of the message (the last one shown)
    pub message_line: String,
    pub message_on: bool,
    pub message_counter: i32,
    /// shown message is protected
    pub nottobefuckedwith: bool,
    /// waiting message has priority
    pub dontfuckwithme: bool,
    pub chat_on: bool,
    pub chat_line: String,
    pub map_title: String,
    pub shiftdown: bool,
    pub altdown: bool,
    pub chat_queue: VecDeque<u8>,
    pub chat_dest: [u8; MAXPLAYERS],
    pub inputbuffer: [String; MAXPLAYERS],
    pub num_nobrainers: i32,
}

fn shiftxform(c: u8) -> u8 {
    match c {
        b'\'' => b'"',
        b',' => b'<',
        b'-' => b'_',
        b'.' => b'>',
        b'/' => b'?',
        b'\\' => b'!',
        b'1' => b'!',
        b'2' => b'@',
        b'3' => b'#',
        b'4' => b'$',
        b'5' => b'%',
        b'6' => b'^',
        b'7' => b'&',
        b'8' => b'*',
        b'9' => b'(',
        b'0' => b')',
        b';' => b':',
        b'=' => b'+',
        b'`' => b'\'',
        b'a'..=b'z' => c - 32,
        _ => c,
    }
}

/// Adds a key to a text line as the chat does; false if not used.
fn key_in_line(line: &mut String, ch: i32) -> bool {
    if (b' ' as i32..=b'_' as i32).contains(&ch) {
        if line.len() < HU_MAXLINELENGTH {
            line.push(ch as u8 as char);
        }
        true
    } else if ch == KEY_BACKSPACE {
        line.pop();
        true
    } else {
        ch == KEY_ENTER
    }
}

impl Game {
    pub fn hu_map_title(&self) -> String {
        let key = if self.mode == GameMode::Commercial {
            // one list of Doom II, Plutonia and TNT names; from MAP33 on
            // versions after 1.9 run on into the next game's names
            if self.gamemap < 1 || (self.gamemap > 32 && self.version <= GameVersion::V19) {
                return String::new();
            }
            let base = match self.mission {
                GameMission::Plutonia => 32,
                GameMission::Tnt => 64,
                _ => 0,
            };
            let i = base + self.gamemap - 1;
            match i / 32 {
                0 => format!("title MAP{:02}", i % 32 + 1),
                1 => format!("title Plutonia MAP{:02}", i % 32 + 1),
                2 => format!("title TNT MAP{:02}", i % 32 + 1),
                _ => return String::new(),
            }
        } else if self.gameepisode == 5 {
            "title episode 5".to_string()
        } else if (1..=4).contains(&self.gameepisode) && (1..=9).contains(&self.gamemap) {
            format!("title E{}M{}", self.gameepisode, self.gamemap)
        } else {
            return String::new();
        };
        self.text(&key)
    }

    /// When the local player's body is created.
    pub fn hu_start(&mut self) {
        let title = self.hu_map_title();
        let cp = self.consoleplayer;
        self.players[cp].message = None;
        let hu = &mut self.ui.hu;
        hu.message_on = false;
        hu.message_line.clear();
        hu.nottobefuckedwith = false;
        hu.dontfuckwithme = false;
        hu.chat_on = false;
        hu.chat_line.clear();
        for b in hu.inputbuffer.iter_mut() {
            b.clear();
        }
        hu.map_title = title;
    }

    fn hu_queue_chat_char(&mut self, c: u8) {
        if self.ui.hu.chat_queue.len() >= QUEUESIZE - 1 {
            let cp = self.consoleplayer;
            self.players[cp].message = Some(self.text("chat unsent"));
        } else {
            self.ui.hu.chat_queue.push_back(c);
        }
    }

    /// The next chat letter for a command (chapter 01 §2.5 step 6), 0 if none.
    pub fn hu_dequeue_chat_char(&mut self) -> u8 {
        self.ui.hu.chat_queue.pop_front().unwrap_or(0)
    }

    pub fn hu_ticker(&mut self) {
        let cp = self.consoleplayer;
        let hu = &mut self.ui.hu;
        if hu.message_counter != 0 {
            hu.message_counter -= 1;
            if hu.message_counter == 0 {
                hu.message_on = false;
                hu.nottobefuckedwith = false;
            }
        }
        if self.cfg.show_messages != 0 || hu.dontfuckwithme {
            if self.players[cp].message.is_some() && (!hu.nottobefuckedwith || hu.dontfuckwithme) {
                let m = self.players[cp].message.take().unwrap();
                hu.message_line = m.chars().take(HU_MAXLINELENGTH).collect();
                hu.message_on = true;
                hu.message_counter = HU_MSGTIMEOUT;
                hu.nottobefuckedwith = hu.dontfuckwithme;
                hu.dontfuckwithme = false;
            }
        }
        if self.netgame {
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] || i == cp {
                    continue;
                }
                let c = self.players[i].cmd.chatchar;
                if c == 0 {
                    continue;
                }
                if c <= HU_BROADCAST {
                    self.ui.hu.chat_dest[i] = c;
                } else {
                    let rc = key_in_line(&mut self.ui.hu.inputbuffer[i], c as i32);
                    if rc && c as i32 == KEY_ENTER {
                        let dest = self.ui.hu.chat_dest[i];
                        if !self.ui.hu.inputbuffer[i].is_empty() && (dest as usize == cp + 1 || dest == HU_BROADCAST) {
                            let line = format!("{}{}", self.text(&format!("chat player {}", i)), self.ui.hu.inputbuffer[i]);
                            let hu = &mut self.ui.hu;
                            hu.message_line = line.chars().take(HU_MAXLINELENGTH).collect();
                            hu.nottobefuckedwith = true;
                            hu.message_on = true;
                            hu.message_counter = HU_MSGTIMEOUT;
                            let s = if self.mode == GameMode::Commercial {
                                Some(sfx("radio"))
                            } else if self.version == GameVersion::V12 {
                                None
                            } else {
                                Some(sfx("tink"))
                            };
                            if let Some(s) = s { self.start_sound(None, s); }
                        }
                        self.ui.hu.inputbuffer[i].clear();
                    }
                }
                self.players[i].cmd.chatchar = 0;
            }
        }
    }

    pub fn hu_responder(&mut self, ev: &Event) -> bool {
        let (down, key) = match *ev {
            Event::KeyDown(k) => (true, k),
            Event::KeyUp(k) => (false, k),
            _ => return false,
        };
        if key == KEY_RSHIFT {
            self.ui.hu.shiftdown = down;
            return false;
        }
        if key == KEY_RALT {
            self.ui.hu.altdown = down;
            return false;
        }
        if !down {
            return false;
        }
        let cp = self.consoleplayer;
        let mut eatkey = false;
        if !self.ui.hu.chat_on {
            if key == KEY_ENTER {
                self.ui.hu.message_on = true;
                self.ui.hu.message_counter = HU_MSGTIMEOUT;
                eatkey = true;
            } else if self.netgame && key == b't' as i32 {
                self.ui.hu.chat_on = true;
                eatkey = true;
                self.ui.hu.chat_line.clear();
                self.hu_queue_chat_char(HU_BROADCAST);
            } else if self.netgame && self.playeringame.iter().filter(|&&b| b).count() > 2 {
                let dk = [b'g', b'i', b'b', b'r'];
                for i in 0..MAXPLAYERS {
                    if key == dk[i] as i32 {
                        if self.playeringame[i] && i != cp {
                            self.ui.hu.chat_on = true;
                            eatkey = true;
                            self.ui.hu.chat_line.clear();
                            self.hu_queue_chat_char(HU_BROADCAST);
                            break;
                        } else if i == cp {
                            self.ui.hu.num_nobrainers += 1;
                            let n = self.ui.hu.num_nobrainers;
                            let k = if n < 3 { 1 } else if n < 6 { 2 } else if n < 9 { 3 } else if n < 32 { 4 } else { 5 };
                            self.players[cp].message = Some(self.text(&format!("chat to yourself {}", k)));
                        }
                    }
                }
            }
        } else {
            let mut c = key;
            if self.ui.hu.altdown {
                let d = c - b'0' as i32;
                if !(0..=9).contains(&d) {
                    return false;
                }
                let mac = self.cfg.chatmacros[d as usize].clone();
                self.hu_queue_chat_char(KEY_ENTER as u8);
                for b in mac.bytes() {
                    self.hu_queue_chat_char(b);
                }
                self.hu_queue_chat_char(KEY_ENTER as u8);
                self.ui.hu.chat_on = false;
                self.players[cp].message = Some(mac);
                return true;
            }
            if (0..256).contains(&c) && (self.ui.hu.shiftdown || (b'a' as i32..=b'z' as i32).contains(&c)) {
                c = shiftxform(c as u8) as i32;
            }
            let full_or = key_in_line(&mut self.ui.hu.chat_line, c);
            eatkey = full_or;
            if eatkey {
                self.hu_queue_chat_char(c as u8);
            }
            if c == KEY_ENTER {
                self.ui.hu.chat_on = false;
                if !self.ui.hu.chat_line.is_empty() {
                    self.players[cp].message = Some(self.ui.hu.chat_line.clone());
                }
            }
        }
        eatkey
    }
}
