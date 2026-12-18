//! Messages (10 §2).
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::render::SCREENWIDTH;

#[derive(Default, Clone, Debug)]
pub struct HuData {
    pub message: String,
    pub message_on: bool,
    pub message_counter: i32,
    pub nottobefuckedwith: bool,
    pub dontfuckwithme: bool,
    pub title: String,
    pub show_messages: bool,
    pub msg_needsupdate: i32,
    pub msg_laston: bool,
    pub title_needsupdate: i32,
    pub lastmessage: String,
}

impl Game {
    pub fn hu_start(&mut self) {
        let h = &mut self.ui.hu;
        h.message_on = false;
        h.dontfuckwithme = false;
        h.nottobefuckedwith = false;
        h.message.clear();
        let t = if self.mode == GameMode::Commercial {
            if self.gamemap >= 1 && self.gamemap <= 32 {
                let base = match self.mission { GameMission::Plutonia => T_TITLE_PLUTONIA_MAP01, GameMission::Tnt => T_TITLE_TNT_MAP01, _ => T_TITLE_MAP01 };
                self.txt(base + self.gamemap as usize - 1)
            } else { String::new() }
        } else if self.gameepisode >= 1 && self.gameepisode <= 4 && self.gamemap >= 1 && self.gamemap <= 9 {
            self.txt(T_TITLE_E1M1 + ((self.gameepisode - 1) * 9 + self.gamemap - 1) as usize)
        } else if self.gameepisode == 5 {
            self.txt(T_TITLE_EPISODE_5)
        } else { String::new() };
        self.ui.hu.title = t.chars().take(80).collect();
        self.ui.hu.title_needsupdate = 4;
    }

    pub fn hu_ticker(&mut self) {
        let cp = self.consoleplayer;
        let h = &mut self.ui.hu;
        if h.message_counter != 0 {
            h.message_counter -= 1;
            if h.message_counter == 0 {
                h.message_on = false;
                h.nottobefuckedwith = false;
            }
        }
        if h.show_messages || h.dontfuckwithme {
            if let Some(m) = self.players[cp].message.clone() {
                if !h.nottobefuckedwith || h.dontfuckwithme {
                    h.message = m.chars().take(80).collect();
                    h.lastmessage = h.message.clone();
                    h.msg_needsupdate = 4;
                    self.players[cp].message = None;
                    h.message_on = true;
                    h.message_counter = 140;
                    h.nottobefuckedwith = h.dontfuckwithme;
                    h.dontfuckwithme = false;
                }
            }
        }
    }

    pub fn font_height(&self) -> i32 { self.patch_info_name("STCFN033").height }

    /// Draws a text line (10 §2.1).
    pub fn draw_text_line(&mut self, x0: i32, y: i32, text: &str) {
        let mut x = x0;
        for ch in text.chars() {
            let c = ch.to_ascii_uppercase() as u32;
            if c != ' ' as u32 && c >= '!' as u32 && c <= '_' as u32 {
                let name = format!("STCFN{:03}", c);
                let w = self.patch_info_name(&name).width;
                if x + w > SCREENWIDTH as i32 { break; }
                self.draw_patch(x, y, &name);
                x += w;
            } else {
                x += 4;
                if x >= SCREENWIDTH as i32 { break; }
            }
        }
    }

    pub fn hu_drawer(&mut self) {
        if self.ui.hu.message_on {
            let m = self.ui.hu.message.clone();
            self.draw_text_line(0, 0, &m);
        }
        if self.automapactive {
            let t = self.ui.hu.title.clone();
            let y = 167 - self.font_height();
            self.draw_text_line(0, y, &t);
        }
    }

    /// Restores the border behind the message line (10 §0.5).
    pub fn hu_erase(&mut self) {
        let laston = self.ui.hu.msg_laston;
        if laston && !self.ui.hu.message_on { self.ui.hu.msg_needsupdate = 4; }
        let fh = self.font_height();
        if !self.automapactive && self.r.viewwindowx != 0 && self.ui.hu.msg_needsupdate != 0 {
            self.erase_rows(0, fh + 1);
        }
        if self.ui.hu.msg_needsupdate != 0 { self.ui.hu.msg_needsupdate -= 1; }
        self.ui.hu.msg_laston = self.ui.hu.message_on;
        let ty = 167 - fh;
        if !self.automapactive && self.r.viewwindowx != 0 && self.ui.hu.title_needsupdate != 0 {
            self.erase_rows(ty, fh + 1);
        }
        if self.ui.hu.title_needsupdate != 0 { self.ui.hu.title_needsupdate -= 1; }
    }

    fn erase_rows(&mut self, y0: i32, n: i32) {
        let bs = std::mem::take(&mut self.ui.backscreen);
        if bs.is_empty() { self.ui.backscreen = bs; return; }
        let (vx, vy, vw, vh) = (self.r.viewwindowx, self.r.viewwindowy, self.r.viewwidth, self.r.viewheight);
        for y in y0..y0 + n {
            if y < 0 || y >= 200 { continue; }
            let row = y as usize * SCREENWIDTH;
            if y < vy || y >= vy + vh {
                self.r.screen[row..row + SCREENWIDTH].copy_from_slice(&bs[row..row + SCREENWIDTH]);
            } else {
                let a = vx as usize;
                self.r.screen[row..row + a].copy_from_slice(&bs[row..row + a]);
                let s = (vx + vw) as usize;
                if s + a <= SCREENWIDTH { self.r.screen[row + s..row + s + a].copy_from_slice(&bs[row + s..row + s + a]); }
            }
        }
        self.ui.backscreen = bs;
    }
}
