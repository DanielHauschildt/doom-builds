//! Automap (chapter 10 §3), with the route line of VARIANT §7.5.
use crate::fixed::*;
use crate::game::*;
use crate::render::{Frame, SW};
use super::draw::*;
use super::keys::*;

const F_W: i32 = 320;
const F_H: i32 = 168;

#[derive(Clone, Debug)]
pub struct AutomapState {
    pub active: bool,
    pub follow: bool,
    pub grid: bool,
    pub cheating: i32,
    pub overview: bool,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub m_x: Fixed, pub m_y: Fixed, pub m_w: Fixed, pub m_h: Fixed,
    pub min_x: Fixed, pub min_y: Fixed, pub max_x: Fixed, pub max_y: Fixed,
    pub min_scale: Fixed, pub max_scale: Fixed,
    pub old_m: (Fixed, Fixed, Fixed, Fixed),
    pub marks: [Option<(Fixed, Fixed)>; 10],
    pub marknum: usize,
    pub lastlevel: i32, pub lastepisode: i32,
    pub zoommul: Fixed,
    pub pan: (Fixed, Fixed),
    pub f_oldloc: Option<(Fixed, Fixed)>,
    pub iddt_progress: usize,
    pub feed_zero_on_open: bool,
}

impl Default for AutomapState {
    fn default() -> Self {
        AutomapState { active: false, follow: true, grid: false, cheating: 0, overview: false, scale_mtof: 0x10000, scale_ftom: 0x10000,
            m_x: 0, m_y: 0, m_w: 0, m_h: 0, min_x: 0, min_y: 0, max_x: 0, max_y: 0, min_scale: 0x10000, max_scale: 344064,
            old_m: (0, 0, 0, 0), marks: [None; 10], marknum: 0, lastlevel: -1, lastepisode: -1, zoommul: FRACUNIT, pan: (0, 0),
            f_oldloc: None, iddt_progress: 0, feed_zero_on_open: false }
    }
}

fn ftom(a: &AutomapState, x: i32) -> Fixed { fmul(x << 16, a.scale_ftom) }
fn mtof(a: &AutomapState, x: Fixed) -> i32 { fmul(x, a.scale_mtof) >> 16 }

impl Game {
    fn am_player(&self) -> usize {
        if self.playeringame[self.consoleplayer] { self.consoleplayer } else { (0..4).find(|&i| self.playeringame[i]).unwrap_or(0) }
    }

    fn am_find_limits(&mut self) {
        let a = &mut self.ui.automap;
        a.min_x = i32::MAX; a.min_y = i32::MAX; a.max_x = -i32::MAX; a.max_y = -i32::MAX;
        for v in &self.lv.vertexes {
            if v.x < a.min_x { a.min_x = v.x; } else if v.x > a.max_x { a.max_x = v.x; }
            if v.y < a.min_y { a.min_y = v.y; } else if v.y > a.max_y { a.max_y = v.y; }
        }
        let mw = a.max_x.wrapping_sub(a.min_x); let mh = a.max_y.wrapping_sub(a.min_y);
        let a1 = fdiv(F_W << 16, mw); let b1 = fdiv(F_H << 16, mh);
        a.min_scale = if a1 < b1 { a1 } else { b1 };
        a.max_scale = 344064;
    }

    fn am_activate_new_scale(&mut self) {
        let a = &mut self.ui.automap;
        a.m_x = a.m_x.wrapping_add(a.m_w / 2); a.m_y = a.m_y.wrapping_add(a.m_h / 2);
        a.m_w = ftom(a, F_W); a.m_h = ftom(a, F_H);
        a.m_x = a.m_x.wrapping_sub(a.m_w / 2); a.m_y = a.m_y.wrapping_sub(a.m_h / 2);
    }

    fn am_set_scale(&mut self, s: Fixed) {
        let a = &mut self.ui.automap;
        a.scale_mtof = s;
        a.scale_ftom = fdiv(FRACUNIT, s);
    }

    pub fn am_start(&mut self) {
        let a = &self.ui.automap;
        if a.lastlevel != self.gamemap || a.lastepisode != self.gameepisode {
            self.ui.automap.marks = [None; 10];
            self.ui.automap.marknum = 0;
            self.am_find_limits();
            let s = fdiv(self.ui.automap.min_scale, 45875);
            let s = if s > self.ui.automap.max_scale { self.ui.automap.min_scale } else { s };
            self.am_set_scale(s);
            self.ui.automap.lastlevel = self.gamemap;
            self.ui.automap.lastepisode = self.gameepisode;
        }
        self.ui.automap.pan = (0, 0);
        self.ui.automap.zoommul = FRACUNIT;
        let p = self.am_player();
        let a = &mut self.ui.automap;
        a.m_w = ftom(a, F_W); a.m_h = ftom(a, F_H);
        if let Some(mo) = self.players[p].mo {
            a.m_x = self.mobjs[mo].x.wrapping_sub(a.m_w / 2);
            a.m_y = self.mobjs[mo].y.wrapping_sub(a.m_h / 2);
        }
        self.am_change_window_loc();
        let a = &mut self.ui.automap;
        a.old_m = (a.m_x, a.m_y, a.m_w, a.m_h);
        a.f_oldloc = None;
        a.active = true;
        if a.feed_zero_on_open { a.feed_zero_on_open = false; self.cheat_responder(0); }
    }

    /// Closing (not by a new game) feeds a key 0 to the cheats.
    pub fn automap_stop(&mut self) {
        if !self.ui.automap.active { return; }
        self.ui.automap.active = false;
        self.cheat_responder(0);
    }

    pub fn automap_close_new_game(&mut self) {
        if self.ui.automap.active { self.ui.automap.feed_zero_on_open = true; }
        self.ui.automap.active = false;
    }

    fn am_change_window_loc(&mut self) {
        let a = &mut self.ui.automap;
        if a.pan.0 != 0 || a.pan.1 != 0 { a.follow = false; a.f_oldloc = None; }
        a.m_x = a.m_x.wrapping_add(a.pan.0);
        a.m_y = a.m_y.wrapping_add(a.pan.1);
        if a.m_x.wrapping_add(a.m_w / 2) > a.max_x { a.m_x = a.max_x.wrapping_sub(a.m_w / 2); }
        else if a.m_x.wrapping_add(a.m_w / 2) < a.min_x { a.m_x = a.min_x.wrapping_sub(a.m_w / 2); }
        if a.m_y.wrapping_add(a.m_h / 2) > a.max_y { a.m_y = a.max_y.wrapping_sub(a.m_h / 2); }
        else if a.m_y.wrapping_add(a.m_h / 2) < a.min_y { a.m_y = a.min_y.wrapping_sub(a.m_h / 2); }
    }

    pub fn am_ticker(&mut self) {
        if !self.ui.automap.active { return; }
        if self.ui.automap.follow {
            let p = self.am_player();
            if let Some(mo) = self.players[p].mo {
                let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
                let a = &mut self.ui.automap;
                if a.f_oldloc != Some((x, y)) {
                    a.m_x = ftom(a, mtof(a, x)).wrapping_sub(a.m_w / 2);
                    a.m_y = ftom(a, mtof(a, y)).wrapping_sub(a.m_h / 2);
                    a.f_oldloc = Some((x, y));
                }
            }
        }
        if self.ui.automap.zoommul != FRACUNIT {
            let a = &self.ui.automap;
            let mut s = fmul(a.scale_mtof, a.zoommul);
            if s < a.min_scale { s = a.min_scale; } else if s > a.max_scale { s = a.max_scale; }
            self.am_set_scale(s);
            self.am_activate_new_scale();
        }
        if self.ui.automap.pan != (0, 0) { self.am_change_window_loc(); }
    }

    /// Keys of §3.2/§3.3. Returns true if used up.
    pub fn am_responder(&mut self, down: bool, key: i32) -> bool {
        if !self.ui.automap.active {
            if down && key == KEY_TAB && self.gamestate == GameState::Level {
                self.am_start();
                self.ui.automap.overview = false;
                return true;
            }
            return false;
        }
        if !down {
            let a = &mut self.ui.automap;
            match key {
                KEY_LEFTARROW | KEY_RIGHTARROW => if !a.follow { a.pan.0 = 0; },
                KEY_UPARROW | KEY_DOWNARROW => if !a.follow { a.pan.1 = 0; },
                k if k == b'=' as i32 || k == b'-' as i32 => a.zoommul = FRACUNIT,
                _ => {}
            }
            return false;
        }
        // iddt cheat
        let mut cheat_done = false;
        if self.deathmatch == 0 {
            let code: Vec<u8> = self.cheat_codes.iter().find(|(n, _)| n == "Map cheat").map(|(_, c)| c.clone().into_bytes()).unwrap_or_default();
            let a = &mut self.ui.automap;
            let k = (key as u8).to_ascii_lowercase();
            if a.iddt_progress < code.len() && k == code[a.iddt_progress] {
                a.iddt_progress += 1;
                if a.iddt_progress == code.len() { a.iddt_progress = 0; a.cheating = (a.cheating + 1) % 3; cheat_done = true; }
            } else { a.iddt_progress = 0; }
        }
        let a = &mut self.ui.automap;
        let pan = ftom(a, 4);
        let mut used = true;
        match key {
            KEY_RIGHTARROW => if !a.follow { a.pan.0 = pan; } else { used = false },
            KEY_LEFTARROW => if !a.follow { a.pan.0 = -pan; } else { used = false },
            KEY_UPARROW => if !a.follow { a.pan.1 = pan; } else { used = false },
            KEY_DOWNARROW => if !a.follow { a.pan.1 = -pan; } else { used = false },
            k if k == b'-' as i32 => a.zoommul = 64250,
            k if k == b'=' as i32 => a.zoommul = 66846,
            KEY_TAB => {
                self.ui.automap.overview = false;
                self.automap_stop();
            }
            k if k == b'0' as i32 => {
                self.ui.automap.overview = !self.ui.automap.overview;
                if self.ui.automap.overview {
                    self.ui.automap.old_m = (self.ui.automap.m_x, self.ui.automap.m_y, self.ui.automap.m_w, self.ui.automap.m_h);
                    let s = self.ui.automap.min_scale;
                    self.am_set_scale(s);
                    self.am_activate_new_scale();
                } else {
                    let (x, y, w, h) = self.ui.automap.old_m;
                    self.ui.automap.m_w = w; self.ui.automap.m_h = h;
                    if self.ui.automap.follow {
                        let p = self.am_player();
                        if let Some(mo) = self.players[p].mo { self.ui.automap.m_x = self.mobjs[mo].x.wrapping_sub(w / 2); self.ui.automap.m_y = self.mobjs[mo].y.wrapping_sub(h / 2); }
                    } else { self.ui.automap.m_x = x; self.ui.automap.m_y = y; }
                    let s = fdiv(F_W << 16, self.ui.automap.m_w);
                    self.am_set_scale(s);
                }
            }
            k if k == b'f' as i32 => {
                self.ui.automap.follow = !self.ui.automap.follow; self.ui.automap.f_oldloc = None;
                let t = if self.ui.automap.follow { "follow mode on" } else { "follow mode off" };
                let cp = self.consoleplayer; self.players[cp].message = Some(self.text(t));
            }
            k if k == b'g' as i32 => {
                self.ui.automap.grid = !self.ui.automap.grid;
                let t = if self.ui.automap.grid { "grid on" } else { "grid off" };
                let cp = self.consoleplayer; self.players[cp].message = Some(self.text(t));
            }
            k if k == b'm' as i32 => {
                let n = self.ui.automap.marknum;
                self.ui.automap.marks[n] = Some((self.ui.automap.m_x.wrapping_add(self.ui.automap.m_w / 2), self.ui.automap.m_y.wrapping_add(self.ui.automap.m_h / 2)));
                self.ui.automap.marknum = (n + 1) % 10;
                let cp = self.consoleplayer; self.players[cp].message = Some(format!("{} {}", self.text("marked spot"), n));
            }
            k if k == b'c' as i32 => {
                self.ui.automap.marks = [None; 10]; self.ui.automap.marknum = 0;
                let cp = self.consoleplayer; self.players[cp].message = Some(self.text("marks cleared"));
            }
            _ => used = false,
        }
        if cheat_done { return false; }
        used
    }
}

fn putpix(f: &mut Frame, x: i32, y: i32, c: u8) {
    if x < 0 || y < 0 || x >= 320 || y >= 200 { return; }
    let o = (y as usize * 2) * SW + x as usize * 2;
    f.px[o] = c; f.px[o + 1] = c; f.px[o + SW] = c; f.px[o + SW + 1] = c;
}

/// §3.7: a line in map coordinates.
fn am_line(a: &AutomapState, f: &mut Frame, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, color: u8) {
    let (top, bot, left, right) = (a.m_y.wrapping_add(a.m_h), a.m_y, a.m_x, a.m_x.wrapping_add(a.m_w));
    if (y1 > top && y2 > top) || (y1 < bot && y2 < bot) || (x1 < left && x2 < left) || (x1 > right && x2 > right) { return; }
    let cx = |x: Fixed| mtof(a, x.wrapping_sub(a.m_x));
    let cy = |y: Fixed| F_H - mtof(a, y.wrapping_sub(a.m_y));
    let (mut ax, mut ay, mut bx, mut by) = (cx(x1), cy(y1), cx(x2), cy(y2));
    let code = |x: i32, y: i32| -> i32 {
        let mut c = 0;
        if y < 0 { c |= 1; } else if y >= F_H { c |= 2; }
        if x < 0 { c |= 4; } else if x >= F_W { c |= 8; }
        c
    };
    let mut o1 = code(ax, ay); let mut o2 = code(bx, by);
    if o1 & o2 != 0 { return; }
    while o1 | o2 != 0 {
        let out = if o1 != 0 { o1 } else { o2 };
        let (dx, dy) = (bx - ax, by - ay);
        let (nx, ny);
        if out & 1 != 0 { nx = ax + if ay - by != 0 { dx * ay / (ay - by) } else { 0 }; ny = 0; }
        else if out & 2 != 0 { nx = ax + if ay - by != 0 { dx * (ay - F_H) / (ay - by) } else { 0 }; ny = F_H - 1; }
        else if out & 8 != 0 { ny = ay + if bx - ax != 0 { dy * (F_W - 1 - ax) / (bx - ax) } else { 0 }; nx = F_W - 1; }
        else { ny = ay + if bx - ax != 0 { dy * (-ax) / (bx - ax) } else { 0 }; nx = 0; }
        if out == o1 { ax = nx; ay = ny; o1 = code(ax, ay); } else { bx = nx; by = ny; o2 = code(bx, by); }
        if o1 & o2 != 0 { return; }
    }
    let (dx, dy) = (bx - ax, by - ay);
    let a2 = 2 * dx.abs(); let b2 = 2 * dy.abs();
    let sx = if dx < 0 { -1 } else { 1 }; let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = (ax, ay);
    if a2 > b2 {
        let mut d = b2 - a2 / 2;
        loop {
            putpix(f, x, y, color);
            if x == bx { return; }
            if d >= 0 { y += sy; d -= a2; }
            x += sx; d += b2;
        }
    } else {
        let mut d = a2 - b2 / 2;
        loop {
            putpix(f, x, y, color);
            if y == by { return; }
            if d >= 0 { x += sx; d -= b2; }
            y += sy; d += a2;
        }
    }
}

const ARROW: [(i32, i32, i32, i32); 7] = [
    (-1048576, 0, 1198372, 0), (1198372, 0, 599186, 299593), (1198372, 0, 599186, -299593), (-1048576, 0, -1348168, 299593),
    (-1048576, 0, -1348168, -299593), (-748983, 0, -1048576, 299593), (-748983, 0, -1048576, -299593)];
const CHEAT_ARROW: [(i32, i32, i32, i32); 16] = [
    (-1048576, 0, 1198372, 0), (1198372, 0, 599186, 199728), (1198372, 0, 599186, -199728), (-1048576, 0, -1348168, 199728),
    (-1048576, 0, -1348168, -199728), (-748983, 0, -1048576, 199728), (-748983, 0, -1048576, -199728), (-599186, 0, -599186, -199728),
    (-599186, -199728, -399458, -199728), (-399458, -199728, -399458, 299593), (-199728, 0, -199728, -199728), (-199728, -199728, 0, -199728),
    (0, -199728, 0, 299593), (199728, 299593, 199728, -171196), (199728, -171196, 237177, -208645), (237177, -208645, 319565, -171196)];
const THING: [(i32, i32, i32, i32); 3] = [(-524288, -734000, 1048576, 0), (1048576, 0, -524288, 734000), (-524288, 734000, -524288, -734000)];

fn shape(a: &AutomapState, f: &mut Frame, lines: &[(i32, i32, i32, i32)], ang: Angle, x: Fixed, y: Fixed, color: u8) {
    let rot = |px: i32, py: i32| -> (i32, i32) {
        if ang == 0 { return (px.wrapping_add(x), py.wrapping_add(y)); }
        let (c, s) = (cos_a(ang), sin_a(ang));
        (fmul(px, c).wrapping_sub(fmul(py, s)).wrapping_add(x), fmul(px, s).wrapping_add(fmul(py, c)).wrapping_add(y))
    };
    for &(x1, y1, x2, y2) in lines {
        let (ax, ay) = rot(x1, y1); let (bx, by) = rot(x2, y2);
        am_line(a, f, ax, ay, bx, by, color);
    }
}

pub fn draw_automap(g: &Game, f: &mut Frame) {
    let a = &g.ui.automap;
    for y in 0..336 { for x in 0..640 { f.px[y * SW + x] = 0; } }
    if a.grid {
        let org_x = g.lv.bmaporgx; let org_y = g.lv.bmaporgy;
        let mut start = a.m_x;
        let r = (start.wrapping_sub(org_x)) % (128 << 16);
        if r != 0 { start = start.wrapping_add((128 << 16) - r); }
        let end = a.m_x.wrapping_add(a.m_w);
        let mut x = start;
        while x < end { am_line(a, f, x, a.m_y, x, a.m_y.wrapping_add(a.m_h), 104); x = x.wrapping_add(128 << 16); }
        let mut start = a.m_y;
        let r = (start.wrapping_sub(org_y)) % (128 << 16);
        if r != 0 { start = start.wrapping_add((128 << 16) - r); }
        let end = a.m_y.wrapping_add(a.m_h);
        let mut y = start;
        while y < end { am_line(a, f, a.m_x, y, a.m_x.wrapping_add(a.m_w), y, 104); y = y.wrapping_add(128 << 16); }
    }
    let p = g.am_player();
    let allmap = g.players[p].powers[PW_ALLMAP] != 0;
    for l in &g.lv.lines {
        let color: Option<u8> = if a.cheating == 0 && l.flags & level::ML_DONTDRAW != 0 { None }
            else if a.cheating == 0 && l.flags & level::ML_MAPPED == 0 { if allmap { Some(99) } else { None } }
            else if l.backsector.is_none() { Some(176) }
            else if l.special == 39 { Some(184) }
            else if l.flags & level::ML_SECRET != 0 { Some(176) }
            else {
                let fs = &g.lv.sectors[l.frontsector]; let bs = &g.lv.sectors[l.backsector.unwrap()];
                if fs.floorheight != bs.floorheight { Some(64) } else if fs.ceilingheight != bs.ceilingheight { Some(231) } else if a.cheating != 0 { Some(96) } else { None }
            };
        if let Some(c) = color { am_line(a, f, l.v1.x, l.v1.y, l.v2.x, l.v2.y, c); }
    }
    // VARIANT §7.5: the viewed player's route
    let r = &g.players[g.displayplayer].route;
    if r.valid {
        for w in r.points.windows(2) { am_line(a, f, w[0].0, w[0].1, w[1].0, w[1].1, 231); }
    }
    // players
    if !g.netgame {
        if let Some(mo) = g.players[p].mo {
            let m = &g.mobjs[mo];
            if a.cheating != 0 { shape(a, f, &CHEAT_ARROW, m.angle, m.x, m.y, 209); } else { shape(a, f, &ARROW, m.angle, m.x, m.y, 209); }
        }
    } else {
        let colors = [112u8, 96, 64, 176];
        for i in 0..4 {
            if !g.playeringame[i] { continue; }
            if g.deathmatch != 0 && !g.flow.singledemo && i != p { continue; }
            if let Some(mo) = g.players[i].mo {
                let m = &g.mobjs[mo];
                let c = if g.players[i].powers[PW_INVISIBILITY] != 0 { 246 } else { colors[i] };
                shape(a, f, &ARROW, m.angle, m.x, m.y, c);
            }
        }
    }
    if a.cheating == 2 {
        for s in &g.lv.sectors {
            let mut t = s.thinglist;
            let mut guard = 0;
            while let Some(id) = t {
                let m = &g.mobjs[id];
                shape(a, f, &THING, m.angle, m.x, m.y, 112);
                t = m.snext;
                guard += 1; if guard > 100000 { break; }
            }
        }
    }
    putpix(f, 160, 84, 96);
    for (i, mk) in a.marks.iter().enumerate() {
        if let Some((x, y)) = mk {
            let cx = mtof(a, x.wrapping_sub(a.m_x)); let cy = F_H - mtof(a, y.wrapping_sub(a.m_y));
            if (0..=315).contains(&cx) && (0..=162).contains(&cy) {
                if let Some(pic) = g.res.pic(&format!("AMMNUM{}", i)) { patch(f, cx, cy, &pic, false); }
            }
        }
    }
}
