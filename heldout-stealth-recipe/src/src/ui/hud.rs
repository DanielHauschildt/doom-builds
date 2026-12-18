//! Messages, chat and the map title (chapter 10 §2), and the border strips behind them (§0.5).
use crate::event::*;
use crate::game::Game;
use crate::ui::gfx::{draw_pic, Pic};
use crate::video::SCREENWIDTH;
use crate::wad::Wad;

/// Most characters of a line.
pub const MAXLINELENGTH: usize = 80;
/// How long a message stays (tics).
pub const MSGTIMEOUT: i32 = 140;
/// Chat address "everybody".
pub const BROADCAST: u8 = 5;
const QUEUESIZE: usize = 128;

/// Which list of level names Doom II uses for the map title (10 §2.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TitleSet { Doom2, Plutonia, Tnt }

/// Shift table of 10 §2.4. Letters become capitals in any case.
pub fn shift_xform(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) { return c - 32; }
    if !(0..128).contains(&c) { return c; }
    match c as u8 {
        b'\'' => b'"' as i32, b',' => b'<' as i32, b'-' => b'_' as i32, b'.' => b'>' as i32, b'/' => b'?' as i32,
        b'\\' => b'!' as i32, b'1' => b'!' as i32, b'2' => b'@' as i32, b'3' => b'#' as i32, b'4' => b'$' as i32,
        b'5' => b'%' as i32, b'6' => b'^' as i32, b'7' => b'&' as i32, b'8' => b'*' as i32, b'9' => b'(' as i32,
        b'0' => b')' as i32, b';' => b':' as i32, b'=' => b'+' as i32, b'`' => b'\'' as i32,
        _ => c,
    }
}

/// The font of 10 §0.3.
pub struct Font { pub chars: Vec<Pic>, pub height: i32 }

impl Font {
    pub fn load(wad: &Wad) -> Font {
        let chars: Vec<Pic> = (33..=95).map(|c| Pic::load(wad, &format!("STCFN{:03}", c))).collect();
        let height = chars[0].height();
        Font { chars, height }
    }
    /// The graphic of a character (after making it a capital), if the font has one.
    pub fn glyph(&self, c: u8) -> Option<&Pic> {
        let c = c.to_ascii_uppercase();
        if c != b' ' && (33..=95).contains(&c) { Some(&self.chars[(c - 33) as usize]) } else { None }
    }
    /// Width of a text (10 §0.3).
    pub fn text_width(&self, s: &[u8]) -> i32 { s.iter().map(|&c| self.glyph(c).map(|p| p.width()).unwrap_or(4)).sum() }
    /// Draws one line from left to right (10 §2.1), optionally with the cursor `_`.
    pub fn draw_line(&self, screen: &mut [u8], x: i32, y: i32, s: &[u8], cursor: bool) {
        let mut x = x;
        for &c in s {
            match self.glyph(c) {
                Some(p) => {
                    let w = p.width();
                    if x + w > SCREENWIDTH as i32 { break; }
                    draw_pic(screen, x, y, p);
                    x += w;
                }
                None => {
                    x += 4;
                    if x >= SCREENWIDTH as i32 { break; }
                }
            }
        }
        if cursor {
            let u = self.glyph(b'_').unwrap();
            if x + u.width() <= SCREENWIDTH as i32 { draw_pic(screen, x, y, u); }
        }
    }
}

fn add_char(line: &mut Vec<u8>, c: u8) -> bool {
    if line.len() >= MAXLINELENGTH { return false; }
    line.push(c);
    true
}

/// HUlib_keyInIText: a character from space to `_` is added, backspace removes, Enter is accepted.
fn key_in_line(line: &mut Vec<u8>, c: i32) -> bool {
    if (b' ' as i32..=b'_' as i32).contains(&c) { add_char(line, c as u8); }
    else if c == KEY_BACKSPACE { line.pop(); }
    else if c != KEY_ENTER { return false; }
    true
}

pub struct Hud {
    pub font: Font,
    /// Setting `show_messages` (the menu switches it).
    pub show_messages: bool,
    /// The waiting message has priority (set by the menu item / F8 together with the player's message).
    pub message_priority: bool,
    /// Setting `chatmacro0..9`.
    pub chat_macros: [String; 10],
    /// Doom II level name list.
    pub title_set: TitleSet,

    message_protected: bool,
    message_on: bool,
    message_counter: i32,
    message_line: Vec<u8>,
    chat_on: bool,
    chat_line: Vec<u8>,
    input_lines: [Vec<u8>; 4],
    chat_dest: [i32; 4],
    title: Vec<u8>,
    shiftdown: bool,
    altdown: bool,
    queue: [u8; QUEUESIZE],
    head: usize,
    tail: usize,
    num_nobrainers: i32,
}

impl Hud {
    pub fn new(wad: &Wad, game: &Game) -> Hud {
        Hud {
            font: Font::load(wad),
            show_messages: true,
            message_priority: false,
            chat_macros: std::array::from_fn(|i| game.info.text(&format!("chat macro {}", i)).to_string()),
            title_set: TitleSet::Doom2,
            message_protected: false, message_on: false, message_counter: 0, message_line: Vec::new(),
            chat_on: false, chat_line: Vec::new(), input_lines: Default::default(), chat_dest: [0; 4], title: Vec::new(),
            shiftdown: false, altdown: false, queue: [0; QUEUESIZE], head: 0, tail: 0, num_nobrainers: 0,
        }
    }

    pub fn font_height(&self) -> i32 { self.font.height }
    pub fn chat_open(&self) -> bool { self.chat_on }
    pub fn message_shown(&self) -> bool { self.message_on }

    /// The local player's body was created (level start, rebirth): 10 §2.1.
    pub fn start(&mut self, game: &mut Game) {
        self.message_on = false;
        self.message_priority = false;
        self.message_protected = false;
        self.chat_on = false;
        self.message_line.clear();
        self.chat_line.clear();
        for l in self.input_lines.iter_mut() { l.clear(); }
        let cp = game.consoleplayer;
        game.players[cp].message = None;
        let key = if game.commercial() {
            if game.gamemap >= 1 && game.gamemap <= 32 {
                Some(match self.title_set {
                    TitleSet::Doom2 => format!("title MAP{:02}", game.gamemap),
                    TitleSet::Plutonia => format!("title Plutonia MAP{:02}", game.gamemap),
                    TitleSet::Tnt => format!("title TNT MAP{:02}", game.gamemap),
                })
            } else { None }
        } else if game.gameepisode == 5 {
            Some("title episode 5".to_string())
        } else if (1..=4).contains(&game.gameepisode) && (1..=9).contains(&game.gamemap) {
            Some(format!("title E{}M{}", game.gameepisode, game.gamemap))
        } else { None };
        self.title.clear();
        if let Some(k) = key {
            for b in game.info.text(&k).bytes() { if !add_char(&mut self.title, b) { break; } }
        }
    }

    /// Shows a line as message at once (helper of the message widget: a new line, cut to 80 characters).
    fn set_message_line(&mut self, prefix: &str, msg: &[u8]) {
        self.message_line.clear();
        for b in prefix.bytes() { add_char(&mut self.message_line, b); }
        for &b in msg { add_char(&mut self.message_line, b); }
    }

    fn queue_chat_char(&mut self, game: &mut Game, c: u8) {
        if (self.head + 1) & (QUEUESIZE - 1) == self.tail {
            let cp = game.consoleplayer;
            game.players[cp].message = Some(game.info.text("chat unsent").to_string());
        } else {
            self.queue[self.head] = c;
            self.head = (self.head + 1) & (QUEUESIZE - 1);
        }
    }

    /// The chat letter for the next command that is made (10 §2.4): 0 if none waits.
    pub fn dequeue_chat_char(&mut self) -> u8 {
        if self.head != self.tail {
            let c = self.queue[self.tail];
            self.tail = (self.tail + 1) & (QUEUESIZE - 1);
            c
        } else { 0 }
    }

    /// Chat and Enter (10 §2.3, §2.4). Call first in a level (before cheats and the automap). Returns true if used up.
    pub fn responder(&mut self, game: &mut Game, ev: &Event) -> bool {
        let (down, key) = match *ev { Event::KeyDown(k) => (true, k), Event::KeyUp(k) => (false, k), _ => return false };
        if key == KEY_RSHIFT { self.shiftdown = down; return false; }
        if key == KEY_RALT { self.altdown = down; return false; }
        if !down { return false; }
        let numplayers = game.playeringame.iter().filter(|&&b| b).count();
        let cp = game.consoleplayer;
        let mut eat = false;
        if !self.chat_on {
            if key == KEY_ENTER {
                self.message_on = true;
                self.message_counter = MSGTIMEOUT;
                eat = true;
            } else if game.netgame && key == b't' as i32 {
                eat = true; self.chat_on = true;
                self.chat_line.clear();
                self.queue_chat_char(game, BROADCAST);
            } else if game.netgame && numplayers > 2 {
                const DEST: [u8; 4] = [b'g', b'i', b'b', b'r'];
                for i in 0..4 {
                    if key == DEST[i] as i32 {
                        if game.playeringame[i] && i != cp {
                            eat = true; self.chat_on = true;
                            self.chat_line.clear();
                            self.queue_chat_char(game, BROADCAST);
                            break;
                        } else if i == cp {
                            self.num_nobrainers += 1;
                            let n = self.num_nobrainers;
                            let k = if n < 3 { 1 } else if n < 6 { 2 } else if n < 9 { 3 } else if n < 32 { 4 } else { 5 };
                            game.players[cp].message = Some(game.info.text(&format!("chat to yourself {}", k)).to_string());
                        }
                    }
                }
            }
        } else if self.altdown {
            let d = key - b'0' as i32;
            if !(0..=9).contains(&d) { return false; }
            let text = self.chat_macros[d as usize].clone();
            self.queue_chat_char(game, KEY_ENTER as u8);
            for b in text.bytes() { self.queue_chat_char(game, b); }
            self.queue_chat_char(game, KEY_ENTER as u8);
            self.chat_on = false;
            game.players[cp].message = Some(text);
            eat = true;
        } else {
            let mut c = key;
            if self.shiftdown || (b'a' as i32..=b'z' as i32).contains(&c) { c = shift_xform(c); }
            eat = key_in_line(&mut self.chat_line, c);
            if eat { self.queue_chat_char(game, c as u8); }
            if c == KEY_ENTER {
                self.chat_on = false;
                if !self.chat_line.is_empty() {
                    game.players[cp].message = Some(String::from_utf8_lossy(&self.chat_line).to_string());
                }
            } else if c == KEY_ESCAPE {
                self.chat_on = false;
            }
        }
        eat
    }

    /// Once per tic of a level, after the status bar and the automap, also while paused (10 §2.2).
    pub fn ticker(&mut self, game: &mut Game) {
        if self.message_counter != 0 {
            self.message_counter -= 1;
            if self.message_counter == 0 { self.message_on = false; self.message_protected = false; }
        }
        let cp = game.consoleplayer;
        if self.show_messages || self.message_priority {
            if game.players[cp].message.is_some() && (!self.message_protected || self.message_priority) {
                let m = game.players[cp].message.take().unwrap();
                self.set_message_line("", m.as_bytes());
                self.message_on = true;
                self.message_counter = MSGTIMEOUT;
                self.message_protected = self.message_priority;
                self.message_priority = false;
            }
        }
        if game.netgame {
            for i in 0..4 {
                if !game.playeringame[i] || i == cp { continue; }
                let c = game.players[i].cmd.chatchar;
                if c == 0 { continue; }
                if (c as i8) <= BROADCAST as i8 {
                    self.chat_dest[i] = c as i8 as i32;
                } else {
                    let mut ci = c as i32;
                    if (b'a' as i32..=b'z' as i32).contains(&ci) { ci = shift_xform(ci); }
                    let rc = key_in_line(&mut self.input_lines[i], ci);
                    if rc && ci == KEY_ENTER {
                        if !self.input_lines[i].is_empty() && (self.chat_dest[i] == cp as i32 + 1 || self.chat_dest[i] == BROADCAST as i32) {
                            let prefix = game.info.text(&format!("chat player {}", i)).to_string();
                            let line = self.input_lines[i].clone();
                            self.set_message_line(&prefix, &line);
                            self.message_protected = true;
                            self.message_on = true;
                            self.message_counter = MSGTIMEOUT;
                            let sfx = if game.commercial() { crate::tables::SFX_RADIO } else { crate::tables::SFX_TINK };
                            game.sound.start(&mut game.rng, None, sfx, None);
                        }
                        self.input_lines[i].clear();
                    }
                }
                game.players[i].cmd.chatchar = 0;
            }
        }
    }

    /// Draws message, chat line and (with the automap open) the map title (10 §0.4 step 4, last in a level).
    pub fn drawer(&self, screen: &mut [u8], automap_open: bool) {
        if self.message_on { self.font.draw_line(screen, 0, 0, &self.message_line, false); }
        if self.chat_on { self.font.draw_line(screen, 0, self.font.height + 1, &self.chat_line, true); }
        if automap_open { self.font.draw_line(screen, 0, 167 - self.font.height, &self.title, false); }
    }

    /// 10 §0.5 "behind texts" (§0.4 step 3): before a level picture with the automap closed and a view narrower
    /// than 320, the rows of the message and chat lines get the border pattern back from `background`
    /// (the screen holding the view border) wherever they lie outside the view (x, y, width, height in pixels).
    /// In low detail the right strip is restored at x + width / 2 in rows the view covers (original mistake).
    pub fn restore_text_strips(&self, screen: &mut [u8], background: &[u8], vx: i32, vy: i32, vw: i32, vh: i32, low_detail: bool) {
        if vx == 0 || vw >= SCREENWIDTH as i32 { return; }
        let lh = self.font.height + 1;
        let copy = |screen: &mut [u8], off: usize, len: usize| {
            let end = (off + len).min(screen.len());
            if off < end { screen[off..end].copy_from_slice(&background[off..end]); }
        };
        for ly in [0, self.font.height + 1] {
            for y in ly..ly + lh {
                if y < 0 || y >= 200 { continue; }
                let row = y as usize * SCREENWIDTH;
                if y < vy || y >= vy + vh {
                    copy(screen, row, SCREENWIDTH);
                } else {
                    copy(screen, row, vx as usize);
                    let rx = if low_detail { vx + vw / 2 } else { vx + vw };
                    copy(screen, row + rx as usize, vx as usize);
                }
            }
        }
    }
}
