// am_map.c: simplified but faithful-looking automap
use crate::defs::*;
use crate::game::*;
use crate::input::*;

const REDS: u8 = 176;
const BROWNS: u8 = 4 * 16;
const YELLOWS: u8 = 231;
const GRAYS: u8 = 6 * 16;
const WHITE: u8 = 209;
const GREENS: u8 = 7 * 16;
const WALLCOLORS: u8 = REDS;
const FDWALLCOLORS: u8 = BROWNS;
const CDWALLCOLORS: u8 = YELLOWS;
const TSWALLCOLORS: u8 = GRAYS;
const GRIDCOLORS: u8 = GRAYS + 8;

pub struct Automap {
    pub cx: Fixed,
    pub cy: Fixed,
    pub scale: f64, // map units per pixel
    pub follow: bool,
    pub grid: bool,
    pub zoom_in: bool,
    pub zoom_out: bool,
    pub pan: [bool; 4],
    pub marks: Vec<(Fixed, Fixed)>,
}

impl Default for Automap {
    fn default() -> Self {
        Automap { cx: 0, cy: 0, scale: 8.0, follow: true, grid: false, zoom_in: false, zoom_out: false, pan: [false; 4], marks: Vec::new() }
    }
}

impl Game {
    pub fn am_start(&mut self) {
        self.automapactive = true;
        self.viewactive = false;
        if let Some(mo) = self.players[self.consoleplayer].mo {
            self.am.cx = self.mobjs[mo].x;
            self.am.cy = self.mobjs[mo].y;
        }
    }
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.viewactive = true;
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive { return; }
        if self.am.follow {
            if let Some(mo) = self.players[self.consoleplayer].mo {
                self.am.cx = self.mobjs[mo].x;
                self.am.cy = self.mobjs[mo].y;
            }
        } else {
            let step = (self.am.scale * 4.0 * 65536.0) as i32;
            if self.am.pan[0] { self.am.cy += step; }
            if self.am.pan[1] { self.am.cy -= step; }
            if self.am.pan[2] { self.am.cx -= step; }
            if self.am.pan[3] { self.am.cx += step; }
        }
        if self.am.zoom_in { self.am.scale = (self.am.scale / 1.02).max(0.5); }
        if self.am.zoom_out { self.am.scale = (self.am.scale * 1.02).min(64.0); }
    }

    pub fn am_responder(&mut self, ev: Event) -> bool {
        if !self.automapactive {
            if ev == Event::KeyDown(KEY_TAB) {
                self.am_start();
                return true;
            }
            return false;
        }
        match ev {
            Event::KeyDown(k) => match k {
                KEY_TAB => { self.am_stop(); true }
                KEY_EQUALS => { self.am.zoom_in = true; true }
                KEY_MINUS => { self.am.zoom_out = true; true }
                KEY_UPARROW if !self.am.follow => { self.am.pan[0] = true; true }
                KEY_DOWNARROW if !self.am.follow => { self.am.pan[1] = true; true }
                KEY_LEFTARROW if !self.am.follow => { self.am.pan[2] = true; true }
                KEY_RIGHTARROW if !self.am.follow => { self.am.pan[3] = true; true }
                0x30 => { self.am.scale = 8.0; true }
                k if k == b'f' as i32 => {
                    self.am.follow = !self.am.follow;
                    let m = if self.am.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" };
                    self.players[self.consoleplayer].message = Some(self.s(m));
                    true
                }
                k if k == b'g' as i32 => {
                    self.am.grid = !self.am.grid;
                    let m = if self.am.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" };
                    self.players[self.consoleplayer].message = Some(self.s(m));
                    true
                }
                k if k == b'm' as i32 => {
                    self.am.marks.push((self.am.cx, self.am.cy));
                    self.players[self.consoleplayer].message = Some(format!("{} {}", self.s("AMSTR_MARKEDSPOT"), self.am.marks.len() - 1));
                    true
                }
                k if k == b'c' as i32 => {
                    self.am.marks.clear();
                    self.players[self.consoleplayer].message = Some(self.s("AMSTR_MARKSCLEARED"));
                    true
                }
                _ => false,
            },
            Event::KeyUp(k) => {
                match k {
                    KEY_EQUALS => self.am.zoom_in = false,
                    KEY_MINUS => self.am.zoom_out = false,
                    KEY_UPARROW => self.am.pan[0] = false,
                    KEY_DOWNARROW => self.am.pan[1] = false,
                    KEY_LEFTARROW => self.am.pan[2] = false,
                    KEY_RIGHTARROW => self.am.pan[3] = false,
                    _ => {}
                }
                false
            }
        }
    }

    fn am_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, color: u8) {
        let (w, h) = (SCREENWIDTH as f64, (SCREENHEIGHT - 32) as f64);
        let tx = |x: f64| (x - self.am.cx as f64 / 65536.0) / self.am.scale + w / 2.0;
        let ty = |y: f64| h / 2.0 - (y - self.am.cy as f64 / 65536.0) / self.am.scale;
        let (mut ax, mut ay, mut bx, mut by) = (tx(x1), ty(y1), tx(x2), ty(y2));
        // Cohen-Sutherland style clipping by sampling bounds
        let inside = |x: f64, y: f64| x >= 0.0 && x < w && y >= 0.0 && y < h;
        if !inside(ax, ay) && !inside(bx, by) {
            if (ax < 0.0 && bx < 0.0) || (ax >= w && bx >= w) || (ay < 0.0 && by < 0.0) || (ay >= h && by >= h) { return; }
        }
        let steps = ((bx - ax).abs().max((by - ay).abs())).ceil().min(4000.0) as i32;
        if steps == 0 {
            if inside(ax, ay) { self.video.screen[ay as usize * SCREENWIDTH + ax as usize] = color; }
            return;
        }
        let dx = (bx - ax) / steps as f64;
        let dy = (by - ay) / steps as f64;
        for _ in 0..=steps {
            if inside(ax, ay) { self.video.screen[ay as usize * SCREENWIDTH + ax as usize] = color; }
            ax += dx;
            ay += dy;
        }
        let _ = (&mut bx, &mut by);
    }

    pub fn am_drawer(&mut self) {
        let h = SCREENHEIGHT - 32;
        for p in self.video.screen[..SCREENWIDTH * h].iter_mut() { *p = 0; }
        let cheating = false;
        let allmap = self.players[self.consoleplayer].powers[PW_ALLMAP] != 0;
        if self.am.grid {
            let orgx = self.lv.bmaporgx as f64 / 65536.0;
            let orgy = self.lv.bmaporgy as f64 / 65536.0;
            let (cx, cy) = (self.am.cx as f64 / 65536.0, self.am.cy as f64 / 65536.0);
            let half_w = SCREENWIDTH as f64 / 2.0 * self.am.scale;
            let half_h = h as f64 / 2.0 * self.am.scale;
            let mut x = orgx + ((cx - half_w - orgx) / 128.0).floor() * 128.0;
            while x < cx + half_w {
                self.am_line(x, cy - half_h, x, cy + half_h, GRIDCOLORS);
                x += 128.0;
            }
            let mut y = orgy + ((cy - half_h - orgy) / 128.0).floor() * 128.0;
            while y < cy + half_h {
                self.am_line(cx - half_w, y, cx + half_w, y, GRIDCOLORS);
                y += 128.0;
            }
        }
        for i in 0..self.lv.lines.len() {
            let l = &self.lv.lines[i];
            let (x1, y1, x2, y2) = (l.v1.x as f64 / 65536.0, l.v1.y as f64 / 65536.0, l.v2.x as f64 / 65536.0, l.v2.y as f64 / 65536.0);
            let color;
            if cheating || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && !cheating { continue; }
                match l.backsector {
                    None => color = WALLCOLORS,
                    Some(b) => {
                        let f = &self.lv.sectors[l.frontsector];
                        let bs = &self.lv.sectors[b];
                        if l.special == 39 {
                            color = WALLCOLORS + 16 + 24; // teleporters
                        } else if l.flags & ML_SECRET != 0 {
                            color = WALLCOLORS;
                        } else if bs.floorheight != f.floorheight {
                            color = FDWALLCOLORS;
                        } else if bs.ceilingheight != f.ceilingheight {
                            color = CDWALLCOLORS;
                        } else if cheating {
                            color = TSWALLCOLORS;
                        } else {
                            continue;
                        }
                    }
                }
            } else if allmap {
                if l.flags & ML_DONTDRAW != 0 { continue; }
                color = GRAYS + 3;
            } else {
                continue;
            }
            self.am_line(x1, y1, x2, y2, color);
        }
        // player arrow
        if let Some(mo) = self.players[self.consoleplayer].mo {
            let m = &self.mobjs[mo];
            let (px, py) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
            let a = m.angle as f64 / 4294967296.0 * std::f64::consts::TAU;
            let r = 16.0;
            let arrow: [(f64, f64, f64, f64); 7] = [
                (-r + r / 8.0, 0.0, r, 0.0), (r, 0.0, r - r / 2.0, r / 4.0), (r, 0.0, r - r / 2.0, -r / 4.0),
                (-r + r / 8.0, 0.0, -r - r / 8.0, r / 4.0), (-r + r / 8.0, 0.0, -r - r / 8.0, -r / 4.0),
                (-r + 3.0 * r / 8.0, 0.0, -r + r / 8.0, r / 4.0), (-r + 3.0 * r / 8.0, 0.0, -r + r / 8.0, -r / 4.0),
            ];
            let (s, c) = a.sin_cos();
            for (ax, ay, bx, by) in arrow {
                let rx = |x: f64, y: f64| (px + x * c - y * s, py + x * s + y * c);
                let (x1, y1) = rx(ax, ay);
                let (x2, y2) = rx(bx, by);
                self.am_line(x1, y1, x2, y2, WHITE);
            }
        }
        let marks = self.am.marks.clone();
        for (i, (mx, my)) in marks.iter().enumerate() {
            let (x, y) = (*mx as f64 / 65536.0, *my as f64 / 65536.0);
            let d = 3.0 * self.am.scale;
            self.am_line(x - d, y - d, x + d, y + d, GREENS);
            self.am_line(x - d, y + d, x + d, y - d, GREENS);
            let _ = i;
        }
    }
}
