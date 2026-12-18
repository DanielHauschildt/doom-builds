//! Messages, chat and map title (chapter 10 §2).
use std::collections::VecDeque;

use crate::event::Event;
use crate::game::*;
use crate::input::sc;
use crate::ui::display::Frontend;
use crate::video::{patch_size, Screen, SCREENWIDTH};
use crate::wad::Wad;

/// Characters with which chat letters travel: Enter and Backspace.
pub const CHAT_ENTER: u8 = 13;
pub const CHAT_BACKSPACE: u8 = 127;
/// Address "everybody".
pub const CHAT_BROADCAST: u8 = 5;
const MAXLINE: usize = 80;
const MSGTIMEOUT: i32 = 140;
const QUEUESIZE: usize = 127;

pub struct HudState {
    /// lump numbers of `stcfn033`..`stcfn095`
    pub font: Vec<usize>,
    pub font_height: i32,
    pub message: String,
    pub message_on: bool,
    pub message_counter: i32,
    /// the shown message is protected
    pub nottobefuckedwith: bool,
    /// the waiting message has priority (set by the menu with `priority_message`)
    pub dontfuckwithme: bool,
    pub chat_on: bool,
    pub chat_line: String,
    pub title: String,
    /// lines and addresses of the other players (§2.5)
    pub inputbuffer: [String; 4],
    pub chat_dest: [u8; 4],
    pub shiftdown: bool,
    pub altdown: bool,
    /// times the own chat key was pressed since the program start
    pub num_nobrainers: i32,
    /// Chat letters waiting to be sent (at most 127). The platform takes one per command it makes:
    /// `cmd.chatchar = g.hud.chat_queue.pop_front().unwrap_or(0)` (or by moving it into `InputState::chat_queue`).
    pub chat_queue: VecDeque<u8>,
    /// the setting "messages on", copied from the settings by `sync_settings`
    pub show_messages: bool,
    /// border pattern behind the texts, cached for a view geometry (§0.5)
    border: Option<((i32, i32, i32, i32), Screen)>,
}

impl Default for HudState {
    fn default() -> Self {
        HudState {
            font: Vec::new(), font_height: 7, message: String::new(), message_on: false, message_counter: 0,
            nottobefuckedwith: false, dontfuckwithme: false, chat_on: false, chat_line: String::new(), title: String::new(),
            inputbuffer: Default::default(), chat_dest: [0; 4], shiftdown: false, altdown: false, num_nobrainers: 0,
            chat_queue: VecDeque::new(), show_messages: true, border: None,
        }
    }
}

fn load_font(g: &mut Game) {
    if !g.hud.font.is_empty() { return; }
    g.hud.font = (33..=95).map(|c| g.wad.get(&format!("STCFN{:03}", c))).collect();
    g.hud.font_height = patch_size(g.wad.data(g.hud.font[0])).1;
}

/// The map title of the current level (§2.1).
fn map_title(g: &Game) -> String {
    let key = if g.gamemode == GameMode::Commercial {
        if g.map >= 33 || g.map < 1 { return String::new(); }
        let iw = g.wad.iwad_name.to_ascii_lowercase();
        let pack = if iw.ends_with("plutonia.wad") { "Plutonia " } else if iw.ends_with("tnt.wad") { "TNT " } else { "" };
        format!("title {}MAP{:02}", pack, g.map)
    } else if g.episode == 5 {
        "title episode 5".to_string()
    } else {
        format!("title E{}M{}", g.episode, g.map)
    };
    g.info.text(&key).to_string()
}

/// The local player's body is created (level start or rebirth).
pub fn start(g: &mut Game) {
    load_font(g);
    let title = map_title(g);
    let h = &mut g.hud;
    h.message_on = false;
    h.message.clear();
    h.dontfuckwithme = false;
    h.nottobefuckedwith = false;
    h.chat_on = false;
    h.chat_line.clear();
    for b in h.inputbuffer.iter_mut() { b.clear(); }
    h.title = title;
}

/// Gives the local player a message that is shown even when messages are switched off (menu item and F8, §2.2).
pub fn priority_message(g: &mut Game, text: &str) {
    let cp = g.consoleplayer;
    g.players[cp].message = Some(text.to_string());
    g.hud.dontfuckwithme = true;
}

fn add_char(line: &mut String, c: u8) {
    if line.len() < MAXLINE { line.push(c as char); }
}

/// A key of a chat line (`HUlib_keyInIText`): true if it was taken.
fn key_in_line(line: &mut String, c: u8) -> bool {
    if (b' '..=b'_').contains(&c) { add_char(line, c); true }
    else if c == CHAT_BACKSPACE || c == 8 { line.pop(); true }
    else { c == CHAT_ENTER }
}

/// The shift table of §2.4; small letters always become capitals.
fn shiftxform(c: u8, shift: bool) -> u8 {
    if c.is_ascii_lowercase() { return c - 32; }
    if !shift { return c; }
    match c {
        b'\'' => b'"', b',' => b'<', b'-' => b'_', b'.' => b'>', b'/' => b'?', b'\\' => b'!',
        b'1' => b'!', b'2' => b'@', b'3' => b'#', b'4' => b'$', b'5' => b'%', b'6' => b'^', b'7' => b'&', b'8' => b'*', b'9' => b'(', b'0' => b')',
        b';' => b':', b'=' => b'+', b'`' => b'\'',
        _ => c,
    }
}

fn queue_chat_char(g: &mut Game, c: u8) {
    if g.hud.chat_queue.len() >= QUEUESIZE {
        let t = g.info.text("chat unsent").to_string();
        g.players[g.consoleplayer].message = Some(t);
    } else {
        g.hud.chat_queue.push_back(c);
    }
}

/// Takes the next chat letter for a command (0 if none waits).
pub fn dequeue_chat_char(g: &mut Game) -> u8 { g.hud.chat_queue.pop_front().unwrap_or(0) }

/// Once per tic of a level, after the status bar and the automap (§2.2).
pub fn ticker(g: &mut Game) {
    // the messages item of the menu and F8 show their message with priority
    if g.menu.message_priority { g.menu.message_priority = false; g.hud.dontfuckwithme = true; }
    let cp = g.consoleplayer;
    let show = g.hud.show_messages;
    let h = &mut g.hud;
    if h.message_counter != 0 {
        h.message_counter -= 1;
        if h.message_counter == 0 { h.message_on = false; h.nottobefuckedwith = false; }
    }
    if show || h.dontfuckwithme {
        if g.players[cp].message.is_some() && (!h.nottobefuckedwith || h.dontfuckwithme) {
            let m = g.players[cp].message.take().unwrap();
            h.message = m.chars().take(MAXLINE).collect();
            h.message_on = true;
            h.message_counter = MSGTIMEOUT;
            h.nottobefuckedwith = h.dontfuckwithme;
            h.dontfuckwithme = false;
        }
    }
    if g.netgame {
        for i in 0..4 {
            if !g.playeringame[i] || i == cp { continue; }
            let mut c = g.players[i].cmd.chatchar;
            if c == 0 { continue; }
            if c <= CHAT_BROADCAST {
                g.hud.chat_dest[i] = c;
            } else {
                if c.is_ascii_lowercase() { c -= 32; }
                let rc = key_in_line(&mut g.hud.inputbuffer[i], c);
                if rc && c == CHAT_ENTER {
                    let d = g.hud.chat_dest[i];
                    if !g.hud.inputbuffer[i].is_empty() && (d as usize == cp + 1 || d == CHAT_BROADCAST) {
                        let msg = format!("{}{}", g.info.text(&format!("chat player {}", i)), g.hud.inputbuffer[i]);
                        let h = &mut g.hud;
                        h.message = msg.chars().take(MAXLINE).collect();
                        h.nottobefuckedwith = true;
                        h.message_on = true;
                        h.message_counter = MSGTIMEOUT;
                        let sfx = if g.gamemode == GameMode::Commercial { crate::data::tables::SFX_RADIO } else { crate::data::tables::SFX_TINK };
                        g.start_sound(None, sfx);
                    }
                    g.hud.inputbuffer[i].clear();
                }
            }
            g.players[i].cmd.chatchar = 0;
        }
    }
}

/// Tells the message ticker whether messages are switched on (the setting `show_messages`). Called by `responder`
/// and `drawer` with the front end's settings; the menu may call it right after changing the setting.
pub fn sync_settings(g: &mut Game, f: &Frontend) { g.hud.show_messages = f.settings.show_messages != 0; }

/// Keys for chat and Enter (§2.3, §2.4). True if the key is used up.
pub fn responder(g: &mut Game, f: &mut Frontend, ev: &Event) -> bool {
    sync_settings(g, f);
    let (down, scan, ch) = match *ev {
        Event::KeyDown(s, c) => (true, s, c),
        Event::KeyUp(s, c) => (false, s, c),
        _ => return false,
    };
    if scan == sc::SHIFT || scan == 42 { g.hud.shiftdown = down; return false; }
    if scan == sc::ALT { g.hud.altdown = down; return false; }
    if !down { return false; }
    let cp = g.consoleplayer;
    let numplayers = g.playeringame.iter().filter(|&&b| b).count();
    let key = if scan == sc::ENTER { CHAT_ENTER } else if scan == sc::BACKSPACE { CHAT_BACKSPACE } else { ch };
    let mut eat = false;
    if !g.hud.chat_on {
        if key == CHAT_ENTER {
            g.hud.message_on = true;
            g.hud.message_counter = MSGTIMEOUT;
            eat = true;
        } else if g.netgame && key == b't' {
            g.hud.chat_on = true;
            eat = true;
            g.hud.chat_line.clear();
            queue_chat_char(g, CHAT_BROADCAST);
        } else if g.netgame && numplayers > 2 {
            const DEST: [u8; 4] = [b'g', b'i', b'b', b'r'];
            for i in 0..4 {
                if key == DEST[i] {
                    if g.playeringame[i] && i != cp {
                        g.hud.chat_on = true;
                        eat = true;
                        g.hud.chat_line.clear();
                        queue_chat_char(g, i as u8 + 1);
                        break;
                    } else if i == cp {
                        g.hud.num_nobrainers += 1;
                        let n = g.hud.num_nobrainers;
                        let k = if n < 3 { 1 } else if n < 6 { 2 } else if n < 9 { 3 } else if n < 32 { 4 } else { 5 };
                        let t = g.info.text(&format!("chat to yourself {}", k)).to_string();
                        g.players[cp].message = Some(t);
                    }
                }
            }
        }
    } else if g.hud.altdown {
        if !key.is_ascii_digit() { return false; }
        let n = (key - b'0') as usize;
        let macro_text = f.settings.chatmacros[n].clone();
        queue_chat_char(g, CHAT_ENTER);
        for b in macro_text.bytes() { queue_chat_char(g, b); }
        queue_chat_char(g, CHAT_ENTER);
        g.hud.chat_on = false;
        g.players[cp].message = Some(macro_text);
        eat = true;
    } else {
        let c = shiftxform(key, g.hud.shiftdown);
        eat = key_in_line(&mut g.hud.chat_line, c);
        if eat { queue_chat_char(g, c); }
        if c == CHAT_ENTER {
            g.hud.chat_on = false;
            if !g.hud.chat_line.is_empty() { g.players[cp].message = Some(g.hud.chat_line.clone()); }
        }
    }
    eat
}

/// Draws a line of text (§2.1); `cursor` adds `_` at the end if it fits.
pub fn draw_text(wad: &Wad, font: &[usize], scr: &mut Screen, x0: i32, y: i32, text: &str, cursor: bool) {
    let mut x = x0;
    for &b in text.as_bytes().iter().take(MAXLINE) {
        let c = b.to_ascii_uppercase();
        if c != b' ' && (b'!'..=b'_').contains(&c) {
            let p = wad.data(font[(c - b'!') as usize]);
            let w = patch_size(p).0;
            if x + w > SCREENWIDTH as i32 { break; }
            scr.draw_patch(x, y, p);
            x += w;
        } else {
            x += 4;
            if x >= SCREENWIDTH as i32 { break; }
        }
    }
    if cursor {
        let p = wad.data(font[(b'_' - b'!') as usize]);
        if x + patch_size(p).0 <= SCREENWIDTH as i32 { scr.draw_patch(x, y, p); }
    }
}

/// Width of a text in the font (§0.3).
pub fn text_width(g: &mut Game, text: &str) -> i32 {
    load_font(g);
    text.bytes().map(|b| {
        let c = b.to_ascii_uppercase();
        if c != b' ' && (b'!'..=b'_').contains(&c) { patch_size(g.wad.data(g.hud.font[(c - b'!') as usize])).0 } else { 4 }
    }).sum()
}

/// Message, chat line and (with the automap open) map title, in this order (§2.1). Called last in a level picture.
pub fn drawer(g: &mut Game, f: &mut Frontend) {
    sync_settings(g, f);
    load_font(g);
    let h = &g.hud;
    let fh = h.font_height;
    if h.message_on { draw_text(&g.wad, &h.font, &mut f.screen, 0, 0, &h.message, false); }
    if h.chat_on { draw_text(&g.wad, &h.font, &mut f.screen, 0, fh + 1, &h.chat_line, true); }
    if g.automapactive { draw_text(&g.wad, &h.font, &mut f.screen, 0, 167 - fh, &h.title, false); }
}

/// Builds the border pattern of chapter 09 §14.1 for the current view (rows 0..167).
fn build_border(g: &Game, f: &Frontend) -> Screen {
    let mut s = Screen::default();
    let flat = g.wad.lump(if g.gamemode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" });
    for y in 0..168 {
        for x in 0..SCREENWIDTH {
            s.pixels[y * SCREENWIDTH + x] = flat.get((y & 63) * 64 + (x & 63)).copied().unwrap_or(0);
        }
    }
    let r = &f.renderer;
    let (l, t) = (r.viewwindowx, r.viewwindowy);
    let (rr, b) = (l + r.scaledviewwidth - 1, t + r.viewheight - 1);
    let w = &g.wad;
    let mut x = l;
    while x <= rr { s.draw_patch(x, t - 8, w.lump("BRDR_T")); x += 8; }
    let mut x = l;
    while x <= rr { s.draw_patch(x, b + 1, w.lump("BRDR_B")); x += 8; }
    let mut y = t;
    while y <= b { s.draw_patch(l - 8, y, w.lump("BRDR_L")); y += 8; }
    let mut y = t;
    while y <= b { s.draw_patch(rr + 1, y, w.lump("BRDR_R")); y += 8; }
    s.draw_patch(l - 8, t - 8, w.lump("BRDR_TL"));
    s.draw_patch(rr + 1, t - 8, w.lump("BRDR_TR"));
    s.draw_patch(l - 8, b + 1, w.lump("BRDR_BL"));
    s.draw_patch(rr + 1, b + 1, w.lump("BRDR_BR"));
    s
}

/// Restores the view border strips behind message and chat (chapter 10 §0.4 step 3, §0.5), from `border`
/// (a 320 x 200 buffer holding the border pattern in rows 0..167).
pub fn erase_from(g: &mut Game, f: &mut Frontend, border: &[u8]) {
    let r = &f.renderer;
    if g.automapactive || r.viewwindowx == 0 { return; }
    let lh = g.hud.font_height + 1;
    let vx = r.viewwindowx;
    // in low detail the view's width in its own columns is half the screen width (original mistake)
    let viewwidth = if r.detail != 0 { r.scaledviewwidth / 2 } else { r.scaledviewwidth };
    let px = &mut f.screen.pixels;
    let mut copy = |ofs: usize, n: usize| {
        let e = (ofs + n).min(px.len()).min(border.len());
        if ofs < e { px[ofs..e].copy_from_slice(&border[ofs..e]); }
    };
    for line_y in [0, g.hud.font_height + 1] {
        for y in line_y..line_y + lh {
            let ofs = y as usize * SCREENWIDTH;
            if y < r.viewwindowy || y >= r.viewwindowy + r.viewheight {
                copy(ofs, SCREENWIDTH);
            } else {
                copy(ofs, vx as usize);
                copy(ofs + (vx + viewwidth) as usize, vx as usize);
            }
        }
    }
}

/// Restores the view border strips behind message and chat (chapter 10 §0.4 step 3). Builds the border pattern
/// itself (cached per view geometry); display code that keeps its own border buffer can call `erase_from`.
pub fn erase(g: &mut Game, f: &mut Frontend) {
    load_font(g);
    let r = &f.renderer;
    if g.automapactive || r.viewwindowx == 0 { return; }
    let key = (r.viewwindowx, r.viewwindowy, r.scaledviewwidth, r.viewheight);
    let ok = matches!(&g.hud.border, Some((k, _)) if *k == key);
    if !ok { let b = build_border(g, f); g.hud.border = Some((key, b)); }
    let (_, b) = g.hud.border.take().unwrap();
    erase_from(g, f, &b.pixels);
    g.hud.border = Some((key, b));
}
