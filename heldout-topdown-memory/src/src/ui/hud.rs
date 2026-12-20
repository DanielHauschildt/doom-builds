//! Messages, the level title of the automap and the chat line (hu_stuff), plus text drawing helpers.

use super::keys::*;
use super::{Event, Settings, UiShared};
use crate::game::*;
use crate::render::screen::{Gfx, Screen};

pub const HU_FONTSTART: u8 = b'!';
pub const HU_FONTEND: u8 = b'_';
pub const HU_MSGTIMEOUT: i32 = 4 * TICRATE;
const HU_BROADCAST: u8 = 5;
const HU_MAXLINELENGTH: usize = 80;
const QUEUESIZE: usize = 128;

/// Marks a message (as the first character) that is shown even with messages off
/// ("message_dontfuckwithme" of the original), used by the menu for MSGOFF.
pub const FORCED_MESSAGE: char = '\u{1}';

fn glyph_name(c: u8) -> String {
    format!("STCFN{:03}", c)
}

/// Width of a text in the small font (upper case, unknown characters 4 wide).
pub fn text_width(gfx: &Gfx, text: &str) -> i32 {
    let mut w = 0;
    for ch in text.bytes() {
        let c = ch.to_ascii_uppercase();
        if (HU_FONTSTART..=HU_FONTEND).contains(&c) {
            if let Some(p) = gfx.patch(&glyph_name(c)) {
                w += p.width;
                continue;
            }
        }
        w += 4;
    }
    w
}

/// Height of a line of the small font.
pub fn font_height(gfx: &Gfx) -> i32 {
    gfx.patch("STCFN033").map(|p| p.height).unwrap_or(7)
}

/// Draws one line of text in the small font (as HUlib_drawTextLine and M_WriteText; '\n' starts a new
/// line at x). Returns the x after the text.
pub fn draw_text(gfx: &Gfx, scr: &mut Screen, x: i32, y: i32, text: &str) -> i32 {
    let mut cx = x;
    let mut cy = y;
    for ch in text.bytes() {
        if ch == b'\n' {
            cx = x;
            cy += 12;
            continue;
        }
        let c = ch.to_ascii_uppercase();
        if c != b' ' && (HU_FONTSTART..=HU_FONTEND).contains(&c) {
            if let Some(p) = gfx.patch(&glyph_name(c)) {
                if cx + p.width > 320 {
                    break;
                }
                scr.draw_patch_lo(cx, cy, &p);
                cx += p.width;
                continue;
            }
        }
        cx += 4;
        if cx >= 320 {
            break;
        }
    }
    cx
}

fn shiftxform(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        return c - 32;
    }
    let map: &[(u8, u8)] = &[
        (b'1', b'!'), (b'2', b'@'), (b'3', b'#'), (b'4', b'$'), (b'5', b'%'), (b'6', b'^'), (b'7', b'&'), (b'8', b'*'),
        (b'9', b'('), (b'0', b')'), (b'-', b'_'), (b'=', b'+'), (b'[', b'['), (b']', b']'), (b';', b':'), (b'\'', b'"'),
        (b',', b'<'), (b'.', b'>'), (b'/', b'?'), (b'`', b'\''),
    ];
    for &(a, b) in map {
        if c == a as i32 {
            return b as i32;
        }
    }
    c
}

#[derive(Default, Clone)]
struct IText {
    text: String,
}

impl IText {
    /// HUlib_keyInIText
    fn key_in(&mut self, c: i32) -> bool {
        if c >= b' ' as i32 && c <= b'_' as i32 {
            if self.text.len() < HU_MAXLINELENGTH {
                self.text.push(c as u8 as char);
            }
        } else if c == KEY_BACKSPACE {
            self.text.pop();
        } else if c != KEY_ENTER {
            return false;
        }
        true
    }
}

pub struct Hud {
    message: String,
    message_on: bool,
    message_counter: i32,
    message_nottobefuckedwith: bool,
    message_dontfuckwithme: bool,
    title: String,
    chat: IText,
    inputbuffer: [IText; MAXPLAYERS],
    chat_dest: [u8; MAXPLAYERS],
    lastmessage: String,
    shiftdown: bool,
    altdown: bool,
    num_nobrainers: i32,
    queue: std::collections::VecDeque<u8>,
}

impl Default for Hud {
    fn default() -> Self {
        Self::new()
    }
}

impl Hud {
    pub fn new() -> Hud {
        Hud {
            message: String::new(),
            message_on: false,
            message_counter: 0,
            message_nottobefuckedwith: false,
            message_dontfuckwithme: false,
            title: String::new(),
            chat: IText::default(),
            inputbuffer: Default::default(),
            chat_dest: [0; MAXPLAYERS],
            lastmessage: String::new(),
            shiftdown: false,
            altdown: false,
            num_nobrainers: 0,
            queue: Default::default(),
        }
    }

    /// HU_Start
    pub fn start(&mut self, game: &Game) {
        self.message_on = false;
        self.message_dontfuckwithme = false;
        self.message_nottobefuckedwith = false;
        self.message.clear();
        self.chat = IText::default();
        for b in self.inputbuffer.iter_mut() {
            *b = IText::default();
        }
        let key = if game.is_commercial() {
            format!("HUSTR_{}", game.gamemap)
        } else {
            format!("HUSTR_E{}M{}", game.gameepisode, game.gamemap)
        };
        self.title = game.info.s(&key).to_string();
    }

    fn player_name(game: &Game, i: usize) -> String {
        let k = ["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"][i];
        game.info.s(k).to_string()
    }

    /// HU_Ticker
    pub fn ticker(&mut self, game: &mut Game, settings: &Settings, _sh: &UiShared) {
        if self.message_counter > 0 {
            self.message_counter -= 1;
            if self.message_counter == 0 {
                self.message_on = false;
                self.message_nottobefuckedwith = false;
            }
        }
        let cp = game.consoleplayer;
        if let Some(m) = game.players[cp].message.clone() {
            let (forced, text) = match m.strip_prefix(FORCED_MESSAGE) {
                Some(t) => (true, t.to_string()),
                None => (false, m.clone()),
            };
            if forced {
                self.message_dontfuckwithme = true;
            }
            if settings.show_messages || self.message_dontfuckwithme {
                if !self.message_nottobefuckedwith || self.message_dontfuckwithme {
                    self.message = text;
                    game.players[cp].message = None;
                    self.message_on = true;
                    self.message_counter = HU_MSGTIMEOUT;
                    self.message_nottobefuckedwith = self.message_dontfuckwithme;
                    self.message_dontfuckwithme = false;
                }
            } else {
                game.players[cp].message = None;
            }
        }
        if game.netgame {
            for i in 0..MAXPLAYERS {
                if !game.playeringame[i] || i == cp {
                    continue;
                }
                let mut c = game.players[i].cmd.chatchar as i32;
                if c == 0 {
                    continue;
                }
                if c <= HU_BROADCAST as i32 {
                    self.chat_dest[i] = c as u8;
                } else {
                    if (b'a' as i32..=b'z' as i32).contains(&c) {
                        c = shiftxform(c);
                    }
                    let rc = self.inputbuffer[i].key_in(c);
                    if rc && c == KEY_ENTER {
                        if !self.inputbuffer[i].text.is_empty()
                            && (self.chat_dest[i] as usize == cp + 1 || self.chat_dest[i] == HU_BROADCAST)
                        {
                            self.message = format!("{}{}", Self::player_name(game, i), self.inputbuffer[i].text);
                            self.message_nottobefuckedwith = true;
                            self.message_on = true;
                            self.message_counter = HU_MSGTIMEOUT;
                            let s = if game.is_commercial() { SFX_RADIO } else { SFX_TINK };
                            game.start_sound(SoundOrigin::None, s);
                        }
                        self.inputbuffer[i] = IText::default();
                    }
                }
                game.players[i].cmd.chatchar = 0;
            }
        }
    }

    fn queue_chat_char(&mut self, game: &mut Game, c: u8) {
        if self.queue.len() >= QUEUESIZE - 1 {
            let cp = game.consoleplayer;
            game.players[cp].message = Some(game.info.s("HUSTR_MSGU").to_string());
        } else {
            self.queue.push_back(c);
        }
    }

    /// HU_dequeueChatChar
    pub fn dequeue_chat_char(&mut self) -> u8 {
        self.queue.pop_front().unwrap_or(0)
    }

    /// HU_Responder
    pub fn responder(&mut self, game: &mut Game, sh: &mut UiShared, settings: &Settings, ev: &Event) -> bool {
        let (down, key) = match *ev {
            Event::KeyDown(k) => (true, k),
            Event::KeyUp(k) => (false, k),
            _ => return false,
        };
        if key == KEY_RSHIFT {
            self.shiftdown = down;
            return false;
        }
        if key == KEY_RALT || key == KEY_LALT {
            self.altdown = down;
            return false;
        }
        if !down {
            return false;
        }
        let cp = game.consoleplayer;
        let numplayers = game.playeringame.iter().filter(|&&b| b).count();
        let mut eatkey = false;
        if !sh.chat_on {
            if key == KEY_ENTER {
                self.message_on = true;
                self.message_counter = HU_MSGTIMEOUT;
                eatkey = true;
            } else if game.netgame && key == b't' as i32 {
                eatkey = true;
                sh.chat_on = true;
                self.chat = IText::default();
                self.queue_chat_char(game, HU_BROADCAST);
            } else if game.netgame && numplayers > 2 {
                let dest = [b'g', b'i', b'b', b'r'];
                for i in 0..MAXPLAYERS {
                    if key == dest[i] as i32 {
                        if game.playeringame[i] && i != cp {
                            eatkey = true;
                            sh.chat_on = true;
                            self.chat = IText::default();
                            self.queue_chat_char(game, (i + 1) as u8);
                            break;
                        } else if i == cp {
                            self.num_nobrainers += 1;
                            let n = self.num_nobrainers;
                            let k = if n < 3 {
                                "HUSTR_TALKTOSELF1"
                            } else if n < 6 {
                                "HUSTR_TALKTOSELF2"
                            } else if n < 9 {
                                "HUSTR_TALKTOSELF3"
                            } else if n < 32 {
                                "HUSTR_TALKTOSELF4"
                            } else {
                                "HUSTR_TALKTOSELF5"
                            };
                            game.players[cp].message = Some(game.info.s(k).to_string());
                        }
                    }
                }
            }
        } else {
            let mut c = key;
            if self.altdown {
                let d = c - b'0' as i32;
                if !(0..=9).contains(&d) {
                    return false;
                }
                let mut macro_text = settings.chat_macros[d as usize].clone();
                if macro_text.is_empty() {
                    macro_text = game.info.s(&format!("HUSTR_CHATMACRO{}", d)).to_string();
                }
                self.queue_chat_char(game, KEY_ENTER as u8);
                for b in macro_text.bytes() {
                    self.queue_chat_char(game, b);
                }
                self.queue_chat_char(game, KEY_ENTER as u8);
                sh.chat_on = false;
                self.lastmessage = macro_text;
                game.players[cp].message = Some(self.lastmessage.clone());
                eatkey = true;
            } else {
                if self.shiftdown || (b'a' as i32..=b'z' as i32).contains(&c) {
                    c = shiftxform(c);
                }
                eatkey = self.chat.key_in(c);
                if eatkey && (0..256).contains(&c) {
                    self.queue_chat_char(game, c as u8);
                }
                if c == KEY_ENTER {
                    sh.chat_on = false;
                    if !self.chat.text.is_empty() {
                        self.lastmessage = self.chat.text.clone();
                        game.players[cp].message = Some(self.lastmessage.clone());
                    }
                } else if c == KEY_ESCAPE {
                    sh.chat_on = false;
                }
            }
        }
        eatkey
    }

    /// HU_Drawer
    pub fn drawer(&self, game: &Game, gfx: &Gfx, scr: &mut Screen, sh: &UiShared) {
        let _ = game;
        let h = font_height(gfx);
        if self.message_on && !self.message.is_empty() {
            draw_text(gfx, scr, 0, 0, &self.message);
        }
        if sh.chat_on {
            let y = h + 1;
            let x = draw_text(gfx, scr, 0, y, &self.chat.text);
            if let Some(p) = gfx.patch(&glyph_name(b'_')) {
                if x + p.width <= 320 {
                    scr.draw_patch_lo(x, y, &p);
                }
            }
        }
        if sh.automapactive {
            draw_text(gfx, scr, 0, 167 - h, &self.title);
        }
    }
}
