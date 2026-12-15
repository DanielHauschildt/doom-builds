// Automap (am_map.c), spec ch10 §10.3
use crate::defs::*;
use crate::game::*;

const F_W: i32 = 320;
const F_H: i32 = 168;
const M_ZOOMIN: i32 = 66846;
const M_ZOOMOUT: i32 = 64250;
const PLAYERRADIUS: i32 = 16 * FRACUNIT;

pub const KEY_TAB: i32 = 9;
pub const KEY_RIGHTARROW: i32 = 0xae;
pub const KEY_LEFTARROW: i32 = 0xac;
pub const KEY_UPARROW: i32 = 0xad;
pub const KEY_DOWNARROW: i32 = 0xaf;

#[derive(Clone, Debug)]
pub struct AmState {
    pub stopped: bool,
    pub lastlevel: i32, pub lastepisode: i32,
    pub m_x: i32, pub m_y: i32, pub m_w: i32, pub m_h: i32, pub m_x2: i32, pub m_y2: i32,
    pub old_m_x: i32, pub old_m_y: i32, pub old_m_w: i32, pub old_m_h: i32,
    pub min_x: i32, pub min_y: i32, pub max_x: i32, pub max_y: i32,
    pub min_scale_mtof: i32, pub max_scale_mtof: i32,
    pub scale_mtof: i32, pub scale_ftom: i32,
    pub mtof_zoommul: i32, pub ftom_zoommul: i32,
    pub paninc: (i32, i32),
    pub f_oldloc: (i32, i32),
    pub followplayer: bool,
    pub grid: bool,
    pub cheating: i32,
    pub bigstate: bool,
    pub markpoints: [(i32, i32); 10],
    pub markpointnum: usize,
    pub amclock: i32,
    pub plr: usize,
    pub cheat_pos: usize,
}

impl Default for AmState {
    fn default() -> Self {
        AmState {
            stopped: true, lastlevel: -1, lastepisode: -1,
            m_x: 0, m_y: 0, m_w: 0, m_h: 0, m_x2: 0, m_y2: 0, old_m_x: 0, old_m_y: 0, old_m_w: 0, old_m_h: 0,
            min_x: 0, min_y: 0, max_x: 0, max_y: 0, min_scale_mtof: 0, max_scale_mtof: 0,
            scale_mtof: 13107, scale_ftom: fixed_div(FRACUNIT, 13107), mtof_zoommul: FRACUNIT, ftom_zoommul: FRACUNIT,
            paninc: (0, 0), f_oldloc: (MAXINT, 0), followplayer: true, grid: false, cheating: 0, bigstate: false,
            markpoints: [(-1, 0); 10], markpointnum: 0, amclock: 0, plr: 0, cheat_pos: 0,
        }
    }
}

impl AmState {
    #[inline] pub fn mtof(&self, x: i32) -> i32 { fixed_mul(x, self.scale_mtof) >> 16 }
    #[inline] pub fn ftom(&self, x: i32) -> i32 { fixed_mul(x << 16, self.scale_ftom) }
    #[inline] pub fn cxmtof(&self, x: i32) -> i32 { self.mtof(x.wrapping_sub(self.m_x)) }
    #[inline] pub fn cymtof(&self, y: i32) -> i32 { F_H - self.mtof(y.wrapping_sub(self.m_y)) }
    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2; self.m_y += self.m_h / 2;
        self.m_w = self.ftom(F_W); self.m_h = self.ftom(F_H);
        self.m_x -= self.m_w / 2; self.m_y -= self.m_h / 2;
        self.m_x2 = self.m_x + self.m_w; self.m_y2 = self.m_y + self.m_h;
    }
    fn min_out(&mut self) { self.scale_mtof = self.min_scale_mtof; self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof); self.activate_new_scale(); }
    fn max_out(&mut self) { self.scale_mtof = self.max_scale_mtof; self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof); self.activate_new_scale(); }
    fn change_window_loc(&mut self) {
        if self.paninc.0 != 0 || self.paninc.1 != 0 { self.followplayer = false; self.f_oldloc.0 = MAXINT; }
        self.m_x += self.paninc.0; self.m_y += self.paninc.1;
        if self.m_x + self.m_w / 2 > self.max_x { self.m_x = self.max_x - self.m_w / 2; }
        else if self.m_x + self.m_w / 2 < self.min_x { self.m_x = self.min_x - self.m_w / 2; }
        if self.m_y + self.m_h / 2 > self.max_y { self.m_y = self.max_y - self.m_h / 2; }
        else if self.m_y + self.m_h / 2 < self.min_y { self.m_y = self.min_y - self.m_h / 2; }
        self.m_x2 = self.m_x + self.m_w; self.m_y2 = self.m_y + self.m_h;
    }
}

impl Game {
    fn am_level_init(&mut self) {
        let a = &mut self.am;
        a.markpoints = [(-1, 0); 10];
        a.markpointnum = 0;
        a.min_x = MAXINT; a.min_y = MAXINT; a.max_x = -MAXINT; a.max_y = -MAXINT;
        for &(x, y) in &self.vertexes {
            if x < a.min_x { a.min_x = x; } else if x > a.max_x { a.max_x = x; }
            if y < a.min_y { a.min_y = y; } else if y > a.max_y { a.max_y = y; }
        }
        let max_w = a.max_x.wrapping_sub(a.min_x);
        let max_h = a.max_y.wrapping_sub(a.min_y);
        let aa = fixed_div(F_W << 16, max_w);
        let bb = fixed_div(F_H << 16, max_h);
        a.min_scale_mtof = if aa < bb { aa } else { bb };
        a.max_scale_mtof = fixed_div(F_H << 16, 2 * PLAYERRADIUS);
        a.scale_mtof = fixed_div(a.min_scale_mtof, 45875);
        if a.scale_mtof > a.max_scale_mtof { a.scale_mtof = a.min_scale_mtof; }
        a.scale_ftom = fixed_div(FRACUNIT, a.scale_mtof);
    }

    pub fn am_start(&mut self) {
        if !self.am.stopped { self.am_stop(); }
        self.am.stopped = false;
        if self.am.lastlevel != self.gamemap || self.am.lastepisode != self.gameepisode {
            self.am_level_init();
            self.am.lastlevel = self.gamemap;
            self.am.lastepisode = self.gameepisode;
        }
        // AM_initVariables
        self.automapactive = true;
        let a = &mut self.am;
        a.f_oldloc.0 = MAXINT;
        a.amclock = 0;
        a.paninc = (0, 0);
        a.ftom_zoommul = FRACUNIT; a.mtof_zoommul = FRACUNIT;
        a.m_w = a.ftom(F_W); a.m_h = a.ftom(F_H);
        let mut plr = self.consoleplayer;
        if !self.playeringame[plr] { plr = (0..MAXPLAYERS).find(|&i| self.playeringame[i]).unwrap_or(0); }
        a.plr = plr;
        if let Some(mo) = self.players[plr].mo {
            a.m_x = self.mobjs[mo].x.wrapping_sub(a.m_w / 2);
            a.m_y = self.mobjs[mo].y.wrapping_sub(a.m_h / 2);
        }
        a.change_window_loc();
        a.old_m_x = a.m_x; a.old_m_y = a.m_y; a.old_m_w = a.m_w; a.old_m_h = a.m_h;
        self.st.firsttime = true; // AM_MSGENTERED
    }

    pub fn am_stop(&mut self) {
        self.automapactive = false;
        self.am.stopped = true;
        // malformed AM_MSGEXITED event: a keydown of code 1 for the cheat matchers
        self.st_cheat_key(1);
    }

    /// AM_Responder; returns true if the key was eaten
    pub fn am_responder(&mut self, down: bool, key: i32) -> bool {
        if !self.automapactive {
            if down && key == KEY_TAB { self.am_start(); self.viewactive = false; return true; }
            return false;
        }
        let pn = self.am.plr;
        if down {
            let mut rc = true;
            let pan = self.am.ftom(4);
            match key {
                KEY_RIGHTARROW => if !self.am.followplayer { self.am.paninc.0 = pan } else { rc = false },
                KEY_LEFTARROW => if !self.am.followplayer { self.am.paninc.0 = -pan } else { rc = false },
                KEY_UPARROW => if !self.am.followplayer { self.am.paninc.1 = pan } else { rc = false },
                KEY_DOWNARROW => if !self.am.followplayer { self.am.paninc.1 = -pan } else { rc = false },
                0x2d => { self.am.mtof_zoommul = M_ZOOMOUT; self.am.ftom_zoommul = M_ZOOMIN; }
                0x3d => { self.am.mtof_zoommul = M_ZOOMIN; self.am.ftom_zoommul = M_ZOOMOUT; }
                KEY_TAB => { self.am.bigstate = false; self.viewactive = true; self.am_stop(); }
                0x30 => {
                    self.am.bigstate = !self.am.bigstate;
                    let a = &mut self.am;
                    if a.bigstate {
                        a.old_m_x = a.m_x; a.old_m_y = a.m_y; a.old_m_w = a.m_w; a.old_m_h = a.m_h;
                        a.min_out();
                    } else {
                        a.m_w = a.old_m_w; a.m_h = a.old_m_h;
                        if !a.followplayer { a.m_x = a.old_m_x; a.m_y = a.old_m_y; }
                        else if let Some(mo) = self.players[pn].mo {
                            a.m_x = self.mobjs[mo].x.wrapping_sub(a.m_w / 2);
                            a.m_y = self.mobjs[mo].y.wrapping_sub(a.m_h / 2);
                        }
                        a.m_x2 = a.m_x + a.m_w; a.m_y2 = a.m_y + a.m_h;
                        a.scale_mtof = fixed_div(F_W << 16, a.m_w);
                        a.scale_ftom = fixed_div(FRACUNIT, a.scale_mtof);
                    }
                }
                0x66 => {
                    self.am.followplayer = !self.am.followplayer;
                    self.am.f_oldloc.0 = MAXINT;
                    let m = self.text(if self.am.followplayer { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" });
                    self.players[pn].message = Some(m);
                }
                0x67 => {
                    self.am.grid = !self.am.grid;
                    let m = self.text(if self.am.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" });
                    self.players[pn].message = Some(m);
                }
                0x6d => {
                    let m = format!("{} {}", self.text("AMSTR_MARKEDSPOT"), self.am.markpointnum);
                    self.players[pn].message = Some(m);
                    let a = &mut self.am;
                    a.markpoints[a.markpointnum] = (a.m_x + a.m_w / 2, a.m_y + a.m_h / 2);
                    a.markpointnum = (a.markpointnum + 1) % 10;
                }
                0x63 => {
                    self.am.markpoints = [(-1, 0); 10];
                    self.am.markpointnum = 0;
                    self.players[pn].message = Some(self.text("AMSTR_MARKSCLEARED"));
                }
                _ => rc = false,
            }
            if self.deathmatch == 0 && self.am_check_iddt(key) {
                rc = false;
                self.am.cheating = (self.am.cheating + 1) % 3;
            }
            return rc;
        }
        match key {
            KEY_RIGHTARROW | KEY_LEFTARROW => if !self.am.followplayer { self.am.paninc.0 = 0 },
            KEY_UPARROW | KEY_DOWNARROW => if !self.am.followplayer { self.am.paninc.1 = 0 },
            0x2d | 0x3d => { self.am.mtof_zoommul = FRACUNIT; self.am.ftom_zoommul = FRACUNIT; }
            _ => {}
        }
        false
    }

    fn am_check_iddt(&mut self, key: i32) -> bool {
        const SEQ: &[u8] = b"iddt";
        let k = (key & 0xff) as u8;
        if k == SEQ[self.am.cheat_pos] { self.am.cheat_pos += 1; } else { self.am.cheat_pos = 0; }
        if self.am.cheat_pos == SEQ.len() { self.am.cheat_pos = 0; return true; }
        false
    }

    pub fn am_ticker(&mut self) {
        if !self.automapactive { return; }
        self.am.amclock += 1;
        if self.am.followplayer {
            if let Some(mo) = self.players[self.am.plr].mo {
                let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
                let a = &mut self.am;
                if a.f_oldloc != (x, y) {
                    a.m_x = a.ftom(a.mtof(x)) - a.m_w / 2;
                    a.m_y = a.ftom(a.mtof(y)) - a.m_h / 2;
                    a.m_x2 = a.m_x + a.m_w; a.m_y2 = a.m_y + a.m_h;
                    a.f_oldloc = (x, y);
                }
            }
        }
        let a = &mut self.am;
        if a.ftom_zoommul != FRACUNIT {
            a.scale_mtof = fixed_mul(a.scale_mtof, a.mtof_zoommul);
            a.scale_ftom = fixed_div(FRACUNIT, a.scale_mtof);
            if a.scale_mtof < a.min_scale_mtof { a.min_out(); }
            else if a.scale_mtof > a.max_scale_mtof { a.max_out(); }
            else { a.activate_new_scale(); }
        }
        if a.paninc.0 != 0 || a.paninc.1 != 0 { a.change_window_loc(); }
    }
}

impl Game {
    pub fn r_level_init(&mut self) {}
}

// ---------------- drawing ----------------
const R: i32 = (8 * PLAYERRADIUS) / 7;
fn player_arrow() -> Vec<((i32, i32), (i32, i32))> {
    vec![
        ((-R + R / 8, 0), (R, 0)),
        ((R, 0), (R - R / 2, R / 4)),
        ((R, 0), (R - R / 2, -R / 4)),
        ((-R + R / 8, 0), (-R - R / 8, R / 4)),
        ((-R + R / 8, 0), (-R - R / 8, -R / 4)),
        ((-R + 3 * R / 8, 0), (-R + R / 8, R / 4)),
        ((-R + 3 * R / 8, 0), (-R + R / 8, -R / 4)),
    ]
}
fn cheat_player_arrow() -> Vec<((i32, i32), (i32, i32))> {
    vec![
        ((-R + R / 8, 0), (R, 0)),
        ((R, 0), (R - R / 2, R / 6)),
        ((R, 0), (R - R / 2, -R / 6)),
        ((-R + R / 8, 0), (-R - R / 8, R / 6)),
        ((-R + R / 8, 0), (-R - R / 8, -R / 6)),
        ((-R + 3 * R / 8, 0), (-R + R / 8, R / 6)),
        ((-R + 3 * R / 8, 0), (-R + R / 8, -R / 6)),
        ((-R / 2, 0), (-R / 2, -R / 6)),
        ((-R / 2, -R / 6), (-R / 2 + R / 6, -R / 6)),
        ((-R / 2 + R / 6, -R / 6), (-R / 2 + R / 6, R / 4)),
        ((-R / 6, 0), (-R / 6, -R / 6)),
        ((-R / 6, -R / 6), (0, -R / 6)),
        ((0, -R / 6), (0, R / 4)),
        ((R / 6, R / 4), (R / 6, -R / 7)),
        ((R / 6, -R / 7), (R / 6 + R / 32, -R / 7 - R / 32)),
        ((R / 6 + R / 32, -R / 7 - R / 32), (R / 6 + R / 10, -R / 7)),
    ]
}
const THINTRIANGLE: [((i32, i32), (i32, i32)); 3] = [
    ((-32768, -45875), (65536, 0)),
    ((65536, 0), (-32768, 45875)),
    ((-32768, 45875), (-32768, -45875)),
];

const LEFT: i32 = 1;
const RIGHT: i32 = 2;
const BOTTOM: i32 = 4;
const TOP: i32 = 8;

fn draw_mline(scr: &mut [u8], a: &AmState, p1: (i32, i32), p2: (i32, i32), color: u8) {
    // AM_clipMline
    let oc_m = |p: (i32, i32)| -> i32 { if p.1 > a.m_y2 { TOP } else if p.1 < a.m_y { BOTTOM } else { 0 } };
    let mut oc1 = oc_m(p1);
    let mut oc2 = oc_m(p2);
    if oc1 & oc2 != 0 { return; }
    let oc_x = |p: (i32, i32)| -> i32 { if p.0 < a.m_x { LEFT } else if p.0 > a.m_x2 { RIGHT } else { 0 } };
    oc1 |= oc_x(p1);
    oc2 |= oc_x(p2);
    if oc1 & oc2 != 0 { return; }
    let mut fa = (a.cxmtof(p1.0), a.cymtof(p1.1));
    let mut fb = (a.cxmtof(p2.0), a.cymtof(p2.1));
    let outcode = |p: (i32, i32)| -> i32 {
        (if p.1 < 0 { TOP } else if p.1 >= F_H { BOTTOM } else { 0 }) | (if p.0 < 0 { LEFT } else if p.0 >= F_W { RIGHT } else { 0 })
    };
    oc1 = outcode(fa);
    oc2 = outcode(fb);
    if oc1 & oc2 != 0 { return; }
    while oc1 | oc2 != 0 {
        let outside = if oc1 != 0 { oc1 } else { oc2 };
        let t;
        if outside & TOP != 0 {
            let dy = fa.1 - fb.1; let dx = fb.0 - fa.0;
            if dy == 0 { return; }
            t = (fa.0 + (dx.wrapping_mul(fa.1)) / dy, 0);
        } else if outside & BOTTOM != 0 {
            let dy = fa.1 - fb.1; let dx = fb.0 - fa.0;
            if dy == 0 { return; }
            t = (fa.0 + (dx.wrapping_mul(fa.1 - F_H)) / dy, F_H - 1);
        } else if outside & RIGHT != 0 {
            let dy = fb.1 - fa.1; let dx = fb.0 - fa.0;
            if dx == 0 { return; }
            t = (F_W - 1, fa.1 + (dy.wrapping_mul(F_W - 1 - fa.0)) / dx);
        } else {
            let dy = fb.1 - fa.1; let dx = fb.0 - fa.0;
            if dx == 0 { return; }
            t = (0, fa.1 + (dy.wrapping_mul(-fa.0)) / dx);
        }
        if outside == oc1 { fa = t; oc1 = outcode(fa); } else { fb = t; oc2 = outcode(fb); }
        if oc1 & oc2 != 0 { return; }
    }
    // AM_drawFline
    let inb = |p: (i32, i32)| p.0 >= 0 && p.0 < F_W && p.1 >= 0 && p.1 < F_H;
    if !inb(fa) || !inb(fb) { return; }
    let dx = fb.0 - fa.0; let ax = 2 * dx.abs(); let sx = if dx < 0 { -1 } else { 1 };
    let dy = fb.1 - fa.1; let ay = 2 * dy.abs(); let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = fa;
    if ax > ay {
        let mut d = ay - ax / 2;
        loop {
            scr[(y * F_W + x) as usize] = color;
            if x == fb.0 { return; }
            if d >= 0 { y += sy; d -= ax; }
            x += sx; d += ay;
        }
    } else {
        let mut d = ax - ay / 2;
        loop {
            scr[(y * F_W + x) as usize] = color;
            if y == fb.1 { return; }
            if d >= 0 { x += sx; d -= ay; }
            y += sy; d += ax;
        }
    }
}

fn draw_line_character(scr: &mut [u8], a: &AmState, lines: &[((i32, i32), (i32, i32))], scale: i32, angle: u32, color: u8, x: i32, y: i32) {
    let xf = |p: (i32, i32)| -> (i32, i32) {
        let (mut px, mut py) = p;
        if scale != 0 { px = fixed_mul(scale, px); py = fixed_mul(scale, py); }
        if angle != 0 {
            let f = (angle >> 19) as usize;
            let nx = fixed_mul(px, finecosine(f)).wrapping_sub(fixed_mul(py, finesine(f)));
            let ny = fixed_mul(px, finesine(f)).wrapping_add(fixed_mul(py, finecosine(f)));
            px = nx; py = ny;
        }
        (px.wrapping_add(x), py.wrapping_add(y))
    };
    for &(p1, p2) in lines { draw_mline(scr, a, xf(p1), xf(p2), color); }
}

pub fn am_drawer(g: &Game, scr: &mut [u8], marknums: &[Vec<u8>]) {
    if !g.automapactive { return; }
    let a = &g.am;
    for b in scr[..(F_W * F_H) as usize].iter_mut() { *b = 0; }
    if a.grid {
        let bsz = 128 << 16;
        let mut start = a.m_x;
        let r = (start.wrapping_sub(g.bmaporgx)) % bsz;
        if r != 0 { start += bsz - r; }
        let mut x = start;
        while x < a.m_x + a.m_w { draw_mline(scr, a, (x, a.m_y), (x, a.m_y + a.m_h), 104); x += bsz; }
        let mut start = a.m_y;
        let r = (start.wrapping_sub(g.bmaporgy)) % bsz;
        if r != 0 { start += bsz - r; }
        let mut y = start;
        while y < a.m_y + a.m_h { draw_mline(scr, a, (a.m_x, y), (a.m_x + a.m_w, y), 104); y += bsz; }
    }
    let plr = &g.players[a.plr];
    let cheating = a.cheating != 0;
    for l in &g.lines {
        let p1 = g.vertexes[l.v1];
        let p2 = g.vertexes[l.v2];
        if cheating || l.flags & ML_MAPPED != 0 {
            if l.flags & ML_DONTDRAW != 0 && !cheating { continue; }
            let c = match l.backsector {
                None => Some(176),
                Some(b) => {
                    let f = &g.sectors[l.frontsector.unwrap_or(0)];
                    let bk = &g.sectors[b];
                    if l.special == 39 { Some(184) }
                    else if l.flags & ML_SECRET != 0 { Some(176) }
                    else if bk.floorheight != f.floorheight { Some(64) }
                    else if bk.ceilingheight != f.ceilingheight { Some(231) }
                    else if cheating { Some(96) }
                    else { None }
                }
            };
            if let Some(c) = c { draw_mline(scr, a, p1, p2, c); }
        } else if plr.powers[PW_ALLMAP] != 0 {
            if l.flags & ML_DONTDRAW == 0 { draw_mline(scr, a, p1, p2, 99); }
        }
    }
    // players
    if !g.netgame {
        if let Some(mo) = plr.mo {
            let m = &g.mobjs[mo];
            let arrow = if cheating { cheat_player_arrow() } else { player_arrow() };
            draw_line_character(scr, a, &arrow, 0, m.angle, 209, m.x, m.y);
        }
    } else {
        let cols = [112u8, 96, 64, 176];
        for i in 0..MAXPLAYERS {
            let p = &g.players[i];
            if g.deathmatch != 0 && !g.singledemo && i != a.plr { continue; }
            if !g.playeringame[i] { continue; }
            let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { cols[i] };
            if let Some(mo) = p.mo {
                let m = &g.mobjs[mo];
                draw_line_character(scr, a, &player_arrow(), 0, m.angle, color, m.x, m.y);
            }
        }
    }
    if a.cheating == 2 {
        for s in &g.sectors {
            let mut t = s.thinglist;
            while let Some(m) = t {
                let o = &g.mobjs[m];
                draw_line_character(scr, a, &THINTRIANGLE, 16 << 16, o.angle, 112, o.x, o.y);
                t = o.snext;
            }
        }
    }
    scr[((F_W * (F_H + 1)) / 2) as usize] = 96;
    for i in 0..10 {
        let (mx, my) = a.markpoints[i];
        if mx == -1 { continue; }
        let (w, h) = (5, 6);
        let fx = a.cxmtof(mx);
        let fy = a.cymtof(my);
        if fx >= 0 && fx <= F_W - w && fy >= 0 && fy <= F_H - h {
            crate::v_video::draw_patch(scr, fx, fy, &marknums[i]);
        }
    }
}
