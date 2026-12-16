//! Heads-up text: messages and the automap title (spec ch10 §10.2).
use crate::game::*;
use crate::video::{draw_patch, font_height, glyph, Patch};

#[derive(Default)]
pub struct Hu {
    pub message_on: bool,
    /// set by the menu's message toggle
    pub force: bool,
    nottobe: bool,
    pub counter: i32,
    line: String,
    title: String,
}

/// HUlib_drawTextLine
fn draw_line(g: &mut Game, x: i32, y: i32, s: &str) {
    let mut x = x;
    for c in s.bytes() {
        if let Some(d) = glyph(&g.wad, c) {
            let w = Patch(d).width();
            if x + w > 320 {
                break;
            }
            draw_patch(&mut g.vid.screens[0], d, x, y, false);
            x += w;
        } else {
            x += 4;
            if x >= 320 {
                break;
            }
        }
    }
}

impl Game {
    pub fn hu_start(&mut self) {
        let m = self.gamemap;
        let name = if self.commercial() {
            match self.mission {
                Mission::Plut => format!("PHUSTR_{m}"),
                Mission::Tnt => format!("THUSTR_{m}"),
                _ => format!("HUSTR_{m}"),
            }
        } else {
            format!("HUSTR_E{}M{m}", self.gameepisode)
        };
        let title = self.s(&name);
        let h = &mut self.hu;
        h.message_on = false;
        h.force = false;
        h.nottobe = false;
        h.line.clear();
        h.title = title;
    }

    pub fn hu_ticker(&mut self) {
        let h = &mut self.hu;
        if h.counter != 0 {
            h.counter -= 1;
            if h.counter == 0 {
                h.message_on = false;
                h.nottobe = false;
            }
        }
        let p = &mut self.players[self.consoleplayer];
        if (self.opts.show_messages || h.force) && p.message.is_some() && (!h.nottobe || h.force) {
            h.line = p.message.take().unwrap_or_default();
            h.line.truncate(80);
            h.message_on = true;
            h.counter = 140;
            h.nottobe = h.force;
            h.force = false;
        }
    }

    /// Shows the last message again (Enter).
    pub fn hu_refresh(&mut self) {
        self.hu.message_on = true;
        self.hu.counter = 140;
    }

    /// HU_Erase: restores the view border under the message line.
    pub fn hu_erase(&mut self) {
        let vx = self.r.viewwindowx;
        if self.am.active || vx == 0 {
            return;
        }
        for y in 0..font_height(&self.wad) + 1 {
            if y < self.r.viewwindowy || y >= self.r.viewwindowy + self.r.viewheight {
                self.vid.erase(y * 320, 320);
            } else {
                self.vid.erase(y * 320, vx);
                self.vid.erase(y * 320 + vx + self.r.scaledviewwidth, vx);
            }
        }
    }

    pub fn hu_drawer(&mut self) {
        if self.hu.message_on {
            let l = self.hu.line.clone();
            draw_line(self, 0, 0, &l);
        }
        if self.am.active {
            let l = self.hu.title.clone();
            let y = 167 - font_height(&self.wad);
            draw_line(self, 0, y, &l);
        }
    }
}
