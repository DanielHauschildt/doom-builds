//! Messages and chat (chapter 10 §2). OWNER: UI-A agent.
use super::keys;
use super::Event;
use crate::game::*;
use std::collections::VecDeque;

pub const MSG_TIMEOUT: i32 = 140;
pub const LINE_MAX: usize = 80;
pub const CHAT_ENTER: u8 = 13;
pub const CHAT_BACKSPACE: u8 = 127;
pub const CHAT_BROADCAST: u8 = 5;
const QUEUE_SIZE: usize = 127;

#[derive(Debug, Default, Clone)]
pub struct HudState {
    /// message line shown
    pub message_on: bool,
    pub message_text: String,
    pub message_counter: i32,
    /// the shown message is protected
    pub protected: bool,
    /// the waiting message has priority (menu item / F8)
    pub priority: bool,
    /// chat line open
    pub chat_on: bool,
    pub chat_line: String,
    pub chat_queue: VecDeque<u8>,
    pub shiftdown: bool,
    pub altdown: bool,
    /// lines being received from other players, and their stored addresses
    pub in_lines: [String; 4],
    pub in_dest: [u8; 4],
    pub nobrainers: i32,
    /// map title shown with the automap
    pub map_title: String,
}

/// Shift table of chapter 10 §2.4; letters become capitals with or without Shift.
pub fn shift_char(c: u8, shift: bool) -> u8 {
    if c.is_ascii_lowercase() {
        return c.to_ascii_uppercase();
    }
    if !shift {
        return c;
    }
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

/// Changes a line by one chat letter (chapter 10 §2.4). True if the letter is used up.
fn key_in_line(line: &mut String, c: u8) -> bool {
    if (b' '..=b'_').contains(&c) {
        if line.len() < LINE_MAX {
            line.push(c as char);
        }
        true
    } else if c == CHAT_BACKSPACE {
        line.pop();
        true
    } else {
        c == CHAT_ENTER
    }
}

impl Game {
    /// The local player's body was created (chapter 10 §2.1).
    pub fn hu_start(&mut self) {
        let h = &mut self.ui.hud;
        h.message_on = false;
        h.message_text.clear();
        h.chat_on = false;
        h.chat_line.clear();
        for l in h.in_lines.iter_mut() {
            l.clear();
        }
        h.priority = false;
        h.protected = false;
        let c = self.consoleplayer;
        self.players[c].message = None;
        self.ui.hud.map_title = self.map_title();
    }

    /// Text of the map title (chapter 10 §2.1).
    pub fn map_title(&self) -> String {
        let key = if self.is_doom2() {
            if self.gamemap >= 33 {
                return String::new();
            }
            match self.kind {
                GameKind::Plutonia => format!("title Plutonia MAP{:02}", self.gamemap),
                GameKind::Tnt => format!("title TNT MAP{:02}", self.gamemap),
                _ => format!("title MAP{:02}", self.gamemap),
            }
        } else if self.gameepisode == 5 {
            "title episode 5".to_string()
        } else {
            format!("title E{}M{}", self.gameepisode, self.gamemap)
        };
        self.info.texts.get(&key).map(|t| t.text.clone()).unwrap_or_default()
    }

    /// Gives the local player a message; `priority` for the messages switch (chapter 10 §2.2).
    pub fn hu_post(&mut self, text: String, priority: bool) {
        let c = self.consoleplayer;
        self.players[c].message = Some(text);
        if priority {
            self.ui.hud.priority = true;
        }
    }

    /// Once per tic of a level (chapter 10 §2.2).
    pub fn hu_ticker(&mut self) {
        let c = self.consoleplayer;
        let show = self.ui.cfg.show_messages;
        let h = &mut self.ui.hud;
        if h.message_counter > 0 {
            h.message_counter -= 1;
            if h.message_counter == 0 {
                h.message_on = false;
                h.protected = false;
            }
        }
        if show || h.priority {
            if self.players[c].message.is_some() && (!h.protected || h.priority) {
                let m = self.players[c].message.take().unwrap();
                h.message_text = m.chars().take(LINE_MAX).collect();
                h.message_on = true;
                h.message_counter = MSG_TIMEOUT;
                h.protected = h.priority;
                h.priority = false;
            }
        }
        if self.netgame {
            self.hu_receive_chat();
        }
    }

    /// Chapter 10 §2.5.
    fn hu_receive_chat(&mut self) {
        let c = self.consoleplayer;
        for i in 0..4 {
            if !self.playeringame[i] || i == c {
                continue;
            }
            let ch = self.players[i].cmd.chatchar;
            if ch == 0 {
                continue;
            }
            self.players[i].cmd.chatchar = 0;
            if ch <= 5 {
                self.ui.hud.in_dest[i] = ch;
            } else if ch == CHAT_ENTER {
                let d = self.ui.hud.in_dest[i];
                if !self.ui.hud.in_lines[i].is_empty() && (d == CHAT_BROADCAST || d as usize == c + 1) {
                    let text = format!("{}{}", self.text(&format!("chat player {}", i)), self.ui.hud.in_lines[i]);
                    let h = &mut self.ui.hud;
                    h.message_text = text.chars().take(LINE_MAX).collect();
                    h.message_on = true;
                    h.protected = true;
                    h.message_counter = MSG_TIMEOUT;
                    let s = if self.is_doom2() { "radio" } else { "tink" };
                    let n = self.info.sfx_num(s) as i32;
                    self.s_start_sound(SndOrigin::None, n);
                }
                self.ui.hud.in_lines[i].clear();
            } else {
                key_in_line(&mut self.ui.hud.in_lines[i], ch);
            }
        }
    }

    /// Queues a chat letter (chapter 10 §2.4).
    pub fn hu_queue_chat_char(&mut self, c: u8) {
        if self.ui.hud.chat_queue.len() < QUEUE_SIZE {
            self.ui.hud.chat_queue.push_back(c);
        } else {
            let m = self.text("chat unsent");
            self.hu_post(m, false);
        }
    }

    /// Next waiting chat letter for a command, or 0.
    pub fn hu_dequeue_chat_char(&mut self) -> u8 {
        self.ui.hud.chat_queue.pop_front().unwrap_or(0)
    }
}

/// Chat and the Enter key in a level (chapter 10 §2.3, §2.4). True if the report was used.
pub fn hu_responder(g: &mut Game, ev: &Event) -> bool {
    match *ev {
        Event::KeyDown { code, .. } | Event::KeyUp { code } => {
            let down = matches!(ev, Event::KeyDown { .. });
            if code == keys::SHIFT {
                g.ui.hud.shiftdown = down;
                return false;
            }
            if code == keys::ALT {
                g.ui.hud.altdown = down;
                return false;
            }
            if !down {
                return false;
            }
        }
        _ => return false,
    }
    let Event::KeyDown { code, .. } = *ev else { return false };
    let c = keys::ascii(code);
    let me = g.consoleplayer;
    if !g.ui.hud.chat_on {
        if code == keys::ENTER {
            g.ui.hud.message_on = true;
            g.ui.hud.message_counter = MSG_TIMEOUT;
            return true;
        }
        if !g.netgame {
            return false;
        }
        if c == b't' {
            g.ui.hud.chat_on = true;
            g.ui.hud.chat_line.clear();
            g.hu_queue_chat_char(CHAT_BROADCAST);
            return true;
        }
        let numplayers = g.playeringame.iter().filter(|&&b| b).count();
        if numplayers > 2 {
            for (i, &k) in [b'g', b'i', b'b', b'r'].iter().enumerate() {
                if c != k {
                    continue;
                }
                if g.playeringame[i] && i != me {
                    g.ui.hud.chat_on = true;
                    g.ui.hud.chat_line.clear();
                    g.hu_queue_chat_char(CHAT_BROADCAST);
                    return true;
                } else if i == me {
                    g.ui.hud.nobrainers += 1;
                    let n = g.ui.hud.nobrainers;
                    let t = match n {
                        0..=2 => 1,
                        3..=5 => 2,
                        6..=8 => 3,
                        9..=31 => 4,
                        _ => 5,
                    };
                    let m = g.text(&format!("chat to yourself {}", t));
                    g.hu_post(m, false);
                }
                break;
            }
        }
        return false;
    }
    // typing
    if g.ui.hud.altdown {
        if !c.is_ascii_digit() {
            return false;
        }
        let text = g.ui.cfg.chatmacros[(c - b'0') as usize].clone();
        g.hu_queue_chat_char(CHAT_ENTER);
        for b in text.bytes() {
            g.hu_queue_chat_char(b);
        }
        g.hu_queue_chat_char(CHAT_ENTER);
        g.ui.hud.chat_on = false;
        g.hu_post(text, false);
        return true;
    }
    let ch = match code {
        keys::ENTER => CHAT_ENTER,
        keys::BACKSPACE => CHAT_BACKSPACE,
        _ => shift_char(c, g.ui.hud.shiftdown),
    };
    let mut eat = key_in_line(&mut g.ui.hud.chat_line, ch);
    if eat {
        g.hu_queue_chat_char(ch);
    }
    if ch == CHAT_ENTER {
        g.ui.hud.chat_on = false;
        if !g.ui.hud.chat_line.is_empty() {
            let l = g.ui.hud.chat_line.clone();
            g.hu_post(l, false);
            eat = true;
        }
    }
    eat
}
