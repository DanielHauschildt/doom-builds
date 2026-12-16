//! Messages, chat and the title of the map (chapter 10 §2).
use super::canvas::{font_height, glyph, Canvas};
use crate::draw::gfx::Gfx;
use crate::game::*;
use std::collections::VecDeque;

pub struct Hud {
    on: bool,
    msg: String,
    count: i32,
    protected: bool,
    /// the waiting message must be shown
    pub priority: bool,
    /// messages are switched on
    pub show: bool,
    pub chat: bool,
    line: String,
    title: String,
    queue: VecDeque<u8>,
    to_self: i32,
    pub macros: Vec<String>,
}

impl Default for Hud {
    fn default() -> Self {
        Hud {
            on: false, msg: String::new(), count: 0, protected: false, priority: false, show: true, chat: false, line: String::new(),
            title: String::new(), queue: VecDeque::new(), to_self: 0, macros: vec![],
        }
    }
}

impl Hud {
    pub fn start(&mut self, g: &Game) {
        self.on = false;
        self.msg.clear();
        self.priority = false;
        self.protected = false;
        self.chat = false;
        self.line.clear();
        let m = g.map;
        let key = if g.doom2() {
            match g.mission {
                Mission::Tnt => format!("title TNT MAP{m:02}"),
                Mission::Plutonia => format!("title Plutonia MAP{m:02}"),
                _ => format!("title MAP{m:02}"),
            }
        } else if g.episode > 4 {
            "title episode 5".into()
        } else {
            format!("title E{}M{m}", g.episode)
        };
        self.title = if g.doom2() && m > 32 { String::new() } else { g.text(&key) };
    }
    pub fn tic(&mut self, g: &mut Game) {
        if self.count != 0 {
            self.count -= 1;
            if self.count == 0 {
                self.on = false;
                self.protected = false;
            }
        }
        if self.show || self.priority {
            let p = &mut g.players[g.consoleplayer];
            if p.message.is_some() && (!self.protected || self.priority) {
                self.msg = p.message.take().unwrap();
                self.on = true;
                self.count = 140;
                self.protected = self.priority;
                self.priority = false;
            }
        }
    }
    pub fn draw(&self, cv: &mut Canvas, gfx: &Gfx, automap: bool) {
        let line = |s: &str| s.chars().take(80).collect::<String>();
        if self.on {
            cv.text(gfx, 0, 0, &line(&self.msg));
        }
        let h = font_height(gfx);
        if self.chat {
            let x = cv.text(gfx, 0, h + 1, &self.line);
            if let Some(p) = glyph(gfx, '_') {
                if x + p.w <= 320 {
                    cv.pic(&p, x, h + 1);
                }
            }
        }
        if automap {
            cv.text(gfx, 0, 167 - h, &self.title);
        }
    }
    /// Enter: shows the last message again.
    pub fn again(&mut self) {
        self.on = true;
        self.count = 140;
    }
    fn send(&mut self, g: &mut Game, c: u8) {
        if self.queue.len() >= 127 {
            g.players[g.consoleplayer].message = Some(g.text("chat unsent"));
        } else {
            self.queue.push_back(c);
        }
    }
    pub fn next_letter(&mut self) -> u8 {
        self.queue.pop_front().unwrap_or(0)
    }
    /// A key goes down in a level. True if it was used up. `c` is the character without Shift.
    pub fn key(&mut self, g: &mut Game, c: u8, enter: bool, back: bool, shift: bool, alt: bool) -> bool {
        let me = g.consoleplayer;
        if !self.chat {
            if enter {
                self.again();
                return true;
            }
            if !g.netgame {
                return false;
            }
            let mut to = c == b't';
            if g.playeringame.iter().filter(|p| **p).count() > 2 {
                if let Some(n) = b"gibr".iter().position(|k| *k == c) {
                    if g.playeringame[n] && n != me {
                        to = true;
                    } else if n == me {
                        self.to_self += 1;
                        let k = match self.to_self {
                            ..=2 => 1,
                            ..=5 => 2,
                            ..=8 => 3,
                            ..=31 => 4,
                            _ => 5,
                        };
                        g.players[me].message = Some(g.text(&format!("chat to yourself {k}")));
                    }
                }
            }
            if to {
                self.chat = true;
                self.line.clear();
                self.send(g, 5);
            }
            return to;
        }
        if alt {
            if !c.is_ascii_digit() {
                return false;
            }
            let k = (c - b'0') as usize;
            let t = self.macros.get(k).cloned().unwrap_or_else(|| g.text(&format!("chat macro {k}")));
            self.send(g, 13);
            for b in t.bytes() {
                self.send(g, b);
            }
            self.send(g, 13);
            self.chat = false;
            g.players[me].message = Some(t);
            return true;
        }
        if enter {
            self.chat = false;
            self.send(g, 13);
            if !self.line.is_empty() {
                g.players[me].message = Some(self.line.clone());
            }
            return true;
        }
        if back {
            self.line.pop();
            self.send(g, 127);
            return true;
        }
        let mut c = c;
        if shift {
            const T: &[(u8, u8)] = &[
                (b'\'', b'"'), (b',', b'<'), (b'-', b'_'), (b'.', b'>'), (b'/', b'?'), (b'\\', b'!'), (b'1', b'!'), (b'2', b'@'), (b'3', b'#'),
                (b'4', b'$'), (b'5', b'%'), (b'6', b'^'), (b'7', b'&'), (b'8', b'*'), (b'9', b'('), (b'0', b')'), (b';', b':'), (b'=', b'+'), (b'`', b'\''),
            ];
            c = T.iter().find(|t| t.0 == c).map_or(c, |t| t.1);
        }
        let c = c.to_ascii_uppercase();
        if (32..=95).contains(&c) {
            if self.line.len() < 80 {
                self.line.push(c as char);
            }
            self.send(g, c);
            return true;
        }
        false
    }
}
