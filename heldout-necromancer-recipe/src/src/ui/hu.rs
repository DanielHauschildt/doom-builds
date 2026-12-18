//! Chapter 10 §2 — messages and chat.
use crate::defs::*;
use crate::info::*;
use crate::game::Game;
use crate::input::{EvType, Event, KEY_BACKSPACE, KEY_ENTER, KEY_ESCAPE, KEY_RALT, KEY_RSHIFT};
use crate::ui::patch_width;
use crate::video::SCREENWIDTH;
use std::collections::VecDeque;

const MAXLINE: usize = 80;
const MSGTIMEOUT: i32 = 140;
const QUEUESIZE: usize = 128;
const BROADCAST: u8 = 5;

pub struct State {
    /// Setting "messages on" (menu, F8, settings file).
    pub show_messages: bool,
    /// The waiting message has priority (set by the menu item / F8 for switching messages, §2.2).
    pub message_priority: bool,
    /// The shown message is protected.
    pub message_protected: bool,
    pub message_on: bool,
    pub message_counter: i32,
    pub message_line: Vec<u8>,
    pub title_line: Vec<u8>,
    pub chat_on: bool,
    pub chat_line: Vec<u8>,
    /// Lines of the other players' chat.
    pub inputbuffer: [Vec<u8>; MAXPLAYERS],
    pub chat_dest: [u8; MAXPLAYERS],
    pub queue: VecDeque<u8>,
    pub shiftdown: bool,
    pub altdown: bool,
    pub num_nobrainers: i32,
    /// Settings `chatmacro0`..`chatmacro9`; None = the text `chat macro n`.
    pub chat_macros: [Option<String>; 10],
}

impl Default for State {
    fn default() -> State {
        State {
            show_messages: true, message_priority: false, message_protected: false, message_on: false,
            message_counter: 0, message_line: Vec::new(), title_line: Vec::new(), chat_on: false, chat_line: Vec::new(),
            inputbuffer: Default::default(), chat_dest: [0; MAXPLAYERS], queue: VecDeque::new(), shiftdown: false,
            altdown: false, num_nobrainers: 0, chat_macros: Default::default(),
        }
    }
}

/// The Shift table of §2.4 (letters always become capitals).
pub fn shift_xform(c: u8) -> u8 {
    match c {
        b'a'..=b'z' => c - 32,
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

fn add_char(line: &mut Vec<u8>, c: u8) -> bool {
    if line.len() >= MAXLINE { return false; }
    line.push(c);
    true
}

/// HUlib_keyInIText: returns true if the key is used.
fn key_in_line(line: &mut Vec<u8>, c: u8) -> bool {
    if (b' '..=b'_').contains(&c) {
        add_char(line, c);
    } else if c as i32 == KEY_BACKSPACE {
        line.pop();
    } else if c as i32 != KEY_ENTER {
        return false;
    }
    true
}

impl Game {
    fn map_title(&self) -> String {
        let key = if self.gamemode == GameMode::Commercial {
            if self.gamemap >= 33 || self.gamemap < 1 { return String::new(); }
            match self.gamemission {
                GameMission::Plutonia => format!("title Plutonia MAP{:02}", self.gamemap),
                GameMission::Tnt => format!("title TNT MAP{:02}", self.gamemap),
                _ => format!("title MAP{:02}", self.gamemap),
            }
        } else if self.gameepisode >= 5 {
            "title episode 5".to_string()
        } else {
            format!("title E{}M{}", self.gameepisode, self.gamemap)
        };
        self.text(&key)
    }

    /// The local player's body was created (§2.1).
    pub fn hu_start(&mut self) {
        let title: Vec<u8> = self.map_title().bytes().take(MAXLINE).collect();
        let cp = self.consoleplayer;
        self.players[cp].message = None;
        let h = &mut self.ui.hu;
        h.message_on = false;
        h.message_priority = false;
        h.message_protected = false;
        h.chat_on = false;
        h.message_line.clear();
        h.title_line = title;
        h.chat_line.clear();
        for b in h.inputbuffer.iter_mut() { b.clear(); }
    }

    /// Once per tic of a level (§2.2, §2.5).
    pub fn hu_ticker(&mut self) {
        let cp = self.consoleplayer;
        {
            let h = &mut self.ui.hu;
            if h.message_counter != 0 {
                h.message_counter -= 1;
                if h.message_counter == 0 {
                    h.message_on = false;
                    h.message_protected = false;
                }
            }
        }
        if self.ui.hu.show_messages || self.ui.hu.message_priority {
            if self.players[cp].message.is_some() && (!self.ui.hu.message_protected || self.ui.hu.message_priority) {
                let m = self.players[cp].message.take().unwrap();
                let h = &mut self.ui.hu;
                h.message_line = m.bytes().take(MAXLINE).collect();
                h.message_on = true;
                h.message_counter = MSGTIMEOUT;
                h.message_protected = h.message_priority;
                h.message_priority = false;
            }
        }
        if self.netgame {
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] || i == cp { continue; }
                let mut c = self.players[i].cmd.chatchar;
                if c == 0 { continue; }
                if c <= BROADCAST {
                    self.ui.hu.chat_dest[i] = c;
                } else {
                    if c.is_ascii_lowercase() { c = shift_xform(c); }
                    let rc = key_in_line(&mut self.ui.hu.inputbuffer[i], c);
                    if rc && c as i32 == KEY_ENTER {
                        let dest = self.ui.hu.chat_dest[i];
                        if !self.ui.hu.inputbuffer[i].is_empty() && (dest as usize == cp + 1 || dest == BROADCAST) {
                            let mut line: Vec<u8> = self.text(&format!("chat player {}", i)).into_bytes();
                            line.extend_from_slice(&self.ui.hu.inputbuffer[i]);
                            line.truncate(MAXLINE);
                            let h = &mut self.ui.hu;
                            h.message_line = line;
                            h.message_protected = true;
                            h.message_on = true;
                            h.message_counter = MSGTIMEOUT;
                            let sfx = if self.gamemode == GameMode::Commercial { SFX_RADIO } else { SFX_TINK };
                            self.start_sound(SoundOrigin::None, sfx);
                        }
                        self.ui.hu.inputbuffer[i].clear();
                    }
                }
                self.players[i].cmd.chatchar = 0;
            }
        }
    }

    /// Draws a text line at (x, y) by §2.1; `cursor` = draw `_` after it if it fits.
    fn hu_draw_line(&mut self, line: &[u8], x0: i32, y: i32, cursor: bool) {
        let mut x = x0;
        for &c in line {
            match self.font_lump(c) {
                Some(l) if c != b' ' => {
                    let w = patch_width(&self.wad.lump(l));
                    if x + w > SCREENWIDTH as i32 { break; }
                    self.draw_patch_lump(x, y, l, false);
                    x += w;
                }
                _ => {
                    x += 4;
                    if x >= SCREENWIDTH as i32 { break; }
                }
            }
        }
        if cursor {
            let l = self.font_lump(b'_').unwrap();
            if x + patch_width(&self.wad.lump(l)) <= SCREENWIDTH as i32 { self.draw_patch_lump(x, y, l, false); }
        }
    }

    pub fn hu_drawer(&mut self) {
        let fh = self.font_height();
        if self.ui.hu.message_on {
            let l = self.ui.hu.message_line.clone();
            self.hu_draw_line(&l, 0, 0, false);
        }
        if self.ui.hu.chat_on {
            let l = self.ui.hu.chat_line.clone();
            self.hu_draw_line(&l, 0, fh + 1, true);
        }
        if self.automapactive {
            let l = self.ui.hu.title_line.clone();
            self.hu_draw_line(&l, 0, 167 - fh, false);
        }
    }

    /// Restores the border behind message and chat lines (chapter 10 §0.5), with the low-detail mistake.
    /// Done before every level picture (game clock not 0) with the automap closed and a view narrower than 320.
    pub fn hu_erase(&mut self) {
        let (vx, vy, vw, vh) = self.r_view_window();
        if self.automapactive || vx == 0 || vw >= SCREENWIDTH as i32 { return; }
        let fh = self.font_height();
        // In low detail the view is half as many columns wide internally; the right strip starts there.
        let inner_w = if self.r_low_detail() { vw / 2 } else { vw };
        for top in [0, fh + 1] {
            for y in top..top + fh + 1 {
                if y >= vy && y < vy + vh {
                    self.r_restore_border_rect(0, y, vx, 1);
                    self.r_restore_border_rect(vx + inner_w, y, vx, 1);
                } else {
                    self.r_restore_border_rect(0, y, SCREENWIDTH as i32, 1);
                }
            }
        }
    }

    fn hu_queue_chat_char(&mut self, c: u8) {
        if self.ui.hu.queue.len() >= QUEUESIZE - 1 {
            let cp = self.consoleplayer;
            self.players[cp].message = Some(self.text("chat unsent"));
        } else {
            self.ui.hu.queue.push_back(c);
        }
    }

    /// Chat keys (§2.3, §2.4). Returns true if the event was used.
    pub fn hu_responder(&mut self, ev: &Event) -> bool {
        let cp = self.consoleplayer;
        let numplayers = self.playeringame.iter().filter(|&&b| b).count();
        if ev.data1 == KEY_RSHIFT {
            self.ui.hu.shiftdown = ev.ty == EvType::KeyDown;
            return false;
        } else if ev.data1 == KEY_RALT {
            self.ui.hu.altdown = ev.ty == EvType::KeyDown;
            return false;
        }
        if ev.ty != EvType::KeyDown { return false; }
        let mut eatkey = false;
        if !self.ui.hu.chat_on {
            if ev.data1 == KEY_ENTER {
                self.ui.hu.message_on = true;
                self.ui.hu.message_counter = MSGTIMEOUT;
                eatkey = true;
            } else if self.netgame && ev.data1 == b't' as i32 {
                eatkey = true;
                self.ui.hu.chat_on = true;
                self.ui.hu.chat_line.clear();
                self.hu_queue_chat_char(BROADCAST);
            } else if self.netgame && numplayers > 2 {
                let keys = [b'g', b'i', b'b', b'r'];
                for i in 0..MAXPLAYERS {
                    if ev.data1 == keys[i] as i32 {
                        if self.playeringame[i] && i != cp {
                            eatkey = true;
                            self.ui.hu.chat_on = true;
                            self.ui.hu.chat_line.clear();
                            self.hu_queue_chat_char(i as u8 + 1);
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
            let mut c = (ev.data1 & 0xff) as u8;
            if self.ui.hu.altdown {
                if ev.data1 < b'0' as i32 || ev.data1 > b'9' as i32 { return false; }
                let n = (ev.data1 - b'0' as i32) as usize;
                let macro_text = match &self.ui.hu.chat_macros[n] {
                    Some(s) => s.clone(),
                    None => self.text(&format!("chat macro {}", n)),
                };
                self.hu_queue_chat_char(KEY_ENTER as u8);
                for b in macro_text.bytes() { self.hu_queue_chat_char(b); }
                self.hu_queue_chat_char(KEY_ENTER as u8);
                self.ui.hu.chat_on = false;
                self.players[cp].message = Some(macro_text);
                eatkey = true;
            } else {
                if ev.data1 < 0 || ev.data1 > 255 { return false; }
                if self.ui.hu.shiftdown || c.is_ascii_lowercase() { c = shift_xform(c); }
                eatkey = key_in_line(&mut self.ui.hu.chat_line, c);
                if eatkey { self.hu_queue_chat_char(c); }
                if c as i32 == KEY_ENTER {
                    self.ui.hu.chat_on = false;
                    if !self.ui.hu.chat_line.is_empty() {
                        let s = String::from_utf8_lossy(&self.ui.hu.chat_line).to_string();
                        self.players[cp].message = Some(s);
                    }
                } else if c as i32 == KEY_ESCAPE {
                    self.ui.hu.chat_on = false;
                }
            }
        }
        eatkey
    }

    /// The chat character to put into the local command (chapter 10 §2.4), 0 if none.
    pub fn hu_dequeue_chat_char(&mut self) -> u8 {
        self.ui.hu.queue.pop_front().unwrap_or(0)
    }
}
