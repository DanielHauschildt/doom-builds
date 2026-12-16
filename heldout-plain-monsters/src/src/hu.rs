//! Heads-up text (spec/10 §10.2) and shared font drawing. Chat needs a network game and is
//! not implemented.
use crate::game::*;
use crate::wad::i16at;

pub struct Hud {
    line: String,
    title: String,
    pub on: bool,
    pub counter: i32,
    pub show_messages: bool,
    pub force: bool,    // message_dontfuckwithme
    important: bool,    // message_nottobefuckedwith
    needsupdate: i32,
    laston: bool,
}
impl Default for Hud {
    fn default() -> Hud {
        Hud {
            line: String::new(),
            title: String::new(),
            on: false,
            counter: 0,
            show_messages: true,
            force: false,
            important: false,
            needsupdate: 0,
            laston: true,
        }
    }
}
impl Game {
    // ------------------------------------------------------------ font
    /// Lump name and width of a font character; None = blank of 4 pixels.
    pub fn glyph(&self, c: char) -> Option<(String, i32)> {
        let c = c.to_ascii_uppercase() as u32;
        if !(33..=95).contains(&c) {
            return None;
        }
        let name = format!("STCFN{c:03}");
        let w = self.patch_width(&name);
        Some((name, w))
    }
    pub fn patch_width(&self, name: &str) -> i32 {
        i16at(self.wad.lump(name), 0) as i32
    }
    pub fn font_height(&self) -> i32 {
        i16at(self.wad.lump("STCFN033"), 2) as i32
    }
    pub fn string_width(&self, s: &str) -> i32 {
        s.chars().map(|c| self.glyph(c).map_or(4, |g| g.1)).sum()
    }
    /// One line of text; stops at the right screen edge.
    pub fn draw_text(&mut self, mut x: i32, y: i32, s: &str) {
        for c in s.chars() {
            match self.glyph(c) {
                None => x += 4,
                Some((name, w)) => {
                    if x + w > 320 {
                        break;
                    }
                    self.draw(x, y, &name);
                    x += w;
                }
            }
            if x >= 320 {
                break;
            }
        }
    }
    /// V_DrawPatch to the visible screen.
    pub fn draw(&mut self, x: i32, y: i32, name: &str) {
        self.r.draw_patch(x, y, 0, self.wad.lump(name), false);
    }

    // ------------------------------------------------------------ messages
    pub fn hu_start(&mut self) {
        let name = if self.commercial() {
            format!("HUSTR_{}", self.gamemap.clamp(1, 32))
        } else {
            format!("HUSTR_E{}M{}", self.gameepisode.clamp(1, 4), self.gamemap.clamp(1, 9))
        };
        self.hu.title = self.string(&name);
        self.hu.line.clear();
        self.hu.on = false;
        self.hu.force = false;
        self.hu.important = false;
        self.hu.needsupdate = 4;
        self.hu.laston = true;
    }
    pub fn hu_ticker(&mut self) {
        let h = &mut self.hu;
        if h.counter != 0 {
            h.counter -= 1;
            if h.counter == 0 {
                h.on = false;
                h.important = false;
            }
        }
        if (h.show_messages || h.force) && (!h.important || h.force) {
            if let Some(m) = self.players[self.consoleplayer].message.take() {
                h.line = m;
                h.needsupdate = 4;
                h.on = true;
                h.counter = 140;
                h.important = h.force;
                h.force = false;
            }
        }
    }
    /// HU_Erase: restores the view border under the message line.
    pub fn hu_erase(&mut self) {
        let h = &mut self.hu;
        if h.laston && !h.on {
            h.needsupdate = 4;
        }
        h.laston = h.on;
        if h.needsupdate == 0 {
            return;
        }
        h.needsupdate -= 1;
        if self.automapactive || self.r.viewwindowx == 0 {
            return;
        }
        for y in 0..self.font_height() + 1 {
            let (wx, wy, r) = (self.r.viewwindowx, self.r.viewwindowy, &mut self.r);
            if y < wy || y >= wy + r.viewheight {
                r.video_erase(y * 320, 320);
            } else {
                r.video_erase(y * 320, wx);
                r.video_erase(y * 320 + wx + r.scaledviewwidth, wx);
            }
        }
    }
    pub fn hu_drawer(&mut self) {
        if self.hu.on {
            let l = self.hu.line.clone();
            self.draw_text(0, 0, &l);
        }
        if self.automapactive {
            let t = self.hu.title.clone();
            self.draw_text(0, 167 - self.font_height(), &t);
        }
    }
}
