//! Procedurally built kart pictures: a small voxel kart rendered from 32
//! directions in 8 paint colors, plus exhaust flame and drift spark sprites.

use crate::assets::Picture;

pub const KART_COLORS: [(u8, u8, u8); 8] = [
    (60, 200, 60),   // green (player)
    (220, 40, 30),   // red
    (50, 90, 235),   // blue
    (240, 210, 50),  // yellow
    (250, 130, 20),  // orange
    (215, 215, 225), // silver
    (160, 70, 200),  // purple
    (150, 100, 55),  // brown
];

pub struct PalMatch {
    pal: Vec<(i32, i32, i32)>,
    cache: std::collections::HashMap<(u8, u8, u8), u8>,
}

impl PalMatch {
    pub fn new(p: &[u8; 768]) -> PalMatch {
        PalMatch { pal: (0..256).map(|i| (p[i * 3] as i32, p[i * 3 + 1] as i32, p[i * 3 + 2] as i32)).collect(), cache: Default::default() }
    }
    pub fn nearest(&mut self, r: u8, g: u8, b: u8) -> u8 {
        if let Some(&c) = self.cache.get(&(r, g, b)) {
            return c;
        }
        let mut best = 0;
        let mut bd = i32::MAX;
        for (i, &(pr, pg, pb)) in self.pal.iter().enumerate() {
            // skip the palette's "transparent cyan" (247) and pure blacks duplicates fine
            let d = (pr - r as i32).pow(2) * 3 + (pg - g as i32).pow(2) * 4 + (pb - b as i32).pow(2) * 2;
            if d < bd {
                bd = d;
                best = i;
            }
        }
        self.cache.insert((r, g, b), best as u8);
        best as u8
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mat {
    Empty,
    Paint,
    Dark,
    Metal,
    Tire,
    Hub,
    Seat,
    Light,
    Number,
}

pub const KART_DRAW_SCALE: f32 = 1.0;
const VX: i32 = 56; // x from -28..28
const VY: i32 = 44; // y from -22..22
const VZ: i32 = 26; // z from 0..26

fn build_voxels() -> Vec<Mat> {
    let mut v = vec![Mat::Empty; (VX * VY * VZ) as usize];
    let idx = |x: i32, y: i32, z: i32| -> Option<usize> {
        let (ix, iy) = (x + VX / 2, y + VY / 2);
        if ix < 0 || iy < 0 || z < 0 || ix >= VX || iy >= VY || z >= VZ {
            None
        } else {
            Some(((z * VY + iy) * VX + ix) as usize)
        }
    };
    let mut set = |x: i32, y: i32, z: i32, m: Mat| {
        if let Some(i) = idx(x, y, z) {
            v[i] = m;
        }
    };
    for x in -28..28 {
        for y in -22..22 {
            for z in 0..26 {
                let (fx, fy, fz) = (x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
                let ay = fy.abs();
                let mut m = Mat::Empty;
                // floor pan
                if (-21.0..23.0).contains(&fx) && ay < 12.0 && (3.0..6.0).contains(&fz) {
                    m = Mat::Dark;
                }
                // side pods (rounded top)
                if (-15.0..13.0).contains(&fx) && (8.0..15.0).contains(&ay) && fz >= 4.0 {
                    let top = 12.0 - ((ay - 11.5) / 3.5).powi(2) * 2.0;
                    if fz < top {
                        m = Mat::Paint;
                    }
                }
                // nose cone: tapers toward the front and slopes down
                if (6.0..25.0).contains(&fx) && fz >= 4.0 {
                    let t = (fx - 6.0) / 19.0;
                    let half = 8.0 - t * 3.0;
                    let top = 12.0 - t * 5.0;
                    if ay < half && fz < top {
                        m = Mat::Paint;
                    }
                }
                // racing number plate on nose top
                if (9.0..15.0).contains(&fx) && ay < 3.0 && (10.0..11.5).contains(&fz) {
                    m = Mat::Number;
                }
                // front bumper
                if (24.0..27.0).contains(&fx) && ay < 13.0 && (3.0..6.0).contains(&fz) {
                    m = Mat::Metal;
                }
                // cockpit rim
                if (-9.0..7.0).contains(&fx) && (6.0..8.0).contains(&ay) && (5.0..12.0).contains(&fz) {
                    m = Mat::Paint;
                }
                // seat
                if (-11.0..-1.0).contains(&fx) && ay < 6.0 && (5.0..9.0).contains(&fz) {
                    m = Mat::Seat;
                }
                if (-12.0..-8.0).contains(&fx) && ay < 6.0 && (5.0..19.0).contains(&fz) {
                    m = Mat::Seat;
                }
                // steering wheel
                if (5.0..7.0).contains(&fx) && ay < 4.0 && (11.0..15.0).contains(&fz) && !(ay < 2.0 && (12.0..14.0).contains(&fz)) {
                    m = Mat::Dark;
                }
                // engine block
                if (-22.0..-12.0).contains(&fx) && ay < 8.0 && (6.0..15.0).contains(&fz) {
                    m = Mat::Metal;
                    if ((fz as i32) % 3 == 0) && fx < -14.0 {
                        m = Mat::Dark;
                    }
                }
                // exhaust pipes
                let pdy = ay - 4.5;
                let pdz = fz - 12.0;
                if (-27.0..-20.0).contains(&fx) && pdy * pdy + pdz * pdz < 4.0 {
                    m = if fx < -26.0 { Mat::Dark } else { Mat::Metal };
                }
                // rear bumper / spoiler
                if (-25.0..-21.0).contains(&fx) && ay < 15.0 && (3.0..7.0).contains(&fz) {
                    m = Mat::Paint;
                }
                if (-26.0..-21.0).contains(&fx) && ay < 16.0 && (17.0..19.0).contains(&fz) {
                    m = Mat::Paint;
                }
                if (-24.0..-22.0).contains(&fx) && (9.0..11.0).contains(&ay) && (6.0..17.0).contains(&fz) {
                    m = Mat::Metal;
                }
                // tail lights
                if (-26.0..-25.0).contains(&fx) && (10.0..14.0).contains(&ay) && (4.0..6.0).contains(&fz) {
                    m = Mat::Light;
                }
                // wheels (cylinders along y)
                for &(cx, r, y0, y1) in &[(15.0f32, 5.5f32, 12.0f32, 19.0f32), (-15.0, 6.5, 12.0, 21.0)] {
                    let dx = fx - cx;
                    let dz = fz - r;
                    let rr = dx * dx + dz * dz;
                    if (y0..y1).contains(&ay) && rr < r * r {
                        m = if rr < (r * 0.45).powi(2) && ay > y1 - 1.5 { Mat::Hub } else { Mat::Tire };
                    }
                }
                if m != Mat::Empty {
                    set(x, y, z, m);
                }
            }
        }
    }
    v
}

fn mat_color(m: Mat, paint: (u8, u8, u8)) -> (f32, f32, f32) {
    let c = |r: u8, g: u8, b: u8| (r as f32, g as f32, b as f32);
    match m {
        Mat::Paint => c(paint.0, paint.1, paint.2),
        Mat::Dark => c(45, 45, 50),
        Mat::Metal => c(160, 160, 165),
        Mat::Tire => c(30, 30, 30),
        Mat::Hub => c(190, 190, 190),
        Mat::Seat => c(60, 40, 30),
        Mat::Light => c(255, 40, 20),
        Mat::Number => c(240, 240, 240),
        Mat::Empty => c(0, 0, 0),
    }
}

/// kart_pics[color][rot]: rot 16 = seen from behind, rot 0 = seen from the front.
pub fn build_kart_pics(palette: &[u8; 768]) -> Vec<Vec<Picture>> {
    let vox = build_voxels();
    let mut pm = PalMatch::new(palette);
    // surface voxels with normals
    let mut surf: Vec<(f32, f32, f32, Mat, (f32, f32, f32))> = Vec::new();
    let get = |x: i32, y: i32, z: i32| -> bool {
        let (ix, iy) = (x + VX / 2, y + VY / 2);
        if ix < 0 || iy < 0 || z < 0 || ix >= VX || iy >= VY || z >= VZ {
            false
        } else {
            vox[((z * VY + iy) * VX + ix) as usize] != Mat::Empty
        }
    };
    for z in 0..VZ {
        for y in -VY / 2..VY / 2 {
            for x in -VX / 2..VX / 2 {
                let m = vox[((z * VY + y + VY / 2) * VX + x + VX / 2) as usize];
                if m == Mat::Empty {
                    continue;
                }
                let mut n = (0.0f32, 0.0f32, 0.0f32);
                let mut exposed = false;
                for dz in -1..=1 {
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            if (dx, dy, dz) == (0, 0, 0) {
                                continue;
                            }
                            if !get(x + dx, y + dy, z + dz) {
                                n.0 += dx as f32;
                                n.1 += dy as f32;
                                n.2 += dz as f32;
                                if dx.abs() + dy.abs() + dz.abs() == 1 {
                                    exposed = true;
                                }
                            }
                        }
                    }
                }
                if !exposed {
                    continue;
                }
                let l = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt().max(0.001);
                surf.push((x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5, m, (n.0 / l, n.1 / l, n.2 / l)));
            }
        }
    }
    let elev: f32 = 0.30; // radians the camera looks down
    let (se, ce) = (elev.sin(), elev.cos());
    let (pw, ph) = (72i32, 52i32);
    let mut out = Vec::new();
    for &paint in KART_COLORS.iter() {
        let mut set = Vec::new();
        for r in 0..32 {
            let diff = (r as f32 * 11.25 - 180.0).to_radians();
            // direction from viewer to kart, in kart space
            let d = (diff.cos() * ce, diff.sin() * ce, -se);
            let right = (diff.sin(), -diff.cos(), 0.0f32);
            // up = right x d
            let mut up = (right.1 * d.2 - right.2 * d.1, right.2 * d.0 - right.0 * d.2, right.0 * d.1 - right.1 * d.0);
            if up.2 < 0.0 {
                up = (-up.0, -up.1, -up.2);
            }
            // light from upper front-left in world terms (fixed relative to the viewer)
            let lv = {
                let l = (-d.0 * 0.5 + up.0 * 0.7 - right.0 * 0.4, -d.1 * 0.5 + up.1 * 0.7 - right.1 * 0.4, -d.2 * 0.5 + up.2 * 0.7 - right.2 * 0.4);
                let n = (l.0 * l.0 + l.1 * l.1 + l.2 * l.2).sqrt();
                (l.0 / n, l.1 / n, l.2 / n)
            };
            let mut pic = Picture::new_blank(pw, ph);
            let mut zbuf = vec![f32::MAX; (pw * ph) as usize];
            // origin: kart center at ground; place ground point at row ph-12
            let oy = ph as f32 - 14.0;
            let ox = pw as f32 / 2.0;
            for &(x, y, z, m, n) in &surf {
                // (1.0: the kart is drawn 44 units wide; its collision box is 24)
                let (x, y, z) = (x * KART_DRAW_SCALE, y * KART_DRAW_SCALE, z * KART_DRAW_SCALE);
                let facing = n.0 * d.0 + n.1 * d.1 + n.2 * d.2;
                if facing > 0.35 {
                    continue; // back face
                }
                let sx = ox + x * right.0 + y * right.1;
                let sy = oy - (x * up.0 + y * up.1 + z * up.2);
                let depth = x * d.0 + y * d.1 + z * d.2;
                let lam = (n.0 * lv.0 + n.1 * lv.1 + n.2 * lv.2).max(0.0);
                let shade = 0.38 + 0.75 * lam;
                let base = mat_color(m, paint);
                let spec = if m == Mat::Paint || m == Mat::Metal { lam.powi(12) * 90.0 } else { 0.0 };
                let col = (
                    (base.0 * shade + spec).min(255.0) as u8,
                    (base.1 * shade + spec).min(255.0) as u8,
                    (base.2 * shade + spec).min(255.0) as u8,
                );
                let c = pm.nearest(col.0, col.1, col.2);
                let (px0, py0) = (sx.floor() as i32, sy.floor() as i32);
                for (ddx, ddy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (px, py) = (px0 + ddx, py0 + ddy);
                    if px < 0 || py < 0 || px >= pw || py >= ph {
                        continue;
                    }
                    let zi = (px * ph + py) as usize;
                    let dd = depth + (ddx + ddy) as f32 * 0.3;
                    if dd < zbuf[zi] {
                        zbuf[zi] = dd;
                        pic.put(px, py, c);
                    }
                }
            }
            // dark outline for readability
            let mut outlined = pic.clone();
            let outline = pm.nearest(10, 10, 10);
            for px in 0..pw {
                for py in 0..ph {
                    let i = (px * ph + py) as usize;
                    if pic.mask[i] != 0 {
                        continue;
                    }
                    let mut near = false;
                    for (ddx, ddy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        let (qx, qy) = (px + ddx, py + ddy);
                        if qx >= 0 && qy >= 0 && qx < pw && qy < ph && pic.mask[(qx * ph + qy) as usize] != 0 {
                            near = true;
                        }
                    }
                    if near {
                        outlined.put(px, py, outline);
                    }
                }
            }
            outlined.leftoffset = pw / 2;
            outlined.topoffset = oy as i32 + 2;
            set.push(outlined);
        }
        out.push(set);
    }
    out
}

/// 0,1: exhaust flames; 2,3: blue drift sparks; 4,5: orange drift sparks.
pub fn build_spark_pics(palette: &[u8; 768]) -> Vec<Picture> {
    let mut pm = PalMatch::new(palette);
    let mut out = Vec::new();
    let mut seed: u32 = 12345;
    let mut rnd = || {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        ((seed >> 16) & 0x7fff) as f32 / 32767.0
    };
    for f in 0..2 {
        let (w, h) = (28, 16);
        let mut p = Picture::new_blank(w, h);
        for x in 0..w {
            for y in 0..h {
                let cx = (x as f32 - w as f32 / 2.0) / (w as f32 / 2.0);
                let cy = (y as f32 - h as f32 * 0.6) / (h as f32 * 0.5);
                let d = cx * cx + cy * cy * 1.4 + rnd() * 0.35 + f as f32 * 0.1;
                if d < 1.0 {
                    let t = 1.0 - d;
                    let c = (255u8, (120.0 + t * 135.0) as u8, (t * t * 160.0) as u8);
                    p.put(x, y, pm.nearest(c.0, c.1, c.2));
                }
            }
        }
        p.leftoffset = w / 2;
        p.topoffset = h;
        out.push(p);
    }
    for &(r, g, b) in &[(80u8, 160u8, 255u8), (255, 150, 40)] {
        for _f in 0..2 {
            let (w, h) = (40, 18);
            let mut p = Picture::new_blank(w, h);
            for _ in 0..22 {
                let x = (rnd() * (w - 2) as f32) as i32 + 1;
                let y = (rnd() * (h - 2) as f32) as i32 + 1;
                let c = pm.nearest(r, g, b);
                let hi = pm.nearest(255, 255, 230);
                p.put(x, y, hi);
                p.put(x - 1, y, c);
                p.put(x + 1, y, c);
                p.put(x, y - 1, c);
            }
            p.leftoffset = w / 2;
            p.topoffset = h;
            out.push(p);
        }
    }
    out
}
