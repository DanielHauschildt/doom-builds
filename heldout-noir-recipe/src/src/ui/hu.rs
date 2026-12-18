// Messages and chat (chapter 10 §2).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::input::*;
use crate::tables::sfx;
use std::collections::VecDeque;

const MAXLINE: usize = 80;
const MSGTIMEOUT: i32 = 140;
const BROADCAST: u8 = 5;
const QUEUESIZE: usize = 128;

#[derive(Default)]
pub struct HuState {
    pub(crate) message_on: bool,
    message_counter: i32,
    /// the shown message is protected
    protected: bool,
    /// the waiting message has priority
    pub(crate) priority: bool,
    message: Vec<u8>,
    pub(crate) chat_on: bool,
    chat: Vec<u8>,
    inputbuffer: [Vec<u8>; MAXPLAYERS],
    chat_dest: [u8; MAXPLAYERS],
    pub(crate) title: Vec<u8>,
    queue: VecDeque<u8>,
    shiftdown: bool,
    altdown: bool,
    num_nobrainers: i32,
}

fn add_char(line: &mut Vec<u8>, c: u8) {
    if line.len() < MAXLINE {
        line.push(c);
    }
}

/// key into a text line (HUlib_keyInIText): true if it was used
fn key_in_line(line: &mut Vec<u8>, c: i32) -> bool {
    if (b' ' as i32..=b'_' as i32).contains(&c) {
        add_char(line, c as u8);
    } else if c == KEY_BACKSPACE {
        line.pop();
    } else if c != KEY_ENTER {
        return false;
    }
    true
}

fn shiftxform(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        return c - 32;
    }
    let m = match c as u8 {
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
        _ => return c,
    };
    if (0..128).contains(&c) {
        m as i32
    } else {
        c
    }
}

impl Game {
    pub(crate) fn hu_init(&mut self) {
        self.ui.hu = HuState::default();
    }

    /// the map title (§2.1)
    fn hu_title(&self) -> String {
        let (e, m) = (self.gameepisode, self.gamemap);
        let get = |k: String| self.texts.get(k.as_str()).cloned().unwrap_or_default();
        if !self.is_commercial() {
            if e == 5 {
                return get("title episode 5".to_string());
            }
            return get(format!("title E{}M{}", e, m));
        }
        let base = match self.mission {
            GameMission::Plutonia => 32,
            GameMission::Tnt => 64,
            _ => 0,
        };
        if m >= 33 && self.version <= GameVersion::V1_9 {
            return String::new();
        }
        let idx = base + m - 1;
        if !(0..96).contains(&idx) {
            return String::new();
        }
        let (set, n) = (idx / 32, idx % 32 + 1);
        match set {
            0 => get(format!("title MAP{:02}", n)),
            1 => get(format!("title Plutonia MAP{:02}", n)),
            _ => get(format!("title TNT MAP{:02}", n)),
        }
    }

    pub fn hu_start(&mut self) {
        let title = self.hu_title();
        let h = &mut self.ui.hu;
        h.message_on = false;
        h.priority = false;
        h.protected = false;
        h.chat_on = false;
        h.message.clear();
        h.chat.clear();
        for b in h.inputbuffer.iter_mut() {
            b.clear();
        }
        h.title = title.bytes().take(MAXLINE).collect();
    }

    fn hu_show(&mut self, prefix: &str, msg: &str) {
        let h = &mut self.ui.hu;
        h.message.clear();
        for c in prefix.bytes().chain(msg.bytes()) {
            add_char(&mut h.message, c);
        }
    }

    pub fn hu_ticker(&mut self) {
        let cp = self.consoleplayer;
        if self.ui.hu.message_counter != 0 {
            self.ui.hu.message_counter -= 1;
            if self.ui.hu.message_counter == 0 {
                self.ui.hu.message_on = false;
                self.ui.hu.protected = false;
            }
        }
        if self.ui.show_messages || self.ui.hu.priority {
            if self.players[cp].message.is_some() && (!self.ui.hu.protected || self.ui.hu.priority) {
                let m = self.players[cp].message.take().unwrap();
                self.hu_show("", &m);
                let h = &mut self.ui.hu;
                h.message_on = true;
                h.message_counter = MSGTIMEOUT;
                h.protected = h.priority;
                h.priority = false;
            }
        }
        if self.netgame {
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] || i == cp {
                    continue;
                }
                let c = self.players[i].cmd.chatchar;
                if c == 0 {
                    continue;
                }
                if c <= BROADCAST {
                    self.ui.hu.chat_dest[i] = c;
                } else {
                    let mut c = c as i32;
                    if (b'a' as i32..=b'z' as i32).contains(&c) {
                        c -= 32;
                    }
                    let rc = key_in_line(&mut self.ui.hu.inputbuffer[i], c);
                    if rc && c == KEY_ENTER {
                        let dest = self.ui.hu.chat_dest[i];
                        if !self.ui.hu.inputbuffer[i].is_empty() && (dest as usize == cp + 1 || dest == BROADCAST) {
                            let line = String::from_utf8_lossy(&self.ui.hu.inputbuffer[i]).to_string();
                            let prefix = self.text(&format!("chat player {}", i));
                            self.hu_show(&prefix, &line);
                            let h = &mut self.ui.hu;
                            h.protected = true;
                            h.message_on = true;
                            h.message_counter = MSGTIMEOUT;
                            let s = if self.is_commercial() {
                                sfx::RADIO
                            } else if self.version == GameVersion::V1_2 {
                                0
                            } else {
                                sfx::TINK
                            };
                            if s != 0 {
                                self.start_sound(SoundOrigin::None, s);
                            }
                        }
                        self.ui.hu.inputbuffer[i].clear();
                    }
                }
                self.players[i].cmd.chatchar = 0;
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

    /// the next chat character for the command being made (0 if none waits); for the platform's command building
    pub fn hu_dequeue_chat_char(&mut self) -> u8 {
        self.ui.hu.queue.pop_front().unwrap_or(0)
    }

    pub fn hu_responder(&mut self, ev: &Event) -> bool {
        let numplayers = self.playeringame.iter().filter(|&&b| b).count();
        if ev.data1 == KEY_RSHIFT {
            self.ui.hu.shiftdown = ev.kind == EvType::KeyDown;
            return false;
        }
        if ev.data1 == KEY_RALT {
            self.ui.hu.altdown = ev.kind == EvType::KeyDown;
            return false;
        }
        if ev.kind != EvType::KeyDown {
            return false;
        }
        let cp = self.consoleplayer;
        let mut eat = false;
        if !self.ui.hu.chat_on {
            if ev.data1 == KEY_ENTER {
                self.ui.hu.message_on = true;
                self.ui.hu.message_counter = MSGTIMEOUT;
                eat = true;
            } else if self.netgame && ev.data1 == b't' as i32 {
                eat = true;
                self.ui.hu.chat_on = true;
                self.ui.hu.chat.clear();
                self.hu_queue_chat_char(BROADCAST);
            } else if self.netgame && numplayers > 2 {
                const DEST: [u8; 4] = [b'g', b'i', b'b', b'r'];
                for i in 0..MAXPLAYERS {
                    if ev.data1 == DEST[i] as i32 {
                        if self.playeringame[i] && i != cp {
                            eat = true;
                            self.ui.hu.chat_on = true;
                            self.ui.hu.chat.clear();
                            // §2.4: the address is always 5
                            self.hu_queue_chat_char(BROADCAST);
                            break;
                        } else if i == cp {
                            self.ui.hu.num_nobrainers += 1;
                            let n = self.ui.hu.num_nobrainers;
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
                        }
                    }
                }
            }
        } else {
            let mut c = ev.data1;
            if self.ui.hu.altdown {
                let d = c - b'0' as i32;
                if !(0..=9).contains(&d) {
                    return false;
                }
                let m = self.ui.chat_macros[d as usize].clone();
                self.hu_queue_chat_char(KEY_ENTER as u8);
                for b in m.bytes() {
                    self.hu_queue_chat_char(b);
                }
                self.hu_queue_chat_char(KEY_ENTER as u8);
                self.ui.hu.chat_on = false;
                self.players[cp].message = Some(m);
                eat = true;
            } else {
                if self.ui.hu.shiftdown || (b'a' as i32..=b'z' as i32).contains(&c) {
                    c = shiftxform(c);
                }
                eat = key_in_line(&mut self.ui.hu.chat, c);
                if eat {
                    self.hu_queue_chat_char(c as u8);
                }
                if c == KEY_ENTER {
                    self.ui.hu.chat_on = false;
                    if !self.ui.hu.chat.is_empty() {
                        self.players[cp].message = Some(String::from_utf8_lossy(&self.ui.hu.chat).to_string());
                    }
                } else if c == KEY_ESCAPE {
                    self.ui.hu.chat_on = false;
                }
            }
        }
        eat
    }

    /// §0.5 "behind texts"
    pub(crate) fn hu_erase(&mut self) {
        let (vx, vy, vw, vh, ds) = self.view_geom();
        if self.automapactive || vx == 0 || vw >= 320 {
            return;
        }
        self.ensure_backscreen();
        let lh = self.ui.font_height + 1;
        let viewwidth = vw >> ds;
        for top in [0, self.ui.font_height + 1] {
            for y in top..top + lh {
                if !(0..200).contains(&y) {
                    continue;
                }
                let ofs = y * 320;
                if y < vy || y >= vy + vh {
                    self.video_erase(ofs, 320);
                } else {
                    self.video_erase(ofs, vx);
                    self.video_erase(ofs + vx + viewwidth, vx);
                }
            }
        }
    }

    pub(crate) fn hu_drawer(&mut self) {
        if self.ui.hu.message_on {
            let m = self.ui.hu.message.clone();
            self.draw_text_line(0, 0, &m, false);
        }
        if self.ui.hu.chat_on {
            let c = self.ui.hu.chat.clone();
            let y = self.ui.font_height + 1;
            self.draw_text_line(0, y, &c, true);
        }
        if self.automapactive {
            let t = self.ui.hu.title.clone();
            let y = 167 - self.ui.font_height;
            self.draw_text_line(0, y, &t, false);
        }
    }
}
