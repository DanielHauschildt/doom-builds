//! View 1: third person (VARIANT §3).
use super::*;
use crate::render::{Camera, Cfg, Renderer};

pub struct Third {
    r: Renderer,
}

impl Third {
    pub fn new() -> Third {
        Third {
            r: Renderer::new(Cfg { sw: 640, sh: 400, w: 640, h: 336, d: 1, winx: 0, winy: 0, light_v: 320, light_shift: 1, variant: true }),
        }
    }

    pub fn render(&mut self, g: &mut Game, out: &mut [u8]) {
        let pn = g.displayplayer;
        let mo = match g.players[pn].mo {
            Some(m) => m,
            None => return,
        };
        let c = g.views.cam1;
        let m = g.mobjs[mo as usize].clone();
        let hd = ((c.x - fx(m.x)).powi(2) + (c.y - fx(m.y)).powi(2)).sqrt();
        let mode = if hd < 24.0 {
            2
        } else if hd < 48.0 {
            1
        } else {
            0
        };
        let p = &g.players[pn];
        let cam = Camera {
            x: (c.x * 65536.0) as Fixed,
            y: (c.y * 65536.0) as Fixed,
            z: (c.z * 65536.0) as Fixed,
            angle: m.angle,
            extralight: p.extralight,
            fixedcolormap: p.fixedcolormap,
            psprites: None,
            body: Some((mo, mode)),
            mark_only: false,
        };
        self.r.render(g, cam, out, true);
        // aiming mark
        if g.players[pn].health > 0 {
            if let Some((x, y, z)) = aim_point(g, mo) {
                let (dx, dy) = (x - c.x, y - c.y);
                let (s, co) = (fx(sin_a(m.angle)), fx(cos_a(m.angle)));
                let depth = dx * co + dy * s;
                if depth > 4.0 {
                    let side = dx * s - dy * co;
                    let col = 320.0 + side * 320.0 / depth;
                    let row = 168.0 - (z - c.z) * 320.0 / depth;
                    let white = brightest(g);
                    for yy in (row as i32 - 2)..(row as i32 + 2) {
                        for xx in (col as i32 - 2)..(col as i32 + 2) {
                            if (0..640).contains(&xx) && (0..336).contains(&yy) {
                                out[yy as usize * 640 + xx as usize] = white;
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn brightest(g: &Game) -> u8 {
    let p = &g.res.playpal;
    (0..256).max_by_key(|&i| p[i * 3] as u32 + p[i * 3 + 1] as u32 + p[i * 3 + 2] as u32).unwrap_or(4) as u8
}

/// Camera of view 1, after every tic.
pub fn update_camera(g: &Game, v: &mut ViewState, reset: bool) {
    let mo = match g.players[g.displayplayer].mo {
        Some(m) => &g.mobjs[m as usize],
        None => return,
    };
    let (bx, by, bz) = (fx(mo.x), fx(mo.y), fx(mo.z));
    let c = &mut v.cam1;
    if reset || !c.valid {
        c.base = bz;
    } else {
        let d = bz - c.base;
        let mut step = d / 4.0;
        if step.abs() < 1.0 {
            step = d.signum() * d.abs().min(1.0);
        }
        c.base += step;
    }
    c.base = c.base.clamp(bz - 24.0, bz + 24.0);
    let ch = c.base + 53.0;
    let a = fx(sin_a(mo.angle)).atan2(fx(cos_a(mo.angle)));
    let (ca, sa) = (a.cos(), a.sin());
    let wx = bx - 112.0 * ca + 20.0 * sa;
    let wy = by - 112.0 * sa - 20.0 * ca;
    let len = ((wx - bx).powi(2) + (wy - by).powi(2)).sqrt();
    // walls in the way
    let mut tmin = 1.0f64;
    let (rx, ry) = (wx - bx, wy - by);
    for l in &g.lines {
        let v1 = g.vertexes[l.v1];
        let v2 = g.vertexes[l.v2];
        let (ax, ay, lx, ly) = (fx(v1.x), fx(v1.y), fx(v2.x) - fx(v1.x), fx(v2.y) - fx(v1.y));
        let den = rx * ly - ry * lx;
        if den.abs() < 1e-9 {
            continue;
        }
        let t = ((ax - bx) * ly - (ay - by) * lx) / den;
        let u = ((ax - bx) * ry - (ay - by) * rx) / den;
        if !(0.0..=1.0).contains(&u) || t < 0.0 || t >= tmin {
            continue;
        }
        let blocks = match l.backsector {
            None => true,
            Some(b) => {
                let f = &g.sectors[l.frontsector];
                let b = &g.sectors[b];
                let lo = fx(f.floorheight.max(b.floorheight));
                let hi = fx(f.ceilingheight.min(b.ceilingheight));
                ch < lo || ch > hi
            }
        };
        if blocks {
            tmin = t;
        }
    }
    let allowed = (tmin * len - 8.0).max(0.0);
    if reset || !c.valid || allowed < c.dist {
        c.dist = allowed;
    } else {
        c.dist = allowed.min(c.dist + 8.0);
    }
    c.valid = true;
    let f = if len > 0.0 { c.dist / len } else { 0.0 };
    c.x = bx + rx * f;
    c.y = by + ry * f;
    let s = &g.sectors[g.subsectors[g.point_in_subsector((c.x * 65536.0) as Fixed, (c.y * 65536.0) as Fixed)].sector];
    let (fl, ce) = (fx(s.floorheight), fx(s.ceilingheight));
    c.z = if ce - fl < 16.0 { (fl + ce) / 2.0 } else { ch.clamp(fl + 8.0, ce - 8.0) };
}

/// What a shot of the body would hit (no change to the game state).
pub fn aim_point(g: &mut Game, mo: MobjId) -> Option<(f64, f64, f64)> {
    let saved = g.m.clone();
    let angle = g.mobjs[mo as usize].angle;
    let slope = g.aim_line_attack(Some(mo), angle, 1024 * FRACUNIT);
    let vc = g.m.validcount;
    g.m = saved;
    // the marks left on lines must stay unique
    g.m.validcount = vc;
    let m = &g.mobjs[mo as usize];
    let (ox, oy) = (fx(m.x), fx(m.y));
    let oz = fx(m.z) + fx(m.height) / 2.0 + 8.0;
    let sl = fx(slope);
    let a = fx(sin_a(angle)).atan2(fx(cos_a(angle)));
    let (dx, dy) = (a.cos() * 1024.0, a.sin() * 1024.0);
    let mut hits: Vec<(f64, Option<usize>, Option<MobjId>)> = vec![];
    for (i, l) in g.lines.iter().enumerate() {
        let v1 = g.vertexes[l.v1];
        let v2 = g.vertexes[l.v2];
        let (ax, ay, lx, ly) = (fx(v1.x), fx(v1.y), fx(v2.x) - fx(v1.x), fx(v2.y) - fx(v1.y));
        let den = dx * ly - dy * lx;
        if den.abs() < 1e-9 {
            continue;
        }
        let t = ((ax - ox) * ly - (ay - oy) * lx) / den;
        let u = ((ax - ox) * dy - (ay - oy) * dx) / den;
        if (0.0..=1.0).contains(&u) && t > 0.0 && t <= 1.0 {
            hits.push((t, Some(i), None));
        }
    }
    for (id, t) in g.mobjs.iter().enumerate() {
        if t.removed || id as MobjId == mo || t.flags & crate::data::MF_SHOOTABLE == 0 || t.health <= 0 {
            continue;
        }
        let (tx, ty) = (fx(t.x) - ox, fx(t.y) - oy);
        let along = (tx * dx + ty * dy) / (1024.0 * 1024.0);
        if along <= 0.0 || along > 1.0 {
            continue;
        }
        let perp = (tx * dy - ty * dx).abs() / 1024.0;
        if perp <= fx(t.radius) {
            let r = fx(t.radius) / 1024.0;
            hits.push(((along - r).max(0.0), None, Some(id as MobjId)));
        }
    }
    hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for (t, line, thing) in hits {
        let d = t * 1024.0;
        let z = oz + sl * d;
        if let Some(i) = line {
            let l = &g.lines[i];
            let hit = match l.backsector {
                None => true,
                Some(b) => {
                    let f = &g.sectors[l.frontsector];
                    let bs = &g.sectors[b];
                    let lo = fx(f.floorheight.max(bs.floorheight));
                    let hi = fx(f.ceilingheight.min(bs.ceilingheight));
                    l.flags & ML_BLOCKING != 0 && false || z < lo || z > hi
                }
            };
            if hit {
                let sky = g.res.skyflatnum;
                let f = &g.sectors[l.frontsector];
                if f.ceilingpic == sky && z > fx(f.ceilingheight) {
                    return None;
                }
                if let Some(b) = l.backsector {
                    if g.sectors[b].ceilingpic == sky && z > fx(g.sectors[b].ceilingheight) {
                        return None;
                    }
                }
                let dd = (d - 4.0).max(0.0);
                return Some((ox + a.cos() * dd, oy + a.sin() * dd, oz + sl * dd));
            }
        } else if let Some(th) = thing {
            let t = &g.mobjs[th as usize];
            if z >= fx(t.z) && z <= fx(t.z) + fx(t.height) {
                let dd = (d - 10.0).max(0.0);
                return Some((ox + a.cos() * dd, oy + a.sin() * dd, oz + sl * dd));
            }
        }
    }
    None
}
