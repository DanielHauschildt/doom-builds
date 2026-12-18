//! Automap (chapter 10 §3, VARIANT §8).
use crate::event::Event;
use crate::fixed::*;
use crate::game::*;
use crate::input::sc;
use crate::ui::display::Frontend;
use crate::video::{Screen, SCREENWIDTH};

const F_W: i32 = 320;
const F_H: i32 = 168;
const PANINC: i32 = 4;
const ZOOMIN: Fixed = 66846;
const ZOOMOUT: Fixed = 64250;
const MAX_SCALE: Fixed = 344064;
const BLOCKUNITS: Fixed = 128 << FRACBITS;

pub struct AutomapState {
    /// automap stopped (AM_Stop ran since the last opening)
    pub stopped: bool,
    pub lastlevel: i32,
    pub lastepisode: i32,
    pub min_x: Fixed, pub min_y: Fixed, pub max_x: Fixed, pub max_y: Fixed,
    pub min_scale: Fixed,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub m_x: Fixed, pub m_y: Fixed, pub m_w: Fixed, pub m_h: Fixed,
    pub old_m_x: Fixed, pub old_m_y: Fixed, pub old_m_w: Fixed, pub old_m_h: Fixed,
    pub paninc_x: Fixed, pub paninc_y: Fixed,
    pub mtof_zoommul: Fixed, pub ftom_zoommul: Fixed,
    /// last place followed; None forces the next follow step
    pub oldloc: Option<(Fixed, Fixed)>,
    pub followplayer: bool,
    pub grid: bool,
    /// iddt state 0, 1, 2
    pub cheating: i32,
    pub bigstate: bool,
    pub marks: [Option<(Fixed, Fixed)>; 10],
    pub markpointnum: usize,
    /// player shown
    pub plr: usize,
}

impl Default for AutomapState {
    fn default() -> Self {
        AutomapState {
            stopped: true, lastlevel: -1, lastepisode: -1, min_x: 0, min_y: 0, max_x: 0, max_y: 0, min_scale: 0,
            scale_mtof: 0x10000, scale_ftom: 0x10000, m_x: 0, m_y: 0, m_w: 0, m_h: 0, old_m_x: 0, old_m_y: 0, old_m_w: 0, old_m_h: 0,
            paninc_x: 0, paninc_y: 0, mtof_zoommul: FRACUNIT, ftom_zoommul: FRACUNIT, oldloc: None, followplayer: true, grid: false,
            cheating: 0, bigstate: false, marks: [None; 10], markpointnum: 0, plr: 0,
        }
    }
}

impl AutomapState {
    fn ftom(&self, x: i32) -> Fixed { fmul(x << FRACBITS, self.scale_ftom) }
    fn mtof(&self, x: Fixed) -> i32 { fmul(x, self.scale_mtof) >> FRACBITS }
    fn cx(&self, x: Fixed) -> i32 { self.mtof(x.wrapping_sub(self.m_x)) }
    fn cy(&self, y: Fixed) -> i32 { F_H - self.mtof(y.wrapping_sub(self.m_y)) }
    fn activate_new_scale(&mut self) {
        self.m_x += self.m_w / 2;
        self.m_y += self.m_h / 2;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x -= self.m_w / 2;
        self.m_y -= self.m_h / 2;
    }
    fn set_scale(&mut self, s: Fixed) {
        self.scale_mtof = s;
        self.scale_ftom = fdiv(FRACUNIT, s);
    }
    fn change_window_loc(&mut self) {
        if self.paninc_x != 0 || self.paninc_y != 0 {
            self.followplayer = false;
            self.oldloc = None;
        }
        self.m_x += self.paninc_x;
        self.m_y += self.paninc_y;
        if self.m_x + self.m_w / 2 > self.max_x { self.m_x = self.max_x - self.m_w / 2; }
        else if self.m_x + self.m_w / 2 < self.min_x { self.m_x = self.min_x - self.m_w / 2; }
        if self.m_y + self.m_h / 2 > self.max_y { self.m_y = self.max_y - self.m_h / 2; }
        else if self.m_y + self.m_h / 2 < self.min_y { self.m_y = self.min_y - self.m_h / 2; }
    }
    fn clear_marks(&mut self) {
        self.marks = [None; 10];
        self.markpointnum = 0;
    }
}

/// Place and angle of the arrow of player `p`: the host's while possessing (VARIANT §8), else the body's.
pub fn player_place(g: &Game, p: usize) -> Option<(Fixed, Fixed, Angle)> {
    let pl = &g.players[p];
    let id = pl.host.or(pl.mo)?;
    let m = &g.level.mobjs[id];
    Some((m.x, m.y, m.angle))
}

/// A level is set up: the map is closed (a new or loaded game closes it without feeding the cheats).
pub fn level_start(g: &mut Game) { g.automapactive = false; }

/// Closes the map (death of the local player, level completed, Tab). Feeds the cheats with key 0 (§3.2).
pub fn stop(g: &mut Game) {
    g.automapactive = false;
    g.automap.stopped = true;
    g.cheat_responder(0);
}

fn find_min_max(g: &mut Game) {
    let a = &mut g.automap;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, -i32::MAX, -i32::MAX);
    for v in &g.level.m.vertexes {
        if v.x < min_x { min_x = v.x; } else if v.x > max_x { max_x = v.x; }
        if v.y < min_y { min_y = v.y; } else if v.y > max_y { max_y = v.y; }
    }
    a.min_x = min_x; a.min_y = min_y; a.max_x = max_x; a.max_y = max_y;
    let wa = fdiv(F_W << FRACBITS, max_x.wrapping_sub(min_x));
    let hb = fdiv(F_H << FRACBITS, max_y.wrapping_sub(min_y));
    a.min_scale = wa.min(hb);
}

/// Opens the map (§3.2).
pub fn start(g: &mut Game) {
    if !g.automap.stopped { stop(g); }
    g.automap.stopped = false;
    if g.automap.lastlevel != g.map || g.automap.lastepisode != g.episode {
        g.automap.clear_marks();
        find_min_max(g);
        let a = &mut g.automap;
        let mut s = fdiv(a.min_scale, 45875);
        if s > MAX_SCALE { s = a.min_scale; }
        a.set_scale(s);
        a.lastlevel = g.map;
        a.lastepisode = g.episode;
    }
    g.automapactive = true;
    let mut pnum = g.consoleplayer;
    if !g.playeringame[pnum] { pnum = (0..4).find(|&i| g.playeringame[i]).unwrap_or(4); }
    let place = if pnum < 4 { player_place(g, pnum) } else { None };
    let a = &mut g.automap;
    a.plr = pnum.min(3);
    a.oldloc = None;
    a.paninc_x = 0;
    a.paninc_y = 0;
    a.ftom_zoommul = FRACUNIT;
    a.mtof_zoommul = FRACUNIT;
    a.m_w = a.ftom(F_W);
    a.m_h = a.ftom(F_H);
    let (px, py, _) = place.unwrap_or((0, 0, 0));
    a.m_x = px - a.m_w / 2;
    a.m_y = py - a.m_h / 2;
    a.change_window_loc();
    a.old_m_x = a.m_x; a.old_m_y = a.m_y; a.old_m_w = a.m_w; a.old_m_h = a.m_h;
    g.stbar.firsttime = true;
}

/// Once per tic of a level while the map is open (§3.4).
pub fn ticker(g: &mut Game) {
    if !g.automapactive { return; }
    let place = player_place(g, g.automap.plr);
    let a = &mut g.automap;
    if a.followplayer {
        if let Some((x, y, _)) = place {
            if a.oldloc != Some((x, y)) {
                a.m_x = a.ftom(a.mtof(x)) - a.m_w / 2;
                a.m_y = a.ftom(a.mtof(y)) - a.m_h / 2;
                a.oldloc = Some((x, y));
            }
        }
    }
    if a.ftom_zoommul != FRACUNIT {
        let s = fmul(a.scale_mtof, a.mtof_zoommul);
        a.set_scale(s);
        if a.scale_mtof < a.min_scale { let m = a.min_scale; a.set_scale(m); }
        else if a.scale_mtof > MAX_SCALE { a.set_scale(MAX_SCALE); }
        a.activate_new_scale();
    }
    if a.paninc_x != 0 || a.paninc_y != 0 { a.change_window_loc(); }
}

/// Keys of the map (§3.2, §3.3). True if the key is used up.
pub fn responder(g: &mut Game, _f: &mut Frontend, ev: &Event) -> bool {
    match *ev {
        Event::KeyDown(scan, ch) => {
            if !g.automapactive {
                if scan == sc::TAB {
                    start(g);
                    g.viewactive = false;
                    return true;
                }
                return false;
            }
            let mut rc = true;
            let plr = g.automap.plr;
            let a = &mut g.automap;
            let mut msg: Option<String> = None;
            match scan {
                sc::RIGHT | sc::LEFT | sc::UP | sc::DOWN => {
                    if !a.followplayer {
                        let d = a.ftom(PANINC);
                        match scan {
                            sc::RIGHT => a.paninc_x = d,
                            sc::LEFT => a.paninc_x = -d,
                            sc::UP => a.paninc_y = d,
                            _ => a.paninc_y = -d,
                        }
                    } else { rc = false; }
                }
                sc::MINUS => { a.mtof_zoommul = ZOOMOUT; a.ftom_zoommul = ZOOMIN; }
                sc::EQUALS => { a.mtof_zoommul = ZOOMIN; a.ftom_zoommul = ZOOMOUT; }
                sc::TAB => {}
                _ => match ch {
                    b'0' => {
                        a.bigstate = !a.bigstate;
                        if a.bigstate {
                            a.old_m_x = a.m_x; a.old_m_y = a.m_y; a.old_m_w = a.m_w; a.old_m_h = a.m_h;
                            let m = a.min_scale;
                            a.set_scale(m);
                            a.activate_new_scale();
                        } else {
                            a.m_w = a.old_m_w;
                            a.m_h = a.old_m_h;
                            // with following on, the place is set below from the player's place
                            if !a.followplayer { a.m_x = a.old_m_x; a.m_y = a.old_m_y; }
                            let s = fdiv(F_W << FRACBITS, a.m_w);
                            a.set_scale(s);
                        }
                    }
                    b'f' => {
                        a.followplayer = !a.followplayer;
                        a.oldloc = None;
                        msg = Some(if a.followplayer { "follow mode on" } else { "follow mode off" }.into());
                    }
                    b'g' => {
                        a.grid = !a.grid;
                        msg = Some(if a.grid { "grid on" } else { "grid off" }.into());
                    }
                    b'm' => {
                        msg = Some(format!("\u{0}{}", a.markpointnum));
                        a.marks[a.markpointnum] = Some((a.m_x + a.m_w / 2, a.m_y + a.m_h / 2));
                        a.markpointnum = (a.markpointnum + 1) % 10;
                    }
                    b'c' => {
                        a.clear_marks();
                        msg = Some("marks cleared".into());
                    }
                    _ => rc = false,
                },
            }
            // overview switched off with following on: center on the player
            if ch == b'0' && !g.automap.bigstate && g.automap.followplayer {
                if let Some((x, y, _)) = player_place(g, plr) {
                    let a = &mut g.automap;
                    a.m_x = x - a.m_w / 2;
                    a.m_y = y - a.m_h / 2;
                }
            }
            if let Some(m) = msg {
                let text = if let Some(n) = m.strip_prefix('\u{0}') { format!("{} {}", g.info.text("marked spot"), n) } else { g.info.text(&m).to_string() };
                g.players[plr].message = Some(text);
            }
            if scan == sc::TAB {
                g.automap.bigstate = false;
                g.viewactive = true;
                stop(g);
            }
            if g.check_iddt(ch) {
                rc = false;
                g.automap.cheating = (g.automap.cheating + 1) % 3;
            }
            rc
        }
        Event::KeyUp(scan, _) => {
            if !g.automapactive { return false; }
            let a = &mut g.automap;
            match scan {
                sc::RIGHT | sc::LEFT => { if !a.followplayer { a.paninc_x = 0; } }
                sc::UP | sc::DOWN => { if !a.followplayer { a.paninc_y = 0; } }
                sc::MINUS | sc::EQUALS => { a.mtof_zoommul = FRACUNIT; a.ftom_zoommul = FRACUNIT; }
                _ => {}
            }
            false
        }
        _ => false,
    }
}

const OUT_LEFT: i32 = 1;
const OUT_RIGHT: i32 = 2;
const OUT_BOTTOM: i32 = 4;
const OUT_TOP: i32 = 8;

fn outcode(x: i32, y: i32) -> i32 {
    let mut o = 0;
    if y < 0 { o |= OUT_TOP; } else if y >= F_H { o |= OUT_BOTTOM; }
    if x < 0 { o |= OUT_LEFT; } else if x >= F_W { o |= OUT_RIGHT; }
    o
}

/// A line in level units (§3.7).
fn draw_mline(a: &AutomapState, scr: &mut Screen, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, color: u8) {
    let m_x2 = a.m_x.wrapping_add(a.m_w);
    let m_y2 = a.m_y.wrapping_add(a.m_h);
    let mut o1 = 0;
    let mut o2 = 0;
    if ay > m_y2 { o1 = OUT_TOP; } else if ay < a.m_y { o1 = OUT_BOTTOM; }
    if by > m_y2 { o2 = OUT_TOP; } else if by < a.m_y { o2 = OUT_BOTTOM; }
    if o1 & o2 != 0 { return; }
    if ax < a.m_x { o1 |= OUT_LEFT; } else if ax > m_x2 { o1 |= OUT_RIGHT; }
    if bx < a.m_x { o2 |= OUT_LEFT; } else if bx > m_x2 { o2 |= OUT_RIGHT; }
    if o1 & o2 != 0 { return; }
    let (mut fax, mut fay, mut fbx, mut fby) = (a.cx(ax), a.cy(ay), a.cx(bx), a.cy(by));
    o1 = outcode(fax, fay);
    o2 = outcode(fbx, fby);
    if o1 & o2 != 0 { return; }
    while o1 | o2 != 0 {
        let outside = if o1 != 0 { o1 } else { o2 };
        let (tx, ty);
        if outside & OUT_TOP != 0 {
            let dy = fay.wrapping_sub(fby);
            let dx = fbx.wrapping_sub(fax);
            tx = fax.wrapping_add(dx.wrapping_mul(fay).wrapping_div(dy));
            ty = 0;
        } else if outside & OUT_BOTTOM != 0 {
            let dy = fay.wrapping_sub(fby);
            let dx = fbx.wrapping_sub(fax);
            tx = fax.wrapping_add(dx.wrapping_mul(fay.wrapping_sub(F_H)).wrapping_div(dy));
            ty = F_H - 1;
        } else if outside & OUT_RIGHT != 0 {
            let dy = fby.wrapping_sub(fay);
            let dx = fbx.wrapping_sub(fax);
            ty = fay.wrapping_add(dy.wrapping_mul((F_W - 1).wrapping_sub(fax)).wrapping_div(dx));
            tx = F_W - 1;
        } else {
            let dy = fby.wrapping_sub(fay);
            let dx = fbx.wrapping_sub(fax);
            ty = fay.wrapping_add(dy.wrapping_mul(fax.wrapping_neg()).wrapping_div(dx));
            tx = 0;
        }
        if outside == o1 { fax = tx; fay = ty; o1 = outcode(fax, fay); } else { fbx = tx; fby = ty; o2 = outcode(fbx, fby); }
        if o1 & o2 != 0 { return; }
    }
    draw_fline(scr, fax, fay, fbx, fby, color);
}

fn draw_fline(scr: &mut Screen, ax: i32, ay: i32, bx: i32, by: i32, color: u8) {
    if ax < 0 || ax >= F_W || ay < 0 || ay >= F_H || bx < 0 || bx >= F_W || by < 0 || by >= F_H { return; }
    let dx = bx - ax;
    let adx = 2 * dx.abs();
    let sx = if dx < 0 { -1 } else { 1 };
    let dy = by - ay;
    let ady = 2 * dy.abs();
    let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = (ax, ay);
    let mut put = |x: i32, y: i32| scr.pixels[y as usize * SCREENWIDTH + x as usize] = color;
    if adx > ady {
        let mut d = ady - adx / 2;
        loop {
            put(x, y);
            if x == bx { return; }
            if d >= 0 { y += sy; d -= adx; }
            x += sx;
            d += ady;
        }
    } else {
        let mut d = adx - ady / 2;
        loop {
            put(x, y);
            if y == by { return; }
            if d >= 0 { x += sx; d -= ady; }
            y += sy;
            d += adx;
        }
    }
}

const PLAYER_ARROW: [[i32; 4]; 7] = [
    [-1048576, 0, 1198372, 0],
    [1198372, 0, 599186, 299593],
    [1198372, 0, 599186, -299593],
    [-1048576, 0, -1348168, 299593],
    [-1048576, 0, -1348168, -299593],
    [-748983, 0, -1048576, 299593],
    [-748983, 0, -1048576, -299593],
];

const CHEAT_ARROW: [[i32; 4]; 16] = [
    [-1048576, 0, 1198372, 0],
    [1198372, 0, 599186, 199728],
    [1198372, 0, 599186, -199728],
    [-1048576, 0, -1348168, 199728],
    [-1048576, 0, -1348168, -199728],
    [-748983, 0, -1048576, 199728],
    [-748983, 0, -1048576, -199728],
    [-599186, 0, -599186, -199728],
    [-599186, -199728, -399458, -199728],
    [-399458, -199728, -399458, 299593],
    [-199728, 0, -199728, -199728],
    [-199728, -199728, 0, -199728],
    [0, -199728, 0, 299593],
    [199728, 299593, 199728, -171196],
    [199728, -171196, 237177, -208645],
    [237177, -208645, 319565, -171196],
];

const TRIANGLE: [[i32; 4]; 3] = [
    [-524288, -734000, 1048576, 0],
    [1048576, 0, -524288, 734000],
    [-524288, 734000, -524288, -734000],
];

fn rotate(x: Fixed, y: Fixed, ang: Angle) -> (Fixed, Fixed) {
    let i = fine(ang);
    let (c, s) = (finecosine(i), finesine(i));
    (fmul(x, c).wrapping_sub(fmul(y, s)), fmul(x, s).wrapping_add(fmul(y, c)))
}

fn draw_line_character(a: &AutomapState, scr: &mut Screen, lines: &[[i32; 4]], angle: Angle, color: u8, x: Fixed, y: Fixed) {
    for l in lines {
        let (mut ax, mut ay, mut bx, mut by) = (l[0], l[1], l[2], l[3]);
        if angle != 0 {
            (ax, ay) = rotate(ax, ay, angle);
            (bx, by) = rotate(bx, by, angle);
        }
        draw_mline(a, scr, ax.wrapping_add(x), ay.wrapping_add(y), bx.wrapping_add(x), by.wrapping_add(y), color);
    }
}

/// Draws the map into rows 0..167 (§3.5).
pub fn drawer(g: &mut Game, f: &mut Frontend) {
    if !g.automapactive { return; }
    let a = &g.automap;
    let scr = &mut f.screen;
    scr.pixels[..F_H as usize * SCREENWIDTH].fill(0);
    let m = &g.level.m;
    // grid
    if a.grid {
        let r = a.m_x.wrapping_sub(m.bmaporgx) % BLOCKUNITS;
        let mut x = a.m_x;
        if r != 0 { x += BLOCKUNITS - r; }
        let end = a.m_x + a.m_w;
        while x < end {
            draw_mline(a, scr, x, a.m_y, x, a.m_y + a.m_h, 104);
            x += BLOCKUNITS;
        }
        let r = a.m_y.wrapping_sub(m.bmaporgy) % BLOCKUNITS;
        let mut y = a.m_y;
        if r != 0 { y += BLOCKUNITS - r; }
        let end = a.m_y + a.m_h;
        while y < end {
            draw_mline(a, scr, a.m_x, y, a.m_x + a.m_w, y, 104);
            y += BLOCKUNITS;
        }
    }
    // walls
    let plr = &g.players[a.plr];
    let allmap = plr.powers[PW_ALLMAP] != 0;
    let cheating = a.cheating != 0;
    for l in &m.lines {
        let color: Option<u8> = if cheating || l.flags & ML_MAPPED != 0 {
            if l.flags & ML_DONTDRAW != 0 && !cheating { None }
            else if let Some(bs) = l.backsector {
                let (fs, bs) = (&m.sectors[l.frontsector], &m.sectors[bs]);
                if l.special == 39 { Some(184) }
                else if l.flags & ML_SECRET != 0 { Some(176) }
                else if bs.floorheight != fs.floorheight { Some(64) }
                else if bs.ceilingheight != fs.ceilingheight { Some(231) }
                else if cheating { Some(96) }
                else { None }
            } else { Some(176) }
        } else if allmap {
            if l.flags & ML_DONTDRAW == 0 { Some(99) } else { None }
        } else { None };
        if let Some(c) = color {
            let (v1, v2) = (m.vertexes[l.v1], m.vertexes[l.v2]);
            draw_mline(a, scr, v1.x, v1.y, v2.x, v2.y, c);
        }
    }
    // players
    if !g.netgame {
        if let Some((x, y, ang)) = player_place(g, a.plr) {
            let shape: &[[i32; 4]] = if cheating { &CHEAT_ARROW } else { &PLAYER_ARROW };
            draw_line_character(a, scr, shape, ang, 209, x, y);
        }
    } else {
        const COLORS: [u8; 4] = [112, 96, 64, 176];
        for i in 0..4 {
            if g.deathmatch != 0 && !g.singledemo && i != a.plr { continue; }
            if !g.playeringame[i] { continue; }
            let p = &g.players[i];
            let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
            // other players' arrows stay at their bodies (VARIANT §8 is about the own view)
            let place = if i == a.plr { player_place(g, i) } else { p.mo.map(|m| { let o = &g.level.mobjs[m]; (o.x, o.y, o.angle) }) };
            if let Some((x, y, ang)) = place { draw_line_character(a, scr, &PLAYER_ARROW, ang, color, x, y); }
        }
    }
    // things
    if a.cheating == 2 {
        for s in &m.sectors[..m.numsectors] {
            let mut t = s.thinglist;
            let mut guard = 0;
            while t != NONE && t < g.level.mobjs.len() && guard < 100000 {
                let o = &g.level.mobjs[t];
                draw_line_character(a, scr, &TRIANGLE, o.angle, 112, o.x, o.y);
                t = o.snext;
                guard += 1;
            }
        }
    }
    // crosshair
    scr.pixels[84 * SCREENWIDTH + 160] = 96;
    // marks
    for (i, mk) in a.marks.iter().enumerate() {
        if let Some((mx, my)) = *mk {
            let fx = a.cx(mx);
            let fy = a.cy(my);
            if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 {
                let l = g.wad.get(&format!("AMMNUM{}", i));
                scr.draw_patch(fx, fy, g.wad.data(l));
            }
        }
    }
}
