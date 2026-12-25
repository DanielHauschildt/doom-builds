//! A simple player that makes recordings for testing. It only looks at the state of the game and gives commands.
//! bot <iwad> <skill 0-4> <episode> <map> <tics> <seed> <out.lmp> [options: giveup, peace, melee, exit, hash=<file>, fast, respawn]
use doom::game::{flow::Setup, map::i16le, wad::Wad, *};
use std::collections::{BTreeMap, VecDeque};

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 20) % n as u64) as u32
    }
}

const C: i32 = 32;
struct Grid {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
}

fn side(l: &Line, x: i64, y: i64) -> i64 {
    ((x - (l.x1 >> 16) as i64) * (l.dy >> 16) as i64 - (y - (l.y1 >> 16) as i64) * (l.dx >> 16) as i64).signum()
}

/// Lines crossed by a way in whole units.
fn crossed<'a>(g: &'a Game, a: (i32, i32), b: (i32, i32)) -> impl Iterator<Item = usize> + 'a {
    let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
    g.lines.iter().enumerate().filter_map(move |(i, l)| {
        if l.bbox[RIGHT] >> 16 < x0 || l.bbox[LEFT] >> 16 > x1 || l.bbox[TOP] >> 16 < y0 || l.bbox[BOTTOM] >> 16 > y1 {
            return None;
        }
        let (dx, dy) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
        let s = |x: i32, y: i32| (((x >> 16) as i64 - a.0 as i64) * dy - ((y >> 16) as i64 - a.1 as i64) * dx).signum();
        (side(l, a.0 as i64, a.1 as i64) != side(l, b.0 as i64, b.1 as i64) && s(l.x1, l.y1) != s(l.x2, l.y2)).then_some(i)
    })
}

fn sees(g: &Game, a: (i32, i32), za: i32, b: (i32, i32), zb: i32) -> bool {
    !crossed(g, a, b).any(|l| {
        let l = &g.lines[l];
        if l.back == NONE {
            return true;
        }
        let (f, k) = (&g.sectors[l.front], &g.sectors[l.back]);
        let (lo, hi) = (f.floor.max(k.floor), f.ceil.min(k.ceil));
        hi <= lo || za.max(zb) < lo || za.min(zb) > hi
    })
}

fn passable(g: &Game, a: (i32, i32), b: (i32, i32), keys: &[bool; 6]) -> bool {
    !crossed(g, a, b).any(|i| {
        let l = &g.lines[i];
        if l.back == NONE || l.flags & ML_BLOCKING != 0 {
            return true;
        }
        let s = side(l, a.0 as i64, a.1 as i64) > 0;
        let (f, k) = if s { (&g.sectors[l.front], &g.sectors[l.back]) } else { (&g.sectors[l.back], &g.sectors[l.front]) };
        if s && matches!(l.special, 1 | 31 | 117 | 118) {
            return false;
        }
        if s && matches!(l.special, 26 | 27 | 28 | 32 | 33 | 34) {
            let c = match l.special { 26 | 32 => 0, 27 | 34 => 1, _ => 2 };
            return !(keys[c] || keys[c + 3]);
        }
        // a lift that can be called
        if k.floor - f.floor > 24 * FU && k.mover != NONE {
            return false;
        }
        if s && matches!(l.special, 62 | 123 | 21 | 122) {
            return false;
        }
        k.floor - f.floor > 24 * FU || f.ceil.min(k.ceil) - f.floor.max(k.floor) < 56 * FU
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a[i].parse::<i32>().unwrap();
    let has = |s: &str| a[8..].iter().any(|x| x == s);
    let mut w = Wad::default();
    w.add(&a[1], std::fs::read(&a[1]).unwrap()).unwrap();
    let mut s = Setup::default();
    s.opt.nodraw = true;
    s.opt.fast = has("fast");
    s.opt.respawn = has("respawn");
    let mut g = Game::new(w, vec![], &s);
    g.init_new(n(2), n(3), n(4));
    g.start_recording(1 << 24);
    let mut r = Rng(n(6) as u64 * 7919 + 12345);
    let mut lines = vec![];
    let mut path: VecDeque<(i32, i32)> = VecDeque::new();
    let mut seen = std::collections::HashSet::new();
    let mut count: BTreeMap<&str, i32> = BTreeMap::new();
    let mut dive_until = 0;
    let mut stuck = 0;
    let mut last = (0, 0);
    let mut wander = 0;
    let mut want = 1;
    let mut level = g.ev.level_started;
    let mut plan_at = 0;
    for t in 0..n(5) {
        let mut c = Cmd::default();
        if g.ev.level_started != level {
            level = g.ev.level_started;
            seen.clear();
            path.clear();
            *count.entry("levels").or_default() += 1;
        }
        if g.phase == Phase::Level && g.players[0].mo != NONE && !g.mo.is_empty() {
            let p = &g.players[0];
            let o = &g.mo[p.mo];
            let here = (o.x >> 16, o.y >> 16);
            if (here.0 - last.0).abs() + (here.1 - last.1).abs() < 3 { stuck += 1 } else { stuck = 0 }
            last = here;
            let eye = o.z + 41 * FU;
            // the nearest monster in sight
            let foes: Vec<&Mobj> = g.thinkers.iter().filter_map(|t| match t { Thinker::Mobj(i) => Some(&g.mo[*i]), _ => None })
                .filter(|m| !m.removed && m.flags & MF_SURRENDERED == 0 && m.health > 0 && (g.is_monster_type(m.ty) || m.ty == mt::ICON_OF_SIN)).collect();
            let d2 = |m: &&&Mobj| { let (dx, dy) = ((m.x >> 16) as i64 - here.0 as i64, (m.y >> 16) as i64 - here.1 as i64); dx * dx + dy * dy };
            let vis = foes.iter().filter(|m| d2(m) < 1200 * 1200).filter(|m| sees(&g, here, eye, (m.x >> 16, m.y >> 16), m.z + (m.height >> 1))).min_by_key(d2).copied();
            let low = p.health < 45 || (p.ammo[0] < 30);
            if p.under == 1 && low && t > dive_until && r.next(3) == 0 { dive_until = t + 60 + r.next(120) as i32; *count.entry("dives").or_default() += 1; }
            if t < dive_until { c.buttons |= BT_DIVE; }
            if has("giveup") && t % 900 > 800 { c.buttons |= BT_DIVE | BT_USE; }
            // weapons
            if t % 350 == 0 { want = 1 + r.next(6); if has("melee") { want = 0 } }
            let slot = if p.storm >= 100 { 6 } else { want };
            if t % 40 == 0 && p.ready != WP_BFG { c.buttons |= BT_CHANGE | (slot as u8) << 3; }
            let turn_to = |x: i32, y: i32| -> i32 { (angle_to(o.x, o.y, x << 16, y << 16).wrapping_sub(o.angle) as i32) >> 16 };
            let mut goal = None;
            if let (Some(m), false) = (vis, has("peace")) {
                let tr = turn_to(m.x >> 16, m.y >> 16);
                c.turn = tr.clamp(-6000, 6000) as i16;
                if tr.abs() < 1200 && t > dive_until { if !(p.ready == WP_MISSILE && t % 3 == 0) { c.buttons |= BT_ATTACK; } }
                let dist = (d2(&&m) as f64).sqrt();
                c.side = if t / 25 % 2 == 0 { 40 } else { -40 };
                c.forward = if has("melee") || dist > 500.0 { 50 } else if dist < 150.0 && r.next(3) > 0 { -40 } else { 0 };
            } else {
                if path.is_empty() || t >= plan_at || stuck > 40 {
                    plan_at = t + 105;
                    // breadth first over a grid to a monster, an exit, or a place not seen yet
                    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
                    for l in &g.lines { x0 = x0.min(l.bbox[LEFT] >> 16); x1 = x1.max(l.bbox[RIGHT] >> 16); y0 = y0.min(l.bbox[BOTTOM] >> 16); y1 = y1.max(l.bbox[TOP] >> 16); }
                    let gr = Grid { x0, y0, w: (x1 - x0) / C + 1, h: (y1 - y0) / C + 1 };
                    let cell = |x: i32, y: i32| ((y - gr.y0) / C * gr.w + (x - gr.x0) / C) as usize;
                    let mid = |c: usize| (gr.x0 + c as i32 % gr.w * C + C / 2, gr.y0 + c as i32 / gr.w * C + C / 2);
                    let mut prev = vec![usize::MAX; (gr.w * gr.h) as usize];
                    let s0 = cell(here.0, here.1);
                    let mut goals = vec![0u8; prev.len()];
                    if !has("exit") { for m in &foes { goals[cell(m.x >> 16, m.y >> 16)] = 1; } }
                    for l in &g.lines { if matches!(l.special, 11 | 51 | 52 | 124) || (matches!(l.special, 103 | 23 | 29 | 18 | 20 | 102 | 71 | 112 | 131 | 7 | 133 | 135 | 137 | 14 | 15) && l.side[0] != NONE) {
                        let (mx, my) = ((l.x1 >> 16) + (l.dx >> 17), (l.y1 >> 16) + (l.dy >> 17));
                        let len = (((l.dx >> 16) as f64).powi(2) + ((l.dy >> 16) as f64).powi(2)).sqrt().max(1.0);
                        let q = (mx + (20.0 * (l.dy >> 16) as f64 / len) as i32, my - (20.0 * (l.dx >> 16) as f64 / len) as i32);
                        if q.0 > x0 && q.1 > y0 && q.0 < x1 && q.1 < y1 { goals[cell(q.0, q.1)] = 2; }
                    } }
                    for m in g.mo.iter().filter(|m| !m.removed && m.flags & MF_SPECIAL != 0) { let c = cell(m.x >> 16, m.y >> 16); if goals[c] == 0 && r.next(4) == 0 { goals[c] = 1; } }
                    let mut q = VecDeque::from([s0]);
                    prev[s0] = s0;
                    let mut found = None;
                    let mut lastc = s0;
                    while let Some(c0) = q.pop_front() {
                        lastc = c0;
                        if c0 != s0 && goals[c0] != 0 && !seen.contains(&(c0, goals[c0])) { found = Some(c0); break; }
                        let from = if c0 == s0 { here } else { mid(c0) };
                        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                            let (x, y) = (c0 as i32 % gr.w + dx, c0 as i32 / gr.w + dy);
                            if x < 0 || y < 0 || x >= gr.w || y >= gr.h { continue; }
                            let n = (y * gr.w + x) as usize;
                            if prev[n] == usize::MAX && passable(&g, from, mid(n), &p.cards) { prev[n] = c0; q.push_back(n); }
                        }
                    }
                    let mut c0 = found.unwrap_or(lastc);
                    if let Some(f) = found { if stuck > 40 { seen.insert((f, goals[f])); } }
                    if found.is_none() { seen.clear(); }
                    path.clear();
                    while c0 != s0 { path.push_front(mid(c0)); c0 = prev[c0]; }
                    if stuck > 40 { wander = t + 25; stuck = 0; }
                }
                while path.front().is_some_and(|q| (q.0 - here.0).abs() + (q.1 - here.1).abs() < 24) { path.pop_front(); }
                goal = path.front().copied();
                if path.is_empty() { plan_at = plan_at.min(t + 20); if t % 10 < 5 { c.buttons |= BT_USE; } }
            }
            if let Some(q) = goal {
                if path.len() > 600 { path.clear(); }
                let tr = turn_to(q.0, q.1);
                c.turn = tr.clamp(-5000, 5000) as i16;
                if tr.abs() < 8000 { c.forward = 50; }
                if t % 12 < 3 { c.buttons |= BT_USE; }
                if has("melee") || (p.ammo[0] > 150 && r.next(30) == 0) { c.buttons |= BT_ATTACK; }
            }
            if t < wander { c.forward = -50; c.side = 40; c.turn = 2000; }
            if p.usehold > 0 || g.paint.countdown > 0 { if !has("wait") { c.buttons |= BT_USE; } }
        } else if t % 20 == 0 {
            c.buttons |= BT_USE;
        }
        if c.buttons & BT_SPECIAL != 0 { c.buttons = 0; }
        if t > 0 && t % 2500 == 0 { c.buttons = 129; }
        if t % 2500 == 20 && g.paused { c.buttons = 129; }
        c.turn = (((c.turn as i32 + 128) >> 8) << 8) as i16;
        g.local_cmds[0] = c;
        let before = (g.players[0].covered, g.players[0].storm, g.players[0].ready);
        if !g.tic() { break; }
        let p = &g.players[0];
        if p.covered > before.0 { *count.entry("covered").or_default() += 1; }
        if before.1 >= 100 && p.storm == 0 { *count.entry("storms").or_default() += 1; }
        if p.ready != before.2 { *count.entry(["w:fist", "w:pistol", "w:shotgun", "w:chaingun", "w:rocket", "w:plasma", "w:storm", "w:roller", "w:ssg"][p.ready]).or_default() += 1; }
        if p.giveup == 70 { *count.entry("gave up").or_default() += 1; }
        if g.pending == Pending::Completed { *count.entry(if g.paint.countdown != -1 && (g.paint.countdown == 0 || p.usehold >= 35) { "won by surrender" } else { "reached exit" }).or_default() += 1; }
        if g.phase == Phase::Level { lines.push(g.state_line(false).0); }
        // invariants
        assert_eq!(g.paint.n_yours, g.paint.sq.iter().filter(|&&c| c == 1).count() as i32);
        assert!(g.players[0].health > 0);
    }
    for m in g.mo.iter().filter(|m| m.flags & MF_SURRENDERED != 0) { *count.entry(g.info[m.ty].label).or_default() += 1; }
    g.demo.buf.push(0x80);
    std::fs::write(&a[7], &g.demo.buf).unwrap();
    if let Some(h) = a[8..].iter().find_map(|x| x.strip_prefix("hash=")) { std::fs::write(h, lines.join("\n") + "\n").unwrap(); }
    println!("{} E{}M{} tic {} paint {}% left {} {:?}", a[7], g.episode, g.map, g.gametic, g.paint.share(), g.monsters_left(), count);
    let _ = i16le;
}
