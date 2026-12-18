//! Messages and chat (chapter 10 §2). Drawing is in `crate::screen`.
use super::input::*;
use super::*;
use crate::tables::*;

pub const HU_MAXLINELENGTH: usize = 80;
pub const HU_MSGTIMEOUT: i32 = 140;
const HU_BROADCAST: u8 = 5;

#[derive(Default, Clone)]
pub struct Hud {
    /// text of the message line (the last message shown)
    pub message: String,
    pub message_on: bool,
    pub message_counter: i32,
    /// the shown message is protected
    pub nottobefuckedwith: bool,
    /// the waiting message has priority
    pub dontfuckwithme: bool,
    pub chat_on: bool,
    pub chat_line: String,
    pub map_title: String,
    pub inputbuffer: [String; 4],
    pub chat_dest: [u8; 4],
    pub shiftdown: bool,
    pub altdown: bool,
    pub num_nobrainers: i32,
}

fn add_char(line: &mut String, c: u8) {
    if line.len() < HU_MAXLINELENGTH {
        line.push(c as char);
    }
}

fn shiftxform(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        return c - 32;
    }
    if !(0..=255).contains(&c) {
        return c;
    }
    let t = match c as u8 {
        b'\'' => b'"',
        b',' => b'<',
        b'-' => b'_',
        b'.' => b'>',
        b'/' => b'?',
        b'0' => b')',
        b'1' => b'!',
        b'2' => b'@',
        b'3' => b'#',
        b'4' => b'$',
        b'5' => b'%',
        b'6' => b'^',
        b'7' => b'&',
        b'8' => b'*',
        b'9' => b'(',
        b';' => b':',
        b'=' => b'+',
        b'\\' => b'!',
        b'`' => b'\'',
        _ => return c,
    };
    t as i32
}

/// HUlib_keyInIText: true if the key was used.
fn key_in_itext(line: &mut String, ch: i32) -> bool {
    if (b' ' as i32..=b'_' as i32).contains(&ch) {
        add_char(line, ch as u8);
        true
    } else if ch == KEY_BACKSPACE {
        line.pop();
        true
    } else {
        ch == KEY_ENTER
    }
}

impl Game {
    /// The map title for the current level (§2.1).
    pub fn hu_map_title(&self) -> String {
        let key = if self.mode == Mode::Commercial {
            if !(1..=32).contains(&self.gamemap) {
                return String::new();
            }
            match self.mission {
                Mission::Plutonia => format!("title Plutonia MAP{:02}", self.gamemap),
                Mission::Tnt => format!("title TNT MAP{:02}", self.gamemap),
                _ => format!("title MAP{:02}", self.gamemap),
            }
        } else if self.gameepisode == 5 {
            "title episode 5".to_string()
        } else if (1..=4).contains(&self.gameepisode) && (1..=9).contains(&self.gamemap) {
            format!("title E{}M{}", self.gameepisode, self.gamemap)
        } else {
            return String::new();
        };
        self.info.text(&key).chars().take(HU_MAXLINELENGTH).collect()
    }

    /// The local player's body was created (§2.1).
    pub fn hu_start(&mut self) {
        self.hu.message_on = false;
        self.hu.dontfuckwithme = false;
        self.hu.nottobefuckedwith = false;
        self.hu.chat_on = false;
        self.hu.message.clear();
        self.hu.chat_line.clear();
        for b in self.hu.inputbuffer.iter_mut() {
            b.clear();
        }
        self.hu.map_title = self.hu_map_title();
    }

    /// Once per tic of a level (§2.2).
    pub fn hu_ticker(&mut self) {
        if self.hu.message_counter != 0 {
            self.hu.message_counter -= 1;
            if self.hu.message_counter == 0 {
                self.hu.message_on = false;
                self.hu.nottobefuckedwith = false;
            }
        }
        let cp = self.consoleplayer;
        if self.settings.show_messages || self.hu.dontfuckwithme {
            if self.players[cp].message.is_some() && (!self.hu.nottobefuckedwith || self.hu.dontfuckwithme) {
                let m = self.players[cp].message.take().unwrap();
                self.hu.message = m.chars().take(HU_MAXLINELENGTH).collect();
                self.hu.message_on = true;
                self.hu.message_counter = HU_MSGTIMEOUT;
                self.hu.nottobefuckedwith = self.hu.dontfuckwithme;
                self.hu.dontfuckwithme = false;
            }
        }
        if self.netgame {
            for i in 0..4 {
                if !self.playeringame[i] || i == cp {
                    continue;
                }
                let mut c = self.players[i].cmd.chatchar as i32;
                if c == 0 {
                    continue;
                }
                if c <= HU_BROADCAST as i32 {
                    self.hu.chat_dest[i] = c as u8;
                } else {
                    if (b'a' as i32..=b'z' as i32).contains(&c) {
                        c = shiftxform(c);
                    }
                    let rc = key_in_itext(&mut self.hu.inputbuffer[i], c);
                    if rc && c == KEY_ENTER {
                        let d = self.hu.chat_dest[i];
                        if !self.hu.inputbuffer[i].is_empty() && (d as usize == cp + 1 || d == HU_BROADCAST) {
                            let prefix = self.info.text(&format!("chat player {}", i)).to_string();
                            let line = format!("{}{}", prefix, self.hu.inputbuffer[i]);
                            self.hu.message = line.chars().take(HU_MAXLINELENGTH).collect();
                            self.hu.nottobefuckedwith = true;
                            self.hu.message_on = true;
                            self.hu.message_counter = HU_MSGTIMEOUT;
                            let s = if self.mode == Mode::Commercial { SFX_RADIO } else { SFX_TINK };
                            self.start_sound(sound::Origin::None, s);
                        }
                        self.hu.inputbuffer[i].clear();
                    }
                }
                self.players[i].cmd.chatchar = 0;
            }
        }
    }

    fn hu_queue_chat_char(&mut self, c: u8) {
        if self.input.chat_queue.len() >= 127 {
            let cp = self.consoleplayer;
            self.players[cp].message = Some(self.info.text("chat unsent").to_string());
        } else {
            self.input.chat_queue.push_back(c);
        }
    }

    /// Chat responder (chapter 10 §2.3, §2.4).
    pub fn hu_responder(&mut self, ev: Event) -> bool {
        let (down, key) = match ev {
            Event::KeyDown(k) => (true, k),
            Event::KeyUp(k) => (false, k),
            _ => return false,
        };
        if key == KEY_RSHIFT {
            self.hu.shiftdown = down;
            return false;
        }
        if key == KEY_RALT {
            self.hu.altdown = down;
            return false;
        }
        if !down {
            return false;
        }
        let cp = self.consoleplayer;
        let numplayers = self.playeringame.iter().filter(|&&b| b).count();
        let mut eat = false;
        if !self.hu.chat_on {
            if key == KEY_ENTER {
                self.hu.message_on = true;
                self.hu.message_counter = HU_MSGTIMEOUT;
                eat = true;
            } else if self.netgame && key == 't' as i32 {
                eat = true;
                self.hu.chat_on = true;
                self.hu.chat_line.clear();
                self.hu_queue_chat_char(HU_BROADCAST);
            } else if self.netgame && numplayers > 2 {
                const DEST: [u8; 4] = [b'g', b'i', b'b', b'r'];
                for i in 0..4 {
                    if key == DEST[i] as i32 {
                        if self.playeringame[i] && i != cp {
                            eat = true;
                            self.hu.chat_on = true;
                            self.hu.chat_line.clear();
                            self.hu_queue_chat_char(i as u8 + 1);
                            break;
                        } else if i == cp {
                            self.hu.num_nobrainers += 1;
                            let n = self.hu.num_nobrainers;
                            let k = if n < 3 {
                                1
                            } else if n < 6 {
                                2
                            } else if n < 9 {
                                3
                            } else if n < 32 {
                                4
                            } else {
                                5
                            };
                            self.players[cp].message = Some(self.info.text(&format!("chat to yourself {}", k)).to_string());
                        }
                    }
                }
            }
        } else {
            let mut c = key;
            if self.hu.altdown {
                let d = c - '0' as i32;
                if !(0..=9).contains(&d) {
                    return false;
                }
                let text = self.settings.chatmacros[d as usize].clone();
                self.hu_queue_chat_char(KEY_ENTER as u8);
                for b in text.bytes() {
                    self.hu_queue_chat_char(b);
                }
                self.hu_queue_chat_char(KEY_ENTER as u8);
                self.hu.chat_on = false;
                self.players[cp].message = Some(text);
                eat = true;
            } else {
                if self.hu.shiftdown || (b'a' as i32..=b'z' as i32).contains(&c) {
                    c = shiftxform(c);
                }
                eat = key_in_itext(&mut self.hu.chat_line, c);
                if eat {
                    self.hu_queue_chat_char(c as u8);
                }
                if c == KEY_ENTER {
                    self.hu.chat_on = false;
                    if !self.hu.chat_line.is_empty() {
                        self.players[cp].message = Some(self.hu.chat_line.clone());
                    }
                } else if c == KEY_ESCAPE {
                    self.hu.chat_on = false;
                }
            }
        }
        eat
    }
}
