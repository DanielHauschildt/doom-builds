//! Messages and chat (chapter 10 §2).
use super::*;
use crate::game::flow::{key, Event};

#[derive(Default)]
pub struct HuState {
    pub message: String,
    pub message_on: bool,
    pub counter: i32,
    pub protected: bool,
    pub dontfuck: bool,
    pub chat_on: bool,
    pub chat_line: String,
    pub chat_dest: [i32; 4],
    pub chat_lines: [String; 4],
    pub queue: std::collections::VecDeque<u8>,
    pub title: String,
    pub shiftdown: bool,
    pub altdown: bool,
    pub num_nobrainers: i32,
}

const SHIFT_XFORM: &[(u8, u8)] = &[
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

impl Game {
    pub fn hu_init(&mut self) {
        let h = &mut self.ui.hu;
        h.message_on = false;
        h.message.clear();
        h.protected = false;
        h.dontfuck = false;
        h.chat_on = false;
        h.chat_line.clear();
        for l in h.chat_lines.iter_mut() {
            l.clear();
        }
        for p in self.players.iter_mut() {
            p.message = None;
        }
        let key = if self.mode == Mode::Commercial {
            match self.mission {
                Mission::Plutonia => format!("title Plutonia MAP{:02}", self.map),
                Mission::Tnt => format!("title TNT MAP{:02}", self.map),
                _ => format!("title MAP{:02}", self.map),
            }
        } else if self.episode == 5 {
            "title episode 5".to_string()
        } else {
            format!("title E{}M{}", self.episode, self.map)
        };
        self.ui.hu.title = if self.mode == Mode::Commercial && self.map >= 33 { String::new() } else { self.d.texts.get(&key).cloned().unwrap_or_default() };
    }

    /// HU_Ticker
    pub fn hu_ticker(&mut self) {
        let cp = self.consoleplayer;
        let h = &mut self.ui.hu;
        if h.counter != 0 {
            h.counter -= 1;
            if h.counter == 0 {
                h.message_on = false;
                h.protected = false;
            }
        }
        if self.ui.show_messages || h.dontfuck {
            if let Some(m) = self.players[cp].message.clone() {
                if !h.protected || h.dontfuck {
                    h.message = m;
                    self.players[cp].message = None;
                    h.message_on = true;
                    h.counter = 140;
                    h.protected = h.dontfuck;
                    h.dontfuck = false;
                }
            }
        }
        if self.netgame {
            for i in 0..4 {
                if !self.playeringame[i] || i == cp {
                    continue;
                }
                let c = self.players[i].cmd.chatchar;
                if c == 0 {
                    continue;
                }
                self.players[i].cmd.chatchar = 0;
                if c <= 5 {
                    self.ui.hu.chat_dest[i] = c as i32;
                } else if c == 13 {
                    let line = std::mem::take(&mut self.ui.hu.chat_lines[i]);
                    let d = self.ui.hu.chat_dest[i];
                    if !line.is_empty() && (d == 5 || d == cp as i32 + 1) {
                        let t = self.text(&format!("chat player {}", i));
                        let h = &mut self.ui.hu;
                        h.message = format!("{}{}", t, line);
                        h.message_on = true;
                        h.protected = true;
                        h.counter = 140;
                        let s = if self.mode == Mode::Commercial { crate::sound::SFX_RADIO } else { crate::sound::SFX_TINK };
                        self.start_sound_none(s);
                    }
                } else if c == 8 {
                    self.ui.hu.chat_lines[i].pop();
                } else if self.ui.hu.chat_lines[i].len() < 80 {
                    self.ui.hu.chat_lines[i].push(c.to_ascii_uppercase() as char);
                }
            }
        }
    }

    /// the next chat character for a command
    pub fn hu_dequeue_chat(&mut self) -> u8 {
        self.inp.chatchars.pop_front().unwrap_or(0)
    }

    fn hu_queue(&mut self, c: u8) -> bool {
        if self.inp.chatchars.len() >= 127 {
            self.players[self.consoleplayer].message = Some(self.text("chat unsent"));
            false
        } else {
            self.inp.chatchars.push_back(c);
            true
        }
    }

    /// HU_Responder; returns true if the report was used up
    pub fn hu_responder(&mut self, ev: Event) -> bool {
        let cp = self.consoleplayer;
        match ev {
            Event::KeyDown(k) | Event::KeyUp(k) if k == key::SHIFT => {
                self.ui.hu.shiftdown = matches!(ev, Event::KeyDown(_));
                return false;
            }
            Event::KeyDown(k) | Event::KeyUp(k) if k == key::ALT => {
                self.ui.hu.altdown = matches!(ev, Event::KeyDown(_));
                return false;
            }
            _ => {}
        }
        let k = match ev {
            Event::KeyDown(k) => k,
            _ => return false,
        };
        let ingame = self.playeringame.iter().filter(|&&b| b).count();
        if !self.ui.hu.chat_on {
            if k == key::ENTER {
                self.ui.hu.message_on = true;
                self.ui.hu.counter = 140;
                return true;
            }
            if self.netgame && k == key::from_char(b't') {
                self.ui.hu.chat_on = true;
                self.ui.hu.chat_line.clear();
                self.hu_queue(5);
                return true;
            }
            if self.netgame && ingame > 2 {
                for (i, ch) in [b'g', b'i', b'b', b'r'].iter().enumerate() {
                    if k == key::from_char(*ch) {
                        if i == cp {
                            self.ui.hu.num_nobrainers += 1;
                            let n = self.ui.hu.num_nobrainers;
                            let t = if n < 3 {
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
                            self.players[cp].message = Some(self.text(&format!("chat to yourself {}", t)));
                            return false;
                        } else if self.playeringame[i] {
                            self.ui.hu.chat_on = true;
                            self.ui.hu.chat_line.clear();
                            self.hu_queue(5);
                            return true;
                        }
                    }
                }
            }
            return false;
        }
        // chat open
        if self.ui.hu.altdown {
            let c = key::to_char(k);
            if c.is_ascii_digit() {
                let m = self.ui.chatmacros[(c - b'0') as usize].clone();
                self.hu_queue(13);
                for b in m.bytes() {
                    self.hu_queue(b);
                }
                self.hu_queue(13);
                self.ui.hu.chat_on = false;
                self.players[cp].message = Some(m);
                return true;
            }
            return false;
        }
        if k == key::ENTER {
            self.ui.hu.chat_on = false;
            self.hu_queue(13);
            let l = self.ui.hu.chat_line.clone();
            if !l.is_empty() {
                self.players[cp].message = Some(l);
            }
            return true;
        }
        if k == key::BACKSPACE {
            self.hu_queue(8);
            self.ui.hu.chat_line.pop();
            return true;
        }
        let mut c = key::to_char(k);
        if self.ui.hu.shiftdown {
            if let Some(&(_, s)) = SHIFT_XFORM.iter().find(|(a, _)| *a == c) {
                c = s;
            }
        }
        let c = c.to_ascii_uppercase();
        if (b' '..=b'_').contains(&c) {
            self.hu_queue(c);
            if self.ui.hu.chat_line.len() < 80 {
                self.ui.hu.chat_line.push(c as char);
            }
            return true;
        }
        false
    }

    fn draw_text_line(&mut self, scr: &mut Scr, y: i32, s: &str, cursor: bool) {
        let mut x = 0;
        for b in s.bytes().take(80) {
            match self.font_char(b) {
                Some(p) if b != b' ' => {
                    let w = p.width();
                    if x + w > 320 {
                        break;
                    }
                    scr.draw_patch(x, y, &p, false);
                    x += w;
                }
                _ => {
                    x += 4;
                    if x >= 320 {
                        break;
                    }
                }
            }
        }
        if cursor {
            let p = self.font_char(b'_').unwrap();
            if x + p.width() <= 320 {
                scr.draw_patch(x, y, &p, false);
            }
        }
    }

    /// HU_Drawer
    pub fn hu_drawer(&mut self, scr: &mut Scr) {
        let fh = self.font_height();
        if self.ui.hu.message_on {
            let m = self.ui.hu.message.clone();
            self.draw_text_line(scr, 0, &m, false);
        }
        if self.ui.hu.chat_on {
            let m = self.ui.hu.chat_line.clone();
            self.draw_text_line(scr, fh + 1, &m, true);
        }
        if self.ui.automapactive {
            let t = self.ui.hu.title.clone();
            self.draw_text_line(scr, 167 - fh, &t, false);
        }
    }
}
