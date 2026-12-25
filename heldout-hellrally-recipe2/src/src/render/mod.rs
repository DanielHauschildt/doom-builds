//! The drawing: everything that turns the game state into a 640x400 picture of palette indices.
//! Nothing here depends on SDL2 or changes the game state.
pub mod hud;
pub mod view;

use crate::assets::Assets;
use crate::game::{Game, GameState};
use crate::ui::Ui;
use crate::wad::Wad;
use hud::Canvas;

pub const SCREENW: usize = 640;
pub const SCREENH: usize = 400;

pub struct Melt {
    pub old: Vec<u8>,
    pub y: Vec<i32>,
}

pub struct Renderer {
    pub fb: Vec<u8>,
    pub view: view::ViewRenderer,
    /// palette shown with the picture (0..13)
    pub palette: usize,
    last_level_tic: i32,
    last_warps: u32,
    last_display: usize,
    pub melt: Option<Melt>,
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer {
            fb: vec![0; SCREENW * SCREENH],
            view: view::ViewRenderer::new(),
            palette: 0,
            last_level_tic: -1,
            last_warps: 0,
            last_display: 0,
            melt: None,
        }
    }

    /// Called after each game tic.
    pub fn tic(&mut self, game: &Game) {
        if game.gamestate == GameState::Level {
            let p = game.displayplayer;
            let warps = game.race.racers.iter().find(|r| r.player == Some(p)).map(|r| r.warps).unwrap_or(0);
            if game.leveltime <= 1 || game.leveltime < self.last_level_tic || warps != self.last_warps || p != self.last_display {
                self.view.snap();
            }
            self.last_warps = warps;
            self.last_display = p;
            self.view.tic(game);
            self.last_level_tic = game.leveltime;
        }
    }

    /// Chapter 10 §1.5.
    fn choose_palette(game: &Game) -> usize {
        let pl = &game.players[game.consoleplayer];
        let mut cnt = pl.damagecount;
        if pl.powers[crate::game::defs::PW_STRENGTH] != 0 {
            let bz = 12 - (pl.powers[crate::game::defs::PW_STRENGTH] >> 6);
            cnt = cnt.max(bz);
        }
        if cnt > 0 {
            return (((cnt + 7) >> 3).min(7) + 1) as usize;
        }
        if pl.bonuscount > 0 {
            return (((pl.bonuscount + 7) >> 3).min(3) + 9) as usize;
        }
        let rs = pl.powers[crate::game::defs::PW_IRONFEET];
        if rs > 128 || rs & 8 != 0 {
            return 13;
        }
        0
    }

    /// Draw the whole picture. `melt_draws` are the 160 strip starts when a melt begins.
    pub fn draw(&mut self, game: &Game, ui: &Ui, assets: &Assets, wad: &Wad, melt_start: Option<Vec<i32>>) {
        if let Some(y) = melt_start {
            self.melt = Some(Melt { old: self.fb.clone(), y });
        }
        for p in self.fb.iter_mut() {
            *p = 0;
        }
        let mut c = Canvas::new(wad, assets);
        self.palette = 0;
        match game.gamestate {
            GameState::Level => {
                if game.gametic > 0 {
                    if game.automapactive {
                        hud::draw_automap(&mut c, game, ui);
                    } else {
                        self.view.draw(game, assets, wad, &mut self.fb);
                        hud::draw_level_texts(&mut c, game);
                    }
                    hud::draw_panel(&mut c, game);
                    hud::draw_messages(&mut c, game, ui);
                }
                self.palette = Self::choose_palette(game);
            }
            GameState::Intermission => hud::draw_results(&mut c, game),
            GameState::Finale => hud::draw_finale(&mut c, game),
            GameState::DemoScreen => hud::draw_page(&mut c, game),
        }
        hud::draw_pause(&mut c, game);
        hud::draw_menu(&mut c, game, ui);
        c.composite(&mut self.fb);
    }

    /// One step of the melt (chapter 10 §7, everything doubled). Returns true when it is over.
    pub fn melt_step(&mut self) -> bool {
        let Some(m) = &mut self.melt else { return true };
        let mut done = true;
        for v in m.y.iter_mut() {
            if *v < 0 {
                *v += 1;
                done = false;
            } else if *v < 200 {
                let dy = if *v < 16 { *v + 1 } else { 8 };
                *v = (*v + dy).min(200);
                done = false;
            }
        }
        done
    }

    /// The picture to show during a melt: new picture above, old one moved down.
    pub fn melt_picture(&self) -> Vec<u8> {
        let Some(m) = &self.melt else { return self.fb.clone() };
        let mut out = self.fb.clone();
        for strip in 0..160 {
            let v = (m.y[strip].max(0) * 2) as usize;
            for x in strip * 4..strip * 4 + 4 {
                for y in v..SCREENH {
                    out[y * SCREENW + x] = m.old[(y - v) * SCREENW + x];
                }
            }
        }
        out
    }

    /// RGB of a picture.
    pub fn rgb_of(&self, fb: &[u8], assets: &Assets, gamma: usize) -> Vec<u8> {
        let pal = &assets.palettes[self.palette.min(13)];
        let g = &crate::data::GAMMATABLE[gamma.min(4)];
        let mut out = Vec::with_capacity(SCREENW * SCREENH * 3);
        for &c in fb {
            let i = c as usize * 3;
            out.push(g[pal[i] as usize]);
            out.push(g[pal[i + 1] as usize]);
            out.push(g[pal[i + 2] as usize]);
        }
        out
    }

    pub fn rgb(&self, assets: &Assets, gamma: usize) -> Vec<u8> {
        self.rgb_of(&self.fb, assets, gamma)
    }
}
