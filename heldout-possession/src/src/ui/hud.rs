//! §2 Messages, chat, map title.
use crate::event::*;
use crate::game::*;
use crate::ui::gfx::*;
use crate::ui::renderapi::ViewWindow;
use crate::ui::settings::Settings;
use crate::video::Video;
use crate::wad::Wad;
use std::collections::VecDeque;

const MAXLINE: usize = 80;
const TIMEOUT: i32 = 140;
const BROADCAST: u8 = 5;

pub struct Hud {
    pub message: Vec<u8>,
    pub message_on: bool,
    pub message_counter: i32,
    /// shown message is protected
    pub nottobefuckedwith: bool,
    /// the waiting message has priority
    pub dontfuckwithme: bool,
    pub chat_on: bool,
    pub chat: Vec<u8>,
    pub inputbuffer: [Vec<u8>; MAXPLAYERS],
    pub chat_dest: [u8; MAXPLAYERS],
    pub queue: VecDeque<u8>,
    pub shiftdown: bool,
    pub altdown: bool,
    pub nobrainers: i32,
    pub title: Vec<u8>,
}

fn shiftxform(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        return c - 32;
    }
    let t: &[(u8, u8)] = &[(b'\'', b'"'), (b',', b'<'), (b'-', b'_'), (b'.', b'>'), (b'/', b'?'), (b'\\', b'!'), (b'0', b')'), (b'1', b'!'), (b'2', b'@'), (b'3', b'#'), (b'4', b'$'), (b'5', b'%'), (b'6', b'^'), (b'7', b'&'), (b'8', b'*'), (b'9', b'('), (b';', b':'), (b'=', b'+'), (b'`', b'\'')];
    for &(a, b) in t {
        if c == a as i32 {
            return b as i32;
        }
    }
    c
}

/// HUlib_keyInIText: true if the key was taken.
fn key_in_line(l: &mut Vec<u8>, c: i32) -> bool {
    if (b' ' as i32..=b'_' as i32).contains(&c) {
        if l.len() < MAXLINE {
            l.push(c as u8);
        }
    } else if c == KEY_BACKSPACE {
        l.pop();
    } else if c != KEY_ENTER {
        return false;
    }
    true
}

impl Hud {
    pub fn new() -> Self {
        Hud {
            message: Vec::new(),
            message_on: false,
            message_counter: 0,
            nottobefuckedwith: false,
            dontfuckwithme: false,
            chat_on: false,
            chat: Vec::new(),
            inputbuffer: Default::default(),
            chat_dest: [0; MAXPLAYERS],
            queue: VecDeque::new(),
            shiftdown: false,
            altdown: false,
            nobrainers: 0,
            title: Vec::new(),
        }
    }

    /// HU_Start: the local player's body was created.
    pub fn start(&mut self, w: &mut World) {
        self.message_on = false;
        self.dontfuckwithme = false;
        self.nottobefuckedwith = false;
        self.chat_on = false;
        self.message.clear();
        self.chat.clear();
        for b in self.inputbuffer.iter_mut() {
            b.clear();
        }
        let cp = w.opts.consoleplayer;
        w.players[cp].message = None;
        let (e, m) = (w.opts.episode, w.opts.map);
        let key = match w.opts.mission {
            _ if w.opts.mode != GameMode::Commercial => {
                if e == 5 { "title episode 5".to_string() } else { format!("title E{e}M{m}") }
            }
            GameMission::Plutonia => format!("title Plutonia MAP{m:02}"),
            GameMission::Tnt => format!("title TNT MAP{m:02}"),
            _ => format!("title MAP{m:02}"),
        };
        let t = if m >= 33 && w.opts.mode == GameMode::Commercial { String::new() } else { w.info.texts.iter().find(|t| t.key == key).map(|t| t.text.clone()).unwrap_or_default() };
        self.title = t.into_bytes();
        self.title.truncate(MAXLINE);
    }

    fn set_message(&mut self, s: &[u8]) {
        self.message = s.iter().take(MAXLINE).cloned().collect();
    }

    fn queue_char(&mut self, w: &mut World, c: u8) {
        if self.queue.len() >= 127 {
            let t = w.text("chat unsent");
            w.players[w.opts.consoleplayer].message = Some(t);
        } else {
            self.queue.push_back(c);
        }
    }

    /// HU_dequeueChatChar: one character per command made (0 if none waits).
    pub fn dequeue(&mut self) -> u8 {
        self.queue.pop_front().unwrap_or(0)
    }

    /// HU_Ticker (§2.2, §2.5).
    pub fn ticker(&mut self, w: &mut World, show_messages: bool) {
        if self.message_counter != 0 {
            self.message_counter -= 1;
            if self.message_counter == 0 {
                self.message_on = false;
                self.nottobefuckedwith = false;
            }
        }
        let cp = w.opts.consoleplayer;
        if show_messages || self.dontfuckwithme {
            if w.players[cp].message.is_some() && (!self.nottobefuckedwith || self.dontfuckwithme) {
                let m = w.players[cp].message.take().unwrap();
                self.set_message(m.as_bytes());
                self.message_on = true;
                self.message_counter = TIMEOUT;
                self.nottobefuckedwith = self.dontfuckwithme;
                self.dontfuckwithme = false;
            }
        }
        if w.opts.netgame {
            for i in 0..MAXPLAYERS {
                if !w.playeringame[i] {
                    continue;
                }
                let c = w.players[i].cmd.chatchar;
                if i != cp && c != 0 {
                    if c <= BROADCAST {
                        self.chat_dest[i] = c;
                    } else {
                        let c = shiftxform(c as i32);
                        let rc = key_in_line(&mut self.inputbuffer[i], c);
                        if rc && c == KEY_ENTER {
                            if !self.inputbuffer[i].is_empty() && (self.chat_dest[i] as usize == cp + 1 || self.chat_dest[i] == BROADCAST) {
                                let mut s = w.text(&format!("chat player {i}")).into_bytes();
                                s.extend_from_slice(&self.inputbuffer[i]);
                                self.set_message(&s);
                                self.nottobefuckedwith = true;
                                self.message_on = true;
                                self.message_counter = TIMEOUT;
                                let sfx = if w.commercial() { w.info.sfx_num("radio") } else { w.info.sfx_num("tink") };
                                w.start_sound(None, sfx);
                            }
                            self.inputbuffer[i].clear();
                        }
                    }
                    w.players[i].cmd.chatchar = 0;
                }
            }
        }
    }

    /// HU_Responder (§2.3, §2.4).
    pub fn responder(&mut self, w: &mut World, s: &Settings, ev: &Event) -> bool {
        let (down, k) = match *ev {
            Event::KeyDown(k) => (true, k),
            Event::KeyUp(k) => (false, k),
            _ => return false,
        };
        if k == KEY_RSHIFT {
            self.shiftdown = down;
            return false;
        }
        if k == KEY_RALT {
            self.altdown = down;
            return false;
        }
        if !down {
            return false;
        }
        let cp = w.opts.consoleplayer;
        let mut eat = false;
        if !self.chat_on {
            if k == KEY_ENTER {
                self.message_on = true;
                self.message_counter = TIMEOUT;
                eat = true;
            } else if w.opts.netgame && k == b't' as i32 {
                eat = true;
                self.chat_on = true;
                self.chat.clear();
                self.queue_char(w, BROADCAST);
            } else if w.opts.netgame && w.playeringame.iter().filter(|&&b| b).count() > 2 {
                for (i, dk) in b"gibr".iter().enumerate() {
                    if k == *dk as i32 {
                        if w.playeringame[i] && i != cp {
                            eat = true;
                            self.chat_on = true;
                            self.chat.clear();
                            self.queue_char(w, BROADCAST);
                            break;
                        } else if i == cp {
                            self.nobrainers += 1;
                            let n = match self.nobrainers {
                                0..=2 => 1,
                                3..=5 => 2,
                                6..=8 => 3,
                                9..=31 => 4,
                                _ => 5,
                            };
                            w.players[cp].message = Some(w.text(&format!("chat to yourself {n}")));
                        }
                    }
                }
            }
        } else if self.altdown {
            let c = k - b'0' as i32;
            if !(0..=9).contains(&c) {
                return false;
            }
            let m = s.chatmacros[c as usize].clone();
            self.queue_char(w, KEY_ENTER as u8);
            for b in m.bytes() {
                self.queue_char(w, b);
            }
            self.queue_char(w, KEY_ENTER as u8);
            self.chat_on = false;
            w.players[cp].message = Some(m);
            eat = true;
        } else {
            let mut c = k;
            if self.shiftdown || (b'a' as i32..=b'z' as i32).contains(&c) {
                c = shiftxform(c);
            }
            eat = key_in_line(&mut self.chat, c);
            if eat {
                self.queue_char(w, c as u8);
            }
            if c == KEY_ENTER {
                self.chat_on = false;
                if !self.chat.is_empty() {
                    w.players[cp].message = Some(String::from_utf8_lossy(&self.chat).to_string());
                }
            }
        }
        eat
    }

    /// HU_Erase (§0.5): restore the border behind message and chat lines.
    pub fn erase(&self, wad: &Wad, v: &mut Video, win: ViewWindow, r: &mut dyn crate::ui::renderapi::ViewRenderer) {
        if win.x == 0 {
            return;
        }
        let lh = font_height(wad) + 1;
        for ly in [0, font_height(wad) + 1] {
            for y in ly..ly + lh {
                let ofs = y as usize * 320;
                if y < win.y || y >= win.y + win.height {
                    r.video_erase(v, ofs, 320);
                } else {
                    r.video_erase(v, ofs, win.x as usize);
                    r.video_erase(v, ofs + (win.x + win.columns) as usize, win.x as usize);
                }
            }
        }
    }

    /// HU_Drawer.
    pub fn drawer(&self, wad: &Wad, v: &mut Video, automap: bool) {
        let fh = font_height(wad);
        if self.message_on {
            draw_hu_line(v, wad, 0, 0, &self.message, false);
        }
        if self.chat_on {
            draw_hu_line(v, wad, 0, fh + 1, &self.chat, true);
        }
        if automap {
            draw_hu_line(v, wad, 0, 167 - fh, &self.title, false);
        }
    }
}
