//! Automap: top-down view of the course.
use super::Frame;
use crate::game::{MKind, World};
use crate::level::ML_SECRET;

fn line(f: &mut Frame, x0: f32, y0: f32, x1: f32, y1: f32, c: u8) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
    if n > 4000 {
        return;
    }
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let x = (x0 + (x1 - x0) * t).round() as i32;
        let y = (y0 + (y1 - y0) * t).round() as i32;
        if x >= 0 && y >= 0 && (x as usize) < f.w && (y as usize) < f.h {
            f.pix[y as usize * f.w + x as usize] = c;
        }
    }
}

/// Draw the automap centered on kart `follow`, `scale` screen pixels per map unit.
/// `overlay` keeps the 3D view visible underneath.
pub fn draw(f: &mut Frame, world: &World, follow: usize, scale: f32, overlay: bool, tic: i32) {
    if !overlay {
        f.pix.iter_mut().for_each(|p| *p = 0);
    }
    let lv = &world.level;
    let k = &world.karts[follow];
    let (cx, cy) = (f.w as f32 / 2.0, f.h as f32 / 2.0);
    // rotate so that the kart points up
    let a = -(k.angle as f32) + std::f32::consts::FRAC_PI_2;
    let (ca, sa) = (a.cos(), a.sin());
    let tr = |x: f64, y: f64| -> (f32, f32) {
        let dx = (x - k.x) as f32;
        let dy = (y - k.y) as f32;
        let rx = dx * ca - dy * sa;
        let ry = dx * sa + dy * ca;
        (cx + rx * scale, cy - ry * scale * 1.2)
    };
    // course route
    for w in world.nav.route.windows(2).step_by(1) {
        let (x0, y0) = tr(w[0].0, w[0].1);
        let (x1, y1) = tr(w[1].0, w[1].1);
        line(f, x0, y0, x1, y1, 120);
    }
    for (i, l) in lv.lines.iter().enumerate() {
        let a = lv.verts[l.v1];
        let b = lv.verts[l.v2];
        let (x0, y0) = tr(a.x, a.y);
        let (x1, y1) = tr(b.x, b.y);
        let c = if world.finish_lines.iter().any(|fl| fl.0 == i) {
            if (tic / 6) % 2 == 0 {
                231
            } else {
                160
            }
        } else if l.back.is_none() || l.flags & ML_SECRET != 0 {
            176
        } else {
            let fr = &lv.sectors[l.front];
            let bk = &lv.sectors[l.back.unwrap()];
            if (fr.floor - bk.floor).abs() > 0.5 {
                64
            } else if (fr.ceil - bk.ceil).abs() > 0.5 {
                231
            } else {
                continue;
            }
        };
        line(f, x0, y0, x1, y1, c);
    }
    for m in &world.mobjs {
        if m.kind == MKind::Pack && m.respawn == 0 {
            let (x, y) = tr(m.x, m.y);
            for d in -1..=1 {
                line(f, x + d as f32, y - 1.0, x + d as f32, y + 1.0, 200);
            }
        }
        if matches!(m.kind, MKind::Rocket | MKind::Plasma | MKind::Slick) {
            let (x, y) = tr(m.x, m.y);
            line(f, x - 1.0, y, x + 1.0, y, if m.kind == MKind::Slick { 180 } else { 231 });
        }
    }
    for kk in world.karts.iter() {
        let (x, y) = tr(kk.x, kk.y);
        let ang = kk.angle as f32 - k.angle as f32 + std::f32::consts::FRAC_PI_2;
        let s = (24.0 * scale).max(5.0);
        let pt = |dx: f32, dy: f32| -> (f32, f32) {
            let (c, sn) = (ang.cos(), ang.sin());
            (x + (dx * c - dy * sn) * s, y - (dx * sn + dy * c) * s * 1.2)
        };
        let tip = pt(1.0, 0.0);
        let l = pt(-0.7, 0.6);
        let r = pt(-0.7, -0.6);
        let c = kk.color + 2;
        line(f, tip.0, tip.1, l.0, l.1, c);
        line(f, tip.0, tip.1, r.0, r.1, c);
        line(f, l.0, l.1, r.0, r.1, c);
    }
}
