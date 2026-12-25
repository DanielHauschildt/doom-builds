//! Rule checks for the kart variant on the Freedoom levels.
//! Run with `cargo test --release`. They need ~/spec/iwads.
use super::*;
use std::rc::Rc;

fn iwad(name: &str) -> String {
    format!("{}/spec/iwads/{}", std::env::var("HOME").unwrap(), name)
}

fn game_on(wadname: &str, episode: i32, map: i32, rivals: usize) -> Game {
    let wad = Rc::new(crate::wad::Wad::load(&iwad(wadname)).unwrap());
    let assets = Rc::new(crate::assets::Assets::load(&wad, &crate::info::SPRNAMES.to_vec()));
    let mode = if wad.find("MAP01").is_some() { GameMode::Commercial } else { GameMode::Retail };
    let mut g = Game::new(wad.clone(), assets, mode);
    let text = wad.get("DEHACKED").map(|d| String::from_utf8_lossy(d).to_string()).unwrap_or_default();
    crate::dehacked::apply(&mut g, &text);
    g.gameepisode = episode;
    g.gamemap = map;
    g.kart.num_rivals = rivals;
    g.setup_level().unwrap();
    g
}
fn game(map: i32, rivals: usize) -> Game {
    game_on("freedoom2.wad", 1, map, rivals)
}

fn near(a: Fixed, b: Fixed) -> bool {
    (a - b).abs() <= 256
}
fn cmd(forward: i8, turn: i16, buttons: u8) -> TicCmd {
    TicCmd { forwardmove: forward, angleturn: turn, buttons, ..Default::default() }
}
fn tic(g: &mut Game, c: TicCmd) {
    g.players[0].cmd = c;
    g.ticker();
}
fn run_to(g: &mut Game, leveltime: i32, c: TicCmd) {
    while g.leveltime < leveltime {
        tic(g, c);
    }
}
fn p0(g: &Game) -> usize {
    g.kart.racer_of_player(0).unwrap()
}
fn body(g: &Game, r: usize) -> usize {
    g.kart.racers[r].mo
}
/// Put a racer at the center of its start-square-like spot, with an angle and speed.
fn put(g: &mut Game, r: usize, x: Fixed, y: Fixed, angle: Angle, f: Fixed) {
    let id = body(g, r);
    g.place_racer(id, x, y);
    let m = g.mo_mut(id);
    m.z = m.floorz;
    m.momz = 0;
    m.angle = angle;
    g.set_fg(id, f, 0);
}
/// A course square far from walls: all 8 neighbours and their neighbours open course squares on one floor.
pub(crate) fn roomy_square(g: &Game) -> usize {
    let c = &g.kart.course;
    let ok = |i: i32| -> bool {
        if i < 0 || i as usize >= c.open.len() {
            return false;
        }
        let i = i as usize;
        if !c.open[i] || !c.is_course(i) || c.goal[i] {
            return false;
        }
        let (x, y) = c.center_fixed(i);
        let s = &g.level.sectors[g.level.sector_at(x, y)];
        let (slow, spin) = sector_kind(&g.assets.flat_names, s);
        !slow && !spin && s.ceilingheight - s.floorheight >= 100 * UNIT
    };
    let fz = |i: usize| {
        let (x, y) = c.center_fixed(i);
        g.level.sectors[g.level.sector_at(x, y)].floorheight
    };
    for i in 0..c.open.len() as i32 {
        if !ok(i) {
            continue;
        }
        let mut good = true;
        'n: for dy in -3..=3 {
            for dx in -3..=3 {
                let j = i + dy * c.cols + dx;
                if !ok(j) || fz(j as usize) != fz(i as usize) {
                    good = false;
                    break 'n;
                }
            }
        }
        if good {
            return i as usize;
        }
    }
    panic!("no roomy square");
}
pub(crate) fn square_dir(g: &Game, s: usize) -> Angle {
    let c = &g.kart.course;
    let (cx, cy) = c.center(s);
    let (nx, ny) = c.center(c.next[s] as usize);
    angle_from_f64((ny - cy).atan2(nx - cx))
}

#[test]
fn course_laps_and_grid() {
    let g = game(1, 7);
    let c = &g.kart.course;
    assert!(c.d >= 256);
    let laps = if c.d >= 8192 { 3 } else { ((24576 + c.d - 1) / c.d).min(9) as i32 };
    assert_eq!(g.kart.laps, laps);
    assert_eq!(g.kart.racers.len(), 8);
    // racer order: players first, then rivals in table order
    assert!(g.kart.racers[0].player == Some(0));
    for k in 0..7 {
        assert_eq!(g.mo(g.kart.racers[k + 1].mo).typ, RIVAL_TYPES[k]);
        let m = g.mo(g.kart.racers[k + 1].mo);
        assert_eq!((m.radius, m.height, m.health), (16 * UNIT, 56 * UNIT, 100));
    }
    // grid order of positions: rivals then players
    assert_eq!(g.kart.positions, vec![1, 2, 3, 4, 5, 6, 7, 0]);
    // no door, exit, kill monster or pickup survives
    for l in &g.level.lines {
        assert!(![1, 11, 51, 52, 124, 26, 27, 28, 31, 32, 33, 34, 117, 118].contains(&l.special));
    }
    for th in g.thinkers.iter().flatten() {
        if let Thinker::Mobj(m) = th {
            if m.racer.is_none() {
                assert!(m.flags & MF_COUNTKILL == 0);
                if m.flags & MF_SPECIAL != 0 {
                    assert_eq!(m.typ, g.kart.pack_type);
                }
            }
        }
    }
    // next squares descend in distance
    for i in 0..c.open.len() {
        if c.is_course(i) && !c.goal[i] {
            let n = c.next[i] as usize;
            assert!(c.dist[n] < c.dist[i]);
        }
    }
}

#[test]
fn stall_and_start_burst() {
    // throttle from the first tic: a stall of 18
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 106, cmd(50, 0, 0));
    assert_eq!(g.kart.racers[r].stall, 17);
    assert_eq!(g.kart.racers[r].burst, 0);
    run_to(&mut g, 122, cmd(50, 0, 0));
    assert!(near(g.racer_f(body(&g, r)), 0), "stalled racers don't accelerate");
    run_to(&mut g, 126, cmd(50, 0, 0));
    assert!(g.racer_f(body(&g, r)) > 0);
    // throttle for the last 10 tics: a burst of 35, acceleration 1 unit
    let mut g = game(1, 0);
    run_to(&mut g, 95, cmd(0, 0, 0));
    run_to(&mut g, 106, cmd(50, 0, 0));
    assert_eq!(g.kart.racers[r].burst, 34);
    assert_eq!(g.kart.racers[r].stall, 0);
    assert!(near(g.racer_f(body(&g, r)), UNIT));
    // the angle doesn't change before the start
    let mut g = game(1, 0);
    let a = g.mo(body(&g, r)).angle;
    run_to(&mut g, 100, cmd(50, 640, 0));
    assert_eq!(g.mo(body(&g, r)).angle, a);
}

#[test]
fn speed_steering_and_grip() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    let a = square_dir(&g, s);
    // throttle: +3/8 (mass 100) up to 18
    put(&mut g, r, x, y, a, 10 * UNIT);
    tic(&mut g, cmd(50, 0, 0));
    assert!(near(g.racer_f(body(&g, r)), 10 * UNIT + 3 * UNIT / 8));
    put(&mut g, r, x, y, a, 20 * UNIT);
    tic(&mut g, cmd(50, 0, 0));
    assert!(near(g.racer_f(body(&g, r)), 20 * UNIT - UNIT / 8));
    // brake
    put(&mut g, r, x, y, a, 5 * UNIT);
    tic(&mut g, cmd(-50, 0, 0));
    assert!(near(g.racer_f(body(&g, r)), 4 * UNIT));
    put(&mut g, r, x, y, a, 0);
    tic(&mut g, cmd(-50, 0, 0));
    assert!(near(g.racer_f(body(&g, r)), -UNIT / 4));
    // coasting
    put(&mut g, r, x, y, a, 5 * UNIT);
    tic(&mut g, cmd(0, 0, 0));
    assert!(near(g.racer_f(body(&g, r)), 5 * UNIT - UNIT / 8));
    // steering: 640 * 1024 * 64 per tic at speed
    put(&mut g, r, x, y, a, 12 * UNIT);
    tic(&mut g, cmd(50, 640, 0));
    assert_eq!(g.mo(body(&g, r)).angle, a.wrapping_add(640 * 1024 * 64));
    put(&mut g, r, x, y, a, 12 * UNIT);
    tic(&mut g, cmd(50, -1280, 0));
    assert_eq!(g.mo(body(&g, r)).angle, a.wrapping_sub(640 * 1024 * 64));
    // grip: g divided by 4
    put(&mut g, r, x, y, a, 12 * UNIT);
    g.set_fg(body(&g, r), 12 * UNIT, 4 * UNIT);
    tic(&mut g, cmd(0, 0, 0));
    let (_, gg) = g.racer_fg(body(&g, r));
    assert!(near(gg, UNIT), "g {}", gg);
}

#[test]
fn drift_bursts() {
    for (hold, want) in [(90, 40), (50, 18), (20, 0)] {
        let mut g = game(1, 0);
        let r = p0(&g);
        run_to(&mut g, 105, cmd(0, 0, 0));
        let s = roomy_square(&g);
        let (x, y) = g.kart.course.center_fixed(s);
        put(&mut g, r, x, y, 0, 15 * UNIT);
        for k in 0..hold {
            let id = body(&g, r);
            let (a, f) = (g.mo(id).angle, g.racer_f(id).max(12 * UNIT));
            put(&mut g, r, x, y, a, f);
            tic(&mut g, cmd(50, 640, BT_USE));
            if k == 0 {
                assert_eq!(g.kart.racers[r].drift, 1);
                // drift steer: d * (480 + min(turn*d, 480)) = 960
                assert_eq!(g.mo(id).angle, a.wrapping_add(960 * 1024 * 64));
            }
        }
        assert_eq!(g.kart.racers[r].charge, hold);
        tic(&mut g, cmd(50, 0, 0));
        assert_eq!(g.kart.racers[r].drift, 0);
        assert_eq!(g.kart.racers[r].charge, 0);
        assert_eq!(g.kart.racers[r].burst, if want > 0 { want - 1 } else { 0 }, "hold {}", hold);
    }
    // a drift ends when f drops below 6: no burst
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    put(&mut g, r, x, y, 0, 15 * UNIT);
    for _ in 0..50 {
        tic(&mut g, cmd(50, -640, BT_USE));
        let id = body(&g, r);
        let (a, f) = (g.mo(id).angle, g.racer_f(id).max(12 * UNIT));
        put(&mut g, r, x, y, a, f);
    }
    assert_eq!(g.kart.racers[r].drift, -1);
    let a = g.mo(body(&g, r)).angle;
    put(&mut g, r, x, y, a, 5 * UNIT);
    tic(&mut g, cmd(50, -640, BT_USE));
    assert_eq!((g.kart.racers[r].drift, g.kart.racers[r].charge, g.kart.racers[r].burst), (0, 0, 0));
}

#[test]
fn landing_burst_and_jump() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    put(&mut g, r, x, y, 0, 0);
    let id = body(&g, r);
    let fz = g.mo(id).floorz;
    g.mo_mut(id).z = fz + 300 * UNIT;
    let mut landed = false;
    for _ in 0..60 {
        put_keep_z(&mut g, r, x, y);
        tic(&mut g, cmd(50, 0, 0));
        if g.kart.racers[r].burst > 0 {
            landed = true;
            assert_eq!(g.kart.racers[r].burst, 17);
            break;
        }
    }
    assert!(landed);
    // jump: on the ground at the start of the turn, f >= 10, now > 24 above the floor
    let m = g.mo_mut(id);
    m.z = m.floorz + 25 * UNIT;
    g.set_fg(id, 12 * UNIT, 0);
    g.racer_after_xy(id, r, true);
    assert_eq!(g.mo(id).momz, 4 * UNIT);
}
fn put_keep_z(g: &mut Game, r: usize, x: Fixed, y: Fixed) {
    let id = body(g, r);
    let (z, mz) = (g.mo(id).z, g.mo(id).momz);
    g.place_racer(id, x, y);
    let m = g.mo_mut(id);
    m.z = z;
    m.momz = mz;
    m.momx = 0;
    m.momy = 0;
}

#[test]
fn spinning_floor() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    put(&mut g, r, x, y, 0, 8 * UNIT);
    let id = body(&g, r);
    let sec = g.sector_of(id);
    g.level.sectors[sec].special = 4;
    tic(&mut g, cmd(50, 0, BT_USE));
    let rc = &g.kart.racers[r];
    assert_eq!(rc.spin, 34);
    assert_eq!(g.mo(id).angle, 0x1000_0000);
    for _ in 0..34 {
        put_keep_z(&mut g, r, x, y);
        tic(&mut g, cmd(50, 0, 0));
    }
    assert_eq!(g.kart.racers[r].spin, 0);
    assert_eq!(g.mo(id).angle, 0, "angle restored after the spin");
    // staying on the floor doesn't start another spin; the top speed is halved
    put(&mut g, r, x, y, 0, 8 * UNIT);
    tic(&mut g, cmd(50, 0, 0));
    assert_eq!(g.kart.racers[r].spin, 0);
    assert!(near(g.racer_f(id), 8 * UNIT + 3 * UNIT / 8));
}

#[test]
fn slick() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    put(&mut g, r, x, y, 0, 0);
    g.kart.racers[r].held = Some(Power::Slick);
    tic(&mut g, cmd(0, 0, BT_ATTACK));
    assert_eq!(g.kart.slicks.len(), 1);
    let sl = g.kart.slicks[0].0;
    assert!(near(g.mo(sl).x, x - 40 * UNIT));
    assert!(g.mo(sl).flags & MF_DROPPED != 0);
    // own slick: ignored for 35 tics
    for _ in 0..30 {
        put(&mut g, r, x - 40 * UNIT, y, 0, 0);
        tic(&mut g, cmd(0, 0, 0));
    }
    assert!(g.mobj_alive(sl));
    assert_eq!(g.kart.racers[r].spin, 0);
    for _ in 0..6 {
        put(&mut g, r, x - 40 * UNIT, y, 0, 0);
        tic(&mut g, cmd(0, 0, 0));
    }
    assert!(!g.mobj_alive(sl));
    assert!(g.kart.racers[r].spin > 0);
    // a slick goes away after 1050 tics
    put(&mut g, r, x, y, 0, 0);
    g.kart.racers[r].held = Some(Power::Slick);
    g.kart.racers[r].spin = 0;
    tic(&mut g, cmd(0, 0, 0));
    tic(&mut g, cmd(0, 0, BT_ATTACK));
    let sl = g.kart.slicks.last().unwrap().0;
    put(&mut g, r, x + 100 * UNIT, y, 0, 0);
    for _ in 0..1048 {
        tic(&mut g, cmd(0, 0, 0));
    }
    assert!(g.mobj_alive(sl));
    tic(&mut g, cmd(0, 0, 0));
    assert!(!g.mobj_alive(sl));
}

#[test]
fn plasma_volley_shield_burst() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    put(&mut g, r, x, y, 0, 0);
    g.kart.racers[r].held = Some(Power::Plasma);
    let mut seen = std::collections::BTreeSet::new();
    for k in 0..12 {
        tic(&mut g, cmd(0, 0, if k == 0 { BT_ATTACK } else { 0 }));
        for (i, th) in g.thinkers.iter().enumerate() {
            if let Some(Thinker::Mobj(m)) = th {
                if m.typ == MT_PLASMA {
                    seen.insert(i);
                }
            }
        }
    }
    assert_eq!(seen.len(), 3, "a volley is 3 shots");
    // shield: no spin from damage
    g.kart.racers[r].held = Some(Power::Shield);
    tic(&mut g, cmd(0, 0, BT_ATTACK));
    assert_eq!(g.kart.racers[r].shield, 174);
    let id = body(&g, r);
    g.damage_mobj(id, None, None, 10);
    assert_eq!(g.kart.racers[r].spin, 0);
    assert_eq!(g.mo(id).health, 100, "racers can't be hurt");
    g.kart.racers[r].shield = 0;
    g.damage_mobj(id, None, None, 10);
    assert_eq!(g.kart.racers[r].spin, 35);
    assert_eq!(g.mo(id).health, 100);
    // burst 52 (max of old and new)
    g.kart.racers[r].spin = 0;
    g.kart.racers[r].burst = 3;
    g.kart.racers[r].held = Some(Power::Burst);
    tic(&mut g, cmd(0, 0, 0));
    tic(&mut g, cmd(0, 0, BT_ATTACK));
    assert_eq!(g.kart.racers[r].burst, 51);
    // fire only on a new press
    g.kart.racers[r].held = Some(Power::Burst);
    tic(&mut g, cmd(0, 0, BT_ATTACK));
    assert!(g.kart.racers[r].held.is_some());
}

#[test]
fn seeker() {
    let mut g = game(1, 1);
    let r = p0(&g);
    let rv = 1;
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    put(&mut g, r, x, y, 0, 0);
    put(&mut g, rv, x + 80 * UNIT, y + 24 * UNIT, 0, 0);
    g.kart.positions = vec![rv, r];
    g.kart.racers[rv].position = 1;
    g.kart.racers[r].position = 2;
    g.kart.racers[r].held = Some(Power::Seeker);
    g.players[0].cmd = cmd(0, 0, BT_ATTACK);
    g.player_think(0);
    let (sk, tg) = *g.kart.seekers.last().unwrap();
    assert_eq!(tg, Some(rv));
    assert_eq!(g.mo(sk).reactiontime, 175);
    assert_eq!(g.mo(sk).z, g.mo(body(&g, r)).z + 24 * UNIT);
    // its turn: reaction time -1, angle toward the target by at most 0x04000000, speed 24
    g.seeker_turn(sk);
    assert_eq!(g.mo(sk).reactiontime, 174);
    assert_eq!(g.mo(sk).angle, 0x0400_0000);
    let sp = ((g.mo(sk).momx as f64).hypot(g.mo(sk).momy as f64) / 65536.0).round();
    assert_eq!(sp, 24.0);
    // let it fly: the rival spins
    let mut spun = false;
    for _ in 0..100 {
        let a = g.mo(body(&g, rv)).angle;
        put(&mut g, rv, x + 80 * UNIT, y + 24 * UNIT, a, 0);
        tic(&mut g, cmd(0, 0, 0));
        if g.kart.racers[rv].spin > 0 {
            spun = true;
            break;
        }
    }
    assert!(spun);
}

#[test]
fn bump_masses() {
    let mut g = game(1, 2);
    let a = body(&g, 0); // player, mass 100
    let b = body(&g, 2); // demon, mass 400
    g.mo_mut(a).momx = 10 * UNIT;
    g.mo_mut(a).momy = 0;
    g.mo_mut(b).momx = 0;
    g.mo_mut(b).momy = 0;
    g.bump(a, b);
    assert_eq!(g.mo(b).momx, 2 * UNIT);
    assert_eq!(g.mo(a).momx, 8 * UNIT);
    g.kart.racers[0].shield = 1;
    g.mo_mut(a).momx = 10 * UNIT;
    g.mo_mut(b).momx = 0;
    g.bump(a, b);
    assert_eq!(g.mo(b).momx, (10i64 * 65536 * 2000 / 2400) as i32);
}

#[test]
fn power_pack() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let pack = g.kart.packs.first().copied().or_else(|| {
        g.thinkers.iter().enumerate().find_map(|(i, t)| match t {
            Some(Thinker::Mobj(m)) if m.typ == g.kart.pack_type => Some(i),
            _ => None,
        })
    });
    let pack = pack.expect("a pack on MAP01");
    let id = body(&g, r);
    let (px, py) = (g.mo(pack).x, g.mo(pack).y);
    put(&mut g, r, px, py, 0, 0);
    let rnd_index = g.rng.prndindex;
    g.touch_special_thing(pack, id);
    let rc = &g.kart.racers[r];
    assert!(rc.held.is_some());
    assert_eq!(rc.roll, 35);
    assert_eq!(g.players[0].bonuscount, 6);
    assert_eq!(g.rng.prndindex, (rnd_index + 1) & 0xff, "one draw");
    // one racer: G = 0; draw by the column
    let rnd = crate::tables::RNDTABLE[(rnd_index + 1) & 0xff];
    let mut sum = 0;
    let mut want = None;
    for (i, row) in POWER_TABLE.iter().enumerate() {
        sum += row[0];
        if sum > rnd as i32 {
            want = Some(POWERS[i]);
            break;
        }
    }
    assert_eq!(rc.held, want);
    let m = g.mo(pack);
    assert!(m.flags & MF_SPECIAL == 0 && m.resting && m.reactiontime == 350);
    // refused while holding
    g.mo_mut(pack).flags |= MF_SPECIAL;
    let before = g.rng.prndindex;
    g.touch_special_thing(pack, id);
    assert_eq!(g.rng.prndindex, before);
    g.mo_mut(pack).flags &= !MF_SPECIAL;
    // comes back after 350 tics
    let (px, py) = (g.mo(pack).x, g.mo(pack).y);
    put(&mut g, r, px + 200 * UNIT, py, 0, 0);
    for _ in 0..349 {
        g.mobj_thinker(pack);
    }
    assert!(g.mo(pack).flags & MF_SPECIAL == 0);
    g.mobj_thinker(pack);
    assert!(g.mo(pack).flags & MF_SPECIAL != 0);
}

#[test]
fn laps_finish_race_over() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let goal = (0..g.kart.course.goal.len()).find(|&i| g.kart.course.goal[i]).unwrap();
    let (gx, gy) = g.kart.course.center_fixed(goal);
    let laps = g.kart.laps;
    for lap in 1..=laps {
        put(&mut g, r, gx, gy, 0, 7 * UNIT);
        tic(&mut g, cmd(0, 0, 0));
        let rc = &g.kart.racers[r];
        assert_eq!(rc.laps, lap);
        let id = body(&g, r);
        if lap < laps {
            assert!(!rc.finished);
            assert_eq!(g.mo(id).angle, g.kart.course.grid_angle, "warped facing the grid angle");
            let (f, gg) = g.racer_fg(id);
            assert!((f - 7 * UNIT + UNIT / 8).abs() < 64, "keeps f: {}", f);
            assert!(gg.abs() < 64);
            assert_eq!(rc.last_square, g.kart.course.start);
        } else {
            assert!(rc.finished);
            assert!(g.mo(id).flags & (MF_SOLID | MF_SHOOTABLE | MF_PICKUP) == 0);
        }
    }
    // every player finished: race over, level exits 140 tics later
    assert!(g.kart.race_over.is_some());
    let t0 = g.leveltime;
    while !g.exit_level {
        tic(&mut g, cmd(0, 0, 0));
        assert!(g.leveltime - t0 <= 141);
    }
    assert_eq!(g.leveltime - t0, 140);
}

#[test]
fn race_over_timeout_and_positions() {
    let mut g = game(1, 1);
    let r = p0(&g);
    let rv = 1;
    run_to(&mut g, 105, cmd(0, 0, 0));
    let goal = (0..g.kart.course.goal.len()).find(|&i| g.kart.course.goal[i]).unwrap();
    let (gx, gy) = g.kart.course.center_fixed(goal);
    for _ in 0..g.kart.laps {
        put(&mut g, rv, gx, gy, 0, 0);
        tic(&mut g, cmd(0, 0, 0));
    }
    assert!(g.kart.racers[rv].finished);
    assert_eq!(g.kart.racers[rv].position, 1);
    assert_eq!(g.kart.racers[r].position, 2);
    let t0 = g.kart.first_finish.unwrap();
    while g.kart.race_over.is_none() {
        tic(&mut g, cmd(0, 0, 0));
    }
    assert_eq!(g.kart.race_over.unwrap() - t0, 1050);
    assert!(g.qualified(), "2nd of 2 qualifies");
}

#[test]
fn rescues_and_wrong_way() {
    // wrong way
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    let back = square_dir(&g, s).wrapping_add(ANG180);
    let mut rescued_at = None;
    for k in 0..200 {
        put(&mut g, r, x, y, back, 5 * UNIT);
        tic(&mut g, cmd(50, 0, 0));
        if g.kart.racers[r].wrongway == 0 && k > 0 {
            rescued_at = Some(k);
            break;
        }
    }
    assert_eq!(rescued_at, Some(174));
    let id = body(&g, r);
    let ls = g.kart.racers[r].last_square;
    assert_eq!((g.mo(id).x, g.mo(id).y), g.kart.course.center_fixed(ls));
    assert_eq!((g.mo(id).momx, g.mo(id).momy), (0, 0));
    assert_eq!(g.mo(id).angle, square_dir(&g, ls));
    // use held with f below 1: 35 tics
    let mut n = 0;
    put(&mut g, r, x + 8 * UNIT, y, 0, 0);
    loop {
        n += 1;
        tic(&mut g, cmd(0, 0, BT_USE));
        let m = g.mo(id);
        if (m.x, m.y) == (x, y) {
            break;
        }
        assert!(n < 40);
    }
    assert_eq!(n, 35);
    // a rival with f below 1 for 105 tics
    let mut g = game(1, 1);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    let mut n = 0;
    loop {
        n += 1;
        put(&mut g, 1, x + 8 * UNIT, y, 0, 0);
        tic(&mut g, cmd(0, 0, 0));
        if (g.mo(body(&g, 1)).x, g.mo(body(&g, 1)).y) == (x, y) {
            break;
        }
        assert!(n < 120);
    }
    assert_eq!(n, 105);
}

#[test]
fn warp_power() {
    let mut g = game(1, 0);
    let r = p0(&g);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    let a = square_dir(&g, s);
    put(&mut g, r, x, y, a, 10 * UNIT);
    tic(&mut g, cmd(0, 0, 0));
    put(&mut g, r, x, y, a, 10 * UNIT);
    let d0 = g.kart.course.dist[s];
    g.kart.racers[r].held = Some(Power::Warp);
    tic(&mut g, cmd(0, 0, BT_ATTACK));
    let ls = g.kart.racers[r].last_square;
    let d1 = g.kart.course.dist[ls];
    assert!(d0 - d1 >= 1024 || g.kart.course.goal[g.kart.course.next[ls] as usize], "{} -> {}", d0, d1);
    let id = body(&g, r);
    let (f, gg) = g.racer_fg(id);
    assert!(f > 9 * UNIT && gg.abs() < 64);
}

#[test]
fn rivals_top_speed_rubber_band() {
    let mut g = game(1, 1);
    g.gameskill = 2;
    g.kart.racers[0].progress = 5000;
    for (p, want) in [(5000, 16), (6100, 15), (7100, 14), (3900, 17), (2900, 18)] {
        g.kart.racers[1].progress = p;
        assert_eq!(g.top_speed(1), want * UNIT, "progress {}", p);
    }
    g.fastparm = true;
    g.kart.racers[1].progress = 5000;
    assert_eq!(g.top_speed(1), 18 * UNIT);
}

#[test]
fn doom1_level_and_nomonsters() {
    let mut g = game_on("freedoom1.wad", 1, 1, 0);
    assert_eq!(g.kart.racers.len(), 1);
    assert!(g.kart.course.d >= 256);
    run_to(&mut g, 200, cmd(50, 0, 0));
}

#[test]
fn teleport_keeps_f() {
    let mut g = game(1, 1);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let line = (0..g.level.lines.len()).find(|&l| matches!(g.level.lines[l].special, 39 | 97)).unwrap();
    for r in [0usize, 1] {
        let id = body(&g, r);
        let (x0, y0) = (g.mo(id).x, g.mo(id).y);
        g.set_fg(id, 12 * UNIT, 3 * UNIT);
        g.cross_special_line(line, 0, id);
        let m = g.mo(id);
        assert!((m.x, m.y) != (x0, y0), "teleported");
        assert_eq!(m.reactiontime == 18, false);
        let (f, gg) = g.racer_fg(id);
        assert!(near(f, 12 * UNIT) && near(gg, 0), "f {} g {}", f, gg);
        // move it away so the next one isn't stomped onto it
        let (px, py) = (g.mo(id).x, g.mo(id).y);
        let s = roomy_square(&g);
        let (x, y) = g.kart.course.center_fixed(s);
        put(&mut g, r, x + 32 * UNIT * r as i32, y, 0, 0);
        let _ = (px, py);
    }
    // racers never use 125/126
    let id = body(&g, 1);
    let (x0, y0) = (g.mo(id).x, g.mo(id).y);
    g.level.lines[line].special = 126;
    g.cross_special_line(line, 0, id);
    assert_eq!((g.mo(id).x, g.mo(id).y), (x0, y0));
}

#[test]
fn rival_command_rules() {
    let mut g = game(1, 1);
    run_to(&mut g, 105, cmd(0, 0, 0));
    let s = roomy_square(&g);
    let (x, y) = g.kart.course.center_fixed(s);
    let a = square_dir(&g, s);
    // facing away at speed: brake
    put(&mut g, 1, x, y, a.wrapping_add(ANG180), 13 * UNIT);
    g.kart.racers[1].last_square = s;
    let c = g.rival_command(1);
    assert_eq!(c.forwardmove, -50);
    assert!(c.angleturn.abs() == 640);
    assert!(c.buttons & BT_USE != 0, "25 degrees off at 12: drift");
    // straight: throttle, no use
    put(&mut g, 1, x, y, a, 12 * UNIT);
    g.kart.racers[1].rival_use = false;
    let c = g.rival_command(1);
    assert_eq!(c.forwardmove, 50);
    // stuck: after 35 slow tics, 24 tics of backing up
    g.kart.racers[1].stuck_count = 0;
    put(&mut g, 1, x, y, a, 0);
    for _ in 0..35 {
        g.rival_command(1);
    }
    assert_eq!(g.kart.racers[1].backup, 24);
    let c = g.rival_command(1);
    assert_eq!(c.forwardmove, -50);
    assert_eq!(c.angleturn.abs(), 640);
    // seeker and warp are fired at once, after the roll
    g.kart.racers[1].held = Some(Power::Warp);
    g.kart.racers[1].roll = 3;
    g.kart.racers[1].backup = 0;
    assert_eq!(g.rival_command(1).buttons & BT_ATTACK, 0);
    g.kart.racers[1].roll = 0;
    assert_ne!(g.rival_command(1).buttons & BT_ATTACK, 0);
}

#[test]
fn rivals_option_count_and_types() {
    for n in [0usize, 3, 7] {
        let g = game(1, n);
        assert_eq!(g.kart.racers.len(), n + 1);
    }
    let g = game(1, 7);
    let spectre = body(&g, 5);
    assert!(g.mo(spectre).flags & MF_SHADOW != 0);
    for r in 1..8 {
        let m = g.mo(body(&g, r));
        assert!(m.flags & (MF_SOLID | MF_SHOOTABLE | MF_PICKUP | MF_DROPOFF) == MF_SOLID | MF_SHOOTABLE | MF_PICKUP | MF_DROPOFF);
        assert!(m.flags & MF_COUNTKILL == 0);
        assert_eq!(m.state, g.mobjinfo[m.typ].spawnstate);
    }
    assert_eq!(g.mo(body(&g, 0)).state, S_PLAY);
}
