//! Messages and chat (spec chapter 10 section 2).
use crate::game::*;
use crate::input::*;
use crate::tables::*;
use std::collections::VecDeque;

#[derive(Default)]
pub struct Hud {
    on: bool,
    text: String,
    counter: i32,
    protected: bool,
    /// the waiting message has priority
    pub priority: bool,
    title: String,
    pub chat: bool,
    line: String,
    queue: VecDeque<u8>,
    /// per sender: the address and what was typed so far
    dest: [u8; 4],
    lines: [String; 4],
    shift: bool,
    alt: bool,
    selfcount: i32,
}

impl Game {
    pub fn hu_start(&mut self) {
        self.hu.on = false;
        self.hu.text.clear();
        self.hu.protected = false;
        self.hu.priority = false;
        self.hu.chat = false;
        self.hu.line.clear();
        self.hu.lines = Default::default();
        let key = if self.commercial() {
            if self.map > 32 {
                // the list of names simply goes on in the later versions
                match self.map {
                    33..=64 if self.mission == Mission::Doom2 && self.version > V19 => {
                        Some(format!("title Plutonia MAP{:02}", self.map - 32))
                    }
                    65..=96 if self.mission == Mission::Doom2 && self.version > V19 => {
                        Some(format!("title TNT MAP{:02}", self.map - 64))
                    }
                    _ => None,
                }
            } else {
                Some(match self.mission {
                    Mission::Tnt => format!("title TNT MAP{:02}", self.map),
                    Mission::Plutonia => format!("title Plutonia MAP{:02}", self.map),
                    _ => format!("title MAP{:02}", self.map),
                })
            }
        } else if self.episode > 4 {
            Some("title episode 5".into())
        } else {
            Some(format!("title E{}M{}", self.episode, self.map))
        };
        self.hu.title = key.map(|k| self.txt(&k)).unwrap_or_default();
    }

    pub fn hu_ticker(&mut self) {
        if self.hu.counter != 0 {
            self.hu.counter -= 1;
            if self.hu.counter == 0 {
                self.hu.on = false;
                self.hu.protected = false;
            }
        }
        let me = self.consoleplayer;
        if (self.cfg.num("show_messages") != 0 || self.hu.priority)
            && self.players[me].message.is_some()
            && (!self.hu.protected || self.hu.priority)
        {
            self.hu.text = self.players[me].message.take().unwrap().chars().take(80).collect();
            self.hu.on = true;
            self.hu.counter = 140;
            self.hu.protected = self.hu.priority;
            self.hu.priority = false;
        }
        if self.netgame {
            for i in 0..4 {
                let c = self.players[i].cmd.chat;
                if !self.ingame[i] || i == me || c == 0 {
                    continue;
                }
                self.players[i].cmd.chat = 0;
                match c {
                    1..=5 => self.hu.dest[i] = c,
                    13 => {
                        let t = std::mem::take(&mut self.hu.lines[i]);
                        if !t.is_empty() && (self.hu.dest[i] == 5 || self.hu.dest[i] as usize == me + 1) {
                            let who = self.txt(&format!("chat player {}", i));
                            self.hu.text = (who + &t).chars().take(80).collect();
                            self.hu.on = true;
                            self.hu.protected = true;
                            self.hu.counter = 140;
                            let s = if self.commercial() { SFX_RADIO } else { SFX_TINK };
                            self.sound_none(s);
                        }
                    }
                    8 | 127 => {
                        self.hu.lines[i].pop();
                    }
                    c => {
                        let c = (c as char).to_ascii_uppercase();
                        if (' '..='_').contains(&c) && self.hu.lines[i].len() < 80 {
                            self.hu.lines[i].push(c);
                        }
                    }
                }
            }
        }
    }

    pub fn chat_char(&mut self) -> u8 {
        self.hu.queue.pop_front().unwrap_or(0)
    }
    fn queue_chat(&mut self, c: u8) {
        if self.hu.queue.len() >= 127 {
            let me = self.consoleplayer;
            self.msg(me, "chat unsent");
        } else {
            self.hu.queue.push_back(c);
        }
    }

    /// Returns true if the key was used.
    pub fn hu_responder(&mut self, k: u8, down: bool) -> bool {
        if k == KEY_RSHIFT {
            self.hu.shift = down;
            return false;
        }
        if k == KEY_RALT {
            self.hu.alt = down;
            return false;
        }
        if !down {
            return false;
        }
        let me = self.consoleplayer;
        if !self.hu.chat {
            if k == KEY_ENTER {
                self.hu.on = true;
                self.hu.counter = 140;
                return true;
            }
            if !self.netgame {
                return false;
            }
            let n = self.ingame.iter().filter(|&&b| b).count();
            let mut open = k == b't';
            if !open && n > 2 {
                if let Some(i) = [b'g', b'i', b'b', b'r'].iter().position(|&c| c == k) {
                    if i == me {
                        self.hu.selfcount += 1;
                        let v = match self.hu.selfcount {
                            0..=2 => 1,
                            3..=5 => 2,
                            6..=8 => 3,
                            9..=31 => 4,
                            _ => 5,
                        };
                        self.msg(me, &format!("chat to yourself {}", v));
                    } else if self.ingame[i] {
                        open = true;
                    }
                }
            }
            if open {
                self.hu.chat = true;
                self.hu.line.clear();
                self.queue_chat(5);
            }
            return open;
        }
        if self.hu.alt {
            if !k.is_ascii_digit() {
                return false;
            }
            let t = self.cfg.text(&format!("chatmacro{}", k - b'0'));
            self.queue_chat(13);
            for b in t.bytes() {
                self.queue_chat(b);
            }
            self.queue_chat(13);
            self.hu.chat = false;
            self.players[me].message = Some(t);
            return true;
        }
        match k {
            KEY_ENTER => {
                self.queue_chat(13);
                self.hu.chat = false;
                if !self.hu.line.is_empty() {
                    let t = self.hu.line.clone();
                    self.players[me].message = Some(t);
                }
                true
            }
            KEY_BACKSPACE => {
                self.hu.line.pop();
                self.queue_chat(k);
                true
            }
            _ => {
                let c = if self.hu.shift { shifted(k) } else { k };
                let c = c.to_ascii_uppercase();
                if !(b' '..=b'_').contains(&c) {
                    return false;
                }
                if self.hu.line.len() < 80 {
                    self.hu.line.push(c as char);
                }
                self.queue_chat(c);
                true
            }
        }
    }

    pub fn hu_drawer(&mut self) {
        if self.hu.on {
            let t = self.hu.text.clone();
            self.hu_line(0, &t, false);
        }
        let h = self.font_height();
        if self.hu.chat {
            let t = self.hu.line.clone();
            self.hu_line(h + 1, &t, true);
        }
        if self.am.active {
            let t = self.hu.title.clone();
            self.hu_line(167 - h, &t, false);
        }
    }
    fn hu_line(&mut self, y: i32, t: &str, cursor: bool) {
        let mut x = 0;
        for c in t.chars().take(80) {
            match self.font(c) {
                Some(p) => {
                    if x + p.width > 320 {
                        break;
                    }
                    self.draw_pic(x, y, &p);
                    x += p.width;
                }
                None => {
                    x += 4;
                    if x >= 320 {
                        break;
                    }
                }
            }
        }
        if cursor {
            let p = self.font('_').unwrap();
            if x + p.width <= 320 {
                self.draw_pic(x, y, &p);
            }
        }
    }
}

fn shifted(k: u8) -> u8 {
    match k {
        b'\'' => b'"', b',' => b'<', b'-' => b'_', b'.' => b'>', b'/' => b'?', b'\\' => b'!',
        b'1' => b'!', b'2' => b'@', b'3' => b'#', b'4' => b'$', b'5' => b'%', b'6' => b'^', b'7' => b'&',
        b'8' => b'*', b'9' => b'(', b'0' => b')', b';' => b':', b'=' => b'+', b'`' => b'\'',
        k => k,
    }
}
