//! Everything drawn besides the 3D view (chapter 10 with kart §7 and §8). No SDL here.
pub mod automap;
pub mod gfx;
pub mod keys;
pub mod menu;

use crate::fixed::Random;
use crate::game::flow::{FinaleStage, sfx_num};
use crate::game::kart::*;
use crate::game::*;
use crate::render::camera::Camera;
use crate::render::view::ViewRenderer;
use crate::render::{Frame, SH, SW};
use gfx::{Gfx, race_time};
use keys::*;

pub struct Settings {
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: bool,
    pub screenblocks: i32,
    pub detail: i32,
    pub gamma: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { sfx_volume: 8, music_volume: 8, show_messages: true, screenblocks: 9, detail: 0, gamma: 0 }
    }
}

pub struct Ui {
    pub cam: Camera,
    pub view: ViewRenderer,
    pub seen: crate::render::seen::SeenPass,
    pub menu: menu::Menu,
    pub automap: automap::Automap,
    pub settings: Settings,
    // messages (§2.2)
    msg_text: Option<String>,
    msg_count: i32,
    msg_protected: bool,
    msg_last: Option<String>,
    pub msg_priority: Option<String>,
    // melt
    melt: Option<Melt>,
    last_kind: Option<u8>,
    pub palette: usize,
    /// sounds the UI wants to play (from nowhere)
    pub sounds: Vec<usize>,
    pub devparm: bool,
    pub quit: bool,
    pub screenshot: bool,
    banner_last: i32,
    pub instant_melt: bool,
}

struct Melt {
    old: Vec<u8>,
    y: [i32; 160],
}

impl Ui {
    pub fn new() -> Ui {
        Ui {
            cam: Camera::default(),
            view: ViewRenderer::new(),
            seen: crate::render::seen::SeenPass::new(),
            menu: menu::Menu::new(),
            automap: automap::Automap::default(),
            settings: Settings::default(),
            msg_text: None,
            msg_count: 0,
            msg_protected: false,
            msg_last: None,
            msg_priority: None,
            melt: None,
            last_kind: Some(3),
            palette: 0,
            sounds: Vec::new(),
            devparm: false,
            quit: false,
            screenshot: false,
            banner_last: i32::MIN,
            instant_melt: false,
        }
    }

    pub fn sound(&mut self, name: &str) {
        let n = sfx_num(name);
        if n != 0 {
            self.sounds.push(n);
        }
    }

    /// §2.2 chapter 01: who gets a report. Returns true if the UI used it.
    pub fn responder(&mut self, g: &mut Game, ev: Event) -> bool {
        if self.menu.responder(g, ev, &mut self.settings, &mut self.sounds, &mut self.quit, &mut self.screenshot, self.devparm) {
            return true;
        }
        if let Some(p) = self.msg_priority.take() {
            self.msg_text = Some(p.clone());
            self.msg_count = 140;
            self.msg_protected = true;
            self.msg_last = Some(p);
        }
        // title loop: a key opens the menu
        if (g.gamestate == GameState::DemoScreen || g.demoplayback) && !g.demo.singledemo && g.gameaction == GameAction::Nothing {
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse { buttons, .. } => buttons != 0,
                _ => false,
            };
            if open {
                self.menu.open_main(&mut self.sounds);
                return true;
            }
            return matches!(ev, Event::KeyDown(_) | Event::Mouse { .. });
        }
        if g.demo.timedemo {
            if let Event::KeyDown(_) = ev {
                self.menu.open_main(&mut self.sounds);
                return true;
            }
        }
        if g.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev {
                if k == ENTER && !self.automap.active {
                    if let Some(m) = self.msg_last.clone() {
                        self.msg_text = Some(m);
                        self.msg_count = 140;
                    }
                    return true;
                }
                if (0..128).contains(&k) {
                    g.cheat_key(k as u8);
                }
            }
            if self.automap.responder(g, ev, &mut self.sounds) {
                return true;
            }
        }
        if g.gamestate == GameState::Finale && g.flow.finale_stage == FinaleStage::Cast {
            if let Event::KeyDown(_) = ev {
                g.cast_key();
                return true;
            }
        }
        false
    }

    /// Once per tic, after the game's tic.
    pub fn tick(&mut self, g: &mut Game) {
        if g.flow.automap_close {
            g.flow.automap_close = false;
            if self.automap.active {
                self.automap.close(g);
            }
        }
        g.automapactive = self.automap.active;
        g.menuactive = self.menu.active();
        if g.gamestate != GameState::Level {
            return;
        }
        self.cam.update(g);
        self.automap.tick(g);
        // messages
        if self.msg_count > 0 {
            self.msg_count -= 1;
            if self.msg_count == 0 {
                self.msg_text = None;
                self.msg_protected = false;
            }
        }
        let p = g.consoleplayer;
        if let Some(m) = g.players[p].message.take() {
            if self.settings.show_messages && !self.msg_protected {
                self.msg_text = Some(m.clone());
                self.msg_count = 140;
                self.msg_last = Some(m);
            } else if self.settings.show_messages {
                // waiting message stays until shown
                g.players[p].message = Some(m);
            } else {
                g.players[p].message = Some(m);
            }
        }
        // banner sounds (kart §7)
        let rc = g.race_clock();
        if rc != self.banner_last {
            if rc == -105 || rc == -70 || rc == -35 {
                self.sound("stnmov");
            } else if rc == 0 {
                self.sound("getpow");
            }
            self.banner_last = rc;
        }
    }

    fn kind(g: &Game) -> u8 {
        match g.gamestate {
            GameState::Level => 0,
            GameState::Intermission => 1,
            GameState::Finale => 2,
            GameState::DemoScreen => 3,
        }
    }

    /// Draws the whole picture. Returns the palette to show.
    pub fn draw(&mut self, g: &mut Game, fr: &mut Frame) -> usize {
        let kind = Self::kind(g);
        let start_melt = self.last_kind != Some(kind) || g.flow.melt_request;
        g.flow.melt_request = false;
        if start_melt && self.melt.is_none() && self.last_kind.is_some() {
            let old = fr.px.clone();
            let mut y = [0i32; 160];
            let rng = &mut g.rng;
            y[0] = -(rng.m_random() % 16);
            for i in 1..160 {
                let r = rng.m_random() % 3 - 1;
                y[i] = (y[i - 1] + r).min(0);
                if y[i] == -16 {
                    y[i] = -15;
                }
            }
            for _ in 0..160 {
                rng.m_random();
            }
            if !self.instant_melt {
                self.melt = Some(Melt { old, y });
            }
        }
        self.last_kind = Some(kind);
        fr.clear();
        let mut palette = 0;
        match g.gamestate {
            GameState::Level => {
                if g.gametic > 0 {
                    palette = self.draw_level(g, fr);
                }
            }
            GameState::Intermission => self.draw_results(g, fr),
            GameState::Finale => self.draw_finale(g, fr),
            GameState::DemoScreen => {
                let mut gx = Gfx { fr, wad: &g.wad };
                let name = g.flow.pagename.clone();
                gx.patch(&name, 0, 0);
            }
        }
        if g.paused {
            let mut gx = Gfx { fr, wad: &g.wad };
            let y = if self.automap.active { 4 } else { 4 };
            gx.patch("M_PAUSE", (320 - 68) / 2, y);
        }
        self.menu.draw(g, &mut Gfx { fr, wad: &g.wad }, &self.settings);
        if let Some(m) = &mut self.melt {
            // one step per picture (real-time steps are done by the platform)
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
            let new = fr.px.clone();
            for (strip, &v) in m.y.iter().enumerate() {
                let v = (v.max(0) * 2) as usize;
                for x in strip * 4..strip * 4 + 4 {
                    for y in 0..SH {
                        fr.px[y * SW + x] = if y < v { new[y * SW + x] } else { m.old[(y - v) * SW + x] };
                    }
                }
            }
            if done {
                self.melt = None;
            }
        }
        palette
    }

    pub fn melting(&self) -> bool {
        self.melt.is_some()
    }

    fn draw_level(&mut self, g: &mut Game, fr: &mut Frame) -> usize {
        if self.automap.active {
            self.automap.draw(g, &mut Gfx { fr, wad: &g.wad });
        } else if self.cam.valid {
            self.view.render(fr, g, &self.cam);
            self.automap.level_check(g);
            // Views §1: the lines that view 0 would draw now, at the view size and detail setting
            if let Some(mo) = g.players[g.consoleplayer].mo {
                let m = &g.mobjs[mo as usize];
                let sb = self.settings.screenblocks;
                let w = if sb >= 10 { 320 } else { (sb * 32) as usize };
                let w = if self.settings.detail == 1 { w / 2 } else { w };
                self.seen.run(&g.level, m.x, m.y, m.angle, w);
                self.automap.mark_seen(&self.seen.lines);
            }
        }
        self.draw_panel(g, fr);
        if !self.automap.active {
            self.draw_banners(g, fr);
        }
        let mut gx = Gfx { fr, wad: &g.wad };
        if let Some(m) = &self.msg_text {
            let m: String = m.chars().take(80).collect();
            gx.text(&m, 0, 0, 1, 0);
        }
        if self.automap.active {
            let h = gx.font_height();
            let title = self.automap.title(g);
            gx.text(&title, 0, 167 - h, 1, 0);
        }
        // palette (§1.5)
        let pl = &g.players[g.consoleplayer];
        let mut red = pl.damagecount;
        if pl.powers[PW_STRENGTH] != 0 {
            red = red.max(12 - (pl.powers[PW_STRENGTH] >> 6));
        }
        if red > 0 {
            ((red + 7) >> 3).min(7) as usize + 1
        } else if pl.bonuscount != 0 {
            ((pl.bonuscount + 7) >> 3).min(3) as usize + 9
        } else if pl.powers[PW_IRONFEET] > 128 || pl.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        }
    }

    /// kart §7: the panel
    fn draw_panel(&mut self, g: &Game, fr: &mut Frame) {
        let mut gx = Gfx { fr, wad: &g.wad };
        let flat = if g.is_commercial() { "GRNROCK" } else { "FLOOR7_2" };
        if let Some(d) = g.wad.get(flat) {
            gx.flat_fill(d, 0, 168, 320, 200);
        }
        let Some(r) = g.kart.racers.iter().position(|r| r.player == Some(g.consoleplayer)) else { return };
        let rc = &g.kart.racers[r];
        let pos = g.position_of(r) as i32;
        let (dw, _) = gx.patch_size("STTNUM0");
        let digits = pos.to_string().len() as i32;
        gx.number_right("STTNUM", pos, 8 + dw * digits, 171, 1);
        let suffix = match pos % 100 {
            11..=13 => "TH",
            _ => match pos % 10 {
                1 => "ST",
                2 => "ND",
                3 => "RD",
                _ => "TH",
            },
        };
        gx.text(suffix, 8 + dw * digits + 1, 171, 1, 0);
        gx.text(&format!("/{}", g.kart.racers.len()), 8, 190, 1, 0);
        let laps = g.course.laps.max(1);
        if rc.finished {
            gx.text("FINISHED", 64, 172, 1, 0);
        } else {
            gx.text(&format!("LAP {}/{}", (rc.laps + 1).min(laps), laps), 64, 172, 1, 0);
        }
        let t = if rc.finished { rc.finish_time } else { g.race_clock() };
        gx.text(&format!("TIME {}", race_time(t)), 64, 181, 1, 0);
        if let Some(b) = rc.best_lap {
            gx.text(&format!("BEST {}", race_time(b)), 64, 190, 1, 0);
        }
        // power box
        let icon = if rc.roll != 0 {
            Some(((g.leveltime / 3) % 6) as usize)
        } else {
            rc.power.map(|p| p.index())
        };
        if let Some(i) = icon {
            let (w, h) = gx.patch_size(POWER_ICONS[i]);
            if let Some(d) = g.wad.get(POWER_ICONS[i]) {
                let p = crate::assets::Patch::new(d);
                let x = 272 + (32 - w) / 2 + p.leftoffset();
                let y = 168 + (32 - h) / 2 + p.topoffset();
                gx.patch_data(d, x, y, 1, false);
            }
        }
        let name = if let Some(p) = rc.power {
            Some(POWER_NAMES[p.index()])
        } else if rc.shield != 0 {
            Some("SHIELD")
        } else if rc.volley != 0 {
            Some("PLASMA")
        } else if rc.burst != 0 {
            Some("BURST")
        } else {
            None
        };
        if let Some(n) = name {
            gx.text_right(n, 268, 181);
        }
    }

    /// kart §7: texts in the level
    fn draw_banners(&mut self, g: &Game, fr: &mut Frame) {
        let mut gx = Gfx { fr, wad: &g.wad };
        let rc_clock = g.race_clock();
        let mut lines: Vec<String> = Vec::new();
        let mut digit = None;
        if (-105..0).contains(&rc_clock) {
            digit = Some(if rc_clock < -70 { 3 } else if rc_clock < -35 { 2 } else { 1 });
        } else if (0..35).contains(&rc_clock) {
            lines.push("GO".into());
        }
        if let Some(r) = g.kart.racers.iter().position(|r| r.player == Some(g.consoleplayer)) {
            let rc = &g.kart.racers[r];
            if rc.finished && g.leveltime - rc.finish_at < 105 {
                let pos = g.position_of(r);
                lines.push("FINISH".into());
                lines.push(format!("{}{}", pos, match pos {
                    1 => "ST",
                    2 => "ND",
                    3 => "RD",
                    _ => "TH",
                }));
            } else if !rc.finished && rc.lap_end_at > 0 && g.leveltime - rc.lap_end_at < 70 {
                if rc.laps + 1 >= g.course.laps {
                    lines.push("FINAL LAP".into());
                } else {
                    lines.push(format!("LAP {}", rc.laps + 1));
                }
            }
            if rc.wrongway >= 35 && g.leveltime % 16 < 10 {
                lines.push("WRONG WAY".into());
            }
        }
        if let Some(d) = digit {
            let (w, h) = gx.patch_size("STTNUM0");
            gx.patch_scaled(&format!("STTNUM{}", d), 160 - w * 2, 84 - h * 2, 4, false);
        }
        let fh = gx.font_height() * 4;
        let total = lines.len() as i32 * (fh + 4);
        let mut y = 84 - total / 2;
        for l in &lines {
            let w = gx.text_width(l) * 4;
            gx.text(l, 160 - w / 2, y, 4, 0);
            y += fh + 4;
        }
    }

    /// kart §8: the results page
    fn draw_results(&mut self, g: &Game, fr: &mut Frame) {
        let mut gx = Gfx { fr, wad: &g.wad };
        let wm = &g.wminfo;
        let bg = if !g.is_commercial() && wm.epsd < 3 { format!("WIMAP{}", wm.epsd) } else { "INTERPIC".into() };
        gx.patch(&bg, 0, 0);
        let name = if g.is_commercial() { format!("CWILV{:02}", wm.last) } else { format!("WILV{}{}", wm.epsd, wm.last) };
        let (w, h) = gx.patch_size(&name);
        if w > 0 && wm.last < 32 {
            gx.patch(&name, (320 - w) / 2, 2);
        }
        let (ww, _) = gx.patch_size("WIF");
        let fy = if wm.last == 32 { 2 } else { 2 + 5 * h / 4 };
        gx.patch("WIF", (320 - ww) / 2, fy);
        gx.text_right("BEST LAP", 220, 28);
        gx.text_right("TIME", 300, 28);
        for (k, &r) in g.kart.positions.iter().enumerate() {
            let y = 40 + 16 * k as i32;
            let (_, nh) = gx.patch_size("WINUM0");
            if y + nh > 200 {
                break;
            }
            let rc = &g.kart.racers[r];
            gx.number_right("WINUM", k as i32 + 1, 36, y, 1);
            let mut name = match (rc.player, rc.rival) {
                (Some(p), _) => format!("PLAYER {}", p + 1),
                (_, Some(i)) => RIVAL_NAMES[i].to_ascii_uppercase(),
                _ => String::new(),
            };
            if rc.player == Some(g.consoleplayer) {
                name = format!(">{}", name);
            }
            gx.text(&name, 48, y, 1, 0);
            if let Some(b) = rc.best_lap {
                gx.text_right(&race_time(b), 220, y);
            }
            if rc.finished {
                gx.text_right(&race_time(rc.finish_time), 300, y);
            } else {
                gx.text_right("DNF", 300, y);
            }
        }
        if !g.netgame {
            let t = if wm.qualified { "QUALIFIED" } else { "TRY AGAIN" };
            let w = gx.text_width(t);
            gx.text(t, 160 - w / 2, 184, 1, 0);
        }
    }

    fn draw_finale(&mut self, g: &Game, fr: &mut Frame) {
        let mut gx = Gfx { fr, wad: &g.wad };
        let f = &g.flow;
        match f.finale_stage {
            FinaleStage::Text => {
                if let Some(d) = g.wad.get(&f.finale_flat) {
                    gx.flat_fill(d, 0, 0, 320, 200);
                }
                let n = ((f.finale_count - 10) / 3).max(0) as usize;
                let text: String = f.finale_text.chars().take(n).collect();
                gx.text(&text, 10, 10, 1, 11);
            }
            FinaleStage::ArtScreen => {
                match g.gameepisode {
                    1 => gx.patch(if g.gameversion >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" }, 0, 0),
                    2 => gx.patch("VICTORY2", 0, 0),
                    3 => {
                        let scrolled = (320 - (f.finale_count - 230) / 2).clamp(0, 320);
                        for x in 0..320 {
                            let col = x + scrolled;
                            let (name, c) = if col < 320 { ("PFUB2", col) } else { ("PFUB1", col - 320) };
                            if let Some(d) = g.wad.get(name) {
                                let p = crate::assets::Patch::new(d);
                                for (start, px) in p.posts(c) {
                                    for (k, &v) in px.iter().enumerate() {
                                        gx.put(x, start + k as i32, v);
                                    }
                                }
                            }
                        }
                        if f.finale_count >= 1130 {
                            let n = if f.finale_count < 1180 { 0 } else { ((f.finale_count - 1180) / 5).min(6) };
                            gx.patch(&format!("END{}", n), 108, 68);
                        }
                    }
                    _ => gx.patch("ENDPIC", 0, 0),
                }
            }
            FinaleStage::Cast => {
                let bg = g.texts.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
                gx.patch(&bg, 0, 0);
                let name = g.text(flow::CAST_ORDER[f.cast_num].0);
                let w = gx.text_width(&name);
                gx.text(&name, 160 - w / 2, 180, 1, 0);
                let st = g.states[f.cast_state];
                if let Some(sd) = g.assets.sprites.get(st.sprite as usize) {
                    if let Some(fd) = sd.frames.get((st.frame & 0x7fff) as usize) {
                        let lump = fd.lump[0];
                        if lump >= 0 {
                            let d = g.wad.lump(g.assets.firstsprite + lump as usize);
                            gx.patch_data(d, 160, 170, 1, fd.flip[0]);
                        }
                    }
                }
            }
        }
    }
}

pub fn _unused(_r: &Random) {}
