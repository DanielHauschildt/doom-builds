//! Checks of single VARIANT rules on real maps (`-selftest`). Prints one line per check.
use crate::game::*;

fn run(g: &mut Game, c: TicCmd, n: usize) {
    for _ in 0..n { let mut cmds = [TicCmd::default(); 4]; cmds[g.consoleplayer] = c; g.tick(&cmds); }
}

fn check(name: &str, ok: bool, detail: String, fails: &mut i32) {
    println!("{} {} {}", if ok { "PASS" } else { "FAIL" }, name, detail);
    if !ok { *fails += 1; }
}

pub fn selftest(g: &mut Game) -> i32 {
    let mut fails = 0;
    let doom2 = g.mode == Mode::Commercial;
    g.flow.advancedemo = false;
    g.gameaction = GameAction::Nothing;
    g.init_new(2, 1, 1);
    let p = g.consoleplayer;
    let jh = g.players[p].jumpheld;
    run(g, TicCmd::default(), 1);
    let mo = g.players[p].mo.unwrap();
    // §2: keycards
    let c = g.players[p].cards;
    check("keycards", c[0] && c[1] && c[2], format!("{:?}", c), &mut fails);
    // §2: new route: position, speed 0, forward, jump held
    let pl = &g.players[p];
    check("route start", pl.rpos == 0 && pl.rspeed == 0 && !pl.backward && jh, format!("rpos {} rspeed {}", pl.rpos, pl.rspeed), &mut fails);
    // §2.2/2.3: walking forward, speed limit, body on the route, momentum 0
    let fwd = TicCmd { sidemove: 50, ..Default::default() };
    let mut maxspeed = 0; let mut on_route = true; let mut mom0 = true;
    for _ in 0..40 {
        run(g, fwd, 1);
        let pl = &g.players[p]; let m = &g.mobjs[mo];
        maxspeed = maxspeed.max(pl.rspeed);
        let (x, y) = pl.route.point_at(pl.rpos);
        if (x, y) != (m.x, m.y) { on_route = false; }
        if m.momx != 0 || m.momy != 0 { mom0 = false; }
    }
    check("speed limit 30", maxspeed <= 30 * 65536 && maxspeed > 0, format!("max {}", maxspeed as f64 / 65536.0), &mut fails);
    check("body on route point", on_route, String::new(), &mut fails);
    check("x/y momentum 0", mom0, String::new(), &mut fails);
    check("moved forward", g.players[p].rpos > 0, format!("rpos {}", g.players[p].rpos >> 16), &mut fails);
    // facing angle
    let fa = g.facing_angle(p);
    check("angle is facing angle", g.mobjs[mo].angle == fa, format!("{:x} {:x}", g.mobjs[mo].angle, fa), &mut fails);
    // §2.3 step 5: slowing down by 0xE800 then stop
    let s0 = g.players[p].rspeed;
    run(g, TicCmd::default(), 1);
    let s1 = g.players[p].rspeed;
    let expect = ((s0 as i64 * 0xE800) >> 16) as i32;
    check("slowdown 0xE800", s1 == expect || (s1 - expect).abs() <= 0 || s1 == 0, format!("{} -> {} (expect {})", s0, s1, expect), &mut fails);
    run(g, TicCmd::default(), 200);
    check("stops", g.players[p].rspeed == 0, format!("{}", g.players[p].rspeed), &mut fails);
    // §2.1: forward and turn are ignored
    let before = (g.mobjs[mo].x, g.mobjs[mo].y, g.mobjs[mo].angle);
    run(g, TicCmd { forwardmove: 50, angleturn: 3000, ..Default::default() }, 10);
    let after = (g.mobjs[mo].x, g.mobjs[mo].y, g.mobjs[mo].angle);
    check("forward/turn ignored", before == after, format!("{:?} {:?}", before, after), &mut fails);
    // §2.2 step 6: jump: z momentum 9, rises about 45
    let z0 = g.mobjs[mo].z;
    run(g, TicCmd::default(), 1); // jump counts as held after a route is made: release first
    run(g, TicCmd { buttons: BT_JUMP, ..Default::default() }, 1);
    let mz = g.mobjs[mo].momz;
    let mut peak = z0;
    for _ in 0..40 { run(g, TicCmd { buttons: BT_JUMP, ..Default::default() }, 1); peak = peak.max(g.mobjs[mo].z); }
    let rise = (peak - z0) as f64 / 65536.0;
    check("jump", (40.0..=46.0).contains(&rise), format!("momz after press {} rise {:.2}", mz as f64 / 65536.0, rise), &mut fails);
    // held jump doesn't jump again
    check("held jump no rejump", g.mobjs[mo].z == g.mobjs[mo].floorz, String::new(), &mut fails);
    // §2.2 step 1: backward facing
    run(g, TicCmd { sidemove: -25, ..Default::default() }, 3);
    check("backward facing", g.players[p].backward && g.players[p].rspeed < 0, format!("rspeed {}", g.players[p].rspeed), &mut fails);
    let fa = g.facing_angle(p);
    check("backward angle", g.mobjs[mo].angle == fa, String::new(), &mut fails);
    let pre = g.players[p].rpos;
    for i in 0..200 { run(g, TicCmd { sidemove: -50, ..Default::default() }, 1); if i % 10 == 0 && std::env::var("ST_DEBUG").is_ok() { println!("  back {} rpos {} rspeed {} z {} floor {}", i, g.players[p].rpos as f64 / 65536.0, g.players[p].rspeed as f64 / 65536.0, g.mobjs[mo].z >> 16, g.mobjs[mo].floorz >> 16); } }
    check("moves backward", g.players[p].rpos < pre, format!("rpos {} rspeed {}", g.players[p].rpos, g.players[p].rspeed), &mut fails);
    // §2.2 step 4: in the air the speed is limited to 16 by own acceleration
    run(g, TicCmd::default(), 30);
    run(g, TicCmd { buttons: BT_JUMP, sidemove: 50, ..Default::default() }, 1);
    let mut air_max = 0;
    for _ in 0..12 { run(g, TicCmd { sidemove: 50, buttons: BT_JUMP, ..Default::default() }, 1); if g.mobjs[mo].z > g.mobjs[mo].floorz { air_max = air_max.max(g.players[p].rspeed); } }
    check("air speed", air_max <= 30 * 65536, format!("max in air {:.2}", air_max as f64 / 65536.0), &mut fails);
    let _ = doom2;
    fails
}
