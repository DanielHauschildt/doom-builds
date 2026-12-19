// The automap (chapter 10 §3).
use crate::defs::*;
use crate::dehacked::CH_MAP;
use crate::fixed::*;
use crate::game::*;
use crate::input::*;
use crate::tables::*;

const F_W: i32 = 320;
const F_H: i32 = 168;
const MAX_SCALE: i32 = 344064;

pub struct AmState {
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
    pub min_scale: i32,
    pub scale: i32,
    pub inv_scale: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub old_x: i32,
    pub old_y: i32,
    pub old_w: i32,
    pub old_h: i32,
    pub pan_x: i32,
    pub pan_y: i32,
    pub zoom: i32, // 0, or the factor
    pub follow: bool,
    pub grid: bool,
    pub cheating: i32,
    pub overview: bool,
    pub marks: [(i32, i32); 10],
    pub markpointnum: usize,
    pub f_oldloc: (i32, i32),
    pub feed_pending: bool,
}

impl AmState {
    pub fn new() -> AmState {
        AmState {
            lastlevel: -1,
            lastepisode: -1,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            min_scale: 0,
            scale: 0,
            inv_scale: 0,
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            old_x: 0,
            old_y: 0,
            old_w: 0,
            old_h: 0,
            pan_x: 0,
            pan_y: 0,
            zoom: 0,
            follow: true,
            grid: false,
            cheating: 0,
            overview: false,
            marks: [(-1, -1); 10],
            markpointnum: 0,
            f_oldloc: (i32::MAX, i32::MAX),
            feed_pending: false,
        }
    }
}

const ARROW: [(i32, i32, i32, i32); 7] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 299593),
    (1198372, 0, 599186, -299593),
    (-1048576, 0, -1348168, 299593),
    (-1048576, 0, -1348168, -299593),
    (-748983, 0, -1048576, 299593),
    (-748983, 0, -1048576, -299593),
];

const CHEAT_ARROW: [(i32, i32, i32, i32); 16] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 199728),
    (1198372, 0, 599186, -199728),
    (-1048576, 0, -1348168, 199728),
    (-1048576, 0, -1348168, -199728),
    (-748983, 0, -1048576, 199728),
    (-748983, 0, -1048576, -199728),
    (-599186, 0, -599186, -199728),
    (-599186, -199728, -399458, -199728),
    (-399458, -199728, -399458, 299593),
    (-199728, 0, -199728, -199728),
    (-199728, -199728, 0, -199728),
    (0, -199728, 0, 299593),
    (199728, 299593, 199728, -171196),
    (199728, -171196, 237177, -208645),
    (237177, -208645, 319565, -171196),
];

const THING: [(i32, i32, i32, i32); 3] = [
    (-524288, -734000, 1048576, 0),
    (1048576, 0, -524288, 734000),
    (-524288, 734000, -524288, -734000),
];

impl Game {
    fn am_m2f(&self, v: i32) -> i32 {
        fixed_mul(v, self.am.scale) >> 16
    }
    fn am_f2m(&self, v: i32) -> i32 {
        fixed_mul(v << 16, self.am.inv_scale)
    }
    fn am_cx(&self, x: i32) -> i32 {
        self.am_m2f(x.wrapping_sub(self.am.x))
    }
    fn am_cy(&self, y: i32) -> i32 {
        F_H - self.am_m2f(y.wrapping_sub(self.am.y))
    }

    fn am_player(&self) -> usize {
        if self.playeringame[self.consoleplayer] {
            return self.consoleplayer;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                return i;
            }
        }
        0
    }

    fn am_activate_new_scale(&mut self) {
        self.am.x = self.am.x.wrapping_add(self.am.w / 2);
        self.am.y = self.am.y.wrapping_add(self.am.h / 2);
        self.am.w = self.am_f2m(F_W);
        self.am.h = self.am_f2m(F_H);
        self.am.x = self.am.x.wrapping_sub(self.am.w / 2);
        self.am.y = self.am.y.wrapping_sub(self.am.h / 2);
    }

    fn am_find_min_max(&mut self) {
        let mut minx = i32::MAX;
        let mut miny = i32::MAX;
        let mut maxx = -i32::MAX;
        let mut maxy = -i32::MAX;
        for &(x, y) in self.vertexes.iter() {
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
        self.am.min_x = minx;
        self.am.min_y = miny;
        self.am.max_x = maxx;
        self.am.max_y = maxy;
        let mw = maxx.wrapping_sub(minx);
        let mh = maxy.wrapping_sub(miny);
        let a = fixed_div(F_W << 16, mw.max(1));
        let b = fixed_div(F_H << 16, mh.max(1));
        self.am.min_scale = if a < b { a } else { b };
    }

    fn am_set_scale(&mut self, s: i32) {
        self.am.scale = s;
        self.am.inv_scale = fixed_div(1 << 16, s.max(1));
    }

    fn am_start(&mut self) {
        if self.am.feed_pending {
            self.am.feed_pending = false;
            self.cheat_feed(0);
        }
        self.automapactive = true;
        if self.am.lastlevel != self.gamemap || self.am.lastepisode != self.gameepisode {
            self.am.marks = [(-1, -1); 10];
            self.am.markpointnum = 0;
            self.am_find_min_max();
            let mut s = fixed_div(self.am.min_scale, 45875);
            if s > MAX_SCALE {
                s = self.am.min_scale;
            }
            self.am_set_scale(s);
            self.am.lastlevel = self.gamemap;
            self.am.lastepisode = self.gameepisode;
        }
        self.am.pan_x = 0;
        self.am.pan_y = 0;
        self.am.zoom = 0;
        self.am.w = self.am_f2m(F_W);
        self.am.h = self.am_f2m(F_H);
        let p = self.am_player();
        let mo = self.players[p].mo;
        if mo >= 0 {
            let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            self.am.x = mx.wrapping_sub(self.am.w / 2);
            self.am.y = my.wrapping_sub(self.am.h / 2);
        }
        self.am_limit_center();
        self.am.old_x = self.am.x;
        self.am.old_y = self.am.y;
        self.am.old_w = self.am.w;
        self.am.old_h = self.am.h;
        self.am.f_oldloc = (i32::MAX, i32::MAX);
        self.ui.st_firsttime = true;
    }

    /// Closes the map. `by_new_game` is set when a new or loaded game closes it.
    pub fn am_close(&mut self, by_new_game: bool) {
        if !self.automapactive {
            return;
        }
        self.automapactive = false;
        if by_new_game {
            self.am.feed_pending = true;
        } else {
            self.cheat_feed(0);
        }
    }

    pub fn am_stop(&mut self) {
        self.am_close(false);
    }

    fn am_limit_center(&mut self) {
        let hw = self.am.w / 2;
        let hh = self.am.h / 2;
        let cx = self.am.x.wrapping_add(hw);
        let cy = self.am.y.wrapping_add(hh);
        if cx > self.am.max_x {
            self.am.x = self.am.max_x - hw;
        } else if cx < self.am.min_x {
            self.am.x = self.am.min_x - hw;
        }
        if cy > self.am.max_y {
            self.am.y = self.am.max_y - hh;
        } else if cy < self.am.min_y {
            self.am.y = self.am.min_y - hh;
        }
    }

    pub fn am_responder(&mut self, ev: &Event) -> bool {
        if !self.automapactive {
            if ev.type_ == EV_KEYDOWN && ev.data1 == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                return true;
            }
            return false;
        }
        if ev.type_ == EV_KEYUP {
            let k = ev.data1;
            if !self.am.follow {
                if k == KEY_RIGHTARROW || k == KEY_LEFTARROW {
                    self.am.pan_x = 0;
                }
                if k == KEY_UPARROW || k == KEY_DOWNARROW {
                    self.am.pan_y = 0;
                }
            }
            if k == KEY_EQUALS || k == KEY_MINUS {
                self.am.zoom = 0;
            }
            return false;
        }
        if ev.type_ != EV_KEYDOWN {
            return false;
        }
        let k = ev.data1;
        let cp = self.consoleplayer;
        let mut rc = true;
        let pan = self.am_f2m(4);
        match k {
            KEY_RIGHTARROW if !self.am.follow => self.am.pan_x = pan,
            KEY_LEFTARROW if !self.am.follow => self.am.pan_x = -pan,
            KEY_UPARROW if !self.am.follow => self.am.pan_y = pan,
            KEY_DOWNARROW if !self.am.follow => self.am.pan_y = -pan,
            KEY_EQUALS => self.am.zoom = 66846,
            KEY_MINUS => self.am.zoom = 64250,
            KEY_TAB => {
                self.am.overview = false;
                self.viewactive = true;
                self.am_stop();
            }
            48 => {
                self.am.overview = !self.am.overview;
                if self.am.overview {
                    self.am.old_x = self.am.x;
                    self.am.old_y = self.am.y;
                    self.am.old_w = self.am.w;
                    self.am.old_h = self.am.h;
                    let s = self.am.min_scale;
                    self.am_set_scale(s);
                    self.am_activate_new_scale();
                } else {
                    self.am.w = self.am.old_w;
                    self.am.h = self.am.old_h;
                    if self.am.follow {
                        let p = self.am_player();
                        let mo = self.players[p].mo;
                        if mo >= 0 {
                            let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
                            self.am.x = mx.wrapping_sub(self.am.w / 2);
                            self.am.y = my.wrapping_sub(self.am.h / 2);
                        }
                    } else {
                        self.am.x = self.am.old_x;
                        self.am.y = self.am.old_y;
                    }
                    let s = fixed_div(F_W << 16, self.am.w.max(1));
                    self.am_set_scale(s);
                }
            }
            102 => {
                self.am.follow = !self.am.follow;
                self.am.f_oldloc = (i32::MAX, i32::MAX);
                self.players[cp].message = if self.am.follow { T_FOLLOW_MODE_ON } else { T_FOLLOW_MODE_OFF } as i32;
            }
            103 => {
                self.am.grid = !self.am.grid;
                self.players[cp].message = if self.am.grid { T_GRID_ON } else { T_GRID_OFF } as i32;
            }
            109 => {
                let n = self.am.markpointnum;
                self.players[cp].message = -2;
                self.players[cp].message_str = format!("{} {}", self.text(T_MARKED_SPOT), n);
                self.am.marks[n] = (self.am.x.wrapping_add(self.am.w / 2), self.am.y.wrapping_add(self.am.h / 2));
                self.am.markpointnum = (n + 1) % 10;
            }
            99 => {
                self.am.marks = [(-1, -1); 10];
                self.am.markpointnum = 0;
                self.players[cp].message = T_MARKS_CLEARED as i32;
            }
            _ => rc = false,
        }
        if self.deathmatch == 0 && self.cheat_key(CH_MAP, (k & 0xff) as u8, 0) {
            rc = false;
            self.am.cheating = (self.am.cheating + 1) % 3;
        }
        rc
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive {
            return;
        }
        if self.am.follow {
            let p = self.am_player();
            let mo = self.players[p].mo;
            if mo >= 0 {
                let (mx, my) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
                if self.am.f_oldloc != (mx, my) {
                    let fx = self.am_m2f(mx);
                    let fy = self.am_m2f(my);
                    self.am.x = self.am_f2m(fx).wrapping_sub(self.am.w / 2);
                    self.am.y = self.am_f2m(fy).wrapping_sub(self.am.h / 2);
                    self.am.f_oldloc = (mx, my);
                }
            }
        }
        if self.am.zoom != 0 {
            let mut s = fixed_mul(self.am.scale, self.am.zoom);
            if s < self.am.min_scale {
                s = self.am.min_scale;
            } else if s > MAX_SCALE {
                s = MAX_SCALE;
            }
            self.am_set_scale(s);
            self.am_activate_new_scale();
        }
        if self.am.pan_x != 0 || self.am.pan_y != 0 {
            self.am.follow = false;
            self.am.f_oldloc = (i32::MAX, i32::MAX);
            self.am.x = self.am.x.wrapping_add(self.am.pan_x);
            self.am.y = self.am.y.wrapping_add(self.am.pan_y);
            self.am_limit_center();
        }
    }

    fn am_put(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && x < F_W && y >= 0 && y < F_H {
            self.r.screen[(y * 320 + x) as usize] = c;
        }
    }

    /// Draws a line given in map units (§3.7).
    fn am_line(&mut self, ax: i32, ay: i32, bx: i32, by: i32, color: u8) {
        let (l, r, b, t) = (self.am.x, self.am.x.wrapping_add(self.am.w), self.am.y, self.am.y.wrapping_add(self.am.h));
        if (ay > t && by > t) || (ay < b && by < b) || (ax < l && bx < l) || (ax > r && bx > r) {
            return;
        }
        let mut x1 = self.am_cx(ax);
        let mut y1 = self.am_cy(ay);
        let mut x2 = self.am_cx(bx);
        let mut y2 = self.am_cy(by);
        let out = |x: i32, y: i32| -> i32 {
            let mut c = 0;
            if y < 0 {
                c |= 8;
            } else if y >= F_H {
                c |= 4;
            }
            if x < 0 {
                c |= 1;
            } else if x >= F_W {
                c |= 2;
            }
            c
        };
        let mut o1 = out(x1, y1);
        let mut o2 = out(x2, y2);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let o = if o1 != 0 { o1 } else { o2 };
            let dx = x2 - x1;
            let dy = y2 - y1;
            let (nx, ny);
            if o & 8 != 0 {
                nx = x1 + if y1 - y2 != 0 { dx * y1 / (y1 - y2) } else { 0 };
                ny = 0;
            } else if o & 4 != 0 {
                nx = x1 + if y1 - y2 != 0 { dx * (y1 - F_H) / (y1 - y2) } else { 0 };
                ny = F_H - 1;
            } else if o & 2 != 0 {
                ny = y1 + if dx != 0 { dy * (F_W - 1 - x1) / dx } else { 0 };
                nx = F_W - 1;
            } else {
                ny = y1 + if dx != 0 { dy * (-x1) / dx } else { 0 };
                nx = 0;
            }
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
        // pixels
        let dx = x2 - x1;
        let ax2 = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = y2 - y1;
        let ay2 = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let mut x = x1;
        let mut y = y1;
        if ax2 > ay2 {
            let mut d = ay2 - ax2 / 2;
            loop {
                self.am_put(x, y, color);
                if x == x2 {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax2;
                }
                x += sx;
                d += ay2;
            }
        } else {
            let mut d = ax2 - ay2 / 2;
            loop {
                self.am_put(x, y, color);
                if y == y2 {
                    return;
                }
                if d >= 0 {
                    x += sx;
                    d -= ay2;
                }
                y += sy;
                d += ax2;
            }
        }
    }

    fn am_shape(&mut self, shape: &[(i32, i32, i32, i32)], angle: u32, x: i32, y: i32, color: u8) {
        let fa = (angle >> ANGLETOFINESHIFT) as usize;
        let rot = |px: i32, py: i32| -> (i32, i32) {
            if angle == 0 {
                return (px, py);
            }
            let c = finecosine(fa);
            let s = finesine(fa);
            let nx = fixed_mul(px, c).wrapping_sub(fixed_mul(py, s));
            let ny = fixed_mul(px, s).wrapping_add(fixed_mul(py, c));
            (nx, ny)
        };
        for &(ax, ay, bx, by) in shape.iter() {
            let (a1, a2) = rot(ax, ay);
            let (b1, b2) = rot(bx, by);
            self.am_line(a1.wrapping_add(x), a2.wrapping_add(y), b1.wrapping_add(x), b2.wrapping_add(y), color);
        }
    }

    pub fn am_drawer(&mut self) {
        if !self.automapactive {
            return;
        }
        for i in 0..(320 * F_H) as usize {
            self.r.screen[i] = 0;
        }
        // grid
        if self.am.grid {
            let blk = 128 << 16;
            let (l, b, w, h) = (self.am.x, self.am.y, self.am.w, self.am.h);
            let rem = (l.wrapping_sub(self.bmaporgx)) % blk;
            let mut start = l;
            if rem != 0 {
                start = start.wrapping_add(blk - rem);
            }
            let end = l.wrapping_add(w);
            let mut x = start;
            while x < end {
                self.am_line(x, b, x, b.wrapping_add(h), 104);
                x = x.wrapping_add(blk);
            }
            let rem = (b.wrapping_sub(self.bmaporgy)) % blk;
            let mut start = b;
            if rem != 0 {
                start = start.wrapping_add(blk - rem);
            }
            let end = b.wrapping_add(h);
            let mut y = start;
            while y < end {
                self.am_line(l, y, l.wrapping_add(w), y, 104);
                y = y.wrapping_add(blk);
            }
        }
        // lines
        let p = self.am_player();
        let allmap = self.players[p].powers[PW_ALLMAP] != 0;
        let cheating = self.am.cheating;
        for i in 0..self.lines.len() {
            let ln = self.lines[i];
            let color: i32 = if cheating == 0 && ln.flags & ML_DONTDRAW != 0 {
                -1
            } else if cheating == 0 && ln.flags & ML_MAPPED == 0 {
                if allmap { 99 } else { -1 }
            } else if ln.backsector < 0 {
                176
            } else if ln.special == 39 {
                184
            } else if ln.flags & ML_SECRET != 0 {
                176
            } else {
                let fs = &self.sectors[ln.frontsector as usize];
                let bs = &self.sectors[ln.backsector as usize];
                if fs.floorheight != bs.floorheight {
                    64
                } else if fs.ceilingheight != bs.ceilingheight {
                    231
                } else if cheating != 0 {
                    96
                } else {
                    -1
                }
            };
            if color >= 0 {
                let (ax, ay) = self.vertexes[ln.v1];
                let (bx, by) = self.vertexes[ln.v2];
                self.am_line(ax, ay, bx, by, color as u8);
            }
        }
        // players
        if !self.netgame {
            let mo = self.players[p].mo;
            if mo >= 0 {
                let m = self.mobjs[mo as usize];
                if cheating != 0 {
                    self.am_shape(&CHEAT_ARROW, m.angle, m.x, m.y, 209);
                } else {
                    self.am_shape(&ARROW, m.angle, m.x, m.y, 209);
                }
            }
        } else {
            let colors = [112u8, 96, 64, 176];
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                if self.deathmatch != 0 && !self.singledemo && i != p {
                    continue;
                }
                let mo = self.players[i].mo;
                if mo < 0 {
                    continue;
                }
                let c = if self.players[i].powers[PW_INVISIBILITY] != 0 { 246 } else { colors[i] };
                let m = self.mobjs[mo as usize];
                self.am_shape(&ARROW, m.angle, m.x, m.y, c);
            }
        }
        if cheating == 2 {
            for s in 0..self.sectors.len() {
                let mut t = self.sectors[s].thinglist;
                let mut guard = 0;
                while t >= 0 && guard < 100000 {
                    let m = self.mobjs[t as usize];
                    self.am_shape(&THING, m.angle, m.x, m.y, 112);
                    t = m.snext;
                    guard += 1;
                }
            }
        }
        self.r.screen[84 * 320 + 160] = 96;
        for i in 0..10 {
            let (mx, my) = self.am.marks[i];
            if mx == -1 {
                continue;
            }
            let fx = self.am_cx(mx);
            let fy = self.am_cy(my);
            if fx >= 0 && fx <= 315 && fy >= 0 && fy <= 162 {
                let n = format!("AMMNUM{}", i);
                self.draw_patch_name(fx, fy, &n);
            }
        }
    }
}
