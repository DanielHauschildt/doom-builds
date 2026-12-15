//! Heads-up text: message line and automap title (spec 10 §10.2). Chat is not implemented: demos carry no
//! chat characters and there is no network play.
use crate::game::*;

pub struct Hud {
    pub message_on: bool, pub dontfuckwithme: bool, nottobefuckedwith: bool, counter: i32, pub show_messages: bool,
    line: String, line_upd: i32, laston: bool,
    title: String, title_upd: i32,
}
impl Hud {
    pub fn new() -> Hud {
        Hud { message_on: false, dontfuckwithme: false, nottobefuckedwith: false, counter: 0, show_messages: true, line: String::new(), line_upd: 0, laston: false, title: String::new(), title_upd: 0 }
    }
}

impl Game {
    pub fn hu_start(&mut self) {
        let t = if self.gamemode == COMMERCIAL {
            if self.gamemap <= 32 { self.s(&format!("HUSTR_{}", self.gamemap)) } else { String::new() }
        } else if self.gameepisode <= 4 {
            self.s(&format!("HUSTR_E{}M{}", self.gameepisode, self.gamemap))
        } else {
            "NEWLEVEL".into()
        };
        let h = &mut self.hu;
        h.message_on = false;
        h.dontfuckwithme = false;
        h.nottobefuckedwith = false;
        h.laston = true;
        h.line.clear();
        h.line_upd = 1;
        h.title = t;
        h.title_upd = 4;
    }
    pub fn hu_ticker(&mut self) {
        let pn = self.consoleplayer;
        let h = &mut self.hu;
        if h.counter != 0 {
            h.counter -= 1;
            if h.counter == 0 { h.message_on = false; h.nottobefuckedwith = false; }
        }
        if (h.show_messages || h.dontfuckwithme) && self.players[pn].message.is_some() && (!h.nottobefuckedwith || h.dontfuckwithme) {
            h.line = self.players[pn].message.take().unwrap();
            h.line.truncate(80);
            h.line_upd = 4;
            h.message_on = true;
            h.counter = 140;
            h.nottobefuckedwith = h.dontfuckwithme;
            h.dontfuckwithme = false;
        }
    }
    /// KEY_ENTER re-shows the last message.
    pub fn hu_responder(&mut self, key: i32) -> bool {
        if key == 13 { self.hu.message_on = true; self.hu.counter = 140; return true; }
        false
    }
    fn erase_line(&mut self, y: i32, upd: i32) {
        let (vx, vy, vw, vh) = (self.disp.rend.viewwindowx, self.disp.rend.viewwindowy, self.disp.rend.scaledviewwidth, self.disp.rend.viewheight);
        if self.automapactive || vx == 0 || upd == 0 { return; }
        for r in y..y + self.gfx.fonth + 1 {
            let o = (r * 320) as usize;
            let (a, b) = self.gfx.screens.split_at_mut(1);
            let mut copy = |from: usize, n: usize| a[0][from..from + n].copy_from_slice(&b[0][from..from + n]);
            if r < vy || r >= vy + vh {
                copy(o, 320);
            } else {
                copy(o, vx as usize);
                copy(o + (vx + vw) as usize, vx as usize);
            }
        }
    }
    pub fn hu_erase(&mut self) {
        if self.hu.laston && !self.hu.message_on { self.hu.line_upd = 4; }
        self.erase_line(0, self.hu.line_upd);
        self.hu.line_upd = (self.hu.line_upd - 1).max(0);
        self.hu.laston = self.hu.message_on;
        self.erase_line(167 - self.gfx.fonth, self.hu.title_upd);
        self.hu.title_upd = (self.hu.title_upd - 1).max(0);
    }
    fn draw_text_line(&mut self, mut x: i32, y: i32, s: &str) {
        for c in s.chars() {
            let c = if (c as u32) < 256 { c as u32 as u8 } else { b' ' };
            match Game::font_index(c) {
                Some(i) => {
                    let w = self.gfx.fontw[i];
                    if x + w > 320 { break; }
                    self.draw_char(x, y, i);
                    x += w;
                }
                None => { x += 4; if x >= 320 { break; } }
            }
        }
    }
    pub fn hu_drawer(&mut self) {
        if self.hu.message_on { let s = self.hu.line.clone(); self.draw_text_line(0, 0, &s); }
        if self.automapactive { let s = self.hu.title.clone(); self.draw_text_line(0, 167 - self.gfx.fonth, &s); }
    }
    // ---- text helpers shared with menu and finale
    pub fn string_width(&self, s: &str) -> i32 { s.bytes().map(|c| Game::font_index(c).map_or(4, |i| self.gfx.fontw[i])).sum() }
    pub fn write_text(&mut self, x: i32, y: i32, s: &str) {
        let (mut cx, mut cy) = (x, y);
        for c in s.bytes() {
            if c == b'\n' { cx = x; cy += 12; continue; }
            match Game::font_index(c) {
                Some(i) => {
                    let w = self.gfx.fontw[i];
                    if cx + w > 320 { break; }
                    self.draw_char(cx, cy, i);
                    cx += w;
                }
                None => cx += 4,
            }
        }
    }
}
