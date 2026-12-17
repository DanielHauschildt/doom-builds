//! Drawing one picture (chapter 01 §3.5, D_Display) and writing it out.
use super::*;
use crate::render::Renderer;
use crate::video::Video;
use crate::wipe::Wipe;
use std::io::Write;

pub struct Display {
    pub renderer: Renderer,
    pub video: Video,
    pub wipe: Option<Wipe>,
    pub wipe_request: bool,
    pub force_stbar: bool,
    pub border_refresh: i32,
    pub gamma_changed: bool,
    pub playpal: Vec<u8>,
    pub old_phase: Option<Phase>,
    pub fullscreen: bool,
    pub menuactivestate: bool,
    pub inhelpstate: bool,
    pub viewactivestate: bool,
    pub video_out: Option<std::io::BufWriter<std::fs::File>>,
    pub audio_out: Option<crate::sound::AudioOut>,
}

impl Display {
    pub fn new(wad: &Wad, tex: &Textures, info: &Info, opts: &Opts) -> Display {
        let mut renderer = Renderer::new(wad, tex, info);
        renderer.set_commercial(wad.check_num("MAP01").is_some());
        let playpal = wad.lump(wad.get_num("PLAYPAL")).to_vec();
        let video_out = opts.videoout.as_ref().map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap_or_else(|_| crate::fatal("can't write videoout"))));
        let audio_out = opts.audioout.as_ref().map(|p| crate::sound::AudioOut::create(p).unwrap_or_else(|_| crate::fatal("can't write audioout")));
        Display {
            renderer,
            video: Video::new(),
            wipe: None,
            wipe_request: false,
            force_stbar: false,
            border_refresh: 0,
            gamma_changed: false,
            playpal,
            old_phase: None,
            fullscreen: false,
            menuactivestate: false,
            inhelpstate: false,
            viewactivestate: false,
            video_out,
            audio_out,
        }
    }

    /// RGB of palette `pal` with the gamma level, 6-bit precision (low two bits 0).
    pub fn rgb_palette(&self, gamma: i32) -> [u8; 768] {
        let mut out = [0u8; 768];
        let base = self.video.palette.min(13) * 768;
        for i in 0..768 {
            let v = self.playpal[base + i];
            out[i] = crate::data::GAMMA[gamma.clamp(0, 4) as usize][v as usize] & 0xfc;
        }
        out
    }

    pub fn rgb_frame(&self, gamma: i32) -> Vec<u8> {
        let pal = self.rgb_palette(gamma);
        let mut out = Vec::with_capacity(320 * 200 * 3);
        for &p in self.video.screens[0].iter() {
            let i = p as usize * 3;
            out.extend_from_slice(&pal[i..i + 3]);
        }
        out
    }
}

impl Game {
    /// Draws the picture into screens[0]. Returns true if a screen melt has started.
    pub fn display(&mut self) -> bool {
        let phase = self.phase;
        let d = &mut self.disp;
        if d.renderer.apply_view_size() {
            d.border_refresh = 3;
        }
        let wipe = d.wipe_request || d.old_phase != Some(phase);
        d.wipe_request = false;
        if wipe {
            d.wipe = Some(Wipe::start(&d.video.screens[0]));
        }
        let (_vx, _vy, vw, vh) = d.renderer.view_window();
        let in_level = phase == Phase::Level && self.w.gametic != 0;
        let am = self.automap.is_open();
        let in_help = self.menu.in_help_screen();
        if in_level && !am && vw != 320 {
            for (y, h) in ui::hud::border_rows(&self.wad) {
                d.renderer.erase_text_rows(&mut d.video.screens[0], y, h);
            }
        }
        match phase {
            Phase::Level => {
                if in_level {
                    if am {
                        self.automap.drawer(&mut d.video.screens[0], &self.w, &self.wad);
                    }
                    let fs_now = vh == 200;
                    let force = wipe || d.force_stbar || (vh != 200 && d.fullscreen) || (d.inhelpstate && !in_help);
                    d.force_stbar = false;
                    let f = ui::stbar::StFrame {
                        visible: !fs_now || am,
                        fullscreen: fs_now,
                        force_complete: force,
                        in_help,
                        netgame: self.w.netgame,
                        faceback_player: 0,
                    };
                    self.stbar.drawer(&mut d.video, &self.wad, &self.w, &f);
                    d.fullscreen = fs_now;
                }
            }
            Phase::Intermission => self.inter.drawer(&mut d.video.screens[0], &self.wad),
            Phase::Finale => {
                if self.finale.take_melt_request() && d.wipe.is_none() {
                    d.wipe = Some(Wipe::start(&d.video.screens[0]));
                }
                self.finale.drawer(&mut d.video.screens[0], &self.wad, &self.w.info)
            }
            Phase::Title => ui::pages::draw_page(&mut d.video.screens[0], &self.wad, self.pagename),
            Phase::Summary => {
                let s = self.summary();
                ui::summary::draw_summary(&mut self.disp.video.screens[0], &self.wad, &s);
            }
        }
        let d = &mut self.disp;
        if in_level && !am {
            let dp = self.w.displayplayer;
            d.renderer.render_player_view(&self.w, dp, &mut d.video.screens[0]);
            for &l in &d.renderer.seen_lines {
                self.w.level.lines[l].flags |= crate::level::ML_MAPPED;
            }
        }
        if in_level {
            self.hud.drawer(&mut d.video.screens[0], &self.wad, am);
        }
        if phase == Phase::Level {
            if let Some(p) = self.stbar.update_palette(&self.w) {
                d.video.palette = p;
            }
        } else if d.old_phase != Some(phase) || phase != Phase::Level {
            d.video.palette = 0;
        }
        if d.gamma_changed {
            d.gamma_changed = false;
            d.video.palette = 0;
        }
        if phase == Phase::Level && d.old_phase != Some(Phase::Level) {
            d.viewactivestate = false;
        }
        if phase == Phase::Level && !am && vw != 320 {
            if self.menu.is_active() || d.menuactivestate || !d.viewactivestate {
                d.border_refresh = 3;
            }
            if d.border_refresh > 0 {
                d.renderer.draw_view_border(&mut d.video.screens[0]);
                d.border_refresh -= 1;
            }
        }
        d.menuactivestate = self.menu.is_active();
        d.viewactivestate = phase == Phase::Level;
        d.inhelpstate = in_help;
        d.old_phase = Some(phase);
        if self.paused {
            let (vx, vy, vw, _) = d.renderer.view_window();
            ui::pages::draw_pause(&mut d.video.screens[0], &self.wad, vx, vw, vy, am);
        }
        self.menu.drawer(&mut d.video.screens[0], &self.wad, &self.gid, &self.settings);
        if let Some(wp) = d.wipe.as_mut() {
            wp.init_melt(&d.video.screens[0], &mut self.w.rng);
            return true;
        }
        false
    }

    /// One step of a running melt; true when finished.
    pub fn wipe_step(&mut self, ticks: i32) -> bool {
        let d = &mut self.disp;
        let Some(wp) = d.wipe.as_mut() else { return true };
        let done = wp.step(ticks, &mut d.video.screens[0], &mut self.w.rng);
        self.menu.drawer(&mut d.video.screens[0], &self.wad, &self.gid, &self.settings);
        if done {
            d.wipe = None;
        }
        done
    }

    /// Writes the finished picture to -videoout / -framedump / -audioout.
    pub fn output_picture(&mut self, gametic_line: i32) {
        if self.phase != Phase::Level && std::env::var("DOOMRS_ANYPHASE").is_err() {
            return;
        }
        let rgb = self.disp.rgb_frame(0);
        if let Some(v) = self.disp.video_out.as_mut() {
            let _ = v.write_all(&rgb);
        }
        if let Some((t, f)) = self.opts.framedump.clone() {
            if t == gametic_line {
                let mut out = self.disp.video.screens[0].clone();
                out.extend_from_slice(&self.disp.rgb_palette(0));
                let _ = std::fs::write(&f, out);
            }
        }
        if let (Some(a), Some(s)) = (self.disp.audio_out.as_mut(), self.snd.as_mut()) {
            a.push_picture(s);
        }
    }

    pub fn update_sound(&mut self) {
        if let Some(s) = self.snd.as_mut() {
            let l = if self.phase == Phase::Level { self.w.players[self.w.displayplayer].mo } else { None };
            s.update(&self.w, l);
        }
    }

    pub fn shutdown(&mut self) {
        self.finish_recording();
        if let Some(v) = self.disp.video_out.as_mut() {
            let _ = v.flush();
        }
        if let Some(mut a) = self.disp.audio_out.take() {
            let _ = a.finish();
        }
        if let Some(h) = self.hash.as_mut() {
            if let Some(o) = h.out.as_mut() {
                let _ = o.flush();
            }
        }
    }
}
