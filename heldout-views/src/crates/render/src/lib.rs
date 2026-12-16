//! Drawing: what the player sees of a `doom_core::Game`, as color numbers and a palette. No window here.
#![allow(clippy::new_without_default, clippy::precedence)]
mod automap;
mod bar;
mod canvas;
mod first;
mod geo;
mod pages;
mod tex;
mod views;

pub use canvas::Canvas;
use doom_core::tables::GAMMA;
use doom_core::*;

/// Chapter 09 §14.2. With view 1 to 3 everything is doubled.
struct Melt { offset: [i32; 160], old: Vec<u8>, new: Vec<u8> }

pub struct Display {
    pub scr: Canvas,
    first: first::First,
    views: views::Views,
    tex: tex::Textures,
    bar: bar::Bar,
    maps: Vec<u8>,
    /// pattern around a small view, 320 × 168
    border: Canvas,
    border_for: i32,
    border_count: i32,
    view_changes: u32,
    last_phase: Phase,
    phase_before: Option<Phase>,
    menu_before: bool,
    /// the mark "automap hides the view" at the previous picture
    hidden_before: bool,
    help: bool,
    help_before: bool,
    was_full: bool,
    last_view: i32,
    melt: Option<Melt>,
    /// developer mode: tics of real time since the last picture
    pub dots: Option<i32>,
}
impl Display {
    pub fn new(g: &Game) -> Display {
        let maps = g.wad.lump("COLORMAP").to_vec();
        if maps.len() < 33 * 256 {
            fatal("COLORMAP is too short");
        }
        Display {
            scr: Canvas::new(if g.view == 0 { 1 } else { 2 }), first: first::First::new(), views: views::Views::new(g.wad.lump("PLAYPAL")), tex: Default::default(), bar: bar::Bar::new(), maps,
            border: Canvas::new(1), border_for: 0, border_count: 0, view_changes: 0, last_phase: Phase::Title, phase_before: None, menu_before: false,
            hidden_before: false, help: false, help_before: false, was_full: false, last_view: g.view, melt: None, dots: None,
        }
    }
    /// To be called after every tic, in every view (chapter 17 §17.4).
    pub fn after_tic(&mut self, g: &Game) { self.views.after_tic(g); }
    pub fn size(&self) -> (usize, usize) { (self.scr.width(), self.scr.height()) }
    /// The colors shown, 256 × red, green, blue (chapter 09 §1.3).
    pub fn palette(&self, g: &Game, gamma: i32) -> Vec<u8> {
        let p = g.wad.lump("PLAYPAL");
        let t = &GAMMA[gamma.clamp(0, 4) as usize];
        p[g.pal_shown as usize * 768..][..768].iter().map(|&c| t[c as usize] & !3).collect()
    }
    /// Chapter 10 §0.4. Draws the new picture. True if it begins with a melt, whose steps are then made by `melt_step`.
    pub fn draw(&mut self, g: &mut Game) -> bool {
        let view = g.view;
        if (view == 0) != (self.scr.s == 1) {
            let s = if view == 0 { 1 } else { 2 };
            let mut n = Canvas::new(s);
            if s == 2 {
                for y in 0..200 {
                    for x in 0..320 {
                        n.put(x, y, self.scr.px[(y * 320 + x) as usize]);
                    }
                }
            }
            self.scr = n;
            if s == 1 {
                // back in view 0: from black, with complete bar and border
                self.was_full = true;
                self.border_count = 3;
                g.full_bar = g.full_bar.wrapping_add(1);
            }
        }
        self.last_view = view;
        let size = (g.set.screenblocks, g.set.detaillevel);
        if size != (self.first.blocks, self.first.detail) || self.view_changes != g.menu.view_changes {
            self.first.set_size(size.0, size.1);
            self.view_changes = g.menu.view_changes;
            self.border_count = 3;
        }
        let wipe = g.phase != self.last_phase || g.wipe;
        g.wipe = false;
        let old = wipe.then(|| self.scr.px.clone());
        let level = g.phase == Phase::Level && g.gametic != 0;
        let small = self.first.vw < 320;
        if level && view == 0 && !g.am.active && small {
            self.restore_behind_texts(g);
        }
        match g.phase {
            Phase::Level => {
                if level {
                    self.level(g, wipe);
                }
            }
            Phase::Intermission => pages::intermission(g, &mut self.scr),
            Phase::Finale => pages::finale(g, &mut self.scr),
            Phase::Title => {
                if !g.title.page.is_empty() {
                    self.scr.pic(&g.wad, g.title.page, 0, 0);
                }
            }
        }
        if self.phase_before != Some(g.phase) {
            if g.phase == Phase::Level {
                self.hidden_before = true;
            } else {
                g.pal_shown = 0;
                g.pal_number = -1;
            }
        }
        if g.phase == Phase::Level && !g.am.active && small && view == 0 {
            if g.menu.active || self.menu_before || self.hidden_before {
                self.border_count = 3;
            }
            if self.border_count > 0 {
                self.draw_border(g);
                self.border_count -= 1;
            }
        }
        self.menu_before = g.menu.active;
        self.hidden_before = g.hides_view;
        self.help_before = self.help;
        self.phase_before = Some(g.phase);
        if g.paused {
            let (x, y) = if view == 0 { (self.first.left + (self.first.vw - 68) / 2, self.first.top) } else { (126, 0) };
            self.scr.pic(&g.wad, "M_PAUSE", x, if g.am.active { 4 } else { y + 4 });
        }
        self.help = pages::menu(g, &mut self.scr);
        if let Some(n) = self.dots {
            for i in 0..20 {
                self.scr.put(i * 4, 199, if i < n { 255 } else { 0 });
            }
        }
        self.last_phase = g.phase;
        if let Some(old) = old {
            let mut offset = [0; 160];
            let mut v = -(g.display_draw() % 16);
            offset[0] = v;
            for i in 1..320 {
                v = (v + g.display_draw() % 3 - 1).min(0);
                if v == -16 {
                    v = -15;
                }
                if i < 160 {
                    offset[i] = v;
                }
            }
            self.melt = Some(Melt { offset, old, new: self.scr.px.clone() });
            return true;
        }
        false
    }
    /// Leaves out the steps of a melt: the finished new picture stays.
    pub fn skip_melt(&mut self) {
        if let Some(m) = self.melt.take() {
            self.scr.px = m.new;
        }
    }
    /// Makes `steps` steps of the melt and shows them, with the menu on top. False if it is over.
    pub fn melt_step(&mut self, g: &Game, steps: i32) -> bool {
        let Some(m) = &mut self.melt else { return false };
        let mut moved = false;
        for _ in 0..steps.max(1) {
            for o in m.offset.iter_mut().filter(|o| **o < 200) {
                moved = true;
                *o = if *o < 0 { *o + 1 } else if *o < 16 { *o * 2 + 1 } else { *o + 8 }.min(200);
            }
        }
        let s = self.scr.s;
        let (w, h, b) = (320 * s, 200 * s, 2 * s);
        for y in 0..h {
            for (k, &o) in m.offset.iter().enumerate() {
                let o = o.max(0) as usize * s;
                let p = y * w + k * b;
                let from = if y < o { &m.new[p..p + b] } else { &m.old[p - o * w..][..b] };
                self.scr.px[p..p + b].copy_from_slice(from);
            }
        }
        pages::menu(g, &mut self.scr);
        if !moved {
            self.melt = None;
        }
        moved
    }
    fn level(&mut self, g: &mut Game, wipe: bool) {
        let view0 = g.view == 0;
        if g.am.active {
            automap::draw(g, &mut self.scr);
        }
        let full = self.first.h == 200;
        g.choose_palette();
        if view0 {
            let all = wipe || (self.was_full && !full) || (self.help_before && !self.help);
            self.bar.draw(g, &mut self.scr, !full || g.am.active, all);
            self.was_full = full;
            if !g.am.active {
                let mut t = first::Target { g, t: &mut self.tex, scr: &mut self.scr.px, maps: &self.maps };
                self.first.marks_only = false;
                self.first.draw(&mut t);
            }
        } else {
            if !g.am.active {
                self.mark_seen(g);
                self.views.draw(g, &mut self.tex, &self.maps, &mut self.scr.px);
            }
            self.bar.draw_fresh(g, &mut self.scr);
        }
        // §2.1
        let fh = font_h(g);
        if g.hu.on {
            let t: String = g.hu.line.chars().take(80).collect();
            self.scr.line(&g.wad, &t, 0, 0);
        }
        if g.hu.chat {
            let t: String = g.hu.input.chars().take(80).collect();
            let x = self.scr.line(&g.wad, &t, 0, fh + 1);
            if x + canvas::pic_w(&g.wad, "STCFN095") <= 320 {
                self.scr.pic(&g.wad, "STCFN095", x, fh + 1);
            }
        }
        if g.am.active {
            let t: String = g.hu.title.chars().take(80).collect();
            self.scr.line(&g.wad, &t, 0, 167 - fh);
        }
    }
    /// Chapter 17 §17.1: the lines that view 0 would draw count as seen.
    fn mark_seen(&mut self, g: &mut Game) {
        let mut t = first::Target { g, t: &mut self.tex, scr: &mut [], maps: &self.maps };
        self.first.marks_only = true;
        self.first.draw(&mut t);
    }
    // ---- chapter 09 §14.1 ----
    fn pattern(&mut self, g: &Game) {
        if self.border_for == self.first.vw {
            return;
        }
        self.border_for = self.first.vw;
        let name = if g.doom2() { "GRNROCK" } else { "FLOOR7_2" };
        let d = g.wad.lump(name);
        if d.len() < 4096 {
            fatal(format!("{name} is too short"));
        }
        let b = &mut self.border;
        b.tiles(d, 168);
        let (l, t) = (self.first.left, self.first.top);
        let (r, o) = (l + self.first.vw - 1, t + self.first.h - 1);
        for (n, y) in [("BRDR_T", t - 8), ("BRDR_B", o + 1)] {
            for x in (l..=r).step_by(8) {
                b.pic(&g.wad, n, x, y);
            }
        }
        for (n, x) in [("BRDR_L", l - 8), ("BRDR_R", r + 1)] {
            for y in (t..=o).step_by(8) {
                b.pic(&g.wad, n, x, y);
            }
        }
        for (n, x, y) in [("BRDR_TL", l - 8, t - 8), ("BRDR_TR", r + 1, t - 8), ("BRDR_BL", l - 8, o + 1), ("BRDR_BR", r + 1, o + 1)] {
            b.pic(&g.wad, n, x, y);
        }
    }
    fn draw_border(&mut self, g: &Game) {
        self.pattern(g);
        let (l, t, w, h) = (self.first.left, self.first.top, self.first.vw, self.first.h);
        for y in 0..168 {
            for x in 0..320 {
                if y < t || y >= t + h || x < l || x >= l + w {
                    self.scr.put(x, y, self.border.px[(y * 320 + x) as usize]);
                }
            }
        }
    }
    fn restore_behind_texts(&mut self, g: &Game) {
        self.pattern(g);
        let fh = font_h(g) + 1;
        let (l, t, h) = (self.first.left, self.first.top, self.first.h);
        // in low detail the strip on the right is at the wrong place
        let right = l + (self.first.vw >> self.first.detail);
        for y in 0..2 * fh {
            let parts = if y < t || y >= t + h { [(0, 320), (0, 0)] } else { [(0, l), (right, right + l)] };
            for (a, b) in parts {
                for x in a..b {
                    self.scr.put(x, y, self.border.px[(y * 320 + x) as usize]);
                }
            }
        }
    }
}
fn font_h(g: &Game) -> i32 { canvas::font_height(g) }
