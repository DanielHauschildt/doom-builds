//! §3 Automap (VARIANT §8: arrow and following at the host).
use crate::event::*;
use crate::fixed::*;
use crate::game::*;
use crate::level::*;
use crate::ui::gfx::*;
use crate::video::{Video, SCREENWIDTH};
use crate::wad::Wad;

const F_W: i32 = 320;
const F_H: i32 = 168;
const M_ZOOMIN: Fixed = 66846;
const M_ZOOMOUT: Fixed = 64250;

type L = ((Fixed, Fixed), (Fixed, Fixed));
const ARROW: [L; 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];
const CHEAT_ARROW: [L; 16] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 199728)),
    ((1198372, 0), (599186, -199728)),
    ((-1048576, 0), (-1348168, 199728)),
    ((-1048576, 0), (-1348168, -199728)),
    ((-748983, 0), (-1048576, 199728)),
    ((-748983, 0), (-1048576, -199728)),
    ((-599186, 0), (-599186, -199728)),
    ((-599186, -199728), (-399458, -199728)),
    ((-399458, -199728), (-399458, 299593)),
    ((-199728, 0), (-199728, -199728)),
    ((-199728, -199728), (0, -199728)),
    ((0, -199728), (0, 299593)),
    ((199728, 299593), (199728, -171196)),
    ((199728, -171196), (237177, -208645)),
    ((237177, -208645), (319565, -171196)),
];
const TRIANGLE: [L; 3] = [((-524288, -734000), (1048576, 0)), ((1048576, 0), (-524288, 734000)), ((-524288, 734000), (-524288, -734000))];

pub struct Automap {
    pub active: bool,
    pub cheating: i32,
    pub grid: bool,
    pub followplayer: bool,
    pub bigstate: bool,
    /// AM_Stop has run since the last AM_Start
    pub stopped: bool,
    lastlevel: i32,
    lastepisode: i32,
    m_x: Fixed,
    m_y: Fixed,
    m_w: Fixed,
    m_h: Fixed,
    min_x: Fixed,
    min_y: Fixed,
    max_x: Fixed,
    max_y: Fixed,
    min_scale: Fixed,
    max_scale: Fixed,
    scale_mtof: Fixed,
    scale_ftom: Fixed,
    paninc: (Fixed, Fixed),
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    old: (Fixed, Fixed, Fixed, Fixed),
    oldloc: (Fixed, Fixed),
    marks: [(Fixed, Fixed); 10],
    markpointnum: usize,
    cheat_pos: usize,
    /// player shown
    pub plr: usize,
}

impl Automap {
    pub fn new() -> Self {
        Automap {
            active: false,
            cheating: 0,
            grid: false,
            followplayer: true,
            bigstate: false,
            stopped: true,
            lastlevel: -1,
            lastepisode: -1,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            min_scale: 0,
            max_scale: 0,
            scale_mtof: 0,
            scale_ftom: 0,
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            old: (0, 0, 0, 0),
            oldloc: (i32::MAX, 0),
            marks: [(-1, -1); 10],
            markpointnum: 0,
            cheat_pos: 0,
            plr: 0,
        }
    }

    fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << 16, self.scale_ftom)
    }
    fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> 16
    }
    fn cxmtof(&self, x: Fixed) -> i32 {
        self.mtof(x.wrapping_sub(self.m_x))
    }
    fn cymtof(&self, y: Fixed) -> i32 {
        F_H - self.mtof(y.wrapping_sub(self.m_y))
    }

    /// Position and angle followed and shown for player p (VARIANT §8: the host).
    fn place(w: &World, p: usize) -> Option<(Fixed, Fixed, Angle)> {
        let pl = &w.players[p];
        pl.host.or(pl.mo).map(|id| (w.mobjs[id].x, w.mobjs[id].y, w.mobjs[id].angle))
    }

    fn activate_new_scale(&mut self) {
        self.m_x = self.m_x.wrapping_add(self.m_w / 2);
        self.m_y = self.m_y.wrapping_add(self.m_h / 2);
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x = self.m_x.wrapping_sub(self.m_w / 2);
        self.m_y = self.m_y.wrapping_sub(self.m_h / 2);
    }
    fn min_out(&mut self) {
        self.scale_mtof = self.min_scale;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn max_out(&mut self) {
        self.scale_mtof = self.max_scale;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }

    fn change_window_loc(&mut self) {
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.followplayer = false;
            self.oldloc.0 = i32::MAX;
        }
        self.m_x = self.m_x.wrapping_add(self.paninc.0);
        self.m_y = self.m_y.wrapping_add(self.paninc.1);
        if self.m_x + self.m_w / 2 > self.max_x {
            self.m_x = self.max_x - self.m_w / 2;
        } else if self.m_x + self.m_w / 2 < self.min_x {
            self.m_x = self.min_x - self.m_w / 2;
        }
        if self.m_y + self.m_h / 2 > self.max_y {
            self.m_y = self.max_y - self.m_h / 2;
        } else if self.m_y + self.m_h / 2 < self.min_y {
            self.m_y = self.min_y - self.m_h / 2;
        }
    }

    fn level_init(&mut self, w: &World) {
        self.marks = [(-1, -1); 10];
        self.markpointnum = 0;
        let (mut nx, mut ny, mut xx, mut xy) = (i32::MAX, i32::MAX, -i32::MAX, -i32::MAX);
        for v in &w.level.vertexes {
            if v.x < nx {
                nx = v.x;
            } else if v.x > xx {
                xx = v.x;
            }
            if v.y < ny {
                ny = v.y;
            } else if v.y > xy {
                xy = v.y;
            }
        }
        self.min_x = nx;
        self.min_y = ny;
        self.max_x = xx;
        self.max_y = xy;
        let a = fixed_div(F_W << 16, xx.wrapping_sub(nx));
        let b = fixed_div(F_H << 16, xy.wrapping_sub(ny));
        self.min_scale = a.min(b);
        self.max_scale = fixed_div(F_H << 16, 2 * 16 * FRACUNIT);
        self.scale_mtof = fixed_div(self.min_scale, 45875);
        if self.scale_mtof > self.max_scale {
            self.scale_mtof = self.min_scale;
        }
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    /// AM_Stop. Returns true: the cheats get a key 0 (§3.2).
    pub fn stop(&mut self) -> bool {
        self.active = false;
        self.stopped = true;
        true
    }

    /// Closed by a new or loaded game: no key for the cheats now (it comes at the next opening).
    pub fn close_silently(&mut self) {
        self.active = false;
    }

    /// AM_Start. Returns true if a deferred AM_Stop fed the cheats.
    pub fn start(&mut self, w: &World) -> bool {
        let mut fed = false;
        if !self.stopped {
            fed = self.stop();
        }
        self.stopped = false;
        if self.lastlevel != w.opts.map || self.lastepisode != w.opts.episode {
            self.level_init(w);
            self.lastlevel = w.opts.map;
            self.lastepisode = w.opts.episode;
        }
        self.active = true;
        self.oldloc.0 = i32::MAX;
        self.paninc = (0, 0);
        self.ftom_zoommul = FRACUNIT;
        self.mtof_zoommul = FRACUNIT;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        let mut pnum = w.opts.consoleplayer;
        if !w.playeringame[pnum] {
            pnum = (0..MAXPLAYERS).find(|&i| w.playeringame[i]).unwrap_or(0);
        }
        self.plr = pnum;
        let (x, y, _) = Self::place(w, pnum).unwrap_or((0, 0, 0));
        self.m_x = x.wrapping_sub(self.m_w / 2);
        self.m_y = y.wrapping_sub(self.m_h / 2);
        self.change_window_loc();
        self.old = (self.m_x, self.m_y, self.m_w, self.m_h);
        fed
    }

    fn cheat_check(&mut self, w: &World, key: i32) -> bool {
        let seq = w.info.cheats.iter().find(|(n, _)| n == "iddt").map(|(_, s)| s.clone()).unwrap_or_else(|| "iddt".into());
        let seq = seq.as_bytes();
        if seq.is_empty() {
            return false;
        }
        if key == seq[self.cheat_pos.min(seq.len() - 1)] as i32 {
            self.cheat_pos += 1;
        } else {
            self.cheat_pos = 0;
        }
        if self.cheat_pos >= seq.len() {
            self.cheat_pos = 0;
            return true;
        }
        false
    }

    /// AM_Responder. Returns (used up, map opened/closed: Some(true) opened, Some(false) closed by Tab).
    pub fn responder(&mut self, w: &mut World, ev: &Event) -> (bool, Option<bool>) {
        let cp = w.opts.consoleplayer;
        if !self.active {
            if let Event::KeyDown(KEY_TAB) = ev {
                return (true, Some(true));
            }
            return (false, None);
        }
        match *ev {
            Event::KeyDown(k) => {
                let mut rc = true;
                let mut change = None;
                let pan = self.ftom(4);
                let msg = |w: &mut World, key: &str| w.players[cp].message = Some(w.text(key));
                match k {
                    KEY_RIGHTARROW if !self.followplayer => self.paninc.0 = pan,
                    KEY_LEFTARROW if !self.followplayer => self.paninc.0 = -pan,
                    KEY_UPARROW if !self.followplayer => self.paninc.1 = pan,
                    KEY_DOWNARROW if !self.followplayer => self.paninc.1 = -pan,
                    KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => rc = false,
                    KEY_MINUS => {
                        self.mtof_zoommul = M_ZOOMOUT;
                        self.ftom_zoommul = M_ZOOMIN;
                    }
                    KEY_EQUALS => {
                        self.mtof_zoommul = M_ZOOMIN;
                        self.ftom_zoommul = M_ZOOMOUT;
                    }
                    KEY_TAB => {
                        self.bigstate = false;
                        change = Some(false);
                    }
                    0x30 => {
                        self.bigstate = !self.bigstate;
                        if self.bigstate {
                            self.old = (self.m_x, self.m_y, self.m_w, self.m_h);
                            self.min_out();
                        } else {
                            self.m_w = self.old.2;
                            self.m_h = self.old.3;
                            if !self.followplayer {
                                self.m_x = self.old.0;
                                self.m_y = self.old.1;
                            } else if let Some((x, y, _)) = Self::place(w, self.plr) {
                                self.m_x = x.wrapping_sub(self.m_w / 2);
                                self.m_y = y.wrapping_sub(self.m_h / 2);
                            }
                            self.scale_mtof = fixed_div(F_W << 16, self.m_w);
                            self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
                        }
                    }
                    0x66 => {
                        self.followplayer = !self.followplayer;
                        self.oldloc.0 = i32::MAX;
                        msg(w, if self.followplayer { "follow mode on" } else { "follow mode off" });
                    }
                    0x67 => {
                        self.grid = !self.grid;
                        msg(w, if self.grid { "grid on" } else { "grid off" });
                    }
                    0x6d => {
                        let t = format!("{} {}", w.text("marked spot"), self.markpointnum);
                        w.players[cp].message = Some(t);
                        self.marks[self.markpointnum] = (self.m_x.wrapping_add(self.m_w / 2), self.m_y.wrapping_add(self.m_h / 2));
                        self.markpointnum = (self.markpointnum + 1) % 10;
                    }
                    0x63 => {
                        self.marks = [(-1, -1); 10];
                        self.markpointnum = 0;
                        msg(w, "marks cleared");
                    }
                    _ => rc = false,
                }
                if w.opts.deathmatch == 0 && self.cheat_check(w, k) {
                    rc = false;
                    self.cheating = (self.cheating + 1) % 3;
                }
                (rc, change)
            }
            Event::KeyUp(k) => {
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW if !self.followplayer => self.paninc.0 = 0,
                    KEY_UPARROW | KEY_DOWNARROW if !self.followplayer => self.paninc.1 = 0,
                    KEY_MINUS | KEY_EQUALS => {
                        self.mtof_zoommul = FRACUNIT;
                        self.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
                (false, None)
            }
            _ => (false, None),
        }
    }

    /// AM_Ticker (§3.4).
    pub fn ticker(&mut self, w: &World) {
        if !self.active {
            return;
        }
        if self.followplayer {
            if let Some((x, y, _)) = Self::place(w, self.plr) {
                if self.oldloc != (x, y) {
                    self.m_x = self.ftom(self.mtof(x)).wrapping_sub(self.m_w / 2);
                    self.m_y = self.ftom(self.mtof(y)).wrapping_sub(self.m_h / 2);
                    self.oldloc = (x, y);
                }
            }
        }
        if self.ftom_zoommul != FRACUNIT {
            self.scale_mtof = fixed_mul(self.scale_mtof, self.mtof_zoommul);
            self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
            if self.scale_mtof < self.min_scale {
                self.min_out();
            } else if self.scale_mtof > self.max_scale {
                self.max_out();
            } else {
                self.activate_new_scale();
            }
        }
        if self.paninc.0 != 0 || self.paninc.1 != 0 {
            self.change_window_loc();
        }
    }

    // ---------------- drawing ----------------

    fn draw_mline(&self, v: &mut Video, a: (Fixed, Fixed), b: (Fixed, Fixed), color: u8) {
        const TOP: i32 = 8;
        const BOTTOM: i32 = 4;
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        let (m_x2, m_y2) = (self.m_x.wrapping_add(self.m_w), self.m_y.wrapping_add(self.m_h));
        let oc_y = |y: Fixed| if y > m_y2 { TOP } else if y < self.m_y { BOTTOM } else { 0 };
        let oc_x = |x: Fixed| if x < self.m_x { LEFT } else if x > m_x2 { RIGHT } else { 0 };
        if oc_y(a.1) & oc_y(b.1) != 0 || oc_x(a.0) & oc_x(b.0) != 0 {
            return;
        }
        let mut fa = (self.cxmtof(a.0), self.cymtof(a.1));
        let mut fb = (self.cxmtof(b.0), self.cymtof(b.1));
        let doc = |p: (i32, i32)| {
            let mut o = 0;
            if p.1 < 0 {
                o |= TOP;
            } else if p.1 >= F_H {
                o |= BOTTOM;
            }
            if p.0 < 0 {
                o |= LEFT;
            } else if p.0 >= F_W {
                o |= RIGHT;
            }
            o
        };
        let mut o1 = doc(fa);
        let mut o2 = doc(fb);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = fa.1.wrapping_sub(fb.1);
                let dx = fb.0.wrapping_sub(fa.0);
                if dy == 0 {
                    return;
                }
                tmp = (fa.0.wrapping_add(dx.wrapping_mul(fa.1) / dy), 0);
            } else if outside & BOTTOM != 0 {
                let dy = fa.1.wrapping_sub(fb.1);
                let dx = fb.0.wrapping_sub(fa.0);
                if dy == 0 {
                    return;
                }
                tmp = (fa.0.wrapping_add(dx.wrapping_mul(fa.1 - F_H) / dy), F_H - 1);
            } else if outside & RIGHT != 0 {
                let dy = fb.1.wrapping_sub(fa.1);
                let dx = fb.0.wrapping_sub(fa.0);
                if dx == 0 {
                    return;
                }
                tmp = (F_W - 1, fa.1.wrapping_add(dy.wrapping_mul(F_W - 1 - fa.0) / dx));
            } else {
                let dy = fb.1.wrapping_sub(fa.1);
                let dx = fb.0.wrapping_sub(fa.0);
                if dx == 0 {
                    return;
                }
                tmp = (0, fa.1.wrapping_add(dy.wrapping_mul(-fa.0) / dx));
            }
            if outside == o1 {
                fa = tmp;
                o1 = doc(fa);
            } else {
                fb = tmp;
                o2 = doc(fb);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        // Bresenham-like (§3.7 step 4)
        let s = &mut v.screens[0];
        let dx = fb.0 - fa.0;
        let ax = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = fb.1 - fa.1;
        let ay = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = fa;
        let mut put = |x: i32, y: i32| {
            if (0..F_W).contains(&x) && (0..F_H).contains(&y) {
                s[y as usize * SCREENWIDTH + x as usize] = color;
            }
        };
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                put(x, y);
                if x == fb.0 {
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
                put(x, y);
                if y == fb.1 {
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

    fn draw_character(&self, v: &mut Video, lines: &[L], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let rot = |p: (Fixed, Fixed)| -> (Fixed, Fixed) {
            let (mut px, mut py) = p;
            if angle != 0 {
                let f = fine(angle);
                let (c, s) = (finecosine(f), finesine(f));
                let nx = fixed_mul(px, c).wrapping_sub(fixed_mul(py, s));
                py = fixed_mul(px, s).wrapping_add(fixed_mul(py, c));
                px = nx;
            }
            (px.wrapping_add(x), py.wrapping_add(y))
        };
        for &(a, b) in lines {
            self.draw_mline(v, rot(a), rot(b), color);
        }
    }

    /// AM_Drawer (§3.5).
    pub fn drawer(&self, w: &World, wad: &Wad, v: &mut Video, singledemo: bool) {
        v.screens[0][..SCREENWIDTH * F_H as usize].iter_mut().for_each(|p| *p = 0);
        let (m_x2, m_y2) = (self.m_x.wrapping_add(self.m_w), self.m_y.wrapping_add(self.m_h));
        if self.grid {
            const B: i32 = 128 << 16;
            let mut start = self.m_x;
            let r = start.wrapping_sub(w.level.bmaporgx) % B;
            if r != 0 {
                start = start.wrapping_add(B - r);
            }
            let mut x = start;
            while x < m_x2 {
                self.draw_mline(v, (x, self.m_y), (x, m_y2), 104);
                x = x.wrapping_add(B);
            }
            let mut start = self.m_y;
            let r = start.wrapping_sub(w.level.bmaporgy) % B;
            if r != 0 {
                start = start.wrapping_add(B - r);
            }
            let mut y = start;
            while y < m_y2 {
                self.draw_mline(v, (self.m_x, y), (m_x2, y), 104);
                y = y.wrapping_add(B);
            }
        }
        let plr = &w.players[self.plr];
        for l in &w.level.lines {
            let a = (w.level.vertexes[l.v1].x, w.level.vertexes[l.v1].y);
            let b = (w.level.vertexes[l.v2].x, w.level.vertexes[l.v2].y);
            let color: u8 = if self.cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && self.cheating == 0 {
                    continue;
                }
                match l.backsector {
                    None => 176,
                    Some(bs) => {
                        let (f, bk) = (&w.level.sectors[l.frontsector], &w.level.sectors[bs]);
                        if l.special == 39 {
                            184
                        } else if l.flags & ML_SECRET != 0 {
                            176
                        } else if bk.floorheight != f.floorheight {
                            64
                        } else if bk.ceilingheight != f.ceilingheight {
                            231
                        } else if self.cheating != 0 {
                            96
                        } else {
                            continue;
                        }
                    }
                }
            } else if plr.powers[PW_ALLMAP] != 0 {
                if l.flags & ML_DONTDRAW != 0 {
                    continue;
                }
                99
            } else {
                continue;
            };
            self.draw_mline(v, a, b, color);
        }
        // players
        if !w.opts.netgame {
            if let Some((x, y, an)) = Self::place(w, self.plr) {
                if self.cheating != 0 {
                    self.draw_character(v, &CHEAT_ARROW, an, 209, x, y);
                } else {
                    self.draw_character(v, &ARROW, an, 209, x, y);
                }
            }
        } else {
            const COLORS: [u8; 4] = [112, 96, 64, 176];
            for i in 0..MAXPLAYERS {
                if w.opts.deathmatch != 0 && !singledemo && i != self.plr {
                    continue;
                }
                if !w.playeringame[i] {
                    continue;
                }
                let p = &w.players[i];
                let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
                let pl = if i == w.opts.consoleplayer { Self::place(w, i) } else { p.mo.map(|m| (w.mobjs[m].x, w.mobjs[m].y, w.mobjs[m].angle)) };
                if let Some((x, y, an)) = pl {
                    self.draw_character(v, &ARROW, an, color, x, y);
                }
            }
        }
        if self.cheating == 2 {
            for s in &w.level.sectors {
                let mut t = s.thinglist;
                let mut guard = 0;
                while let Some(id) = t {
                    let m = &w.mobjs[id];
                    self.draw_character(v, &TRIANGLE, m.angle, 112, m.x, m.y);
                    t = m.snext;
                    guard += 1;
                    if guard > 100000 {
                        break;
                    }
                }
            }
        }
        v.screens[0][84 * SCREENWIDTH + 160] = 96;
        for (i, &(mx, my)) in self.marks.iter().enumerate() {
            if mx != -1 {
                let fx = self.cxmtof(mx);
                let fy = self.cymtof(my);
                if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                    draw_name(v, wad, fx, fy, &format!("AMMNUM{i}"));
                }
            }
        }
    }
}
