//! The level seen from above (VARIANT §5, Views §2, §4, §6).
use super::sprites::{load_sprites, Pic, SpriteDef};
use super::{Frame, LEVEL_ROWS, SCREENWIDTH};
use crate::game::defs::*;
use crate::game::fixed::*;
use crate::game::known::{line_blocks, Vis, VIS_RANGE};
use crate::game::level::*;
use crate::game::Game;
use std::collections::HashMap;

const C_WHITE: u8 = 4;
const C_LIGHTGREY: u8 = 88;
const C_MIDGREY: u8 = 98;
const C_DARKGREY: u8 = 105;
const C_BROWN: u8 = 68;
const C_BLUE: u8 = 200;
const C_YELLOW: u8 = 231;
const C_RED: u8 = 176;
const C_AIM: u8 = 184;
const C_WARN: u8 = 176;

/// Results of looking at the game before drawing (they need &mut Game, but change no result).
#[derive(Clone, Debug, Default)]
pub struct DisplayInfo {
    /// center of the object that an aim would find
    pub target: Option<(Fixed, Fixed)>,
    /// end of the aiming line, in map units
    pub aim_end: Option<(f64, f64)>,
}

/// What the picture found under the pointer.
#[derive(Clone, Debug, Default)]
pub struct PickResult {
    pub pointer_obj: Option<(Fixed, Fixed)>,
}

pub struct TopDown {
    sprites: Vec<SpriteDef>,
    pics: HashMap<usize, (Pic, Vec<Vec<i16>>)>,
    flats: HashMap<i32, Vec<u8>>,
    colormap: Vec<u8>,
    seen: Option<(usize, super::seen::Seen)>,
    // per frame buffers
    raw: Vec<u8>,
    lt: Vec<u8>,
    owner: Vec<u32>,
    nodes: Vec<[f64; 4]>,
}

/// Looks at the game for the overlays, without changing any result (chapter 05 §0.2).
pub fn display_info(g: &mut Game) -> DisplayInfo {
    let mut info = DisplayInfo::default();
    if g.gamestate != GameState::Level {
        return info;
    }
    let pn = g.displayplayer;
    let Some(mo) = g.players[pn].mo else { return info };
    if g.players[pn].playerstate == PlayerState::Dead || g.players[pn].health <= 0 {
        return info;
    }
    let saved_tm = g.tm.clone();
    let saved_icount = g.intercept_count;
    let saved_trace = g.trace;
    let saved_ints = std::mem::take(&mut g.intercepts);
    let saved_pure = g.pure_trace;
    g.pure_trace = true;
    let an = g.mobjs[mo].angle;
    g.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
    if let Some(t) = g.tm.linetarget {
        info.target = Some((g.mobjs[t].x, g.mobjs[t].y));
    }
    g.tm = saved_tm;
    g.intercept_count = saved_icount;
    g.trace = saved_trace;
    g.intercepts = saved_ints;
    g.pure_trace = saved_pure;

    // aiming line: up to the first blocking line, at most 1024 units
    let ox = g.mobjs[mo].x as f64 / 65536.0;
    let oy = g.mobjs[mo].y as f64 / 65536.0;
    let a = an as f64 / 4294967296.0 * std::f64::consts::TAU;
    let (dx, dy) = (a.cos() * 1024.0, a.sin() * 1024.0);
    let mut best = 1.0f64;
    for li in 0..g.map.lines.len() {
        if !line_blocks(&g.map, li) {
            continue;
        }
        let l = &g.map.lines[li];
        let v1 = &g.map.vertexes[l.v1];
        let v2 = &g.map.vertexes[l.v2];
        let (x1, y1) = (v1.x as f64 / 65536.0 - ox, v1.y as f64 / 65536.0 - oy);
        let (x2, y2) = (v2.x as f64 / 65536.0 - ox, v2.y as f64 / 65536.0 - oy);
        let (ex, ey) = (x2 - x1, y2 - y1);
        let den = dx * ey - dy * ex;
        if den.abs() < 1e-12 {
            continue;
        }
        let t = (x1 * ey - y1 * ex) / den;
        let u = (x1 * dy - y1 * dx) / den;
        if t > 0.0 && t < best && (0.0..=1.0).contains(&u) {
            best = t;
        }
    }
    info.aim_end = Some((ox + dx * best, oy + dy * best));
    info
}

impl TopDown {
    pub fn new(g: &Game) -> Result<TopDown, String> {
        let sprites = load_sprites(&g.wad)?;
        let colormap = g.wad.get("COLORMAP").ok_or("COLORMAP not found")?.to_vec();
        Ok(TopDown {
            sprites,
            pics: HashMap::new(),
            flats: HashMap::new(),
            colormap,
            seen: None,
            raw: vec![0; SCREENWIDTH * LEVEL_ROWS],
            lt: vec![0; SCREENWIDTH * LEVEL_ROWS],
            owner: vec![0; SCREENWIDTH * LEVEL_ROWS],
            nodes: Vec::new(),
        })
    }

    /// Marks the lines view 0 would draw (Views §1). Call once per picture.
    pub fn mark_seen(&mut self, g: &mut Game) {
        if g.gamestate != GameState::Level || g.am.active || g.gametic == 0 {
            return;
        }
        let pn = g.displayplayer;
        let Some(mo) = g.players[pn].mo else { return };
        let blocks = g.cfg.screenblocks.clamp(3, 11) as usize;
        let mut w = if blocks >= 10 { 320 } else { 32 * blocks };
        if g.cfg.detaillevel != 0 {
            w /= 2;
        }
        if self.seen.as_ref().map(|s| s.0) != Some(w) {
            self.seen = Some((w, super::seen::Seen::new(w)));
        }
        let (x, y, a) = (g.mobjs[mo].x, g.mobjs[mo].y, g.mobjs[mo].angle);
        self.seen.as_mut().unwrap().1.mark(&mut g.map, x, y, a);
    }

    fn pic(&mut self, wad: &crate::game::wad::Wad, lump: usize) -> &(Pic, Vec<Vec<i16>>) {
        self.pics.entry(lump).or_insert_with(|| {
            let p = Pic::decode(wad.data(lump));
            let d = p.to_dense();
            (p, d)
        })
    }

    fn flat(&mut self, g: &Game, pic: i32) -> &Vec<u8> {
        let t = *g.flattranslation.get(pic.max(0) as usize).unwrap_or(&pic);
        self.flats.entry(t).or_insert_with(|| {
            let lump = g.firstflat as i64 + t as i64;
            if lump >= 0 && (lump as usize) < g.wad.len() {
                let d = g.wad.data(lump as usize);
                let mut v = d.to_vec();
                v.resize(4096, 0);
                v
            } else {
                vec![0; 4096]
            }
        })
    }

    #[inline]
    fn cm(&self, table: usize, c: u8) -> u8 {
        self.colormap[table.min(33) * 256 + c as usize]
    }

    /// Draws the level into rows 0..336 of the frame. Returns what lies under the pointer.
    pub fn draw(&mut self, g: &Game, info: &DisplayInfo, f: &mut Frame) -> PickResult {
        let mut pick = PickResult::default();
        let w = SCREENWIDTH;
        let h = LEVEL_ROWS;
        for p in f.pixels[..w * h].iter_mut() {
            *p = 0;
        }
        let pn = g.displayplayer;
        let Some(body) = g.players[pn].mo else { return pick };
        let player = &g.players[pn];
        let k = g.view.scale() as f64 / 65536.0;
        let cx = g.mobjs[body].x as f64 / 65536.0;
        let cy = g.mobjs[body].y as f64 / 65536.0;
        let vis = Vis::new(&g.map, cx, cy, VIS_RANGE);
        let fixed = player.fixedcolormap as usize;
        let extralight = player.extralight;
        let allmap = player.powers[PW_ALLMAP] != 0;
        let known = &g.known;
        let map = &g.map;

        // the tree of splits as floating point
        self.nodes.clear();
        for n in &map.nodes {
            self.nodes.push([n.x as f64 / 65536.0, n.y as f64 / 65536.0, n.dx as f64 / 65536.0, n.dy as f64 / 65536.0]);
        }
        let sector_at = |nodes: &Vec<[f64; 4]>, x: f64, y: f64| -> usize {
            if nodes.is_empty() {
                return map.subsectors[0].sector;
            }
            let mut n = map.nodes.len() - 1;
            loop {
                let nd = &nodes[n];
                let side = if (y - nd[1]) * nd[2] - (x - nd[0]) * nd[3] >= 0.0 { 1 } else { 0 };
                let side = if nd[2] == 0.0 && nd[3] == 0.0 { 0 } else { side };
                let c = map.nodes[n].children[side];
                if c & NF_SUBSECTOR != 0 {
                    let ss = if c == 0xffff { 0 } else { (c & !NF_SUBSECTOR) as usize };
                    return map.subsectors[ss].sector;
                }
                n = c as usize;
            }
        };
        let light_table = |sec: usize| -> usize {
            let q = ((map.sectors[sec].lightlevel as i32) >> 4) + extralight;
            (31 - 2 * q.clamp(0, 15)) as usize
        };

        // make sure all floor flats are loaded
        let mut flatpics: Vec<i32> = map.sectors.iter().map(|s| s.floorpic).collect();
        flatpics.sort();
        flatpics.dedup();
        for fp in flatpics {
            let _ = self.flat(g, fp);
        }

        // 1. floors
        {
            let flats = &self.flats;
            let nodes = &self.nodes;
            let colormap = &self.colormap;
            let skyflat = g.skyflatnum;
            let raw_rows = self.raw.chunks_mut(w * 16);
            let lt_rows = self.lt.chunks_mut(w * 16);
            let out_rows = f.pixels[..w * h].chunks_mut(w * 16);
            std::thread::scope(|s| {
                for (band, ((raw, lt), out)) in raw_rows.zip(lt_rows).zip(out_rows).enumerate() {
                    let vis = &vis;
                    s.spawn(move || {
                        for (i, px) in out.iter_mut().enumerate() {
                            let row = band * 16 + i / w;
                            let col = i % w;
                            let x = cx + (col as f64 + 0.5 - 320.0) / k;
                            let y = cy + (168.0 - row as f64 - 0.5) / k;
                            let sec = sector_at(nodes, x, y);
                            let visible = vis.visible(x, y);
                            let kn = visible || allmap || known.is_known(pn, sec, x, y);
                            if !kn {
                                *px = 0;
                                lt[i] = 255;
                                continue;
                            }
                            let s = &map.sectors[sec];
                            let fp = s.floorpic;
                            let c = if fp == skyflat {
                                lt[i] = 254;
                                *px = 0;
                                raw[i] = 0;
                                continue;
                            } else {
                                let t = *g.flattranslation.get(fp.max(0) as usize).unwrap_or(&fp);
                                let fl = &flats[&t];
                                let u = (x.floor() as i64 & 63) as usize;
                                let v = ((-(y.floor() as i64) - 1) & 63) as usize;
                                fl[v * 64 + u]
                            };
                            let mut table = if fixed != 0 { fixed } else { light_table(sec) };
                            if !visible {
                                table = if fixed != 0 { 31 } else { (table + 12).min(31) };
                            }
                            raw[i] = c;
                            lt[i] = table as u8;
                            *px = colormap[table.min(33) * 256 + c as usize];
                        }
                    });
                }
            });
        }

        let to_screen = |x: f64, y: f64| -> (f64, f64) { (320.0 + (x - cx) * k, 168.0 - (y - cy) * k) };

        // objects that are drawn: center visible
        let mut objs: Vec<usize> = Vec::new();
        for t in &g.thinkers {
            if let crate::game::Thinker::Mobj(id) = *t {
                let m = &g.mobjs[id];
                if m.removed || m.flags & MF_NOSECTOR != 0 {
                    continue;
                }
                let (mx, my) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
                let (sx, sy) = to_screen(mx, my);
                if sx < -200.0 || sx > 840.0 || sy < -300.0 || sy > 536.0 {
                    continue;
                }
                if !vis.visible(mx, my) {
                    continue;
                }
                objs.push(id);
            }
        }

        // 2. dark spots under objects above their floor
        for &id in &objs {
            let m = &g.mobjs[id];
            if m.z <= m.floorz {
                continue;
            }
            let (sx, sy) = to_screen(m.x as f64 / 65536.0, m.y as f64 / 65536.0);
            let rx = (m.radius as f64 / 65536.0 * k).max(1.0);
            let ry = rx / 2.0;
            let (x0, x1) = ((sx - rx).floor() as i32, (sx + rx).ceil() as i32);
            let (y0, y1) = ((sy - ry).floor() as i32, (sy + ry).ceil() as i32);
            for yy in y0.max(0)..y1.min(h as i32) {
                for xx in x0.max(0)..x1.min(w as i32) {
                    let ex = (xx as f64 + 0.5 - sx) / rx;
                    let ey = (yy as f64 + 0.5 - sy) / ry;
                    if ex * ex + ey * ey > 1.0 {
                        continue;
                    }
                    let i = yy as usize * w + xx as usize;
                    let t = self.lt[i];
                    if t >= 254 {
                        continue;
                    }
                    let nt = (t as usize + 10).min(31);
                    f.pixels[i] = self.cm(nt, self.raw[i]);
                }
            }
        }

        // 3. lines of the map
        for li in 0..map.lines.len() {
            let l = &map.lines[li];
            let v1 = &map.vertexes[l.v1];
            let v2 = &map.vertexes[l.v2];
            let (ax, ay) = (v1.x as f64 / 65536.0, v1.y as f64 / 65536.0);
            let (bx, by) = (v2.x as f64 / 65536.0, v2.y as f64 / 65536.0);
            let (s1x, s1y) = to_screen(ax, ay);
            let (s2x, s2y) = to_screen(bx, by);
            if (s1x < -4.0 && s2x < -4.0) || (s1x > 644.0 && s2x > 644.0) || (s1y < -4.0 && s2y < -4.0) || (s1y > 340.0 && s2y > 340.0) {
                continue;
            }
            let front = l.frontsector;
            let secret = l.flags as i32 & ML_SECRET != 0;
            let (color, width) = match l.backsector {
                None => (C_LIGHTGREY, 3),
                Some(_) if secret => (C_LIGHTGREY, 3),
                Some(b) => {
                    let fs = &map.sectors[front];
                    let bs = &map.sectors[b];
                    let top = fs.ceilingheight.min(bs.ceilingheight);
                    let bottom = fs.floorheight.max(bs.floorheight);
                    let diff = ((fs.floorheight as i64 - bs.floorheight as i64).abs()) >> 16;
                    if (top as i64 - bottom as i64) <= 0 {
                        let c = match l.special {
                            26 | 32 | 99 | 133 => C_BLUE,
                            27 | 34 | 136 | 137 => C_YELLOW,
                            28 | 33 | 134 | 135 => C_RED,
                            _ => C_BROWN,
                        };
                        (c, 3)
                    } else if diff > 24 {
                        (C_MIDGREY, 2)
                    } else if diff >= 1 {
                        (C_DARKGREY, 1)
                    } else {
                        continue;
                    }
                }
            };
            let back = l.backsector;
            let table_of = |sec: usize| if fixed != 0 { fixed } else { light_table(sec) };
            let base_table = match back {
                Some(b) => table_of(front).min(table_of(b)),
                None => table_of(front),
            };
            // normal toward the front (right side from v1 to v2)
            let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1e-9);
            let (nx, ny) = ((by - ay) / len, -(bx - ax) / len);
            let steps = ((s2x - s1x).abs().max((s2y - s1y).abs()).ceil() as i32).max(1);
            for st in 0..=steps {
                let t = st as f64 / steps as f64;
                let px = s1x + (s2x - s1x) * t;
                let py = s1y + (s2y - s1y) * t;
                if px < -2.0 || px > 642.0 || py < -2.0 || py > 338.0 {
                    continue;
                }
                let mx = ax + (bx - ax) * t;
                let my = ay + (by - ay) * t;
                let fvis = vis.visible(mx + nx, my + ny);
                let bvis = back.is_some() && vis.visible(mx - nx, my - ny);
                let table = if fvis || bvis {
                    base_table
                } else {
                    let kf = allmap || known.is_known(pn, front, mx + nx, my + ny);
                    let kb = match back {
                        Some(b) => allmap || known.is_known(pn, b, mx - nx, my - ny),
                        None => false,
                    };
                    if !(kf || kb) {
                        continue;
                    }
                    if fixed != 0 { 31 } else { (base_table + 12).min(31) }
                };
                let c = self.cm(table, color);
                let half = (width as f64) / 2.0;
                let x0 = (px - half).round() as i32;
                let y0 = (py - half).round() as i32;
                for yy in y0..y0 + width {
                    if yy < 0 || yy >= h as i32 {
                        continue;
                    }
                    for xx in x0..x0 + width {
                        if xx < 0 || xx >= w as i32 {
                            continue;
                        }
                        f.pixels[yy as usize * w + xx as usize] = c;
                    }
                }
            }
        }

        // 4. aiming line, one pixel in eight
        if let Some((ex, ey)) = info.aim_end {
            let (s1x, s1y) = to_screen(cx, cy);
            let (s2x, s2y) = to_screen(ex, ey);
            let steps = (s2x - s1x).abs().max((s2y - s1y).abs()).ceil() as i32;
            let mut st = 8;
            while st <= steps {
                let t = st as f64 / steps.max(1) as f64;
                let px = (s1x + (s2x - s1x) * t).floor() as i32;
                let py = (s1y + (s2y - s1y) * t).floor() as i32;
                if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                    f.pixels[py as usize * w + px as usize] = C_AIM;
                }
                st += 8;
            }
        }

        // 5. objects from north to south
        objs.sort_by(|a, b| g.mobjs[*b].y.cmp(&g.mobjs[*a].y));
        for o in self.owner.iter_mut() {
            *o = 0;
        }
        let mut body_pixels: Vec<(usize, u8)> = Vec::new();
        let ptr = if g.input.mouse_aims { Some((g.input.pointer_col, g.input.pointer_row)) } else { None };
        for (order, &id) in objs.iter().enumerate() {
            let m = &g.mobjs[id];
            let sdef = match self.sprites.get(m.sprite as usize) {
                Some(s) => s,
                None => continue,
            };
            let frame = (m.frame & 0x7fff) as usize;
            let Some(fr) = sdef.frames.get(frame) else { continue };
            let rot = if fr.rotate {
                (ANG90.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize
            } else {
                0
            };
            let Some(r) = fr.rots[rot] else { continue };
            let flip = r.flip;
            let fullbright = m.frame & 0x8000 != 0;
            let shadow = m.flags & MF_SHADOW != 0;
            let trans = ((m.flags & MF_TRANSLATION) >> MF_TRANSSHIFT) as u8;
            let sec = g.map.subsectors[m.subsector].sector;
            let table = if fixed != 0 {
                fixed
            } else if fullbright {
                0
            } else {
                light_table(sec)
            };
            let (sx, mut sy) = to_screen(m.x as f64 / 65536.0, m.y as f64 / 65536.0);
            if m.z > m.floorz {
                sy -= (m.z as f64 - m.floorz as f64) / 65536.0 / 2.0 * k;
            }
            let wad = &g.wad;
            let (pic, dense) = {
                let p = self.pic(wad, r.lump);
                (p.0.clone(), p.1.clone())
            };
            let left = sx - pic.leftoffset as f64 * k;
            let top = sy - pic.topoffset as f64 * k;
            let x0 = left.floor() as i32;
            let x1 = (left + pic.width as f64 * k).ceil() as i32;
            let y0 = top.floor() as i32;
            let y1 = (top + pic.height as f64 * k).ceil() as i32;
            let is_body = id == body;
            let pickable = m.flags & MF_SHOOTABLE != 0 && m.health > 0 && !is_body;
            for yy in y0.max(0)..y1.min(h as i32) {
                let v = ((yy as f64 + 0.5 - top) / k).floor() as i32;
                if v < 0 || v >= pic.height {
                    continue;
                }
                for xx in x0.max(0)..x1.min(w as i32) {
                    let mut u = ((xx as f64 + 0.5 - left) / k).floor() as i32;
                    if u < 0 || u >= pic.width {
                        continue;
                    }
                    if flip {
                        u = pic.width - 1 - u;
                    }
                    let c = dense[u as usize][v as usize];
                    if c < 0 {
                        continue;
                    }
                    let i = yy as usize * w + xx as usize;
                    if shadow {
                        f.pixels[i] = self.cm(6, f.pixels[i]);
                    } else {
                        let mut c = c as u8;
                        if trans != 0 && (0x70..=0x7f).contains(&c) {
                            c = match trans {
                                1 => 0x60,
                                2 => 0x40,
                                _ => 0x20,
                            } + (c - 0x70);
                        }
                        let pc = self.cm(table, c);
                        f.pixels[i] = pc;
                        if is_body {
                            body_pixels.push((i, pc));
                        }
                    }
                    self.owner[i] = order as u32 + 1;
                    if pickable && ptr == Some((xx, yy)) {
                        pick.pointer_obj = Some((m.x, m.y));
                    }
                }
            }
        }
        // the player is never lost: checkerboard where something hides the body
        if let Some(bo) = objs.iter().position(|&id| id == body) {
            for (i, c) in body_pixels {
                if self.owner[i] != bo as u32 + 1 && ((i % w) + (i / w)) % 2 == 0 {
                    f.pixels[i] = c;
                }
            }
        }

        // over the picture: target mark, warnings, pointer
        if let Some((tx, ty)) = info.target {
            let (sx, sy) = to_screen(tx as f64 / 65536.0, ty as f64 / 65536.0);
            let (x0, y0) = (sx.round() as i32 - 2, sy.round() as i32 - 2);
            for yy in y0..y0 + 4 {
                for xx in x0..x0 + 4 {
                    if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h {
                        f.pixels[yy as usize * w + xx as usize] = C_WHITE;
                    }
                }
            }
        }
        for t in &g.thinkers {
            let crate::game::Thinker::Mobj(id) = *t else { continue };
            let m = &g.mobjs[id];
            if m.removed || m.health <= 0 {
                continue;
            }
            if m.flags & MF_COUNTKILL == 0 && m.kind != crate::game::data::mt::LOST_SOUL {
                continue;
            }
            if m.target != Some(body) {
                continue;
            }
            let (mx, my) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
            let (sx, sy) = to_screen(mx, my);
            if sx >= 0.0 && sx < 640.0 && sy >= 0.0 && sy < 336.0 {
                continue;
            }
            if !Vis::visible_exact(&g.map, cx, cy, mx, my) {
                continue;
            }
            draw_warning(f, sx, sy);
        }
        if let Some((pcx, pcy)) = ptr {
            for d in -4..=4 {
                for (xx, yy) in [(pcx + d, pcy), (pcx, pcy + d)] {
                    if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h {
                        f.pixels[yy as usize * w + xx as usize] = C_WHITE;
                    }
                }
            }
        }
        pick
    }
}

/// A red triangle at the edge of the level area, pointing toward (sx, sy) (VARIANT §5).
fn draw_warning(f: &mut Frame, sx: f64, sy: f64) {
    let (ox, oy) = (320.0, 168.0);
    let (dx, dy) = (sx - ox, sy - oy);
    // where the line leaves the area [0,640) × [0,336)
    let mut t = f64::INFINITY;
    if dx > 0.0 {
        t = t.min((639.0 - ox) / dx);
    }
    if dx < 0.0 {
        t = t.min((0.0 - ox) / dx);
    }
    if dy > 0.0 {
        t = t.min((335.0 - oy) / dy);
    }
    if dy < 0.0 {
        t = t.min((0.0 - oy) / dy);
    }
    let (ex, ey) = (ox + dx * t, oy + dy * t);
    // which edge: the tip touches it and points outward
    let (tipx, tipy) = (ex.round().clamp(0.0, 639.0), ey.round().clamp(0.0, 335.0));
    let (nx, ny): (f64, f64) = if tipx <= 0.0 {
        (-1.0, 0.0)
    } else if tipx >= 639.0 {
        (1.0, 0.0)
    } else if tipy <= 0.0 {
        (0.0, -1.0)
    } else {
        (0.0, 1.0)
    };
    // 9 wide, 6 deep
    for depth in 0..6 {
        let half = (depth as f64 * 4.0 / 5.0).round() as i32;
        for s in -half..=half {
            let x = tipx as i32 - (nx as i32) * depth + (ny.abs() as i32) * s;
            let y = tipy as i32 - (ny as i32) * depth + (nx.abs() as i32) * s;
            if x >= 0 && y >= 0 && x < 640 && y < 336 {
                f.pixels[y as usize * 640 + x as usize] = C_WARN;
            }
        }
    }
}
