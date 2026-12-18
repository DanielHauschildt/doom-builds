//! Automap (chapter 10 §3), with the painted squares of the paint variant.
use super::gfx::*;
use crate::game::fixed::{finecosine, finesine, fixed_div, fixed_mul};
use crate::game::*;
use crate::input::*;
use crate::render::Renderer;

const FW: i32 = 320;
const FH: i32 = 168;
const ZOOM_IN: Fixed = 66846;
const ZOOM_OUT: Fixed = 64250;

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
const TRIANGLE: [(i32, i32, i32, i32); 3] = [(-524288, -734000, 1048576, 0), (1048576, 0, -524288, 734000), (-524288, 734000, -524288, -734000)];

pub struct Automap {
    pub follow: bool,
    pub grid: bool,
    pub cheating: i32,
    pub bigstate: bool,
    pub cheat_pos: usize,
    lastlevel: i32,
    lastepisode: i32,
    min_x: Fixed,
    min_y: Fixed,
    max_x: Fixed,
    max_y: Fixed,
    min_scale: Fixed,
    max_scale: Fixed,
    scale_mtof: Fixed,
    scale_ftom: Fixed,
    m_x: Fixed,
    m_y: Fixed,
    m_w: Fixed,
    m_h: Fixed,
    old: (Fixed, Fixed, Fixed, Fixed),
    paninc: (Fixed, Fixed),
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    oldloc: (Fixed, Fixed),
    pub marks: [Option<(Fixed, Fixed)>; 10],
    pub markpointnum: usize,
    /// show every painted square (tests)
    pub reveal_all: bool,
}

impl Automap {
    pub fn new() -> Automap {
        Automap {
            follow: true,
            grid: false,
            cheating: 0,
            bigstate: false,
            cheat_pos: 0,
            lastlevel: -1,
            lastepisode: -1,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            min_scale: FRACUNIT,
            max_scale: 344064,
            scale_mtof: FRACUNIT,
            scale_ftom: FRACUNIT,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            old: (0, 0, 0, 0),
            paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            oldloc: (MAXINT, 0),
            marks: [None; 10],
            markpointnum: 0,
            reveal_all: false,
        }
    }
    fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> 16
    }
    fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x.wrapping_shl(16), self.scale_ftom)
    }
    fn cx(&self, x: Fixed) -> i32 {
        self.mtof(x.wrapping_sub(self.m_x))
    }
    fn cy(&self, y: Fixed) -> i32 {
        FH - self.mtof(y.wrapping_sub(self.m_y))
    }
    fn plr(g: &Game) -> usize {
        if g.playeringame[g.consoleplayer] {
            g.consoleplayer
        } else {
            (0..MAXPLAYERS).find(|&i| g.playeringame[i]).unwrap_or(0)
        }
    }
    fn body(g: &Game) -> Option<&Mobj> {
        g.players[Self::plr(g)].mo.map(|m| g.mo(m))
    }

    fn level_init(&mut self, g: &Game) {
        self.marks = [None; 10];
        self.markpointnum = 0;
        self.min_x = MAXINT;
        self.min_y = MAXINT;
        self.max_x = -MAXINT;
        self.max_y = -MAXINT;
        for v in &g.level.vertexes {
            if v.x < self.min_x {
                self.min_x = v.x;
            } else if v.x > self.max_x {
                self.max_x = v.x;
            }
            if v.y < self.min_y {
                self.min_y = v.y;
            } else if v.y > self.max_y {
                self.max_y = v.y;
            }
        }
        let max_w = self.max_x.wrapping_sub(self.min_x);
        let max_h = self.max_y.wrapping_sub(self.min_y);
        let a = fixed_div(FW << 16, max_w.max(1));
        let b = fixed_div(FH << 16, max_h.max(1));
        self.min_scale = a.min(b);
        self.max_scale = 344064;
        self.scale_mtof = fixed_div(self.min_scale, 45875);
        if self.scale_mtof > self.max_scale {
            self.scale_mtof = self.min_scale;
        }
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    fn change_window_loc(&mut self) {
        if self.paninc != (0, 0) {
            self.follow = false;
            self.oldloc.0 = MAXINT;
        }
        self.m_x += self.paninc.0;
        self.m_y += self.paninc.1;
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

    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(FW);
        self.m_h = self.ftom(FH);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
    }
    fn set_scale(&mut self, s: Fixed) {
        self.scale_mtof = s;
        self.scale_ftom = fixed_div(FRACUNIT, s);
        self.activate_new_scale();
    }

    /// Opening (§3.2).
    pub fn start(&mut self, g: &mut Game) {
        if self.lastlevel != g.gamemap || self.lastepisode != g.gameepisode {
            self.level_init(g);
            self.lastlevel = g.gamemap;
            self.lastepisode = g.gameepisode;
        }
        g.automapactive = true;
        self.oldloc.0 = MAXINT;
        self.paninc = (0, 0);
        self.ftom_zoommul = FRACUNIT;
        self.mtof_zoommul = FRACUNIT;
        self.m_w = self.ftom(FW);
        self.m_h = self.ftom(FH);
        if let Some(mo) = Self::body(g) {
            self.m_x = mo.x - self.m_w / 2;
            self.m_y = mo.y - self.m_h / 2;
        }
        self.change_window_loc();
        self.old = (self.m_x, self.m_y, self.m_w, self.m_h);
    }

    fn restore(&mut self, g: &Game) {
        self.m_w = self.old.2;
        self.m_h = self.old.3;
        if !self.follow {
            self.m_x = self.old.0;
            self.m_y = self.old.1;
        } else if let Some(mo) = Self::body(g) {
            self.m_x = mo.x - self.m_w / 2;
            self.m_y = mo.y - self.m_h / 2;
        }
        self.scale_mtof = fixed_div(FW << 16, self.m_w.max(1));
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    /// Keys while the map is open. Returns (used, closed, cheat_completed).
    pub fn responder(&mut self, g: &mut Game, ev: &InputEvent, msg: &mut Option<String>) -> (bool, bool) {
        match *ev {
            InputEvent::KeyDown(k) => {
                let mut rc = true;
                let mut closed = false;
                match k {
                    KEY_RIGHTARROW if !self.follow => self.paninc.0 = self.ftom(4),
                    KEY_LEFTARROW if !self.follow => self.paninc.0 = -self.ftom(4),
                    KEY_UPARROW if !self.follow => self.paninc.1 = self.ftom(4),
                    KEY_DOWNARROW if !self.follow => self.paninc.1 = -self.ftom(4),
                    KEY_MINUS => {
                        self.mtof_zoommul = ZOOM_OUT;
                        self.ftom_zoommul = ZOOM_IN;
                    }
                    KEY_EQUALS => {
                        self.mtof_zoommul = ZOOM_IN;
                        self.ftom_zoommul = ZOOM_OUT;
                    }
                    KEY_TAB => {
                        self.bigstate = false;
                        g.viewactive = true;
                        g.automapactive = false;
                        closed = true;
                    }
                    0x30 => {
                        self.bigstate = !self.bigstate;
                        if self.bigstate {
                            self.old = (self.m_x, self.m_y, self.m_w, self.m_h);
                            self.set_scale(self.min_scale);
                        } else {
                            self.restore(g);
                        }
                    }
                    0x66 => {
                        self.follow = !self.follow;
                        self.oldloc.0 = MAXINT;
                        *msg = Some(g.text(if self.follow { "follow mode on" } else { "follow mode off" }));
                    }
                    0x67 => {
                        self.grid = !self.grid;
                        *msg = Some(g.text(if self.grid { "grid on" } else { "grid off" }));
                    }
                    0x6d => {
                        *msg = Some(format!("{} {}", g.text("marked spot"), self.markpointnum));
                        self.marks[self.markpointnum] = Some((self.m_x + self.m_w / 2, self.m_y + self.m_h / 2));
                        self.markpointnum = (self.markpointnum + 1) % 10;
                    }
                    0x63 => {
                        self.marks = [None; 10];
                        self.markpointnum = 0;
                        *msg = Some(g.text("marks cleared"));
                    }
                    _ => rc = false,
                }
                // the map cheat
                if g.deathmatch == 0 {
                    let seq = g.cheat_codes.iter().find(|c| c.0 == "Map cheat").map(|c| c.1.clone()).unwrap_or(b"iddt".to_vec());
                    if !seq.is_empty() {
                        if seq.get(self.cheat_pos) == Some(&(k as u8)) && k < 256 {
                            self.cheat_pos += 1;
                        } else {
                            self.cheat_pos = 0;
                        }
                        if self.cheat_pos >= seq.len() {
                            self.cheat_pos = 0;
                            rc = false;
                            self.cheating = (self.cheating + 1) % 3;
                        }
                    }
                }
                (rc, closed)
            }
            InputEvent::KeyUp(k) => {
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW if !self.follow => self.paninc.0 = 0,
                    KEY_UPARROW | KEY_DOWNARROW if !self.follow => self.paninc.1 = 0,
                    KEY_MINUS | KEY_EQUALS => {
                        self.mtof_zoommul = FRACUNIT;
                        self.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
                (false, false)
            }
            _ => (false, false),
        }
    }

    /// Each tic (§3.4).
    pub fn tick(&mut self, g: &Game) {
        if self.follow {
            if let Some(mo) = Self::body(g) {
                if self.oldloc != (mo.x, mo.y) {
                    self.m_x = self.ftom(self.mtof(mo.x)) - self.m_w / 2;
                    self.m_y = self.ftom(self.mtof(mo.y)) - self.m_h / 2;
                    self.oldloc = (mo.x, mo.y);
                }
            }
        }
        if self.ftom_zoommul != FRACUNIT {
            let s = fixed_mul(self.scale_mtof, self.mtof_zoommul);
            self.scale_mtof = s;
            self.scale_ftom = fixed_div(FRACUNIT, s);
            if s < self.min_scale {
                self.set_scale(self.min_scale);
            } else if s > self.max_scale {
                self.set_scale(self.max_scale);
            } else {
                self.activate_new_scale();
            }
        }
        if self.paninc != (0, 0) {
            self.change_window_loc();
        }
    }

    fn mline(&self, cv: &mut Canvas, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, color: u8) {
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let (m_x2, m_y2) = (self.m_x.wrapping_add(self.m_w), self.m_y.wrapping_add(self.m_h));
        let oc = |x: Fixed, y: Fixed| {
            let mut o = 0;
            if y > m_y2 {
                o = TOP;
            } else if y < self.m_y {
                o = BOTTOM;
            }
            if x < self.m_x {
                o |= LEFT;
            } else if x > m_x2 {
                o |= RIGHT;
            }
            o
        };
        if oc(ax, ay) & oc(bx, by) != 0 {
            return;
        }
        let mut a = (self.cx(ax) as i64, self.cy(ay) as i64);
        let mut b = (self.cx(bx) as i64, self.cy(by) as i64);
        let doc = |x: i64, y: i64| {
            let mut o = 0;
            if y < 0 {
                o |= TOP;
            } else if y >= FH as i64 {
                o |= BOTTOM;
            }
            if x < 0 {
                o |= LEFT;
            } else if x >= FW as i64 {
                o |= RIGHT;
            }
            o
        };
        let mut o1 = doc(a.0, a.1);
        let mut o2 = doc(b.0, b.1);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let t;
            if outside & TOP != 0 {
                let dy = a.1 - b.1;
                let dx = b.0 - a.0;
                t = (a.0 + (dx * a.1) / dy, 0);
            } else if outside & BOTTOM != 0 {
                let dy = a.1 - b.1;
                let dx = b.0 - a.0;
                t = (a.0 + (dx * (a.1 - FH as i64)) / dy, FH as i64 - 1);
            } else if outside & RIGHT != 0 {
                let dy = b.1 - a.1;
                let dx = b.0 - a.0;
                t = (FW as i64 - 1, a.1 + (dy * (FW as i64 - 1 - a.0)) / dx);
            } else {
                let dy = b.1 - a.1;
                let dx = b.0 - a.0;
                t = (0, a.1 + (dy * (-a.0)) / dx);
            }
            if outside == o1 {
                a = t;
                o1 = doc(a.0, a.1);
            } else {
                b = t;
                o2 = doc(b.0, b.1);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        // pixels
        let dx = b.0 - a.0;
        let ax2 = 2 * dx.abs();
        let sx: i64 = if dx < 0 { -1 } else { 1 };
        let dy = b.1 - a.1;
        let ay2 = 2 * dy.abs();
        let sy: i64 = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = a;
        if ax2 > ay2 {
            let mut d = ay2 - ax2 / 2;
            loop {
                cv.put(x as i32, y as i32, color);
                if x == b.0 {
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
                cv.put(x as i32, y as i32, color);
                if y == b.1 {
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

    fn character(&self, cv: &mut Canvas, lines: &[(i32, i32, i32, i32)], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let rot = |px: Fixed, py: Fixed| -> (Fixed, Fixed) {
            if angle == 0 {
                return (px, py);
            }
            let f = (angle >> ANGLETOFINESHIFT) as usize;
            let c = finecosine(f);
            let s = finesine(f);
            (fixed_mul(px, c) - fixed_mul(py, s), fixed_mul(px, s) + fixed_mul(py, c))
        };
        for &(ax, ay, bx, by) in lines {
            let a = rot(ax, ay);
            let b = rot(bx, by);
            self.mline(cv, a.0 + x, a.1 + y, b.0 + x, b.1 + y, color);
        }
    }

    /// Drawing (§3.5), into rows 0..168 of the canvas.
    pub fn draw(&self, cv: &mut Canvas, g: &Game, r: &Renderer) {
        cv.rect(0, 0, FW, FH, 0);
        let pn = Self::plr(g);
        // paint: the known painted squares, below the lines
        if g.variant_on && g.paint.w > 0 {
            for row in 0..FH {
                let my = self.m_y.wrapping_add(self.ftom(FH - row) - (self.scale_ftom >> 1));
                let sy = my >> 20;
                for col in 0..FW {
                    let mx = self.m_x.wrapping_add(self.ftom(col) + (self.scale_ftom >> 1));
                    let sx = mx >> 20;
                    let c = g.paint.square(sx, sy);
                    if c != paint::BARE && (self.reveal_all || r.square_known(pn, sx, sy)) {
                        cv.put(col, row, if c == paint::YOURS { 214 } else { 198 });
                    }
                }
            }
        }
        if self.grid {
            let unit = 128 << 16;
            let mut start = self.m_x;
            let rem = (start.wrapping_sub(g.level.bmaporgx)) % unit;
            if rem != 0 {
                start += unit - rem;
            }
            let end = self.m_x + self.m_w;
            let mut x = start;
            while x < end {
                self.mline(cv, x, self.m_y, x, self.m_y + self.m_h, 104);
                x += unit;
            }
            let mut start = self.m_y;
            let rem = (start.wrapping_sub(g.level.bmaporgy)) % unit;
            if rem != 0 {
                start += unit - rem;
            }
            let end = self.m_y + self.m_h;
            let mut y = start;
            while y < end {
                self.mline(cv, self.m_x, y, self.m_x + self.m_w, y, 104);
                y += unit;
            }
        }
        let allmap = g.players[pn].powers[PW_ALLMAP] != 0;
        let ch = self.cheating != 0;
        for l in &g.level.lines {
            let color: u8;
            if ch || (l.flags & 256) != 0 {
                if (l.flags & 128) != 0 && !ch {
                    continue;
                }
                match l.backsector {
                    None => color = 176,
                    Some(bs) => {
                        let fs = &g.level.sectors[l.frontsector];
                        let bs = &g.level.sectors[bs];
                        if l.special == 39 {
                            color = 184;
                        } else if l.flags & 32 != 0 {
                            color = 176;
                        } else if fs.floorheight != bs.floorheight {
                            color = 64;
                        } else if fs.ceilingheight != bs.ceilingheight {
                            color = 231;
                        } else if ch {
                            color = 96;
                        } else {
                            continue;
                        }
                    }
                }
            } else if allmap {
                if l.flags & 128 != 0 {
                    continue;
                }
                color = 99;
            } else {
                continue;
            }
            self.mline(cv, l.v1.x, l.v1.y, l.v2.x, l.v2.y, color);
        }
        // players
        if !g.netgame {
            if let Some(mo) = Self::body(g) {
                let shape: &[(i32, i32, i32, i32)] = if self.cheating != 0 { &CHEAT_ARROW } else { &ARROW };
                self.character(cv, shape, mo.angle, 209, mo.x, mo.y);
            }
        } else {
            const COLORS: [u8; 4] = [112, 96, 64, 176];
            for i in 0..MAXPLAYERS {
                if !g.playeringame[i] || (g.deathmatch != 0 && !g.demo.singledemo && i != pn) {
                    continue;
                }
                let p = &g.players[i];
                if let Some(m) = p.mo {
                    let mo = g.mo(m);
                    let c = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
                    self.character(cv, &ARROW, mo.angle, c, mo.x, mo.y);
                }
            }
        }
        if self.cheating == 2 {
            for s in &g.level.sectors {
                let mut t = s.thinglist;
                let mut guard = 0;
                while let Some(id) = t {
                    let m = g.mo(id);
                    self.character(cv, &TRIANGLE, m.angle, 112, m.x, m.y);
                    t = m.snext;
                    guard += 1;
                    if guard > 100000 {
                        break;
                    }
                }
            }
        }
        cv.put(FW / 2, FH / 2, 96);
        for (i, m) in self.marks.iter().enumerate() {
            if let Some((x, y)) = m {
                let fx = self.cx(*x);
                let fy = self.cy(*y);
                if (0..=FW - 5).contains(&fx) && (0..=FH - 6).contains(&fy) {
                    cv.named(g, fx, fy, &format!("AMMNUM{}", i));
                }
            }
        }
    }
}
