//! Putting the picture together (chapter 10 §0.4), the view border, paint HUD, covered effect and the melt (§7).
use super::gfx::*;
use super::*;

/// View window for view 0 (chapter 09 §2): (left, top, width, height).
pub fn view_rect(screenblocks: i32) -> (i32, i32, i32, i32) {
    match screenblocks {
        11 => (0, 0, 320, 200),
        10 => (0, 0, 320, 168),
        s => {
            let s = s.clamp(3, 9);
            let w = 32 * s;
            let h = (168 * s / 10) & !7;
            ((320 - w) / 2, (168 - h) / 2, w, h)
        }
    }
}

fn hash(a: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^ (x >> 15)
}

impl Ui {
    fn draw_border(&mut self, g: &Game, sb: i32) {
        let (l, t, w, h) = view_rect(sb);
        let flat = if g.commercial { "GRNROCK" } else { "FLOOR7_2" };
        if let Some(i) = g.wad.check_num(flat) {
            let f = g.wad.lump(i);
            if f.len() >= 4096 {
                for y in 0..168 {
                    for x in 0..320 {
                        if x >= l && x < l + w && y >= t && y < t + h {
                            continue;
                        }
                        self.cv.px[(y * 320 + x) as usize] = f[((y & 63) * 64 + (x & 63)) as usize] as u16;
                    }
                }
            }
        }
        let (r, b) = (l + w - 1, t + h - 1);
        let mut x = l;
        while x <= r {
            self.cv.named(g, x, t - 8, "BRDR_T");
            self.cv.named(g, x, b + 1, "BRDR_B");
            x += 8;
        }
        let mut y = t;
        while y <= b {
            self.cv.named(g, l - 8, y, "BRDR_L");
            self.cv.named(g, r + 1, y, "BRDR_R");
            y += 8;
        }
        self.cv.named(g, l - 8, t - 8, "BRDR_TL");
        self.cv.named(g, r + 1, t - 8, "BRDR_TR");
        self.cv.named(g, l - 8, b + 1, "BRDR_BL");
        self.cv.named(g, r + 1, b + 1, "BRDR_BR");
    }

    /// Blue splats that cover the screen and run off within 35 tics (paint §7 "Covered").
    fn draw_covered(&mut self, g: &Game, bottom: i32) {
        let f = g.players[g.consoleplayer].covered_flash;
        if f <= 0 {
            return;
        }
        let t = (35 - f.min(35)) as f32;
        for i in 0..48u32 {
            let hsh = hash(i * 7 + 1);
            let cx = (hsh % 340) as f32 - 10.0;
            let cy0 = ((hsh >> 9) % (bottom as u32 + 40)) as f32 - 20.0;
            let speed = 0.6 + ((hsh >> 20) % 100) as f32 / 100.0;
            let cy = cy0 + t * t * 0.22 * speed + t * 2.0;
            let r = 18.0 + ((hsh >> 4) % 22) as f32;
            let r = r * (1.0 - t / 70.0);
            let seed = (hsh & 0xff) as f32;
            let x0 = (cx - r * 1.3) as i32;
            let x1 = (cx + r * 1.3) as i32;
            let y0 = (cy - r * 1.3) as i32;
            let y1 = (cy + r * 2.5) as i32;
            for y in y0.max(0)..y1.min(bottom) {
                for x in x0.max(0)..x1.min(320) {
                    let dx = x as f32 - cx;
                    let dy = y as f32 - cy;
                    let ang = dy.atan2(dx);
                    let rr = r * (1.0 + 0.18 * (ang * 5.0 + seed).sin() + 0.08 * (ang * 11.0 + seed * 0.3).sin());
                    let d = (dx * dx + dy * dy).sqrt();
                    // a drip below the splat
                    let drip = dy > 0.0 && dx.abs() < r * 0.18 && dy < r * (1.4 + 0.8 * ((seed * 0.1).sin() + 1.0) / 2.0) + t * 1.5;
                    if d < rr || drip {
                        let shade = if drip { 4.0 } else { (d / rr) * 7.0 };
                        let c = 194 + shade as i32 + if (x * 3 + y * 5 + i as i32) % 17 == 0 { -2 } else { 0 };
                        self.cv.put(x, y, c.clamp(192, 207) as u8);
                    }
                }
            }
        }
    }

    fn draw_paint_hud(&mut self, g: &Game) {
        let p = &g.players[g.consoleplayer];
        let lines = [format!("PAINT {}%", g.paint.share()), format!("LEFT {}", g.paint.monsters_left), format!("STORM {}", p.storm)];
        let fh = self.font.height;
        for (i, l) in lines.iter().enumerate() {
            let w = self.font.width(g, l);
            self.font.line(g, &mut self.cv, 317 - w, 2 + i as i32 * (fh + 2), l);
        }
        if g.paint.countdown.is_some() {
            let a = "ALL CLEAR";
            let b = "HOLD USE TO LEAVE";
            let wa = self.font.width(g, a);
            let wb = self.font.width(g, b);
            self.font.line(g, &mut self.cv, 160 - wa / 2, 56, a);
            self.font.line(g, &mut self.cv, 160 - wb / 2, 56 + fh + 4, b);
        }
    }

    fn map_title(g: &Game) -> String {
        let key = if g.commercial {
            if g.gamemap >= 33 {
                return String::new();
            }
            format!("title MAP{:02}", g.gamemap)
        } else if g.gameepisode == 5 {
            "title episode 5".to_string()
        } else {
            format!("title E{}M{}", g.gameepisode, g.gamemap)
        };
        g.texts.get(key.as_str()).cloned().unwrap_or_default()
    }

    /// Draws the whole picture. View 0: 320x200 frame. Views 1-3 (in a level): 640x400.
    /// Outside a level the frame is 320x200 in every view (it is doubled by the caller).
    pub fn draw(&mut self, game: &mut Game, renderer: &mut Renderer, settings: &Settings, view: u8, zoom: u8, pointer: Option<(i32, i32)>, frame: &mut Frame) -> DisplayState {
        self.show_messages = settings.show_messages != 0;
        let kind = game.gamestate;
        let in_level = kind == GameState::Level;
        let mut ds = DisplayState::default();
        if in_level {
            ds.palette = stbar::StatusBar::palette(game);
            ds.blue = game.variant_on && (1..=8).contains(&ds.palette);
        }
        let mut wipe = self.last_kind != Some(kind);
        if game.wipe_pending {
            game.wipe_pending = false;
            wipe = true;
        }
        if game.finale.wipe {
            game.finale.wipe = false;
            wipe = true;
        }
        self.last_kind = Some(kind);
        if self.melt.is_some() && !wipe {
            self.melt_step(frame);
            return ds;
        }
        let big = in_level && view > 0;
        if big {
            frame.resize(640, 400);
            frame.clear(0);
            self.cv.fill(CLEAR);
        } else {
            frame.resize(320, 200);
        }
        let sbk = settings.screenblocks;
        let fh = self.font.height;
        match kind {
            GameState::Level => {
                if game.leveltime > 0 || game.gametic > 0 {
                    let am = game.automapactive;
                    if big || !am {
                        let r = renderer.draw_level(game, view, zoom, sbk, settings.detaillevel != 0, pointer, frame);
                        self.last_seen_lines = r.seen_lines;
                    }
                    if !big {
                        for (d, s) in self.cv.px.iter_mut().zip(frame.pixels.iter()) {
                            *d = *s as u16;
                        }
                    }
                    if am {
                        self.am.draw(&mut self.cv, game, renderer);
                    } else if game.variant_on {
                        let bottom = if big || sbk >= 10 { if sbk == 11 && !big { 200 } else { 168 } } else { view_rect(sbk).1 + view_rect(sbk).3 };
                        self.draw_covered(game, bottom);
                    }
                    if big || sbk < 11 || am {
                        self.sb.draw(&mut self.cv, game);
                    }
                    if !big && !am && sbk < 10 {
                        self.draw_border(game, sbk);
                    }
                    if game.variant_on {
                        self.draw_paint_hud(game);
                    }
                    if self.msg_on {
                        self.font.line(game, &mut self.cv, 0, 0, &self.msg_text);
                    }
                    if self.chat_on {
                        let x = self.font.line(game, &mut self.cv, 0, fh + 1, &self.chat_line);
                        if x + self.font.char_w(game, b'_') <= 320 {
                            self.font.line(game, &mut self.cv, x, fh + 1, "_");
                        }
                    }
                    if am {
                        let t = Self::map_title(game);
                        self.font.line(game, &mut self.cv, 0, 167 - fh, &t);
                    }
                }
            }
            GameState::Intermission => {
                self.anims.draw(&mut self.cv, game, &self.font);
            }
            GameState::Finale => finale::draw(&mut self.cv, game, &self.font),
            GameState::DemoScreen => {
                let name = game.pagename.clone();
                self.cv.named(game, 0, 0, &name);
            }
        }
        if game.paused {
            let (l, t, w, _) = if big { (0, 0, 320, 168) } else { view_rect(sbk) };
            let y = if game.automapactive { 4 } else { t + 4 };
            self.cv.named(game, l + (w - 68) / 2, y, "M_PAUSE");
        }
        self.menu.draw(&mut self.cv, game, settings, &self.font);
        // out to the frame
        if big {
            for y in 0..200 {
                for x in 0..320 {
                    let c = self.cv.px[y * 320 + x];
                    if c != CLEAR {
                        let c = c as u8;
                        let o = (2 * y) * 640 + 2 * x;
                        frame.pixels[o] = c;
                        frame.pixels[o + 1] = c;
                        frame.pixels[o + 640] = c;
                        frame.pixels[o + 641] = c;
                    }
                }
            }
        } else {
            for (d, s) in frame.pixels.iter_mut().zip(self.cv.px.iter()) {
                if *s != CLEAR {
                    *d = *s as u8;
                }
            }
        }
        if wipe {
            self.start_melt(game, frame);
            self.melt_step(frame);
        } else {
            self.keep(frame);
        }
        ds
    }

    fn keep(&mut self, frame: &Frame) {
        self.prev_out.clear();
        self.prev_out.extend_from_slice(&frame.pixels);
        self.prev_w = frame.w;
        self.prev_h = frame.h;
    }

    fn start_melt(&mut self, g: &mut Game, frame: &Frame) {
        let (w, h) = (frame.w, frame.h);
        let mut start = vec![0u8; w * h];
        for y in 0..h {
            let sy = y * self.prev_h / h;
            for x in 0..w {
                let sx = x * self.prev_w / w;
                start[y * w + x] = self.prev_out.get(sy * self.prev_w + sx).copied().unwrap_or(0);
            }
        }
        let mut ys = vec![0i32; 320];
        ys[0] = -(g.rng.m_random() % 16);
        for i in 1..320 {
            let r = (g.rng.m_random() % 3) - 1;
            ys[i] = ys[i - 1] + r;
            if ys[i] > 0 {
                ys[i] = 0;
            } else if ys[i] == -16 {
                ys[i] = -15;
            }
        }
        ys.truncate(160);
        self.melt = Some(Melt { y: ys, start, end: frame.pixels.clone(), w, h, t0: std::time::Instant::now(), steps_done: 0 });
    }

    fn melt_step(&mut self, frame: &mut Frame) {
        let Some(m) = self.melt.as_mut() else { return };
        let due = (m.t0.elapsed().as_secs_f64() * 35.0) as i64;
        let steps = (due - m.steps_done).max(1);
        let mut done = true;
        for _ in 0..steps {
            m.steps_done += 1;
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
        }
        let (w, h) = (m.w, m.h);
        frame.resize(w, h);
        let sx = w / 320;
        let sy = h / 200;
        for (i, &v) in m.y.iter().enumerate() {
            let v = (v.max(0) as usize) * sy;
            for x in i * 2 * sx..(i + 1) * 2 * sx {
                for y in 0..h {
                    frame.pixels[y * w + x] = if y < v { m.end[y * w + x] } else { m.start[(y - v) * w + x] };
                }
            }
        }
        if done {
            self.melt = None;
        }
        self.keep(frame);
    }
}
