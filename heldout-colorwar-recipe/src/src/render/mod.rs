//! The level picture: view 0 (chapter 09) and views 1-3 (VARIANT-views), with the paint look.
//! No SDL here. Reads the game, never changes it.
pub mod data;
pub mod iso;
pub mod png;
pub mod r0;
pub mod vis;

use crate::game::info::mf;
use crate::game::*;
use crate::video::Frame;
use data::RData;
use r0::{Cfg, DrawMode, R0};

/// What the renderer reports back after drawing a level picture.
#[derive(Default, Debug, Clone)]
pub struct DrawResult {
    /// lines that view 0 would draw at this moment (they become "seen" for the automap)
    pub seen_lines: Vec<usize>,
}

/// Where the mouse pointer aims in views 2 and 3.
#[derive(Debug, Clone, Copy)]
pub enum AimTarget {
    /// map point (x, y) in fixed point
    Point(Fixed, Fixed),
}

struct LevelData {
    id: (i32, i32, usize, usize),
    polys: Vec<Vec<(f32, f32)>>,
    known: vis::Known,
}

pub struct Renderer {
    rd: RData,
    r0: Option<R0>,
    r1: Option<R0>,
    iso: iso::Iso,
    vis: vis::Vis,
    lvl: Option<LevelData>,
    last_lt: i32,
    last_view: u8,
    last_dp: usize,
    // third person camera
    cam_ok: bool,
    cam_basez: f32,
    cam_dist: f32,
    pub cam: (f32, f32, f32),
    // views 2/3 center height
    ctr_ok: bool,
    ctr_z: f32,
    fuzzpos: usize,
    allmap: [bool; 4],
}

const CAM_BACK: f32 = 112.0;
const CAM_RIGHT: f32 = 20.0;

fn fx(v: Fixed) -> f32 {
    v as f32 / 65536.0
}

/// View window of chapter 09 §2: (V, H, left, top).
pub fn view_window(screenblocks: i32) -> (i32, i32, i32, i32) {
    match screenblocks {
        11.. => (320, 200, 0, 0),
        10 => (320, 168, 0, 0),
        b => {
            let b = b.max(3);
            let v = 32 * b;
            let h = (168 * b / 10) & !7;
            (v, h, (320 - v) / 2, (168 - h) / 2)
        }
    }
}

/// Lines that block the third person camera or the aiming line at height z (None: any closed line).
fn line_blocks(game: &Game, li: usize, z: Option<f32>) -> bool {
    let lv = &game.level;
    let l = &lv.lines[li];
    match l.backsector {
        None => true,
        Some(b) => {
            let f = &lv.sectors[l.frontsector];
            let b = &lv.sectors[b];
            let top = fx(f.ceilingheight.min(b.ceilingheight));
            let bot = fx(f.floorheight.max(b.floorheight));
            match z {
                Some(z) => z < bot || z > top || top <= bot,
                None => top <= bot,
            }
        }
    }
}

/// First crossing of a line in direction (dx,dy) (unit) from (ox,oy), within maxd, that `blocks`.
fn trace(game: &Game, ox: f32, oy: f32, dx: f32, dy: f32, maxd: f32, mut blocks: impl FnMut(usize, f32) -> bool) -> Option<(f32, usize)> {
    let mut hits: Vec<(f32, usize)> = Vec::new();
    for (li, l) in game.level.lines.iter().enumerate() {
        let (ax, ay) = (fx(l.v1.x) - ox, fx(l.v1.y) - oy);
        let (ux, uy) = (fx(l.dx), fx(l.dy));
        let den = dx * uy - dy * ux;
        if den.abs() < 1e-6 {
            continue;
        }
        let t = (ax * uy - ay * ux) / den;
        let s = (ax * dy - ay * dx) / den;
        if t > 0.0 && t <= maxd && (0.0..=1.0).contains(&s) {
            hits.push((t, li));
        }
    }
    hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    hits.into_iter().find(|&(t, li)| blocks(li, t))
}

impl Renderer {
    pub fn new(game: &Game) -> Renderer {
        Renderer {
            rd: RData::new(game),
            r0: None,
            r1: None,
            iso: iso::Iso::new(),
            vis: vis::Vis::new(),
            lvl: None,
            last_lt: -1,
            last_view: 255,
            last_dp: usize::MAX,
            cam_ok: false,
            cam_basez: 0.0,
            cam_dist: 0.0,
            cam: (0.0, 0.0, 0.0),
            ctr_ok: false,
            ctr_z: 0.0,
            fuzzpos: 0,
            allmap: [false; 4],
        }
    }

    fn level_check(&mut self, game: &Game) {
        let id = (game.gameepisode, game.gamemap, game.level.lines.len(), game.level.subsectors.len());
        let new_level = self.lvl.as_ref().map(|l| l.id != id).unwrap_or(true) || game.leveltime < self.last_lt || game.leveltime > self.last_lt + 1;
        if new_level {
            if self.lvl.as_ref().map(|l| l.id != id).unwrap_or(true) {
                let polys = vis::subsector_polys(&game.level);
                let known = vis::Known::new(game, &polys);
                self.lvl = Some(LevelData { id, polys, known });
            } else if let Some(l) = self.lvl.as_mut() {
                l.known.clear();
            }
            self.cam_ok = false;
            self.ctr_ok = false;
        }
        self.last_lt = game.leveltime;
    }

    /// After every game tic in which a level runs (camera smoothing, known squares, look counters).
    pub fn after_tic(&mut self, game: &Game) {
        if game.gamestate != GameState::Level || game.level.subsectors.is_empty() {
            return;
        }
        self.level_check(game);
        if game.paint.camera_reset || self.last_dp != game.displayplayer {
            self.cam_ok = false;
            self.ctr_ok = false;
        }
        self.last_dp = game.displayplayer;
        // known squares for every player
        let lines = vis::blocking_lines(&game.level);
        for pn in 0..MAXPLAYERS {
            self.allmap[pn] = game.players[pn].powers[PW_ALLMAP] != 0;
            if !game.playeringame[pn] {
                continue;
            }
            let Some(mo) = game.players[pn].mo else { continue };
            let m = &game.mobjs[mo as usize];
            self.vis.build(&lines, fx(m.x), fx(m.y));
            if let Some(l) = self.lvl.as_mut() {
                l.known.update(pn, &self.vis);
            }
        }
        self.update_camera(game);
    }

    fn update_camera(&mut self, game: &Game) {
        let pn = game.displayplayer;
        let Some(mo) = game.players[pn].mo else { return };
        let m = &game.mobjs[mo as usize];
        let (bx, by, bz) = (fx(m.x), fx(m.y), fx(m.z));
        // third person
        if !self.cam_ok {
            self.cam_basez = bz;
        } else {
            let d = bz - self.cam_basez;
            let step = (d.abs() / 4.0).max(1.0).min(d.abs());
            self.cam_basez += step * d.signum();
            self.cam_basez = self.cam_basez.clamp(bz - 24.0, bz + 24.0);
        }
        let camz = self.cam_basez + 53.0;
        let a = m.angle as f32 / 4294967296.0 * std::f32::consts::TAU;
        let (cs, sn) = (a.cos(), a.sin());
        let wx = -CAM_BACK * cs + CAM_RIGHT * sn;
        let wy = -CAM_BACK * sn - CAM_RIGHT * cs;
        let full = (wx * wx + wy * wy).sqrt();
        let (dx, dy) = (wx / full, wy / full);
        let allowed = match trace(game, bx, by, dx, dy, full + 8.0, |li, _| line_blocks(game, li, Some(camz))) {
            Some((t, _)) => (t - 8.0).clamp(0.0, full),
            None => full,
        };
        if !self.cam_ok || allowed < self.cam_dist {
            self.cam_dist = allowed;
        } else {
            self.cam_dist = (self.cam_dist + 8.0).min(allowed);
        }
        let (cx, cy) = (bx + dx * self.cam_dist, by + dy * self.cam_dist);
        let lv = &game.level;
        let sec = &lv.sectors[lv.subsectors[lv.point_in_subsector((cx * 65536.0) as i32, (cy * 65536.0) as i32)].sector];
        let (fl, ce) = (fx(sec.floorheight), fx(sec.ceilingheight));
        let z = if ce - 8.0 < fl + 8.0 { (fl + ce) / 2.0 } else { camz.clamp(fl + 8.0, ce - 8.0) };
        self.cam = (cx, cy, z);
        self.cam_ok = true;
        // views 2/3 center height
        let fz = fx(m.floorz);
        if !self.ctr_ok {
            self.ctr_z = fz;
        } else {
            let d = fz - self.ctr_z;
            let step = (d.abs() / 4.0).max(4.0).min(d.abs());
            self.ctr_z += step * d.signum();
        }
        self.ctr_z = self.ctr_z.clamp(bz - 64.0, bz + 64.0);
        self.ctr_ok = true;
    }

    fn r0_for(&mut self, screenblocks: i32, detail: bool) -> &mut R0 {
        let (v, h, l, t) = view_window(screenblocks);
        let d = if detail { 2 } else { 1 };
        let cfg = Cfg { w: v / d, h, d, ox: l, oy: t, light_v: v, light_shift: 12, view1: false };
        if self.r0.as_ref().map(|r| r.cfg != cfg).unwrap_or(true) {
            let fp = self.r0.as_ref().map(|r| r.fuzzpos).unwrap_or(self.fuzzpos);
            let mut r = R0::new(cfg, &self.rd);
            r.fuzzpos = fp;
            self.r0 = Some(r);
        }
        self.r0.as_mut().unwrap()
    }

    /// Draws the level for the viewed player. View 0: `frame` is 320x200 and only the view window
    /// (chapter 09 §2, `screenblocks`, `detail`) is drawn. Views 1-3: frame is 640x400 and rows 0..336 are drawn.
    /// `zoom` is 0 (half), 1 (normal), 2 (one and a half). `pointer` is the mouse pointer in views 2/3 if aiming with the mouse.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_level(&mut self, game: &Game, view: u8, zoom: u8, screenblocks: i32, detail: bool, _pointer: Option<(i32, i32)>, frame: &mut Frame) -> DrawResult {
        let pn = game.displayplayer;
        let Some(mo) = game.players[pn].mo else { return DrawResult::default() };
        if game.level.subsectors.is_empty() {
            return DrawResult::default();
        }
        if self.lvl.is_none() {
            self.level_check(game);
        }
        if view != self.last_view || pn != self.last_dp || !self.cam_ok {
            self.cam_ok = false;
            self.ctr_ok = false;
            self.last_dp = pn;
            self.update_camera(game);
        }
        self.last_view = view;
        let p = &game.players[pn];
        let m = &game.mobjs[mo as usize];
        if view == 0 {
            let mut vz = p.viewz;
            if game.variant_on && p.diving {
                let target = m.floorz + 12 * FRACUNIT;
                let k = p.dive_tics.clamp(0, 8);
                vz = vz - ((vz as i64 - target as i64) * k as i64 / 8) as i32;
            }
            self.r0_for(screenblocks, detail);
            let r = self.r0.as_mut().unwrap();
            r.hide_body = None;
            r.render(game, &mut self.rd, frame, (m.x, m.y, vz, m.angle), pn, true, DrawMode::Normal);
            self.fuzzpos = r.fuzzpos;
            let seen = std::mem::take(&mut r.seen_lines);
            return DrawResult { seen_lines: seen };
        }
        let seen = self.r0_for(screenblocks, detail).mark_lines(game, m.x, m.y, m.angle);
        let fw = frame.w;
        let rows = 336.min(frame.h);
        frame.pixels[..fw * rows].iter_mut().for_each(|p| *p = 0);
        if view == 1 {
            if self.r1.is_none() {
                self.r1 = Some(R0::new(Cfg { w: 640, h: 336, d: 1, ox: 0, oy: 0, light_v: 320, light_shift: 13, view1: true }, &self.rd));
            }
            let (cx, cy, cz) = self.cam;
            let dist = ((cx - fx(m.x)).powi(2) + (cy - fx(m.y)).powi(2)).sqrt();
            let mode = if dist < 24.0 {
                DrawMode::Normal
            } else if dist < 48.0 {
                DrawMode::Checker
            } else {
                DrawMode::NeverLost
            };
            let r1 = self.r1.as_mut().unwrap();
            r1.hide_body = if dist < 24.0 { Some(mo) } else { None };
            r1.render(game, &mut self.rd, frame, ((cx * 65536.0) as i32, (cy * 65536.0) as i32, (cz * 65536.0) as i32, m.angle), pn, false, mode);
            // aiming mark
            if let Some((x, y, z)) = self.aim_point(game, pn) {
                let a = m.angle as f32 / 4294967296.0 * std::f32::consts::TAU;
                let (cs, sn) = (a.cos(), a.sin());
                let (ex, ey) = (x - cx, y - cy);
                let depth = ex * cs + ey * sn;
                let side = ex * sn - ey * cs;
                if depth > 4.0 {
                    let col = 320.0 + side * 320.0 / depth;
                    let row = 168.0 - (z - cz) * 320.0 / depth;
                    let (c0, r0) = (col.round() as i32 - 2, row.round() as i32 - 2);
                    for yy in r0..r0 + 4 {
                        for xx in c0..c0 + 4 {
                            if xx >= 0 && yy >= 0 && xx < 640 && yy < 336 {
                                frame.pixels[yy as usize * fw + xx as usize] = self.rd.white;
                            }
                        }
                    }
                }
            }
            return DrawResult { seen_lines: seen };
        }
        // views 2/3
        self.vis.build(&vis::blocking_lines(&game.level), fx(m.x), fx(m.y));
        self.iso.view = view;
        self.iso.k = [0.5, 1.0, 1.5][zoom.min(2) as usize];
        self.iso.cx = fx(m.x);
        self.iso.cy = fx(m.y);
        self.iso.cz = self.ctr_z;
        let mut divers = Vec::new();
        for q in 0..MAXPLAYERS {
            if game.playeringame[q] && game.players[q].diving {
                if let Some(b) = game.players[q].mo {
                    let b = &game.mobjs[b as usize];
                    divers.push(((b.x >> 16) as f32, (b.y >> 16) as f32, fx(b.momx), fx(b.momy)));
                }
            }
        }
        let lvl = self.lvl.as_ref().unwrap();
        let ctx = iso::Ctx { game, vis: &self.vis, known: &lvl.known, polys: &lvl.polys, pn, allmap: p.powers[PW_ALLMAP] != 0, divers: &divers };
        self.iso.draw(&ctx, &mut self.rd, frame);
        DrawResult { seen_lines: seen }
    }

    /// Third person aiming mark: where a shot of the body would end (map units).
    fn aim_point(&self, game: &Game, pn: usize) -> Option<(f32, f32, f32)> {
        let p = &game.players[pn];
        if p.playerstate != PlayerState::Live || p.health <= 0 {
            return None;
        }
        let mo = p.mo?;
        let m = &game.mobjs[mo as usize];
        let (ox, oy) = (fx(m.x), fx(m.y));
        let shootz = fx(m.z) + fx(m.height) / 2.0 + 8.0;
        let lv = &game.level;
        // aiming: find a slope (chapter 07 bullet slope: angle, +2^26, -2^26)
        let aim = |ang: u32| -> Option<f32> {
            let a = ang as f32 / 4294967296.0 * std::f32::consts::TAU;
            let (dx, dy) = (a.cos(), a.sin());
            let (mut top, mut bot) = (100.0f32 / 160.0, -100.0f32 / 160.0);
            let mut ev: Vec<(f32, Option<usize>, Option<MobjId>)> = Vec::new();
            for (li, l) in lv.lines.iter().enumerate() {
                let (ax, ay) = (fx(l.v1.x) - ox, fx(l.v1.y) - oy);
                let (ux, uy) = (fx(l.dx), fx(l.dy));
                let den = dx * uy - dy * ux;
                if den.abs() < 1e-6 {
                    continue;
                }
                let t = (ax * uy - ay * ux) / den;
                let s = (ax * dy - ay * dx) / den;
                if t > 0.0 && t <= 1024.0 && (0.0..=1.0).contains(&s) {
                    ev.push((t, Some(li), None));
                }
            }
            for (i, t) in game.mobjs.iter().enumerate() {
                if t.removed || i as u32 == mo || t.flags & mf::SHOOTABLE == 0 || t.health <= 0 {
                    continue;
                }
                let (tx, ty) = (fx(t.x) - ox, fx(t.y) - oy);
                let d = tx * dx + ty * dy;
                let s = (tx * dy - ty * dx).abs();
                if d > 0.0 && d <= 1024.0 && s <= fx(t.radius) {
                    ev.push(((d - fx(t.radius)).max(0.01), None, Some(i as u32)));
                }
            }
            ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            for (t, li, th) in ev {
                if let Some(li) = li {
                    let l = &lv.lines[li];
                    let Some(b) = l.backsector else { return None };
                    let f = &lv.sectors[l.frontsector];
                    let b = &lv.sectors[b];
                    let (oc, of) = (fx(f.ceilingheight.min(b.ceilingheight)), fx(f.floorheight.max(b.floorheight)));
                    if oc <= of {
                        return None;
                    }
                    top = top.min((oc - shootz) / t);
                    bot = bot.max((of - shootz) / t);
                    if top <= bot {
                        return None;
                    }
                } else if let Some(th) = th {
                    let tm = &game.mobjs[th as usize];
                    let tt = (fx(tm.z) + fx(tm.height) - shootz) / t;
                    let tb = (fx(tm.z) - shootz) / t;
                    if tt < bot || tb > top {
                        continue;
                    }
                    return Some((tt.min(top) + tb.max(bot)) / 2.0);
                }
            }
            None
        };
        let slope = aim(m.angle).or_else(|| aim(m.angle.wrapping_add(1 << 26))).or_else(|| aim(m.angle.wrapping_sub(1 << 26))).unwrap_or(0.0);
        // the shot along the body's angle
        let a = m.angle as f32 / 4294967296.0 * std::f32::consts::TAU;
        let (dx, dy) = (a.cos(), a.sin());
        let mut best: Option<(f32, f32, f32)> = None;
        let mut bestd = 1024.0f32;
        for (i, t) in game.mobjs.iter().enumerate() {
            if t.removed || i as u32 == mo || t.flags & mf::SHOOTABLE == 0 || t.health <= 0 {
                continue;
            }
            let (tx, ty) = (fx(t.x) - ox, fx(t.y) - oy);
            let d = tx * dx + ty * dy;
            let s = (tx * dy - ty * dx).abs();
            let r = fx(t.radius);
            if d > 0.0 && s <= r && d - r < bestd {
                let dd = (d - r).max(0.0);
                let z = shootz + slope * dd;
                if z >= fx(t.z) && z <= fx(t.z) + fx(t.height) {
                    bestd = dd;
                    best = Some((ox + dx * dd, oy + dy * dd, z));
                }
            }
        }
        let sky = game.assets.skyflatnum;
        if let Some((t, li)) = trace(game, ox, oy, dx, dy, bestd, |li, t| {
            let z = shootz + slope * t;
            line_blocks(game, li, Some(z))
        }) {
            let z = shootz + slope * t;
            let l = &lv.lines[li];
            let f = &lv.sectors[l.frontsector];
            let bs = l.backsector.map(|b| &lv.sectors[b]);
            let above = |s: &crate::game::level::Sector| z > fx(s.ceilingheight) && s.ceilingpic == sky;
            if above(f) || bs.map(|b| above(b)).unwrap_or(false) {
                return None;
            }
            return Some((ox + dx * (t - 1.0), oy + dy * (t - 1.0), z));
        }
        best
    }

    /// Whether the 16x16 square (sx, sy) (map units / 16) is known to player `pn` (Views §4), for the automap.
    pub fn square_known(&self, pn: usize, sx: i32, sy: i32) -> bool {
        if pn < 4 && self.allmap[pn] {
            return true;
        }
        match &self.lvl {
            Some(l) => l.known.square_known(pn, sx, sy),
            None => false,
        }
    }

    /// Whether player `pn` has the computer map or knows the square (convenience for the automap).
    pub fn square_known_game(&self, game: &Game, pn: usize, sx: i32, sy: i32) -> bool {
        game.players[pn].powers[PW_ALLMAP] != 0 || self.square_known(pn, sx, sy)
    }

    /// Views 2/3: what the pointer at (col,row) of the 640x400 picture aims at.
    pub fn aim_at(&self, game: &Game, view: u8, zoom: u8, col: i32, row: i32) -> Option<AimTarget> {
        if view < 2 {
            return None;
        }
        let pn = game.displayplayer;
        let mo = game.players[pn].mo?;
        let m = &game.mobjs[mo as usize];
        if (0..640).contains(&col) && (0..336).contains(&row) && self.iso.view == view {
            let id = self.iso.objid[(row * 640 + col) as usize];
            if id != u32::MAX {
                if let Some(t) = game.mobjs.get(id as usize) {
                    if !t.removed && t.flags & mf::SHOOTABLE != 0 && t.health > 0 && id != mo {
                        return Some(AimTarget::Point(t.x, t.y));
                    }
                }
            }
        }
        let mut iso = iso::Iso { view, k: [0.5, 1.0, 1.5][zoom.min(2) as usize], cx: fx(m.x), cy: fx(m.y), cz: self.ctr_z, ..iso::Iso::new_small() };
        iso.view = view;
        let (e, n) = iso.unproj(col as f32 + 0.5, row as f32 + 0.5, fx(m.floorz) - self.ctr_z);
        Some(AimTarget::Point(((iso.cx + e) * 65536.0) as i32, ((iso.cy + n) * 65536.0) as i32))
    }
}

#[cfg(test)]
mod tests;
