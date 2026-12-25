//! The checks of §9 of VARIANT.md on small maps made here. They need a game file: DOOM_IWAD or ~/spec/iwads/freedoom1.wad.
use doom::game::{flow::Setup, wad::Wad, *};

/// A row of rooms between y 0 and 512: borders in x, and for each room floor, ceiling and special.
/// `specials`: line specials of the borders between rooms. `things`: x, y, angle, number.
fn map(borders: &[i16], rooms: &[(i16, i16, i16)], specials: &[i16], things: &[[i16; 4]]) -> Vec<u8> {
    fn w(v: &mut Vec<u8>, x: &[i32]) {
        x.iter().for_each(|&x| v.extend((x as i16).to_le_bytes()));
    }
    fn name(v: &mut Vec<u8>, n: &str) {
        let mut b = n.as_bytes().to_vec();
        b.resize(8, 0);
        v.extend(b);
    }
    let h = 512;
    let mut l: Vec<(&str, Vec<u8>)> = ["E1M1", "THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES", "SEGS", "SSECTORS", "NODES", "SECTORS", "REJECT", "BLOCKMAP"]
        .iter()
        .map(|n| (*n, vec![]))
        .collect();
    for t in things {
        w(&mut l[1].1, &[t[0] as i32, t[1] as i32, t[2] as i32, t[3] as i32, 7]);
    }
    let n = rooms.len();
    let side = |l: &mut Vec<(&str, Vec<u8>)>, s: usize, two: bool| -> i32 {
        let i = l[3].1.len() as i32 / 30;
        let mut v = vec![];
        w(&mut v, &[0, 0]);
        let t = if two { ["STARTAN3", "STARTAN3", "-"] } else { ["-", "-", "STARTAN3"] };
        t.iter().for_each(|t| name(&mut v, t));
        w(&mut v, &[s as i32]);
        l[3].1.extend(v);
        i
    };
    for (i, &x) in borders.iter().enumerate() {
        w(&mut l[4].1, &[x as i32, 0]);
        w(&mut l[4].1, &[x as i32, h]);
        let _ = i;
    }
    let (lo, hi) = (|i: usize| 2 * i as i32, |i: usize| 2 * i as i32 + 1);
    // lines 0..=n: borders going north (the last one south), then for each room top and bottom
    for i in 0..=n {
        if i == 0 {
            let s = side(&mut l, 0, false);
            w(&mut l[2].1, &[lo(0), hi(0), 1, 0, 0, s, -1]);
        } else if i == n {
            let s = side(&mut l, n - 1, false);
            w(&mut l[2].1, &[hi(n), lo(n), 1, 0, 0, s, -1]);
        } else {
            let (a, b) = (side(&mut l, i, true), side(&mut l, i - 1, true));
            w(&mut l[2].1, &[lo(i), hi(i), 4, specials[i - 1] as i32, 0, a, b]);
        }
    }
    for i in 0..n {
        let s = side(&mut l, i, false);
        w(&mut l[2].1, &[hi(i), hi(i + 1), 1, 0, 0, s, -1]);
        let s = side(&mut l, i, false);
        w(&mut l[2].1, &[lo(i + 1), lo(i), 1, 0, 0, s, -1]);
    }
    for i in 0..n {
        let first = l[5].1.len() as i32 / 12;
        w(&mut l[5].1, &[lo(i), hi(i), 0x4000, i as i32, 0, 0]);
        w(&mut l[5].1, &[hi(i), hi(i + 1), 0, (n + 1 + 2 * i) as i32, 0, 0]);
        w(&mut l[5].1, &[hi(i + 1), lo(i + 1), 0xC000, i as i32 + 1, if i + 1 == n { 0 } else { 1 }, 0]);
        w(&mut l[5].1, &[lo(i + 1), lo(i), 0x8000, (n + 2 + 2 * i) as i32, 0, 0]);
        w(&mut l[6].1, &[4, first]);
        let r = rooms[i];
        w(&mut l[8].1, &[r.0 as i32, r.1 as i32]);
        name(&mut l[8].1, "FLOOR4_8");
        name(&mut l[8].1, "CEIL3_5");
        w(&mut l[8].1, &[200, r.2 as i32, 0]);
    }
    for k in 0..n - 1 {
        let x = borders[k + 1] as i32;
        let b = [h, 0, borders[0] as i32, *borders.last().unwrap() as i32];
        w(&mut l[7].1, &[x, 0, 0, h]);
        w(&mut l[7].1, &b);
        w(&mut l[7].1, &b);
        w(&mut l[7].1, &[(k as i32 + 1) | 0x8000, if k == 0 { 0x8000 } else { k as i32 - 1 }]);
    }
    l[9].1 = vec![0; (n * n).div_ceil(8)];
    let cols = (borders.last().unwrap() - borders[0]) as i32 / 128 + 1;
    let rows = h / 128 + 1;
    let lines = l[2].1.len() as i32 / 14;
    w(&mut l[10].1, &[borders[0] as i32 - 8, -8, cols, rows]);
    (0..cols * rows).for_each(|_| w(&mut l[10].1, &[4 + cols * rows]));
    w(&mut l[10].1, &[0]);
    (0..lines).for_each(|i| w(&mut l[10].1, &[i]));
    w(&mut l[10].1, &[-1]);
    let mut out = b"PWAD".to_vec();
    out.extend((l.len() as i32).to_le_bytes());
    let total: usize = l.iter().map(|x| x.1.len()).sum();
    out.extend((12 + total as i32).to_le_bytes());
    let mut dir = vec![];
    for (n, d) in &l {
        dir.extend((out.len() as i32).to_le_bytes());
        dir.extend((d.len() as i32).to_le_bytes());
        name(&mut dir, n);
        out.extend(d);
    }
    out.extend(dir);
    out
}

fn game(pwad: Vec<u8>) -> Option<Game> {
    let f = std::env::var("DOOM_IWAD").unwrap_or_else(|_| format!("{}/spec/iwads/freedoom1.wad", std::env::var("HOME").unwrap_or_default()));
    let d = std::fs::read(f).ok()?;
    let mut w = Wad::default();
    w.add("freedoom1.wad", d).unwrap();
    let mut s = Setup::default();
    s.opt.nodraw = true;
    let mut g = Game::new(w, vec![("test.wad".into(), pwad)], &s);
    g.init_new(2, 1, 1);
    g.tic();
    Some(g)
}
fn run(g: &mut Game, tics: i32, buttons: u8) {
    for _ in 0..tics {
        g.local_cmds[0] = Cmd { buttons, ..Default::default() };
        g.tic();
    }
}
fn find(g: &Game, ty: usize) -> usize {
    g.mo.iter().position(|m| m.ty == ty && !m.removed).unwrap()
}
fn fill(g: &mut Game, color: u8) {
    let p = &mut g.paint;
    for i in 0..p.sq.len() {
        if p.inside[i] {
            p.sq[i] = color;
        }
    }
    p.n_yours = if color == 1 { p.n_inside } else { 0 };
    p.n_theirs = if color == 2 { p.n_inside } else { 0 };
}
const ROOM: (i16, i16, i16) = (0, 128, 0);
const START: [i16; 4] = [256, 256, 0, 1];

#[test]
fn squares_and_shots() {
    let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START])) else { return };
    assert_eq!(g.paint.n_inside, 64 * 32);
    assert_eq!(g.paint.share(), 0);
    run(&mut g, 25, 0);
    run(&mut g, 10, BT_ATTACK);
    // 4 drips in the open, and 198 paint left of 200 (and perhaps 1 back)
    assert!(g.paint.n_yours > 8, "{}", g.paint.n_yours);
    assert!((198..=199).contains(&g.players[0].ammo[0]), "{}", g.players[0].ammo[0]);
    for (d, c) in [(64, 1), (128, 1), (192, 1), (256, 1), (340, 0)] {
        assert_eq!(g.paint.at((256 + d) * FU, 256 * FU), c, "at {d}");
    }
    assert_eq!(g.paint.at(1010 * FU, 256 * FU), 1, "where it hit");
}

#[test]
fn walls_stop_paint() {
    let shut = (0, 0, 0);
    let Some(mut g) = game(map(&[0, 512, 520, 1024], &[ROOM, shut, ROOM], &[0, 0], &[START])) else { return };
    g.splat(500 * FU, 256 * FU, 64, false, 0);
    assert_eq!(g.paint.at(490 * FU, 256 * FU), 1);
    assert_eq!(g.paint.at(530 * FU, 256 * FU), 0, "through a closed door");
    let pts = g.players[0].points + g.players[0].storm * 40;
    assert_eq!(pts, g.paint.n_yours);
    g.sectors[1].ceil = 100 * FU;
    g.splat(500 * FU, 256 * FU, 64, false, 0);
    assert_eq!(g.paint.at(530 * FU, 256 * FU), 1, "through an open door");
}

#[test]
fn surrender_and_end() {
    for hold in [false, true] {
        let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START, [700, 256, 180, 3005]])) else { return };
        let m = find(&g, mt::CACODEMON);
        g.mo[m].z = 60 * FU;
        let p = g.players[0].mo;
        g.damage_mobj(m, p, p, 1000);
        let o = &g.mo[m];
        assert_eq!((o.health, o.tics, o.target), (0, -1, NONE));
        assert_ne!(o.flags & MF_SURRENDERED, 0);
        assert_eq!(o.flags & (MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_CORPSE), 0);
        assert_eq!(g.players[0].kills, 1);
        assert_eq!(g.paint.at(700 * FU, 256 * FU), 1);
        g.damage_mobj(m, p, p, 1000);
        assert_eq!(g.players[0].kills, 1);
        run(&mut g, 1, 0);
        assert_eq!(g.paint.countdown, 1050);
        let mut n = 0;
        while g.phase == Phase::Level {
            run(&mut g, 1, if hold { BT_USE } else { 0 });
            n += 1;
        }
        assert_eq!(g.mo[m].z, 0, "it falls");
        assert_eq!(n, if hold { 36 } else { 1051 });
    }
}

#[test]
fn diving_fills_the_tank() {
    let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START])) else { return };
    for extra in 0..16 {
        fill(&mut g, 1);
        run(&mut g, extra, 0);
        g.players[0].ammo[0] = 0;
        g.players[0].health = 50;
        let mut n = 0;
        while g.players[0].ammo[0] < 200 {
            run(&mut g, 1, BT_DIVE);
            n += 1;
        }
        assert!((97..=98).contains(&n), "{n}");
        assert!((62..=63).contains(&g.players[0].health), "{}", g.players[0].health);
    }
    // a command with the special bit doesn't dive, and neither does a player on bare ground
    run(&mut g, 1, BT_DIVE | BT_SPECIAL);
    assert!(!g.players[0].diving);
    fill(&mut g, 0);
    run(&mut g, 1, BT_DIVE);
    assert!(!g.players[0].diving);
}

#[test]
fn west_over_an_exit() {
    for start in 0..40 {
        let Some(mut g) = game(map(&[0, 64, 1024], &[ROOM, ROOM], &[52], &[[800 + start, 256, 180, 1]])) else { return };
        fill(&mut g, 1);
        let mut n = 0;
        while g.phase == Phase::Level {
            g.local_cmds[0] = Cmd { forward: 50, buttons: BT_DIVE, ..Default::default() };
            g.tic();
            n += 1;
            assert!(n < 200, "ran over the exit from {}", 800 + start);
        }
    }
}

#[test]
fn hidden_while_diving() {
    // an imp in plain sight, with its target set
    for (dist, hidden) in [(300, true), (100, false)] {
        let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START, [256 + dist, 256, 180, 3001]])) else { return };
        fill(&mut g, 1);
        let i = find(&g, mt::IMP);
        g.players[0].cheats = CF_GODMODE;
        g.mo[i].target = g.players[0].mo;
        let s = g.info[mt::IMP].see as usize;
        g.set_state(i, s);
        let mut shots = 0;
        for _ in 0..200 {
            run(&mut g, 1, BT_DIVE);
            // keep it where it is
            g.unset_thing_position(i);
            g.mo[i].x = (256 + dist as i32) * FU;
            g.mo[i].y = 256 * FU;
            g.set_thing_position(i);
            shots += (g.mo[i].state == g.info[mt::IMP].missile as usize) as i32;
        }
        assert_eq!(shots == 0, hidden, "at {dist}");
    }
}

#[test]
fn covered() {
    let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START, [900, 400, 180, 3003]])) else { return };
    let p = g.players[0].mo;
    let i = find(&g, mt::BARON);
    g.unset_thing_position(p);
    g.mo[p].x = 600 * FU;
    g.set_thing_position(p);
    g.splat(600 * FU, 100 * FU, 48, false, 0);
    g.players[0].ammo[0] = 3;
    g.players[0].storm = 55;
    let yours = g.paint.n_yours;
    g.damage_mobj(p, i, i, 500);
    let q = &g.players[0];
    assert_eq!((q.health, q.ammo[0], q.storm, q.covered, q.protect), (100, 200, 55, 1, 105));
    assert_eq!((g.mo[p].x, g.mo[p].y, g.mo[p].health, g.mo[p].reactiontime), (256 * FU, 256 * FU, 100, 18));
    assert_eq!(g.paint.at(600 * FU, 256 * FU), 2);
    assert_eq!(g.paint.at(256 * FU, 256 * FU), 1);
    assert!(g.paint.n_yours > yours);
    g.damage_mobj(p, i, i, 50);
    assert_eq!(g.players[0].health, 100, "protected");
    run(&mut g, 105, 0);
    assert_eq!(g.players[0].protect, 0);
}

#[test]
fn giving_up() {
    let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START])) else { return };
    fill(&mut g, 2);
    let n = g.ev.level_started;
    run(&mut g, 70, BT_DIVE | BT_USE);
    assert_eq!(g.players[0].life, Life::Reborn);
    assert_eq!(g.ev.level_started, n);
    run(&mut g, 1, 0);
    assert_eq!(g.ev.level_started, n + 1);
    assert_eq!((g.leveltime, g.paint.n_theirs), (1, 0));
}

#[test]
fn ground_changes_speed() {
    let mut d = vec![];
    for c in 0..3 {
        let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START])) else { return };
        fill(&mut g, c);
        g.local_cmds[0] = Cmd { forward: 25, ..Default::default() };
        g.tic();
        d.push(g.mo[g.players[0].mo].x - 256 * FU);
    }
    assert!((d[1] - d[0] * 5 / 4).abs() < 4 && (d[2] - d[0] / 2).abs() < 4, "{d:?}");
}

#[test]
fn saved_games_keep_the_paint() {
    let Some(mut g) = game(map(&[0, 1024], &[ROOM], &[], &[START, [700, 256, 180, 3001], [800, 100, 180, 3001]])) else { return };
    g.save.dir = std::env::temp_dir().join(format!("doom-rs-test-{}", std::process::id()));
    let m = find(&g, mt::IMP);
    let p = g.players[0].mo;
    run(&mut g, 30, 0);
    g.damage_mobj(m, p, p, 100);
    run(&mut g, 60, BT_ATTACK);
    run(&mut g, 1, 130 + 8);
    g.save.desc = "x".into();
    let (a, b, st) = (g.paint.sq.clone(), g.players[0].points, g.players[0].storm);
    run(&mut g, 1, 0);
    run(&mut g, 200, BT_ATTACK);
    g.save.load_slot = 2;
    g.pending = Pending::LoadGame;
    g.carry_out();
    assert_eq!(g.paint.sq, a);
    assert_eq!((g.players[0].points, g.players[0].storm), (b, st));
    assert_eq!(g.mo.iter().filter(|m| m.flags & MF_SURRENDERED != 0).count(), 1);
    assert_eq!(g.monsters_left(), 1);
    run(&mut g, 20, BT_ATTACK);
    let _ = std::fs::remove_dir_all(&g.save.dir);
}

/// A level won at an exit or by surrender, the pages between, and what is carried into the next level; then the same as a recording.
#[test]
fn into_the_next_level() {
    for surrender in [false, true] {
        let wad = map(&[0, 64, 1024], &[ROOM, ROOM], &[52], &[[700, 256, 180, 1], [900, 100, 180, 3005]]);
        let Some(mut g) = game(wad.clone()) else { return };
        // the recording starts with the level
        g.new_game_later(2, 1, 1);
        g.start_recording(1 << 20);
        let mut lines = vec![];
        let mut before = None;
        let (mut pages, mut second) = (0, 0);
        let mut t = 0;
        while second < 400 {
            assert!(t < 9000);
            let mut c = Cmd::default();
            if g.map == 1 && g.phase == Phase::Level {
                // paint the floor and the way, then the cacodemon; then leave
                let m = find(&g, mt::CACODEMON);
                let p = g.players[0].mo;
                let (p, o) = (&g.mo[p], &g.mo[m]);
                if !surrender {
                    c.forward = if t > 100 { 50 } else { 0 };
                    c.buttons = if t < 60 { BT_ATTACK } else { BT_DIVE };
                } else if o.health > 0 {
                    let want = math::angle_to(p.x, p.y, o.x, o.y);
                    c.turn = ((want.wrapping_sub(p.angle) as i32) >> 16) as i16 / 256 * 256;
                    c.buttons = BT_ATTACK;
                } else {
                    c.buttons = BT_USE;
                }
            } else if g.phase != Phase::Level {
                pages += 1;
                c.buttons = if t % 2 == 0 { BT_USE } else { 0 };
            } else {
                second += 1;
                c = Cmd { forward: 25, turn: 512, buttons: BT_ATTACK, ..Default::default() };
            }
            g.local_cmds[0] = c;
            let (m, ph) = (g.map, g.phase);
            let p = &g.players[0];
            let now = (p.ammo[0], p.storm, p.points, p.covered, p.health);
            g.tic();
            t += 1;
            if g.phase == Phase::Level {
                lines.push(g.state_line(false).0);
            }
            if ph == Phase::Level && g.phase != Phase::Level {
                before = Some(now);
            }
            if g.phase == Phase::Level && (g.map != m || ph != Phase::Level) && g.map == 2 {
                let (p, b) = (&g.players[0], before.unwrap());
                assert!(g.paint.countdown == -1 && !p.diving && p.usehold == 0 && p.protect == 0);
                assert!(b.0 <= p.ammo[0] && p.ammo[0] <= b.0 + 1, "{} {}", b.0, p.ammo[0]);
                assert_eq!((b.1, b.2, b.3), (p.storm, p.points, p.covered));
                assert!(g.paint.n_yours == 0 && g.paint.n_theirs == 0 && g.paint.n_inside > 2000);
            }
        }
        assert!(pages > 10);
        g.demo.buf.push(0x80);
        let rec = g.demo.buf.clone();
        if let Ok(d) = std::env::var("KEEP") {
            let n = format!("{d}/next{}", surrender as u8);
            std::fs::write(n.clone() + ".wad", &wad).unwrap();
            std::fs::write(n.clone() + ".lmp", &rec).unwrap();
            std::fs::write(n + ".h", lines.join("\n") + "\n").unwrap();
        }
    }
}
