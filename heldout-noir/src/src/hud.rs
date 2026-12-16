//! Heads-up text (spec 10 §10.2). Chat needs a network game and is not implemented.
use crate::game::*;
use crate::render::video_erase;
use crate::video::*;
use crate::wad::*;

pub struct Hud {
    message: String,
    pub message_on: bool,
    counter: i32,
    nottobe: bool,
    /// message_dontfuckwithme: show the next message even with messages off
    pub force: bool,
    pub show_messages: bool,
}
impl Default for Hud {
    fn default() -> Self {
        Hud { message: String::new(), message_on: false, counter: 0, nottobe: false, force: false, show_messages: true }
    }
}

/// Lump of a HUD font character (already upper-cased), if the font has it.
pub fn font(g: &Game, c: char) -> Option<&[u8]> {
    if ('!'..='_').contains(&c) { Some(g.res.wad.lump(&format!("STCFN{:03}", c as u32))) } else { None }
}

impl Game {
    pub fn hu_start(&mut self) {
        self.hu.message_on = false;
        self.hu.force = false;
        self.hu.nottobe = false;
        self.hu.message.clear();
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
        if h.show_messages || h.force {
            let p = &mut self.players[self.consoleplayer];
            if p.message.is_some() && (!h.nottobe || h.force) {
                h.message = p.message.take().unwrap();
                h.message.truncate(80);
                h.message_on = true;
                h.counter = 140;
                h.nottobe = h.force;
                h.force = false;
            }
        }
    }

    /// KEY_ENTER: shows the last message again.
    pub fn hu_refresh(&mut self) {
        self.hu.message_on = true;
        self.hu.counter = 140;
    }

    /// HU_Erase: restores the border under the text lines of a reduced view.
    pub fn hu_erase(&self, v: &mut Video, r: &crate::render::Render) {
        if self.automapactive || r.viewwindowx == 0 {
            return;
        }
        let lh = font(self, 'A').map_or(8, |f| i16le(f, 2) + 1);
        for top in [0, 168 - lh] {
            for y in top..top + lh {
                let o = y as usize * SW;
                if y < r.viewwindowy || y >= r.viewwindowy + r.viewheight {
                    video_erase(v, o, SW);
                } else {
                    let x = r.viewwindowx as usize;
                    video_erase(v, o, x);
                    video_erase(v, o + x + r.scaledviewwidth as usize, x);
                }
            }
        }
    }

    fn text_line(&self, v: &mut Video, y: i32, s: &str) {
        let mut x = 0;
        for c in s.chars() {
            match font(self, c.to_ascii_uppercase()) {
                Some(f) => {
                    let w = i16le(f, 0);
                    if x + w > 320 {
                        break;
                    }
                    v.patch(x, y, 0, f);
                    x += w;
                }
                None => {
                    x += 4;
                    if x >= 320 {
                        break;
                    }
                }
            }
        }
    }

    pub fn map_title(&self) -> String {
        if self.commercial() {
            self.text(&format!("HUSTR_{}", self.gamemap))
        } else if self.gameepisode <= 4 {
            self.text(&format!("HUSTR_E{}M{}", self.gameepisode, self.gamemap))
        } else {
            "NEWLEVEL".into()
        }
    }

    pub fn hu_drawer(&self, v: &mut Video) {
        if self.hu.message_on {
            self.text_line(v, 0, &self.hu.message);
        }
        if self.automapactive {
            let h = font(self, '!').map_or(7, |f| i16le(f, 2));
            self.text_line(v, 167 - h, &self.map_title());
        }
    }
}
