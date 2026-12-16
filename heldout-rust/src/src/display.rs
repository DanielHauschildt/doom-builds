// D_Display (frame composition), spec ch01 §4.4, ch09 §13-15, ch10 call order
use crate::defs::*;
use crate::game::*;
use crate::hu::*;
use crate::r_main::Renderer;
use crate::st::StGfx;

pub struct Display {
    pub r: Renderer,
    stgfx: StGfx,
    font: HuFont,
    fullscreen: bool,
    oldgamestate: i32,
    borderdrawcount: i32,
    viewactivestate: bool,
    menuactivestate: bool,
    inhelpscreensstate: bool,
    pub inhelpscreens: bool,
    pause_patch: Vec<u8>,
    pub patches: std::collections::HashMap<String, std::rc::Rc<Vec<u8>>>,
    pub wi_serial: u32,
    pub bunny_laststage: i32,
    pub pending_pistol: bool,
}

impl Display {
    pub fn new(g: &Game, blocks: i32, detail: i32) -> Display {
        let pp = { let n = g.wad.check_num("M_PAUSE"); if n < 0 { vec![] } else { g.wad.lump(n as usize).to_vec() } };
        Display {
            r: Renderer::new(g, blocks, detail),
            stgfx: StGfx::load(g),
            font: HuFont::load(g),
            fullscreen: false,
            oldgamestate: -1,
            borderdrawcount: 0,
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreensstate: false,
            inhelpscreens: false,
            pause_patch: pp,
            patches: Default::default(),
            wi_serial: 0,
            bunny_laststage: 0,
            pending_pistol: false,
        }
    }

    fn erase_text_line(&mut self, l: &mut TextLine, automapactive: bool) {
        if !automapactive && self.r.viewwindowx != 0 && l.needsupdate != 0 {
            let lh = self.font.height() + 1;
            let (vwx, vwy, vh, vw) = (self.r.viewwindowx as usize, self.r.viewwindowy, self.r.viewheight, self.r.viewwidth as usize);
            for y in l.y..l.y + lh {
                if !(0..200).contains(&y) { continue; }
                let yoffset = y as usize * 320;
                if y < vwy || y >= vwy + vh {
                    self.r.video_erase(yoffset, 320);
                } else {
                    self.r.video_erase(yoffset, vwx);
                    self.r.video_erase(yoffset + vwx + vw, vwx);
                }
            }
        }
        if l.needsupdate != 0 { l.needsupdate -= 1; }
    }

    fn hu_erase(&mut self, g: &mut Game) {
        let am = g.automapactive;
        // message stext
        if g.hu.msg_laston && !g.hu.message_on { g.hu.msg.needsupdate = 4; }
        let mut l = std::mem::take(&mut g.hu.msg);
        self.erase_text_line(&mut l, am);
        g.hu.msg = l;
        g.hu.msg_laston = g.hu.message_on;
        // chat itext
        if g.hu.chat_laston && !g.hu.chat_on { g.hu.chat.needsupdate = 4; }
        let mut l = std::mem::take(&mut g.hu.chat);
        self.erase_text_line(&mut l, am);
        g.hu.chat = l;
        g.hu.chat_laston = g.hu.chat_on;
        // title
        let mut l = std::mem::take(&mut g.hu.title);
        self.erase_text_line(&mut l, am);
        g.hu.title = l;
    }

    fn hu_drawer(&mut self, g: &Game) {
        let scr = &mut self.r.screens[0];
        if g.hu.message_on { draw_text_line(scr, &self.font, &g.hu.msg, false); }
        if g.hu.chat_on { draw_text_line(scr, &self.font, &g.hu.chat, true); }
        if g.automapactive { draw_text_line(scr, &self.font, &g.hu.title, false); }
    }

    /// D_Display. `g.gametic` must already be incremented past the tic just run.
    pub fn display(&mut self, g: &mut Game) {
        let mut redrawsbar = false;
        if g.mn.setsize_request {
            g.mn.setsize_request = false;
            self.r.set_view_size(g.mn.screenblocks, g.mn.detail_level);
        }
        if self.r.setsizeneeded {
            self.r.execute_set_view_size();
            self.oldgamestate = -1;
            self.borderdrawcount = 3;
        }
        let gs = g.gamestate as i32;
        let wipe = gs != g.wipegamestate;
        let level = g.gamestate == GameState::Level;
        if level && g.gametic != 0 { self.hu_erase(g); }
        match g.gamestate {
            GameState::Level => {
                if g.gametic != 0 {
                    if g.automapactive {
                        let marks: Vec<Vec<u8>> = (0..10).map(|i| self.patch(g, &format!("AMMNUM{}", i)).to_vec()).collect();
                        crate::am::am_drawer(g, &mut self.r.screens[0], &marks);
                    }
                    if wipe || (self.r.viewheight != 200 && self.fullscreen) { redrawsbar = true; }
                    if self.inhelpscreensstate && !self.inhelpscreens { redrawsbar = true; }
                    let (s0, rest) = self.r.screens.split_at_mut(1);
                    let fs = self.r.viewheight == 200;
                    g.st_drawer(&self.stgfx, &mut s0[0], &mut rest[3], fs, redrawsbar);
                    self.fullscreen = fs;
                }
            }
            GameState::Intermission => self.wi_drawer(g),
            GameState::Finale => {
                self.f_drawer(g);
                if self.pending_pistol { self.pending_pistol = false; g.start_sound(SoundOrigin::None, crate::info::sfx_pistol); }
            }
            GameState::DemoScreen => self.page_drawer(g),
        }
        if level && !g.automapactive && g.gametic != 0 {
            let dp = g.displayplayer;
            if g.players[dp].mo.is_some() {
                self.r.render_player_view(g, dp);
                for &l in &self.r.mapped_lines { g.lines[l].flags |= ML_MAPPED; }
                self.r.mapped_lines.clear();
            }
        }
        if level && g.gametic != 0 { self.hu_drawer(g); }
        if gs != self.oldgamestate && !level { g.st.hw_palette = 0; }
        if level && self.oldgamestate != GameState::Level as i32 {
            self.viewactivestate = false;
            self.r.fill_back_screen(g);
        }
        if level && !g.automapactive && self.r.scaledviewwidth != 320 {
            if g.menuactive || self.menuactivestate || !self.viewactivestate { self.borderdrawcount = 3; }
            if self.borderdrawcount != 0 {
                self.r.draw_view_border();
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = g.menuactive;
        self.viewactivestate = g.viewactive;
        self.inhelpscreensstate = self.inhelpscreens;
        self.oldgamestate = gs;
        g.wipegamestate = gs;
        if g.paused && !self.pause_patch.is_empty() {
            let y = if g.automapactive { 4 } else { self.r.viewwindowy + 4 };
            let x = self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2;
            crate::v_video::draw_patch(&mut self.r.screens[0], x, y, &self.pause_patch.clone());
        }
        self.m_drawer(g);
        self.inhelpscreens = g.mn.inhelpscreens;
        if wipe {
            // wipe_initMelt: 320 M_Random calls; the final melt frame equals the new frame
            for _ in 0..320 { g.m_random(); }
        }
    }

    /// RGB palette in effect (gamma 0, & 0xFC)
    pub fn palette_rgb(&self, g: &Game) -> Vec<u8> {
        let n = g.st.hw_palette.max(0) as usize;
        let pal = &g.gfx.playpal;
        let mut out = vec![0u8; 768];
        for i in 0..768 {
            let c = pal.get(n * 768 + i).copied().unwrap_or(0);
            out[i] = crate::info::GAMMATABLE[g.mn.usegamma.clamp(0, 4) as usize][c as usize] & 0xFC;
        }
        out
    }
}

#[allow(non_snake_case)]
#[inline]
fn GAMMATABLE_0(c: u8) -> u8 { crate::info::GAMMATABLE[0][c as usize] }
