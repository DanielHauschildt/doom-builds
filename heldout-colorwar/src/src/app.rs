//! The whole program without a window: the game, its pictures, menus and input.
use crate::draw::above::Scene;
use crate::draw::big::{Big, BH, BW};
use crate::draw::first::{Ctx, First, Size};
use crate::draw::gfx::Gfx;
use crate::draw::look::Look;
use crate::draw::third::Third;
use crate::draw::views::Views;
use crate::game::*;
use crate::ui::automap::Automap;
use crate::ui::canvas::{font_height, width, Canvas};
use crate::ui::hud::Hud;
use crate::ui::input::Input;
use crate::ui::menu::Menu;
use crate::ui::pages;
use crate::ui::settings::Settings;
use crate::ui::status::Status;

/// A finished picture.
#[derive(Default, Clone)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    pub pal: Vec<u8>,
}

/// The old picture runs down, the new one appears behind it (chapter 10 §7).
pub struct Melt {
    old: Vec<u8>,
    new: Vec<u8>,
    y: Vec<i32>,
}

pub struct App {
    pub g: Game,
    pub gfx: Gfx,
    pub look: Look,
    pub set: Settings,
    pub views: Views,
    pub big: Big,
    pub hud: Hud,
    pub status: Status,
    pub am: Automap,
    pub menu: Menu,
    pub input: Input,
    /// 0 first person, 1 third person, 2 isometric, 3 from above
    pub view: u8,
    /// size of views 2 and 3: 0 half, 1 normal, 2 one and a half
    pub zoom: i32,
    pub size_changed: bool,
    pub shown_pal: i32,
    pub shift: bool,
    pub alt: bool,
    pub devparm: bool,
    pub no_input: bool,
    /// wanted by a key that only the window knows
    pub toggle_fullscreen: bool,
    pub melt: Option<Melt>,
    pub out: Picture,
    cv: Canvas,
    first: First,
    third: Third,
    border: Vec<u8>,
    border_left: i32,
    last_phase: Phase,
    last_view: u8,
    last_hides: bool,
    last_menu: bool,
    last_tall: bool,
    level_shown: bool,
    help_gone: i32,
    cover_left: i32,
    cover_seed: u32,
    last_end: i32,
    ev: [u32; 5],
    tele: [u32; 4],
    sky: String,
    spied: usize,
}

impl App {
    pub fn new(g: Game, set: Settings, view: u8) -> App {
        let gfx = Gfx::load(&g);
        let first = First::new(Size::new(set.num("screenblocks").clamp(3, 11), set.num("detaillevel") != 0));
        let mut hud = Hud::default();
        hud.show = set.num("show_messages") != 0;
        hud.macros = (0..10).map(|i| set.text(&format!("chatmacro{i}"))).collect();
        let no_input = g.doom2() && g.wad.find("MAP01").is_none();
        let mut a = App {
            gfx, look: Look::new(), views: Default::default(), big: Default::default(), hud, status: Default::default(), am: Default::default(), menu: Default::default(),
            input: Default::default(), view, zoom: 1, size_changed: true, shown_pal: 0, shift: false, alt: false, devparm: false, no_input, toggle_fullscreen: false, melt: None,
            out: Picture::default(), cv: Canvas::default(), first, third: Default::default(), border: vec![], border_left: 0, last_phase: Phase::Title, last_view: view,
            last_hides: false, last_menu: false, last_tall: false, level_shown: false, help_gone: 0, cover_left: 0, cover_seed: 0, last_end: 0,
            ev: [0; 5], tele: [0; 4], sky: String::new(), spied: 0, g, set,
        };
        a.g.snd.sfx_volume = a.set.num("sfx_volume").clamp(0, 15);
        a.g.snd.music_volume = a.set.num("music_volume").clamp(0, 15);
        a.g.snd.chan = vec![None; a.set.num("snd_channels").clamp(1, 64) as usize];
        a
    }

    pub fn zoom(&self) -> f32 {
        [0.5, 1.0, 1.5][self.zoom as usize]
    }

    /// One tic of the game and of everything around it. False if the program ends in it.
    pub fn tic(&mut self) -> bool {
        self.g.menuactive = self.menu.active();
        if !self.g.tic() {
            return false;
        }
        self.after_tic();
        true
    }

    /// Status bar, automap and messages, and the cameras.
    pub fn after_tic(&mut self) {
        let e = &self.g.ev;
        let now = [e.body_created, e.level_started, e.covered, e.level_completed, e.game_started];
        let old = std::mem::replace(&mut self.ev, now);
        let new: [bool; 5] = std::array::from_fn(|i| now[i] != old[i]);
        if new[1] {
            self.input.release();
            self.cover_left = 0;
            if self.sky != self.g.sky {
                self.sky = self.g.sky.clone();
            }
            self.gfx.sky = self.g.res.texture(&self.g.sky);
            self.views.start_level(&self.g);
            if self.last_phase == Phase::Intermission || new[4] {
                self.am.hides = false;
            }
        }
        if new[3] {
            self.am.hides = true;
            self.status.palette = -1;
            self.shown_pal = 0;
        }
        if new[0] {
            self.status.start(&self.g);
            self.shown_pal = 0;
            self.hud.start(&self.g);
        }
        if new[2] {
            self.cover_left = 36;
            self.cover_seed = self.cover_seed.wrapping_mul(69069).wrapping_add(now[2] * 12345 + 1);
        }
        if self.g.phase != Phase::Level {
            return;
        }
        let me = self.g.consoleplayer;
        if self.g.automap_open && self.g.players[me].life != Life::Alive {
            self.g.automap_open = false;
        }
        if self.am.was_open && !self.g.automap_open {
            if new[4] { self.am.was_open = false } else { self.am_closed() }
        }
        self.status.tic(&mut self.g);
        self.am.tic(&self.g);
        self.hud.tic(&mut self.g);
        if self.tele != self.g.ev.teleported {
            self.tele = self.g.ev.teleported;
            self.views.jump = true;
        }
        if self.spied != self.g.displayplayer {
            self.spied = self.g.displayplayer;
            self.views.jump = true;
        }
        self.views.tic(&mut self.g, self.view);
        if self.cover_left > 0 && !self.g.paused && !(self.g.menuactive && !self.g.netgame && !self.g.demo.playing) {
            self.cover_left -= 1;
        }
    }

    fn make_border(&mut self) {
        let s = &self.first.size;
        let mut c = Canvas::default();
        let name = if self.g.doom2() { "GRNROCK" } else { "FLOOR7_2" };
        let f = self.g.res.flat(&self.g.wad, name) as usize;
        c.tiles(&self.gfx.flats[f], 0, 0, 320, 168);
        let (l, t, w, h) = (s.left, s.top, s.vw, s.vh);
        if w < 320 {
            for x in (0..w).step_by(8) {
                c.named(&self.gfx, "BRDR_T", l + x, t - 8);
                c.named(&self.gfx, "BRDR_B", l + x, t + h);
            }
            for y in (0..h).step_by(8) {
                c.named(&self.gfx, "BRDR_L", l - 8, t + y);
                c.named(&self.gfx, "BRDR_R", l + w, t + y);
            }
            c.named(&self.gfx, "BRDR_TL", l - 8, t - 8);
            c.named(&self.gfx, "BRDR_TR", l + w, t - 8);
            c.named(&self.gfx, "BRDR_BL", l - 8, t + h);
            c.named(&self.gfx, "BRDR_BR", l + w, t + h);
        }
        self.border = c.px[..320 * 168].to_vec();
    }

    /// Draws the picture that belongs to the state now, into `out`.
    pub fn draw(&mut self) {
        if self.size_changed {
            self.size_changed = false;
            let s = Size::new(self.set.num("screenblocks").clamp(3, 11), self.set.num("detaillevel") != 0);
            let mut f = First::new(s);
            f.keep_fuzz(&self.first);
            self.first = f;
            self.make_border();
            self.border_left = 3;
        }
        let level = self.g.phase == Phase::Level;
        let wipe = self.g.ev.force_wipe || self.g.phase != self.last_phase;
        self.g.ev.force_wipe = false;
        let old = if wipe { std::mem::take(&mut self.out.px) } else { vec![] };
        if self.view != self.last_view {
            if self.view == 0 {
                self.cv.px.fill(0);
                self.status.full = true;
                self.border_left = 3;
            }
            self.last_view = self.view;
        }
        self.cv.clear();
        let first_level = level && (self.last_phase != Phase::Level || !self.level_shown);
        let mut level_px = false;
        if level && self.g.gametic != 0 {
            level_px = self.draw_level(wipe, first_level);
            self.level_shown = true;
            let p = self.status.palette;
            if self.status.choose_palette(&self.g) != p {
                self.shown_pal = self.status.palette;
            }
        } else if !level {
            self.level_shown = false;
            match self.g.phase {
                Phase::Intermission => pages::intermission(&mut self.cv, &self.gfx, &self.g),
                Phase::Finale => {
                    if pages::finale(&mut self.cv, &self.gfx, &self.g, &mut self.last_end) {
                        self.g.sound(sound::Org::None, sfx::PISTOL);
                    }
                }
                _ => {
                    if let Some(p) = self.gfx.pic(&self.g.title.page) {
                        self.cv.pic(&p, 0, 0);
                    }
                }
            }
            if self.g.phase != self.last_phase {
                self.shown_pal = 0;
            }
        }
        if self.g.paused {
            let s = &self.first.size;
            let (l, w, t) = if self.view > 0 { (0, 320, 0) } else { (s.left, s.vw, s.top) };
            self.cv.named(&self.gfx, "M_PAUSE", l + (w - 68) / 2, if self.g.automap_open { 4 } else { t + 4 });
        }
        if self.help_gone > 0 {
            self.help_gone -= 1;
            if self.help_gone == 0 {
                self.status.full = true;
            }
        }
        if self.menu.help() {
            self.help_gone = 2;
        }
        let mut cv = std::mem::take(&mut self.cv);
        self.draw_menu(&mut cv);
        self.cv = cv;
        self.last_phase = self.g.phase;
        self.last_hides = self.am.hides;
        self.last_menu = self.menu.active();
        self.compose(level_px);
        self.out.pal = self.palette();
        if wipe {
            self.start_melt(old);
        }
    }

    /// Puts the parts together. In views 1 to 3 everything is enlarged to 640 × 400.
    fn compose(&mut self, level_px: bool) {
        let o = &mut self.out;
        if self.view == 0 {
            (o.w, o.h) = (320, 200);
            o.px.clear();
            o.px.extend_from_slice(&self.cv.px);
            return;
        }
        (o.w, o.h) = (640, 400);
        o.px.resize(640 * 400, 0);
        if level_px {
            o.px[..BW * BH].copy_from_slice(&self.big.px);
        }
        over(&mut o.px, &self.cv, !level_px);
    }

    fn draw_level(&mut self, wipe: bool, first_level: bool) -> bool {
        let map = self.g.automap_open;
        let who = self.g.displayplayer;
        self.look.divers = self.views.divers(&self.g, self.view);
        let full = std::mem::take(&mut self.status.full) || wipe;
        let (vw, vh, left, top, low) = {
            let s = &self.first.size;
            (s.vw, s.vh, s.left, s.top, s.d == 2)
        };
        let small = self.view == 0 && !map && vw < 320;
        let fh = font_height(&self.gfx);
        if small {
            for y in (0..2 * fh + 2).filter(|y| *y < 168) {
                for x in 0..320 {
                    let outside = y < top || y >= top + vh || x < left || (x >= left + vw && !low);
                    if outside {
                        self.cv.put(x, y, self.border[(y * 320 + x) as usize]);
                    }
                }
            }
        }
        if map {
            self.am.draw(&mut self.cv, &self.gfx, &self.g, Some(&self.views.known));
        }
        if self.view > 0 {
            self.status.draw(&mut self.cv, &self.gfx, &self.g, true, false);
        } else {
            let tall = vh == 200 && !map;
            if !tall {
                self.status.draw(&mut self.cv, &self.gfx, &self.g, full || self.last_tall, true);
            } else if full {
                self.status.full = true;
            }
            self.last_tall = tall;
        }
        let mut level_px = false;
        if !map {
            // in views 1 to 3 the first-person picture only finds the lines that count as seen
            let dry = self.view > 0;
            let eye = if dry { self.g.players[who].viewz } else { self.views.eye(&self.g) };
            let weapon = !self.g.players[who].diving;
            let mut c = Ctx { px: &mut self.cv.px, gfx: &self.gfx, look: &self.look, g: &self.g };
            self.first.render(&mut c, who, eye, weapon, dry);
            for &l in &self.first.marked {
                self.g.lines[l].flags |= ML_MAPPED;
            }
            match self.view {
                0 => {}
                1 => {
                    self.third.render(&mut self.big, &self.g, &self.gfx, &self.look, self.views.cam, who, self.views.mark);
                    level_px = true;
                }
                v => {
                    let o = &self.g.mo[self.g.players[who].mo];
                    let s = Scene {
                        g: &self.g, gfx: &self.gfx, look: &self.look, sight: &self.views.sight, known: &self.views.known, polys: &self.views.polys, who,
                        x: o.x as f32 / 65536.0, y: o.y as f32 / 65536.0, z: self.views.center, zoom: self.zoom(), iso: v == 2,
                    };
                    s.render(&mut self.big);
                    level_px = true;
                }
            }
            if self.cover_left > 0 {
                let t = 35 - (self.cover_left - 1).min(35);
                if self.view == 0 {
                    crate::draw::look::cover(&mut self.cv.px, 320, [left, top, vw, vh], t, self.cover_seed);
                } else {
                    crate::draw::look::cover(&mut self.big.px, BW as i32, [0, 0, BW as i32, BH as i32], t, self.cover_seed);
                }
            }
            if self.view >= 2 && self.input.pointing {
                let (x, y) = (self.input.px as i32, self.input.py as i32);
                for d in -4..=4 {
                    for (x, y) in [(x + d, y), (x, y + d)] {
                        if (0..BW as i32).contains(&x) && (0..BH as i32).contains(&y) {
                            self.big.px[y as usize * BW + x as usize] = self.gfx.white;
                        }
                    }
                }
            }
            self.numbers(if dry { [0, 8, 320, 168] } else { [left, if top == 0 { 8 } else { top }, vw, vh] });
        }
        self.hud.draw(&mut self.cv, &self.gfx, map);
        if small {
            if self.menu.active() || self.last_menu || self.last_hides || first_level {
                self.border_left = 3;
            }
            if self.border_left > 0 {
                self.border_left -= 1;
                for y in 0..168 {
                    for x in 0..320 {
                        if y < top || y >= top + vh || x < left || x >= left + vw {
                            self.cv.put(x, y, self.border[(y * 320 + x) as usize]);
                        }
                    }
                }
            }
        }
        level_px
    }

    /// The numbers of the variant at the upper right, and what is shown when all monsters have surrendered.
    fn numbers(&mut self, [left, top, w, h]: [i32; 4]) {
        let g = &self.g;
        let fh = font_height(&self.gfx) + 1;
        let lines = [format!("PAINT {}%", g.paint.share()), format!("LEFT {}", g.monsters_left()), format!("STORM {}", g.players[g.consoleplayer].storm)];
        for (i, s) in lines.iter().enumerate() {
            let x = left + w - 3 - width(&self.gfx, s);
            self.cv.text_edged(&self.gfx, x, top + 3 + i as i32 * fh, s);
        }
        if g.paint.countdown >= 0 {
            for (i, s) in ["ALL CLEAR", "HOLD USE TO LEAVE"].iter().enumerate() {
                self.cv.text_edged(&self.gfx, left + (w - width(&self.gfx, s)) / 2, top + h / 4 + i as i32 * (fh + 2), s);
            }
        }
    }

    /// The colors of the display: palette, the blue flash of the variant, brightness level.
    fn palette(&self) -> Vec<u8> {
        let n = self.shown_pal.clamp(0, 13) as usize;
        let base = &self.gfx.playpal[..768];
        let curve = &tables::GAMMA[self.set.num("usegamma").clamp(0, 4) as usize];
        let fix = |v: u8| curve[v as usize] & !3;
        if (1..=8).contains(&n) {
            // the same strength as the red palettes, which go one ninth further each time
            return base.iter().enumerate().map(|(i, &v)| fix(((v as usize * (9 - n) + if i % 3 == 2 { 255 * n } else { 0 }) / 9) as u8)).collect();
        }
        self.gfx.playpal.get(n * 768..n * 768 + 768).unwrap_or(base).iter().map(|&v| fix(v)).collect()
    }

    // ---- the melt ----

    fn start_melt(&mut self, old: Vec<u8>) {
        let mut y = vec![0i32; 320];
        y[0] = -(self.g.mrandom() % 16);
        for i in 1..320 {
            let r = self.g.mrandom() % 3 - 1;
            y[i] = (y[i - 1] + r).min(0);
            if y[i] == -16 {
                y[i] = -15;
            }
        }
        y.truncate(160);
        let n = self.out.px.len();
        let old = match (old.len(), n) {
            (a, b) if a == b => old,
            (64000, 256000) => (0..n).map(|i| old[i / 640 / 2 * 320 + i % 640 / 2]).collect(),
            (256000, 64000) => (0..n).map(|i| old[i / 320 * 2 * 640 + i % 320 * 2]).collect(),
            _ => vec![0; n],
        };
        self.melt = Some(Melt { old, new: self.out.px.clone(), y });
    }

    /// Some steps of the melt, and its picture in `out`. The melt is over when no step moved anything.
    pub fn melt_steps(&mut self, steps: i32) {
        let Some(mut m) = self.melt.take() else { return };
        let mut moved = false;
        for _ in 0..steps.max(1) {
            for y in &mut m.y {
                if *y < 0 {
                    *y += 1;
                    moved = true;
                } else if *y < 200 {
                    *y = (*y + if *y < 16 { *y + 1 } else { 8 }).min(200);
                    moved = true;
                }
            }
        }
        let (w, h) = (self.out.w, self.out.h);
        let k = w / 320;
        for x in 0..w {
            let y0 = m.y[x / (2 * k)].max(0) as usize * k;
            for y in 0..h {
                self.out.px[y * w + x] = if y < y0 { m.new[y * w + x] } else { m.old[(y - y0) * w + x] };
            }
        }
        if self.menu.active() {
            let mut c = Canvas::default();
            self.draw_menu(&mut c);
            if k == 2 {
                over(&mut self.out.px, &c, false);
            } else {
                for i in 0..64000 {
                    if c.on[i] {
                        self.out.px[i] = c.px[i];
                    }
                }
            }
        }
        if moved {
            self.melt = Some(m);
        }
    }
}

/// Puts a small picture over a large one, each pixel as 2 × 2.
fn over(to: &mut [u8], c: &Canvas, all: bool) {
    for y in 0..200 {
        for x in 0..320 {
            let i = y * 320 + x;
            if all || c.on[i] {
                let j = y * 2 * 640 + x * 2;
                to[j] = c.px[i];
                to[j + 1] = c.px[i];
                to[j + 640] = c.px[i];
                to[j + 641] = c.px[i];
            }
        }
    }
}
