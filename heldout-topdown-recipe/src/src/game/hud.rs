//! Texts, messages and chat (chapter 10 §2, chapter 15 §4).
use super::data::sfx;
use super::defs::*;
use super::sound::Origin;
use super::Game;
use std::collections::HashMap;

/// All texts of the game (chapter 15 §4).
///
/// `map` holds the current text by patch name (mnemonic). `english` maps both keys of texts.json and patch
/// names to the English text; `subst` maps an English text to its replacement, so a patch also changes every
/// other text with the same wording.
#[derive(Clone, Debug)]
pub struct Texts {
    pub map: HashMap<String, String>,
    pub english: HashMap<String, String>,
    pub subst: HashMap<String, String>,
}

impl Default for Texts {
    fn default() -> Self {
        Texts::new()
    }
}

impl Texts {
    pub fn new() -> Texts {
        let mut map = HashMap::new();
        let mut english = HashMap::new();
        for (key, text, name) in super::data::TEXTS.iter() {
            english.insert(key.to_string(), text.to_string());
            if !name.is_empty() {
                map.insert(name.to_string(), text.to_string());
                english.insert(name.to_string(), text.to_string());
            }
        }
        Texts { map, english, subst: HashMap::new() }
    }

    /// A patch sets a text by its patch name (chapter 15 §4). Returns false for unknown names.
    pub fn set(&mut self, name: &str, value: &str) -> bool {
        if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
            self.map.insert(name.to_string(), value.to_string());
            return true;
        }
        if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") || name == "D_CDROM" {
            return true;
        }
        let Some(eng) = self.english.get(name).cloned() else { return false };
        if !self.map.contains_key(name) {
            return false;
        }
        let mut value = value.to_string();
        if name == "QSPROMPT" || name == "QLPROMPT" {
            // only one %s allowed, no other markers
            let mut count_s = 0;
            let b = value.as_bytes();
            let mut bad = false;
            let mut i = 0;
            while i < b.len() {
                if b[i] == b'%' {
                    if i + 1 < b.len() && b[i + 1] == b's' {
                        count_s += 1;
                    } else if i + 1 < b.len() && b[i + 1] == b'%' {
                        i += 1;
                    } else {
                        bad = true;
                    }
                    i += 1;
                }
                i += 1;
            }
            if bad || count_s > 1 {
                value = eng.clone();
            }
        }
        self.map.insert(name.to_string(), value.clone());
        self.subst.insert(eng, value);
        true
    }

    /// Looks up a text by key or patch name.
    pub fn get(&self, name: &str) -> String {
        if let Some(eng) = self.english.get(name) {
            if let Some(v) = self.map.get(name) {
                if v != eng {
                    return v.clone();
                }
            }
            if let Some(s) = self.subst.get(eng) {
                return s.clone();
            }
            return eng.clone();
        }
        if let Some(v) = self.map.get(name) {
            return v.clone();
        }
        name.to_string()
    }
}

pub const HU_MSGTIMEOUT: i32 = 4 * 35;
pub const KEY_ENTER_CH: u8 = 13;
pub const KEY_BACKSPACE_CH: u8 = 127;
pub const HU_BROADCAST: u8 = 5;

#[derive(Clone, Debug, Default)]
pub struct Hud {
    /// message line
    pub message_on: bool,
    pub message_text: String,
    pub message_counter: i32,
    /// the shown message is protected
    pub message_nottobefuckedwith: bool,
    /// the waiting message has priority
    pub message_dontfuckwithme: bool,
    /// chat line of the local player
    pub chat_on: bool,
    pub chat_line: String,
    /// lines of the other players (receiving)
    pub inputbuffer: [String; 4],
    pub chat_dest: [u8; 4],
    pub shiftdown: bool,
    pub altdown: bool,
    pub num_nobrainers: i32,
    pub map_title: String,
}

/// Shifted characters of the chat (chapter 10 §2.4).
pub fn shift_char(c: u8) -> u8 {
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
        _ => c,
    }
}

impl Game {
    pub fn text(&self, name: &str) -> String {
        self.texts.get(name)
    }

    pub fn map_title_text(&self) -> String {
        if self.gamemode == GameMode::Commercial {
            if self.gamemap >= 33 || self.gamemap < 1 {
                return String::new();
            }
            let prefix = match self.gamemission {
                Mission::Plutonia => "title Plutonia ",
                Mission::Tnt => "title TNT ",
                _ => "title ",
            };
            self.text(&format!("{}MAP{:02}", prefix, self.gamemap))
        } else if self.gameepisode == 5 {
            self.text("title episode 5")
        } else if (1..=4).contains(&self.gameepisode) && (1..=9).contains(&self.gamemap) {
            self.text(&format!("title E{}M{}", self.gameepisode, self.gamemap))
        } else {
            String::new()
        }
    }

    pub fn hu_start(&mut self) {
        self.hud.message_on = false;
        self.hud.message_text.clear();
        self.hud.message_nottobefuckedwith = false;
        self.hud.message_dontfuckwithme = false;
        self.hud.chat_on = false;
        self.hud.chat_line.clear();
        for b in self.hud.inputbuffer.iter_mut() {
            b.clear();
        }
        self.hud.map_title = self.map_title_text();
    }

    /// Chapter 10 §2.2.
    pub fn hu_ticker(&mut self) {
        let cp = self.consoleplayer;
        if self.hud.message_counter > 0 {
            self.hud.message_counter -= 1;
            if self.hud.message_counter == 0 {
                self.hud.message_on = false;
                self.hud.message_nottobefuckedwith = false;
            }
        }
        if self.cfg.show_messages != 0 || self.hud.message_dontfuckwithme {
            if self.players[cp].message.is_some()
                && (!self.hud.message_nottobefuckedwith || self.hud.message_dontfuckwithme)
            {
                let m = self.players[cp].message.take().unwrap();
                self.hud.message_text = m.chars().take(80).collect();
                self.hud.message_on = true;
                self.hud.message_counter = HU_MSGTIMEOUT;
                self.hud.message_nottobefuckedwith = self.hud.message_dontfuckwithme;
                self.hud.message_dontfuckwithme = false;
            }
        }
        // receiving chat (§2.5)
        if self.netgame {
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] || i == cp {
                    continue;
                }
                let c = self.players[i].cmd.chatchar;
                if c == 0 {
                    continue;
                }
                self.players[i].cmd.chatchar = 0;
                if c <= HU_BROADCAST {
                    self.hud.chat_dest[i] = c;
                } else if c == KEY_ENTER_CH {
                    if !self.hud.inputbuffer[i].is_empty()
                        && (self.hud.chat_dest[i] == HU_BROADCAST || self.hud.chat_dest[i] as usize == cp + 1)
                    {
                        let line = format!("{}{}", self.text(&format!("chat player {}", i)), self.hud.inputbuffer[i]);
                        self.hud.message_text = line.chars().take(80).collect();
                        self.hud.message_on = true;
                        self.hud.message_nottobefuckedwith = true;
                        self.hud.message_counter = HU_MSGTIMEOUT;
                        let s = if self.gamemode == GameMode::Commercial { sfx::RADIO } else { sfx::TINK };
                        self.start_sound(Origin::None, s);
                    }
                    self.hud.inputbuffer[i].clear();
                } else if c == KEY_BACKSPACE_CH {
                    self.hud.inputbuffer[i].pop();
                } else if (b' '..=b'_').contains(&c.to_ascii_uppercase()) || c.is_ascii_lowercase() {
                    if self.hud.inputbuffer[i].len() < 80 {
                        self.hud.inputbuffer[i].push(c.to_ascii_uppercase() as char);
                    }
                }
            }
        }
    }

    pub fn hu_queue_chat_char(&mut self, c: u8) -> bool {
        if self.input.chat_queue.len() >= 127 {
            let cp = self.consoleplayer;
            self.players[cp].message = Some(self.text("chat unsent"));
            false
        } else {
            self.input.chat_queue.push_back(c);
            true
        }
    }

    pub fn hu_dequeue_chat_char(&mut self) -> u8 {
        self.input.chat_queue.pop_front().unwrap_or(0)
    }

    /// Chat and Enter (chapter 10 §2.3, §2.4). Returns true if the key is used up.
    pub fn hu_responder(&mut self, ev: super::Event) -> bool {
        use super::input::*;
        let (down, key) = match ev {
            super::Event::KeyDown(k) => (true, k),
            super::Event::KeyUp(k) => (false, k),
            _ => return false,
        };
        if key == SC_SHIFT || key == 42 {
            self.hud.shiftdown = down;
            return false;
        }
        if key == SC_ALT {
            self.hud.altdown = down;
            return false;
        }
        if !down {
            return false;
        }
        let cp = self.consoleplayer;
        if !self.hud.chat_on {
            if key == SC_ENTER {
                self.hud.message_on = true;
                self.hud.message_counter = HU_MSGTIMEOUT;
                return true;
            }
            if self.netgame {
                let ch = scancode_char(key);
                if ch == Some(b't') {
                    self.hud.chat_on = true;
                    self.hud.chat_line.clear();
                    self.hu_queue_chat_char(HU_BROADCAST);
                    return true;
                }
                let numplayers = self.playeringame.iter().filter(|&&b| b).count();
                if numplayers > 2 {
                    const DEST: [u8; 4] = [b'g', b'i', b'b', b'r'];
                    for i in 0..MAXPLAYERS {
                        if ch == Some(DEST[i]) {
                            if self.playeringame[i] && i != cp {
                                self.hud.chat_on = true;
                                self.hud.chat_line.clear();
                                self.hu_queue_chat_char(HU_BROADCAST);
                                return true;
                            } else if i == cp {
                                self.hud.num_nobrainers += 1;
                                let n = self.hud.num_nobrainers;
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
                                self.players[cp].message = Some(self.text(&format!("chat to yourself {}", k)));
                                return false;
                            }
                        }
                    }
                }
            }
            return false;
        }
        // chat is open
        if self.hud.altdown {
            if (2..=11).contains(&key) {
                let n = if key == 11 { 0 } else { (key - 1) as usize };
                let macro_text = self.cfg.chatmacros[n].clone();
                self.hu_queue_chat_char(KEY_ENTER_CH);
                for b in macro_text.bytes() {
                    self.hu_queue_chat_char(b);
                }
                self.hu_queue_chat_char(KEY_ENTER_CH);
                self.hud.chat_on = false;
                self.players[cp].message = Some(macro_text);
                return true;
            }
            return false;
        }
        if key == SC_ENTER {
            self.hud.chat_on = false;
            self.hu_queue_chat_char(KEY_ENTER_CH);
            if !self.hud.chat_line.is_empty() {
                self.players[cp].message = Some(self.hud.chat_line.clone());
            }
            return true;
        }
        if key == SC_BACKSPACE {
            self.hud.chat_line.pop();
            self.hu_queue_chat_char(KEY_BACKSPACE_CH);
            return true;
        }
        let Some(mut c) = scancode_char(key) else { return false };
        if self.hud.shiftdown {
            c = shift_char(c);
        }
        c = c.to_ascii_uppercase();
        if (b' '..=b'_').contains(&c) {
            if self.hud.chat_line.len() < 80 {
                self.hud.chat_line.push(c as char);
            }
            self.hu_queue_chat_char(c);
            return true;
        }
        false
    }
}
