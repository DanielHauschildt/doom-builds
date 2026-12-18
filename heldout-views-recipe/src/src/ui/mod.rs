//! Status bar, messages, automap, menus, intermission, finale and screen melt (chapter 10),
//! and the composition of each picture (chapter 09 §13, §14).
pub mod automap;
pub mod display;
pub mod finale;
pub mod hud;
pub mod menu;
pub mod stbar;
pub mod wi;

use crate::game::*;
use crate::res::Patch;
use std::collections::HashMap;

pub const SW: usize = 320;
pub const SH: usize = 200;

/// A 320x200 picture. `mask` records pixels drawn while `track` is on (views 1 to 3 overlays).
pub struct Scr {
    pub pix: Vec<u8>,
    pub mask: Vec<bool>,
    pub track: bool,
}

impl Default for Scr {
    fn default() -> Self {
        Scr { pix: vec![0; SW * SH], mask: vec![false; SW * SH], track: false }
    }
}

impl Scr {
    #[inline]
    pub fn put(&mut self, x: usize, y: usize, c: u8) {
        let i = y * SW + x;
        self.pix[i] = c;
        if self.track {
            self.mask[i] = true;
        }
    }
    /// chapter 09 §1.2
    pub fn draw_patch(&mut self, x: i32, y: i32, p: &Patch, flip: bool) {
        let w = p.width();
        let h = p.height();
        let x0 = x - p.leftoffset();
        let y0 = y - p.topoffset();
        if x0 < 0 || x0 + w > SW as i32 || y0 < 0 || y0 + h > SH as i32 {
            crate::fatal(&format!("Bad V_DrawPatch: {} {} {} {}", x0, y0, w, h));
        }
        let d = &p.data;
        for c in 0..w {
            let sc = if flip { w - 1 - c } else { c };
            let mut pos = p.colofs(sc);
            loop {
                if pos >= d.len() {
                    break;
                }
                let top = d[pos];
                if top == 0xff {
                    break;
                }
                let len = *d.get(pos + 1).unwrap_or(&0) as usize;
                for i in 0..len {
                    let yy = y0 + top as i32 + i as i32;
                    let v = *d.get(pos + 3 + i).unwrap_or(&0);
                    if yy >= 0 && yy < SH as i32 {
                        self.put((x0 + c) as usize, yy as usize, v);
                    }
                }
                pos += len + 4;
            }
        }
    }
    pub fn fill_flat(&mut self, flat: &[u8], x0: usize, y0: usize, w: usize, h: usize) {
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let c = *flat.get(((y & 63) << 6) + (x & 63)).unwrap_or(&0);
                self.put(x, y, c);
            }
        }
    }
}

#[derive(Default)]
pub struct UiState {
    pub force_wipe: bool,
    pub automapactive: bool,
    pub menuactive: bool,
    /// false = the mark "automap hides the view" (§0.5)
    pub viewactive: bool,
    pub screenblocks: i32,
    pub detail_low: bool,
    pub setsizeneeded: bool,
    pub show_messages: bool,
    pub usegamma: i32,
    pub mouse_sensitivity: i32,
    pub inhelpscreens: bool,
    pub st: stbar::StState,
    pub hu: hud::HuState,
    pub am: automap::AmState,
    pub menu: menu::MenuState,
    pub wi: wi::WiState,
    pub fi: finale::FinaleState,
    pub chatmacros: Vec<String>,
    /// palette shown now (number in PLAYPAL)
    pub palette: i32,
    patches: HashMap<String, Option<Patch>>,
    pub fontheight: i32,
    pub quit_delay: i32,
}

impl UiState {
    pub fn init(&mut self) {
        self.viewactive = true;
        self.screenblocks = 9;
        self.show_messages = true;
        self.mouse_sensitivity = 5;
        self.st.init();
        self.menu.init();
        self.chatmacros = [
            "No",
            "I'm ready to kick butt!",
            "I'm OK.",
            "I'm not looking too good!",
            "Help!",
            "You suck!",
            "Next time, scumbag...",
            "Come here!",
            "I'll take care of it.",
            "Yes",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
    }
}

impl Game {
    /// a graphic by name, cached; fatal if missing
    pub fn patch(&mut self, name: &str) -> Patch {
        match self.patch_opt(name) {
            Some(p) => p,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
        }
    }
    pub fn patch_opt(&mut self, name: &str) -> Option<Patch> {
        if let Some(p) = self.ui.patches.get(name) {
            return p.clone();
        }
        let p = self.res.patch_opt(name);
        self.ui.patches.insert(name.to_string(), p.clone());
        p
    }
    pub fn font_char(&mut self, c: u8) -> Option<Patch> {
        let c = c.to_ascii_uppercase();
        if (b'!'..=b'_').contains(&c) {
            Some(self.patch(&format!("STCFN{:03}", c)))
        } else {
            None
        }
    }
    pub fn font_height(&mut self) -> i32 {
        if self.ui.fontheight == 0 {
            self.ui.fontheight = self.patch("STCFN033").height();
        }
        self.ui.fontheight
    }
    /// width of a text (§0.3)
    pub fn text_width(&mut self, s: &str) -> i32 {
        let mut w = 0;
        for b in s.bytes() {
            match self.font_char(b) {
                Some(p) => w += p.width(),
                None => w += 4,
            }
        }
        w
    }
    /// menu text (§4.1): line breaks go 12 down
    pub fn draw_menu_text(&mut self, scr: &mut Scr, x0: i32, y0: i32, s: &str) {
        let (mut x, mut y) = (x0, y0);
        for b in s.bytes() {
            if b == b'\n' {
                x = x0;
                y += 12;
                continue;
            }
            match self.font_char(b) {
                Some(p) => {
                    let w = p.width();
                    if x + w > SW as i32 {
                        break;
                    }
                    scr.draw_patch(x, y, &p, false);
                    x += w;
                }
                None => x += 4,
            }
        }
    }

    pub fn st_start(&mut self) {
        self.st_init_data();
    }
    pub fn hu_start(&mut self) {
        self.hu_init();
    }
    pub fn automap_stop(&mut self) {
        self.am_stop();
    }
    pub fn menu_active(&self) -> bool {
        self.ui.menuactive
    }
}

impl Game {
    /// Who gets a report (chapter 01 §2.2, VARIANT §1).
    pub fn process_event(&mut self, ev: crate::game::flow::Event) {
        use crate::game::flow::Event;
        if self.m_responder(ev) {
            return;
        }
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev {
                if k == self.ctl.key_view && k != 0 && !self.ui.menuactive && self.ui.menu.message.is_none() && !self.ui.hu.chat_on {
                    self.views.view = (self.views.view + 1) % 4;
                    self.views.reset_camera = true;
                    return;
                }
                if k == self.ctl.key_spy && k != 0 && (self.singledemo || self.deathmatch == 0) {
                    self.spy_key();
                    self.views.reset_camera = true;
                    return;
                }
            }
        }
        if self.gameaction == GameAction::Nothing && !self.singledemo && (self.demoplayback || self.gamestate == GameState::DemoScreen) {
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse(b, _, _) => b != 0,
                Event::Joystick(b, _, _, _) => b != 0,
                _ => false,
            };
            if open {
                self.m_start_control_panel();
            }
            return;
        }
        if self.gamestate == GameState::Level {
            if self.hu_responder(ev) {
                return;
            }
            if let Event::KeyDown(k) = ev {
                self.cheat_feed(crate::game::flow::key::to_char(k));
            }
            if self.am_responder(ev) {
                return;
            }
        }
        if self.gamestate == GameState::Finale && self.f_responder(ev) {
            return;
        }
        self.responder_controls(ev);
    }
}
