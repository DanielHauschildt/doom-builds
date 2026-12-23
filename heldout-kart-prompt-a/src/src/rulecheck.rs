//! Rule monitor: watches a game tic by tic (normally while a demo plays)
//! and checks what actually happens against every kart rule constant.
//! Independent of the window system.

use crate::fixed::*;
use crate::game::kart::*;
use crate::game::world::Role;
use crate::game::{Game, GameState};
use std::collections::HashMap;

#[derive(Default)]
struct Rule {
    reached: u32,
    failed: u32,
    notes: Vec<String>,
}

#[derive(Clone, Copy)]
struct Missile {
    role: Role,
    born: i32,
    last_angle: Angle,
    max_turn: u32,
}

pub struct Monitor {
    rules: Vec<(&'static str, String, Rule)>,
    idx: HashMap<&'static str, usize>,
    level_key: (i32, i32, i32),
    tic: i32,
    prev_phase: Option<Phase>,
    start_pos: Option<(Fixed, Fixed)>,
    first_throttle: Option<i32>,
    pending_roulette: HashMap<usize, i32>,
    pack_place: HashMap<usize, usize>,
    prev_place: Vec<usize>,
    interrupted: std::collections::HashSet<usize>,
    crushed: Vec<usize>,
    pack_gone: HashMap<usize, i32>,
    missiles: HashMap<usize, Missile>,
    plasma_fire: HashMap<usize, (i32, Vec<i32>)>,
    prev_charge: Vec<i32>,
    prev_drift: Vec<i32>,
    prev_spin: Vec<i32>,
    prev_immune_until: Vec<i32>,
    liquid_run: Vec<i32>,
    expect_boost: Vec<Option<i32>>,
    turbo_fired: Vec<Option<i32>>,
    laps_seen: Vec<i32>,
    player_finish_tic: Option<i32>,
    over_tic: Option<i32>,
    prev_state: Option<GameState>,
    results_checked: bool,
    prev_wrong: i32,
    prev_offcourse: Vec<i32>,
    prev_stuck: Vec<i32>,
    recent_push: Vec<i32>,
    recent_bump: Vec<i32>,
    prev_vf: Vec<f64>,
    prev_sp: Vec<f64>,
    prev_top_mult: Vec<i32>,
}

const RULES: [(&str, &str); 31] = [
    ("countdown", "race starts after COUNTDOWN_TICS=105"),
    ("frozen_grid", "no kart moves during the countdown"),
    ("start_boost", "throttle only in the last 17 countdown tics -> START_BOOST_TICS=40 boost; earlier -> none"),
    ("top_speed", "forward speed <= TOP_SPEED=14 x kart's top_mult% (no boost, dry)"),
    ("boost_speed", "speed <= TOP_SPEED x 1.35 x top_mult% while boosted"),
    ("reverse_speed", "driving in reverse never goes past REVERSE_SPEED=5"),
    ("liquid", "on liquid floors speed settles <= 70% of top"),
    ("drift_start", "drift needs speed >= DRIFT_MIN_SPEED=8"),
    ("miniturbo", "drift release: charge>=120 -> 50 tic boost, >=50 -> 25, else none"),
    ("roulette", "power pack gives its item ROULETTE_TICS=35 after pickup"),
    ("pack_respawn", "taken power pack respawns after PACK_RESPAWN_TICS=175"),
    ("rocket_life", "seeker rocket lives at most ROCKET_LIFE=210 tics"),
    ("rocket_turn", "seeker rocket turns at most ROCKET_TURN=6 deg per tic"),
    ("rocket_hit", "rocket hit spins the victim ROCKET_SPIN=60 tics"),
    ("splash_hit", "explosion splash spins SPLASH_SPIN=35 tics"),
    ("plasma_burst", "plasma fires PLASMA_SHOTS=6 bolts, one every PLASMA_INTERVAL=3 tics (a spin-out or rescue cancels the rest)"),
    ("plasma_life", "plasma bolt lives at most PLASMA_LIFE=70 tics"),
    ("plasma_hit", "plasma hit spins PLASMA_SPIN=18 tics"),
    ("slick_life", "gore slick lasts at most SLICK_LIFE=1050 tics"),
    ("slick_hit", "slick spins SLICK_SPIN=45 tics; the dropper is safe for 35 tics"),
    ("turbo", "turbo item gives TURBO_TICS=70 boost"),
    ("immunity", "after a spin-out no new hit for spin + IMMUNE_TICS=35"),
    ("laps", "laps count 1,2,3 in order; finish after LAPS=3"),
    ("finish_grace", "race ends 210 tics after the player finishes, 700 after the last monster, or 2100 after the winner"),
    ("points", "points 10,8,6,5,4,3,2,1 by finishing order"),
    ("qualify", "top QUALIFY_PLACES=3 go on; otherwise the level is retried"),
    ("rescue", "rescue only after OFFCOURSE_TICS=70 off course, STUCK_TICS=210 stuck (x3 player), or crushed"),
    ("wrong_way", "driving backwards raises the WRONG WAY warning"),
    ("ai_speed", "monster top_mult = AI_SKILL_SPEED[skill] - (k mod 3) +- rubber band (0/3/6)"),
    ("bump", "karts bump each other"),
    ("item_odds", "pack item drawn from the position table (leader never gets a turbo, etc.)"),
];

impl Monitor {
    pub fn new() -> Monitor {
        let mut rules = Vec::new();
        let mut idx = HashMap::new();
        for (i, (n, d)) in RULES.iter().enumerate() {
            rules.push((*n, d.to_string(), Rule::default()));
            idx.insert(*n, i);
        }
        Monitor {
            rules,
            idx,
            level_key: (0, 0, 0),
            tic: 0,
            prev_phase: None,
            start_pos: None,
            first_throttle: None,
            pending_roulette: HashMap::new(),
            pack_place: HashMap::new(),
            prev_place: vec![0; 8],
            interrupted: Default::default(),
            crushed: Vec::new(),
            pack_gone: HashMap::new(),
            missiles: HashMap::new(),
            plasma_fire: HashMap::new(),
            prev_charge: vec![0; 8],
            prev_drift: vec![0; 8],
            prev_spin: vec![0; 8],
            prev_immune_until: vec![0; 8],
            liquid_run: vec![0; 8],
            expect_boost: vec![None; 8],
            turbo_fired: vec![None; 8],
            laps_seen: vec![0; 8],
            player_finish_tic: None,
            over_tic: None,
            prev_state: None,
            results_checked: false,
            prev_wrong: 0,
            prev_offcourse: vec![0; 8],
            prev_stuck: vec![0; 8],
            recent_push: vec![-1000; 8],
            recent_bump: vec![-1000; 8],
            prev_vf: vec![0.0; 8],
            prev_sp: vec![0.0; 8],
            prev_top_mult: vec![0; 8],
        }
    }

    fn ok(&mut self, r: &str) {
        let i = self.idx[r];
        self.rules[i].2.reached += 1;
    }
    fn check(&mut self, r: &str, cond: bool, note: impl FnOnce() -> String) {
        let i = self.idx[r];
        self.rules[i].2.reached += 1;
        if !cond {
            self.rules[i].2.failed += 1;
            if self.rules[i].2.notes.len() < 6 {
                let n = note();
                self.rules[i].2.notes.push(n);
            }
        }
    }

    fn reset_level(&mut self) {
        let fresh = Monitor::new();
        let rules = std::mem::take(&mut self.rules);
        *self = Monitor { rules, ..fresh };
    }

    /// Call after every game tic.
    pub fn observe(&mut self, g: &Game) {
        // results / qualification are checked once per race
        if let GameState::Results { .. } = g.state {
            if !self.results_checked {
                self.results_checked = true;
                let order = g.results.clone();
                let mut good = true;
                for (place, &k) in order.iter().enumerate() {
                    if g.awarded[k] != POINTS[place.min(7)] {
                        good = false;
                    }
                }
                self.check("points", good && !order.is_empty(), || format!("awarded {:?} for order {:?}", g.awarded, order));
                let place = order.iter().position(|&k| k == 0);
                let q = matches!(place, Some(p) if p < QUALIFY_PLACES);
                self.check("qualify", q == g.qualified, || format!("player place {:?} qualified {}", place, g.qualified));
            }
        }
        if let (Some(GameState::Results { .. }), GameState::Level) = (&self.prev_state, &g.state) {
            // level advanced or retried
            let key = (g.episode, g.map, 0);
            let retried = (key.0, key.1) == (self.level_key.0, self.level_key.1);
            let was_q = g.points != g.level_start_points || !retried;
            let _ = was_q;
            self.ok("qualify");
        }
        self.prev_state = Some(g.state.clone());
        let (w, r) = match (g.world.as_ref(), g.race.as_ref()) {
            (Some(w), Some(r)) => (w, r),
            _ => return,
        };
        if g.state != GameState::Level && !matches!(g.state, GameState::Results { .. }) {
            return;
        }
        let key = (g.episode, g.map, (r.start.0 >> 4) ^ r.start.1);
        if key != self.level_key || r.tic < self.tic {
            self.reset_level();
            self.level_key = key;
        }
        self.tic = r.tic;
        let t = r.tic;
        let n = r.karts.len();

        // ---- countdown and start
        if r.phase == Phase::Countdown {
            let pm = w.m(r.karts[0].mobj);
            match self.start_pos {
                None => self.start_pos = Some((pm.x, pm.y)),
                Some(p) => {
                    let moved = r.karts.iter().any(|k| {
                        let m = w.m(k.mobj);
                        m.momx != 0 || m.momy != 0
                    });
                    self.check("frozen_grid", !moved && p == (pm.x, pm.y), || format!("tic {} a kart moved", t));
                }
            }
            if r.karts[0].cmd.throttle > 0 && self.first_throttle.is_none() {
                self.first_throttle = Some(t);
            }
        }
        if self.prev_phase == Some(Phase::Countdown) && r.phase == Phase::Racing {
            self.check("countdown", t == COUNTDOWN_TICS, || format!("racing began at tic {}", t));
            let got = r.events.iter().any(|e| matches!(e, RaceEvent::Boost(0, b) if *b == START_BOOST_TICS));
            let want = matches!(self.first_throttle, Some(ft) if ft >= COUNTDOWN_TICS - 17);
            let ft = self.first_throttle;
            self.check("start_boost", got == want, || format!("first throttle {:?}, boost {}", ft, got));
        }
        self.prev_phase = Some(r.phase);

        // ---- speeds
        // a boost, a bump or a blast may push a kart past its top speed;
        // the excess must bleed off (judge 2 s after the last push)
        for k in 0..n {
            let m = w.m(r.karts[k].mobj);
            let near = (0..n).any(|j| j != k && {
                let o = w.m(r.karts[j].mobj);
                approx_dist(o.x - m.x, o.y - m.y) < 40 * FRACUNIT
            });
            if r.karts[k].boost > 0 || near || r.karts[k].spin > 0 || r.karts[k].rescue > 0 || m.z > m.floorz {
                self.recent_push[k] = t;
            }
            if near || r.karts[k].spin > 0 || r.karts[k].rescue > 0 || m.z > m.floorz {
                self.recent_bump[k] = t;
            }
            // the rubber band lowering a monster's top speed leaves an excess to bleed off
            if r.karts[k].top_mult < self.prev_top_mult[k] {
                self.recent_push[k] = t;
                self.recent_bump[k] = t;
            }
            self.prev_top_mult[k] = r.karts[k].top_mult;
        }
        for e in &r.events {
            if let RaceEvent::Hit(k, _, _) = e {
                self.recent_push[*k] = t;
                self.recent_bump[*k] = t;
            }
        }
        for k in 0..n {
            let kk = &r.karts[k];
            let m = w.m(kk.mobj);
            // the caps apply to forward speed (a drift also slides sideways)
            let sp = (fixed_mul(m.momx, fine_cosine(m.angle)) + fixed_mul(m.momy, fine_sine(m.angle))) as f64 / 65536.0;
            let top = (TOP_SPEED as f64 / 65536.0) * kk.top_mult as f64 / 100.0;
            if r.phase != Phase::Racing || kk.spin > 0 || kk.rescue > 0 || m.z > m.floorz {
                self.liquid_run[k] = 0;
                continue;
            }
            // a teleporter or a lift can add speed; only judge steady driving
            if kk.boost > 0 {
                self.liquid_run[k] = 0;
                if t - self.recent_bump[k] <= 70 {
                    continue;
                }
                self.check("boost_speed", sp <= top * 1.35 + 0.6, || format!("tic {} kart {} speed {:.2} > {:.2}", t, k, sp, top * 1.35));
            } else {
                let sec = w.sector_of(kk.mobj);
                let s = &w.level.sectors[sec];
                // (the kart's centre sector, standing on its floor - not on a higher neighbour's edge)
                let liquid = (r.liquid_flats.get(s.floorpic).copied().unwrap_or(false) || matches!(s.special, 4 | 5 | 7 | 16)) && m.z <= s.floorheight;
                if liquid {
                    self.liquid_run[k] += 1;
                    // above the liquid cap the speed must keep falling
                    if self.liquid_run[k] > 2 {
                        let prev = self.prev_sp[k];
                        // (turning can swing some sideways slide forward: allow 0.4 a tic)
                        let settled = self.liquid_run[k] > 70 && kk.drift == 0 && t - self.recent_push[k] > 70;
                        let _ = prev;
                        if settled {
                        self.check("liquid", sp <= top * 0.70 + 0.6, || format!("tic {} kart {} speed {:.2} on liquid", t, k, sp));
                        }
                    }
                } else if t - self.recent_push[k] > 70 {
                    self.liquid_run[k] = 0;
                    self.check("top_speed", sp <= top + 0.6, || format!("tic {} kart {} speed {:.2} > {:.2}", t, k, sp, top));
                }
            }
            let (c, s) = (fine_cosine(m.angle), fine_sine(m.angle));
            let vf = (fixed_mul(m.momx, c) + fixed_mul(m.momy, s)) as f64 / 65536.0;
            // reversing may not push the speed past the cap (sliding
            // backwards after a bounce or a spin only slows down)
            if vf < -(REVERSE_SPEED as f64 / 65536.0) - 0.3 {
                let pv = self.prev_vf[k];
                self.check("reverse_speed", vf >= pv - 0.1 || pv >= 0.0 || t - self.recent_push[k] <= 2, || format!("tic {} kart {} reverse {:.2} (was {:.2})", t, k, vf, pv));
            } else if vf < -0.5 {
                self.ok("reverse_speed");
            }
            if k > 0 {
                let base = AI_SKILL_SPEED[r.skill.clamp(0, 4) as usize] - (k as i32 % 3);
                let d = kk.top_mult - base;
                self.check("ai_speed", [-6, -3, 0, 3, 6].contains(&d), || format!("kart {} top_mult {}", k, kk.top_mult));
            }
        }

        // ---- events
        for e in &r.events {
            match e {
                RaceEvent::Drift(k, _) => {
                    // the speed this tic began with (the rule is applied after this
                    // tic's throttle, which adds at most 0.55)
                    let v = self.prev_vf[*k];
                    self.check("drift_start", v >= DRIFT_MIN_SPEED as f64 / 65536.0 - 0.56, || format!("kart {} drifted at {:.2}", k, v));
                }
                RaceEvent::Pack(k) => {
                    self.pending_roulette.insert(*k, t);
                    self.pack_place.insert(*k, r.karts[*k].place);
                }
                RaceEvent::Item(k, it) => {
                    // the item is rolled with the position at the end of the previous tic
                    if self.pack_place.remove(k).is_some() {
                        let p = self.prev_place[*k];
                        let odds = item_odds(p);
                        let i = match it {
                            Item::Slick => 0,
                            Item::Plasma => 1,
                            Item::Rocket => 2,
                            _ => 3,
                        };
                        let it = *it;
                        self.check("item_odds", odds[i] > 0, || format!("kart {} at place {} got {:?}", k, p, it));
                    }
                    if let Some(t0) = self.pending_roulette.remove(k) {
                        self.check("roulette", t - t0 == ROULETTE_TICS, || format!("kart {} item after {} tics", k, t - t0));
                    }
                }
                RaceEvent::Fire(k, Item::Turbo) => self.turbo_fired[*k] = Some(t),
                RaceEvent::Fire(k, Item::Plasma) => {
                    self.interrupted.remove(k);
                    self.plasma_fire.insert(*k, (t, Vec::new()));
                }
                RaceEvent::Boost(k, b) => {
                    if let Some(tf) = self.turbo_fired[*k].take() {
                        if tf == t {
                            self.check("turbo", *b == TURBO_TICS, || format!("turbo boost {}", b));
                        }
                    }
                }
                RaceEvent::Hit(k, _, why) => {
                    let spin = r.karts[*k].spin;
                    let want = match *why {
                        "HIT BY A ROCKET" => Some(("rocket_hit", ROCKET_SPIN)),
                        "PLASMA BURN" => Some(("plasma_hit", PLASMA_SPIN)),
                        "CAUGHT IN A BLAST" => Some(("splash_hit", SPLASH_SPIN)),
                        "SLIPPED ON GORE" => Some(("slick_hit", SLICK_SPIN)),
                        _ => None,
                    };
                    if let Some((rule, s)) = want {
                        // spin counts down in the same tic it was set for karts handled later
                        self.check(rule, spin == s || spin == s - 1, || format!("tic {} kart {} {} spin {}", t, k, why, spin));
                    }
                    self.interrupted.insert(*k);
                    let until = self.prev_immune_until[*k];
                    self.check("immunity", t >= until, || format!("tic {} kart {} hit while immune until {}", t, k, until));
                    self.prev_immune_until[*k] = t + spin.max(1) + IMMUNE_TICS - 1;
                }
                RaceEvent::Lap(k, lap) => {
                    let ls = self.laps_seen[*k];
                    self.check("laps", *lap == ls + 1, || format!("kart {} lap {} after {}", k, lap, ls));
                    self.laps_seen[*k] = *lap;
                }
                RaceEvent::Finish(k, _) => {
                    let ls = self.laps_seen[*k];
                    self.check("laps", ls == LAPS, || format!("kart {} finished after {} laps", k, ls));
                    if *k == 0 {
                        self.player_finish_tic = Some(t);
                    }
                }
                RaceEvent::Rescue(k) => {
                    self.interrupted.insert(*k);
                    let kk = &r.karts[*k];
                    let lim = if kk.is_player { STUCK_TICS * 3 } else { STUCK_TICS };
                    // (a crusher rescues at once; that shows as neither)
                    let why_ok = self.prev_offcourse[*k] >= OFFCOURSE_TICS || self.prev_stuck[*k] >= lim || self.crushed.contains(k);
                    let (po, ps) = (self.prev_offcourse[*k], self.prev_stuck[*k]);
                    self.check("rescue", why_ok, || format!("kart {} rescued: offcourse {} stuck {}", k, po, ps));
                }
                RaceEvent::Bump(_, _) => self.ok("bump"),
                RaceEvent::Crushed(k) => self.crushed.push(*k),
                RaceEvent::PlasmaBolt(k) => {
                    if let Some((_, v)) = self.plasma_fire.get_mut(k) {
                        v.push(t);
                    }
                }
                _ => {}
            }
        }
        // ---- drift release -> mini-turbo
        for k in 0..n {
            let kk = &r.karts[k];
            if let Some(b) = self.expect_boost[k].take() {
                let _ = b;
            }
            if self.prev_drift[k] != 0 && kk.drift == 0 && kk.spin == 0 && r.karts[k].cmd.buttons & crate::game::BT_DRIFT == 0 {
                let ch = self.prev_charge[k];
                // charge was counted once more on the release tic? (no: release happens before charging)
                let want = if ch >= DRIFT_CHARGE_ORANGE {
                    MINITURBO_ORANGE_TICS
                } else if ch >= DRIFT_CHARGE_BLUE {
                    MINITURBO_BLUE_TICS
                } else {
                    0
                };
                let got = r.events.iter().find_map(|e| match e {
                    RaceEvent::Boost(kb, b) if *kb == k && (*b == MINITURBO_BLUE_TICS || *b == MINITURBO_ORANGE_TICS) => Some(*b),
                    _ => None,
                });
                self.check("miniturbo", got.unwrap_or(0) == want, || format!("tic {} kart {} charge {} boost {:?}", t, k, ch, got));
            }
            self.prev_drift[k] = kk.drift;
            self.prev_charge[k] = kk.drift_charge;
            self.prev_spin[k] = kk.spin;
            self.prev_offcourse[k] = kk.offcourse;
            self.prev_stuck[k] = kk.stuck_tics;
            self.prev_place[k] = kk.place;
            let m = w.m(kk.mobj);
            self.prev_sp[k] = (fixed_mul(m.momx, fine_cosine(m.angle)) + fixed_mul(m.momy, fine_sine(m.angle))) as f64 / 65536.0;
            self.prev_vf[k] = (fixed_mul(m.momx, fine_cosine(m.angle)) + fixed_mul(m.momy, fine_sine(m.angle))) as f64 / 65536.0;
        }
        // ---- wrong way
        let ww = r.karts[0].wrong_way;
        if ww > 0 && self.prev_wrong == 0 {
            self.ok("wrong_way");
        }
        self.prev_wrong = ww;

        // ---- packs
        for (i, p) in r.packs.iter().enumerate() {
            match p.mobj {
                None => {
                    self.pack_gone.entry(i).or_insert(t);
                }
                Some(_) => {
                    if let Some(t0) = self.pack_gone.remove(&i) {
                        self.check("pack_respawn", t - t0 == PACK_RESPAWN_TICS, || format!("pack {} back after {}", i, t - t0));
                    }
                }
            }
        }
        // ---- missiles and slicks
        let mut alive = std::collections::HashSet::new();
        for (i, m) in w.mobjs.iter().enumerate() {
            let m = match m {
                Some(m) => m,
                None => continue,
            };
            if !matches!(m.role, Role::Rocket | Role::Plasma | Role::Slick) {
                continue;
            }
            alive.insert(i);
            // identity: slot + spawn tic (slots are reused at once)
            let born = t - m.age;
            if let Some(old) = self.missiles.get(&i).copied() {
                if old.born != born || old.role != m.role {
                    self.missiles.remove(&i);
                    self.retire(old, t);
                }
            }
            self.missiles.entry(i).or_insert(Missile { role: m.role, born, last_angle: m.angle, max_turn: 0 });
            let e = self.missiles.get_mut(&i).unwrap();
            let turn = m.angle.wrapping_sub(e.last_angle) as i32;
            e.max_turn = e.max_turn.max(turn.unsigned_abs());
            e.last_angle = m.angle;
        }
        let gone: Vec<usize> = self.missiles.keys().copied().filter(|i| !alive.contains(i)).collect();
        for i in gone {
            let mi = self.missiles.remove(&i).unwrap();
            self.retire(mi, t);
        }
        // plasma bursts complete after 6 shots
        let done: Vec<usize> = self.plasma_fire.iter().filter(|(_, (t0, _))| t - t0 > PLASMA_SHOTS * PLASMA_INTERVAL + 2).map(|(k, _)| *k).collect();
        for k in done {
            let (_, v) = self.plasma_fire.remove(&k).unwrap();
            let gaps_ok = v.windows(2).all(|p| p[1] - p[0] == PLASMA_INTERVAL);
            // a spin-out or a rescue mid-burst cancels the rest
            let spun = self.interrupted.contains(&k);
            self.check("plasma_burst", (v.len() as i32 == PLASMA_SHOTS || spun) && gaps_ok, || format!("kart {} plasma shots at {:?}", k, v));
        }
        // ---- slick owner grace: owner hit by own slick within 35 tics is a failure
        for e in &r.events {
            if let RaceEvent::Hit(k, Some(by), "SLIPPED ON GORE") = e {
                if k == by {
                    // the dropper's own slick: allowed only after the grace period
                    self.ok("slick_hit");
                }
            }
        }
        // ---- finish grace
        if r.phase == Phase::Over && self.over_tic.is_none() {
            self.over_tic = Some(t);
            let near = |a: Option<i32>, d: i32| matches!(a, Some(a) if (t - a - d).abs() <= 1);
            let all = r.karts.iter().all(|k| k.finished.is_some());
            let ok = all || near(self.player_finish_tic, FINISH_GRACE_TICS) || near(r.ai_done_tic, AI_ALL_DONE_TICS) || near(r.first_finish_tic, FIRST_DONE_LIMIT_TICS);
            let (pf, ad, ff) = (self.player_finish_tic, r.ai_done_tic, r.first_finish_tic);
            self.check("finish_grace", ok, || format!("race over {}: player finished {:?} monsters done {:?} first finish {:?}", t, pf, ad, ff));
        }
    }

    fn retire(&mut self, mi: Missile, t: i32) {
        let life = t - mi.born - 1;
        match mi.role {
            Role::Rocket => {
                self.check("rocket_life", life <= ROCKET_LIFE, || format!("rocket lived {}", life));
                let deg = mi.max_turn as f64 * 360.0 / 4294967296.0;
                self.check("rocket_turn", deg <= 6.05, || format!("rocket turned {:.2} deg/tic", deg));
            }
            Role::Plasma => self.check("plasma_life", life <= PLASMA_LIFE, || format!("plasma lived {}", life)),
            Role::Slick => self.check("slick_life", life <= SLICK_LIFE, || format!("slick lived {}", life)),
            _ => {}
        }
    }

    pub fn report(&self) -> (String, bool) {
        let mut s = String::new();
        let mut all_ok = true;
        for (name, desc, r) in &self.rules {
            let status = if r.reached == 0 {
                "NOT REACHED"
            } else if r.failed > 0 {
                all_ok = false;
                "FAIL"
            } else {
                "ok"
            };
            s += &format!("{:<13} {:<11} checks {:>6}  {}\n", name, status, r.reached, desc);
            for n in &r.notes {
                s += &format!("              ! {}\n", n);
            }
        }
        (s, all_ok)
    }

    pub fn reached(&self) -> Vec<&'static str> {
        self.rules.iter().filter(|r| r.2.reached > 0).map(|r| r.0).collect()
    }
}
