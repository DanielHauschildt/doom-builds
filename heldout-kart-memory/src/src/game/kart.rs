//! The kart racing rules (VARIANT.md).
use super::*;

pub const UNIT: Fixed = FRACUNIT;
pub const RACE_DELAY: i32 = 105;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Power {
    Seeker,
    Plasma,
    Slick,
    Burst,
    Shield,
    Warp,
}
pub const POWERS: [Power; 6] = [Power::Seeker, Power::Plasma, Power::Slick, Power::Burst, Power::Shield, Power::Warp];
pub const POWER_ICONS: [&str; 6] = ["ROCKA0", "CELLA0", "POL5A0", "PSTRA0", "PINVA0", "TFOGA0"];
pub const POWER_NAMES: [&str; 6] = ["SEEKER", "PLASMA", "SLICK", "BURST", "SHIELD", "WARP"];
const POWER_TABLE: [[i32; 4]; 6] = [[0, 64, 80, 64], [96, 64, 48, 32], [128, 64, 32, 0], [32, 48, 64, 80], [0, 16, 16, 32], [0, 0, 16, 48]];
pub const RIVAL_TYPES: [usize; 7] = [MT_TROOP, MT_SERGEANT, MT_BRUISER, MT_SHOTGUY, MT_SHADOWS, MT_POSSESSED, MT_SKULL];
pub const RIVAL_NAMES: [&str; 7] = ["imp", "demon", "baron", "sergeant", "spectre", "zombieman", "lost soul"];

impl Power {
    pub fn index(self) -> usize {
        POWERS.iter().position(|&p| p == self).unwrap()
    }
}

#[derive(Clone, Default, Debug)]
pub struct Racer {
    pub mo: usize,
    pub player: Option<usize>,
    pub rival: Option<usize>, // 0..7
    pub burst: i32,
    pub shield: i32,
    pub spin: i32,
    pub roll: i32,
    pub stall: i32,
    pub volley: i32,
    pub held: Option<Power>,
    pub held_since: i32,
    pub drift: i32,
    pub charge: i32,
    pub throttle_count: i32,
    pub air_count: i32,
    pub spin_angle: Angle,
    pub cmd: TicCmd,
    pub prev_buttons: u8,
    pub on_spinning: bool,
    pub last_square: usize,
    pub laps: i32,
    pub finished: bool,
    pub finish_time: i32,
    pub lap_start: i32,
    pub best_lap: Option<i32>,
    pub lap_end_tic: Option<i32>,
    pub finish_tic: Option<i32>,
    pub outside_count: i32,
    pub use_slow_count: i32,
    pub slow_count: i32,
    pub wrongway: i32,
    pub rescue_failed: i32,
    pub stuck_count: i32,
    pub backup: i32,
    pub fired_tic: Option<i32>,
    pub rival_use: bool,
    pub position: usize, // 1-based
    pub progress: i64,
}

#[derive(Clone, Default)]
pub struct Course {
    pub col0: i32,
    pub row0: i32,
    pub cols: i32,
    pub rows: i32,
    pub open: Vec<bool>,
    pub goal: Vec<bool>,
    pub dist: Vec<i64>, // -1: not a course square
    pub next: Vec<i32>, // -1 none
    pub start: usize,
    pub d: i64,
    pub grid_angle: Angle,
    pub grid_angle_f: f64,
    pub start_x: f64,
    pub start_y: f64,
    pub valid: bool,
}

impl Course {
    pub fn index_of(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let col = (x >> FRACBITS).div_euclid(32);
        let row = (y >> FRACBITS).div_euclid(32);
        let c = col - self.col0;
        let r = row - self.row0;
        if c < 0 || r < 0 || c >= self.cols || r >= self.rows {
            return None;
        }
        Some((r * self.cols + c) as usize)
    }
    pub fn center(&self, i: usize) -> (f64, f64) {
        let c = (i as i32 % self.cols) + self.col0;
        let r = (i as i32 / self.cols) + self.row0;
        (c as f64 * 32.0 + 16.0, r as f64 * 32.0 + 16.0)
    }
    pub fn center_fixed(&self, i: usize) -> (Fixed, Fixed) {
        let (x, y) = self.center(i);
        ((x as i32) << FRACBITS, (y as i32) << FRACBITS)
    }
    pub fn is_course(&self, i: usize) -> bool {
        self.dist[i] >= 0
    }
}

#[derive(Default)]
pub struct Kart {
    pub racers: Vec<Racer>,
    pub course: Course,
    pub laps: i32,
    pub positions: Vec<usize>,
    pub finish_order: Vec<usize>,
    pub first_finish: Option<i32>,
    pub race_over: Option<i32>,
    pub slicks: Vec<(usize, i32)>, // mobj, creation tic
    pub packs: Vec<usize>,
    pub seekers: Vec<(usize, Option<usize>)>,
    pub direct_hit: bool,
    pub pack_type: usize,
    pub slick_type: usize,
    pub num_rivals: usize,
}

impl Kart {
    pub fn is_seeker(&self, id: usize) -> bool {
        self.seekers.iter().any(|s| s.0 == id)
    }
    pub fn racer_of_player(&self, p: usize) -> Option<usize> {
        self.racers.iter().position(|r| r.player == Some(p))
    }
}

fn angle_from_f64(a: f64) -> Angle {
    let t = a / (2.0 * std::f64::consts::PI);
    let t = t - t.floor();
    ((t * 4294967296.0).round() as u64 & 0xffff_ffff) as u32
}

pub static TRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Game {
    pub fn trace(&self, r: usize, what: &str) {
        if TRACE.load(std::sync::atomic::Ordering::Relaxed) {
            let who = match (self.kart.racers.get(r).and_then(|x| x.player), self.kart.racers.get(r).and_then(|x| x.rival)) {
                (Some(p), _) => format!("player{}", p),
                (_, Some(v)) => RIVAL_NAMES[v].to_string(),
                _ => "-".into(),
            };
            println!("[{} {}] {} {}", self.map_name(), self.leveltime, who, what);
        }
    }
    // ---------------- f and g ----------------
    pub fn racer_f(&self, id: usize) -> Fixed {
        let m = self.mo(id);
        fixed_mul(m.momx, t().cos_a(m.angle)).wrapping_add(fixed_mul(m.momy, t().sin_a(m.angle)))
    }
    pub fn racer_fg(&self, id: usize) -> (Fixed, Fixed) {
        let m = self.mo(id);
        let (c, s) = (t().cos_a(m.angle), t().sin_a(m.angle));
        (fixed_mul(m.momx, c).wrapping_add(fixed_mul(m.momy, s)), fixed_mul(m.momy, c).wrapping_sub(fixed_mul(m.momx, s)))
    }
    pub fn set_fg(&mut self, id: usize, f: Fixed, g: Fixed) {
        let m = self.mo_mut(id);
        let (c, s) = (t().cos_a(m.angle), t().sin_a(m.angle));
        m.momx = fixed_mul(f, c).wrapping_sub(fixed_mul(g, s));
        m.momy = fixed_mul(f, s).wrapping_add(fixed_mul(g, c));
    }
    fn on_ground(&self, id: usize) -> bool {
        let m = self.mo(id);
        m.z <= m.floorz
    }
    fn floor_kind(&self, id: usize) -> (bool, bool) {
        if !self.on_ground(id) {
            return (false, false);
        }
        let sec = &self.level.sectors[self.sector_of(id)];
        sector_kind(&self.assets.flat_names, sec)
    }
    pub fn race_clock(&self) -> i32 {
        self.leveltime - RACE_DELAY
    }

    // ---------------- level start ----------------
    /// The kart steps after the things are placed (§2.1).
    pub fn kart_level_start(&mut self) {
        self.kart.pack_type = self.mobjinfo.iter().position(|i| i.doomednum == 8).unwrap_or(MT_MISC24);
        self.kart.slick_type = self.mobjinfo.iter().position(|i| i.doomednum == 24).unwrap_or(MT_MISC71);
        // 1. doors open
        let manual = [1, 26, 27, 28, 31, 32, 33, 34, 117, 118];
        let tagged = [2, 4, 29, 46, 61, 63, 86, 90, 99, 103, 105, 106, 108, 109, 111, 112, 114, 115, 133, 134, 135, 136, 137];
        let close = [3, 16, 42, 50, 75, 76, 107, 110, 113, 116];
        let mut door_secs: Vec<usize> = Vec::new();
        for l in &self.level.lines {
            if manual.contains(&l.special) {
                if let Some(b) = l.backsector {
                    door_secs.push(b);
                }
            } else if tagged.contains(&l.special) {
                for (i, s) in self.level.sectors.iter().enumerate() {
                    if s.tag == l.tag {
                        door_secs.push(i);
                    }
                }
            }
        }
        for s in door_secs {
            let c = self.find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
            if c > self.level.sectors[s].ceilingheight {
                self.level.sectors[s].ceilingheight = c;
            }
        }
        for l in self.level.lines.iter_mut() {
            if manual.contains(&l.special) || tagged.contains(&l.special) || close.contains(&l.special) {
                l.special = 0;
            }
        }
        for s in self.level.sectors.iter_mut() {
            if s.special == 10 || s.special == 14 {
                s.special = 0;
            }
        }
        // 2. the course
        let start = self.playerstarts[0].expect("start of player 0");
        self.kart.course = build_course(self, (start.x as f64, start.y as f64));
        for l in self.level.lines.iter_mut() {
            if matches!(l.special, 11 | 51 | 52 | 124) {
                l.special = 0;
            }
        }
        for s in self.level.sectors.iter_mut() {
            if s.special == 11 {
                s.special = 0;
            }
        }
        let d = self.kart.course.d.max(1);
        self.kart.laps = if d >= 8192 { 3 } else { ((24576 + d - 1) / d).min(9) as i32 };
        // 3. the grid
        let nr = self.kart.num_rivals;
        let mut order: Vec<(Option<usize>, Option<usize>)> = Vec::new();
        for p in 0..MAXPLAYERS {
            if self.playeringame[p] {
                order.push((Some(p), None));
            }
        }
        for r in 0..nr {
            order.push((None, Some(r)));
        }
        let ga = self.kart.course.grid_angle;
        let mut racers = Vec::new();
        let mut pslot = nr;
        for (p, rv) in order {
            let slot = match rv {
                Some(r) => r,
                None => {
                    pslot += 1;
                    pslot - 1
                }
            };
            let flags = if p.is_some() {
                self.mobjinfo[MT_PLAYER].flags
            } else {
                MF_SOLID | MF_SHOOTABLE | MF_PICKUP | MF_DROPOFF
            };
            let (sx, sy) = self.slot_point(slot, 0.0);
            let mut pt = (sx, sy);
            let mut found = false;
            for k in 0..=8 {
                let cand = self.slot_point(slot, 32.0 * k as f64);
                if !self.point_fails(cand.0, cand.1, flags, p.is_some(), None) {
                    pt = cand;
                    found = true;
                    break;
                }
            }
            if !found {
                pt = (sx, sy);
            }
            let id = match p {
                Some(p) => {
                    self.player_reborn(p);
                    self.spawn_player(p, pt.0, pt.1, ga)
                }
                None => {
                    let r = rv.unwrap();
                    let typ = RIVAL_TYPES[r];
                    let id = self.spawn_mobj(pt.0, pt.1, ONFLOORZ, typ);
                    let m = self.mo_mut(id);
                    m.angle = ga;
                    m.radius = 16 * FRACUNIT;
                    m.height = 56 * FRACUNIT;
                    m.health = 100;
                    m.flags = flags | if typ == MT_SHADOWS { MF_SHADOW } else { 0 };
                    m.reactiontime = 0;
                    id
                }
            };
            let m = self.mo_mut(id);
            m.radius = 16 * FRACUNIT;
            m.height = 56 * FRACUNIT;
            let ri = racers.len();
            m.racer = Some(ri);
            racers.push(Racer { mo: id, player: p, rival: rv, last_square: self.kart.course.start, ..Default::default() });
        }
        // grid order: rivals first, then players
        let mut positions: Vec<usize> = (0..racers.len()).filter(|&i| racers[i].rival.is_some()).collect();
        positions.extend((0..racers.len()).filter(|&i| racers[i].player.is_some()));
        for (k, &i) in positions.iter().enumerate() {
            racers[i].position = k + 1;
        }
        self.kart.racers = racers;
        self.kart.positions = positions;
        self.update_progress();
    }

    fn slot_point(&self, slot: usize, extra_back: f64) -> (Fixed, Fixed) {
        let c = &self.kart.course;
        let a = c.grid_angle_f;
        let back = 72.0 * (slot / 2) as f64 + extra_back;
        let side = if slot % 2 == 0 { 24.0 } else { -24.0 };
        let x = c.start_x - back * a.cos() - side * a.sin();
        let y = c.start_y - back * a.sin() + side * a.cos();
        ((x * 65536.0).round() as i32, (y * 65536.0).round() as i32)
    }

    /// Whether a point fails for a racer (§2.4). No side effects.
    pub fn point_fails(&mut self, x: Fixed, y: Fixed, flags: u32, is_player: bool, ignore: Option<usize>) -> bool {
        match self.kart.course.index_of(x, y) {
            Some(i) if self.kart.course.open[i] => {}
            _ => return true,
        }
        let radius = 16 * FRACUNIT;
        let bbox = [y + radius, y - radius, x - radius, x + radius];
        let sec = self.level.sector_at(x, y);
        let mut floorz = self.level.sectors[sec].floorheight;
        let mut ceilz = self.level.sectors[sec].ceilingheight;
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        if flags & MF_NOCLIP == 0 {
            let xl = (bbox[BOXLEFT] - ox - MAXRADIUS) >> MAPBLOCKSHIFT;
            let xh = (bbox[BOXRIGHT] - ox + MAXRADIUS) >> MAPBLOCKSHIFT;
            let yl = (bbox[BOXBOTTOM] - oy - MAXRADIUS) >> MAPBLOCKSHIFT;
            let yh = (bbox[BOXTOP] - oy + MAXRADIUS) >> MAPBLOCKSHIFT;
            for bx in xl..=xh {
                for by in yl..=yh {
                    for th in self.block_things(bx, by) {
                        if Some(th) == ignore {
                            continue;
                        }
                        let m = self.mo(th);
                        if m.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
                            continue;
                        }
                        let bd = m.radius + radius;
                        if (m.x - x).abs() >= bd || (m.y - y).abs() >= bd {
                            continue;
                        }
                        if m.flags & MF_SOLID != 0 {
                            // racers overlapping the one that moves don't block
                            if let Some(ig) = ignore {
                                let o = self.mo(ig);
                                if m.racer.is_some() && (m.x - o.x).abs() < bd && (m.y - o.y).abs() < bd {
                                    continue;
                                }
                            }
                            return true;
                        }
                    }
                }
            }
            self.validcount += 1;
            let xl = (bbox[BOXLEFT] - ox) >> MAPBLOCKSHIFT;
            let xh = (bbox[BOXRIGHT] - ox) >> MAPBLOCKSHIFT;
            let yl = (bbox[BOXBOTTOM] - oy) >> MAPBLOCKSHIFT;
            let yh = (bbox[BOXTOP] - oy) >> MAPBLOCKSHIFT;
            for bx in xl..=xh {
                for by in yl..=yh {
                    for li in self.block_lines(bx, by) {
                        let ld = &self.level.lines[li];
                        if bbox[BOXRIGHT] <= ld.bbox[BOXLEFT] || bbox[BOXLEFT] >= ld.bbox[BOXRIGHT] || bbox[BOXTOP] <= ld.bbox[BOXBOTTOM] || bbox[BOXBOTTOM] >= ld.bbox[BOXTOP] {
                            continue;
                        }
                        if map::box_on_line_side(&bbox, ld) != -1 {
                            continue;
                        }
                        if ld.backsector.is_none() || ld.flags & ML_BLOCKING != 0 || (!is_player && ld.flags & ML_BLOCKMONSTERS != 0) {
                            return true;
                        }
                        self.line_opening(li);
                        ceilz = ceilz.min(self.tm.opentop);
                        floorz = floorz.max(self.tm.openbottom);
                    }
                }
            }
        }
        ceilz - floorz < 56 * FRACUNIT
    }

    /// Move a racer's body to a point (as a teleport move without stomping).
    pub(crate) fn place_racer(&mut self, id: usize, x: Fixed, y: Fixed) {
        self.unset_thing_position(id);
        {
            let m = self.mo_mut(id);
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(id);
        // floor and ceiling as the position check finds them
        let flags = self.mo(id).flags;
        self.mo_mut(id).flags |= MF_NOCLIP;
        self.check_position(id, x, y);
        self.mo_mut(id).flags = flags;
        let sec = self.sector_of(id);
        let (fz, cz) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
        let m = self.mo_mut(id);
        m.floorz = fz;
        m.ceilingz = cz;
        self.snapped.push(id);
    }

    fn fog_at(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let fog = self.spawn_mobj(x, y, z, MT_TFOG);
        self.start_sound(Some(fog), SFX_TELEPT);
    }

    /// Warp to the grid after a lap (§2.3).
    fn warp_to_grid(&mut self, r: usize) {
        let id = self.kart.racers[r].mo;
        let f = self.racer_f(id);
        let (ox, oy, oz, ofz, momz) = {
            let m = self.mo(id);
            (m.x, m.y, m.z, m.floorz, m.momz)
        };
        let above = oz - ofz;
        let flags = self.mo(id).flags;
        let is_player = self.kart.racers[r].player.is_some();
        let mut pt = self.slot_point(0, 0.0);
        for s in 0..12 {
            let c = self.slot_point(s, 0.0);
            if !self.point_fails(c.0, c.1, flags, is_player, Some(id)) {
                pt = c;
                break;
            }
        }
        self.fog_at(ox, oy, oz);
        self.place_racer(id, pt.0, pt.1);
        let ga = self.kart.course.grid_angle;
        let m = self.mo_mut(id);
        m.angle = ga;
        m.z = m.floorz + above;
        m.momz = momz;
        let z = m.z;
        self.set_fg(id, f, 0);
        self.fog_at(pt.0, pt.1, z);
        self.kart.racers[r].last_square = self.kart.course.start;
        if self.kart.racers[r].spin != 0 {
            self.kart.racers[r].spin_angle = ga;
        }
    }

    /// Rescue: to the center of the last course square, or the next ones (§4.1 step 3).
    fn rescue(&mut self, r: usize, from: usize, keep_f: bool) -> bool {
        let id = self.kart.racers[r].mo;
        let f = self.racer_f(id);
        let flags = self.mo(id).flags;
        let is_player = self.kart.racers[r].player.is_some();
        let mut sq = from;
        for _ in 0..9 {
            let (x, y) = self.kart.course.center_fixed(sq);
            if !self.point_fails(x, y, flags, is_player, Some(id)) {
                let (ox, oy, oz) = (self.mo(id).x, self.mo(id).y, self.mo(id).z);
                self.fog_at(ox, oy, oz);
                self.place_racer(id, x, y);
                let next = self.kart.course.next[sq];
                let angle = if next >= 0 {
                    let (cx, cy) = self.kart.course.center(sq);
                    let (nx, ny) = self.kart.course.center(next as usize);
                    angle_from_f64((ny - cy).atan2(nx - cx))
                } else {
                    self.mo(id).angle
                };
                let m = self.mo_mut(id);
                m.angle = angle;
                m.z = m.floorz;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let z = m.z;
                if keep_f {
                    self.set_fg(id, f, 0);
                }
                self.kart.racers[r].last_square = sq;
                if self.kart.racers[r].spin != 0 {
                    self.kart.racers[r].spin_angle = angle;
                }
                self.fog_at(x, y, z);
                return true;
            }
            let n = self.kart.course.next[sq];
            if n < 0 {
                break;
            }
            sq = n as usize;
        }
        false
    }

    // ---------------- damage ----------------
    pub fn racer_hit(&mut self, r: usize, direct: bool) {
        let rc = &self.kart.racers[r];
        if rc.spin != 0 || rc.shield != 0 || rc.finished {
            return;
        }
        self.start_spin(r);
        if direct {
            let id = self.kart.racers[r].mo;
            self.mo_mut(id).momz = 6 * UNIT;
        }
    }
    fn start_spin(&mut self, r: usize) {
        let id = self.kart.racers[r].mo;
        let angle = self.mo(id).angle;
        let rc = &mut self.kart.racers[r];
        if rc.spin != 0 || rc.shield != 0 || rc.finished {
            return;
        }
        rc.spin = 35;
        rc.spin_angle = angle;
        self.trace(r, "spin");
        let rc = &mut self.kart.racers[r];
        rc.drift = 0;
        rc.charge = 0;
        rc.burst = 0;
        let ps = self.mobjinfo[self.mo(id).typ].painsound;
        self.start_sound(Some(id), ps);
    }

    // ---------------- power packs ----------------
    /// P_TouchSpecialThing for power packs.
    pub fn touch_special_thing(&mut self, special: usize, toucher: usize) {
        let s = self.mo(special);
        let tch = self.mo(toucher);
        let delta = s.z - tch.z;
        if delta > tch.height || delta < -8 * FRACUNIT {
            return;
        }
        if tch.health <= 0 {
            return;
        }
        let Some(r) = tch.racer else { return };
        if self.kart.racers[r].held.is_some() || self.kart.racers[r].roll != 0 || self.kart.racers[r].finished {
            return;
        }
        let rnd = self.rng.p_random();
        let n = self.kart.racers.len().max(1);
        let g = ((self.kart.racers[r].position.max(1) - 1) * 4 / n).min(3);
        let mut sum = 0;
        let mut power = Power::Burst;
        for (i, row) in POWER_TABLE.iter().enumerate() {
            sum += row[g];
            if sum > rnd {
                power = POWERS[i];
                break;
            }
        }
        self.trace(r, &format!("pack {:?} r={} G={}", power, rnd, g));
        let rc = &mut self.kart.racers[r];
        rc.held = Some(power);
        rc.held_since = self.leveltime;
        rc.roll = 35;
        if let Some(p) = rc.player {
            self.players[p].bonuscount += 6;
            if p == self.consoleplayer {
                self.start_sound_full(SFX_ITEMUP);
            }
        }
        let m = self.mo_mut(special);
        m.flags &= !MF_SPECIAL;
        m.resting = true;
        m.reactiontime = 350;
    }

    // ---------------- powers ----------------
    fn spawn_shot(&mut self, body: usize, typ: usize, speed: Fixed) -> usize {
        let (x, y, z, angle) = {
            let m = self.mo(body);
            (m.x, m.y, m.z, m.angle)
        };
        let id = self.spawn_mobj(x, y, z + 24 * UNIT, typ);
        let m = self.mo_mut(id);
        m.target = Some(body);
        m.angle = angle;
        m.momx = fixed_mul(speed, t().cos_a(angle));
        m.momy = fixed_mul(speed, t().sin_a(angle));
        m.momz = 0;
        let ss = self.mobjinfo[typ].seesound;
        self.start_sound(Some(id), ss);
        self.check_missile_spawn(id);
        id
    }

    fn use_power(&mut self, r: usize) {
        let Some(p) = self.kart.racers[r].held.take() else { return };
        self.trace(r, &format!("use {:?}", p));
        let id = self.kart.racers[r].mo;
        self.kart.racers[r].fired_tic = Some(self.leveltime);
        match p {
            Power::Seeker => {
                // the nearest racer ahead that hasn't finished
                let pos = self.kart.racers[r].position;
                let mut target = None;
                if pos >= 2 {
                    let ri = self.kart.positions[pos - 2];
                    if !self.kart.racers[ri].finished {
                        target = Some(ri);
                    }
                }
                let s = self.spawn_shot(id, MT_ROCKET, 24 * UNIT);
                if self.mobj_alive(s) {
                    self.mo_mut(s).reactiontime = 175;
                    self.mo_mut(s).tracer = target.map(|t| self.kart.racers[t].mo);
                    self.kart.seekers.push((s, target));
                }
            }
            Power::Plasma => {
                self.kart.racers[r].volley = 9;
                let sp = self.mobjinfo[MT_PLASMA].speed;
                self.spawn_shot(id, MT_PLASMA, sp);
            }
            Power::Slick => {
                let m = self.mo(id);
                let a = m.angle.wrapping_add(ANG180);
                let x = m.x + 40 * t().cos_a(a);
                let y = m.y + 40 * t().sin_a(a);
                let st = self.kart.slick_type;
                let s = self.spawn_mobj(x, y, ONFLOORZ, st);
                let m = self.mo_mut(s);
                m.flags |= MF_DROPPED;
                m.target = Some(id);
                m.reactiontime = 1050;
                self.kart.slicks.push((s, self.leveltime));
            }
            Power::Burst => self.give_burst(r, 52),
            Power::Shield => self.kart.racers[r].shield = 175,
            Power::Warp => {
                let c = &self.kart.course;
                let mut sq = self.kart.racers[r].last_square;
                let mut cost = 0;
                while cost < 1024 {
                    let n = c.next[sq];
                    if n < 0 || c.goal[n as usize] {
                        break;
                    }
                    cost += move_cost(c, sq, n as usize, &self.level, &self.assets.flat_names);
                    sq = n as usize;
                }
                self.rescue(r, sq, true);
            }
        }
    }

    fn give_burst(&mut self, r: usize, n: i32) {
        let rc = &mut self.kart.racers[r];
        rc.burst = rc.burst.max(n);
    }

    /// A seeker in flight (§6.3).
    pub fn seeker_turn(&mut self, id: usize) {
        self.mo_mut(id).reactiontime -= 1;
        if self.mo(id).reactiontime <= 0 {
            self.explode_missile(id);
            self.kart.seekers.retain(|s| s.0 != id);
            return;
        }
        let tgt = self.kart.seekers.iter().find(|s| s.0 == id).and_then(|s| s.1);
        if let Some(tr) = tgt {
            if !self.kart.racers[tr].finished {
                let tid = self.kart.racers[tr].mo;
                let (tx, ty, tz) = (self.mo(tid).x, self.mo(tid).y, self.mo(tid).z);
                let m = self.mo(id);
                let b = t().point_to_angle(m.x, m.y, tx, ty);
                let delta = b.wrapping_sub(m.angle) as i32;
                let maxt = 0x0400_0000i32;
                let na = if delta.unsigned_abs() <= maxt as u32 { b } else if delta > 0 { m.angle.wrapping_add(maxt as u32) } else { m.angle.wrapping_sub(maxt as u32) };
                let mz = (tz + 24 * UNIT - m.z).clamp(-4 * UNIT, 4 * UNIT);
                let m = self.mo_mut(id);
                m.angle = na;
                m.momz = mz;
            }
        }
        let m = self.mo_mut(id);
        m.momx = fixed_mul(24 * UNIT, t().cos_a(m.angle));
        m.momy = fixed_mul(24 * UNIT, t().sin_a(m.angle));
    }

    // ---------------- driving ----------------
    /// Bump between racers (§3.3 movement).
    pub fn bump(&mut self, mover: usize, other: usize) {
        let mass = |g: &Game, id: usize| -> i64 {
            let m = g.mo(id);
            if let Some(r) = m.racer {
                if g.kart.racers[r].shield != 0 {
                    return 2000;
                }
            }
            g.mobjinfo[m.typ].mass as i64
        };
        let m = mass(self, mover);
        let n = mass(self, other);
        let (mx, my) = (self.mo(mover).momx as i64, self.mo(mover).momy as i64);
        let tot = (m + n).max(1);
        {
            let o = self.mo_mut(other);
            o.momx = o.momx.wrapping_add((mx * m / tot) as i32);
            o.momy = o.momy.wrapping_add((my * m / tot) as i32);
        }
        {
            let me = self.mo_mut(mover);
            me.momx = (mx * n / tot) as i32;
            me.momy = (my * n / tot) as i32;
        }
        if mx.abs().max(my.abs()) >= 8 * UNIT as i64 {
            self.start_sound(Some(other), SFX_PUNCH);
        }
        if let Some(r) = self.mo(mover).racer {
            self.trace(r, "bump");
        }
    }

    /// The jump after the sideways movement.
    pub fn racer_after_xy(&mut self, id: usize, _r: usize, was_on_ground: bool) {
        if !was_on_ground {
            return;
        }
        let f = self.racer_f(id);
        let m = self.mo(id);
        if f >= 10 * UNIT && m.z - m.floorz > 24 * UNIT {
            self.mo_mut(id).momz = 4 * UNIT;
        }
    }

    fn top_speed(&self, r: usize) -> Fixed {
        let rc = &self.kart.racers[r];
        if rc.rival.is_none() {
            return 18 * UNIT;
        }
        let mut t = 14 + self.gameskill.clamp(0, 4) + if self.fastparm { 2 } else { 0 };
        let best = self.kart.racers.iter().filter(|o| o.player.is_some() && !o.finished).map(|o| o.progress).max();
        if let Some(b) = best {
            let l = rc.progress - b;
            if l > 2048 {
                t -= 2;
            } else if l > 1024 {
                t -= 1;
            } else if l < -2048 {
                t += 2;
            } else if l < -1024 {
                t += 1;
            }
        }
        t * UNIT
    }

    /// A racer's tic (§3.3).
    pub fn racer_tic(&mut self, r: usize) {
        let id = self.kart.racers[r].mo;
        let mut cmd = match self.kart.racers[r].player {
            Some(p) => self.players[p].cmd,
            None => self.kart.racers[r].cmd,
        };
        if self.kart.racers[r].finished {
            cmd = self.rival_command(r);
            if let Some(p) = self.kart.racers[r].player {
                self.players[p].cmd = cmd;
            }
        }
        self.kart.racers[r].cmd = cmd;
        let clock = self.race_clock();
        let is_player = self.kart.racers[r].player.is_some();
        // 1. before the start
        if clock < 0 {
            let rc = &mut self.kart.racers[r];
            if cmd.forwardmove > 0 {
                rc.throttle_count += 1;
            } else {
                rc.throttle_count = 0;
            }
            rc.prev_buttons = cmd.buttons;
            return;
        }
        if clock == 0 && is_player {
            let c = self.kart.racers[r].throttle_count;
            if (1..=15).contains(&c) {
                self.give_burst(r, 35);
                self.trace(r, "start burst");
            } else if c >= 36 {
                self.kart.racers[r].stall = 18;
                self.trace(r, "stall");
            }
        }
        let on_ground = self.on_ground(id);
        let (slow, spinning_floor) = self.floor_kind(id);
        // spinning floor entry
        if spinning_floor && !self.kart.racers[r].on_spinning {
            self.trace(r, "spinning floor");
            self.start_spin(r);
        }
        self.kart.racers[r].on_spinning = spinning_floor;
        // 2. top speed and acceleration
        let rc = &self.kart.racers[r];
        let mut tsp = self.top_speed(r);
        if slow {
            tsp /= 2;
        }
        let mass = self.mobjinfo[self.mo(id).typ].mass;
        let mut acc = if mass <= 100 {
            3 * UNIT / 8
        } else if mass <= 400 {
            5 * UNIT / 16
        } else {
            UNIT / 4
        };
        if rc.burst != 0 {
            tsp = 26 * UNIT;
            acc = UNIT;
        }
        let throttle = cmd.forwardmove > 0 && rc.stall == 0;
        let brake = cmd.forwardmove < 0;
        let use_pressed = cmd.buttons & BT_USE != 0;
        let fire_edge = cmd.buttons & BT_ATTACK != 0 && self.kart.racers[r].prev_buttons & BT_ATTACK == 0;
        // 3. spin
        if self.kart.racers[r].spin != 0 {
            let m = self.mo_mut(id);
            m.angle = m.angle.wrapping_add(0x1000_0000);
            if on_ground {
                let (f, g) = self.racer_fg(id);
                self.set_fg(id, (f as i64 * 7 / 8) as i32, (g as i64 * 7 / 8) as i32);
            }
        } else {
            // 4. drift
            let f = self.racer_f(id);
            let turn = cmd.angleturn as i32;
            let rc = &mut self.kart.racers[r];
            let mut new_burst = 0;
            if rc.drift != 0 {
                if !use_pressed {
                    if rc.charge >= 80 {
                        new_burst = 40;
                    } else if rc.charge >= 35 {
                        new_burst = 18;
                    }
                    rc.drift = 0;
                    rc.charge = 0;
                } else if f < 6 * UNIT {
                    rc.drift = 0;
                    rc.charge = 0;
                }
            } else if use_pressed && on_ground && f >= 10 * UNIT && turn != 0 {
                rc.drift = if turn > 0 { 1 } else { -1 };
                rc.charge = 0;
            }
            if rc.drift != 0 && on_ground {
                rc.charge += 1;
            }
            let (dd, ch) = (rc.drift, rc.charge);
            if dd != 0 && ch == 1 {
                self.trace(r, &format!("drift start {}", dd));
            }
            if new_burst != 0 {
                self.give_burst(r, new_burst);
                self.trace(r, &format!("drift burst {}", new_burst));
            }
            // 5. steering
            let rc = &self.kart.racers[r];
            let mut q = (f.unsigned_abs() / 8).min(64) as i32;
            if !on_ground {
                q /= 2;
            }
            let steer = if rc.drift != 0 {
                let d = rc.drift;
                let k = (turn * d).clamp(-320, 480);
                d * (480 + k)
            } else {
                turn.clamp(-640, 640)
            };
            let m = self.mo_mut(id);
            m.angle = m.angle.wrapping_add((steer.wrapping_mul(1024).wrapping_mul(q)) as u32);
            // 6. speed
            if on_ground {
                let (mut f, mut g) = self.racer_fg(id);
                if throttle {
                    if f < tsp {
                        f = (f + acc).min(tsp);
                    } else if f > tsp {
                        let dec = if slow { UNIT / 2 } else { UNIT / 8 };
                        f = (f - dec).max(tsp);
                    }
                } else if brake {
                    if f > 0 {
                        f = (f - UNIT).max(0);
                    } else {
                        f = (f - UNIT / 4).max(-6 * UNIT);
                    }
                } else if f > 0 {
                    f = (f - UNIT / 8).max(0);
                } else if f < 0 {
                    f = (f + UNIT / 8).min(0);
                }
                if self.kart.racers[r].drift != 0 {
                    g = (g as i64 * 3 / 4) as i32;
                } else {
                    g /= 4;
                }
                self.set_fg(id, f, g);
            }
            // 7. air
            let rc = &mut self.kart.racers[r];
            if !on_ground {
                rc.air_count += 1;
            } else {
                let landing = rc.air_count >= 18 && throttle;
                rc.air_count = 0;
                if landing {
                    self.give_burst(r, 18);
                    self.trace(r, "landing burst");
                }
            }
            // 8. power
            if fire_edge && self.kart.racers[r].roll == 0 && !self.kart.racers[r].finished {
                self.use_power(r);
            }
        }
        // 9. counters
        let rc = &mut self.kart.racers[r];
        rc.prev_buttons = cmd.buttons;
        for c in [&mut rc.burst, &mut rc.shield, &mut rc.roll, &mut rc.stall, &mut rc.volley] {
            if *c != 0 {
                *c -= 1;
            }
        }
        if rc.spin != 0 {
            rc.spin -= 1;
            if rc.spin == 0 {
                let a = rc.spin_angle;
                self.mo_mut(id).angle = a;
            }
        }
        let rc = &self.kart.racers[r];
        if (rc.volley == 5 || rc.volley == 1) && rc.spin == 0 {
            let sp = self.mobjinfo[MT_PLASMA].speed;
            self.spawn_shot(id, MT_PLASMA, sp);
        }
    }

    // ---------------- rivals ----------------
    fn target_square(&self, from: usize) -> usize {
        let c = &self.kart.course;
        let mut sq = from;
        for _ in 0..4 {
            if c.goal[sq] {
                break;
            }
            let n = c.next[sq];
            if n < 0 {
                break;
            }
            sq = n as usize;
        }
        sq
    }

    pub fn rival_command(&mut self, r: usize) -> TicCmd {
        let id = self.kart.racers[r].mo;
        let ts = self.target_square(self.kart.racers[r].last_square);
        let (tx, ty) = self.kart.course.center_fixed(ts);
        let m = self.mo(id);
        let dir = t().point_to_angle(m.x, m.y, tx, ty);
        let delta = dir.wrapping_sub(m.angle) as i32;
        let f = self.racer_f(id);
        let started = self.race_clock() >= 0;
        let mut cmd = TicCmd::default();
        cmd.angleturn = (delta / 65536).clamp(-640, 640) as i16;
        let deg = |d: f64| (d / 360.0 * 4294967296.0) as i64;
        let ad = (delta as i64).abs();
        cmd.forwardmove = if ad > deg(60.0) && f > 10 * UNIT { -50 } else { 50 };
        let rc = &mut self.kart.racers[r];
        if rc.drift == 0 {
            rc.rival_use = ad >= deg(25.0) && f >= 12 * UNIT;
        } else if ad < deg(8.0) || (delta as i64).signum() == -(rc.drift as i64) {
            rc.rival_use = false;
        } else {
            rc.rival_use = true;
        }
        if rc.rival_use {
            cmd.buttons |= BT_USE;
        }
        // stuck
        if rc.backup > 0 {
            rc.backup -= 1;
            cmd.forwardmove = -50;
            cmd.angleturn = if delta > 0 { -640 } else { 640 };
        } else if started {
            if f < 2 * UNIT {
                rc.stuck_count += 1;
                if rc.stuck_count >= 35 {
                    rc.stuck_count = 0;
                    rc.backup = 24;
                }
            } else {
                rc.stuck_count = 0;
            }
        }
        // fire
        let rc = &self.kart.racers[r];
        if let Some(p) = rc.held {
            if rc.roll == 0 && !rc.finished {
                let prog = rc.progress;
                let me_mo = rc.mo;
                let fire = match p {
                    Power::Seeker | Power::Warp => true,
                    Power::Plasma => self.kart.racers.iter().enumerate().any(|(i, o)| i != r && !o.finished && o.progress > prog && o.progress - prog <= 1024),
                    Power::Slick => self.kart.racers.iter().enumerate().any(|(i, o)| i != r && !o.finished && o.progress < prog && prog - o.progress <= 768),
                    Power::Burst => ad < deg(10.0),
                    Power::Shield => self.kart.seekers.iter().any(|&(s, tg)| {
                        tg == Some(r) && self.mobj_alive(s) && {
                            let sm = self.mo(s);
                            let me = self.mo(me_mo);
                            let dx = (sm.x - me.x) as f64 / 65536.0;
                            let dy = (sm.y - me.y) as f64 / 65536.0;
                            (dx * dx + dy * dy).sqrt() <= 384.0
                        }
                    }),
                } || self.leveltime - rc.held_since >= 350;
                if fire {
                    cmd.buttons |= BT_ATTACK;
                }
            }
        }
        cmd
    }

    /// A test pilot for the local player: the rivals' driving with its own memory.
    pub fn autopilot(&mut self, p: usize, mem: &mut (bool, i32, i32, i32, i64)) -> TicCmd {
        let Some(r) = self.kart.racer_of_player(p) else { return TicCmd::default() };
        let saved = (self.kart.racers[r].rival_use, self.kart.racers[r].stuck_count, self.kart.racers[r].backup);
        let rc = &mut self.kart.racers[r];
        rc.rival_use = mem.0;
        rc.stuck_count = mem.1;
        rc.backup = mem.2;
        let mut cmd = self.rival_command(r);
        let rc = &mut self.kart.racers[r];
        *mem = (rc.rival_use, rc.stuck_count, rc.backup, mem.3, mem.4);
        rc.rival_use = saved.0;
        rc.stuck_count = saved.1;
        rc.backup = saved.2;
        let clock = self.race_clock();
        if clock < 0 {
            cmd.forwardmove = if clock >= -10 { 50 } else { 0 };
            cmd.angleturn = 0;
        }
        // stuck for long: hold use without moving to be rescued
        let prog = self.kart.racers[r].progress;
        if clock >= 0 && !self.kart.racers[r].finished {
            if mem.3 >= 350 {
                cmd = TicCmd::default();
                cmd.buttons = BT_USE;
                mem.3 += 1;
                if mem.3 >= 420 {
                    mem.3 = 0;
                    mem.4 = prog;
                }
            } else if prog <= mem.4 {
                mem.3 += 1;
            } else {
                mem.3 = 0;
                mem.4 = prog;
            }
        } else {
            mem.4 = prog;
        }
        cmd.angleturn = ((cmd.angleturn as i32 + 128) & !255) as i16;
        cmd
    }

    /// Each rival takes its tic, in racer order.
    pub fn rivals_tic(&mut self) {
        for r in 0..self.kart.racers.len() {
            if self.kart.racers[r].rival.is_some() {
                let cmd = self.rival_command(r);
                self.kart.racers[r].cmd = cmd;
                self.racer_tic(r);
            }
        }
    }

    fn update_progress(&mut self) {
        let c = &self.kart.course;
        for rc in self.kart.racers.iter_mut() {
            let d = c.dist.get(rc.last_square).copied().unwrap_or(0).max(0);
            rc.progress = rc.laps as i64 * c.d + c.d - d;
        }
    }

    /// The steps after the thinkers (§4.1).
    pub fn racers_after_thinkers(&mut self) {
        if self.kart.racers.is_empty() {
            return;
        }
        let clock = self.race_clock();
        // countdown sounds
        match clock {
            -105 | -70 | -35 => self.start_sound_full(SFX_STNMOV),
            0 => self.start_sound_full(SFX_GETPOW),
            _ => {}
        }
        let started = clock >= 0;
        for r in 0..self.kart.racers.len() {
            let id = self.kart.racers[r].mo;
            if !self.mobj_alive(id) {
                continue;
            }
            // 1. course square and laps
            let (x, y) = (self.mo(id).x, self.mo(id).y);
            let sq = self.kart.course.index_of(x, y).filter(|&i| self.kart.course.is_course(i));
            if let Some(s) = sq {
                self.kart.racers[r].last_square = s;
                self.kart.racers[r].outside_count = 0;
                if self.kart.course.goal[s] && started {
                    self.lap_end(r);
                }
            } else {
                self.kart.racers[r].outside_count += 1;
            }
            // 2. slicks
            if self.on_ground(id) {
                let (x, y) = (self.mo(id).x, self.mo(id).y);
                let lt = self.leveltime;
                let mut hit = None;
                for (k, &(s, made)) in self.kart.slicks.iter().enumerate() {
                    if !self.mobj_alive(s) {
                        continue;
                    }
                    let sm = self.mo(s);
                    if sm.target == Some(id) && lt - made < 35 {
                        continue;
                    }
                    if (sm.x - x).abs() < 36 * UNIT && (sm.y - y).abs() < 36 * UNIT {
                        hit = Some((k, s));
                        break;
                    }
                }
                if let Some((k, s)) = hit {
                    self.trace(r, "slick hit");
                    self.kart.slicks.remove(k);
                    self.start_sound(Some(s), SFX_SLOP);
                    self.remove_mobj(s);
                    self.start_spin(r);
                }
            }
            // 3. rescue
            let f = self.racer_f(id);
            let rc = &mut self.kart.racers[r];
            let mut rescue = rc.outside_count >= 105;
            let mut why = if rescue { "outside" } else { "" };
            if rc.player.is_some() {
                if rc.cmd.buttons & BT_USE != 0 && f < UNIT {
                    rc.use_slow_count += 1;
                } else {
                    rc.use_slow_count = 0;
                }
                if rc.use_slow_count >= 35 {
                    rescue = true;
                    why = "use";
                }
            } else if started {
                if f < UNIT {
                    rc.slow_count += 1;
                } else {
                    rc.slow_count = 0;
                }
                if rc.slow_count >= 105 {
                    rescue = true;
                    why = "slow";
                }
            }
            // 4. wrong way
            if rc.player.is_some() {
                let ls = rc.last_square;
                let n = self.kart.course.next[ls];
                let mut wrong = false;
                if n >= 0 && f > 2 * UNIT {
                    let (cx, cy) = self.kart.course.center(ls);
                    let (nx, ny) = self.kart.course.center(n as usize);
                    let dir = angle_from_f64((ny - cy).atan2(nx - cx));
                    let diff = (self.mo(id).angle.wrapping_sub(dir) as i32).unsigned_abs();
                    wrong = diff > (ANG90 / 3) * 4;
                }
                let rc = &mut self.kart.racers[r];
                if wrong {
                    rc.wrongway += 1;

                } else {
                    rc.wrongway = 0;
                }
                if rc.wrongway == 35 {
                    self.trace(r, "wrong way 35");
                }
                if self.kart.racers[r].wrongway >= 175 {
                    rescue = true;
                    why = "wrong way";
                }
            }
            if rescue {
                let ls = self.kart.racers[r].last_square;
                if !self.rescue(r, ls, false) {
                    if self.kart.racers[r].rescue_failed == 0 {
                        self.trace(r, "rescue failed");
                    }
                    self.kart.racers[r].rescue_failed = 1;
                } else {
                    self.trace(r, &format!("rescue ({})", why));
                    self.kart.racers[r].rescue_failed = 0;
                    let rc = &mut self.kart.racers[r];
                    rc.outside_count = 0;
                    rc.use_slow_count = 0;
                    rc.slow_count = 0;
                    rc.wrongway = 0;
                }
            }
            // engine sound
            if self.kart.racers[r].player == Some(self.consoleplayer) && self.leveltime % 8 == 0 && f.abs() >= 4 * UNIT {
                self.start_sound(Some(id), SFX_SAWIDL);
            }
        }
        self.update_progress();
        if let Ok(spec) = std::env::var("KART_DUMP") {
            // tic,racer,span
            let v: Vec<i64> = spec.split(',').filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 && v[0] == self.leveltime as i64 {
                let m = self.mo(self.kart.racers[v[1] as usize].mo);
                let c = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
                dump_course(self, &format!("/tmp/course_{}.png", self.leveltime), Some(c), v[2] as f64);
            } else if v.len() == 1 && v[0] == self.leveltime as i64 {
                dump_course(self, &format!("/tmp/course_{}.png", self.leveltime), None, 0.0);
            }
        }
        if TRACE.load(std::sync::atomic::Ordering::Relaxed) && std::env::var("KART_TICS").is_ok() {
            let rc = &self.kart.racers[0];
            let m = self.mo(rc.mo);
            let (f, g) = self.racer_fg(rc.mo);
            self.trace(0, &format!("tic {:.0},{:.0},{:.0} a={:.1} f={:.3} g={:.3} mz={:.2} burst={} stall={} spin={} drift={} charge={} air={} bt={} out={} useslow={} ww={} sq={}",
                m.x as f64 / 65536.0, m.y as f64 / 65536.0, m.z as f64 / 65536.0, m.angle as f64 * 360.0 / 4294967296.0,
                f as f64 / 65536.0, g as f64 / 65536.0, m.momz as f64 / 65536.0, rc.burst, rc.stall, rc.spin, rc.drift, rc.charge, rc.air_count, rc.cmd.buttons, rc.outside_count, rc.use_slow_count, rc.wrongway, rc.last_square));
        }
        if TRACE.load(std::sync::atomic::Ordering::Relaxed) && self.leveltime % 350 == 0 {
            for (i, rc) in self.kart.racers.iter().enumerate() {
                let m = self.mo(rc.mo);
                let (f, _) = self.racer_fg(rc.mo);
                self.trace(i, &format!("pos {:.0},{:.0} f={:.1} sq={} dist={} next={} prog={} out={}", m.x as f64 / 65536.0, m.y as f64 / 65536.0, f as f64 / 65536.0, rc.last_square, self.kart.course.dist[rc.last_square], self.kart.course.next[rc.last_square], rc.progress, rc.outside_count));
            }
        }
        // positions
        let race_over = self.kart.race_over.is_some();
        if !race_over {
            let prev = self.kart.positions.clone();
            let mut order: Vec<usize> = self.kart.finish_order.clone();
            let mut rest: Vec<usize> = prev.iter().copied().filter(|i| !self.kart.racers[*i].finished).collect();
            rest.sort_by(|a, b| self.kart.racers[*b].progress.cmp(&self.kart.racers[*a].progress));
            order.extend(rest);
            for (k, &i) in order.iter().enumerate() {
                self.kart.racers[i].position = k + 1;
            }
            self.kart.positions = order;
        }
        // the end
        if !race_over {
            let all_players = self.kart.racers.iter().filter(|r| r.player.is_some()).all(|r| r.finished);
            let timeout = self.kart.first_finish.map(|t| self.leveltime - t >= 1050).unwrap_or(false);
            if all_players || timeout {
                self.kart.race_over = Some(self.leveltime);
                self.trace(0, "race over");
            }
        } else if self.leveltime - self.kart.race_over.unwrap() >= 140 {
            self.exit_level = true;
        }
    }

    fn lap_end(&mut self, r: usize) {
        let clock = self.race_clock();
        let laps = self.kart.laps;
        let lt = self.leveltime;
        let rc = &mut self.kart.racers[r];
        if rc.finished {
            self.warp_to_grid(r);
            return;
        }
        let lap_time = clock - rc.lap_start;
        rc.best_lap = Some(rc.best_lap.map_or(lap_time, |b| b.min(lap_time)));
        rc.lap_start = clock;
        rc.laps += 1;
        let (l, bl) = (rc.laps, rc.best_lap);
        self.trace(r, &format!("lap {} done, time {} best {:?}", l, lap_time, bl));
        let rc = &mut self.kart.racers[r];
        if rc.laps >= laps {
            rc.finished = true;
            rc.finish_time = clock;
            rc.finish_tic = Some(lt);
            rc.held = None;
            rc.drift = 0;
            rc.charge = 0;
            self.kart.finish_order.push(r);
            if self.kart.first_finish.is_none() {
                self.kart.first_finish = Some(lt);
            }
            let id = self.kart.racers[r].mo;
            self.mo_mut(id).flags &= !(MF_SOLID | MF_SHOOTABLE | MF_PICKUP);
        } else {
            rc.lap_end_tic = Some(lt);
            self.warp_to_grid(r);
        }
    }

    /// Whether the local player qualified (positions 1 to 3).
    pub fn qualified(&self) -> bool {
        match self.kart.racer_of_player(self.consoleplayer) {
            Some(r) => self.kart.racers[r].position <= 3,
            None => false,
        }
    }
}

// ---------------- the course ----------------
pub fn sector_kind(flat_names: &[String], sec: &Sector) -> (bool, bool) {
    let name = flat_names.get(sec.floorpic).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
    let spinning = matches!(sec.special, 4 | 11 | 16);
    let slow = ["nukage", "fwater", "swater", "lava", "blood", "slime"].iter().any(|p| name.starts_with(p)) || matches!(sec.special, 4 | 5 | 7 | 11 | 16);
    (slow, spinning)
}

fn move_cost(c: &Course, from: usize, to: usize, level: &Level, flats: &[String]) -> i64 {
    let diag = (from as i32 % c.cols != to as i32 % c.cols) && (from as i32 / c.cols != to as i32 / c.cols);
    let base = if diag { 45 } else { 32 };
    let (x, y) = c.center_fixed(to);
    let sec = &level.sectors[level.sector_at(x, y)];
    let (slow, spin) = sector_kind(flats, sec);
    base * if spin { 3 } else if slow { 2 } else { 1 }
}

/// Doom's side test with exact integers: 0 front (right), 1 back.
fn side_of(px: i64, py: i64, ax: i64, ay: i64, bx: i64, by: i64) -> i32 {
    let cross = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
    if cross < 0 { 0 } else { 1 }
}

const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

pub fn build_course(g: &Game, start: (f64, f64)) -> Course {
    let level = &g.level;
    let flats = &g.assets.flat_names;
    let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for v in &level.vertexes {
        minx = minx.min(v.x >> 16);
        maxx = maxx.max(v.x >> 16);
        miny = miny.min(v.y >> 16);
        maxy = maxy.max(v.y >> 16);
    }
    let col0 = minx.div_euclid(32);
    let row0 = miny.div_euclid(32);
    let cols = maxx.div_euclid(32) - col0 + 1;
    let rows = maxy.div_euclid(32) - row0 + 1;
    let n = (cols * rows) as usize;
    let mut c = Course { col0, row0, cols, rows, open: vec![false; n], goal: vec![false; n], dist: vec![-1; n], next: vec![-1; n], ..Default::default() };
    let lines: Vec<(i64, i64, i64, i64)> = level.lines.iter().map(|l| ((l.v1.x >> 16) as i64, (l.v1.y >> 16) as i64, (l.v2.x >> 16) as i64, (l.v2.y >> 16) as i64)).collect();
    // open squares: inside test per row
    let sec_at = |x: i64, y: i64| level.sector_at((x as i32) << 16, (y as i32) << 16);
    for r in 0..rows {
        let cy2 = ((r + row0) as i64 * 32 + 16) * 2 + 1; // doubled, +0.5
        let mut cross: Vec<(f64, usize)> = Vec::new();
        for (i, &(x1, y1, x2, y2)) in lines.iter().enumerate() {
            if y1 == y2 {
                continue;
            }
            let (ya, yb) = (2 * y1.min(y2), 2 * y1.max(y2));
            if cy2 < ya || cy2 > yb {
                continue;
            }
            let py = cy2 as f64 / 2.0;
            let x = x1 as f64 + (py - y1 as f64) * (x2 - x1) as f64 / (y2 - y1) as f64;
            cross.push((x, i));
        }
        cross.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
        for col in 0..cols {
            let cx = (col + col0) as i64 * 32 + 16;
            let cy = (r + row0) as i64 * 32 + 16;
            let k = cross.partition_point(|e| e.0 < cx as f64);
            if k >= cross.len() {
                continue;
            }
            let (_, li) = cross[k];
            let (x1, y1, x2, y2) = lines[li];
            // side of (cx, cy+0.5): doubled coordinates
            let s = side_of(2 * cx, 2 * cy + 1, 2 * x1, 2 * y1, 2 * x2, 2 * y2);
            if level.lines[li].sidenum[s as usize] < 0 {
                continue;
            }
            let sec = &level.sectors[sec_at(cx, cy)];
            if sec.ceilingheight - sec.floorheight >= 56 * FRACUNIT {
                c.open[(r * cols + col) as usize] = true;
            }
        }
    }
    // line buckets per square
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, &(x1, y1, x2, y2)) in lines.iter().enumerate() {
        let c0 = (x1.min(x2) as i32).div_euclid(32) - col0;
        let c1 = (x1.max(x2) as i32).div_euclid(32) - col0;
        let r0 = (y1.min(y2) as i32).div_euclid(32) - row0;
        let r1 = (y1.max(y2) as i32).div_euclid(32) - row0;
        for rr in r0.max(0)..=r1.min(rows - 1) {
            for cc in c0.max(0)..=c1.min(cols - 1) {
                buckets[(rr * cols + cc) as usize].push(i);
            }
        }
    }
    let center = |i: usize| -> (i64, i64) { (((i as i32 % cols) + col0) as i64 * 32 + 16, ((i as i32 / cols) + row0) as i64 * 32 + 16) };
    let floor_of = |x: i64, y: i64| level.sectors[sec_at(x, y)].floorheight;
    let ortho_allowed = |a: usize, b: usize| -> bool {
        if !c.open[a] || !c.open[b] {
            return false;
        }
        let (ax, ay) = center(a);
        let (bx, by) = center(b);
        if floor_of(bx, by) - floor_of(ax, ay) > 24 * FRACUNIT {
            return false;
        }
        let mut cand: Vec<usize> = buckets[a].iter().chain(buckets[b].iter()).copied().collect();
        // for diagonal ways, the two other squares too
        let (ca, ra) = (a as i32 % cols, a as i32 / cols);
        let (cb, rb) = (b as i32 % cols, b as i32 / cols);
        if ca != cb && ra != rb {
            cand.extend(buckets[(ra * cols + cb) as usize].iter());
            cand.extend(buckets[(rb * cols + ca) as usize].iter());
        }
        cand.sort_unstable();
        cand.dedup();
        for li in cand {
            let (x1, y1, x2, y2) = lines[li];
            let sa = side_of(ax, ay, x1, y1, x2, y2);
            let sb = side_of(bx, by, x1, y1, x2, y2);
            if sa == sb {
                continue;
            }
            let s1 = side_of(x1, y1, ax, ay, bx, by);
            let s2 = side_of(x2, y2, ax, ay, bx, by);
            if s1 == s2 {
                continue;
            }
            let l = &level.lines[li];
            let (Some(fs), Some(bs)) = (l.frontsector, l.backsector) else { return false };
            if l.sidenum[1] < 0 || l.flags & (ML_BLOCKING | ML_BLOCKMONSTERS) != 0 {
                return false;
            }
            let f = &level.sectors[fs];
            let bk = &level.sectors[bs];
            let open = f.ceilingheight.min(bk.ceilingheight) - f.floorheight.max(bk.floorheight);
            if open < 56 * FRACUNIT {
                return false;
            }
            let (start_sec, dest_sec) = if sa == 0 { (f, bk) } else { (bk, f) };
            if dest_sec.floorheight - start_sec.floorheight > 24 * FRACUNIT {
                return false;
            }
        }
        true
    };
    // allowed moves per square and direction
    let mut allowed = vec![[false; 8]; n];
    let nb = |i: usize, d: usize| -> Option<usize> {
        let (dc, dr) = DIRS[d];
        let cc = i as i32 % cols + dc;
        let rr = i as i32 / cols + dr;
        if cc < 0 || rr < 0 || cc >= cols || rr >= rows {
            None
        } else {
            Some((rr * cols + cc) as usize)
        }
    };
    for i in 0..n {
        if !c.open[i] {
            continue;
        }
        for d in [0, 2, 4, 6] {
            if let Some(j) = nb(i, d) {
                allowed[i][d] = ortho_allowed(i, j);
            }
        }
    }
    for i in 0..n {
        if !c.open[i] {
            continue;
        }
        for d in [1, 3, 5, 7] {
            let Some(j) = nb(i, d) else { continue };
            // both orthogonal moves that make the same corner
            let (d1, d2) = ((d + 7) % 8, (d + 1) % 8);
            let a = allowed[i][d1];
            let b = allowed[i][d2];
            allowed[i][d] = a && b && ortho_allowed(i, j);
        }
    }
    let cost_to = |j: usize, diag: bool| -> i64 {
        let (x, y) = center(j);
        let (slow, spin) = sector_kind(flats, &level.sectors[sec_at(x, y)]);
        (if diag { 45 } else { 32 }) * if spin { 3 } else if slow { 2 } else { 1 }
    };
    // start square
    let (sx, sy) = start;
    let mut best: Option<(i64, usize)> = None;
    for i in 0..n {
        if !c.open[i] {
            continue;
        }
        let (x, y) = center(i);
        let dx = ((x as f64 - sx).abs() * 2.0) as i64;
        let dy = ((y as f64 - sy).abs() * 2.0) as i64;
        let d = if dx < dy { dx + dy - dx / 2 } else { dx + dy - dy / 2 };
        if best.map(|b| d < b.0).unwrap_or(true) {
            best = Some((d, i));
        }
    }
    let start_sq = best.map(|b| b.1).unwrap_or(0);
    c.start = start_sq;
    // reachability from start (forward Dijkstra)
    let mut fwd = vec![i64::MAX; n];
    {
        let mut heap = std::collections::BinaryHeap::new();
        fwd[start_sq] = 0;
        heap.push(std::cmp::Reverse((0i64, start_sq)));
        while let Some(std::cmp::Reverse((d, i))) = heap.pop() {
            if d > fwd[i] {
                continue;
            }
            for k in 0..8 {
                if !allowed[i][k] {
                    continue;
                }
                let j = nb(i, k).unwrap();
                let nd = d + cost_to(j, k % 2 == 1);
                if nd < fwd[j] {
                    fwd[j] = nd;
                    heap.push(std::cmp::Reverse((nd, j)));
                }
            }
        }
    }
    let goal_set = |specials: &[i32], sector_special: bool| -> Vec<usize> {
        let mut v = Vec::new();
        for i in 0..n {
            if !c.open[i] {
                continue;
            }
            let (x, y) = center(i);
            let mut is = sector_special && level.sectors[sec_at(x, y)].special == 11;
            if !is {
                for (li, l) in level.lines.iter().enumerate() {
                    if !specials.contains(&l.special) {
                        continue;
                    }
                    let (x1, y1, x2, y2) = lines[li];
                    let (px, py) = (x as f64, y as f64);
                    let (ax, ay, bx, by) = (x1 as f64, y1 as f64, x2 as f64, y2 as f64);
                    let (dx, dy) = (bx - ax, by - ay);
                    let len2 = dx * dx + dy * dy;
                    let tt = if len2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
                    let (qx, qy) = (ax + tt * dx, ay + tt * dy);
                    if ((px - qx).powi(2) + (py - qy).powi(2)).sqrt() <= 64.0 {
                        is = true;
                        break;
                    }
                }
            }
            if is {
                v.push(i);
            }
        }
        v
    };
    let dists_from = |goals: &[usize]| -> Vec<i64> {
        let mut dist = vec![-1i64; n];
        let mut heap = std::collections::BinaryHeap::new();
        for &gi in goals {
            dist[gi] = 0;
            heap.push(std::cmp::Reverse((0i64, gi)));
        }
        while let Some(std::cmp::Reverse((d, j))) = heap.pop() {
            if d > dist[j] && dist[j] >= 0 {
                continue;
            }
            // predecessors i with an allowed move i -> j
            for k in 0..8 {
                let Some(i) = nb(j, (k + 4) % 8) else { continue };
                if !allowed[i][k] || nb(i, k) != Some(j) {
                    continue;
                }
                let nd = d + cost_to(j, k % 2 == 1);
                if dist[i] < 0 || nd < dist[i] {
                    dist[i] = nd;
                    heap.push(std::cmp::Reverse((nd, i)));
                }
            }
        }
        dist
    };
    let mut goals = goal_set(&[11, 52], true);
    if !goals.iter().any(|&gi| fwd[gi] != i64::MAX) {
        goals = goal_set(&[51, 124], false);
    }
    let mut dist = if goals.iter().any(|&gi| fwd[gi] != i64::MAX) { dists_from(&goals) } else { vec![-1; n] };
    if dist[start_sq] < 2048 {
        let mut far = start_sq;
        let mut fd = -1i64;
        for i in 0..n {
            if fwd[i] != i64::MAX && fwd[i] as i64 > fd {
                fd = fwd[i];
                far = i;
            }
        }
        goals = vec![far];
        dist = dists_from(&goals);
    }
    for &gi in &goals {
        c.goal[gi] = true;
    }
    c.dist = dist;
    for i in 0..n {
        if c.dist[i] < 0 || c.goal[i] {
            continue;
        }
        let mut bestn: Option<(i64, usize)> = None;
        for k in 0..8 {
            if !allowed[i][k] {
                continue;
            }
            let j = nb(i, k).unwrap();
            if c.dist[j] < 0 {
                continue;
            }
            let v = cost_to(j, k % 2 == 1) + c.dist[j];
            if bestn.map(|b| v < b.0).unwrap_or(true) {
                bestn = Some((v, j));
            }
        }
        c.next[i] = bestn.map(|b| b.1 as i32).unwrap_or(-1);
    }
    c.d = c.dist[start_sq].max(0);
    c.valid = c.d >= 256;
    // grid angle
    let mut sq = start_sq;
    for _ in 0..4 {
        if c.goal[sq] || c.next[sq] < 0 {
            break;
        }
        sq = c.next[sq] as usize;
    }
    let (ax, ay) = c.center(start_sq);
    let (bx, by) = c.center(sq);
    c.grid_angle_f = if sq == start_sq { 0.0 } else { (by - ay).atan2(bx - ax) };
    c.grid_angle = angle_from_f64(c.grid_angle_f);
    c.start_x = sx;
    c.start_y = sy;
    c
}

/// Debugging aid: a picture of the course (open squares, distances, lines, racers).
pub fn dump_course(g: &Game, path: &str, center: Option<(f64, f64)>, span: f64) {
    let c = &g.kart.course;
    let (x0, y0, x1, y1) = match center {
        Some((cx, cy)) => (cx - span, cy - span, cx + span, cy + span),
        None => (
            (c.col0 * 32) as f64,
            (c.row0 * 32) as f64,
            ((c.col0 + c.cols) * 32) as f64,
            ((c.row0 + c.rows) * 32) as f64,
        ),
    };
    let w = 1024usize;
    let sc = w as f64 / (x1 - x0).max(y1 - y0);
    let h = ((y1 - y0) * sc) as usize + 1;
    let mut img = vec![0u8; w * h * 3];
    let put = |img: &mut Vec<u8>, x: f64, y: f64, col: [u8; 3]| {
        let px = ((x - x0) * sc) as i64;
        let py = ((y1 - y) * sc) as i64;
        if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
            let i = (py as usize * w + px as usize) * 3;
            img[i..i + 3].copy_from_slice(&col);
        }
    };
    let maxd = c.dist.iter().copied().max().unwrap_or(1).max(1) as f64;
    for i in 0..c.open.len() {
        if !c.open[i] {
            continue;
        }
        let (cx, cy) = c.center(i);
        let col = if c.goal[i] {
            [255, 0, 0]
        } else if c.dist[i] >= 0 {
            let t = c.dist[i] as f64 / maxd;
            [(40.0 + 100.0 * t) as u8, (160.0 - 120.0 * t) as u8, 60]
        } else {
            [50, 50, 50]
        };
        let mut yy = cy - 14.0;
        while yy < cy + 14.0 {
            let mut xx = cx - 14.0;
            while xx < cx + 14.0 {
                put(&mut img, xx, yy, col);
                xx += 1.0 / sc;
            }
            yy += 1.0 / sc;
        }
        if c.next[i] >= 0 {
            let (nx, ny) = c.center(c.next[i] as usize);
            for k in 0..10 {
                let t = k as f64 / 20.0;
                put(&mut img, cx + (nx - cx) * t, cy + (ny - cy) * t, [255, 255, 0]);
            }
        }
    }
    for l in &g.level.lines {
        let (ax, ay, bx, by) = (l.v1.x as f64 / 65536.0, l.v1.y as f64 / 65536.0, l.v2.x as f64 / 65536.0, l.v2.y as f64 / 65536.0);
        let n = (((bx - ax).abs() + (by - ay).abs()) * sc) as usize + 1;
        let col = if l.backsector.is_none() { [255, 255, 255] } else if l.flags & 3 != 0 { [255, 0, 255] } else { [100, 100, 255] };
        for k in 0..=n {
            let t = k as f64 / n as f64;
            put(&mut img, ax + (bx - ax) * t, ay + (by - ay) * t, col);
        }
    }
    for rc in &g.kart.racers {
        let m = g.mo(rc.mo);
        let (mx, my) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
        for a in 0..64 {
            let t = a as f64 / 64.0 * std::f64::consts::TAU;
            put(&mut img, mx + 16.0 * t.cos(), my + 16.0 * t.sin(), if rc.player.is_some() { [0, 255, 255] } else { [255, 128, 0] });
        }
        let an = m.angle as f64 / 4294967296.0 * std::f64::consts::TAU;
        for k in 0..20 {
            put(&mut img, mx + k as f64 * 1.5 * an.cos(), my + k as f64 * 1.5 * an.sin(), [255, 255, 255]);
        }
    }
    let _ = std::fs::write(path, crate::png::encode(w, h, &img));
}

#[cfg(test)]
#[path = "kart_tests.rs"]
pub(crate) mod tests;
