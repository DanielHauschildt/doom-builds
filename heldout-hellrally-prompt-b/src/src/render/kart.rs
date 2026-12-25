//! Kart model (flat-shaded boxes) and rider sprite.
use super::{light_index, Frame, Renderer};
use crate::game::{Kart, World};
use crate::gfx::Gfx;

/// Box: x0,x1 (forward), y0,y1 (left), z0,z1 (up), material
/// materials: 0 body, 1 dark body, 2 tyre, 3 metal, 4 seat, 5 light
const BOXES: [([f32; 6], u8); 16] = [
    ([-22.0, 24.0, -14.0, 14.0, 4.0, 10.0], 0),   // chassis
    ([24.0, 33.0, -11.0, 11.0, 3.0, 8.0], 0),     // nose
    ([30.0, 35.0, -18.0, 18.0, 2.0, 5.0], 1),     // front bumper
    ([-12.0, 14.0, 14.0, 19.0, 4.0, 11.0], 1),    // left pod
    ([-12.0, 14.0, -19.0, -14.0, 4.0, 11.0], 1),  // right pod
    ([-20.0, -8.0, -9.0, 9.0, 10.0, 15.0], 4),    // seat
    ([-26.0, -18.0, -7.0, 7.0, 10.0, 17.0], 3),   // engine
    ([-31.0, -26.0, -18.0, 18.0, 21.0, 24.0], 0), // rear wing
    ([-29.0, -27.0, 6.0, 8.0, 12.0, 21.0], 3),    // wing strut
    ([-29.0, -27.0, -8.0, -6.0, 12.0, 21.0], 3),  // wing strut
    ([13.0, 25.0, 15.0, 23.0, 0.0, 11.0], 2),     // front left wheel
    ([13.0, 25.0, -23.0, -15.0, 0.0, 11.0], 2),   // front right wheel
    ([-24.0, -10.0, 14.0, 24.0, 0.0, 14.0], 2),   // rear left wheel
    ([-24.0, -10.0, -24.0, -14.0, 0.0, 14.0], 2), // rear right wheel
    ([2.0, 8.0, -7.0, 7.0, 10.0, 16.0], 3),       // steering column
    ([-33.0, -31.0, -6.0, 6.0, 8.0, 12.0], 5),    // exhaust glow
];

fn material_color(mat: u8, ramp: u8, shade: i32) -> u8 {
    let s = shade.clamp(0, 15) as u8;
    match mat {
        0 => ramp + s.min(14),
        1 => ramp + (s + 4).min(15),
        2 => 100 + (s / 2 + 3).min(11),
        3 => 92 + s.min(15) / 2 + 2,
        4 => 104 + s.min(7),
        _ => 176 + s.min(6),
    }
}

/// A triangle in screen space with per-vertex inverse depth.
fn raster_tri(f: &mut Frame, p: [(f32, f32, f32); 3], color: u8) {
    let (w, h) = (f.w as i32, f.h as i32);
    let minx = p.iter().map(|v| v.0).fold(f32::MAX, f32::min).floor().max(0.0) as i32;
    let maxx = p.iter().map(|v| v.0).fold(f32::MIN, f32::max).ceil().min(w as f32 - 1.0) as i32;
    let miny = p.iter().map(|v| v.1).fold(f32::MAX, f32::min).floor().max(0.0) as i32;
    let maxy = p.iter().map(|v| v.1).fold(f32::MIN, f32::max).ceil().min(h as f32 - 1.0) as i32;
    if minx > maxx || miny > maxy {
        return;
    }
    let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
    if area.abs() < 1e-6 {
        return;
    }
    for y in miny..=maxy {
        let py = y as f32 + 0.5;
        for x in minx..=maxx {
            let px = x as f32 + 0.5;
            let w0 = ((p[1].0 - px) * (p[2].1 - py) - (p[2].0 - px) * (p[1].1 - py)) / area;
            let w1 = ((p[2].0 - px) * (p[0].1 - py) - (p[0].0 - px) * (p[2].1 - py)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -0.001 || w1 < -0.001 || w2 < -0.001 {
                continue;
            }
            let iz = w0 * p[0].2 + w1 * p[1].2 + w2 * p[2].2;
            if iz <= 0.0 {
                continue;
            }
            let z = 1.0 / iz;
            let o = y as usize * f.w + x as usize;
            if z < f.depth[o] {
                f.depth[o] = z;
                f.pix[o] = color;
            }
        }
    }
}

pub fn draw_kart(r: &Renderer, f: &mut Frame, gfx: &Gfx, world: &World, k: &Kart) {
    let (dz, _) = r.to_view_pub(k.x, k.y);
    if dz < 28.0 || dz > 5000.0 {
        return;
    }
    let lv = &world.level;
    let sec_light = lv.sectors[k.sector].light;
    let ang = k.angle + k.spin_angle;
    let (ca, sa) = (ang.cos() as f32, ang.sin() as f32);
    let view = r.view();
    let (fx, fy) = (view.angle.cos() as f32, view.angle.sin() as f32);
    let (rx, ry) = (view.angle.sin() as f32, -view.angle.cos() as f32);
    let focal = r.focal();
    let (cx, cy) = r.cxy();
    let vz = r.vz();
    let kz = k.z as f32;
    // hop/bounce: wheels follow the kart z; small body bob with speed
    let bob = ((world.tic as f32) * 0.9 + k.x as f32 * 0.01).sin() * (k.speed() as f32 / 14.0).min(1.0) * 0.8;
    let to_cam = |lx: f32, ly: f32, lz: f32| -> (f32, f32, f32) {
        let wx = k.x as f32 + lx * ca - ly * sa;
        let wy = k.y as f32 + lx * sa + ly * ca;
        let rxw = wx - view.x as f32;
        let ryw = wy - view.y as f32;
        (rxw * fx + ryw * fy, rxw * rx + ryw * ry, kz + lz - vz)
    };
    // light: diminishing with distance
    let li = light_index(sec_light, dz.max(1.0), 1);
    let cm = &gfx.colormaps[li];
    let light_dir = (0.4f32, 0.3f32, 0.85f32);
    for (bi, (b, mat)) in BOXES.iter().enumerate() {
        let is_wheel = *mat == 2;
        let zb = if is_wheel { 0.0 } else { bob };
        let (x0, x1, y0, y1, z0, z1) = (b[0], b[1], b[2], b[3], b[4] + zb, b[5] + zb);
        // exhaust glows only when boosting
        if *mat == 5 && k.boost == 0 {
            continue;
        }
        let _ = bi;
        // faces: (normal local, 4 corners)
        let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
            ([1.0, 0.0, 0.0], [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]]),
            ([-1.0, 0.0, 0.0], [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]]),
            ([0.0, 1.0, 0.0], [[x1, y1, z0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1]]),
            ([0.0, -1.0, 0.0], [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]]),
            ([0.0, 0.0, 1.0], [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]),
            ([0.0, 0.0, -1.0], [[x0, y1, z0], [x1, y1, z0], [x1, y0, z0], [x0, y0, z0]]),
        ];
        for (n, quad) in faces.iter() {
            // world normal
            let nwx = n[0] * ca - n[1] * sa;
            let nwy = n[0] * sa + n[1] * ca;
            let nwz = n[2];
            // backface: vector from camera to face center
            let c = quad.iter().fold([0.0f32; 3], |a, v| [a[0] + v[0] / 4.0, a[1] + v[1] / 4.0, a[2] + v[2] / 4.0]);
            let wcx = k.x as f32 + c[0] * ca - c[1] * sa;
            let wcy = k.y as f32 + c[0] * sa + c[1] * ca;
            let vx = wcx - view.x as f32;
            let vy = wcy - view.y as f32;
            let vzz = kz + c[2] - vz;
            if vx * nwx + vy * nwy + vzz * nwz >= 0.0 {
                continue;
            }
            let lum = (nwx * light_dir.0 + nwy * light_dir.1 + nwz * light_dir.2).max(-0.2);
            let shade = (9.0 - lum * 8.0) as i32;
            let color = cm[material_color(*mat, k.color, shade) as usize];
            let color = if *mat == 5 { 231 } else { color };
            // project 4 corners, clip to near plane by dropping (small objects)
            let mut pts = [(0.0f32, 0.0f32, 0.0f32); 4];
            let mut ok = true;
            for (j, v) in quad.iter().enumerate() {
                let (d, s, h) = to_cam(v[0], v[1], v[2]);
                if d < 2.0 {
                    ok = false;
                    break;
                }
                pts[j] = (cx + s * focal / d, cy - h * focal / d, 1.0 / d);
            }
            if !ok {
                continue;
            }
            raster_tri(f, [pts[0], pts[1], pts[2]], color);
            raster_tri(f, [pts[0], pts[2], pts[3]], color);
        }
    }
    // rider
    let info = &world.info;
    let st = &info.states[k.anim_state];
    let frames = match gfx.sprites.get(st.sprite) {
        Some(f) => f,
        None => return,
    };
    let Some(fr) = frames.get((st.frame & 0x7fff) as usize) else { return };
    if !fr.present {
        return;
    }
    let rot = if fr.rotate {
        let a = (k.y - view.y).atan2(k.x - view.x);
        let rr = crate::game::norm_angle(a - ang + std::f64::consts::PI + std::f64::consts::PI / 8.0);
        let rr = if rr < 0.0 { rr + 2.0 * std::f64::consts::PI } else { rr };
        ((rr / (std::f64::consts::PI / 4.0)).floor() as usize) & 7
    } else {
        0
    };
    let sr = fr.rots[rot];
    let pic = &gfx.sprite_pics[sr.pic];
    // scale riders to a common size using their standing frame height
    let ref_h = rider_ref_height(gfx, world, k.mobjtype);
    let scale = (40.0 / ref_h).clamp(0.4, 0.85);
    let seat_x = -8.0f64;
    let (sx, sy) = (k.x + seat_x * ang.cos(), k.y + seat_x * ang.sin());
    let rim = k.z + 12.0 + bob as f64;
    let base = rim - ref_h as f64 * scale as f64 * 0.42;
    let bright = st.frame & 0x8000 != 0;
    let rli = if bright { 0 } else { light_index(sec_light, dz.max(1.0), 0) };
    r.draw_sprite(f, gfx, pic, sr.flip, sx, sy, base, scale, rli, Some(rim - 1.0), 0.0);
}

fn rider_ref_height(gfx: &Gfx, world: &World, mobjtype: usize) -> f32 {
    let info = &world.info;
    let st = &info.states[info.mobjs[mobjtype].spawnstate];
    if let Some(fr) = gfx.sprites.get(st.sprite).and_then(|f| f.get((st.frame & 0x7fff) as usize)) {
        if fr.present {
            let p = &gfx.sprite_pics[fr.rots[0].pic];
            return (p.top as f32).max(p.h as f32 * 0.8).max(24.0);
        }
    }
    56.0
}
