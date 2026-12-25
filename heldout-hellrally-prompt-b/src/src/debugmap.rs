//! Top-down debug picture of the course (lines, nav field, karts). Used by tests.
use crate::game::World;

pub fn render(w: &World, size: usize, trails: &[Vec<(f64, f64)>]) -> (usize, usize, Vec<u8>) {
    let lv = &w.level;
    let mut b = (lv.bbox[0] - 16.0, lv.bbox[1] - 16.0, lv.bbox[2] + 16.0, lv.bbox[3] + 16.0);
    if let Ok(v) = std::env::var("DBG_VIEW") {
        let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        if p.len() == 4 {
            b = (p[0], p[1], p[2], p[3]);
        }
    }
    let (x0, y0, x1, y1) = b;
    let sc = size as f64 / (x1 - x0).max(y1 - y0);
    let iw = ((x1 - x0) * sc) as usize + 1;
    let ih = ((y1 - y0) * sc) as usize + 1;
    let mut img = vec![0u8; iw * ih * 3];
    let tp = |x: f64, y: f64| (((x - x0) * sc) as i32, (ih as f64 - 1.0 - (y - y0) * sc) as i32);
    let mut put = |img: &mut Vec<u8>, x: i32, y: i32, c: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < iw && (y as usize) < ih {
            let o = (y as usize * iw + x as usize) * 3;
            img[o..o + 3].copy_from_slice(&c);
        }
    };
    // nav field
    let maxd = w.nav.dist.iter().filter(|d| d.is_finite()).fold(1.0f32, |a, &b| a.max(b));
    for py in 0..ih {
        for px in 0..iw {
            let x = x0 + px as f64 / sc;
            let y = y0 + (ih - 1 - py) as f64 / sc;
            if let Some(c) = w.nav.cell_of(x, y) {
                let d = w.nav.dist[c as usize];
                let o = (py * iw + px) * 3;
                if d.is_finite() {
                    let t = d / maxd;
                    img[o] = (40.0 + 120.0 * t) as u8;
                    img[o + 1] = (40.0 + 80.0 * (1.0 - t)) as u8;
                    img[o + 2] = 60;
                } else if w.nav.valid[c as usize] {
                    img[o] = 30;
                    img[o + 1] = 30;
                    img[o + 2] = 30;
                }
            }
        }
    }
    let line = |img: &mut Vec<u8>, a: (f64, f64), b: (f64, f64), c: [u8; 3], put: &mut dyn FnMut(&mut Vec<u8>, i32, i32, [u8; 3])| {
        let (ax, ay) = tp(a.0, a.1);
        let (bx, by) = tp(b.0, b.1);
        let n = (bx - ax).abs().max((by - ay).abs()).max(1);
        for i in 0..=n {
            put(img, ax + (bx - ax) * i / n, ay + (by - ay) * i / n, c);
        }
    };
    for (li, l) in lv.lines.iter().enumerate() {
        let a = lv.verts[l.v1];
        let b = lv.verts[l.v2];
        let c = if w.finish_lines.iter().any(|f| f.0 == li) {
            [255, 255, 0]
        } else if l.back.is_none() {
            [255, 255, 255]
        } else if crate::game::nav::wall_line(lv, li) {
            [200, 120, 120]
        } else {
            [110, 110, 110]
        };
        line(&mut img, (a.x, a.y), (b.x, b.y), c, &mut put);
    }
    for win in w.nav.route.windows(2) {
        line(&mut img, win[0], win[1], [0, 255, 0], &mut put);
    }
    let cols = [[255, 0, 0], [0, 128, 255], [255, 128, 0], [255, 0, 255], [0, 255, 255], [255, 255, 128], [128, 255, 128], [255, 255, 255]];
    for (i, t) in trails.iter().enumerate() {
        for p in t {
            let (x, y) = tp(p.0, p.1);
            put(&mut img, x, y, cols[i % 8]);
        }
    }
    for (i, k) in w.karts.iter().enumerate() {
        let (x, y) = tp(k.x, k.y);
        for dy in -3..=3 {
            for dx in -3..=3 {
                put(&mut img, x + dx, y + dy, cols[i % 8]);
            }
        }
    }
    for &(rx, ry) in &w.rescue_log {
        let (x, y) = tp(rx, ry);
        for d in -4..=4 {
            put(&mut img, x + d, y + d, [255, 255, 255]);
            put(&mut img, x + d, y - d, [255, 255, 255]);
        }
    }
    for m in &w.mobjs {
        if m.kind == crate::game::MKind::Pack {
            let (x, y) = tp(m.x, m.y);
            put(&mut img, x, y, [0, 0, 255]);
            put(&mut img, x + 1, y, [0, 0, 255]);
        }
    }
    (iw, ih, img)
}
