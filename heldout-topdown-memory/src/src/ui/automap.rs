//! The automap (am_map), drawn on 320 x 168 of the 320 x 200 screen.

use super::keys::*;
use super::{Event, UiShared};
use crate::game::*;
use crate::render::screen::{Gfx, Screen};

const REDS: u8 = 176;
const GRAYS: u8 = 96;
const BROWNS: u8 = 64;
const YELLOWS: u8 = 231;
const GREENS: u8 = 112;
const WHITE: u8 = 209;
const WALLCOLORS: u8 = REDS;
const WALLRANGE: u8 = 16;
const TSWALLCOLORS: u8 = GRAYS;
const FDWALLCOLORS: u8 = BROWNS;
const CDWALLCOLORS: u8 = YELLOWS;
const THINGCOLORS: u8 = GREENS;
const SECRETWALLCOLORS: u8 = WALLCOLORS;
const GRIDCOLORS: u8 = GRAYS + 8;
const XHAIRCOLORS: u8 = GRAYS;

const F_W: i32 = 320;
const F_H: i32 = 168;
const F_PANINC: i32 = 4;
const M_ZOOMIN: Fixed = (1.02 * FRACUNIT as f64) as Fixed;
const M_ZOOMOUT: Fixed = (FRACUNIT as f64 / 1.02) as Fixed;
const PLAYERRADIUS: Fixed = 16 * FRACUNIT;
const NUMMARKS: usize = 10;

type ML = ((Fixed, Fixed), (Fixed, Fixed));

fn player_arrow() -> Vec<ML> {
    let r = 8 * PLAYERRADIUS / 7;
    vec![
        ((-r + r / 8, 0), (r, 0)),
        ((r, 0), (r - r / 2, r / 4)),
        ((r, 0), (r - r / 2, -r / 4)),
        ((-r + r / 8, 0), (-r - r / 8, r / 4)),
        ((-r + r / 8, 0), (-r - r / 8, -r / 4)),
        ((-r + 3 * r / 8, 0), (-r + r / 8, r / 4)),
        ((-r + 3 * r / 8, 0), (-r + r / 8, -r / 4)),
    ]
}

fn cheat_player_arrow() -> Vec<ML> {
    let r = 8 * PLAYERRADIUS / 7;
    vec![
        ((-r + r / 8, 0), (r, 0)),
        ((r, 0), (r - r / 2, r / 6)),
        ((r, 0), (r - r / 2, -r / 6)),
        ((-r + r / 8, 0), (-r - r / 8, r / 6)),
        ((-r + r / 8, 0), (-r - r / 8, -r / 6)),
        ((-r + 3 * r / 8, 0), (-r + r / 8, r / 6)),
        ((-r + 3 * r / 8, 0), (-r + r / 8, -r / 6)),
        ((-r / 2, 0), (-r / 2, -r / 6)),
        ((-r / 2, -r / 6), (-r / 2 + r / 6, -r / 6)),
        ((-r / 2 + r / 6, -r / 6), (-r / 2 + r / 6, r / 4)),
        ((-r / 6, 0), (-r / 6, -r / 6)),
        ((-r / 6, -r / 6), (0, -r / 6)),
        ((0, -r / 6), (0, r / 4)),
        ((r / 6, r / 4), (r / 6, -r / 7)),
        ((r / 6, -r / 7), (r / 6 + r / 32, -r / 7 - r / 32)),
        ((r / 6 + r / 32, -r / 7 - r / 32), (r / 6 + r / 10, -r / 7)),
    ]
}

fn thin_triangle_guy() -> Vec<ML> {
    let r = FRACUNIT as f64;
    let f = |v: f64| (v * r) as Fixed;
    vec![
        ((f(-0.5), f(-0.7)), (f(1.0), 0)),
        ((f(1.0), 0), (f(-0.5), f(0.7))),
        ((f(-0.5), f(0.7)), (f(-0.5), f(-0.7))),
    ]
}

pub struct Automap {
    pub active: bool,
    /// iddt: 0 off, 1 all lines, 2 lines and things
    pub cheating: i32,
    pub grid: bool,
    pub followplayer: bool,
    stopped: bool,
    lastlevel: i32,
    lastepisode: i32,
    bigstate: bool,
    m_paninc: (Fixed, Fixed),
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    m_x: Fixed,
    m_y: Fixed,
    m_w: Fixed,
    m_h: Fixed,
    min_x: Fixed,
    min_y: Fixed,
    max_x: Fixed,
    max_y: Fixed,
    min_scale_mtof: Fixed,
    max_scale_mtof: Fixed,
    old_m: (Fixed, Fixed, Fixed, Fixed),
    scale_mtof: Fixed,
    scale_ftom: Fixed,
    f_oldloc: (Fixed, Fixed),
    markpoints: [(Fixed, Fixed); NUMMARKS],
    markpointnum: usize,
    plr: usize,
}

impl Default for Automap {
    fn default() -> Self {
        Self::new()
    }
}

impl Automap {
    pub fn new() -> Automap {
        Automap {
            active: false,
            cheating: 0,
            grid: false,
            followplayer: true,
            stopped: true,
            lastlevel: -1,
            lastepisode: -1,
            bigstate: false,
            m_paninc: (0, 0),
            mtof_zoommul: FRACUNIT,
            ftom_zoommul: FRACUNIT,
            m_x: 0,
            m_y: 0,
            m_w: 0,
            m_h: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            min_scale_mtof: FRACUNIT,
            max_scale_mtof: FRACUNIT,
            old_m: (0, 0, 0, 0),
            scale_mtof: (0.2 * FRACUNIT as f64) as Fixed,
            scale_ftom: 0,
            f_oldloc: (i32::MAX, 0),
            markpoints: [(-1, -1); NUMMARKS],
            markpointnum: 0,
            plr: 0,
        }
    }

    fn ftom(&self, x: i32) -> Fixed {
        fixed_mul(x << FRACBITS, self.scale_ftom)
    }
    fn mtof(&self, x: Fixed) -> i32 {
        fixed_mul(x, self.scale_mtof) >> FRACBITS
    }

    /// The iddt cheat (only while the automap is open and not in deathmatch).
    pub fn cheat_iddt(&mut self) {
        self.cheating = (self.cheating + 1) % 3;
    }

    fn find_min_max(&mut self, game: &Game) {
        let mut minx = i32::MAX;
        let mut miny = i32::MAX;
        let mut maxx = -i32::MAX;
        let mut maxy = -i32::MAX;
        for v in &game.level.vertexes {
            minx = minx.min(v.x);
            maxx = maxx.max(v.x);
            miny = miny.min(v.y);
            maxy = maxy.max(v.y);
        }
        if game.level.vertexes.is_empty() {
            minx = 0;
            miny = 0;
            maxx = FRACUNIT;
            maxy = FRACUNIT;
        }
        self.min_x = minx;
        self.min_y = miny;
        self.max_x = maxx;
        self.max_y = maxy;
        let max_w = (maxx - minx).max(1);
        let max_h = (maxy - miny).max(1);
        let a = fixed_div(F_W << FRACBITS, max_w);
        let b = fixed_div(F_H << FRACBITS, max_h);
        self.min_scale_mtof = a.min(b);
        self.max_scale_mtof = fixed_div(F_H << FRACBITS, 2 * PLAYERRADIUS);
    }

    /// AM_LevelInit
    pub fn level_changed(&mut self, game: &Game) {
        self.markpoints = [(-1, -1); NUMMARKS];
        self.markpointnum = 0;
        self.find_min_max(game);
        self.scale_mtof = fixed_div(self.min_scale_mtof, (0.7 * FRACUNIT as f64) as Fixed);
        if self.scale_mtof > self.max_scale_mtof {
            self.scale_mtof = self.min_scale_mtof;
        }
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.lastlevel = game.gamemap;
        self.lastepisode = game.gameepisode;
    }

    fn player_pos(&self, game: &Game) -> Option<(Fixed, Fixed, Angle)> {
        let mo = game.players[self.plr].mo?;
        let m = game.mo(mo);
        Some((m.x, m.y, m.angle))
    }

    /// AM_Start
    pub fn start(&mut self, game: &Game) {
        if !self.stopped {
            self.stop();
        }
        self.stopped = false;
        if self.lastlevel != game.gamemap || self.lastepisode != game.gameepisode {
            self.level_changed(game);
        }
        self.active = true;
        self.f_oldloc = (i32::MAX, 0);
        self.m_paninc = (0, 0);
        self.ftom_zoommul = FRACUNIT;
        self.mtof_zoommul = FRACUNIT;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.plr = game.consoleplayer;
        if !game.playeringame[self.plr] {
            self.plr = (0..MAXPLAYERS).find(|&i| game.playeringame[i]).unwrap_or(0);
        }
        if let Some((x, y, _)) = self.player_pos(game) {
            self.m_x = x - self.m_w / 2;
            self.m_y = y - self.m_h / 2;
        }
        self.change_window_loc();
        self.old_m = (self.m_x, self.m_y, self.m_w, self.m_h);
    }

    /// AM_Stop
    pub fn stop(&mut self) {
        self.active = false;
        self.stopped = true;
        self.bigstate = false;
    }

    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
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
        if self.m_paninc.0 != 0 || self.m_paninc.1 != 0 {
            self.followplayer = false;
            self.f_oldloc.0 = i32::MAX;
        }
        self.m_x += self.m_paninc.0;
        self.m_y += self.m_paninc.1;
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

    fn msg(game: &mut Game, plr: usize, key: &str) {
        let s = game.info.s(key).to_string();
        game.players[plr].message = Some(s);
    }

    /// AM_Responder
    pub fn responder(&mut self, game: &mut Game, sh: &mut UiShared, ev: &Event) -> bool {
        if !self.active {
            if let Event::KeyDown(KEY_TAB) = ev {
                self.start(game);
                sh.automapactive = true;
                game.viewactive = false;
                return true;
            }
            return false;
        }
        match *ev {
            Event::KeyDown(k) => {
                let mut rc = true;
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW | KEY_UPARROW | KEY_DOWNARROW => {
                        if self.followplayer {
                            rc = false;
                        } else {
                            let d = self.ftom(F_PANINC);
                            match k {
                                KEY_RIGHTARROW => self.m_paninc.0 = d,
                                KEY_LEFTARROW => self.m_paninc.0 = -d,
                                KEY_UPARROW => self.m_paninc.1 = d,
                                _ => self.m_paninc.1 = -d,
                            }
                        }
                    }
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
                        game.viewactive = true;
                        self.stop();
                        sh.automapactive = false;
                    }
                    k if k == '0' as i32 => {
                        self.bigstate = !self.bigstate;
                        if self.bigstate {
                            self.old_m = (self.m_x, self.m_y, self.m_w, self.m_h);
                            self.min_out_window_scale();
                        } else {
                            let (ox, oy, ow, oh) = self.old_m;
                            self.m_w = ow;
                            self.m_h = oh;
                            if !self.followplayer {
                                self.m_x = ox;
                                self.m_y = oy;
                            } else if let Some((x, y, _)) = self.player_pos(game) {
                                self.m_x = x - self.m_w / 2;
                                self.m_y = y - self.m_h / 2;
                            }
                            self.scale_mtof = fixed_div(F_W << FRACBITS, self.m_w.max(1));
                            self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
                        }
                    }
                    k if k == 'f' as i32 => {
                        self.followplayer = !self.followplayer;
                        self.f_oldloc.0 = i32::MAX;
                        Self::msg(game, self.plr, if self.followplayer { "AMSTR_FOLLOWON" } else { "AMSTR_FOLLOWOFF" });
                    }
                    k if k == 'g' as i32 => {
                        self.grid = !self.grid;
                        Self::msg(game, self.plr, if self.grid { "AMSTR_GRIDON" } else { "AMSTR_GRIDOFF" });
                    }
                    k if k == 'm' as i32 => {
                        let s = format!("{} {}", game.info.s("AMSTR_MARKEDSPOT"), self.markpointnum);
                        game.players[self.plr].message = Some(s);
                        self.markpoints[self.markpointnum] = (self.m_x + self.m_w / 2, self.m_y + self.m_h / 2);
                        self.markpointnum = (self.markpointnum + 1) % NUMMARKS;
                    }
                    k if k == 'c' as i32 => {
                        self.markpoints = [(-1, -1); NUMMARKS];
                        self.markpointnum = 0;
                        Self::msg(game, self.plr, "AMSTR_MARKSCLEARED");
                    }
                    _ => rc = false,
                }
                rc
            }
            Event::KeyUp(k) => {
                match k {
                    KEY_RIGHTARROW | KEY_LEFTARROW => {
                        if !self.followplayer {
                            self.m_paninc.0 = 0;
                        }
                    }
                    KEY_UPARROW | KEY_DOWNARROW => {
                        if !self.followplayer {
                            self.m_paninc.1 = 0;
                        }
                    }
                    KEY_MINUS | KEY_EQUALS => {
                        self.mtof_zoommul = FRACUNIT;
                        self.ftom_zoommul = FRACUNIT;
                    }
                    _ => {}
                }
                false
            }
            _ => false,
        }
    }

    /// AM_Ticker
    pub fn ticker(&mut self, game: &Game) {
        if !self.active {
            return;
        }
        if self.followplayer {
            if let Some((x, y, _)) = self.player_pos(game) {
                if self.f_oldloc != (x, y) {
                    self.m_x = self.ftom(self.mtof(x)) - self.m_w / 2;
                    self.m_y = self.ftom(self.mtof(y)) - self.m_h / 2;
                    self.f_oldloc = (x, y);
                }
            }
        }
        if self.ftom_zoommul != FRACUNIT {
            self.scale_mtof = fixed_mul(self.scale_mtof, self.mtof_zoommul);
            self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
            if self.scale_mtof < self.min_scale_mtof {
                self.min_out_window_scale();
            } else if self.scale_mtof > self.max_scale_mtof {
                self.max_out_window_scale();
            } else {
                self.activate_new_scale();
            }
        }
        if self.m_paninc.0 != 0 || self.m_paninc.1 != 0 {
            self.change_window_loc();
        }
    }

    // ---- drawing ----

    fn cx(&self, x: Fixed) -> i64 {
        ((x as i64 - self.m_x as i64) * self.scale_mtof as i64) >> 32
    }
    fn cy(&self, y: Fixed) -> i64 {
        F_H as i64 - (((y as i64 - self.m_y as i64) * self.scale_mtof as i64) >> 32)
    }

    /// AM_drawMline: clipped to the frame, then drawn like the original.
    fn draw_mline(&self, scr: &mut Screen, a: (Fixed, Fixed), b: (Fixed, Fixed), color: u8) {
        let (mut x1, mut y1, mut x2, mut y2) = (self.cx(a.0), self.cy(a.1), self.cx(b.0), self.cy(b.1));
        let code = |x: i64, y: i64| -> u32 {
            let mut c = 0;
            if y < 0 {
                c |= 1;
            } else if y >= F_H as i64 {
                c |= 2;
            }
            if x < 0 {
                c |= 4;
            } else if x >= F_W as i64 {
                c |= 8;
            }
            c
        };
        let mut c1 = code(x1, y1);
        let mut c2 = code(x2, y2);
        let mut guard = 0;
        while c1 | c2 != 0 {
            if c1 & c2 != 0 || guard > 8 {
                return;
            }
            guard += 1;
            let c = if c1 != 0 { c1 } else { c2 };
            let (dx, dy) = (x2 - x1, y2 - y1);
            let (nx, ny);
            if c & 1 != 0 {
                nx = x1 + dx * (0 - y1) / dy;
                ny = 0;
            } else if c & 2 != 0 {
                nx = x1 + dx * (F_H as i64 - 1 - y1) / dy;
                ny = F_H as i64 - 1;
            } else if c & 8 != 0 {
                ny = y1 + dy * (F_W as i64 - 1 - x1) / dx;
                nx = F_W as i64 - 1;
            } else {
                ny = y1 + dy * (0 - x1) / dx;
                nx = 0;
            }
            if c == c1 {
                x1 = nx;
                y1 = ny;
                c1 = code(x1, y1);
            } else {
                x2 = nx;
                y2 = ny;
                c2 = code(x2, y2);
            }
        }
        let (x1, y1, x2, y2) = (x1 as i32, y1 as i32, x2 as i32, y2 as i32);
        let dx = x2 - x1;
        let ax = 2 * dx.abs();
        let sx = if dx < 0 { -1 } else { 1 };
        let dy = y2 - y1;
        let ay = 2 * dy.abs();
        let sy = if dy < 0 { -1 } else { 1 };
        let (mut x, mut y) = (x1, y1);
        if ax > ay {
            let mut d = ay - ax / 2;
            loop {
                scr.put_lo(x, y, color);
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
                scr.put_lo(x, y, color);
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

    fn draw_line_character(&self, scr: &mut Screen, lines: &[ML], scale: Fixed, angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let an = fine(angle);
        let (c, s) = (finecosine(an), finesine(an));
        let tr = |p: (Fixed, Fixed)| -> (Fixed, Fixed) {
            let (mut px, mut py) = p;
            if scale != 0 {
                px = fixed_mul(scale, px);
                py = fixed_mul(scale, py);
            }
            if angle != 0 {
                let t = fixed_mul(px, c) - fixed_mul(py, s);
                py = fixed_mul(px, s) + fixed_mul(py, c);
                px = t;
            }
            (px + x, py + y)
        };
        for &(a, b) in lines {
            self.draw_mline(scr, tr(a), tr(b), color);
        }
    }

    fn draw_grid(&self, game: &Game, scr: &mut Screen) {
        let unit = MAPBLOCKUNITS << FRACBITS;
        let mut start = self.m_x;
        let r = (start - game.level.bmaporgx) % unit;
        if r != 0 {
            start += unit - r;
        }
        let end = self.m_x + self.m_w;
        let mut x = start;
        while x < end {
            self.draw_mline(scr, (x, self.m_y), (x, self.m_y + self.m_h), GRIDCOLORS);
            x += unit;
        }
        let mut start = self.m_y;
        let r = (start - game.level.bmaporgy) % unit;
        if r != 0 {
            start += unit - r;
        }
        let end = self.m_y + self.m_h;
        let mut y = start;
        while y < end {
            self.draw_mline(scr, (self.m_x, y), (self.m_x + self.m_w, y), GRIDCOLORS);
            y += unit;
        }
    }

    fn draw_walls(&self, game: &Game, scr: &mut Screen) {
        let lv = &game.level;
        let allmap = game.players[self.plr].powers[PW_ALLMAP] != 0;
        for l in &lv.lines {
            let a = lv.vertexes[l.v1];
            let b = lv.vertexes[l.v2];
            let (pa, pb) = ((a.x, a.y), (b.x, b.y));
            if self.cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && self.cheating == 0 {
                    continue;
                }
                match l.backsector {
                    None => self.draw_mline(scr, pa, pb, WALLCOLORS),
                    Some(bs) => {
                        let back = &lv.sectors[bs];
                        let front = &lv.sectors[l.frontsector.unwrap_or(bs)];
                        if l.special == 39 {
                            self.draw_mline(scr, pa, pb, WALLCOLORS + WALLRANGE / 2);
                        } else if l.flags & ML_SECRET != 0 {
                            self.draw_mline(scr, pa, pb, if self.cheating != 0 { SECRETWALLCOLORS } else { WALLCOLORS });
                        } else if back.floorheight != front.floorheight {
                            self.draw_mline(scr, pa, pb, FDWALLCOLORS);
                        } else if back.ceilingheight != front.ceilingheight {
                            self.draw_mline(scr, pa, pb, CDWALLCOLORS);
                        } else if self.cheating != 0 {
                            self.draw_mline(scr, pa, pb, TSWALLCOLORS);
                        }
                    }
                }
            } else if allmap && l.flags & ML_DONTDRAW == 0 {
                self.draw_mline(scr, pa, pb, GRAYS + 3);
            }
        }
    }

    fn draw_players(&self, game: &Game, scr: &mut Screen) {
        if !game.netgame {
            if let Some((x, y, an)) = self.player_pos(game) {
                let arrow = if self.cheating != 0 { cheat_player_arrow() } else { player_arrow() };
                self.draw_line_character(scr, &arrow, 0, an, WHITE, x, y);
            }
            return;
        }
        let their_colors = [GREENS, GRAYS, BROWNS, REDS];
        for i in 0..MAXPLAYERS {
            let p = &game.players[i];
            if game.deathmatch != 0 && i != self.plr {
                continue;
            }
            if !game.playeringame[i] {
                continue;
            }
            let Some(mo) = p.mo else { continue };
            let m = game.mo(mo);
            let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { their_colors[i] };
            self.draw_line_character(scr, &player_arrow(), 0, m.angle, color, m.x, m.y);
        }
    }

    fn draw_things(&self, game: &Game, scr: &mut Screen) {
        let guy = thin_triangle_guy();
        for t in &game.thinkers {
            if let Thinker::Mobj(id) = t {
                let m = game.mo(*id);
                if m.removed {
                    continue;
                }
                self.draw_line_character(scr, &guy, 16 << FRACBITS, m.angle, THINGCOLORS, m.x, m.y);
            }
        }
    }

    fn draw_marks(&self, gfx: &Gfx, scr: &mut Screen) {
        for (i, &(mx, my)) in self.markpoints.iter().enumerate() {
            if mx == -1 {
                continue;
            }
            let (w, h) = (5, 6);
            let fx = self.cx(mx);
            let fy = self.cy(my);
            if fx >= 0 && fx <= (F_W - w) as i64 && fy >= 0 && fy <= (F_H - h) as i64 {
                if let Some(p) = gfx.patch(&format!("AMMNUM{}", i)) {
                    scr.draw_patch_lo(fx as i32, fy as i32, &p);
                }
            }
        }
    }

    /// AM_Drawer: the map over rows 0..167 of the 320 x 200 screen.
    pub fn drawer(&mut self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        if !self.active {
            return;
        }
        scr.fill_rect_lo(0, 0, F_W, F_H, 0);
        if self.grid {
            self.draw_grid(game, scr);
        }
        self.draw_walls(game, scr);
        self.draw_players(game, scr);
        if self.cheating == 2 {
            self.draw_things(game, scr);
        }
        // the crosshair: one pixel in the middle
        scr.put_lo(F_W / 2, F_H / 2, XHAIRCOLORS);
        self.draw_marks(gfx, scr);
    }
}
