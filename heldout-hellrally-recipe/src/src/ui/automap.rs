//! Chapter 10 §3: the automap.
use super::gfx::Gfx;
use super::keys::*;
use crate::fixed::*;
use crate::game::*;

#[derive(Default)]
pub struct Automap {
    pub active: bool,
    pub seen: Vec<bool>,
    seen_map: (i32, i32),
    seen_tic: i32,
    opened_map: Option<(i32, i32)>,
    follow: bool,
    grid: bool,
    cheat: i32,
    cheat_pos: usize,
    // window
    x: i64,
    y: i64,
    scale: i64,
    min_scale: i64,
    minx: i64,
    maxx: i64,
    miny: i64,
    maxy: i64,
    pan_x: i64,
    pan_y: i64,
    zoom: i32,
    marks: Vec<Option<(i64, i64)>>,
    next_mark: usize,
    last_body: Option<(i32, i32)>,
    initialized: bool,
}

const MAX_SCALE: i64 = 344064;

impl Automap {
    pub fn level_check(&mut self, g: &Game) {
        if self.seen.len() != g.level.lines.len() || self.seen_tic != g.levelstarttic {
            self.seen = vec![false; g.level.lines.len()];
            self.seen_tic = g.levelstarttic;
        }
    }

    pub fn mark_seen(&mut self, lines: &[usize]) {
        for &l in lines {
            if l < self.seen.len() {
                self.seen[l] = true;
            }
        }
    }

    fn reset_seen(&mut self, g: &Game) {
        let key = (g.gameepisode, g.gamemap);
        if self.seen.len() != g.level.lines.len() || self.seen_map != key || g.leveltime < 2 {
            self.seen = vec![false; g.level.lines.len()];
            self.seen_map = key;
        }
    }

    fn w(&self) -> i64 {
        fixed_div(320 << 16, self.scale as i32) as i64
    }
    fn h(&self) -> i64 {
        fixed_div(168 << 16, self.scale as i32) as i64
    }

    fn open(&mut self, g: &Game) {
        if !self.initialized {
            self.follow = true;
            self.initialized = true;
        }
        let key = (g.gameepisode, g.gamemap);
        if self.opened_map != Some(key) {
            self.opened_map = Some(key);
            self.marks = vec![None; 10];
            self.next_mark = 0;
            let mut minx = i32::MAX as i64;
            let mut maxx = -(i32::MAX as i64);
            let mut miny = i32::MAX as i64;
            let mut maxy = -(i32::MAX as i64);
            for v in &g.level.vertexes {
                let (x, y) = (v.x as i64, v.y as i64);
                if x < minx {
                    minx = x;
                } else if x > maxx {
                    maxx = x;
                }
                if y < miny {
                    miny = y;
                } else if y > maxy {
                    maxy = y;
                }
            }
            self.minx = minx;
            self.maxx = maxx;
            self.miny = miny;
            self.maxy = maxy;
            let a = fixed_div(320 << 16, ((maxx - minx) as i32).max(1)) as i64;
            let b = fixed_div(168 << 16, ((maxy - miny) as i32).max(1)) as i64;
            self.min_scale = a.min(b);
            self.scale = fixed_div(self.min_scale as i32, 45875) as i64;
            if self.scale > MAX_SCALE {
                self.scale = self.min_scale;
            }
        }
        self.pan_x = 0;
        self.pan_y = 0;
        self.zoom = 0;
        self.active = true;
        self.last_body = None;
        self.center_on_body(g);
    }

    pub fn close(&mut self, _g: &Game) {
        self.active = false;
    }

    fn body(g: &Game) -> Option<&Mobj> {
        let p = if g.playeringame[g.consoleplayer] { g.consoleplayer } else { (0..4).find(|&p| g.playeringame[p]).unwrap_or(0) };
        g.players[p].mo.map(|m| &g.mobjs[m as usize])
    }

    fn center_on_body(&mut self, g: &Game) {
        if let Some(m) = Self::body(g) {
            self.x = m.x as i64 - self.w() / 2;
            self.y = m.y as i64 - self.h() / 2;
        }
    }

    pub fn responder(&mut self, g: &mut Game, ev: Event, s: &mut Vec<usize>) -> bool {
        let _ = s;
        match ev {
            Event::KeyDown(k) => {
                if self.active && g.deathmatch == 0 {
                    let code = b"iddt";
                    if k == code[self.cheat_pos] as i32 {
                        self.cheat_pos += 1;
                        if self.cheat_pos == 4 {
                            self.cheat_pos = 0;
                            self.cheat = (self.cheat + 1) % 3;
                        }
                    } else {
                        self.cheat_pos = 0;
                    }
                }
                if k == TAB {
                    if self.active {
                        self.active = false;
                        g.cheat_key(0);
                    } else {
                        self.level_check(g);
                        self.open(g);
                    }
                    return true;
                }
                if !self.active {
                    return false;
                }
                match k {
                    RIGHT | LEFT | UP | DOWN if !self.follow => {
                        let step = fixed_mul(4 << 16, fixed_div(FRACUNIT, self.scale as i32)) as i64;
                        match k {
                            RIGHT => self.pan_x = step,
                            LEFT => self.pan_x = -step,
                            UP => self.pan_y = step,
                            _ => self.pan_y = -step,
                        }
                        true
                    }
                    EQUALS => {
                        self.zoom = 1;
                        true
                    }
                    MINUS => {
                        self.zoom = -1;
                        true
                    }
                    0x66 => {
                        self.follow = !self.follow;
                        self.last_body = None;
                        g.players[g.consoleplayer].message = Some(g.text(if self.follow { "follow mode on" } else { "follow mode off" }));
                        true
                    }
                    0x67 => {
                        self.grid = !self.grid;
                        g.players[g.consoleplayer].message = Some(g.text(if self.grid { "grid on" } else { "grid off" }));
                        true
                    }
                    0x6d => {
                        let n = self.next_mark;
                        self.marks[n] = Some((self.x + self.w() / 2, self.y + self.h() / 2));
                        self.next_mark = (n + 1) % 10;
                        g.players[g.consoleplayer].message = Some(format!("{} {}", g.text("marked spot"), n));
                        true
                    }
                    0x63 => {
                        self.marks = vec![None; 10];
                        self.next_mark = 0;
                        g.players[g.consoleplayer].message = Some(g.text("marks cleared"));
                        true
                    }
                    _ => false,
                }
            }
            Event::KeyUp(k) => {
                if self.active {
                    match k {
                        RIGHT | LEFT => self.pan_x = 0,
                        UP | DOWN => self.pan_y = 0,
                        EQUALS | MINUS => self.zoom = 0,
                        _ => {}
                    }
                }
                false
            }
            _ => false,
        }
    }

    pub fn tick(&mut self, g: &Game) {
        if !self.active {
            return;
        }
        if self.follow {
            if let Some(m) = Self::body(g) {
                if self.last_body != Some((m.x, m.y)) {
                    self.center_on_body(g);
                    self.last_body = Some((m.x, m.y));
                }
            }
        }
        if self.zoom != 0 {
            let (cx, cy) = (self.x + self.w() / 2, self.y + self.h() / 2);
            self.scale = fixed_mul(self.scale as i32, if self.zoom > 0 { 66846 } else { 64250 }) as i64;
            self.scale = self.scale.clamp(self.min_scale, MAX_SCALE);
            self.x = cx - self.w() / 2;
            self.y = cy - self.h() / 2;
        }
        if self.pan_x != 0 || self.pan_y != 0 {
            self.follow = false;
            self.x += self.pan_x;
            self.y += self.pan_y;
            let (hw, hh) = (self.w() / 2, self.h() / 2);
            let cx = (self.x + hw).clamp(self.minx, self.maxx);
            let cy = (self.y + hh).clamp(self.miny, self.maxy);
            self.x = cx - hw;
            self.y = cy - hh;
        }
    }

    pub fn title(&self, g: &Game) -> String {
        if g.is_commercial() {
            if g.gamemap >= 33 { String::new() } else { g.text(&format!("title MAP{:02}", g.gamemap)) }
        } else if g.gameepisode == 5 {
            g.text("title episode 5")
        } else {
            g.text(&format!("title E{}M{}", g.gameepisode, g.gamemap))
        }
    }

    fn to_px(&self, x: i64, y: i64) -> (i64, i64) {
        let px = fixed_mul((x - self.x) as i32, self.scale as i32) as i64 >> 16;
        let py = 168 - (fixed_mul((y - self.y) as i32, self.scale as i32) as i64 >> 16);
        (px, py)
    }

    fn line(&self, gx: &mut Gfx, a: (i64, i64), b: (i64, i64), c: u8) {
        let (w, h) = (self.w(), self.h());
        let (l, r, bo, t) = (self.x, self.x + w, self.y, self.y + h);
        if (a.1 > t && b.1 > t) || (a.1 < bo && b.1 < bo) || (a.0 < l && b.0 < l) || (a.0 > r && b.0 > r) {
            return;
        }
        let (mut x1, mut y1) = self.to_px(a.0, a.1);
        let (mut x2, mut y2) = self.to_px(b.0, b.1);
        let out = |x: i64, y: i64| -> u8 {
            let mut o = 0;
            if y < 0 {
                o |= 1;
            } else if y >= 168 {
                o |= 2;
            }
            if x >= 320 {
                o |= 4;
            } else if x < 0 {
                o |= 8;
            }
            o
        };
        let mut o1 = out(x1, y1);
        let mut o2 = out(x2, y2);
        if o1 & o2 != 0 {
            return;
        }
        let mut guard = 0;
        while o1 | o2 != 0 {
            guard += 1;
            if guard > 8 {
                return;
            }
            let o = if o1 != 0 { o1 } else { o2 };
            let (dx, dy) = (x2 - x1, y2 - y1);
            let (nx, ny) = if o & 1 != 0 {
                (x1 + if y1 - y2 != 0 { dx * y1 / (y1 - y2) } else { 0 }, 0)
            } else if o & 2 != 0 {
                (x1 + if y1 - y2 != 0 { dx * (y1 - 168) / (y1 - y2) } else { 0 }, 167)
            } else if o & 4 != 0 {
                (319, y1 + if dx != 0 { dy * (319 - x1) / dx } else { 0 })
            } else {
                (0, y1 + if dx != 0 { dy * (0 - x1) / dx } else { 0 })
            };
            if o == o1 {
                x1 = nx;
                y1 = ny;
                o1 = out(x1, y1);
            } else {
                x2 = nx;
                y2 = ny;
                o2 = out(x2, y2);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        let (ax, ay) = ((x2 - x1).abs() * 2, (y2 - y1).abs() * 2);
        let (sx, sy) = ((x2 - x1).signum(), (y2 - y1).signum());
        let (mut x, mut y) = (x1, y1);
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                gx.put(x as i32, y as i32, c);
                if x == x2 {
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
                gx.put(x as i32, y as i32, c);
                if y == y2 {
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

    fn shape(&self, gx: &mut Gfx, pts: &[((i32, i32), (i32, i32))], angle: Angle, x: i32, y: i32, c: u8) {
        for &(a, b) in pts {
            let rot = |p: (i32, i32)| -> (i64, i64) {
                let (px, py) = if angle != 0 {
                    (
                        fixed_mul(p.0, cos_a(angle)).wrapping_sub(fixed_mul(p.1, sin_a(angle))),
                        fixed_mul(p.0, sin_a(angle)).wrapping_add(fixed_mul(p.1, cos_a(angle))),
                    )
                } else {
                    p
                };
                (px as i64 + x as i64, py as i64 + y as i64)
            };
            self.line(gx, rot(a), rot(b), c);
        }
    }

    pub fn draw(&mut self, g: &Game, gx: &mut Gfx) {
        gx.fill(0, 0, 320, 168, 0);
        let (w, h) = (self.w(), self.h());
        if self.grid {
            let org_x = g.level.bmaporgx as i64;
            let org_y = g.level.bmaporgy as i64;
            let blk = 128i64 << 16;
            let rem = (self.x - org_x) % blk;
            let mut x = if rem != 0 { self.x + blk - rem } else { self.x };
            while x < self.x + w {
                self.line(gx, (x, self.y), (x, self.y + h), 104);
                x += blk;
            }
            let rem = (self.y - org_y) % blk;
            let mut y = if rem != 0 { self.y + blk - rem } else { self.y };
            while y < self.y + h {
                self.line(gx, (self.x, y), (self.x + w, y), 104);
                y += blk;
            }
        }
        let allmap = g.players[g.consoleplayer].powers[PW_ALLMAP] != 0;
        for (i, l) in g.level.lines.iter().enumerate() {
            let seen = self.seen.get(i).copied().unwrap_or(false);
            let c = if self.cheat == 0 && l.flags & crate::game::level::ML_DONTDRAW != 0 {
                continue;
            } else if self.cheat == 0 && !seen && !allmap {
                continue;
            } else if self.cheat == 0 && !seen {
                99
            } else if let Some(b) = l.backsector {
                let fs = &g.level.sectors[l.frontsector];
                let bs = &g.level.sectors[b];
                if l.special == 39 {
                    184
                } else if l.flags & crate::game::level::ML_SECRET != 0 {
                    176
                } else if fs.floorheight != bs.floorheight {
                    64
                } else if fs.ceilingheight != bs.ceilingheight {
                    231
                } else if self.cheat != 0 {
                    96
                } else {
                    continue;
                }
            } else {
                176
            };
            self.line(gx, (l.x1 as i64, l.y1 as i64), (l.x2 as i64, l.y2 as i64), c);
        }
        const ARROW: [((i32, i32), (i32, i32)); 7] = [
            ((-1048576, 0), (1198372, 0)),
            ((1198372, 0), (599186, 299593)),
            ((1198372, 0), (599186, -299593)),
            ((-1048576, 0), (-1348168, 299593)),
            ((-1048576, 0), (-1348168, -299593)),
            ((-748983, 0), (-1048576, 299593)),
            ((-748983, 0), (-1048576, -299593)),
        ];
        const THING: [((i32, i32), (i32, i32)); 3] =
            [((-524288, -734000), (1048576, 0)), ((1048576, 0), (-524288, 734000)), ((-524288, 734000), (-524288, -734000))];
        if g.netgame {
            for p in 0..4 {
                if !g.playeringame[p] {
                    continue;
                }
                if let Some(mo) = g.players[p].mo {
                    let m = &g.mobjs[mo as usize];
                    let c = if g.players[p].powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][p] };
                    self.shape(gx, &ARROW, m.angle, m.x, m.y, c);
                }
            }
        } else if let Some(m) = Self::body(g) {
            self.shape(gx, &ARROW, m.angle, m.x, m.y, 209);
        }
        // racers are shown as objects so the race can be followed
        if self.cheat == 2 {
            for s in 0..g.level.sectors.len() {
                let mut t = g.level.sectors[s].thinglist;
                let mut guard = 0;
                while let Some(id) = t {
                    let m = &g.mobjs[id as usize];
                    self.shape(gx, &THING, m.angle, m.x, m.y, 112);
                    t = m.snext;
                    guard += 1;
                    if guard > 10000 {
                        break;
                    }
                }
            }
        }
        gx.put(160, 84, 96);
        for (n, mk) in self.marks.iter().enumerate() {
            if let Some((x, y)) = mk {
                let (px, py) = self.to_px(*x, *y);
                if (0..=315).contains(&px) && (0..=162).contains(&py) {
                    gx.patch(&format!("AMMNUM{}", n), px as i32, py as i32);
                }
            }
        }
    }
}
