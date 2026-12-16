//! Chapter 10.3: the automap.
use crate::game::*;
use crate::input::*;
use crate::math::*;

const FW: i32 = 320;
const FH: i32 = 168;
const ZOOMIN: i32 = 66846;
const ZOOMOUT: i32 = 64250;
const R: i32 = 1198372;
const R8: i32 = R / 8;
const TAIL: i32 = -R + R8;
const CHEST: i32 = -R + 3 * R / 8;
type Seg4 = [i32; 4];
const ARROW: [Seg4; 7] = [[TAIL, 0, R, 0], [R, 0, R - R / 2, R / 4], [R, 0, R - R / 2, -R / 4], [TAIL, 0, -R - R8, R / 4], [TAIL, 0, -R - R8, -R / 4],
    [CHEST, 0, TAIL, R / 4], [CHEST, 0, TAIL, -R / 4]];
const CHEAT_ARROW: [Seg4; 16] = [[TAIL, 0, R, 0], [R, 0, R - R / 2, R / 6], [R, 0, R - R / 2, -R / 6], [TAIL, 0, -R - R8, R / 6], [TAIL, 0, -R - R8, -R / 6],
    [CHEST, 0, TAIL, R / 6], [CHEST, 0, TAIL, -R / 6], [-R / 2, 0, -R / 2, -R / 6], [-R / 2, -R / 6, -R / 2 + R / 6, -R / 6],
    [-R / 2 + R / 6, -R / 6, -R / 2 + R / 6, R / 4], [-R / 6, 0, -R / 6, -R / 6], [-R / 6, -R / 6, 0, -R / 6], [0, -R / 6, 0, R / 4],
    [R / 6, R / 4, R / 6, -R / 7], [R / 6, -R / 7, R / 6 + R / 32, -R / 7 - R / 32], [R / 6 + R / 32, -R / 7 - R / 32, R / 6 + R / 10, -R / 7]];
const THIN: [Seg4; 3] = [[-32768, -45875, 65536, 0], [65536, 0, -32768, 45875], [-32768, 45875, -32768, -45875]];

pub struct Am {
    last: (i32, i32), mx: i32, my: i32, mw: i32, mh: i32, old: [i32; 4], bounds: [i32; 4],
    mtof: i32, ftom: i32, minscale: i32, maxscale: i32, zoom: (i32, i32), pan: (i32, i32),
    follow: bool, grid: bool, big: bool, cheating: i32, oldloc: (i32, i32), marks: [Option<(i32, i32)>; 10], nmark: usize, plr: usize,
    cheat: crate::st::Cheat,
}
impl Default for Am {
    fn default() -> Self {
        Am { last: (-1, -1), mx: 0, my: 0, mw: 0, mh: 0, old: [0; 4], bounds: [0; 4], mtof: 13107, ftom: 0, minscale: 0, maxscale: 0, zoom: (FRACUNIT, FRACUNIT),
            pan: (0, 0), follow: true, grid: false, big: false, cheating: 0, oldloc: (MAXINT, 0), marks: [None; 10], nmark: 0, plr: 0,
            cheat: crate::st::Cheat::new("iddt", 0) }
    }
}
impl Am {
    fn f2m(&self, x: i32) -> i32 { fixed_mul(x << 16, self.ftom) }
    fn m2f(&self, x: i32) -> i32 { fixed_mul(x, self.mtof) >> 16 }
    fn set_scale(&mut self, s: i32) { self.mtof = s; self.ftom = fixed_div(FRACUNIT, s); }
    fn new_scale(&mut self) {
        self.mx += self.mw / 2; self.my += self.mh / 2;
        self.mw = self.f2m(FW); self.mh = self.f2m(FH);
        self.mx -= self.mw / 2; self.my -= self.mh / 2;
    }
    fn change_loc(&mut self) {
        if self.pan != (0, 0) { self.follow = false; self.oldloc.0 = MAXINT; }
        self.mx += self.pan.0; self.my += self.pan.1;
        let [x0, y0, x1, y1] = self.bounds;
        if self.mx + self.mw / 2 > x1 { self.mx = x1 - self.mw / 2; } else if self.mx + self.mw / 2 < x0 { self.mx = x0 - self.mw / 2; }
        if self.my + self.mh / 2 > y1 { self.my = y1 - self.mh / 2; } else if self.my + self.mh / 2 < y0 { self.my = y0 - self.mh / 2; }
    }
    /// AM_clipMline
    fn clip(&self, l: Seg4) -> Option<Seg4> {
        let [ax, ay, bx, by] = l;
        let (x2, y2) = (self.mx + self.mw, self.my + self.mh);
        let cy = |y: i32| if y > y2 { 8 } else if y < self.my { 4 } else { 0 };
        let cx = |x: i32| if x < self.mx { 1 } else if x > x2 { 2 } else { 0 };
        if cy(ay) & cy(by) != 0 || cx(ax) & cx(bx) != 0 { return None; }
        let tx = |x: i32| self.m2f(x - self.mx);
        let ty = |y: i32| FH - self.m2f(y - self.my);
        let mut a = (tx(ax), ty(ay));
        let mut b = (tx(bx), ty(by));
        let code = |p: (i32, i32)| (if p.1 < 0 { 8 } else if p.1 >= FH { 4 } else { 0 }) | (if p.0 < 0 { 1 } else if p.0 >= FW { 2 } else { 0 });
        let (mut o1, mut o2) = (code(a), code(b));
        if o1 & o2 != 0 { return None; }
        while o1 | o2 != 0 {
            let o = if o1 != 0 { o1 } else { o2 };
            let dx = b.0 - a.0;
            let t = if o & 8 != 0 { (a.0 + (dx * a.1) / (a.1 - b.1), 0) }
                else if o & 4 != 0 { (a.0 + (dx * (a.1 - FH)) / (a.1 - b.1), FH - 1) }
                else if o & 2 != 0 { (FW - 1, a.1 + ((b.1 - a.1) * (FW - 1 - a.0)) / dx) }
                else { (0, a.1 + ((b.1 - a.1) * -a.0) / dx) };
            if o == o1 { a = t; o1 = code(a); } else { b = t; o2 = code(b); }
            if o1 & o2 != 0 { return None; }
        }
        Some([a.0, a.1, b.0, b.1])
    }
    fn line(&self, fb: &mut [u8], l: Seg4, c: u8) {
        let Some([mut x, mut y, bx, by]) = self.clip(l) else { return };
        let (dx, dy) = (bx - x, by - y);
        let (ax, ay) = (2 * dx.abs(), 2 * dy.abs());
        let (sx, sy) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
        let mut d = if ax > ay { ay - ax / 2 } else { ax - ay / 2 };
        loop {
            fb[(y * FW + x) as usize] = c;
            if ax > ay {
                if x == bx { return; }
                if d >= 0 { y += sy; d -= ax; }
                x += sx; d += ay;
            } else {
                if y == by { return; }
                if d >= 0 { x += sx; d -= ay; }
                y += sy; d += ax;
            }
        }
    }
    fn character(&self, fb: &mut [u8], shape: &[Seg4], scale: i32, a: u32, c: u8, x: i32, y: i32) {
        let t = |mut px: i32, mut py: i32| {
            if scale != 0 { px = fixed_mul(scale, px); py = fixed_mul(scale, py); }
            if a != 0 { (px, py) = (fixed_mul(px, acos(a)) - fixed_mul(py, asin(a)), fixed_mul(px, asin(a)) + fixed_mul(py, acos(a))); }
            (px + x, py + y)
        };
        for s in shape { let (p, q) = (t(s[0], s[1]), t(s[2], s[3])); self.line(fb, [p.0, p.1, q.0, q.1], c); }
    }
}
impl Game {
    fn am_start(&mut self) {
        if self.automapactive { self.am_stop(); }
        let key = (self.gamemap, self.gameepisode);
        if self.ui.am.last != key {
            let am = &mut self.ui.am;
            am.last = key;
            am.marks = [None; 10]; am.nmark = 0;
            let mut b = [MAXINT, MAXINT, -MAXINT, -MAXINT];
            for &(x, y) in &self.vertexes {
                if x < b[0] { b[0] = x; } else if x > b[2] { b[2] = x; }
                if y < b[1] { b[1] = y; } else if y > b[3] { b[3] = y; }
            }
            am.bounds = b;
            am.minscale = fixed_div(FW << 16, b[2] - b[0]).min(fixed_div(FH << 16, b[3] - b[1]));
            am.maxscale = fixed_div(FH << 16, 2 * 16 * FRACUNIT);
            let mut s = fixed_div(am.minscale, 45875);
            if s > am.maxscale { s = am.minscale; }
            am.set_scale(s);
        }
        self.automapactive = true;
        let plr = if self.playeringame[self.consoleplayer] { self.consoleplayer } else { (0..4).find(|&i| self.playeringame[i]).unwrap_or(0) };
        let mo = self.mobjs[self.players[plr].mo];
        let am = &mut self.ui.am;
        am.plr = plr; am.oldloc.0 = MAXINT; am.pan = (0, 0); am.zoom = (FRACUNIT, FRACUNIT);
        am.mw = am.f2m(FW); am.mh = am.f2m(FH);
        am.mx = mo.x - am.mw / 2; am.my = mo.y - am.mh / 2;
        am.change_loc();
        am.old = [am.mx, am.my, am.mw, am.mh];
        self.st_redraw();
    }
    pub fn am_stop(&mut self) {
        self.automapactive = false;
        // sic: the "exited" event arrives at the cheat matcher as a press of key 1
        self.cheat_key(1);
    }
    pub fn am_responder(&mut self, down: bool, key: u8) -> bool {
        if !self.automapactive {
            if down && key == KEY_TAB { self.am_start(); self.viewactive = false; return true; }
            return false;
        }
        let am = &mut self.ui.am;
        if !down {
            match key {
                KEY_RIGHT | KEY_LEFT if !am.follow => am.pan.0 = 0,
                KEY_UP | KEY_DOWN if !am.follow => am.pan.1 = 0,
                b'-' | b'=' => am.zoom = (FRACUNIT, FRACUNIT),
                _ => {}
            }
            return false;
        }
        let step = am.f2m(4);
        let mut rc = true;
        let mut msg = None;
        match key {
            KEY_RIGHT if !am.follow => am.pan.0 = step,
            KEY_LEFT if !am.follow => am.pan.0 = -step,
            KEY_UP if !am.follow => am.pan.1 = step,
            KEY_DOWN if !am.follow => am.pan.1 = -step,
            b'-' => am.zoom = (ZOOMOUT, ZOOMIN),
            b'=' => am.zoom = (ZOOMIN, ZOOMOUT),
            KEY_TAB => { am.big = false; self.viewactive = true; self.am_stop(); }
            b'0' => {
                am.big = !am.big;
                if am.big { am.old = [am.mx, am.my, am.mw, am.mh]; let s = am.minscale; am.set_scale(s); am.new_scale(); }
                else {
                    let o = am.old;
                    am.mw = o[2]; am.mh = o[3];
                    if am.follow { let m = self.mobjs[self.players[am.plr].mo]; am.mx = m.x - am.mw / 2; am.my = m.y - am.mh / 2; } else { am.mx = o[0]; am.my = o[1]; }
                    let s = fixed_div(FW << 16, am.mw);
                    am.set_scale(s);
                }
            }
            b'f' => { am.follow = !am.follow; am.oldloc.0 = MAXINT; msg = Some(if am.follow { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" }); }
            b'g' => { am.grid = !am.grid; msg = Some(if am.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" }); }
            b'm' => {
                let n = am.nmark;
                am.marks[n] = Some((am.mx + am.mw / 2, am.my + am.mh / 2));
                am.nmark = (n + 1) % 10;
                self.players[am.plr].message = Some(format!("{} {}", self.strings.get("AMSTR_MARKEDSPOT"), n));
            }
            b'c' => { am.marks = [None; 10]; am.nmark = 0; msg = Some("AMSTR_MARKSCLEARED"); }
            _ => rc = false,
        }
        if let Some(m) = msg { self.set_message(self.ui.am.plr, m); }
        if self.deathmatch == 0 && self.ui.am.cheat.check(key) { rc = false; self.ui.am.cheating = (self.ui.am.cheating + 1) % 3; }
        rc
    }
    pub fn am_ticker(&mut self) {
        if !self.automapactive { return; }
        let am = &mut self.ui.am;
        let m = &self.mobjs[self.players[am.plr].mo];
        if am.follow && am.oldloc != (m.x, m.y) {
            am.mx = am.f2m(am.m2f(m.x)) - am.mw / 2;
            am.my = am.f2m(am.m2f(m.y)) - am.mh / 2;
            am.oldloc = (m.x, m.y);
        }
        if am.zoom.1 != FRACUNIT {
            let s = fixed_mul(am.mtof, am.zoom.0).clamp(am.minscale, am.maxscale);
            am.set_scale(s);
            am.new_scale();
        }
        if am.pan != (0, 0) { am.change_loc(); }
    }
    pub fn am_drawer(&mut self) {
        let mut fb = std::mem::take(&mut self.rend.fb);
        fb[..(FW * FH) as usize].fill(0);
        let am = &self.ui.am;
        if am.grid {
            const B: i32 = 128 << 16;
            let align = |s: i32, o: i32| if (s - o) % B != 0 { s + B - ((s - o) % B) } else { s };
            let mut x = align(am.mx, self.bmaporgx);
            while x < am.mx + am.mw { am.line(&mut fb, [x, am.my, x, am.my + am.mh], 104); x += B; }
            let mut y = align(am.my, self.bmaporgy);
            while y < am.my + am.mh { am.line(&mut fb, [am.mx, y, am.mx + am.mw, y], 104); y += B; }
        }
        let cheat = am.cheating != 0;
        let allmap = self.players[am.plr].powers[PW_ALLMAP] != 0;
        for l in &self.lines {
            let c = if cheat || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && !cheat { continue; }
                if l.back == NIL { 176 } else {
                    let (f, b) = (&self.sectors[l.front], &self.sectors[l.back]);
                    if l.special == 39 { 184 } else if l.flags & ML_SECRET != 0 { 176 } else if b.floorheight != f.floorheight { 64 }
                    else if b.ceilingheight != f.ceilingheight { 231 } else if cheat { 96 } else { continue }
                }
            } else if allmap && l.flags & ML_DONTDRAW == 0 { 99 } else { continue };
            am.line(&mut fb, [l.x1, l.y1, l.x2, l.y2], c);
        }
        if !self.netgame {
            let m = &self.mobjs[self.players[am.plr].mo];
            am.character(&mut fb, if cheat { &CHEAT_ARROW } else { &ARROW }, 0, m.angle, 209, m.x, m.y);
        } else {
            for i in 0..4 {
                if !self.playeringame[i] || (self.deathmatch != 0 && !self.singledemo && i != am.plr) { continue; }
                let p = &self.players[i];
                let m = &self.mobjs[p.mo];
                am.character(&mut fb, &ARROW, 0, m.angle, if p.powers[PW_INVISIBILITY] != 0 { 246 } else { [112, 96, 64, 176][i] }, m.x, m.y);
            }
        }
        if am.cheating == 2 {
            for s in &self.sectors {
                let mut t = s.thinglist;
                while t != NIL { let m = &self.mobjs[t]; am.character(&mut fb, &THIN, 16 << 16, m.angle, 112, m.x, m.y); t = m.snext; }
            }
        }
        fb[27040] = 96;
        for (i, m) in am.marks.iter().enumerate() {
            let Some((x, y)) = m else { continue };
            let (fx, fy) = (am.m2f(x - am.mx), FH - am.m2f(y - am.my));
            if fx >= 0 && fx <= FW - 5 && fy >= 0 && fy <= FH - 6 { crate::video::draw_patch(&mut fb, fx, fy, self.wad.named(&format!("AMMNUM{i}")), false); }
        }
        self.rend.fb = fb;
    }
}
