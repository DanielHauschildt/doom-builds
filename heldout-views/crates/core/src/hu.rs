//! Chapter 10 §2: messages and chat.
use crate::game::Event;
use crate::settings::*;
use crate::sound::Src;
use crate::tables::*;
use crate::*;
use std::collections::VecDeque;

const TIME: i32 = 140;
const BROADCAST: u8 = 5;

#[derive(Default)]
pub struct Hu {
    pub on: bool,
    pub line: String,
    count: i32,
    protected: bool,
    /// the waiting message has priority
    pub priority: bool,
    pub title: String,
    pub chat: bool,
    pub input: String,
    queue: VecDeque<u8>,
    lines: [String; 4],
    dest: [u8; 4],
    shift: bool,
    alt: bool,
    mumbles: i32,
}
impl Hu {
    pub fn dequeue(&mut self) -> u8 { self.queue.pop_front().unwrap_or(0) }
}
fn shifted(k: i32) -> i32 {
    const A: &[u8] = b"',-./\\1234567890;=`";
    const B: &[u8] = b"\"<_>?!!@#$%^&*():+'";
    A.iter().position(|&c| c as i32 == k).map_or(k, |i| B[i] as i32)
}
/// Adds a character to a line. False if the key isn't one for lines.
fn edit(line: &mut String, k: i32) -> bool {
    let k = if (97..=122).contains(&k) { k - 32 } else { k };
    if (32..=95).contains(&k) {
        if line.len() < 80 {
            line.push(k as u8 as char);
        }
    } else if k == KEY_BACKSPACE {
        line.pop();
    } else if k != KEY_ENTER {
        return false;
    }
    true
}
impl Game {
    pub fn hu_start(&mut self) {
        let l = self.localplayer;
        self.players[l].message = None;
        let t = if self.doom2() {
            let m = format!("MAP{:02}", self.map);
            match self.kind { Kind::Plutonia => format!("title Plutonia {m}"), Kind::Tnt => format!("title TNT {m}"), _ => format!("title {m}") }
        } else if self.episode == 5 {
            "title episode 5".into()
        } else {
            format!("title E{}M{}", self.episode, self.map)
        };
        let title = self.text(&t);
        let h = &mut self.hu;
        h.on = false;
        h.protected = false;
        h.priority = false;
        h.line.clear();
        h.chat = false;
        h.input.clear();
        h.lines = Default::default();
        h.title = title;
    }
    fn show(&mut self, m: String) {
        self.hu.line = m;
        self.hu.on = true;
        self.hu.count = TIME;
    }
    pub fn hu_tick(&mut self) {
        if self.hu.count != 0 {
            self.hu.count -= 1;
            if self.hu.count == 0 {
                self.hu.on = false;
                self.hu.protected = false;
            }
        }
        let l = self.localplayer;
        if self.set.show_messages != 0 || self.hu.priority {
            if self.players[l].message.is_some() && (!self.hu.protected || self.hu.priority) {
                let m = self.players[l].message.take().unwrap();
                self.show(m);
                self.hu.protected = self.hu.priority;
                self.hu.priority = false;
            }
        }
        if !self.netgame {
            return;
        }
        for i in 0..4 {
            let c = self.players[i].cmd.chat;
            if !self.ingame[i] || i == l || c == 0 {
                continue;
            }
            self.players[i].cmd.chat = 0;
            if c <= BROADCAST {
                self.hu.dest[i] = c;
                continue;
            }
            edit(&mut self.hu.lines[i], c as i32);
            if c as i32 == KEY_ENTER {
                let line = std::mem::take(&mut self.hu.lines[i]);
                if !line.is_empty() && (self.hu.dest[i] == BROADCAST || self.hu.dest[i] as usize == l + 1) {
                    let t = self.text(["chat player 0", "chat player 1", "chat player 2", "chat player 3"][i]);
                    self.show(t + &line);
                    self.hu.protected = true;
                    if self.doom2() { self.sound(Src::None, SFX_RADIO) } else if self.version >= Version::V15 { self.sound(Src::None, SFX_TINK) }
                }
            }
        }
    }
    fn queue_chat(&mut self, c: u8) {
        if self.hu.queue.len() >= 127 {
            self.say(self.localplayer, "chat unsent");
        } else {
            self.hu.queue.push_back(c);
        }
    }
    pub fn hu_responder(&mut self, ev: &Event) -> bool {
        match *ev {
            Event::Down(KEY_SHIFT) => self.hu.shift = true,
            Event::Up(KEY_SHIFT) => self.hu.shift = false,
            Event::Down(KEY_ALT) => self.hu.alt = true,
            Event::Up(KEY_ALT) => self.hu.alt = false,
            Event::Down(k) => return self.chat_key(k),
            _ => {}
        }
        false
    }
    fn chat_key(&mut self, k: i32) -> bool {
        let l = self.localplayer;
        if !self.hu.chat {
            if k == KEY_ENTER {
                self.hu.on = true;
                self.hu.count = TIME;
                return true;
            }
            if !self.netgame {
                return false;
            }
            let mut open = k == 't' as i32;
            if !open && self.ingame.iter().filter(|&&p| p).count() > 2 {
                if let Some(i) = b"gibr".iter().position(|&c| c as i32 == k) {
                    if i == l {
                        self.hu.mumbles += 1;
                        let n = match self.hu.mumbles { 0..=2 => 1, 3..=5 => 2, 6..=8 => 3, 9..=31 => 4, _ => 5 };
                        self.say(l, &format!("chat to yourself {n}"));
                    } else {
                        open = self.ingame[i];
                    }
                }
            }
            if open {
                self.hu.chat = true;
                self.hu.input.clear();
                self.queue_chat(BROADCAST);
            }
            return open;
        }
        if self.hu.alt {
            if !(48..58).contains(&k) {
                return false;
            }
            let m = self.set.chatmacro[(k - 48) as usize].clone();
            self.queue_chat(KEY_ENTER as u8);
            for b in m.bytes() {
                self.queue_chat(b);
            }
            self.queue_chat(KEY_ENTER as u8);
            self.hu.chat = false;
            self.players[l].message = Some(m);
            return true;
        }
        let c = if self.hu.shift { shifted(k) } else { k };
        if !edit(&mut self.hu.input, c) {
            return false;
        }
        self.queue_chat(if (97..=122).contains(&c) { c as u8 - 32 } else { c as u8 });
        if c == KEY_ENTER {
            self.hu.chat = false;
            if !self.hu.input.is_empty() {
                self.players[l].message = Some(self.hu.input.clone());
            }
        }
        true
    }
}
