//! The level seen straight from above, north up (VARIANT §5, Views §2, §4, §6).

use super::knowledge::{fx, Geometry, Knowledge, VisBuf};
use super::screen::{Gfx, Screen, LEVELH, SCREENW};
use super::seen;
use crate::game::*;
use std::collections::HashMap;
use std::rc::Rc;

const CX: f64 = 320.0;
const CY: f64 = 168.0;
const TRANSPARENT: u16 = 0x100;

/// A picture of a sprite as a dense image of color numbers (TRANSPARENT where empty).
struct SpriteImg {
    w: i32,
    h: i32,
    lo: i32,
    to: i32,
    px: Vec<u16>, // column major: px[x * h + y]
}

#[derive(Clone, Copy, Default)]
struct FrameRot {
    lump: Option<usize>,
    flip: bool,
}

struct Colors {
    black: u8,
    white: u8,
    light_grey: u8,
    mid_grey: u8,
    dark_grey: u8,
    brown: u8,
    blue: u8,
    yellow: u8,
    red: u8,
    dark_red: u8,
    warning: u8,
}

struct Drawn {
    id: MobjId,
    sx: f64,
    sy: f64,
    rot: FrameRot,
    table: Option<usize>,
    shadow: bool,
    translation: u32,
    aimable: bool,
}

pub struct TopDown {
    geo: Geometry,
    know: Knowledge,
    vis: VisBuf,
    /// sprites: for each sprite number, for each frame, 8 rotations
    sprites: Vec<Vec<[FrameRot; 8]>>,
    imgs: HashMap<usize, Rc<SpriteImg>>,
    colors: Colors,
    secbuf: Vec<i32>,
    tabbuf: Vec<u8>,
    rawbuf: Vec<u8>,
    objbuf: Vec<u32>,
    aimbuf: Vec<u32>,
    drawn_ids: Vec<MobjId>,
    translations: [[u8; 256]; 3],
    level_key: (String, usize),
}

/// The scale in pixels per map unit for a zoom index.
pub fn scale(zoom: usize) -> f64 {
    [0.375, 0.5, 0.75][zoom.min(2)]
}

impl TopDown {
    pub fn scale(zoom: usize) -> f64 {
        scale(zoom)
    }

    pub fn new(gfx: &Gfx) -> TopDown {
        let colors = Colors {
            black: gfx.nearest(0, 0, 0),
            white: gfx.nearest(255, 255, 255),
            light_grey: gfx.nearest(200, 200, 200),
            mid_grey: gfx.nearest(128, 128, 128),
            dark_grey: gfx.nearest(80, 80, 80),
            brown: gfx.nearest(150, 100, 50),
            blue: gfx.nearest(40, 80, 255),
            yellow: gfx.nearest(255, 220, 0),
            red: gfx.nearest(230, 0, 0),
            dark_red: gfx.nearest(150, 0, 0),
            warning: 176,
        };
        let mut translations = [[0u8; 256]; 3];
        for (t, base) in [(0usize, 0x60u8), (1, 0x40), (2, 0x20)] {
            for i in 0..256 {
                translations[t][i] = if (0x70..=0x7f).contains(&i) { base + (i as u8 & 0xf) } else { i as u8 };
            }
        }
        let n = SCREENW * LEVELH;
        let mut td = TopDown {
            geo: Geometry { polys: Vec::new() },
            know: Knowledge::default(),
            vis: VisBuf::default(),
            sprites: Vec::new(),
            imgs: HashMap::new(),
            colors,
            secbuf: vec![-1; n],
            tabbuf: vec![0; n],
            rawbuf: vec![0; n],
            objbuf: vec![u32::MAX; n],
            aimbuf: vec![u32::MAX; n],
            drawn_ids: Vec::new(),
            translations,
            level_key: (String::new(), 0),
        };
        td.init_sprites(gfx);
        td
    }

    fn init_sprites(&mut self, gfx: &Gfx) {
        let wad = &gfx.wad;
        let lumps = wad.range("S_START", "S_END");
        let mut byname: HashMap<String, Vec<usize>> = HashMap::new();
        for &l in &lumps {
            let n = &wad.lumps[l].name;
            if n.len() >= 6 {
                byname.entry(n[..4].to_string()).or_default().push(l);
            }
        }
        for name in crate::game::info::SPRNAMES.iter() {
            let mut frames: Vec<[FrameRot; 8]> = Vec::new();
            let set = |frames: &mut Vec<[FrameRot; 8]>, f: usize, r: usize, lump: usize, flip: bool| {
                if frames.len() <= f {
                    frames.resize(f + 1, [FrameRot::default(); 8]);
                }
                if r == 0 {
                    for k in 0..8 {
                        frames[f][k] = FrameRot { lump: Some(lump), flip };
                    }
                } else if r <= 8 {
                    frames[f][r - 1] = FrameRot { lump: Some(lump), flip };
                }
            };
            if let Some(ls) = byname.get(*name) {
                for &l in ls {
                    let n = wad.lumps[l].name.as_bytes();
                    let f = (n[4].wrapping_sub(b'A')) as usize;
                    let r = (n[5].wrapping_sub(b'0')) as usize;
                    if f < 29 {
                        set(&mut frames, f, r, l, false);
                    }
                    if n.len() >= 8 {
                        let f2 = (n[6].wrapping_sub(b'A')) as usize;
                        let r2 = (n[7].wrapping_sub(b'0')) as usize;
                        if f2 < 29 {
                            set(&mut frames, f2, r2, l, true);
                        }
                    }
                }
            }
            self.sprites.push(frames);
        }
    }

    fn img(&mut self, gfx: &Gfx, lump: usize) -> Rc<SpriteImg> {
        if let Some(i) = self.imgs.get(&lump) {
            return i.clone();
        }
        let p = crate::wad::Patch::parse(&gfx.wad.lumps[lump].data);
        let (w, h) = (p.width.max(0), p.height.max(0));
        let mut px = vec![TRANSPARENT; (w * h) as usize];
        for (x, col) in p.columns.iter().enumerate() {
            for (top, data) in col {
                for (i, &c) in data.iter().enumerate() {
                    let y = top + i as i32;
                    if y >= 0 && y < h {
                        px[x * h as usize + y as usize] = c as u16;
                    }
                }
            }
        }
        let img = Rc::new(SpriteImg { w, h, lo: p.leftoffset, to: p.topoffset, px });
        self.imgs.insert(lump, img.clone());
        img
    }

    pub fn level_started(&mut self, game: &Game) {
        self.geo = Geometry::new(&game.level);
        self.know = Knowledge::new(&game.level, &self.geo);
        self.vis.valid = false;
        self.level_key = (game.level.name.clone(), game.level.lines.len());
    }

    fn ensure_level(&mut self, game: &Game) {
        if self.level_key != (game.level.name.clone(), game.level.lines.len()) {
            self.level_started(game);
        }
    }

    pub fn reset_knowledge(&mut self, player: usize) {
        self.know.reset(player);
    }

    pub fn reset_all_knowledge(&mut self) {
        for p in 0..MAXPLAYERS {
            self.know.reset(p);
        }
    }

    /// After every tic: the known squares of every player.
    pub fn after_tic(&mut self, game: &Game) {
        self.ensure_level(game);
        for p in 0..MAXPLAYERS {
            if !game.playeringame[p] {
                continue;
            }
            let Some(mo) = game.players[p].mo else { continue };
            let m = game.mo(mo);
            self.know.update(&game.level, p, fx(m.x), fx(m.y));
        }
    }

    /// The drawn, living, shootable object under a pixel of the last picture.
    pub fn object_at(&self, col: i32, row: i32) -> Option<MobjId> {
        if col < 0 || row < 0 || col >= SCREENW as i32 || row >= LEVELH as i32 {
            return None;
        }
        let i = self.aimbuf[row as usize * SCREENW + col as usize];
        if i == u32::MAX {
            None
        } else {
            self.drawn_ids.get(i as usize).copied()
        }
    }

    fn light_table(lightlevel: i32, extralight: i32) -> usize {
        let q = ((lightlevel >> 4) + extralight).clamp(0, 15);
        (31 - 2 * q) as usize
    }

    /// Draws the level area (rows 0..336) for the display player.
    pub fn draw(&mut self, game: &mut Game, gfx: &Gfx, scr: &mut Screen, zoom: usize, pointer: Option<(i32, i32)>, screenblocks: i32, detail_low: bool) {
        self.ensure_level(game);
        let area = SCREENW * LEVELH;
        scr.pixels[..area].fill(self.colors.black);
        self.objbuf.fill(u32::MAX);
        self.aimbuf.fill(u32::MAX);
        self.drawn_ids.clear();
        let dp = game.displayplayer;
        let Some(body) = game.players[dp].mo else { return };
        seen::mark_seen_lines(game, screenblocks, detail_low);

        let k = scale(zoom);
        let bm = game.mo(body).clone();
        let (cx, cy) = (fx(bm.x), fx(bm.y));
        let player = &game.players[dp];
        let extralight = player.extralight;
        let fixed = if player.fixedcolormap != 0 { Some(player.fixedcolormap as usize) } else { None };
        let allmap = player.powers[PW_ALLMAP] != 0;
        let dead = player.health <= 0 || bm.health <= 0;
        self.vis.build(&game.level, cx, cy);

        // ---- the sector of each pixel ----
        self.secbuf.fill(-1);
        let (vx0, vx1) = (cx - CX / k - 2.0, cx + CX / k + 2.0);
        let (vy0, vy1) = (cy - (LEVELH as f64 - CY) / k - 2.0, cy + CY / k + 2.0);
        for poly in &self.geo.polys {
            if poly.pts.len() < 3 || poly.bbox[2] < vx0 || poly.bbox[0] > vx1 || poly.bbox[3] < vy0 || poly.bbox[1] > vy1 {
                continue;
            }
            let pts: Vec<(f64, f64)> = poly.pts.iter().map(|&(x, y)| (CX + (x - cx) * k, CY - (y - cy) * k)).collect();
            fill_poly(&pts, &mut self.secbuf, poly.sector as i32);
        }

        // ---- floors: visible / known / unknown ----
        let sec_info: Vec<(usize, bool, usize)> = game
            .level
            .sectors
            .iter()
            .map(|s| {
                let fp = game.flattranslation.get(s.floorpic as usize).copied().unwrap_or(s.floorpic) as usize;
                (fp, s.floorpic == game.skyflatnum, Self::light_table(s.lightlevel, extralight))
            })
            .collect();
        {
            let secbuf = &self.secbuf;
            let vis = &self.vis;
            let know = &self.know;
            let colormaps = &gfx.colormaps;
            let flats = &gfx.flats;
            let black = self.colors.black;
            let sec_info = &sec_info;
            let nthreads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 8);
            let mut buckets: Vec<Vec<(usize, &mut [u8], &mut [u8], &mut [u8])>> = (0..nthreads).map(|_| Vec::new()).collect();
            for (row, ((pix, tab), raw)) in scr.pixels[..area]
                .chunks_mut(SCREENW)
                .zip(self.tabbuf.chunks_mut(SCREENW))
                .zip(self.rawbuf.chunks_mut(SCREENW))
                .enumerate()
            {
                buckets[row % nthreads].push((row, pix, tab, raw));
            }
            std::thread::scope(|s| {
                for bucket in buckets {
                    s.spawn(move || {
                        let mut memo: (usize, usize, bool) = (usize::MAX, 0, false);
                        for (row, pix, tab, raw) in bucket {
                        for (col, p) in pix.iter_mut().enumerate() {
                            let i = col;
                            let sec = secbuf[row * SCREENW + col];
                            tab[i] = 255;
                            if sec < 0 {
                                continue;
                            }
                            let sec = sec as usize;
                            let mx = cx + (col as f64 + 0.5 - CX) / k;
                            let my = cy + (CY - (row as f64 + 0.5)) / k;
                            let visible = vis.visible(mx, my);
                            let mut table = match fixed {
                                Some(f) => f,
                                None => sec_info[sec].2,
                            };
                            if !visible {
                                let kn = allmap || match know.square_of(mx, my) {
                                    None => false,
                                    Some(sq) => {
                                        if memo.0 != sq || memo.1 != sec {
                                            memo = (sq, sec, know.known_sq(dp, sq, sec));
                                        }
                                        memo.2
                                    }
                                };
                                if !kn {
                                    continue;
                                }
                                table = if fixed.is_some() { 31 } else { (table + 12).min(31) };
                            }
                            let (fp, sky, _) = sec_info[sec];
                            if sky {
                                *p = black;
                                continue;
                            }
                            let u = (mx.floor() as i64 & 63) as usize;
                            let v = ((-my).floor() as i64 & 63) as usize;
                            let c = flats.get(fp).map(|f| f[v * 64 + u]).unwrap_or(0);
                            raw[i] = c;
                            tab[i] = table as u8;
                            *p = colormaps[table * 256 + c as usize];
                        }
                        }
                    });
                }
            });
        }

        // ---- objects to draw ----
        let mut list: Vec<Drawn> = Vec::new();
        let mut order: Vec<(MobjId, Fixed)> = Vec::new();
        for t in &game.thinkers {
            if let Thinker::Mobj(id) = t {
                let m = &game.mobjs[*id as usize];
                if m.removed {
                    continue;
                }
                if *id != body && !self.vis.visible(fx(m.x), fx(m.y)) {
                    continue;
                }
                order.push((*id, m.y));
            }
        }
        order.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (id, _) in order {
            let m = &game.mobjs[id as usize];
            let Some(frames) = self.sprites.get(m.sprite) else { continue };
            let fr = (m.frame & FF_FRAMEMASK) as usize;
            let Some(rots) = frames.get(fr) else { continue };
            let rot = ((ANG90.wrapping_sub(m.angle)).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            let r = rots[rot];
            if r.lump.is_none() {
                continue;
            }
            let lift = fx(m.z - m.floorz).max(0.0) * k / 2.0;
            let sx = CX + (fx(m.x) - cx) * k;
            let sy = CY - (fx(m.y) - cy) * k - lift;
            let sec = game.level.subsectors[m.subsector].sector;
            let table = if let Some(f) = fixed {
                Some(f)
            } else if m.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(Self::light_table(game.level.sectors[sec].lightlevel, extralight))
            };
            list.push(Drawn {
                id,
                sx,
                sy,
                rot: r,
                table,
                shadow: m.flags & MF_SHADOW != 0,
                translation: (m.flags & MF_TRANSLATION) >> MF_TRANSSHIFT,
                aimable: id != body && m.health > 0 && m.flags & MF_SHOOTABLE != 0,
            });
        }

        // ---- dark spots under objects above their floor ----
        for d in &list {
            let m = &game.mobjs[d.id as usize];
            if m.z <= m.floorz {
                continue;
            }
            let img = self.img(gfx, d.rot.lump.unwrap());
            let w = img.w as f64 * k;
            let fxp = CX + (fx(m.x) - cx) * k;
            let fyp = CY - (fx(m.y) - cy) * k;
            let (rx, ry) = (w / 2.0, w / 4.0);
            if rx < 0.5 {
                continue;
            }
            for y in (fyp - ry).floor() as i32..=(fyp + ry).ceil() as i32 {
                for x in (fxp - rx).floor() as i32..=(fxp + rx).ceil() as i32 {
                    if x < 0 || y < 0 || x >= SCREENW as i32 || y >= LEVELH as i32 {
                        continue;
                    }
                    let ex = (x as f64 + 0.5 - fxp) / rx;
                    let ey = (y as f64 + 0.5 - fyp) / ry;
                    if ex * ex + ey * ey > 1.0 {
                        continue;
                    }
                    let i = y as usize * SCREENW + x as usize;
                    let t = self.tabbuf[i];
                    if t == 255 {
                        continue;
                    }
                    let nt = (t as usize + 10).min(31);
                    self.tabbuf[i] = nt as u8;
                    scr.pixels[i] = gfx.colormaps[nt * 256 + self.rawbuf[i] as usize];
                }
            }
        }

        // ---- lines of the map ----
        self.draw_lines(game, gfx, scr, k, cx, cy, extralight, fixed, allmap, dp);

        // ---- aiming line ----
        if !dead {
            let ang = bm.angle as f64 / 4294967296.0 * 2.0 * std::f64::consts::PI;
            let (dx, dy) = (ang.cos(), ang.sin());
            let mut dist = 1024.0f64;
            for s in &self.vis.segs {
                if let Some(t) = ray_seg(cx, cy, dx, dy, s) {
                    if t < dist {
                        dist = t;
                    }
                }
            }
            let len_px = dist * k;
            let mut i = 8.0;
            while i <= len_px {
                let x = CX + dx * i;
                let y = CY - dy * i;
                let (xi, yi) = (x.floor() as i32, y.floor() as i32);
                if xi >= 0 && yi >= 0 && xi < SCREENW as i32 && yi < LEVELH as i32 {
                    scr.pixels[yi as usize * SCREENW + xi as usize] = self.colors.dark_red;
                }
                i += 8.0;
            }
        }

        // ---- objects, north to south ----
        let mut body_idx = None;
        for (li, d) in list.iter().enumerate() {
            if d.id == body {
                body_idx = Some(li);
            }
            let img = self.img(gfx, d.rot.lump.unwrap());
            self.drawn_ids.push(d.id);
            self.draw_sprite(gfx, scr, &img, d, k, li as u32, false);
        }
        // the viewed player is never lost: chess board where something nearer hides the body
        if let Some(bi) = body_idx {
            let d = &list[bi];
            let img = self.img(gfx, d.rot.lump.unwrap());
            self.draw_sprite(gfx, scr, &img, d, k, bi as u32, true);
        }

        // ---- target mark ----
        if !dead {
            if let Some(t) = game.player_aim_target(dp) {
                let m = &game.mobjs[t as usize];
                let lift = fx(m.z - m.floorz).max(0.0) * k / 2.0;
                let sx = CX + (fx(m.x) - cx) * k;
                let sy = CY - (fx(m.y) - cy) * k - lift - fx(m.height) / 2.0 * k;
                let (x0, y0) = (sx.round() as i32 - 2, sy.round() as i32 - 2);
                for y in y0..y0 + 4 {
                    for x in x0..x0 + 4 {
                        put(scr, x, y, self.colors.white);
                    }
                }
            }
        }

        // ---- warnings ----
        for t in &game.thinkers {
            let Thinker::Mobj(id) = t else { continue };
            let m = &game.mobjs[*id as usize];
            if m.removed || m.health <= 0 || (m.flags & MF_COUNTKILL == 0 && m.kind != MT_SKULL) || m.target != Some(body) {
                continue;
            }
            let sx = CX + (fx(m.x) - cx) * k;
            let sy = CY - (fx(m.y) - cy) * k;
            if sx >= 0.0 && sx < SCREENW as f64 && sy >= 0.0 && sy < LEVELH as f64 {
                continue;
            }
            if !self.vis.visible(fx(m.x), fx(m.y)) {
                continue;
            }
            self.draw_warning(scr, sx, sy);
        }

        // ---- pointer ----
        if let Some((pc, pr)) = pointer {
            for i in -4..=4 {
                put(scr, pc + i, pr, self.colors.white);
                put(scr, pc, pr + i, self.colors.white);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprite(&mut self, gfx: &Gfx, scr: &mut Screen, img: &SpriteImg, d: &Drawn, k: f64, idx: u32, chess: bool) {
        let left = d.sx - img.lo as f64 * k;
        let top = d.sy - img.to as f64 * k;
        let right = left + img.w as f64 * k;
        let bottom = top + img.h as f64 * k;
        let x0 = (left - 0.5).ceil().max(0.0) as i32;
        let x1 = ((right - 0.5).ceil() as i32).min(SCREENW as i32);
        let y0 = (top - 0.5).ceil().max(0.0) as i32;
        let y1 = ((bottom - 0.5).ceil() as i32).min(LEVELH as i32);
        let cmap = d.table.map(|t| gfx.colormap(t));
        let trans = if d.translation > 0 { Some(&self.translations[(d.translation as usize - 1).min(2)]) } else { None };
        let shadow_map = gfx.colormap(6);
        for x in x0..x1 {
            let mut tx = ((x as f64 + 0.5 - left) / k) as i32;
            if tx < 0 || tx >= img.w {
                continue;
            }
            if d.rot.flip {
                tx = img.w - 1 - tx;
            }
            let col = &img.px[(tx * img.h) as usize..((tx + 1) * img.h) as usize];
            for y in y0..y1 {
                let ty = ((y as f64 + 0.5 - top) / k) as i32;
                if ty < 0 || ty >= img.h {
                    continue;
                }
                let c = col[ty as usize];
                if c == TRANSPARENT {
                    continue;
                }
                let i = y as usize * SCREENW + x as usize;
                if chess {
                    if self.objbuf[i] == idx || (x + y) & 1 != 0 {
                        continue;
                    }
                } else {
                    self.objbuf[i] = idx;
                    if d.aimable {
                        self.aimbuf[i] = idx;
                    }
                }
                if d.shadow && !chess {
                    scr.pixels[i] = shadow_map[scr.pixels[i] as usize];
                    continue;
                }
                let mut c = c as u8;
                if let Some(t) = trans {
                    c = t[c as usize];
                }
                if let Some(m) = cmap {
                    c = m[c as usize];
                }
                scr.pixels[i] = c;
            }
        }
    }

    fn draw_warning(&self, scr: &mut Screen, sx: f64, sy: f64) {
        // where the line from the center to the object leaves the level area
        let (w, h) = (SCREENW as f64, LEVELH as f64);
        let (dx, dy) = (sx - CX, sy - CY);
        let mut t = f64::MAX;
        if dx > 0.0 {
            t = t.min((w - CX) / dx);
        }
        if dx < 0.0 {
            t = t.min(-CX / dx);
        }
        if dy > 0.0 {
            t = t.min((h - CY) / dy);
        }
        if dy < 0.0 {
            t = t.min(-CY / dy);
        }
        let ex = CX + dx * t;
        let ey = CY + dy * t;
        // which edge
        let (onx, ony) = ((ex - w).abs() < 1e-6 || ex.abs() < 1e-6, (ey - h).abs() < 1e-6 || ey.abs() < 1e-6);
        let c = self.colors.warning;
        if onx && (!ony || dx.abs() >= dy.abs()) {
            // left or right edge: tip at the edge, base 6 pixels inward, 9 tall
            let right = ex > CX;
            let ty = (ey.round() as i32).clamp(4, LEVELH as i32 - 5);
            for d in 0..6 {
                let half = (d * 4 + 2) / 5; // 0..4
                let x = if right { SCREENW as i32 - 1 - d } else { d };
                for yy in ty - half..=ty + half {
                    put(scr, x, yy, c);
                }
            }
        } else {
            let bottom = ey > CY;
            let tx = (ex.round() as i32).clamp(4, SCREENW as i32 - 5);
            for d in 0..6 {
                let half = (d * 4 + 2) / 5;
                let y = if bottom { LEVELH as i32 - 1 - d } else { d };
                for xx in tx - half..=tx + half {
                    put(scr, xx, y, c);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_lines(&self, game: &Game, gfx: &Gfx, scr: &mut Screen, k: f64, cx: f64, cy: f64, extralight: i32, fixed: Option<usize>, allmap: bool, dp: usize) {
        let lv = &game.level;
        let c = &self.colors;
        let (vx0, vx1) = (cx - CX / k - 4.0, cx + CX / k + 4.0);
        let (vy0, vy1) = (cy - (LEVELH as f64 - CY) / k - 4.0, cy + CY / k + 4.0);
        for l in lv.lines.iter() {
            let a = lv.vertexes[l.v1];
            let b = lv.vertexes[l.v2];
            let (ax, ay, bx, by) = (fx(a.x), fx(a.y), fx(b.x), fx(b.y));
            if ax.max(bx) < vx0 || ax.min(bx) > vx1 || ay.max(by) < vy0 || ay.min(by) > vy1 {
                continue;
            }
            let two = l.sidenum[1] >= 0 && l.backsector.is_some() && l.frontsector.is_some();
            let (color, width) = if !two || l.flags & ML_SECRET != 0 {
                (c.light_grey, 3)
            } else {
                let f = &lv.sectors[l.frontsector.unwrap()];
                let bk = &lv.sectors[l.backsector.unwrap()];
                let open = f.ceilingheight.min(bk.ceilingheight) - f.floorheight.max(bk.floorheight);
                let diff = (f.floorheight - bk.floorheight).abs();
                if open <= 0 {
                    let col = match l.special {
                        26 | 32 | 99 | 133 => c.blue,
                        27 | 34 | 136 | 137 => c.yellow,
                        28 | 33 | 134 | 135 => c.red,
                        _ => c.brown,
                    };
                    (col, 3)
                } else if diff > 24 * FRACUNIT {
                    (c.mid_grey, 2)
                } else if diff > 0 {
                    (c.dark_grey, 1)
                } else {
                    continue;
                }
            };
            let mut table = 31usize;
            let mut sides = Vec::with_capacity(2);
            for s in [l.frontsector, if two { l.backsector } else { None }].into_iter().flatten() {
                table = table.min(Self::light_table(lv.sectors[s].lightlevel, extralight));
                sides.push(s);
            }
            if let Some(f) = fixed {
                table = f;
            }
            // which side of the line the body is on: the "front" seen from here
            let (ex, ey) = (bx - ax, by - ay);
            let len = (ex * ex + ey * ey).sqrt().max(1e-9);
            let (nx, ny) = (-ey / len, ex / len); // left normal
            let side = ((cx - ax) * nx + (cy - ay) * ny).signum();
            let (onx, ony) = (nx * side, ny * side);
            let p0 = (CX + (ax - cx) * k, CY - (ay - cy) * k);
            let p1 = (CX + (bx - cx) * k, CY - (by - cy) * k);
            let cmap_vis = gfx.colormap(table);
            let cmap_known = gfx.colormap(if fixed.is_some() { 31 } else { (table + 12).min(31) });
            let col_vis = cmap_vis[color as usize];
            let col_known = cmap_known[color as usize];
            let mut plot = |x: i32, y: i32| {
                if x < 0 || y < 0 || x >= SCREENW as i32 || y >= LEVELH as i32 {
                    return;
                }
                // the map point of the line under this pixel
                let mx = cx + (x as f64 + 0.5 - CX) / k;
                let my = cy + (CY - (y as f64 + 0.5)) / k;
                let t = (((mx - ax) * ex + (my - ay) * ey) / (len * len)).clamp(0.0, 1.0);
                let (lx, ly) = (ax + ex * t, ay + ey * t);
                let (fxp, fyp) = (lx + onx, ly + ony);
                let i = y as usize * SCREENW + x as usize;
                if self.vis.visible(fxp, fyp) {
                    scr.pixels[i] = col_vis;
                } else if allmap || sides.iter().any(|&s| self.know.known(dp, fxp, fyp, s) || self.know.known(dp, lx - onx, ly - ony, s)) {
                    scr.pixels[i] = col_known;
                }
            };
            thick_line(p0, p1, width, &mut plot);
        }
    }
}

#[inline]
fn put(scr: &mut Screen, x: i32, y: i32, c: u8) {
    if x >= 0 && y >= 0 && x < SCREENW as i32 && y < LEVELH as i32 {
        scr.pixels[y as usize * SCREENW + x as usize] = c;
    }
}

/// Distance along a ray (unit direction) to a segment, if it hits.
fn ray_seg(px: f64, py: f64, dx: f64, dy: f64, s: &[f64; 4]) -> Option<f64> {
    let (ex, ey) = (s[2] - s[0], s[3] - s[1]);
    let den = dx * ey - dy * ex;
    if den.abs() < 1e-12 {
        return None;
    }
    let (wx, wy) = (s[0] - px, s[1] - py);
    let t = (wx * ey - wy * ex) / den;
    let u = (wx * dy - wy * dx) / den;
    if t >= 0.0 && (0.0..=1.0).contains(&u) {
        Some(t)
    } else {
        None
    }
}

/// A line of `w` pixels thickness (measured across the minor axis).
fn thick_line(p0: (f64, f64), p1: (f64, f64), w: i32, plot: &mut dyn FnMut(i32, i32)) {
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    let off = (w - 1) as f64 / 2.0;
    if dx.abs() >= dy.abs() {
        if dx.abs() < 1e-9 {
            for j in 0..w {
                plot((p0.0 - off).round() as i32 + j, (p0.1).floor() as i32);
            }
            return;
        }
        let (a, b) = if p0.0 <= p1.0 { (p0, p1) } else { (p1, p0) };
        let slope = (b.1 - a.1) / (b.0 - a.0);
        let xs = (a.0 - 0.5).round() as i32;
        let xe = (b.0 - 0.5).round() as i32;
        for x in xs.max(-4)..=xe.min(SCREENW as i32 + 4) {
            let yc = a.1 + (x as f64 + 0.5 - a.0) * slope;
            let y0 = (yc - 0.5 - off).round() as i32;
            for j in 0..w {
                plot(x, y0 + j);
            }
        }
    } else {
        let (a, b) = if p0.1 <= p1.1 { (p0, p1) } else { (p1, p0) };
        let slope = (b.0 - a.0) / (b.1 - a.1);
        let ys = (a.1 - 0.5).round() as i32;
        let ye = (b.1 - 0.5).round() as i32;
        for y in ys.max(-4)..=ye.min(LEVELH as i32 + 4) {
            let xc = a.0 + (y as f64 + 0.5 - a.1) * slope;
            let x0 = (xc - 0.5 - off).round() as i32;
            for j in 0..w {
                plot(x0 + j, y);
            }
        }
    }
}

/// Fills a convex polygon (screen coordinates) into the sector buffer, pixel centers inside.
fn fill_poly(pts: &[(f64, f64)], buf: &mut [i32], val: i32) {
    let n = pts.len();
    let (mut miny, mut maxy) = (f64::MAX, f64::MIN);
    for p in pts {
        miny = miny.min(p.1);
        maxy = maxy.max(p.1);
    }
    let r0 = ((miny - 0.5).ceil() as i32).max(0);
    let r1 = ((maxy - 0.5).ceil() as i32).min(LEVELH as i32);
    for r in r0..r1 {
        let yc = r as f64 + 0.5;
        let mut xl = f64::MAX;
        let mut xr = f64::MIN;
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            if (a.1 <= yc && yc < b.1) || (b.1 <= yc && yc < a.1) {
                let x = a.0 + (yc - a.1) * (b.0 - a.0) / (b.1 - a.1);
                xl = xl.min(x);
                xr = xr.max(x);
            }
        }
        if xl > xr {
            continue;
        }
        let c0 = ((xl - 0.5).ceil() as i32).max(0);
        let c1 = ((xr - 0.5).ceil() as i32).min(SCREENW as i32);
        let row = &mut buf[r as usize * SCREENW..(r as usize + 1) * SCREENW];
        for c in c0..c1 {
            row[c as usize] = val;
        }
    }
}
