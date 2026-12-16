//! Chapter 17 §17.3: behind the player.
use super::*;

/// Pixels for each unit at distance 1.
const F: f64 = 320.0;

struct Hole { x: i32, t: f64, line: u32, near: u8, y1: i32, y2: i32, u: f64 }

impl Views {
    pub(super) fn third(&mut self, p: &mut Pict) {
        let g = p.g;
        p.z.fill(f32::NEG_INFINITY);
        let body = &g.obj[g.players[g.viewplayer].mo];
        // the way can have become shorter since the last tic, for example when the view turns
        let (dx, dy, _) = Self::way(g);
        let (cx, cy) = (fl(body.x) + dx * self.dist, fl(body.y) + dy * self.dist);
        let sec = g.ssecs[g.subsector_at((cx * 65536.0) as i32, (cy * 65536.0) as i32)].sector;
        let sec = &g.sectors[sec as usize];
        let (lo, hi) = (fl(sec.floor) + 8.0, fl(sec.ceil) - 8.0);
        let cz = if lo > hi { (lo + hi) / 2.0 } else { (self.height + 53.0).clamp(lo, hi) };
        let a = body.angle as f64 * (std::f64::consts::TAU / 4294967296.0);
        let (sin, cos) = a.sin_cos();

        // light tables as for a view 320 columns wide
        let mut wall = [[0u8; 48]; 16];
        let mut floor = [[0u8; 128]; 16];
        for q in 0..16 {
            for j in 0..48 {
                wall[q][j] = (60 - 4 * q as i32 - j as i32 / 2).clamp(0, 31) as u8;
            }
            for j in 0..128 {
                floor[q][j] = (60 - 4 * q as i32 - 80 / (j as i32 + 1)).clamp(0, 31) as u8;
            }
        }
        let step = |light: i16, add: i32| ((light as i32 >> 4) + p.extra + add).clamp(0, 15) as usize;
        let fixed = p.fixed;
        let walltable = |q: usize, t: f64| if fixed != 0 { fixed as usize } else { wall[q][((160.0 * 16.0 / t) as usize).min(47)] as usize };
        let sky = g.res.sky_flat;
        let skytex = p.t.get(g.textrans[g.sky as usize]);
        let flats: Vec<&[u8]> = (0..g.flattrans.len()).map(|i| flat(&g.wad, &g.res, g.flattrans[i])).collect();
        let get_flat = |n: i32| flats.get(n as usize).copied().unwrap_or(flats[0]);
        let inv: Vec<f64> = (0..H).map(|y| F / (y as f64 + 0.5 - MID).abs()).collect();
        let mut holes: Vec<Hole> = Vec::new();
        let mut cache: Vec<[Option<Parts>; 2]> = Vec::new();
        cache.resize_with(g.lines.len(), || [None, None]);
        let mut buf = std::mem::take(&mut self.cross);

        for x in 0..W {
            let k = (x as f64 + 0.5 - 320.0) / F;
            let (dx, dy) = (cos + sin * k, sin - cos * k);
            let (mut top, mut bot) = (0i32, H as i32);
            let mut before = 0.0f64;
            let skycol = ((a - k.atan()) * (1024.0 / std::f64::consts::TAU)).floor() as i32;
            let (scr, z, own) = (&mut *p.scr, &mut *p.z, &mut *p.own);
            let t = p.t;
            let maps = p.maps;
            let geo = p.geo;
            geo.ray(cx, cy, dx, dy, 1e5, &mut buf, |c| {
                let l = &g.lines[c.line as usize];
                let (n, f) = if c.near == 0 { (l.front, l.back) } else { (l.back, l.front) };
                if n < 0 {
                    return true;
                }
                let near = &g.sectors[n as usize];
                let d = c.t.max(0.01);
                let edge = |h: i32| row(MID - (fl(h) - cz) * F / d);
                let mut plane = |pic: i32, h: f64, light: i16, y1: i32, y2: i32, o: i32| {
                    let fl = get_flat(pic);
                    let q = step(light, 0);
                    let h = (h - cz).abs();
                    for y in y1..y2 {
                        let d = h * inv[y as usize];
                        let table = if fixed != 0 { fixed as usize } else { floor[q][((d / 16.0) as usize).min(127)] as usize };
                        let (u, v) = ((cx + dx * d).floor() as i32 & 63, (-(cy + dy * d)).floor() as i32 & 63);
                        let i = y as usize * W + x;
                        scr[i] = maps[table << 8 | fl[(v << 6 | u) as usize] as usize];
                        // where a texture is missing the flat goes on, but not nearer than its sector
                        z[i] = -d.max(before) as f32;
                        own[i] = o;
                    }
                };
                // floor and ceiling up to this line
                if fl(near.floor) < cz {
                    let e = edge(near.floor).clamp(top, bot);
                    plane(near.floorpic, fl(near.floor), near.light, e, bot, n);
                    bot = e;
                }
                let both = f >= 0 && near.ceilpic == sky && g.sectors[f as usize].ceilpic == sky;
                let mut paint_sky = None;
                if near.ceilpic != sky {
                    if fl(near.ceil) > cz {
                        let e = edge(near.ceil).clamp(top, bot);
                        plane(near.ceilpic, fl(near.ceil), near.light, top, e, -1);
                        top = e;
                    }
                } else if !both {
                    paint_sky = Some(near.ceil);
                } else if g.sectors[f as usize].ceil < near.ceil {
                    paint_sky = Some(g.sectors[f as usize].ceil);
                }
                if let Some(h) = paint_sky {
                    let e = edge(h).clamp(top, bot);
                    for y in top..e {
                        let i = y as usize * W + x;
                        scr[i] = maps[texel(skytex, skycol, 100.0 + (y as f64 + 0.5 - MID) / 2.0).max(0) as usize];
                        z[i] = -d as f32;
                    }
                    top = e;
                }
                before = d;
                let gl = &geo.lines[c.line as usize];
                let pa = cache[c.line as usize][c.near as usize].get_or_insert_with(|| parts(g, c.line as usize, c.near as usize));
                // place along the line, from the side's own beginning
                let (hx, hy) = (cx + dx * c.t - gl.x, cy + dy * c.t - gl.y);
                let along = (hx * gl.dx + hy * gl.dy) / gl.len;
                let u = if c.near == 0 { along } else { gl.len - along } + pa.xoff;
                let mut strip = |tex: i32, from: f64, y1: i32, y2: i32| {
                    let tx = t.get(tex);
                    let add = if l.dy == 0 { -1 } else { (l.dx == 0) as i32 };
                    let table = walltable(step(near.light, add), d);
                    let map = &maps[table * 256..][..256];
                    let s = d / F;
                    let v0 = from - cz - MID * s;
                    for y in y1..y2 {
                        let i = y as usize * W + x;
                        scr[i] = map[texel(tx, u.floor() as i32, v0 + (y as f64 + 0.5) * s).max(0) as usize];
                        z[i] = -d as f32;
                        own[i] = -1;
                    }
                };
                if f < 0 {
                    if let Some((tex, from)) = pa.mid {
                        strip(tex, from, edge(near.ceil).clamp(top, bot), edge(near.floor).clamp(top, bot));
                    }
                    return false;
                }
                let far = &g.sectors[f as usize];
                let ftop = if both { far.ceil } else { near.ceil };
                if far.ceil < ftop {
                    if let Some((tex, from)) = pa.up {
                        let e = edge(far.ceil).clamp(top, bot);
                        strip(tex, from, edge(ftop).clamp(top, bot), e);
                        top = e;
                    }
                }
                if far.floor > near.floor {
                    if let Some((tex, from)) = pa.low {
                        let e = edge(far.floor).clamp(top, bot);
                        strip(tex, from, e, edge(near.floor).clamp(top, bot));
                        bot = e;
                    }
                }
                if far.ceil <= near.floor || far.floor >= near.ceil || far.ceil <= far.floor {
                    return false;
                }
                if pa.mid.is_some() && top < bot {
                    holes.push(Hole { x: x as i32, t: d, line: c.line, near: c.near, y1: top, y2: bot, u });
                }
                top < bot
            });
        }
        self.cross = buf;
        for h in &holes {
            let l = &g.lines[h.line as usize];
            let Some((tex, from)) = cache[h.line as usize][h.near as usize].as_ref().and_then(|p| p.mid) else { continue };
            let tx = p.t.get(tex);
            let near = &g.sectors[if h.near == 0 { l.front } else { l.back } as usize];
            let add = if l.dy == 0 { -1 } else { (l.dx == 0) as i32 };
            let map = &p.maps[walltable(step(near.light, add), h.t) * 256..][..256];
            let s = h.t / F;
            let top = row(MID - (from - cz) / s).max(h.y1);
            let bottom = row(MID - (from - tx.h as f64 - cz) / s).min(h.y2);
            let col = ((h.u.floor() as i32) & tx.mask) * tx.h;
            for y in top..bottom {
                let v = (from - cz + (y as f64 + 0.5 - MID) * s) as i32;
                let c = tx.clean[(col + v.clamp(0, tx.h - 1)) as usize];
                let i = y as usize * W + h.x as usize;
                if c >= 0 && -h.t as f32 > p.z[i] {
                    p.scr[i] = map[c as usize];
                    p.z[i] = -h.t as f32;
                    p.own[i] = -1;
                }
            }
        }
        // objects
        let mut items = Vec::new();
        let me = g.players[g.viewplayer].mo;
        let (vx, vy) = ((cx * 65536.0) as i32, (cy * 65536.0) as i32);
        for s in &g.sectors {
            let mut id = s.things;
            while id != NIL {
                let o = &g.obj[id];
                let this = id;
                id = o.snext;
                let (ox, oy) = (fl(o.x) - cx, fl(o.y) - cy);
                let depth = ox * cos + oy * sin;
                let side = ox * sin - oy * cos;
                let away = if this == me { self.dist } else { 1e9 };
                if depth < 4.0 || side.abs() > 4.0 * depth || away < 24.0 {
                    continue;
                }
                let (lump, flip) = Self::picture(g, o, point_to_angle(vx, vy, o.x, o.y));
                let scale = F / depth;
                let table = if o.flags & MF_SHADOWED != 0 { -1 } else if fixed != 0 { fixed } else if o.frame & 32768 != 0 { 0 } else { walltable(step(s.light, 0), depth) as i32 };
                items.push(Item { id: this, lump, flip, x: 320.0 + side * scale, y: MID - (fl(o.z) - cz) * scale, scale, near: -depth as f32, table, color: o.flags >> 26 & 3,
                    floor: s.floor, kept: this == me, half: away <= 48.0 });
            }
        }
        self.objects(p, &mut items, None);
        // aiming mark
        if g.players[g.viewplayer].life == 0 && body.health > 0 {
            if let Some((x, y, h)) = self.mark(p, body, me) {
                let (ox, oy) = (x - cx, y - cy);
                let depth = ox * cos + oy * sin;
                if depth > 1.0 {
                    let sx = (320.0 + (ox * sin - oy * cos) * F / depth).round() as i32;
                    let sy = (MID - (h - cz) * F / depth).round() as i32;
                    for y in (sy - 2).max(0)..(sy + 2).min(H as i32) {
                        for x in (sx - 2).max(0)..(sx + 2).min(W as i32) {
                            p.scr[y as usize * W + x as usize] = self.colors.white;
                        }
                    }
                }
            }
        }
    }
    /// The point that a shot would hit, by the rules of chapter 05 §8 and §9, worked out apart from the game.
    fn mark(&mut self, p: &Pict, body: &Obj, me: Id) -> Option<(f64, f64, f64)> {
        const RANGE: f64 = 1024.0;
        let g = p.g;
        let (x, y) = (fl(body.x), fl(body.y));
        let (dx, dy) = (fl(cosine(body.angle)), fl(sine(body.angle)));
        let from = fl(body.z) + fl(body.height) / 2.0 + 8.0;
        // what the line crosses: lines, and objects at one of their diagonals
        let mut hits: Vec<(f64, bool, u32)> = Vec::new();
        p.geo.ray(x, y, dx, dy, RANGE, &mut self.cross, |c| {
            hits.push((c.t, true, c.line));
            g.lines[c.line as usize].flags & ML_TWOSIDED != 0
        });
        for s in &g.sectors {
            let mut id = s.things;
            while id != NIL {
                let o = &g.obj[id];
                if id != me && o.flags & MF_SHOOTABLE != 0 {
                    let r = fl(o.radius);
                    let (ox, oy) = (fl(o.x) - x, fl(o.y) - y);
                    // the diagonal that lies across the line
                    let (ax, ay) = if (dx > 0.0) == (dy > 0.0) { (r, -r) } else { (r, r) };
                    let den = dx * ay - dy * ax;
                    if den.abs() > 1e-6 {
                        let t = (ox * ay - oy * ax) / den;
                        let k = (ox * dy - oy * dx) / -(ax * dy - ay * dx);
                        if t > 0.0 && t <= RANGE && k.abs() <= 1.0 {
                            hits.push((t, false, id));
                        }
                    }
                }
                id = o.snext;
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let differ = |li: u32| {
            let l = &g.lines[li as usize];
            let (a, b) = (&g.sectors[l.front as usize], &g.sectors[l.back as usize]);
            (a.floor != b.floor, a.ceil != b.ceil)
        };
        let (mut lo, mut hi) = (-0.625, 0.625);
        let mut slope = 0.0;
        for &(t, line, i) in &hits {
            let t = t.max(0.01);
            if line {
                let Some((f, c)) = opening(g, i as usize) else { break };
                if g.lines[i as usize].flags & ML_TWOSIDED == 0 || f >= c {
                    break;
                }
                let (df, dc) = differ(i);
                if df {
                    lo = f64::max(lo, (f - from) / t);
                }
                if dc {
                    hi = f64::min(hi, (c - from) / t);
                }
                if hi <= lo {
                    break;
                }
            } else {
                let o = &g.obj[i];
                let (top, bottom) = ((fl(o.z) + fl(o.height) - from) / t, (fl(o.z) - from) / t);
                if top >= lo && bottom <= hi {
                    slope = (top.min(hi) + bottom.max(lo)) / 2.0;
                    break;
                }
            }
        }
        for &(t, line, i) in &hits {
            let t = t.max(0.01);
            if line {
                let l = &g.lines[i as usize];
                let hit = match opening(g, i as usize) {
                    Some((f, c)) if l.flags & ML_TWOSIDED != 0 => {
                        let (df, dc) = differ(i);
                        df && (f - from) / t > slope || dc && (c - from) / t < slope
                    }
                    _ => true,
                };
                if hit {
                    // a shot into the sky hits nothing
                    let s = &g.sectors[l.front as usize];
                    if s.ceilpic == g.res.sky_flat && (from + slope * t > fl(s.ceil) || l.back >= 0 && g.sectors[l.back as usize].ceilpic == g.res.sky_flat && from + slope * t > opening(g, i as usize).map_or(0.0, |o| o.1)) {
                        return None;
                    }
                    return Some((x + dx * t, y + dy * t, from + slope * t));
                }
            } else {
                let o = &g.obj[i];
                if o.health > 0 && (fl(o.z) + fl(o.height) - from) / t >= slope && (fl(o.z) - from) / t <= slope {
                    return Some((x + dx * t, y + dy * t, from + slope * t));
                }
            }
        }
        None
    }
}
