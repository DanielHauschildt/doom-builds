//! Chapter 10 §3 — automap.
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::input::*;
use crate::level::*;

const F_W: i32 = 320;
const F_H: i32 = 168;
const MAXINT: i32 = i32::MAX;

const PLAYER_ARROW: [(i32, i32, i32, i32); 7] = [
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

const THING_TRIANGLE: [(i32, i32, i32, i32); 3] = [
    (-524288, -734000, 1048576, 0),
    (1048576, 0, -524288, 734000),
    (-524288, 734000, -524288, -734000),
];

pub struct State {
    m_x: Fixed, m_y: Fixed, m_w: Fixed, m_h: Fixed,
    min_x: Fixed, min_y: Fixed, max_x: Fixed, max_y: Fixed,
    old_m_x: Fixed, old_m_y: Fixed, old_m_w: Fixed, old_m_h: Fixed,
    min_scale_mtof: Fixed, max_scale_mtof: Fixed,
    scale_mtof: Fixed, scale_ftom: Fixed,
    pan_x: Fixed, pan_y: Fixed,
    mtof_zoommul: Fixed, ftom_zoommul: Fixed,
    oldloc_x: Fixed, oldloc_y: Fixed,
    pub followplayer: bool,
    pub grid: bool,
    /// Cheat state 0, 1 or 2.
    pub cheating: i32,
    pub bigstate: bool,
    marks: [(Fixed, Fixed); 10],
    markpointnum: usize,
    plr: usize,
    lastlevel: i32,
    lastepisode: i32,
    stopped: bool,
    /// Set when the automap opens: the status bar must be drawn completely (§3.2 step 3). The status bar clears it.
    pub opened_notify: bool,
}

impl Default for State {
    fn default() -> State {
        State {
            m_x: 0, m_y: 0, m_w: 0, m_h: 0, min_x: 0, min_y: 0, max_x: 0, max_y: 0,
            old_m_x: 0, old_m_y: 0, old_m_w: 0, old_m_h: 0, min_scale_mtof: 0, max_scale_mtof: 0,
            scale_mtof: 0x10000, scale_ftom: 0x10000, pan_x: 0, pan_y: 0,
            mtof_zoommul: FRACUNIT, ftom_zoommul: FRACUNIT, oldloc_x: MAXINT, oldloc_y: 0,
            followplayer: true, grid: false, cheating: 0, bigstate: false,
            marks: [(-1, -1); 10], markpointnum: 0, plr: 0, lastlevel: -1, lastepisode: -1,
            stopped: true, opened_notify: false,
        }
    }
}

impl State {
    fn ftom(&self, x: i32) -> Fixed { fixed_mul(x << 16, self.scale_ftom) }
    fn mtof(&self, x: Fixed) -> i32 { fixed_mul(x, self.scale_mtof) >> 16 }
    fn cxmtof(&self, x: Fixed) -> i32 { self.mtof(x.wrapping_sub(self.m_x)) }
    fn cymtof(&self, y: Fixed) -> i32 { F_H - self.mtof(y.wrapping_sub(self.m_y)) }

    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
    }
    fn save_scale_and_loc(&mut self) {
        self.old_m_x = self.m_x;
        self.old_m_y = self.m_y;
        self.old_m_w = self.m_w;
        self.old_m_h = self.m_h;
    }
    fn min_out_window_scale(&mut self) {
        self.scale_mtof = self.min_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn max_out_window_scale(&mut self) {
        self.scale_mtof = self.max_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }
    fn change_window_loc(&mut self) {
        if self.pan_x != 0 || self.pan_y != 0 {
            self.followplayer = false;
            self.oldloc_x = MAXINT;
        }
        self.m_x = self.m_x.wrapping_add(self.pan_x);
        self.m_y = self.m_y.wrapping_add(self.pan_y);
        if self.m_x + self.m_w / 2 > self.max_x { self.m_x = self.max_x - self.m_w / 2; }
        else if self.m_x + self.m_w / 2 < self.min_x { self.m_x = self.min_x - self.m_w / 2; }
        if self.m_y + self.m_h / 2 > self.max_y { self.m_y = self.max_y - self.m_h / 2; }
        else if self.m_y + self.m_h / 2 < self.min_y { self.m_y = self.min_y - self.m_h / 2; }
    }
    fn clear_marks(&mut self) {
        self.marks = [(-1, -1); 10];
        self.markpointnum = 0;
    }
}

impl Game {
    fn am_level_init(&mut self) {
        let mut am = std::mem::take(&mut self.ui.am);
        am.clear_marks();
        am.min_x = MAXINT;
        am.min_y = MAXINT;
        am.max_x = -MAXINT;
        am.max_y = -MAXINT;
        for v in &self.level.vertexes {
            if v.x < am.min_x { am.min_x = v.x; } else if v.x > am.max_x { am.max_x = v.x; }
            if v.y < am.min_y { am.min_y = v.y; } else if v.y > am.max_y { am.max_y = v.y; }
        }
        let max_w = am.max_x.wrapping_sub(am.min_x);
        let max_h = am.max_y.wrapping_sub(am.min_y);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        am.min_scale_mtof = if a < b { a } else { b };
        am.max_scale_mtof = fixed_div(F_H << FRACBITS, 2 * 16 * FRACUNIT);
        am.scale_mtof = fixed_div(am.min_scale_mtof, 45875);
        if am.scale_mtof > am.max_scale_mtof { am.scale_mtof = am.min_scale_mtof; }
        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
        self.ui.am = am;
    }

    fn am_plr_pos(&self) -> Option<(Fixed, Fixed)> {
        let m = self.players[self.ui.am.plr].mo?;
        Some((self.mobjs[m].x, self.mobjs[m].y))
    }

    pub fn am_start(&mut self) {
        if !self.ui.am.stopped { self.am_stop(); }
        self.ui.am.stopped = false;
        if self.ui.am.lastlevel != self.gamemap || self.ui.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.ui.am.lastlevel = self.gamemap;
            self.ui.am.lastepisode = self.gameepisode;
        }
        // init variables
        self.automapactive = true;
        let mut pnum = self.consoleplayer;
        if !self.playeringame[pnum] {
            pnum = (0..MAXPLAYERS).find(|&i| self.playeringame[i]).unwrap_or(MAXPLAYERS - 1);
        }
        let am = &mut self.ui.am;
        am.plr = pnum;
        am.oldloc_x = MAXINT;
        am.pan_x = 0;
        am.pan_y = 0;
        am.ftom_zoommul = FRACUNIT;
        am.mtof_zoommul = FRACUNIT;
        am.m_w = am.ftom(F_W);
        am.m_h = am.ftom(F_H);
        let (px, py) = self.am_plr_pos().unwrap_or((0, 0));
        let am = &mut self.ui.am;
        am.m_x = px.wrapping_sub(am.m_w / 2);
        am.m_y = py.wrapping_sub(am.m_h / 2);
        am.change_window_loc();
        am.save_scale_and_loc();
        am.opened_notify = true;
    }

    pub fn am_stop(&mut self) {
        self.automapactive = false;
        // An original mistake: the cheats get a key with code 0.
        self.st_cheat_responder(0);
        self.ui.am.stopped = true;
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive { return; }
        if self.ui.am.followplayer {
            if let Some((px, py)) = self.am_plr_pos() {
                let am = &mut self.ui.am;
                if am.oldloc_x != px || am.oldloc_y != py {
                    am.m_x = am.ftom(am.mtof(px)).wrapping_sub(am.m_w / 2);
                    am.m_y = am.ftom(am.mtof(py)).wrapping_sub(am.m_h / 2);
                    am.oldloc_x = px;
                    am.oldloc_y = py;
                }
            }
        }
        let am = &mut self.ui.am;
        if am.ftom_zoommul != FRACUNIT {
            am.scale_mtof = fixed_mul(am.scale_mtof, am.mtof_zoommul);
            am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
            if am.scale_mtof < am.min_scale_mtof { am.min_out_window_scale(); }
            else if am.scale_mtof > am.max_scale_mtof { am.max_out_window_scale(); }
            else { am.activate_new_scale(); }
        }
        if am.pan_x != 0 || am.pan_y != 0 { am.change_window_loc(); }
    }

    fn am_message(&mut self, key: &str) {
        let t = self.text(key);
        let p = self.ui.am.plr;
        self.players[p].message = Some(t);
    }

    pub fn am_responder(&mut self, ev: &Event) -> bool {
        let mut rc = false;
        if !self.automapactive {
            if ev.ty == EvType::KeyDown && ev.data1 == KEY_TAB {
                self.am_start();
                self.viewactive = false;
                self.automap_hides_view = true;
                rc = true;
            }
        } else if ev.ty == EvType::KeyDown {
            rc = true;
            let k = ev.data1;
            let follow = self.ui.am.followplayer;
            match k {
                KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => {
                    if !follow {
                        let am = &mut self.ui.am;
                        let inc = am.ftom(4);
                        match k {
                            KEY_RIGHTARROW => am.pan_x = inc,
                            KEY_LEFTARROW => am.pan_x = -inc,
                            KEY_UPARROW => am.pan_y = inc,
                            _ => am.pan_y = -inc,
                        }
                    } else {
                        rc = false;
                    }
                }
                KEY_MINUS => { self.ui.am.mtof_zoommul = 64250; self.ui.am.ftom_zoommul = 66846; }
                KEY_EQUALS => { self.ui.am.mtof_zoommul = 66846; self.ui.am.ftom_zoommul = 64250; }
                KEY_TAB => {
                    self.ui.am.bigstate = false;
                    self.viewactive = true;
                    self.automap_hides_view = false;
                    self.am_stop();
                }
                0x30 => {
                    let am = &mut self.ui.am;
                    am.bigstate = !am.bigstate;
                    if am.bigstate {
                        am.save_scale_and_loc();
                        am.min_out_window_scale();
                    } else {
                        am.m_w = am.old_m_w;
                        am.m_h = am.old_m_h;
                        if !am.followplayer {
                            am.m_x = am.old_m_x;
                            am.m_y = am.old_m_y;
                        } else {
                            let (px, py) = self.am_plr_pos().unwrap_or((0, 0));
                            let am = &mut self.ui.am;
                            am.m_x = px.wrapping_sub(am.m_w / 2);
                            am.m_y = py.wrapping_sub(am.m_h / 2);
                        }
                        let am = &mut self.ui.am;
                        am.scale_mtof = fixed_div(F_W << FRACBITS, am.m_w);
                        am.scale_ftom = fixed_div(FRACUNIT, am.scale_mtof);
                    }
                }
                0x66 => {
                    self.ui.am.followplayer = !self.ui.am.followplayer;
                    self.ui.am.oldloc_x = MAXINT;
                    self.am_message(if self.ui.am.followplayer { "follow mode on" } else { "follow mode off" });
                }
                0x67 => {
                    self.ui.am.grid = !self.ui.am.grid;
                    self.am_message(if self.ui.am.grid { "grid on" } else { "grid off" });
                }
                0x6d => {
                    let n = self.ui.am.markpointnum;
                    let t = format!("{} {}", self.text("marked spot"), n);
                    let p = self.ui.am.plr;
                    self.players[p].message = Some(t);
                    let am = &mut self.ui.am;
                    am.marks[n] = (am.m_x.wrapping_add(am.m_w / 2), am.m_y.wrapping_add(am.m_h / 2));
                    am.markpointnum = (n + 1) % 10;
                }
                0x63 => {
                    self.ui.am.clear_marks();
                    self.am_message("marks cleared");
                }
                _ => { rc = false; }
            }
            if self.deathmatch == 0 && self.cheat_check("iddt", k).is_some() {
                rc = false;
                self.ui.am.cheating = (self.ui.am.cheating + 1) % 3;
            }
        } else if ev.ty == EvType::KeyUp {
            rc = false;
            let am = &mut self.ui.am;
            match ev.data1 {
                KEY_RIGHTARROW | KEY_LEFTARROW => { if !am.followplayer { am.pan_x = 0; } }
                KEY_UPARROW | KEY_DOWNARROW => { if !am.followplayer { am.pan_y = 0; } }
                KEY_MINUS | KEY_EQUALS => { am.mtof_zoommul = FRACUNIT; am.ftom_zoommul = FRACUNIT; }
                _ => {}
            }
        }
        rc
    }

    // ---------------- drawing (§3.5 to §3.7) ----------------

    /// Cuts the line to the window (§3.7 steps 1 to 3); None if it isn't drawn.
    fn am_clip(&self, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed) -> Option<(i32, i32, i32, i32)> {
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let am = &self.ui.am;
        let m_x2 = am.m_x.wrapping_add(am.m_w);
        let m_y2 = am.m_y.wrapping_add(am.m_h);
        let mut o1 = 0;
        let mut o2 = 0;
        if ay > m_y2 { o1 = TOP; } else if ay < am.m_y { o1 = BOTTOM; }
        if by > m_y2 { o2 = TOP; } else if by < am.m_y { o2 = BOTTOM; }
        if o1 & o2 != 0 { return None; }
        if ax < am.m_x { o1 |= LEFT; } else if ax > m_x2 { o1 |= RIGHT; }
        if bx < am.m_x { o2 |= LEFT; } else if bx > m_x2 { o2 |= RIGHT; }
        if o1 & o2 != 0 { return None; }
        let (mut fax, mut fay, mut fbx, mut fby) = (am.cxmtof(ax), am.cymtof(ay), am.cxmtof(bx), am.cymtof(by));
        let outcode = |x: i32, y: i32| -> i32 {
            let mut oc = 0;
            if y < 0 { oc |= TOP; } else if y >= F_H { oc |= BOTTOM; }
            if x < 0 { oc |= LEFT; } else if x >= F_W { oc |= RIGHT; }
            oc
        };
        o1 = outcode(fax, fay);
        o2 = outcode(fbx, fby);
        if o1 & o2 != 0 { return None; }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let (tx, ty);
            if outside & TOP != 0 {
                let dy = fay.wrapping_sub(fby);
                let dx = fbx.wrapping_sub(fax);
                if dy == 0 { return None; }
                tx = fax.wrapping_add(dx.wrapping_mul(fay) / dy);
                ty = 0;
            } else if outside & BOTTOM != 0 {
                let dy = fay.wrapping_sub(fby);
                let dx = fbx.wrapping_sub(fax);
                if dy == 0 { return None; }
                tx = fax.wrapping_add(dx.wrapping_mul(fay - F_H) / dy);
                ty = F_H - 1;
            } else if outside & RIGHT != 0 {
                let dy = fby.wrapping_sub(fay);
                let dx = fbx.wrapping_sub(fax);
                if dx == 0 { return None; }
                ty = fay.wrapping_add(dy.wrapping_mul(F_W - 1 - fax) / dx);
                tx = F_W - 1;
            } else {
                let dy = fby.wrapping_sub(fay);
                let dx = fbx.wrapping_sub(fax);
                if dx == 0 { return None; }
                ty = fay.wrapping_add(dy.wrapping_mul(-fax) / dx);
                tx = 0;
            }
            if outside == o1 {
                fax = tx; fay = ty;
                o1 = outcode(fax, fay);
            } else {
                fbx = tx; fby = ty;
                o2 = outcode(fbx, fby);
            }
            if o1 & o2 != 0 { return None; }
        }
        Some((fax, fay, fbx, fby))
    }

    fn am_draw_mline(&mut self, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, color: u8) {
        let Some((x0, y0, x1, y1)) = self.am_clip(ax, ay, bx, by) else { return; };
        let scr = &mut self.video.screen;
        let mut put = |x: i32, y: i32| {
            if (0..F_W).contains(&x) && (0..F_H).contains(&y) { scr[(y * F_W + x) as usize] = color; }
        };
        let dx = x1 - x0;
        let ax2 = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = y1 - y0;
        let ay2 = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = (x0, y0);
        if ax2 > ay2 {
            let mut d = ay2 - ax2 / 2;
            loop {
                put(x, y);
                if x == x1 { return; }
                if d >= 0 { y += sy; d -= ax2; }
                x += sx;
                d += ay2;
            }
        } else {
            let mut d = ax2 - ay2 / 2;
            loop {
                put(x, y);
                if y == y1 { return; }
                if d >= 0 { x += sx; d -= ay2; }
                y += sy;
                d += ax2;
            }
        }
    }

    fn am_draw_character(&mut self, shape: &[(i32, i32, i32, i32)], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let fi = fineidx(angle);
        let (c, s) = (finecosine(fi), finesine(fi));
        for &(ax, ay, bx, by) in shape {
            let rot = |px: Fixed, py: Fixed| -> (Fixed, Fixed) {
                if angle == 0 { return (px, py); }
                (fixed_mul(px, c).wrapping_sub(fixed_mul(py, s)), fixed_mul(px, s).wrapping_add(fixed_mul(py, c)))
            };
            let (ax, ay) = rot(ax, ay);
            let (bx, by) = rot(bx, by);
            self.am_draw_mline(ax.wrapping_add(x), ay.wrapping_add(y), bx.wrapping_add(x), by.wrapping_add(y), color);
        }
    }

    pub fn am_drawer(&mut self) {
        if !self.automapactive { return; }
        // 1. background
        for p in &mut self.video.screen[..(F_W * F_H) as usize] { *p = 0; }
        let (m_x, m_y, m_w, m_h) = (self.ui.am.m_x, self.ui.am.m_y, self.ui.am.m_w, self.ui.am.m_h);
        // 2. grid
        if self.ui.am.grid {
            const BLOCK: i32 = 128 << FRACBITS;
            let mut start = m_x;
            let r = m_x.wrapping_sub(self.level.bmaporgx) % BLOCK;
            if r != 0 { start = start.wrapping_add(BLOCK - r); }
            let end = m_x.wrapping_add(m_w);
            let mut x = start;
            while x < end {
                self.am_draw_mline(x, m_y, x, m_y.wrapping_add(m_h), 104);
                x = x.wrapping_add(BLOCK);
                if x < start { break; }
            }
            let mut start = m_y;
            let r = m_y.wrapping_sub(self.level.bmaporgy) % BLOCK;
            if r != 0 { start = start.wrapping_add(BLOCK - r); }
            let end = m_y.wrapping_add(m_h);
            let mut y = start;
            while y < end {
                self.am_draw_mline(m_x, y, m_x.wrapping_add(m_w), y, 104);
                y = y.wrapping_add(BLOCK);
                if y < start { break; }
            }
        }
        // 3. lines
        let cheating = self.ui.am.cheating;
        let plr = self.ui.am.plr;
        let allmap = self.players[plr].powers[PW_ALLMAP] != 0;
        for i in 0..self.level.lines.len() {
            let l = &self.level.lines[i];
            let color: Option<u8> = if cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && cheating == 0 { None }
                else if let Some(back) = l.backsector {
                    let front = l.frontsector.unwrap_or(back);
                    let (fs, bs) = (&self.level.sectors[front], &self.level.sectors[back]);
                    if l.special == 39 { Some(184) }
                    else if l.flags & ML_SECRET != 0 { Some(176) }
                    else if bs.floorheight != fs.floorheight { Some(64) }
                    else if bs.ceilingheight != fs.ceilingheight { Some(231) }
                    else if cheating != 0 { Some(96) }
                    else { None }
                } else { Some(176) }
            } else if allmap {
                if l.flags & ML_DONTDRAW == 0 { Some(99) } else { None }
            } else { None };
            if let Some(c) = color {
                let (v1, v2) = (l.v1, l.v2);
                self.am_draw_mline(v1.x, v1.y, v2.x, v2.y, c);
            }
        }
        // 4. players
        if !self.netgame {
            if let Some(m) = self.players[plr].mo {
                let (a, x, y) = (self.mobjs[m].angle, self.mobjs[m].x, self.mobjs[m].y);
                if cheating != 0 { self.am_draw_character(&CHEAT_ARROW, a, 209, x, y); }
                else { self.am_draw_character(&PLAYER_ARROW, a, 209, x, y); }
            }
        } else {
            const COLORS: [u8; 4] = [112, 96, 64, 176];
            for i in 0..MAXPLAYERS {
                if self.deathmatch != 0 && !self.singledemo && i != plr { continue; }
                if !self.playeringame[i] { continue; }
                let Some(m) = self.players[i].mo else { continue; };
                let color = if self.players[i].powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
                let (a, x, y) = (self.mobjs[m].angle, self.mobjs[m].x, self.mobjs[m].y);
                self.am_draw_character(&PLAYER_ARROW, a, color, x, y);
            }
        }
        // 5. things
        if cheating == 2 {
            for s in 0..self.level.numsectors {
                let mut t = self.level.sectors[s].thinglist;
                let mut guard = 0;
                while let Some(m) = t {
                    let (a, x, y) = (self.mobjs[m].angle, self.mobjs[m].x, self.mobjs[m].y);
                    self.am_draw_character(&THING_TRIANGLE, a, 112, x, y);
                    t = self.mobjs[m].snext;
                    guard += 1;
                    if guard > 100000 { break; }
                }
            }
        }
        // 6. crosshair
        self.video.screen[((F_W * (F_H + 1)) / 2) as usize] = 96;
        // 7. marks
        for i in 0..10 {
            let (mx, my) = self.ui.am.marks[i];
            if mx == -1 { continue; }
            let fx = self.ui.am.cxmtof(mx);
            let fy = self.ui.am.cymtof(my);
            if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                self.draw_patch_name(fx, fy, &format!("AMMNUM{}", i));
            }
        }
    }
}
