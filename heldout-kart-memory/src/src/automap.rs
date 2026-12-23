//! The automap (chapter 10).
use crate::doom::keys::*;
use crate::doom::{Doom, Event};
use crate::game::Game;
use crate::level::*;

#[derive(Default)]
pub struct Automap {
    pub active: bool,
    pub follow: bool,
    pub grid: bool,
    pub cheat: i32,
    scale: f64, // pixels (320 wide) per map unit
    min_scale: f64,
    max_scale: f64,
    pub cx: f64,
    pub cy: f64,
    zoom: f64,
    pan: (f64, f64),
    marks: Vec<(f64, f64)>,
    saved_scale: f64,
    bigstate: bool,
    bounds: (f64, f64, f64, f64),
    cheatbuf: String,
}

const FW: f64 = 320.0;
const FH: f64 = 168.0;

impl Automap {
    pub fn level_init(&mut self, g: &Game) {
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for v in &g.level.vertexes {
            let (x, y) = (v.x as f64 / 65536.0, v.y as f64 / 65536.0);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        self.bounds = (x0, y0, x1, y1);
        let a = FW / (x1 - x0).max(1.0);
        let b = FH / (y1 - y0).max(1.0);
        self.min_scale = a.min(b);
        self.max_scale = FH / (2.0 * 16.0);
        self.scale = self.min_scale / 0.7;
        self.marks.clear();
        self.follow = true;
        self.cheat = 0;
        self.zoom = 1.0;
    }
    pub fn stop(&mut self) {
        self.active = false;
    }
    fn start(&mut self, g: &Game) {
        self.active = true;
        if let Some(b) = g.players[g.displayplayer].mo {
            let m = g.mo(b);
            self.cx = m.x as f64 / 65536.0;
            self.cy = m.y as f64 / 65536.0;
        }
    }

    pub fn responder(&mut self, d: &mut Doom, ev: Event) -> bool {
        if !self.active {
            if let Event::KeyDown(TAB) = ev {
                self.start(&d.g);
                return true;
            }
            return false;
        }
        match ev {
            Event::KeyDown(k) => {
                // cheat iddt
                if (b'a' as i32..=b'z' as i32).contains(&k) {
                    self.cheatbuf.push(k as u8 as char);
                    if self.cheatbuf.len() > 4 {
                        self.cheatbuf.remove(0);
                    }
                    if self.cheatbuf == "iddt" {
                        self.cheat = (self.cheat + 1) % 3;
                        self.cheatbuf.clear();
                    }
                }
                match k {
                    RIGHTARROW if !self.follow => self.pan.0 = 4.0,
                    LEFTARROW if !self.follow => self.pan.0 = -4.0,
                    UPARROW if !self.follow => self.pan.1 = 4.0,
                    DOWNARROW if !self.follow => self.pan.1 = -4.0,
                    EQUALS => self.zoom = 1.02,
                    MINUS => self.zoom = 1.0 / 1.02,
                    TAB => {
                        self.active = false;
                    }
                    k if k == b'0' as i32 => {
                        self.bigstate = !self.bigstate;
                        if self.bigstate {
                            self.saved_scale = self.scale;
                            self.scale = self.min_scale;
                        } else {
                            self.scale = self.saved_scale;
                        }
                    }
                    k if k == b'f' as i32 => {
                        self.follow = !self.follow;
                        let s = if self.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" };
                        d.player_message(&d.g.strings.get(s));
                    }
                    k if k == b'g' as i32 => {
                        self.grid = !self.grid;
                        let s = if self.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" };
                        d.player_message(&d.g.strings.get(s));
                    }
                    k if k == b'm' as i32 => {
                        if self.marks.len() < 10 {
                            self.marks.push((self.cx, self.cy));
                        }
                        let s = format!("{} {}", d.g.strings.get("AMSTR_MARKEDSPOT"), self.marks.len() - 1);
                        d.player_message(&s);
                    }
                    k if k == b'c' as i32 => {
                        self.marks.clear();
                        d.player_message(&d.g.strings.get("AMSTR_MARKSCLEARED"));
                    }
                    _ => return false,
                }
                true
            }
            Event::KeyUp(k) => {
                match k {
                    RIGHTARROW | LEFTARROW => self.pan.0 = 0.0,
                    UPARROW | DOWNARROW => self.pan.1 = 0.0,
                    EQUALS | MINUS => self.zoom = 1.0,
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }

    pub fn ticker(&mut self, g: &Game) {
        if !self.active {
            return;
        }
        if self.follow {
            if let Some(b) = g.players[g.displayplayer].mo {
                let m = g.mo(b);
                self.cx = m.x as f64 / 65536.0;
                self.cy = m.y as f64 / 65536.0;
            }
        } else {
            self.cx += self.pan.0 / self.scale;
            self.cy += self.pan.1 / self.scale;
        }
        if self.zoom != 1.0 {
            self.scale = (self.scale * self.zoom).clamp(self.min_scale, self.max_scale);
        }
    }

    /// Draws the map into the level area (rows 0..336 of the 640 wide screen).
    pub fn draw(&self, g: &Game, fb: &mut [u8]) {
        let mut buf = vec![0u8; 320 * 168];
        let tf = |x: f64, y: f64| -> (f64, f64) { ((x - self.cx) * self.scale + FW / 2.0, FH / 2.0 - (y - self.cy) * self.scale) };
        if self.grid {
            let (x0, y0) = (self.cx - FW / 2.0 / self.scale, self.cy - FH / 2.0 / self.scale);
            let (x1, y1) = (self.cx + FW / 2.0 / self.scale, self.cy + FH / 2.0 / self.scale);
            let ox = g.level.bmaporgx as f64 / 65536.0;
            let oy = g.level.bmaporgy as f64 / 65536.0;
            let mut x = ox + ((x0 - ox) / 128.0).floor() * 128.0;
            while x < x1 {
                let (a, b) = (tf(x, y0), tf(x, y1));
                line(&mut buf, a, b, 104);
                x += 128.0;
            }
            let mut y = oy + ((y0 - oy) / 128.0).floor() * 128.0;
            while y < y1 {
                let (a, b) = (tf(x0, y), tf(x1, y));
                line(&mut buf, a, b, 104);
                y += 128.0;
            }
        }
        let allmap = g.players[g.displayplayer].powers[crate::game::PW_ALLMAP] != 0;
        for l in &g.level.lines {
            let a = tf(l.v1.x as f64 / 65536.0, l.v1.y as f64 / 65536.0);
            let b = tf(l.v2.x as f64 / 65536.0, l.v2.y as f64 / 65536.0);
            if self.cheat != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && self.cheat == 0 {
                    continue;
                }
                let c = match (l.frontsector, l.backsector) {
                    (_, None) => 176,
                    (Some(f), Some(bk)) => {
                        let (f, bk) = (&g.level.sectors[f], &g.level.sectors[bk]);
                        if l.special == 39 {
                            184
                        } else if l.flags & ML_SECRET != 0 {
                            176
                        } else if f.floorheight != bk.floorheight {
                            64
                        } else if f.ceilingheight != bk.ceilingheight {
                            231
                        } else if self.cheat != 0 {
                            96
                        } else {
                            continue;
                        }
                    }
                    _ => 176,
                };
                line(&mut buf, a, b, c);
            } else if allmap && l.flags & ML_DONTDRAW == 0 {
                line(&mut buf, a, b, 99);
            }
        }
        // things (cheat 2)
        if self.cheat == 2 {
            for th in g.thinkers.iter().flatten() {
                if let crate::game::Thinker::Mobj(m) = th {
                    self.arrow(&mut buf, m.x, m.y, m.angle, 16.0, 112, &tf);
                }
            }
        }
        // players
        for p in 0..4 {
            if !g.playeringame[p] {
                continue;
            }
            let Some(b) = g.players[p].mo else { continue };
            let m = g.mo(b);
            let c = if !g.netgame { 209 } else { [112, 96, 64, 176][p] };
            self.arrow(&mut buf, m.x, m.y, m.angle, 16.0, c, &tf);
        }
        for (i, &(x, y)) in self.marks.iter().enumerate() {
            let (sx, sy) = tf(x, y);
            let n = format!("{}", i);
            for (k, _) in n.chars().enumerate() {
                for dy in -2..=2 {
                    put(&mut buf, sx as i32 + k as i32 * 5, sy as i32 + dy, 209);
                }
            }
        }
        for y in 0..336 {
            for x in 0..640 {
                fb[y * 640 + x] = buf[(y / 2) * 320 + x / 2];
            }
        }
    }

    fn arrow(&self, buf: &mut [u8], x: i32, y: i32, angle: u32, size: f64, c: u8, tf: &dyn Fn(f64, f64) -> (f64, f64)) {
        let r = size;
        let pts = [(-r + r / 8.0, 0.0, r, 0.0), (r, 0.0, r - r / 2.0, r / 4.0), (r, 0.0, r - r / 2.0, -r / 4.0), (-r + r / 8.0, 0.0, -r - r / 8.0, r / 4.0), (-r + r / 8.0, 0.0, -r - r / 8.0, -r / 4.0), (-r + 3.0 * r / 8.0, 0.0, -r + r / 8.0, r / 4.0), (-r + 3.0 * r / 8.0, 0.0, -r + r / 8.0, -r / 4.0)];
        let a = angle as f64 / 4294967296.0 * std::f64::consts::TAU;
        let (ca, sa) = (a.cos(), a.sin());
        let (mx, my) = (x as f64 / 65536.0, y as f64 / 65536.0);
        for (x1, y1, x2, y2) in pts {
            let p1 = tf(mx + x1 * ca - y1 * sa, my + x1 * sa + y1 * ca);
            let p2 = tf(mx + x2 * ca - y2 * sa, my + x2 * sa + y2 * ca);
            line(buf, p1, p2, c);
        }
    }
}

fn put(buf: &mut [u8], x: i32, y: i32, c: u8) {
    if x >= 0 && y >= 0 && x < 320 && y < 168 {
        buf[y as usize * 320 + x as usize] = c;
    }
}

fn line(buf: &mut [u8], a: (f64, f64), b: (f64, f64), c: u8) {
    // clip roughly
    if (a.0 < 0.0 && b.0 < 0.0) || (a.0 >= FW && b.0 >= FW) || (a.1 < 0.0 && b.1 < 0.0) || (a.1 >= FH && b.1 >= FH) {
        return;
    }
    let (mut x0, mut y0, x1, y1) = (a.0.round() as i64, a.1.round() as i64, b.0.round() as i64, b.1.round() as i64);
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut n = 0;
    loop {
        put(buf, x0 as i32, y0 as i32, c);
        if x0 == x1 && y0 == y1 || n > 4000 {
            break;
        }
        n += 1;
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}
