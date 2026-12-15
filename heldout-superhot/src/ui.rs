//! Chapter 10: UI state, shared 2D helpers, HUD text and the per-frame display driver (D_Display).
use crate::game::*;
use crate::video::*;
use crate::wad::Wad;

#[derive(Default)]
pub struct Ui {
    pub st: crate::st::St, pub hu: Hu, pub am: crate::am::Am, pub wi: crate::wi::Wi, pub fin: crate::finale::Finale,
    pub menu: crate::menu::Menu, pub disp: Disp,
}
pub struct Disp {
    /// The gamestate of the last displayed frame; None forces a wipe.
    pub wipestate: Option<GameState>,
    oldstate: Option<GameState>, pub fullscreen: bool, menuactive: bool, viewactive: bool, inhelp: bool, border: i32,
    pub palette: usize, pub gamma: usize,
    /// Screens before and after the wipe started by the last `display` call (window only).
    pub wipe: Option<(Vec<u8>, Vec<i32>)>,
}
impl Default for Disp {
    fn default() -> Self {
        Disp { wipestate: Some(GameState::DemoScreen), oldstate: None, fullscreen: false, menuactive: false, viewactive: false, inhelp: false,
            border: 0, palette: 0, gamma: 0, wipe: None }
    }
}
/// HUD font glyph lump for a character, if it has one.
pub fn glyph(w: &Wad, c: char) -> Option<&[u8]> {
    let c = c.to_ascii_uppercase();
    if ('!'..='_').contains(&c) { Some(w.named(&format!("STCFN{:03}", c as u32))) } else { None }
}
impl Game {
    pub fn patch(&mut self, x: i32, y: i32, name: &str) { draw_patch(&mut self.rend.fb, x, y, self.wad.named(name), false); }
    pub fn pw(&self, name: &str) -> i32 { patch_w(self.wad.named(name)) }
    pub fn ph(&self, name: &str) -> i32 { patch_h(self.wad.named(name)) }
    pub fn text_width(&self, s: &str) -> i32 { s.chars().map(|c| glyph(&self.wad, c).map_or(4, patch_w)).sum() }
    /// M_WriteText; `\n` starts a new line 12 pixels below.
    pub fn write_text(&mut self, x: i32, y: i32, s: &str) {
        let (mut cx, mut cy) = (x, y);
        for c in s.chars() {
            if c == '\n' { cx = x; cy += 12; continue; }
            let Some(p) = glyph(&self.wad, c) else { cx += 4; continue };
            if cx + patch_w(p) > 320 { break; }
            draw_patch(&mut self.rend.fb, cx, cy, p, false);
            cx += patch_w(p);
        }
    }

    // ---- D_Display (chapters 01 §4.4, 09 §13-15, 10.0)
    pub fn display(&mut self) {
        self.ui.disp.wipe = None;
        let mut rend = std::mem::take(&mut self.rend);
        if rend.setsizeneeded {
            rend.execute_set_view_size();
            self.ui.disp.oldstate = None;
            self.ui.disp.border = 3;
        }
        let state = self.gamestate;
        let level = state == GameState::Level && self.gametic != 0;
        let wipe = self.ui.disp.wipestate != Some(state);
        let start = if wipe { rend.fb.clone() } else { Vec::new() };
        if level && !self.automapactive && rend.viewwindowx != 0 {
            // HU_Erase: the message line lies in the border
            for y in 0..8 {
                if y < rend.viewwindowy || y >= rend.viewwindowy + rend.viewheight { rend.erase(y * 320, 320); }
                else { let s = rend.viewwindowx; rend.erase(y * 320, s); rend.erase(y * 320 + 320 - s, s); }
            }
        }
        self.rend = rend;
        match state {
            GameState::Level if level => {
                if self.automapactive { self.am_drawer(); }
                let full = self.rend.viewheight == 200;
                let d = &self.ui.disp;
                let redraw = wipe || (!full && d.fullscreen) || (d.inhelp && !self.ui.menu.inhelp);
                self.st_drawer(full, redraw);
                self.ui.disp.fullscreen = full;
            }
            GameState::Level => {}
            GameState::Intermission => self.wi_drawer(),
            GameState::Finale => self.f_drawer(),
            GameState::DemoScreen => { let p = self.pagename; if !p.is_empty() { self.patch(0, 0, p); } }
        }
        if level && !self.automapactive {
            let mut rend = std::mem::take(&mut self.rend);
            rend.render_player_view(self, self.displayplayer);
            self.rend = rend;
        }
        if level { self.hu_drawer(); }
        let old = self.ui.disp.oldstate;
        if old != Some(state) && state != GameState::Level { self.ui.disp.palette = 0; }
        if state == GameState::Level {
            let mut rend = std::mem::take(&mut self.rend);
            if old != Some(GameState::Level) { self.ui.disp.viewactive = false; rend.fill_back_screen(self); }
            if !self.automapactive && rend.scaledviewwidth != 320 {
                let d = &mut self.ui.disp;
                if self.menuactive || d.menuactive || !d.viewactive { d.border = 3; }
                if d.border != 0 { rend.draw_view_border(); d.border -= 1; }
            }
            self.rend = rend;
        }
        let d = &mut self.ui.disp;
        d.menuactive = self.menuactive; d.viewactive = self.viewactive; d.inhelp = self.ui.menu.inhelp;
        d.oldstate = Some(state); d.wipestate = Some(state);
        if self.paused {
            let r = &self.rend;
            let (x, y) = (r.viewwindowx + (r.scaledviewwidth - 68) / 2, if self.automapactive { 4 } else { r.viewwindowy + 4 });
            self.patch(x, y, "M_PAUSE");
        }
        self.m_drawer();
        if wipe {
            // wipe_initMelt: 320 M_Random calls, also when the melt itself is not shown
            let mut y = vec![0i32; 320];
            y[0] = -(self.m_random() % 16);
            for i in 1..320 {
                let r = self.m_random() % 3 - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 { y[i] = 0; } else if y[i] == -16 { y[i] = -15; }
            }
            self.ui.disp.wipe = Some((start, y));
        }
    }
    /// RGB palette in effect: gamma table, then the 6 bits of the VGA DAC.
    pub fn palette_rgb(&self) -> [u8; 768] {
        let mut p = [0; 768];
        let o = self.ui.disp.palette * 768;
        for (i, v) in p.iter_mut().enumerate() { *v = crate::data::GAMMATABLE[self.ui.disp.gamma][self.r.playpal[o + i] as usize] & 0xFC; }
        p
    }
}
/// One step of wipe_doMelt; returns true when finished.
pub fn melt_step(y: &mut [i32], start: &[u8], end: &[u8], out: &mut [u8]) -> bool {
    let mut done = true;
    for i in 0..160 {
        if y[i] < 0 { y[i] += 1; done = false; }
        else if y[i] < 200 { y[i] = (y[i] + if y[i] < 16 { y[i] + 1 } else { 8 }).min(200); done = false; }
        let n = y[i].max(0) as usize;
        for r in 0..200 {
            let o = r * 320 + 2 * i;
            let (s, so) = if r < n { (end, o) } else { (start, (r - n) * 320 + 2 * i) };
            out[o] = s[so]; out[o + 1] = s[so + 1];
        }
    }
    done
}

// ---- chapter 10.2: HUD text
pub struct Hu { pub on: bool, counter: i32, line: String, title: String, pub dontfuck: bool, nottobe: bool, pub show: bool }
impl Default for Hu { fn default() -> Self { Hu { on: false, counter: 0, line: String::new(), title: String::new(), dontfuck: false, nottobe: false, show: true } } }
impl Hu { pub fn reshow(&mut self) { self.on = true; self.counter = 140; } }
impl Game {
    pub fn hu_start(&mut self) {
        let (e, m) = (self.gameepisode, self.gamemap);
        let id = if !self.commercial() { format!("HUSTR_E{e}M{m}") } else {
            match self.mission { Mission::Tnt => format!("THUSTR_{m}"), Mission::Plut => format!("PHUSTR_{m}"), _ => format!("HUSTR_{m}") }
        };
        let mut title = self.strings.get(&id);
        if title.is_empty() && !self.commercial() { title = "NEWLEVEL".into(); }
        let hu = &mut self.ui.hu;
        hu.title = title; hu.on = false; hu.dontfuck = false; hu.nottobe = false; hu.line.clear();
    }
    pub fn hu_ticker(&mut self) {
        let hu = &mut self.ui.hu;
        if hu.counter != 0 {
            hu.counter -= 1;
            if hu.counter == 0 { hu.on = false; hu.nottobe = false; }
        }
        let p = &mut self.players[self.consoleplayer];
        if (hu.show || hu.dontfuck) && p.message.is_some() && (!hu.nottobe || hu.dontfuck) {
            hu.line = p.message.take().unwrap();
            hu.reshow();
            hu.nottobe = hu.dontfuck; hu.dontfuck = false;
        }
    }
    fn hud_line(&mut self, y: i32, s: &str) {
        let mut x = 0;
        for c in s.chars() {
            let Some(p) = glyph(&self.wad, c) else { x += 4; if x >= 320 { break; } continue };
            if x + patch_w(p) > 320 { break; }
            draw_patch(&mut self.rend.fb, x, y, p, false);
            x += patch_w(p);
        }
    }
    fn hu_drawer(&mut self) {
        if self.ui.hu.on { let s = self.ui.hu.line.clone(); self.hud_line(0, &s); }
        if self.automapactive { let s = self.ui.hu.title.clone(); let y = 167 - self.ph("STCFN033"); self.hud_line(y, &s); }
    }
}
