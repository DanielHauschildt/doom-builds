//! D_Display (spec/09 13-15, spec/10): composes one frame in `Game::v.screen`.
use crate::game::Game;
use crate::render::Render;
use crate::types::*;
use crate::video::{draw_patch, H, W};

pub struct Display {
    pub render: Render,
    /// screen 1: the view border
    back: Vec<u8>,
    oldgamestate: Option<GState>,
    borderdrawcount: i32,
    viewactive: bool,
    menuactive: bool,
    fullscreen: bool,
    helpscreen: bool,
    message_on: bool,
}

/// A melt in progress; only the window shows the intermediate steps.
pub struct Wipe {
    start: Vec<u8>,
    end: Vec<u8>,
    y: [i32; 320],
}

impl Wipe {
    /// wipe_doMelt: one step into `out`, true when finished
    pub fn step(&mut self, out: &mut [u8]) -> bool {
        let mut done = true;
        let w = W as usize;
        for i in 0..160 {
            if self.y[i] < 0 {
                self.y[i] += 1;
                done = false;
            } else if self.y[i] < H {
                let dy = if self.y[i] < 16 { self.y[i] + 1 } else { 8 };
                self.y[i] = (self.y[i] + dy).min(H);
                done = false;
            }
            let y = self.y[i].max(0) as usize;
            for r in 0..H as usize {
                let (src, sr) = if r < y { (&self.end, r) } else { (&self.start, r - y) };
                out[r * w + 2 * i..r * w + 2 * i + 2].copy_from_slice(&src[sr * w + 2 * i..sr * w + 2 * i + 2]);
            }
        }
        done
    }
}

impl Display {
    pub fn new(g: &mut Game) -> Display {
        for t in 0..g.gfx.textures.len() {
            g.gfx.ensure_composite(&g.wad, t);
        }
        Display {
            render: Render::new(),
            back: vec![0; (W * H) as usize],
            oldgamestate: None,
            borderdrawcount: 0,
            viewactive: false,
            menuactive: false,
            fullscreen: false,
            helpscreen: false,
            message_on: false,
        }
    }

    /// Draws the frame. Returns the melt when the game state changed.
    pub fn display(&mut self, g: &mut Game) -> Option<Wipe> {
        if self.render.setsizeneeded || g.menu.setsize {
            g.menu.setsize = false;
            g.menu.fillback = true;
            self.render.execute_set_view_size(g.menu.screenblocks, g.menu.detail);
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        let level = g.gamestate == GState::Level;
        let start = (Some(g.gamestate) != g.wipegamestate).then(|| g.v.screen.clone());
        match g.gamestate {
            GState::Level => {
                self.hu_erase(g);
                if g.am.active {
                    g.am_drawer();
                }
                let full = self.render.viewheight == 200;
                let refresh = start.is_some() || (!full && self.fullscreen) || (self.helpscreen && !g.menu.helpscreen);
                g.st_drawer(full, refresh);
                self.fullscreen = full;
                if !g.am.active {
                    let p = g.displayplayer;
                    self.render.render_player_view(g, p);
                }
                g.hu_drawer();
            }
            GState::Intermission => g.wi_drawer(),
            GState::Finale => g.f_drawer(),
            GState::DemoScreen => {
                let n = g.pagename;
                g.patch(0, 0, n);
            }
        }
        if !level && self.oldgamestate != Some(g.gamestate) {
            g.v.palette = 0;
        }
        if level && (self.oldgamestate != Some(GState::Level) || g.menu.fillback) {
            self.viewactive = false;
            g.menu.fillback = false;
            self.fill_back_screen(g);
        }
        let r = &self.render;
        if level && !g.am.active && r.scaledviewwidth != 320 {
            if g.menu.active || self.menuactive || !self.viewactive {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount > 0 {
                let (top, left) = (r.viewwindowy as usize, r.viewwindowx as usize);
                let (bottom, right) = (top + r.viewheight as usize, left + r.scaledviewwidth as usize);
                for y in 0..168 {
                    let o = y * 320;
                    if y < top || y >= bottom {
                        g.v.screen[o..o + 320].copy_from_slice(&self.back[o..o + 320]);
                    } else {
                        g.v.screen[o..o + left].copy_from_slice(&self.back[o..o + left]);
                        g.v.screen[o + right..o + 320].copy_from_slice(&self.back[o + right..o + 320]);
                    }
                }
                self.borderdrawcount -= 1;
            }
        }
        self.menuactive = g.menu.active;
        self.viewactive = level && !g.am.active;
        self.helpscreen = g.menu.helpscreen;
        self.oldgamestate = Some(g.gamestate);
        g.wipegamestate = Some(g.gamestate);
        if g.paused {
            let y = if g.am.active { 4 } else { r.viewwindowy + 4 };
            g.patch(r.viewwindowx + (r.scaledviewwidth - 68) / 2, y, "M_PAUSE");
        }
        g.m_drawer();
        start.map(|start| {
            let mut y = [0; 320];
            y[0] = -(g.m_random() % 16);
            for i in 1..320 {
                y[i] = (y[i - 1] + g.m_random() % 3 - 1).min(0);
                if y[i] == -16 {
                    y[i] = -15;
                }
            }
            Wipe { start, end: g.v.screen.clone(), y }
        })
    }

    /// HU_Erase: restores the border under the message line
    fn hu_erase(&mut self, g: &mut Game) {
        let r = &self.render;
        if (g.hu.on || self.message_on) && !g.am.active && r.viewwindowx != 0 {
            let (left, right) = (r.viewwindowx as usize, (r.viewwindowx + r.scaledviewwidth) as usize);
            for y in 0..g.pinfo("STCFN033").h as usize + 1 {
                let o = y * 320;
                if (y as i32) < r.viewwindowy || y as i32 >= r.viewwindowy + r.viewheight {
                    g.v.screen[o..o + 320].copy_from_slice(&self.back[o..o + 320]);
                } else {
                    g.v.screen[o..o + left].copy_from_slice(&self.back[o..o + left]);
                    g.v.screen[o + right..o + 320].copy_from_slice(&self.back[o + right..o + 320]);
                }
            }
        }
        self.message_on = g.hu.on;
    }

    /// R_FillBackScreen
    fn fill_back_screen(&mut self, g: &Game) {
        let r = &self.render;
        if r.scaledviewwidth == 320 {
            return;
        }
        let flat = g.wad.get(if g.mode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" });
        for (i, d) in self.back[..320 * 168].iter_mut().enumerate() {
            *d = flat[(i / 320 & 63) * 64 + (i % 320 & 63)];
        }
        let (x0, y0) = (r.viewwindowx, r.viewwindowy);
        let (x1, y1) = (x0 + r.scaledviewwidth, y0 + r.viewheight);
        let mut put = |x, y, n| draw_patch(&mut self.back, g.wad.get(n), x, y, false);
        for x in (x0..x1).step_by(8) {
            put(x, y0 - 8, "BRDR_T");
        }
        for x in (x0..x1).step_by(8) {
            put(x, y1, "BRDR_B");
        }
        for y in (y0..y1).step_by(8) {
            put(x0 - 8, y, "BRDR_L");
        }
        for y in (y0..y1).step_by(8) {
            put(x1, y, "BRDR_R");
        }
        put(x0 - 8, y0 - 8, "BRDR_TL");
        put(x1, y0 - 8, "BRDR_TR");
        put(x0 - 8, y1, "BRDR_BL");
        put(x1, y1, "BRDR_BR");
    }
}
