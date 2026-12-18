//! Drawing of the whole picture (chapter 10 §0.4): 3D view, status bar, automap, menus, intermission,
//! finale, summary, title pages, view border and screen melt. No SDL here.
use crate::data::*;
use crate::fixed::*;
use crate::game::finale::FinaleStage;
use crate::game::hud::Face;
use crate::game::menu::{Kind, MenuId};
use crate::game::types::*;
use crate::game::wi::WiState;
use crate::game::{Game, GameState};
use crate::level::*;
use crate::render::Renderer;
use std::collections::HashMap;

pub const W: usize = 320;
pub const H: usize = 200;

pub struct Screen {
    pub pixels: Vec<u8>,
    /// RGB after palette and gamma (768 bytes)
    pub palette: Vec<u8>,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

impl Screen {
    pub fn new() -> Screen {
        Screen { pixels: vec![0; W * H], palette: vec![0; 768] }
    }
    pub fn rgb(&self) -> Vec<u8> {
        let mut rgb = Vec::with_capacity(W * H * 3);
        for &p in &self.pixels {
            let i = p as usize * 3;
            rgb.extend_from_slice(&self.palette[i..i + 3]);
        }
        rgb
    }
    pub fn write_png(&self, path: &str) {
        let _ = crate::png::write_rgb(path, W, H, &self.rgb());
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ScreenKind {
    Level,
    Intermission,
    Finale,
    Title,
    Summary,
}

pub struct Melt {
    pub old: Vec<u8>,
    pub new: Vec<u8>,
    pub y: [i32; 160],
}

#[derive(Default)]
struct BarState {
    bg: Vec<u8>,
    last_spawn: u32,
    complete: bool,
    weapon_drawn: [Option<usize>; 6],
    face: Option<usize>,
    keys: [Option<usize>; 3],
    last_view_full: bool,
    am_was_open: bool,
    help_gone: i32,
}

pub struct Drawer {
    pub r: Renderer,
    lumps: HashMap<String, Option<usize>>,
    last_kind: ScreenKind,
    border: Vec<u8>,
    border_count: i32,
    menu_was_open: bool,
    am_hides_prev: bool,
    level_first: bool,
    last_size: (i32, bool),
    bar: BarState,
    pal_set: i32,
    last_gamma: i32,
    last_bunny: i32,
    pub melt: Option<Melt>,
    /// keep the melt for showing (window); headless only makes the draws
    pub animate_melt: bool,
    font_height: i32,
}

fn flat_name_bg(g: &Game) -> &'static str {
    if g.commercial() {
        "GRNROCK"
    } else {
        "FLOOR7_2"
    }
}

impl Drawer {
    pub fn new(g: &Game) -> Drawer {
        let r = Renderer::new(g);
        let mut d = Drawer {
            r,
            lumps: HashMap::new(),
            last_kind: ScreenKind::Title,
            border: vec![0; W * 168],
            border_count: 0,
            menu_was_open: false,
            am_hides_prev: false,
            level_first: true,
            last_size: (-1, false),
            bar: BarState::default(),
            pal_set: -1,
            last_gamma: -1,
            last_bunny: -1,
            melt: None,
            animate_melt: false,
            font_height: 7,
        };
        if let Some(l) = d.lump(g, "STCFN033") {
            d.font_height = Self::patch_size(g, l).1;
        }
        // the empty bar
        let mut bg = vec![0u8; W * H];
        if let Some(l) = d.lump(g, "STBAR") {
            Self::draw_patch_raw(g, &mut bg, 0, 168, l, false);
        } else {
            let a = d.need(g, "STMBARL");
            let b = d.need(g, "STMBARR");
            Self::draw_patch_raw(g, &mut bg, 0, 168, a, false);
            Self::draw_patch_raw(g, &mut bg, 104, 168, b, false);
        }
        d.bar.bg = bg;
        d
    }

    fn lump(&mut self, g: &Game, name: &str) -> Option<usize> {
        if let Some(v) = self.lumps.get(name) {
            return *v;
        }
        let v = g.wad.check_num(name);
        self.lumps.insert(name.to_string(), v);
        v
    }

    fn need(&mut self, g: &Game, name: &str) -> usize {
        match self.lump(g, name) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
        }
    }

    fn patch_size(g: &Game, l: usize) -> (i32, i32, i32, i32) {
        let d = g.wad.lump(l);
        if d.len() < 8 {
            return (0, 0, 0, 0);
        }
        let r = |o: usize| i16::from_le_bytes([d[o], d[o + 1]]) as i32;
        (r(0), r(2), r(4), r(6))
    }

    /// Draws a picture (chapter 09 §1.2). Out of the screen is a fatal error.
    fn draw_patch_raw(g: &Game, buf: &mut [u8], x: i32, y: i32, l: usize, flip: bool) {
        let d = g.wad.lump(l);
        if d.len() < 8 {
            return;
        }
        let (w, h, lo, to) = Self::patch_size(g, l);
        let x0 = x - lo;
        let y0 = y - to;
        if x0 < 0 || y0 < 0 || x0 + w > W as i32 || y0 + h > H as i32 {
            crate::fatal(&format!("Bad V_DrawPatch: {} at ({}, {})", g.wad.name(l), x, y));
        }
        for c in 0..w {
            let o = 8 + 4 * c as usize;
            if o + 4 > d.len() {
                break;
            }
            let mut p = u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize;
            let sx = if flip { x0 + w - 1 - c } else { x0 + c };
            while p < d.len() && d[p] != 0xff {
                let top = d[p] as i32;
                let len = d.get(p + 1).copied().unwrap_or(0) as i32;
                for k in 0..len {
                    let yy = y0 + top + k;
                    if let Some(&px) = d.get(p + 3 + k as usize) {
                        if (0..H as i32).contains(&yy) {
                            buf[yy as usize * W + sx as usize] = px;
                        }
                    }
                }
                p += len as usize + 4;
            }
        }
    }

    fn patch(&mut self, g: &Game, s: &mut Screen, x: i32, y: i32, name: &str) {
        let l = self.need(g, name);
        Self::draw_patch_raw(g, &mut s.pixels, x, y, l, false);
    }

    fn patch_opt(&mut self, g: &Game, s: &mut Screen, x: i32, y: i32, name: &str) {
        if let Some(l) = self.lump(g, name) {
            Self::draw_patch_raw(g, &mut s.pixels, x, y, l, false);
        }
    }

    fn width_of(&mut self, g: &Game, name: &str) -> i32 {
        let l = self.need(g, name);
        Self::patch_size(g, l).0
    }

    fn height_of(&mut self, g: &Game, name: &str) -> i32 {
        let l = self.need(g, name);
        Self::patch_size(g, l).1
    }

    fn tile_flat(&mut self, g: &Game, buf: &mut [u8], name: &str, rows: usize) {
        let Some(l) = self.lump(g, name) else { crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())) };
        let f = g.wad.lump(l);
        for y in 0..rows {
            for x in 0..W {
                buf[y * W + x] = f.get((y & 63) * 64 + (x & 63)).copied().unwrap_or(0);
            }
        }
    }

    // ---------- font ----------

    fn char_lump(&mut self, g: &Game, c: u8) -> Option<usize> {
        let c = c.to_ascii_uppercase();
        if !(33..=95).contains(&c) {
            return None;
        }
        self.lump(g, &format!("STCFN{:03}", c))
    }

    pub fn text_width(&mut self, g: &Game, t: &str) -> i32 {
        let mut w = 0;
        for &c in t.as_bytes() {
            w += match self.char_lump(g, c) {
                Some(l) => Self::patch_size(g, l).0,
                None => 4,
            };
        }
        w
    }

    /// Text with line breaks (menu: step 12, finale: step 11). A character beyond column 320 ends it.
    fn write_text(&mut self, g: &Game, s: &mut Screen, x0: i32, y0: i32, t: &str, step: i32) {
        let (mut x, mut y) = (x0, y0);
        for &c in t.as_bytes() {
            if c == b'\n' {
                x = x0;
                y += step;
                continue;
            }
            match self.char_lump(g, c) {
                None => x += 4,
                Some(l) => {
                    let w = Self::patch_size(g, l).0;
                    if x + w > W as i32 {
                        break;
                    }
                    Self::draw_patch_raw(g, &mut s.pixels, x, y, l, false);
                    x += w;
                }
            }
        }
    }

    /// A line of the heads-up display (§2.1).
    fn hud_line(&mut self, g: &Game, s: &mut Screen, y: i32, t: &str) {
        let mut x = 0;
        for &c in t.as_bytes().iter().take(80) {
            match self.char_lump(g, c) {
                None => {
                    x += 4;
                    if x >= W as i32 {
                        break;
                    }
                }
                Some(l) => {
                    let w = Self::patch_size(g, l).0;
                    if x + w > W as i32 {
                        break;
                    }
                    Self::draw_patch_raw(g, &mut s.pixels, x, y, l, false);
                    x += w;
                }
            }
        }
    }

    // ---------- the frame ----------

    pub fn display(&mut self, g: &mut Game, s: &mut Screen) {
        let kind = match g.gamestate {
            GameState::Level => ScreenKind::Level,
            GameState::Intermission => ScreenKind::Intermission,
            GameState::Finale => ScreenKind::Finale,
            GameState::DemoScreen => ScreenKind::Title,
            GameState::Summary => ScreenKind::Summary,
        };
        // 1. view size
        let size = (g.screenblocks, g.detail_low);
        let size_changed = size != self.last_size;
        if size_changed {
            self.r.set_view_size(g.screenblocks, g.detail_low);
            self.last_size = size;
            self.border_count = 3;
            let mut b = vec![0u8; W * H];
            let bg = flat_name_bg(g);
            self.tile_flat(g, &mut b, bg, 168);
            self.draw_border_frame(g, &mut b);
            b.truncate(W * 168);
            self.border = b;
        }
        // 2. melt?
        let wipe = kind != self.last_kind || g.wipe_requested;
        g.wipe_requested = false;
        let old = if wipe { Some(s.pixels.clone()) } else { None };
        let narrow = self.r.scaledviewwidth < 320;
        // 3. strips behind message and chat
        if kind == ScreenKind::Level && !g.automapactive && narrow {
            self.restore_text_strips(s);
        }
        // 4. the screen itself
        match kind {
            ScreenKind::Level => {
                if g.gametic != 0 {
                    if wipe {
                        self.bar.complete = true;
                    }
                    if g.automapactive {
                        self.draw_automap(g, s);
                    }
                    let bar_shown = g.screenblocks < 11 || g.automapactive;
                    if bar_shown {
                        self.draw_status_bar(g, s);
                    }
                    self.bar.last_view_full = !narrow && g.screenblocks >= 11;
                    if !g.automapactive {
                        self.r.render_player_view(g, &mut s.pixels);
                    }
                    self.draw_messages(g, s);
                }
                let pal = g.st_palette();
                self.set_palette(g, s, pal);
            }
            ScreenKind::Intermission => self.draw_intermission(g, s),
            ScreenKind::Finale => self.draw_finale(g, s),
            ScreenKind::Title => {
                let n = g.pagename.clone();
                if !n.is_empty() {
                    self.patch(g, s, 0, 0, &n);
                }
            }
            ScreenKind::Summary => self.draw_summary(g, s),
        }
        // 5. palette 0 for a new screen that isn't a level
        if kind != self.last_kind && kind != ScreenKind::Level {
            self.set_palette(g, s, 0);
        }
        if kind != ScreenKind::Level {
            self.pal_set = -1;
            self.force_palette(g, s, 0);
        }
        // 6. view border
        if kind == ScreenKind::Level && !g.automapactive && narrow {
            let first_level_pic = self.level_first || self.last_kind != ScreenKind::Level;
            if g.menu.active || self.menu_was_open || self.am_hides_prev || first_level_pic || size_changed {
                self.border_count = 3;
            }
            if self.border_count > 0 {
                let n = W * 168;
                s.pixels[..n].iter_mut().zip(self.border.iter()).enumerate().for_each(|(i, (d, b))| {
                    let (x, y) = ((i % W) as i32, (i / W) as i32);
                    let inview = x >= self.r.viewwindowx
                        && x < self.r.viewwindowx + self.r.scaledviewwidth
                        && y >= self.r.viewwindowy
                        && y < self.r.viewwindowy + self.r.viewheight;
                    if !inview {
                        *d = *b;
                    }
                });
                self.border_count -= 1;
            }
            self.level_first = false;
        }
        if kind != ScreenKind::Level {
            self.level_first = true;
        }
        self.am_hides_prev = g.hu.automap_hides_view;
        // 7. pause
        if g.paused {
            let y = if g.automapactive { 4 } else { self.r.viewwindowy + 4 };
            let x = self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2;
            self.patch(g, s, x, y, "M_PAUSE");
        }
        // 8. menu
        self.draw_menu(g, s);
        self.menu_was_open = g.menu.active;
        self.last_kind = kind;
        // melt: the 320 display draws
        if let Some(old) = old {
            let mut y = [0i32; 320];
            y[0] = -(g.m_random() % 16);
            for i in 1..320 {
                let r = g.m_random() % 3 - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 {
                    y[i] = 0;
                } else if y[i] == -16 {
                    y[i] = -15;
                }
            }
            if self.animate_melt {
                let mut yy = [0; 160];
                yy.copy_from_slice(&y[..160]);
                self.melt = Some(Melt { old, new: s.pixels.clone(), y: yy });
            }
        }
    }

    /// One step of the melt (chapter 10 §7). Returns true while the melt goes on. Writes the mixed picture.
    pub fn melt_step(&mut self, s: &mut Screen, steps: i32) -> bool {
        let Some(m) = self.melt.as_mut() else { return false };
        let mut changed = false;
        for _ in 0..steps.max(1) {
            for v in m.y.iter_mut() {
                if *v < 0 {
                    *v += 1;
                    changed = true;
                } else if *v < 200 {
                    let dy = if *v < 16 { *v + 1 } else { 8 };
                    *v = (*v + dy).min(200);
                    changed = true;
                }
            }
        }
        for (b, &v) in m.y.iter().enumerate() {
            let f = v.max(0) as usize;
            for x in b * 2..b * 2 + 2 {
                for y in 0..H {
                    s.pixels[y * W + x] = if y < f { m.new[y * W + x] } else { m.old[(y - f) * W + x] };
                }
            }
        }
        if !changed {
            let new = std::mem::take(&mut m.new);
            s.pixels = new;
            self.melt = None;
            return false;
        }
        true
    }

    /// Draws only the menu over the current picture (used while melting).
    pub fn overlay_menu(&mut self, g: &mut Game, s: &mut Screen) {
        self.draw_menu(g, s);
    }

    fn set_palette(&mut self, g: &Game, s: &mut Screen, n: i32) {
        if n != self.pal_set || g.usegamma != self.last_gamma || g.hu.gamma_reset_palette {
            self.force_palette(g, s, n);
            self.pal_set = n;
        }
    }

    fn force_palette(&mut self, g: &Game, s: &mut Screen, n: i32) {
        self.last_gamma = g.usegamma;
        let pal = &self.r.data.playpal;
        let base = (n as usize) * 768;
        let gm = &GAMMA[g.usegamma.clamp(0, 4) as usize];
        for i in 0..768 {
            let v = pal.get(base + i).copied().unwrap_or(0);
            s.palette[i] = gm[v as usize] & 0xfc;
        }
    }

    // ---------- view border ----------

    fn draw_border_frame(&mut self, g: &Game, b: &mut [u8]) {
        if self.r.scaledviewwidth == 320 {
            return;
        }
        let l = self.r.viewwindowx;
        let t = self.r.viewwindowy;
        let r = l + self.r.scaledviewwidth - 1;
        let bt = t + self.r.viewheight - 1;
        let names = ["BRDR_T", "BRDR_B", "BRDR_L", "BRDR_R", "BRDR_TL", "BRDR_TR", "BRDR_BL", "BRDR_BR"];
        let ls: Vec<usize> = names.iter().map(|n| self.need(g, n)).collect();
        let mut x = l;
        while x <= r {
            Self::draw_patch_raw(g, b, x, t - 8, ls[0], false);
            Self::draw_patch_raw(g, b, x, bt + 1, ls[1], false);
            x += 8;
        }
        let mut y = t;
        while y <= bt {
            Self::draw_patch_raw(g, b, l - 8, y, ls[2], false);
            Self::draw_patch_raw(g, b, r + 1, y, ls[3], false);
            y += 8;
        }
        Self::draw_patch_raw(g, b, l - 8, t - 8, ls[4], false);
        Self::draw_patch_raw(g, b, r + 1, t - 8, ls[5], false);
        Self::draw_patch_raw(g, b, l - 8, bt + 1, ls[6], false);
        Self::draw_patch_raw(g, b, r + 1, bt + 1, ls[7], false);
    }

    /// §0.5: the rows of the message and the chat line get the border back outside the view.
    fn restore_text_strips(&mut self, s: &mut Screen) {
        let fh = self.font_height;
        let vx = self.r.viewwindowx;
        let vy = self.r.viewwindowy;
        let vh = self.r.viewheight;
        let low = self.r.viewwidth != self.r.scaledviewwidth;
        let rows_top = 0;
        let rows_bottom = (2 * (fh + 1)).min(168);
        for y in rows_top..rows_bottom {
            let o = y as usize * W;
            if y < vy || y >= vy + vh {
                s.pixels[o..o + W].copy_from_slice(&self.border[o..o + W]);
            } else {
                // left strip
                s.pixels[o..o + vx as usize].copy_from_slice(&self.border[o..o + vx as usize]);
                // right strip; in low detail at the wrong place
                let rx = if low { vx + self.r.viewwidth } else { vx + self.r.scaledviewwidth } as usize;
                let e = (rx + vx as usize).min(W);
                s.pixels[o + rx..o + e].copy_from_slice(&self.border[o + rx..o + e]);
            }
        }
    }

    // ---------- status bar (§1) ----------

    fn restore_bg(&mut self, s: &mut Screen, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(H as i32) {
            for xx in x.max(0)..(x + w).min(W as i32) {
                let o = yy as usize * W + xx as usize;
                s.pixels[o] = self.bar.bg[o];
            }
        }
    }

    fn restore_patch_field(&mut self, g: &Game, s: &mut Screen, x: i32, y: i32, l: usize) {
        let (w, h, lo, to) = Self::patch_size(g, l);
        self.restore_bg(s, x - lo, y - to, w, h);
    }

    /// A number of the status bar or of the intermission, right-aligned at x (§1.3).
    #[allow(clippy::too_many_arguments)]
    fn draw_num(&mut self, g: &Game, s: &mut Screen, x: i32, y: i32, value: i32, digits: i32, prefix: &str, minus: &str, restore: bool) {
        let d0 = self.need(g, &format!("{}0", prefix));
        let (w, h, _, _) = Self::patch_size(g, d0);
        if restore {
            self.restore_bg(s, x - digits * w, y, digits * w, h);
        }
        if value == 1994 {
            return;
        }
        let mut num = value;
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 {
                num = -9;
            } else if digits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let mut x = x;
        if num == 0 {
            self.patch(g, s, x - w, y, &format!("{}0", prefix));
            x -= w;
        }
        let mut n = digits;
        while num != 0 && n > 0 {
            x -= w;
            self.patch(g, s, x, y, &format!("{}{}", prefix, num % 10));
            num /= 10;
            n -= 1;
        }
        if neg {
            self.patch_opt(g, s, x - 8, y, minus);
        }
    }

    fn face_name(g: &Game) -> String {
        match g.st.face {
            Face::Straight0 => "STFST00".into(),
            Face::Straight(p, n) => format!("STFST{}{}", p, n),
            Face::TurnA(p) => format!("STFTR{}0", p),
            Face::TurnB(p) => format!("STFTL{}0", p),
            Face::Ouch(p) => format!("STFOUCH{}", p),
            Face::Grin(p) => format!("STFEVL{}", p),
            Face::Rage(p) => format!("STFKILL{}", p),
            Face::God => "STFGOD0".into(),
            Face::Dead => "STFDEAD0".into(),
        }
    }

    fn draw_status_bar(&mut self, g: &Game, s: &mut Screen) {
        let p = &g.players[g.consoleplayer];
        let mut complete = self.bar.complete;
        if g.hu.spawn_count != self.bar.last_spawn {
            self.bar.last_spawn = g.hu.spawn_count;
            self.bar.weapon_drawn = [None; 6];
            complete = true;
        }
        if self.bar.last_view_full && g.screenblocks < 11 {
            complete = true;
        }
        if g.automapactive && !self.bar.am_was_open {
            complete = true;
        }
        self.bar.am_was_open = g.automapactive;
        if matches!(g.menu.current, MenuId::Read1 | MenuId::Read2) && g.menu.active {
            self.bar.help_gone = 2;
        } else if self.bar.help_gone > 0 {
            self.bar.help_gone -= 1;
            if self.bar.help_gone == 0 {
                complete = true;
            }
        }
        self.bar.complete = false;
        let restore = !complete;
        if complete {
            let o = 168 * W;
            s.pixels[o..].copy_from_slice(&self.bar.bg[o..]);
            if g.netgame {
                self.patch(g, s, 143, 168, "STFB0");
            }
        }
        // 1. numbers
        let ammo_type = g.defs.weapons[p.readyweapon].ammo;
        let ammo = if (0..4).contains(&ammo_type) { p.ammo[ammo_type as usize] } else { 1994 };
        self.draw_num(g, s, 44, 171, ammo, 3, "STTNUM", "STTMINUS", restore);
        for (row, t) in [(0, AM_CLIP), (1, AM_SHELL), (3, AM_CELL), (2, AM_MISL)] {
            let y = 173 + row * 6;
            self.draw_num(g, s, 288, y, p.ammo[t], 3, "STYSNUM", "STTMINUS", restore);
            self.draw_num(g, s, 314, y, p.maxammo[t], 3, "STYSNUM", "STTMINUS", restore);
        }
        if complete {
            self.patch(g, s, 90, 171, "STTPRCNT");
        }
        self.draw_num(g, s, 90, 171, p.health, 3, "STTNUM", "STTMINUS", restore);
        if complete {
            self.patch(g, s, 221, 171, "STTPRCNT");
        }
        self.draw_num(g, s, 221, 171, p.armorpoints, 3, "STTNUM", "STTMINUS", restore);
        // 2. weapon numbers
        if g.deathmatch == 0 {
            if complete {
                self.patch(g, s, 104, 168, "STARMS");
            }
            for i in 0..6 {
                let x = 111 + (i as i32 % 3) * 12;
                let y = 172 + (i as i32 / 3) * 10;
                let name = if p.weaponowned[i + 1] { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                let l = self.need(g, &name);
                if complete || self.bar.weapon_drawn[i] != Some(l) {
                    if let Some(old) = self.bar.weapon_drawn[i] {
                        self.restore_patch_field(g, s, x, y, old);
                    }
                    Self::draw_patch_raw(g, &mut s.pixels, x, y, l, false);
                    self.bar.weapon_drawn[i] = Some(l);
                }
            }
        }
        // 3. face
        let fl = self.need(g, &Self::face_name(g));
        if complete || self.bar.face != Some(fl) {
            if let Some(old) = self.bar.face {
                if !complete {
                    self.restore_patch_field(g, s, 143, 168, old);
                }
            }
            Self::draw_patch_raw(g, &mut s.pixels, 143, 168, fl, false);
            self.bar.face = Some(fl);
        }
        // 4. keys
        for c in 0..3 {
            let k = if p.cards[c + 3] {
                Some(c + 3)
            } else if p.cards[c] {
                Some(c)
            } else {
                None
            };
            let y = 171 + 10 * c as i32;
            match k {
                Some(k) => {
                    let l = self.need(g, &format!("STKEYS{}", k));
                    if complete || self.bar.keys[c] != Some(l) {
                        if let Some(old) = self.bar.keys[c] {
                            if !complete {
                                self.restore_patch_field(g, s, 239, y, old);
                            }
                        }
                        Self::draw_patch_raw(g, &mut s.pixels, 239, y, l, false);
                        self.bar.keys[c] = Some(l);
                    }
                }
                None => {
                    if complete {
                        self.bar.keys[c] = None;
                    }
                }
            }
        }
        // 5. frags
        if g.deathmatch != 0 {
            let me = g.consoleplayer;
            let mut f = 0;
            for i in 0..4 {
                if i != me {
                    f += p.frags[i];
                }
            }
            f -= p.frags[me];
            self.draw_num(g, s, 138, 171, f, 2, "STTNUM", "STTMINUS", restore);
        }
    }

    // ---------- messages (§2) ----------

    fn draw_messages(&mut self, g: &Game, s: &mut Screen) {
        if g.hu.message_on {
            if let Some(m) = &g.hu.message {
                let m = m.clone();
                self.hud_line(g, s, 0, &m);
            }
        }
        if g.automapactive {
            let t = g.hu.maptitle.clone();
            let y = 167 - self.font_height;
            self.hud_line(g, s, y, &t);
        }
    }

    // ---------- automap (§3) ----------

    fn am_line(&mut self, g: &Game, s: &mut Screen, a: (Fixed, Fixed), b: (Fixed, Fixed), color: u8) {
        let am = &g.am;
        let (left, right) = (am.m_x, am.m_x.wrapping_add(am.m_w));
        let (bottom, top) = (am.m_y, am.m_y.wrapping_add(am.m_h));
        if (a.1 > top && b.1 > top) || (a.1 < bottom && b.1 < bottom) || (a.0 < left && b.0 < left) || (a.0 > right && b.0 > right) {
            return;
        }
        let cx = |x: Fixed| g.am_mtof(x.wrapping_sub(am.m_x));
        let cy = |y: Fixed| 168 - g.am_mtof(y.wrapping_sub(am.m_y));
        let mut p1 = (cx(a.0), cy(a.1));
        let mut p2 = (cx(b.0), cy(b.1));
        let code = |p: (i32, i32)| -> i32 {
            let mut c = 0;
            if p.1 < 0 {
                c |= 8;
            } else if p.1 >= 168 {
                c |= 4;
            }
            if p.0 < 0 {
                c |= 1;
            } else if p.0 >= 320 {
                c |= 2;
            }
            c
        };
        let mut o1 = code(p1);
        let mut o2 = code(p2);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let out = if o1 != 0 { o1 } else { o2 };
            let (dx, dy) = (p2.0 - p1.0, p1.1 - p2.1);
            let t = if out & 8 != 0 {
                (p1.0 + if dy != 0 { (p2.0 - p1.0) * p1.1 / dy } else { 0 }, 0)
            } else if out & 4 != 0 {
                (p1.0 + if dy != 0 { (p2.0 - p1.0) * (p1.1 - 168) / dy } else { 0 }, 167)
            } else if out & 2 != 0 {
                (319, p1.1 + if dx != 0 { (p2.1 - p1.1) * (319 - p1.0) / dx } else { 0 })
            } else {
                (0, p1.1 + if dx != 0 { (p2.1 - p1.1) * (-p1.0) / dx } else { 0 })
            };
            if out == o1 {
                p1 = t;
                o1 = code(p1);
            } else {
                p2 = t;
                o2 = code(p2);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        // Bresenham as in §3.7
        let (mut x, mut y) = p1;
        let dx = p2.0 - p1.0;
        let ax = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = p2.1 - p1.1;
        let ay = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let mut put = |x: i32, y: i32| {
            if (0..320).contains(&x) && (0..168).contains(&y) {
                s.pixels[y as usize * W + x as usize] = color;
            }
        };
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                put(x, y);
                if x == p2.0 {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax;
                }
                x += sx;
                d += ay;
            }
        } else {
            let mut d = ax - ay / 2;
            loop {
                put(x, y);
                if y == p2.1 {
                    return;
                }
                if d >= 0 {
                    x += sx;
                    d -= ay;
                }
                y += sy;
                d += ax;
            }
        }
    }

    fn am_shape(&mut self, g: &Game, s: &mut Screen, shape: &[((i32, i32), (i32, i32))], angle: Angle, x: Fixed, y: Fixed, color: u8) {
        let rot = |p: (i32, i32)| -> (Fixed, Fixed) {
            let (mut px, mut py) = p;
            if angle != 0 {
                let a = (angle >> 19) as usize;
                let (c, sn) = (finecosine(a), finesine(a));
                let nx = fixed_mul(px, c).wrapping_sub(fixed_mul(py, sn));
                let ny = fixed_mul(px, sn).wrapping_add(fixed_mul(py, c));
                px = nx;
                py = ny;
            }
            (px.wrapping_add(x), py.wrapping_add(y))
        };
        for &(a, b) in shape {
            self.am_line(g, s, rot(a), rot(b), color);
        }
    }

    fn draw_automap(&mut self, g: &Game, s: &mut Screen) {
        s.pixels[..W * 168].fill(0);
        let am = &g.am;
        if am.grid {
            let org_x = g.level.bmaporgx;
            let org_y = g.level.bmaporgy;
            let bs = 128 << 16;
            let mut start = am.m_x;
            let r = start.wrapping_sub(org_x) % bs;
            if r != 0 {
                start = start.wrapping_add(bs - r);
            }
            let end = am.m_x.wrapping_add(am.m_w);
            let mut x = start;
            while x < end {
                self.am_line(g, s, (x, am.m_y), (x, am.m_y.wrapping_add(am.m_h)), 104);
                x = x.wrapping_add(bs);
            }
            let mut start = am.m_y;
            let r = start.wrapping_sub(org_y) % bs;
            if r != 0 {
                start = start.wrapping_add(bs - r);
            }
            let end = am.m_y.wrapping_add(am.m_h);
            let mut y = start;
            while y < end {
                self.am_line(g, s, (am.m_x, y), (am.m_x.wrapping_add(am.m_w), y), 104);
                y = y.wrapping_add(bs);
            }
        }
        let cheating = g.am.cheating;
        let allmap = g.players[g.consoleplayer].powers[PW_ALLMAP] != 0;
        for li in 0..g.level.lines.len() {
            let l = &g.level.lines[li];
            let mapped = l.flags & ML_MAPPED != 0;
            let color = if cheating == 0 && l.flags & ML_DONTDRAW != 0 {
                None
            } else if cheating == 0 && !mapped && !allmap {
                None
            } else if cheating == 0 && !mapped {
                Some(99)
            } else if l.backsector.is_none() {
                Some(176)
            } else {
                let fs = &g.level.sectors[l.frontsector.unwrap_or(0)];
                let bs = &g.level.sectors[l.backsector.unwrap()];
                if l.special == 39 {
                    Some(184)
                } else if l.flags & ML_SECRET != 0 {
                    Some(176)
                } else if fs.floorheight != bs.floorheight {
                    Some(64)
                } else if fs.ceilingheight != bs.ceilingheight {
                    Some(231)
                } else if cheating != 0 {
                    Some(96)
                } else {
                    None
                }
            };
            if let Some(c) = color {
                let v1 = g.level.vertexes[l.v1];
                let v2 = g.level.vertexes[l.v2];
                self.am_line(g, s, (v1.x, v1.y), (v2.x, v2.y), c);
            }
        }
        // players
        const ARROW: [((i32, i32), (i32, i32)); 7] = [
            ((-1048576, 0), (1198372, 0)),
            ((1198372, 0), (599186, 299593)),
            ((1198372, 0), (599186, -299593)),
            ((-1048576, 0), (-1348168, 299593)),
            ((-1048576, 0), (-1348168, -299593)),
            ((-748983, 0), (-1048576, 299593)),
            ((-748983, 0), (-1048576, -299593)),
        ];
        const CHEAT_ARROW: [((i32, i32), (i32, i32)); 16] = [
            ((-1048576, 0), (1198372, 0)),
            ((1198372, 0), (599186, 199728)),
            ((1198372, 0), (599186, -199728)),
            ((-1048576, 0), (-1348168, 199728)),
            ((-1048576, 0), (-1348168, -199728)),
            ((-748983, 0), (-1048576, 199728)),
            ((-748983, 0), (-1048576, -199728)),
            ((-599186, 0), (-599186, -199728)),
            ((-599186, -199728), (-399458, -199728)),
            ((-399458, -199728), (-399458, 299593)),
            ((-199728, 0), (-199728, -199728)),
            ((-199728, -199728), (0, -199728)),
            ((0, -199728), (0, 299593)),
            ((199728, 299593), (199728, -171196)),
            ((199728, -171196), (237177, -208645)),
            ((237177, -208645), (319565, -171196)),
        ];
        const THING: [((i32, i32), (i32, i32)); 3] =
            [((-524288, -734000), (1048576, 0)), ((1048576, 0), (-524288, 734000)), ((-524288, 734000), (-524288, -734000))];
        let own_only = !g.netgame || (g.deathmatch != 0 && !g.singledemo);
        if own_only {
            let mo = g.players[g.consoleplayer].mo;
            if mo != NOMOBJ {
                let m = &g.mobjs[mo as usize];
                let (a, x, y) = (m.angle, m.x, m.y);
                if cheating != 0 {
                    self.am_shape(g, s, &CHEAT_ARROW, a, x, y, 209);
                } else {
                    self.am_shape(g, s, &ARROW, a, x, y, 209);
                }
            }
        } else {
            let colors = [112u8, 96, 64, 176];
            for i in 0..4 {
                if !g.playeringame[i] || g.players[i].mo == NOMOBJ {
                    continue;
                }
                let p = &g.players[i];
                let c = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { colors[i] };
                let m = &g.mobjs[p.mo as usize];
                let (a, x, y) = (m.angle, m.x, m.y);
                self.am_shape(g, s, &ARROW, a, x, y, c);
            }
        }
        if cheating == 2 {
            for sec in 0..g.level.sectors.len() {
                let mut t = g.level.sectors[sec].thinglist;
                while t != NOMOBJ {
                    let m = &g.mobjs[t as usize];
                    let (a, x, y, n) = (m.angle, m.x, m.y, m.snext);
                    self.am_shape(g, s, &THING, a, x, y, 112);
                    t = n;
                }
            }
        }
        s.pixels[84 * W + 160] = 96;
        for i in 0..10 {
            if g.am.markpoints_used[i] {
                let (mx, my) = g.am.marks[i];
                let fx = g.am_mtof(mx.wrapping_sub(g.am.m_x));
                let fy = 168 - g.am_mtof(my.wrapping_sub(g.am.m_y));
                if (0..=315).contains(&fx) && (0..=162).contains(&fy) {
                    self.patch(g, s, fx, fy, &format!("AMMNUM{}", i));
                }
            }
        }
    }

    // ---------- menus (§4) ----------

    fn draw_menu(&mut self, g: &Game, s: &mut Screen) {
        if let Some(digits) = &g.menu.seed_prompt {
            let t = format!("RUN SEED\n\n{}_\n\nENTER STARTS THE RUN", digits);
            self.draw_centered_lines(g, s, &t);
            return;
        }
        if let Some((msg, _)) = &g.menu.message {
            let m = msg.clone();
            self.draw_centered_lines(g, s, &m);
            return;
        }
        if !g.menu.active {
            return;
        }
        let cur = g.menu.current;
        let (mx, my) = g.menu_pos(cur);
        match cur {
            MenuId::Main => self.patch(g, s, 94, 2, "M_DOOM"),
            MenuId::Episode => self.patch(g, s, 54, 38, "M_EPISOD"),
            MenuId::Skill => {
                self.patch(g, s, 96, 14, "M_NEWG");
                self.patch(g, s, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                self.patch(g, s, 108, 15, "M_OPTTTL");
                self.patch(g, s, 180, 53, if g.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                self.patch(g, s, 235, 69, if g.detail_low { "M_GDLOW" } else { "M_GDHIGH" });
            }
            MenuId::Sound => self.patch(g, s, 60, 38, "M_SVOL"),
            MenuId::Read1 => {
                let name = if g.commercial() {
                    "HELP"
                } else if g.version >= 8 {
                    "HELP1"
                } else {
                    "HELP2"
                };
                self.patch(g, s, 0, 0, name);
            }
            MenuId::Read2 => self.patch(g, s, 0, 0, "HELP1"),
        }
        let items = g.menu_items(cur);
        for (i, it) in items.iter().enumerate() {
            let y = my + 16 * i as i32;
            if !it.patch.is_empty() {
                self.patch_opt(g, s, mx, y, it.patch);
            }
            if let Kind::Slider(n) = it.kind {
                let v = g.slider_value(cur, i);
                let sy = y + 16;
                self.patch(g, s, mx, sy, "M_THERML");
                for k in 0..n {
                    self.patch(g, s, mx + 8 + 8 * k, sy, "M_THERMM");
                }
                self.patch(g, s, mx + 8 + 8 * n, sy, "M_THERMR");
                self.patch(g, s, mx + 8 + 8 * v, sy, "M_THERMO");
            }
        }
        let skull = if g.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        let item = g.menu.item_on[cur as usize] as i32;
        self.patch(g, s, mx - 32, my - 5 + item * 16, skull);
    }

    fn draw_centered_lines(&mut self, g: &Game, s: &mut Screen, t: &str) {
        let lines: Vec<&str> = t.split('\n').collect();
        let fh = self.font_height;
        let mut y = 100 - (lines.len() as i32 * fh) / 2;
        for l in lines {
            let w = self.text_width(g, l);
            self.write_text(g, s, 160 - w / 2, y, l, 12);
            y += fh;
        }
    }

    // ---------- intermission (§5) ----------

    fn wi_name(g: &Game, map0: i32) -> String {
        if g.commercial() {
            format!("CWILV{:02}", map0)
        } else {
            format!("WILV{}{}", g.wi.wminfo.epsd, map0)
        }
    }

    fn wi_finished(&mut self, g: &Game, s: &mut Screen) {
        let last = g.wi.wminfo.last;
        if g.commercial() && last == 32 {
            let w = self.width_of(g, "WIF");
            self.patch(g, s, (320 - w) / 2, 2, "WIF");
            return;
        }
        if g.commercial() && last > 32 {
            crate::fatal("WI_drawLF: bad map");
        }
        let n = Self::wi_name(g, last);
        let w = self.width_of(g, &n);
        let h = self.height_of(g, &n);
        self.patch(g, s, (320 - w) / 2, 2, &n);
        let w2 = self.width_of(g, "WIF");
        self.patch(g, s, (320 - w2) / 2, 2 + 5 * h / 4, "WIF");
    }

    fn wi_entering(&mut self, g: &Game, s: &mut Screen) {
        let next = g.wi.wminfo.next;
        if g.commercial() && next == 30 {
            return;
        }
        let w = self.width_of(g, "WIENTER");
        self.patch(g, s, (320 - w) / 2, 2, "WIENTER");
        let n = Self::wi_name(g, next);
        let w = self.width_of(g, &n);
        let h = self.height_of(g, &n);
        self.patch(g, s, (320 - w) / 2, 2 + 5 * h / 4, &n);
    }

    fn wi_num(&mut self, g: &Game, s: &mut Screen, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = self.width_of(g, "WINUM0");
        let mut digits = digits;
        let mut n = n;
        if digits < 0 {
            if n == 0 {
                digits = 1;
            } else {
                digits = 0;
                let mut t = n.abs();
                while t != 0 {
                    t /= 10;
                    digits += 1;
                }
            }
        }
        let neg = n < 0;
        if neg {
            n = -n;
        }
        if n == 1994 {
            return 0;
        }
        let mut x = x;
        while digits > 0 {
            x -= fw;
            self.patch(g, s, x, y, &format!("WINUM{}", n % 10));
            n /= 10;
            digits -= 1;
        }
        if neg {
            x -= 8;
            self.patch_opt(g, s, x, y, "WIMINUS");
        }
        x
    }

    fn wi_percent(&mut self, g: &Game, s: &mut Screen, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        self.patch(g, s, x, y, "WIPCNT");
        self.wi_num(g, s, x, y, p, -1);
    }

    fn wi_time(&mut self, g: &Game, s: &mut Screen, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 3599 {
            let cw = self.width_of(g, "WICOLON");
            let mut x = x;
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_num(g, s, x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    self.patch(g, s, x, y, "WICOLON");
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let w = self.width_of(g, "WISUCKS");
            self.patch(g, s, x - w, y, "WISUCKS");
        }
    }

    fn draw_intermission(&mut self, g: &Game, s: &mut Screen) {
        let epsd = g.wi.wminfo.epsd;
        let bg = if g.commercial() || epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", epsd) };
        self.patch(g, s, 0, 0, &bg);
        if !g.commercial() && epsd <= 2 {
            let defs = crate::game::wi::anim_defs(epsd);
            for (i, a) in g.wi.anims.iter().enumerate() {
                if a.ctr >= 0 && a.visible {
                    let (pic, (x, y)) = if epsd == 1 && i == 8 { (a.ctr, (128, 136)) } else { (a.ctr, defs[i].2) };
                    let anim_no = if epsd == 1 && i == 8 { 4 } else { i };
                    let name = format!("WIA{}{:02}{:02}", epsd, anim_no, pic);
                    self.patch(g, s, x, y, &name);
                }
            }
        }
        match g.wi.state {
            WiState::Stats => {
                if g.deathmatch != 0 {
                    self.draw_dm_stats(g, s);
                } else if g.netgame {
                    self.draw_net_stats(g, s);
                } else {
                    self.draw_sp_stats(g, s);
                }
            }
            WiState::ShowNext | WiState::NoState => {
                if !g.commercial() && epsd <= 2 {
                    const LNODES: [[(i32, i32); 9]; 3] = [
                        [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
                        [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
                        [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
                    ];
                    let last = if g.wi.wminfo.last == 8 { g.wi.wminfo.next - 1 } else { g.wi.wminfo.last };
                    for i in 0..=last {
                        self.wi_node(g, s, LNODES[epsd as usize][i as usize], &["WISPLAT"]);
                    }
                    if g.wi.wminfo.didsecret {
                        self.wi_node(g, s, LNODES[epsd as usize][8], &["WISPLAT"]);
                    }
                    if g.wi.snl_pointeron || g.wi.state == WiState::NoState {
                        let n = g.wi.wminfo.next;
                        if (0..9).contains(&n) {
                            self.wi_node(g, s, LNODES[epsd as usize][n as usize], &["WIURH0", "WIURH1"]);
                        }
                    }
                }
                self.wi_entering(g, s);
            }
        }
    }

    fn wi_node(&mut self, g: &Game, s: &mut Screen, (x, y): (i32, i32), names: &[&str]) {
        for n in names {
            let l = self.need(g, n);
            let (w, h, lo, to) = Self::patch_size(g, l);
            let left = x - lo;
            let top = y - to;
            if left >= 0 && left + w < 320 && top >= 0 && top + h < 200 {
                Self::draw_patch_raw(g, &mut s.pixels, x, y, l, false);
                return;
            }
        }
    }

    fn draw_sp_stats(&mut self, g: &Game, s: &mut Screen) {
        let h = 3 * self.height_of(g, "WINUM0") / 2;
        self.wi_finished(g, s);
        self.patch(g, s, 50, 50, "WIOSTK");
        self.wi_percent(g, s, 270, 50, g.wi.cnt_kills[0]);
        self.patch(g, s, 50, 50 + h, "WIOSTI");
        self.wi_percent(g, s, 270, 50 + h, g.wi.cnt_items[0]);
        self.patch(g, s, 50, 50 + 2 * h, "WISCRT2");
        self.wi_percent(g, s, 270, 50 + 2 * h, g.wi.cnt_secret[0]);
        self.patch(g, s, 16, 168, "WITIME");
        self.wi_time(g, s, 144, 168, g.wi.cnt_time);
        if g.wi.wminfo.epsd < 3 {
            self.patch(g, s, 176, 168, "WIPAR");
            self.wi_time(g, s, 304, 168, g.wi.cnt_par);
        }
    }

    fn draw_net_stats(&mut self, g: &Game, s: &mut Screen) {
        let star = self.width_of(g, "STFST01");
        let dofrags = g.wi.dofrags;
        let l = 32 + star / 2 + if dofrags { 0 } else { 32 };
        self.wi_finished(g, s);
        let objs = if self.lump(g, "WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        for (name, x) in [("WIOSTK", l + 64), (objs, l + 128), ("WIOSTS", l + 192)] {
            let w = self.width_of(g, name);
            self.patch(g, s, x - w, 50, name);
        }
        if dofrags {
            let w = self.width_of(g, "WIFRGS");
            self.patch(g, s, l + 256 - w, 50, "WIFRGS");
        }
        let pw = self.width_of(g, "WIPCNT");
        let mut y = 50 + self.height_of(g, "WIOSTK");
        for i in 0..4 {
            if !g.playeringame[i] {
                continue;
            }
            let pn = format!("STPB{}", i);
            let w = self.width_of(g, &pn);
            self.patch(g, s, l - w, y, &pn);
            if i == g.consoleplayer {
                self.patch(g, s, l - w, y, "STFST01");
            }
            self.wi_percent(g, s, l + 64 - pw, y + 10, g.wi.cnt_kills[i]);
            self.wi_percent(g, s, l + 128 - pw, y + 10, g.wi.cnt_items[i]);
            self.wi_percent(g, s, l + 192 - pw, y + 10, g.wi.cnt_secret[i]);
            if dofrags {
                self.wi_num(g, s, l + 256, y + 10, g.wi.cnt_frags[i], -1);
            }
            y += 33;
        }
    }

    fn draw_dm_stats(&mut self, g: &Game, s: &mut Screen) {
        self.wi_finished(g, s);
        let w = self.width_of(g, "WIMSTT");
        self.patch(g, s, 269 - w / 2, 45, "WIMSTT");
        self.patch(g, s, 10, 100, "WIKILRS");
        self.patch(g, s, 5, 50, "WIVCTMS");
        let fw = self.width_of(g, "WINUM0");
        for i in 0..4 {
            if !g.playeringame[i] {
                continue;
            }
            let x = 82 + 40 * i as i32;
            let y = 68 + 33 * i as i32;
            let pn = format!("STPB{}", i);
            let w = self.width_of(g, &pn);
            self.patch(g, s, x - w / 2, 35, &pn);
            self.patch(g, s, 42 - w / 2, y, &pn);
            if i == g.consoleplayer {
                self.patch(g, s, x - w / 2, 35, "STFDEAD0");
                self.patch(g, s, 42 - w / 2, y, "STFST01");
            }
        }
        for i in 0..4 {
            if !g.playeringame[i] {
                continue;
            }
            let y = 68 + 33 * i as i32;
            for j in 0..4 {
                if g.playeringame[j] {
                    let x = 82 + 40 * j as i32;
                    self.wi_num(g, s, x + fw, y + 10, g.wi.dm_frags[i][j], 2);
                }
            }
            self.wi_num(g, s, 269 + fw, y + 10, g.wi.dm_totals[i], 2);
        }
    }

    // ---------- finale (§6) ----------

    fn draw_finale(&mut self, g: &Game, s: &mut Screen) {
        match g.fin.stage {
            FinaleStage::Text => {
                let flat = g.fin.flat.clone();
                self.tile_flat(g, &mut s.pixels, &flat, 200);
                let n = ((g.fin.count - 10) / 3).max(0) as usize;
                let t: String = g.fin.text.chars().take(n).collect();
                self.write_text(g, s, 10, 10, &t, 11);
            }
            FinaleStage::ArtScreen => match g.gameepisode {
                1 => self.patch(g, s, 0, 0, if g.version >= 8 { "CREDIT" } else { "HELP2" }),
                2 => self.patch(g, s, 0, 0, "VICTORY2"),
                3 => self.draw_bunny(g, s),
                4 => self.patch(g, s, 0, 0, "ENDPIC"),
                _ => {}
            },
            FinaleStage::Cast => {
                let bg = if self.lump(g, "BOSSBACK").is_some() { "BOSSBACK" } else { "BOSSBACK" };
                self.patch(g, s, 0, 0, bg);
                let (key, _) = crate::game::finale::CAST_ORDER[g.fin.castnum];
                let name = g.text(key);
                let w = self.text_width(g, &name);
                self.write_text(g, s, 160 - w / 2, 180, &name, 11);
                let st = g.defs.states[g.fin.caststate as usize];
                let spr = st.sprite as usize;
                let fr = (st.frame & 0x7fff) as usize;
                if let Some(f) = self.r.data.sprites.get(spr).and_then(|v| v.get(fr)).copied() {
                    let (lump, flip) = (f.lump[0], f.flip[0]);
                    let wl = self.r.data.sprite_lumps[lump as usize].1;
                    Self::draw_patch_raw(g, &mut s.pixels, 160, 170, wl, flip);
                }
            }
        }
    }

    fn draw_bunny(&mut self, g: &Game, s: &mut Screen) {
        let p1 = self.need(g, "PFUB1");
        let p2 = self.need(g, "PFUB2");
        let mut scrolled = 320 - (g.fin.count - 230) / 2;
        scrolled = scrolled.clamp(0, 320);
        for x in 0..320 {
            let (l, col) = if x + scrolled < 320 { (p2, x + scrolled) } else { (p1, x + scrolled - 320) };
            Self::draw_patch_column(g, s, x, l, col);
        }
        if g.fin.count < 1130 {
            return;
        }
        if g.fin.count < 1180 {
            self.patch(g, s, 108, 68, "END0");
            self.last_bunny = 0;
            return;
        }
        let stage = ((g.fin.count - 1180) / 5).min(6);
        if stage > self.last_bunny {
            g_sound_pistol(g);
            self.last_bunny = stage;
        }
        self.patch(g, s, 108, 68, &format!("END{}", stage));
    }

    fn draw_patch_column(g: &Game, s: &mut Screen, x: i32, l: usize, col: i32) {
        let d = g.wad.lump(l);
        let o = 8 + 4 * col as usize;
        if o + 4 > d.len() {
            return;
        }
        let mut p = u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize;
        while p < d.len() && d[p] != 0xff {
            let top = d[p] as usize;
            let len = d.get(p + 1).copied().unwrap_or(0) as usize;
            for k in 0..len {
                let y = top + k;
                if y < H {
                    if let Some(&px) = d.get(p + 3 + k) {
                        s.pixels[y * W + x as usize] = px;
                    }
                }
            }
            p += len + 4;
        }
    }

    // ---------- summary (variant §6.2) ----------

    fn draw_summary(&mut self, g: &Game, s: &mut Screen) {
        let flat = if g.commercial() { "RROCK14" } else { "FLOOR4_8" };
        self.tile_flat(g, &mut s.pixels, flat, 200);
        let title = if g.run.complete { "run complete" } else { "run over" };
        self.centered(g, s, 20, title);
        for (y, l, v) in g.summary_lines() {
            self.write_text(g, s, 64, y, &l, 12);
            let w = self.text_width(g, &v);
            self.write_text(g, s, 256 - w, y, &v, 12);
        }
        if g.run.cheated {
            self.centered(g, s, 140, "cheats used");
        }
        if g.run.summary_clock > 70 {
            self.centered(g, s, 172, "press fire for the next run");
            let t = format!("next seed {}", crate::game::variant::next_seed(g.run.seed));
            self.centered(g, s, 184, &t);
        }
    }

    fn centered(&mut self, g: &Game, s: &mut Screen, y: i32, t: &str) {
        let w = self.text_width(g, t);
        self.write_text(g, s, 160 - w / 2, y, t, 12);
    }
}

/// The pistol sound of the bunny scroll comes from the drawing (chapter 10 §6.2); it is queued in the game.
fn g_sound_pistol(g: &Game) {
    g.pending_draw_sounds.set(g.pending_draw_sounds.get() + 1);
}

pub fn statline(g: &Game, tic: i32) {
    let p = &g.players[g.consoleplayer];
    let (x, y, z) = if p.mo != crate::level::NOMOBJ {
        let m = &g.mobjs[p.mo as usize];
        (m.x >> 16, m.y >> 16, m.z >> 16)
    } else {
        (0, 0, 0)
    };
    let map = if g.commercial() { format!("MAP{:02}", g.gamemap) } else { format!("E{}M{}", g.gameepisode, g.gamemap) };
    println!(
        "tic {} state {:?} map {} lt {} hp {} pos ({},{},{}) k {}/{} i {}/{} s {}/{} w {} ps {} am {} rnd {} seed {}",
        tic, g.gamestate, map, g.leveltime, p.health, x, y, z, p.killcount, g.totalkills, p.itemcount, g.totalitems, p.secretcount,
        g.totalsecret, p.readyweapon, p.psprites[0].state, p.ammo[0], g.prndindex, g.run.seed
    );
    if g.netgame {
        let v: Vec<String> = (0..4).filter(|&i| g.playeringame[i]).map(|i| format!("p{} {:?} {}", i, g.players[i].playerstate, g.players[i].health)).collect();
        println!("  net {}", v.join(" | "));
    }
}
