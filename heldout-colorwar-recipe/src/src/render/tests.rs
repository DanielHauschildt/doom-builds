use super::*;
use crate::game::fixed::*;
use crate::game::paint;

const IWAD: &str = "/home/doombuild103/spec/iwads/freedoom2.wad";

fn setup(map: i32) -> Game {
    let args: Vec<String> = ["x", "-iwad", IWAD].iter().map(|s| s.to_string()).collect();
    let mut g = crate::headless::load_game(&args);
    g.init_new(2, 1, map);
    for _ in 0..3 {
        g.ticker(&[TicCmd::default(); 4]);
    }
    g
}

fn place(g: &mut Game, id: MobjId, x: Fixed, y: Fixed) {
    g.unset_thing_position(id);
    let m = &mut g.mobjs[id as usize];
    m.x = x;
    m.y = y;
    g.set_thing_position(id);
    let ss = g.mobjs[id as usize].subsector;
    let s = g.level.subsectors[ss].sector;
    let f = g.level.sectors[s].floorheight;
    let m = &mut g.mobjs[id as usize];
    m.z = f;
    m.floorz = f;
}

fn shots(g: &Game, r: &mut Renderer, tag: &str, timing: bool) -> Vec<(u8, f64)> {
    std::fs::create_dir_all("/tmp/shots").unwrap();
    let pal = g.wad.lump_by_name("PLAYPAL").to_vec();
    let mut out = Vec::new();
    for view in 0..4u8 {
        let mut f = if view == 0 { Frame::new(320, 200) } else { Frame::new(640, 400) };
        r.draw_level(g, view, 1, 11, false, None, &mut f);
        write_png(&format!("/tmp/shots/{}_v{}.png", tag, view), &f, &pal).unwrap();
        if timing {
            let n = 60;
            let t = std::time::Instant::now();
            for _ in 0..n {
                r.draw_level(g, view, 1, 11, false, None, &mut f);
            }
            out.push((view, n as f64 / t.elapsed().as_secs_f64()));
        }
    }
    out
}

use png::write_png;

#[test]
fn screenshots() {
    let mut g = setup(1);
    let mut r = Renderer::new(&g);
    for _ in 0..10 {
        g.ticker(&[TicCmd::default(); 4]);
        r.after_tic(&g);
    }
    let mo = g.players[0].mo.unwrap();
    let (px, py, ang) = { let m = &g.mobjs[mo as usize]; (m.x, m.y, m.angle) };
    let (c, s) = (cos_a(ang), sin_a(ang));
    let at = |d: i32, side: i32| -> (Fixed, Fixed) {
        (px + fixed_mul(c, d << 16) + fixed_mul(s, side << 16), py + fixed_mul(s, d << 16) - fixed_mul(c, side << 16))
    };
    // paint: yours under the player and ahead, theirs to the side
    g.splat(px, py, 64 << 16, paint::YOURS, None);
    for d in [96, 160, 224] {
        let (x, y) = at(d, -20);
        g.splat(x, y, 40 << 16, paint::YOURS, None);
    }
    for d in [128, 200] {
        let (x, y) = at(d, 70);
        g.splat(x, y, 48 << 16, paint::THEIRS, None);
    }
    // wall splats on the first lines ahead
    let lines: Vec<usize> = (0..g.level.lines.len()).filter(|&i| g.level.lines[i].backsector.is_none()).collect();
    let mut best: Vec<(i64, usize)> = lines
        .iter()
        .map(|&i| {
            let l = &g.level.lines[i];
            let mx = (l.v1.x / 2 + l.v2.x / 2 - px) as i64 >> 16;
            let my = (l.v1.y / 2 + l.v2.y / 2 - py) as i64 >> 16;
            let fwd = (mx * c as i64 + my * s as i64) >> 16;
            (if fwd > 32 { mx * mx + my * my } else { i64::MAX }, i)
        })
        .collect();
    best.sort();
    for (k, &(_, li)) in best.iter().take(4).enumerate() {
        let l = g.level.lines[li].clone();
        let (x, y) = (l.v1.x / 2 + l.v2.x / 2, l.v1.y / 2 + l.v2.y / 2);
        let fz = g.level.sectors[l.frontsector].floorheight;
        g.g.shot_origin = (px, py);
        g.add_wall_splat(li, x, y, fz + (40 << 16), (24 + 12 * k as i32) << 16, if k % 2 == 0 { paint::YOURS } else { paint::THEIRS });
    }
    // monsters in front: damaged, surrendered, full
    let mons: Vec<MobjId> = (0..g.mobjs.len() as u32).filter(|&i| { let m = &g.mobjs[i as usize]; !m.removed && m.flags & mf::COUNTS_AS_KILL != 0 }).collect();
    let spots = [(140, -40), (180, 30), (230, -5)];
    for (k, &id) in mons.iter().take(3).enumerate() {
        let (x, y) = at(spots[k].0, spots[k].1);
        place(&mut g, id, x, y);
        let sh = g.mobjinfo[g.mobjs[id as usize].ty].spawnhealth;
        let m = &mut g.mobjs[id as usize];
        m.angle = ang.wrapping_add(ANG180);
        match k {
            0 => m.health = sh / 2,
            1 => {
                m.health = 1;
                m.flags |= crate::game::mobj::MF_SURRENDERED;
            }
            _ => {}
        }
    }
    for _ in 0..2 {
        g.ticker(&[TicCmd::default(); 4]);
        r.after_tic(&g);
    }
    for m in &mons[..3.min(mons.len())] {
        let mm = &g.mobjs[*m as usize];
        eprintln!("monster ty {} health {} flags {:x}", mm.ty, mm.health, mm.flags);
    }
    let t = shots(&g, &mut r, "a", true);
    for (v, fps) in &t {
        eprintln!("view {} : {:.1} frames/s", v, fps);
    }
    // diving and moving
    let mut cmd = TicCmd::default();
    cmd.buttons = BT_DIVE;
    cmd.forwardmove = 25;
    for _ in 0..12 {
        g.splat(g.mobjs[mo as usize].x, g.mobjs[mo as usize].y, 64 << 16, paint::YOURS, None);
        g.ticker(&[cmd, TicCmd::default(), TicCmd::default(), TicCmd::default()]);
        r.after_tic(&g);
    }
    eprintln!("diving {} dive_tics {}", g.players[0].diving, g.players[0].dive_tics);
    shots(&g, &mut r, "dive", false);
    // a dark map with low detail and small window
    let mut f = Frame::new(320, 200);
    r.draw_level(&g, 0, 1, 7, true, None, &mut f);
    write_png("/tmp/shots/dive_small_low.png", &f, &g.wad.lump_by_name("PLAYPAL").to_vec()).unwrap();
}

#[test]
fn other_map() {
    let mut g = setup(4);
    let mut r = Renderer::new(&g);
    let mut cmd = TicCmd::default();
    cmd.forwardmove = 25;
    for _ in 0..60 {
        g.ticker(&[cmd, TicCmd::default(), TicCmd::default(), TicCmd::default()]);
        r.after_tic(&g);
    }
    let mo = g.players[0].mo.unwrap();
    let (px, py) = (g.mobjs[mo as usize].x, g.mobjs[mo as usize].y);
    for (i, m) in g.mobjs.iter().enumerate() {
        if !m.removed && (m.x - px).abs() < (160 << 16) && (m.y - py).abs() < (160 << 16) {
            eprintln!("near: id {} ty {} sprite {} frame {:x} flags {:x}", i, m.ty, m.sprite, m.frame, m.flags);
        }
    }
    let t0 = std::time::Instant::now();
    for _ in 0..35 {
        r.after_tic(&g);
    }
    eprintln!("after_tic: {:.2} ms", t0.elapsed().as_secs_f64() * 1000.0 / 35.0);
    let t = shots(&g, &mut r, "m4", true);
    for (v, fps) in &t {
        eprintln!("map4 view {} : {:.1} frames/s", v, fps);
    }
}
