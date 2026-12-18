//! Debug tool: draws the map and the path of player 0 into a PNG.

use crate::game::Game;

pub struct Trace {
    pub pts: Vec<(i32, i32, bool)>,
}

impl Trace {
    pub fn new() -> Trace {
        Trace { pts: Vec::new() }
    }
    pub fn record(&mut self, g: &Game) {
        if let Some(m) = g.players[0].mo {
            let mo = &g.mobjs[m];
            self.pts.push((mo.x >> 16, mo.y >> 16, g.players[0].health > 0));
        }
    }
    pub fn write(&self, g: &Game, path: &str) {
        let lv = &g.level;
        let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for v in &lv.vertexes {
            minx = minx.min(v.x >> 16);
            maxx = maxx.max(v.x >> 16);
            miny = miny.min(v.y >> 16);
            maxy = maxy.max(v.y >> 16);
        }
        let scale = ((maxx - minx).max(maxy - miny) as f64 / 1400.0).max(0.1);
        let w = ((maxx - minx) as f64 / scale) as usize + 20;
        let h = ((maxy - miny) as f64 / scale) as usize + 20;
        let mut img = vec![0u8; w * h * 3];
        let mut plot = |x: i32, y: i32, c: [u8; 3], img: &mut Vec<u8>| {
            let px = ((x - minx) as f64 / scale) as i64 + 10;
            let py = h as i64 - 10 - ((y - miny) as f64 / scale) as i64;
            if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                let i = (py as usize * w + px as usize) * 3;
                img[i..i + 3].copy_from_slice(&c);
            }
        };
        let mut line = |x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 3], img: &mut Vec<u8>| {
            let n = (((x1 - x0).abs().max((y1 - y0).abs()) as f64) / scale * 2.0) as i32 + 1;
            for i in 0..=n {
                let x = x0 + ((x1 - x0) as i64 * i as i64 / n as i64) as i32;
                let y = y0 + ((y1 - y0) as i64 * i as i64 / n as i64) as i32;
                plot(x, y, c, img);
            }
        };
        for l in &lv.lines {
            let a = lv.vertexes[l.v1];
            let b = lv.vertexes[l.v2];
            let c = if l.backsector.is_none() { [200, 200, 200] } else if l.special != 0 { [200, 200, 0] } else { [90, 90, 90] };
            line(a.x >> 16, a.y >> 16, b.x >> 16, b.y >> 16, c, &mut img);
        }
        for w2 in self.pts.windows(2) {
            let c = if w2[1].2 { [0, 255, 0] } else { [255, 0, 0] };
            line(w2[0].0, w2[0].1, w2[1].0, w2[1].1, c, &mut img);
        }
        for t in &g.thinkers {
            if let crate::game::Thinker::Mobj(m) = *t {
                let mo = &g.mobjs[m];
                if mo.flags & crate::game::mobj::MF_COUNTKILL != 0 {
                    let c = if mo.health > 0 { [255, 0, 255] } else { [120, 0, 120] };
                    for d in -2..=2 {
                        plot((mo.x >> 16) + d * scale as i32, mo.y >> 16, c, &mut img);
                        plot(mo.x >> 16, (mo.y >> 16) + d * scale as i32, c, &mut img);
                    }
                }
            }
        }
        let _ = crate::draw::video::write_png(path, w, h, &img);
    }
}
