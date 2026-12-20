//! The order of drawing one picture (chapter 10 §0.4, chapter 09 §13),
//! the screen melt around it, the palette and pictures as PNG files.
use crate::draw::render::wipe::Wipe;
use crate::draw::render::Renderer;
use crate::draw::ui::{self, stbar::StBarDraw, Font};
use crate::draw::video::{Screen, SCREENHEIGHT, SCREENWIDTH};
use crate::game::tables::GAMMATABLE;
use crate::game::{Game, GameState};

pub struct Display {
    screen: Screen,
    pub renderer: Renderer,
    font: Font,
    st: StBarDraw,
    wipe: Option<Wipe>,
    /// kind of screen of the last picture; None forces a melt
    wipegamestate: Option<GameState>,
    /// None after a change of view size: the level counts as new
    oldgamestate: Option<GameState>,
    /// the last level picture had a view of 200 rows
    fullscreen: bool,
    viewactivestate: bool,
    menuactivestate: bool,
    inhelpscreens: bool,
    inhelpscreensstate: bool,
    borderdrawcount: i32,
    /// palette number shown now
    palette: i32,
}

impl Display {
    pub fn new(g: &Game) -> Display {
        let mut renderer = Renderer::new(g);
        renderer.set_view_size(g.cfg.screenblocks, g.cfg.detaillevel);
        Display {
            screen: Screen::default(),
            renderer,
            font: Font::new(g),
            st: StBarDraw::new(g),
            wipe: None,
            wipegamestate: Some(GameState::DemoScreen),
            oldgamestate: None,
            fullscreen: false,
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreens: false,
            inhelpscreensstate: false,
            borderdrawcount: 0,
            palette: 0,
        }
    }

    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// The palette number shown now (0 to 13).
    pub fn palette_num(&self) -> i32 {
        self.palette
    }

    /// Draws one picture (D_Display). Returns true when a screen melt
    /// begins; the melt is then already set up, and `wipe_step` must be
    /// called until it returns true.
    pub fn draw(&mut self, g: &mut Game) -> bool {
        if g.nodrawers {
            return false;
        }
        // 1. view size
        let mut redrawsbar = false;
        if g.ui.setsizeneeded {
            g.ui.setsizeneeded = false;
            self.renderer.set_view_size(g.cfg.screenblocks, g.cfg.detaillevel);
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        // 2. melt?
        if g.wipe_request || g.ui.wipe_force {
            g.wipe_request = false;
            g.ui.wipe_force = false;
            self.wipegamestate = None;
        }
        let gs = g.gamestate;
        let wipe = Some(gs) != self.wipegamestate;
        let old = if wipe { Some(self.screen.clone()) } else { None };
        let (vx, vy, vw, vh) = self.renderer.view_window();
        let level = gs == GameState::Level;
        let levelpic = level && g.gametic != 0;

        // 3. border behind message and chat
        if levelpic && !g.ui.am.active && vw != SCREENWIDTH as i32 {
            let h = self.font.height + 1;
            self.renderer.restore_border_rows(g, &mut self.screen, 0, h);
            self.renderer.restore_border_rows(g, &mut self.screen, h, h);
        }

        // 4. the screen itself
        match gs {
            GameState::Level => {
                if levelpic {
                    if g.ui.am.active {
                        ui::automap::draw(g, &mut self.screen);
                    }
                    if wipe || (vh != SCREENHEIGHT as i32 && self.fullscreen) {
                        redrawsbar = true;
                    }
                    if self.inhelpscreensstate && !self.inhelpscreens {
                        redrawsbar = true;
                    }
                    g.st_do_palette();
                    self.palette = g.ui.st.shown_palette;
                    ui::stbar::draw(g, &mut self.st, &mut self.screen, vh == SCREENHEIGHT as i32, redrawsbar);
                    self.fullscreen = vh == SCREENHEIGHT as i32;
                }
            }
            GameState::Intermission => ui::wi::draw(g, &self.font, &mut self.screen),
            GameState::Finale => ui::finale::draw(g, &self.font, &mut self.screen),
            GameState::DemoScreen => {
                if !g.pagename.is_empty() {
                    let name = g.pagename.clone();
                    ui::draw_named(g, &mut self.screen, 0, 0, &name);
                }
            }
        }
        if levelpic && !g.ui.am.active {
            self.renderer.render_player_view(g, &mut self.screen);
        }
        if levelpic {
            let (r, t) = if g.ui.am.active { (SCREENWIDTH as i32, 0) } else { (vx + vw, vy) };
            ui::draw_speedrun_hud(g, &self.font, &mut self.screen, r, t);
            ui::hud::draw(g, &self.font, &mut self.screen);
        }

        // 5. palette 0 on a new kind of screen that isn't a level
        if Some(gs) != self.oldgamestate && !level {
            self.palette = 0;
        }

        // 6. view border
        if level && self.oldgamestate != Some(GameState::Level) {
            self.viewactivestate = false;
        }
        if level && !g.ui.am.active && vw != SCREENWIDTH as i32 {
            if g.ui.menu.active || self.menuactivestate || !self.viewactivestate {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount > 0 {
                self.renderer.draw_view_border(g, &mut self.screen);
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = g.ui.menu.active;
        self.viewactivestate = g.viewactive;
        self.inhelpscreensstate = self.inhelpscreens;
        self.oldgamestate = Some(gs);
        self.wipegamestate = Some(gs);

        // 7. pause
        if g.paused {
            let y = if g.ui.am.active { 4 } else { vy + 4 };
            ui::draw_named(g, &mut self.screen, vx + (vw - 68) / 2, y, "M_PAUSE");
        }

        // 8. menu
        self.inhelpscreens = ui::menu::draw(g, &self.font, &mut self.screen);

        if let Some(old) = old {
            let w = Wipe::start(&old, &self.screen, &mut g.rng);
            w.draw(&mut self.screen);
            self.wipe = Some(w);
            return true;
        }
        false
    }

    /// Makes `steps` steps of the melt (at least 1) and draws the menu over
    /// it. Returns true when the melt is over.
    pub fn wipe_step(&mut self, g: &mut Game, steps: i32) -> bool {
        let done = match self.wipe.as_mut() {
            Some(w) => {
                let d = w.step(steps.max(1));
                w.draw(&mut self.screen);
                d
            }
            None => true,
        };
        self.inhelpscreens = ui::menu::draw(g, &self.font, &mut self.screen);
        if done {
            self.wipe = None;
        }
        done
    }

    /// The shown palette through the gamma curve, lowest two bits cleared.
    pub fn palette_rgb(&self, g: &Game) -> [u8; 768] {
        let mut out = [0u8; 768];
        let pal = g.wad.opt("PLAYPAL").unwrap_or(&[]);
        let gamma = &GAMMATABLE[(g.cfg.usegamma.clamp(0, 4)) as usize];
        let base = self.palette as usize * 768;
        for i in 0..768 {
            let c = pal.get(base + i).copied().unwrap_or(0);
            out[i] = gamma[c as usize] & !3;
        }
        out
    }

    /// Writes the picture as a PNG file (RGB, 320 x 200).
    pub fn save_png(&self, g: &Game, path: &str) -> std::io::Result<()> {
        let pal = self.palette_rgb(g);
        let mut raw = Vec::with_capacity(SCREENHEIGHT * (1 + SCREENWIDTH * 3));
        for y in 0..SCREENHEIGHT {
            raw.push(0);
            for x in 0..SCREENWIDTH {
                let c = self.screen.pixels[y * SCREENWIDTH + x] as usize;
                raw.extend_from_slice(&pal[c * 3..c * 3 + 3]);
            }
        }
        std::fs::write(path, encode_png(SCREENWIDTH as u32, SCREENHEIGHT as u32, &raw))
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (n, t) in table.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c = table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &d in data {
        a = (a + d as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut c = Vec::with_capacity(4 + data.len());
    c.extend_from_slice(kind);
    c.extend_from_slice(data);
    out.extend_from_slice(&c);
    out.extend_from_slice(&crc32(&c).to_be_bytes());
}

/// PNG of 8-bit RGB rows that already carry their filter byte, with
/// stored (uncompressed) deflate blocks.
pub fn encode_png(w: u32, h: u32, raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, b) in blocks.iter().enumerate() {
        z.push(if i + 1 == blocks.len() { 1 } else { 0 });
        let len = b.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(b);
    }
    if blocks.is_empty() {
        z.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    z.extend_from_slice(&adler32(raw).to_be_bytes());
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}
