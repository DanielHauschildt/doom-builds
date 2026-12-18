//! Messages, chat and map title (chapter 10 §2).

use super::gfx::Font;
use crate::game::input::*;
use crate::game::*;

pub const HU_MSGTIMEOUT: i32 = 140;
const QUEUESIZE: usize = 128;
const HU_BROADCAST: u8 = 5;

pub struct Hud {
    pub message_on: bool,
    pub message_dontfuckwithme: bool,
    message_nottobefuckedwith: bool,
    message_counter: i32,
    pub message: String,
    pub title: String,
    pub chat_on: bool,
    chat_line: String,
    inputbuffer: [String; MAXPLAYERS],
    chat_dest: [u8; MAXPLAYERS],
    shiftdown: bool,
    altdown: bool,
    num_nobrainers: i32,
    queue: [u8; QUEUESIZE],
    head: usize,
    tail: usize,
    pub chat_macros: Vec<String>,
}

fn shiftxform(c: i32, shift: bool) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        return c - 32;
    }
    if !shift {
        return c;
    }
    let t: &[(u8, u8)] = &[
        (b'\'', b'"'),
        (b',', b'<'),
        (b'-', b'_'),
        (b'.', b'>'),
        (b'/', b'?'),
        (b'\\', b'!'),
        (b'1', b'!'),
        (b'2', b'@'),
        (b'3', b'#'),
        (b'4', b'$'),
        (b'5', b'%'),
        (b'6', b'^'),
        (b'7', b'&'),
        (b'8', b'*'),
        (b'9', b'('),
        (b'0', b')'),
        (b';', b':'),
        (b'=', b'+'),
        (b'`', b'\''),
    ];
    for &(a, b) in t {
        if c == a as i32 {
            return b as i32;
        }
    }
    c
}

/// HUlib_keyInIText: true if the key was taken.
fn key_in_line(line: &mut String, c: i32) -> bool {
    if (b' ' as i32..=b'_' as i32).contains(&c) {
        if line.len() < 80 {
            line.push(c as u8 as char);
        }
        true
    } else if c == KEY_BACKSPACE {
        line.pop();
        true
    } else {
        c == KEY_ENTER
    }
}

impl Hud {
    pub fn new(config: &Config, game: &Game) -> Hud {
        Hud {
            message_on: false,
            message_dontfuckwithme: false,
            message_nottobefuckedwith: false,
            message_counter: 0,
            message: String::new(),
            title: String::new(),
            chat_on: false,
            chat_line: String::new(),
            inputbuffer: Default::default(),
            chat_dest: [0; MAXPLAYERS],
            shiftdown: false,
            altdown: false,
            num_nobrainers: 0,
            queue: [0; QUEUESIZE],
            head: 0,
            tail: 0,
            chat_macros: (0..10)
                .map(|i| {
                    let s = config.get_str(&format!("chatmacro{}", i));
                    if s.is_empty() { game.text(&format!("chat macro {}", i)) } else { s }
                })
                .collect(),
        }
    }

    /// HU_Start: the local player's body was created.
    pub fn start(&mut self, game: &mut Game) {
        self.message_on = false;
        self.message_dontfuckwithme = false;
        self.message_nottobefuckedwith = false;
        self.chat_on = false;
        self.message.clear();
        self.chat_line.clear();
        for b in self.inputbuffer.iter_mut() {
            b.clear();
        }
        let c = game.consoleplayer;
        game.players[c].message = None;
        self.title = map_title(game);
    }

    fn queue_chat_char(&mut self, game: &mut Game, c: u8) {
        if ((self.head + 1) & (QUEUESIZE - 1)) == self.tail {
            let t = game.text("chat unsent");
            let cp = game.consoleplayer;
            game.player_message(cp, &t);
        } else {
            self.queue[self.head] = c;
            self.head = (self.head + 1) & (QUEUESIZE - 1);
        }
    }

    /// One character for the next command (§2.4), 0 if none waits.
    pub fn dequeue_chat_char(&mut self) -> u8 {
        if self.head != self.tail {
            let c = self.queue[self.tail];
            self.tail = (self.tail + 1) & (QUEUESIZE - 1);
            c
        } else {
            0
        }
    }

    /// HU_Ticker.
    pub fn ticker(&mut self, game: &mut Game, show_messages: bool) {
        if self.message_counter != 0 {
            self.message_counter -= 1;
            if self.message_counter == 0 {
                self.message_on = false;
                self.message_nottobefuckedwith = false;
            }
        }
        let c = game.consoleplayer;
        if show_messages || self.message_dontfuckwithme {
            if game.players[c].message.is_some() && (!self.message_nottobefuckedwith || self.message_dontfuckwithme) {
                let m = game.players[c].message.take().unwrap();
                self.message = m.chars().take(80).collect();
                self.message_on = true;
                self.message_counter = HU_MSGTIMEOUT;
                self.message_nottobefuckedwith = self.message_dontfuckwithme;
                self.message_dontfuckwithme = false;
            }
        }
        if game.netgame {
            for i in 0..MAXPLAYERS {
                if !game.playeringame[i] || i == c {
                    continue;
                }
                let ch = game.players[i].cmd.chatchar;
                if ch == 0 {
                    continue;
                }
                if ch <= HU_BROADCAST {
                    self.chat_dest[i] = ch;
                } else {
                    let chv = shiftxform(ch as i32, false);
                    let rc = key_in_line(&mut self.inputbuffer[i], chv);
                    if rc && chv == KEY_ENTER {
                        if !self.inputbuffer[i].is_empty() && (self.chat_dest[i] as usize == c + 1 || self.chat_dest[i] == HU_BROADCAST) {
                            let name = game.text(&format!("chat player {}", i));
                            self.message = format!("{}{}", name, self.inputbuffer[i]).chars().take(80).collect();
                            self.message_nottobefuckedwith = true;
                            self.message_on = true;
                            self.message_counter = HU_MSGTIMEOUT;
                            let s = if game.gamemode == GameMode::Commercial { sfx::RADIO } else { sfx::TINK };
                            game.start_sound(SoundOrigin::None, s);
                        }
                        self.inputbuffer[i].clear();
                    }
                }
                game.players[i].cmd.chatchar = 0;
            }
        }
    }

    /// HU_Responder.
    pub fn responder(&mut self, game: &mut Game, ev: &InputEvent) -> bool {
        let (k, down) = match *ev {
            InputEvent::KeyDown(k) => (k, true),
            InputEvent::KeyUp(k) => (k, false),
            _ => return false,
        };
        if k == KEY_RSHIFT {
            self.shiftdown = down;
            return false;
        } else if k == KEY_RALT {
            self.altdown = down;
            return false;
        }
        if !down {
            return false;
        }
        let cp = game.consoleplayer;
        let numplayers = game.playeringame.iter().filter(|&&b| b).count();
        let mut eatkey = false;
        if !self.chat_on {
            if k == KEY_ENTER {
                self.message_on = true;
                self.message_counter = HU_MSGTIMEOUT;
                eatkey = true;
            } else if game.netgame && k == b't' as i32 {
                eatkey = true;
                self.chat_on = true;
                self.chat_line.clear();
                self.queue_chat_char(game, HU_BROADCAST);
            } else if game.netgame && numplayers > 2 {
                let keys = [b'g', b'i', b'b', b'r'];
                for i in 0..MAXPLAYERS {
                    if k == keys[i] as i32 {
                        if game.playeringame[i] && i != cp {
                            eatkey = true;
                            self.chat_on = true;
                            self.chat_line.clear();
                            self.queue_chat_char(game, HU_BROADCAST);
                            break;
                        } else if i == cp {
                            self.num_nobrainers += 1;
                            let n = self.num_nobrainers;
                            let key = if n < 3 {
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
                            let t = game.text(&format!("chat to yourself {}", key));
                            game.player_message(cp, &t);
                        }
                    }
                }
            }
        } else if self.altdown {
            let c = k - b'0' as i32;
            if !(0..=9).contains(&c) {
                return false;
            }
            let macro_ = self.chat_macros[c as usize].clone();
            self.queue_chat_char(game, KEY_ENTER as u8);
            for b in macro_.bytes() {
                self.queue_chat_char(game, b);
            }
            self.queue_chat_char(game, KEY_ENTER as u8);
            self.chat_on = false;
            game.player_message(cp, &macro_);
            eatkey = true;
        } else {
            let c = shiftxform(k, self.shiftdown);
            eatkey = key_in_line(&mut self.chat_line, c);
            if eatkey {
                self.queue_chat_char(game, c as u8);
            }
            if c == KEY_ENTER {
                self.chat_on = false;
                if !self.chat_line.is_empty() {
                    let l = self.chat_line.clone();
                    game.player_message(cp, &l);
                }
            }
        }
        eatkey
    }

    /// HU_Drawer.
    pub fn drawer(&self, game: &Game, font: &Font, screen: &mut [u8], automapactive: bool) {
        if self.message_on {
            font.draw_line(screen, game, 0, 0, &self.message, false);
        }
        if self.chat_on {
            font.draw_line(screen, game, 0, font.height + 1, &self.chat_line, true);
        }
        if automapactive {
            font.draw_line(screen, game, 0, 167 - font.height, &self.title, false);
        }
    }
}

/// The map title (§2.1).
pub fn map_title(game: &Game) -> String {
    let key = if game.gamemode == GameMode::Commercial {
        if game.gamemap >= 33 {
            return String::new();
        }
        match game.gamemission {
            GameMission::Plutonia => format!("title Plutonia MAP{:02}", game.gamemap),
            GameMission::Tnt => format!("title TNT MAP{:02}", game.gamemap),
            _ => format!("title MAP{:02}", game.gamemap),
        }
    } else if game.gameepisode == 5 {
        "title episode 5".to_string()
    } else {
        format!("title E{}M{}", game.gameepisode, game.gamemap)
    };
    game.text(&key)
}
