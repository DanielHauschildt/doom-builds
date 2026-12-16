//! Monsters (chapter 06)
use crate::data::*;
use crate::fatal;
use crate::game::*;

const XSPEED: [i32; 8] = [FU, 47000, 0, -47000, -FU, -47000, 0, 47000];
const YSPEED: [i32; 8] = [0, 47000, FU, 47000, 0, -47000, -FU, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const NODIR: i32 = 8;
const RANGE: i32 = 2048 * FU;
const FATSPREAD: u32 = 0x0800_0000;

impl Game {
    pub fn mobj_action(&mut self, m: usize, a: Act) {
        let org = Org::Mobj(m as i32);
        match a {
            Act::Look => self.a_look(m),
            Act::Chase => self.a_chase(m),
            Act::Hoof => {
                self.sound(org, "hoof");
                self.a_chase(m)
            }
            Act::Metal => {
                self.sound(org, "metal");
                self.a_chase(m)
            }
            Act::BabyMetal => {
                self.sound(org, "bspwlk");
                self.a_chase(m)
            }
            Act::FaceTarget => self.face(m),
            Act::PosAttack => {
                if self.target(m).is_none() {
                    return;
                }
                self.face(m);
                let an = self.mobjs[m].angle;
                let slope = self.aim_line_attack(m as i32, an, RANGE);
                self.sound(org, "pistol");
                let an = an.wrapping_add(self.spread(20) as u32);
                let d = self.roll(ZOMBIE_ROLL.0, ZOMBIE_ROLL.1);
                self.line_attack(m, an, RANGE, slope, d);
            }
            Act::SPosAttack => self.shotgun_like(m, SERGEANT_BULLETS_FOR(self.mobjs[m].typ)),
            Act::CPosAttack => self.shotgun_like(m, 1),
            Act::CPosRefire => self.keep_firing(m, 40),
            Act::SpidRefire => self.keep_firing(m, 10),
            Act::TroopAttack => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                if self.melee_range(m) {
                    self.sound(org, "claw");
                    let d = self.roll(IMP_ROLL.0, IMP_ROLL.1);
                    self.damage_mobj(t, m as i32, m as i32, d);
                    return;
                }
                self.spawn_missile(m, t as i32, 31);
            }
            Act::SargAttack => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                if self.melee_range(m) {
                    let d = self.roll(10, 4);
                    self.damage_mobj(t, m as i32, m as i32, d);
                }
            }
            Act::HeadAttack => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                if self.melee_range(m) {
                    let d = self.roll(6, 10);
                    self.damage_mobj(t, m as i32, m as i32, d);
                    return;
                }
                self.spawn_missile(m, t as i32, 32);
            }
            Act::BruisAttack => {
                let Some(t) = self.target(m) else { return };
                if self.melee_range(m) {
                    self.sound(org, "claw");
                    let d = self.roll(8, 10);
                    self.damage_mobj(t, m as i32, m as i32, d);
                    return;
                }
                self.spawn_missile(m, t as i32, 16);
            }
            Act::CyberAttack => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                self.spawn_missile(m, t as i32, 33);
            }
            Act::BspiAttack => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                self.spawn_missile(m, t as i32, 36);
            }
            Act::SkelWhoosh => {
                if self.target(m).is_some() {
                    self.face(m);
                    self.sound(org, "skeswg");
                }
            }
            Act::SkelFist => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                if self.melee_range(m) {
                    let d = self.roll(10, 6);
                    self.sound(org, "skepch");
                    self.damage_mobj(t, m as i32, m as i32, d);
                }
            }
            Act::SkelMissile => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                self.mobjs[m].z += 16 * FU;
                let n = self.spawn_missile(m, t as i32, 6);
                self.mobjs[m].z -= 16 * FU;
                let mo = &mut self.mobjs[n];
                mo.x = mo.x.wrapping_add(mo.momx);
                mo.y = mo.y.wrapping_add(mo.momy);
                mo.tracer = t as i32;
            }
            Act::Tracer => self.a_tracer(m),
            Act::FatRaise => {
                self.face(m);
                self.sound(org, "manatk");
            }
            Act::FatAttack1 => {
                self.face(m);
                let mo = &mut self.mobjs[m];
                mo.angle = mo.angle.wrapping_add(FATSPREAD);
                self.fat_shot(m, 0);
                self.fat_shot(m, FATSPREAD);
            }
            Act::FatAttack2 => {
                self.face(m);
                let mo = &mut self.mobjs[m];
                mo.angle = mo.angle.wrapping_sub(FATSPREAD);
                self.fat_shot(m, 0);
                self.fat_shot(m, 0u32.wrapping_sub(FATSPREAD * 2));
            }
            Act::FatAttack3 => {
                self.face(m);
                self.fat_shot(m, 0u32.wrapping_sub(FATSPREAD / 2));
                self.fat_shot(m, FATSPREAD / 2);
            }
            Act::SkullAttack => self.skull_attack(m),
            Act::PainAttack => {
                if self.target(m).is_some() {
                    self.face(m);
                    let a = self.mobjs[m].angle;
                    self.pain_shoot(m, a);
                }
            }
            Act::PainDie => {
                self.mobjs[m].flags &= !MF_SOLID;
                let a = self.mobjs[m].angle;
                self.pain_shoot(m, a.wrapping_add(ANG90));
                self.pain_shoot(m, a.wrapping_add(ANG180));
                self.pain_shoot(m, a.wrapping_add(ANG270));
            }
            Act::VileChase => self.a_vile_chase(m),
            Act::VileStart => self.sound(org, "vilatk"),
            Act::VileTarget => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                let (tx, tz) = (self.mobjs[t].x, self.mobjs[t].z);
                let f = self.spawn_mobj(tx, tx, tz, 4);
                self.mobjs[m].tracer = f as i32;
                self.mobjs[f].target = m as i32;
                self.mobjs[f].tracer = t as i32;
                self.a_fire(f);
            }
            Act::VileAttack => {
                let Some(t) = self.target(m) else { return };
                self.face(m);
                if !self.check_sight(m, t) {
                    return;
                }
                self.sound(org, "barexp");
                self.damage_mobj(t, m as i32, m as i32, 20);
                let mass = self.info(t).mass;
                self.mobjs[t].momz = (1000 * FU) / mass;
                let a = self.mobjs[m].angle;
                let f = self.mobjs[m].tracer;
                if f == NONE {
                    return;
                }
                let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
                let fm = &mut self.mobjs[f as usize];
                fm.x = tx.wrapping_sub(fmul(24 * FU, cosa(a)));
                fm.y = ty.wrapping_sub(fmul(24 * FU, sina(a)));
                self.radius_attack(f as usize, m as i32, 70);
            }
            Act::StartFire => {
                self.sound(org, "flamst");
                self.a_fire(m)
            }
            Act::FireCrackle => {
                self.sound(org, "flame");
                self.a_fire(m)
            }
            Act::Fire => self.a_fire(m),
            Act::Pain => {
                let s = self.info(m).painsound;
                if s != 0 {
                    self.start_sound(org, s)
                }
            }
            Act::Fall => self.mobjs[m].flags &= !MF_SOLID,
            Act::Scream => {
                let s = match self.info(m).deathsound {
                    0 => return,
                    59..=61 => 59 + self.rnd() % 3,
                    62 | 63 => 62 + self.rnd() % 2,
                    s => s,
                };
                let full = matches!(self.mobjs[m].typ, 19 | 21);
                self.start_sound(if full { Org::Nowhere } else { org }, s);
            }
            Act::XScream => self.sound(org, "slop"),
            Act::PlayerScream => {
                let s = if self.doom2() && self.mobjs[m].health < -50 { "pdiehi" } else { "pldeth" };
                self.sound(org, s);
            }
            Act::Explode => {
                let t = self.mobjs[m].target;
                self.radius_attack(m, t, BLAST);
            }
            Act::BossDeath => self.a_boss_death(m),
            Act::KeenDie => {
                self.mobjs[m].flags &= !MF_SOLID;
                if self.others_alive(m) {
                    return;
                }
                self.do_door(666, 3);
            }
            Act::BrainAwake => {
                self.braintargets = self.objects().filter(|&i| self.mobjs[i].typ == 27).map(|i| i as i32).collect();
                self.braintargeton = 0;
                self.sound(Org::Nowhere, "bossit");
            }
            Act::BrainPain => self.sound(Org::Nowhere, "bospn"),
            Act::BrainScream => {
                let (bx, by) = (self.mobjs[m].x, self.mobjs[m].y);
                let mut x = bx.wrapping_sub(196 * FU);
                while x < bx.wrapping_add(320 * FU) {
                    self.brain_boom(x, by.wrapping_sub(320 * FU));
                    x = x.wrapping_add(8 * FU);
                }
                self.sound(Org::Nowhere, "bosdth");
            }
            Act::BrainExplode => {
                let s = self.spread(11);
                let (x, y) = (self.mobjs[m].x.wrapping_add(s), self.mobjs[m].y);
                self.brain_boom(x, y);
            }
            Act::BrainDie => self.exit_level(),
            Act::BrainSpit => self.a_brain_spit(m),
            Act::SpawnSound => {
                self.sound(org, "boscub");
                self.a_spawn_fly(m)
            }
            Act::SpawnFly => self.a_spawn_fly(m),
            Act::BFGSpray => self.a_bfg_spray(m),
            _ => {}
        }
    }
    /// All existing objects in order of creation
    pub fn objects(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.mobjs.len()).filter(|&i| !self.mobjs[i].removed)
    }
    fn target(&self, m: usize) -> Option<usize> {
        let t = self.mobjs[m].target;
        (t >= 0).then_some(t as usize)
    }

    // ------------------------------------------------------------ hearing (§1)
    pub fn noise_alert(&mut self, target: usize, emitter: usize) {
        self.validcount += 1;
        let s = self.mobjs[emitter].sector;
        self.recursive_sound(s, 0, target as i32);
    }
    fn recursive_sound(&mut self, s: usize, blocks: i32, target: i32) {
        let vc = self.validcount;
        let sec = &mut self.l.sectors[s];
        if sec.valid == vc && sec.soundtraversed <= blocks + 1 {
            return;
        }
        sec.valid = vc;
        sec.soundtraversed = blocks + 1;
        sec.soundtarget = target;
        let (f, n) = (sec.first, sec.count);
        for k in f..f + n {
            let li = self.l.seclines[k];
            let l = self.l.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.line_opening(li);
            if self.openrange <= 0 {
                continue;
            }
            let other = if l.front == s as i32 { l.back } else { l.front } as usize;
            if l.flags & ML_SOUNDBLOCK != 0 {
                if blocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, blocks, target);
            }
        }
    }

    // ------------------------------------------------------------ waking (§2)
    fn a_look(&mut self, m: usize) {
        self.mobjs[m].threshold = 0;
        let t = self.l.sectors[self.mobjs[m].sector].soundtarget;
        let mut wake = false;
        if t >= 0 && self.mobjs[t as usize].flags & MF_SHOOTABLE != 0 {
            self.mobjs[m].target = t;
            wake = self.mobjs[m].flags & MF_AMBUSH == 0 || self.check_sight(m, t as usize);
        }
        if !wake && !self.look_for_players(m, false) {
            return;
        }
        let info = self.info(m);
        let (ss, see) = (info.seesound, info.seestate);
        if ss != 0 {
            let s = match ss {
                36..=38 => 36 + self.rnd() % 3,
                39 | 40 => 39 + self.rnd() % 2,
                s => s,
            };
            let full = matches!(self.mobjs[m].typ, 19 | 21);
            self.start_sound(if full { Org::Nowhere } else { Org::Mobj(m as i32) }, s);
        }
        self.set_state(m, see);
    }
    pub fn look_for_players(&mut self, m: usize, around: bool) -> bool {
        let mut c = 0;
        let stop = (self.mobjs[m].lastlook - 1) & 3;
        loop {
            let i = self.mobjs[m].lastlook as usize;
            'slot: {
                if !self.playeringame[i] {
                    break 'slot;
                }
                if c == 2 || i as i32 == stop {
                    return false;
                }
                c += 1;
                let mo = self.players[i].mo;
                if self.players[i].health <= 0 || mo < 0 || !self.check_sight(m, mo as usize) {
                    break 'slot;
                }
                if !around {
                    let (a, b) = (&self.mobjs[m], &self.mobjs[mo as usize]);
                    let an = angle_to(a.x, a.y, b.x, b.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 && aprox(b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y)) > 64 * FU {
                        break 'slot;
                    }
                }
                self.mobjs[m].target = mo;
                return true;
            }
            self.mobjs[m].lastlook = (self.mobjs[m].lastlook + 1) & 3;
        }
    }

    // ------------------------------------------------------------ reach (§3)
    fn melee_range(&mut self, m: usize) -> bool {
        let Some(t) = self.target(m) else { return false };
        let (a, b) = (&self.mobjs[m], &self.mobjs[t]);
        let dist = aprox(b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y));
        if dist >= 44 * FU + self.info(t).radius {
            return false;
        }
        self.check_sight(m, t)
    }
    fn missile_range(&mut self, m: usize) -> bool {
        let Some(t) = self.target(m) else { return false };
        if !self.check_sight(m, t) {
            return false;
        }
        if self.mobjs[m].flags & MF_JUSTHIT != 0 {
            self.mobjs[m].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.mobjs[m].reaction != 0 {
            return false;
        }
        let (a, b) = (&self.mobjs[m], &self.mobjs[t]);
        let mut dist = aprox(a.x.wrapping_sub(b.x), a.y.wrapping_sub(b.y)).wrapping_sub(64 * FU);
        if self.info(m).meleestate == 0 {
            dist = dist.wrapping_sub(128 * FU);
        }
        dist >>= 16;
        match self.mobjs[m].typ {
            3 if dist > 896 => return false,
            5 => {
                if dist < 196 {
                    return false;
                }
                dist >>= 1;
            }
            21 | 19 | 18 => dist >>= 1,
            _ => {}
        }
        dist = dist.min(RELUCTANCE_CAP);
        if self.mobjs[m].typ == 21 {
            dist = dist.min(160);
        }
        self.rnd() >= dist
    }

    // ------------------------------------------------------------ walking (§4)
    fn step(&mut self, m: usize) -> bool {
        let mo = &self.mobjs[m];
        if mo.movedir == NODIR {
            return false;
        }
        if !(0..8).contains(&mo.movedir) {
            fatal("Weird actor->movedir!");
        }
        let sp = self.info(m).speed;
        let x = mo.x.wrapping_add(sp.wrapping_mul(XSPEED[mo.movedir as usize]));
        let y = mo.y.wrapping_add(sp.wrapping_mul(YSPEED[mo.movedir as usize]));
        if !self.try_move(m, x, y) {
            let mo = &mut self.mobjs[m];
            if mo.flags & MF_FLOAT != 0 && self.floatok {
                if mo.z < self.tmfloorz {
                    mo.z += 4 * FU;
                } else {
                    mo.z -= 4 * FU;
                }
                mo.flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit <= 0 {
                return false;
            }
            mo.movedir = NODIR;
            let mut good = false;
            while self.numspechit > 0 {
                self.numspechit -= 1;
                let li = self.spechit[self.numspechit as usize];
                if self.use_special(m, li, 0) {
                    good = true;
                }
            }
            self.numspechit = -1;
            return good;
        }
        let mo = &mut self.mobjs[m];
        mo.flags &= !MF_INFLOAT;
        if mo.flags & MF_FLOAT == 0 {
            mo.z = mo.floorz;
        }
        true
    }
    fn try_dir(&mut self, m: usize, dir: i32) -> bool {
        self.mobjs[m].movedir = dir;
        if !self.step(m) {
            return false;
        }
        self.mobjs[m].movecount = self.rnd() % STEP_COUNT_MOD;
        true
    }
    fn new_chase_dir(&mut self, m: usize) {
        let Some(t) = self.target(m) else { fatal("P_NewChaseDir: called with no target") };
        let old = self.mobjs[m].movedir;
        let back = OPPOSITE[old as usize];
        let (a, b) = (&self.mobjs[m], &self.mobjs[t]);
        let (dx, dy) = (b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y));
        let mut d1 = if dx > 10 * FU {
            0
        } else if dx < -10 * FU {
            4
        } else {
            NODIR
        };
        let mut d2 = if dy < -10 * FU {
            6
        } else if dy > 10 * FU {
            2
        } else {
            NODIR
        };
        if d1 != NODIR && d2 != NODIR {
            let diag = match (d1, d2) {
                (0, 2) => 1,
                (4, 2) => 3,
                (4, _) => 5,
                _ => 7,
            };
            if diag != back && self.try_dir(m, diag) {
                return;
            }
        }
        if self.rnd() > DIR_SWAP || dy.wrapping_abs() > dx.wrapping_abs() {
            std::mem::swap(&mut d1, &mut d2);
        }
        for d in [d1, d2] {
            if d != NODIR && d != back && self.try_dir(m, d) {
                return;
            }
        }
        if old != NODIR && self.try_dir(m, old) {
            return;
        }
        if self.rnd() & 1 != 0 {
            for d in 0..8 {
                if d != back && self.try_dir(m, d) {
                    return;
                }
            }
        } else {
            for d in (0..8).rev() {
                if d != back && self.try_dir(m, d) {
                    return;
                }
            }
        }
        if back != NODIR && self.try_dir(m, back) {
            return;
        }
        self.mobjs[m].movedir = NODIR;
    }

    // ------------------------------------------------------------ chasing (§5)
    fn a_chase(&mut self, m: usize) {
        let mo = &self.mobjs[m];
        let t_dead = mo.target < 0 || self.mobjs[mo.target as usize].health <= 0;
        let mo = &mut self.mobjs[m];
        if mo.reaction != 0 {
            mo.reaction -= 1;
        }
        if mo.threshold != 0 {
            if t_dead {
                mo.threshold = 0;
            } else {
                mo.threshold -= 1;
            }
        }
        if mo.movedir < 8 {
            mo.angle &= 7 << 29;
            let d = mo.angle.wrapping_sub((mo.movedir as u32) << 29) as i32;
            if d > 0 {
                mo.angle = mo.angle.wrapping_sub(ANG45);
            } else if d < 0 {
                mo.angle = mo.angle.wrapping_add(ANG45);
            }
        }
        let t = mo.target;
        if t < 0 || self.mobjs[t as usize].flags & MF_SHOOTABLE == 0 {
            if self.look_for_players(m, true) {
                return;
            }
            let s = self.info(m).spawnstate;
            self.set_state(m, s);
            return;
        }
        let fast = self.skill == 4 || self.fastparm;
        if self.mobjs[m].flags & MF_JUSTATTACKED != 0 {
            self.mobjs[m].flags &= !MF_JUSTATTACKED;
            if !fast {
                self.new_chase_dir(m);
            }
            return;
        }
        let (melee, missile, atk, active) = {
            let i = self.info(m);
            (i.meleestate, i.missilestate, i.attacksound, i.activesound)
        };
        if melee != 0 && self.melee_range(m) {
            if atk != 0 {
                self.start_sound(Org::Mobj(m as i32), atk);
            }
            self.set_state(m, melee);
            return;
        }
        if missile != 0 && (fast || self.mobjs[m].movecount == 0) && self.missile_range(m) {
            self.set_state(m, missile);
            self.mobjs[m].flags |= MF_JUSTATTACKED;
            return;
        }
        if self.netgame && self.mobjs[m].threshold == 0 && !self.check_sight(m, t as usize) && self.look_for_players(m, true) {
            return;
        }
        self.mobjs[m].movecount -= 1;
        if self.mobjs[m].movecount < 0 || !self.step(m) {
            self.new_chase_dir(m);
        }
        if active != 0 && self.rnd() < 3 {
            self.start_sound(Org::Mobj(m as i32), active);
        }
    }

    // ------------------------------------------------------------ attacks (§6)
    fn face(&mut self, m: usize) {
        let Some(t) = self.target(m) else { return };
        self.mobjs[m].flags &= !MF_AMBUSH;
        let (a, b) = (&self.mobjs[m], &self.mobjs[t]);
        let an = angle_to(a.x, a.y, b.x, b.y);
        let sh = b.flags & MF_SHADOW != 0;
        self.mobjs[m].angle = an;
        if sh {
            let s = self.spread(21);
            self.mobjs[m].angle = an.wrapping_add(s as u32);
        }
    }
    fn shotgun_like(&mut self, m: usize, n: i32) {
        if self.target(m).is_none() {
            return;
        }
        self.sound(Org::Mobj(m as i32), "shotgn");
        self.face(m);
        let base = self.mobjs[m].angle;
        let slope = self.aim_line_attack(m as i32, base, RANGE);
        for _ in 0..n {
            let an = base.wrapping_add(self.spread(20) as u32);
            let d = self.roll(5, 3);
            self.line_attack(m, an, RANGE, slope, d);
        }
    }
    fn keep_firing(&mut self, m: usize, limit: i32) {
        self.face(m);
        if self.rnd() < limit {
            return;
        }
        let ok = match self.target(m) {
            Some(t) => self.mobjs[t].health > 0 && self.check_sight(m, t),
            None => false,
        };
        if !ok {
            let s = self.info(m).seestate;
            self.set_state(m, s);
        }
    }
    fn a_tracer(&mut self, m: usize) {
        if self.gametic & 3 != 0 {
            return;
        }
        let (x, y, z, mx, my) = {
            let o = &self.mobjs[m];
            (o.x, o.y, o.z, o.momx, o.momy)
        };
        self.spawn_puff(x, y, z);
        let s = self.spawn_mobj(x.wrapping_sub(mx), y.wrapping_sub(my), z, 7);
        self.mobjs[s].momz = FU;
        self.shorten(s);
        let d = self.mobjs[m].tracer;
        if d < 0 || self.mobjs[d as usize].health <= 0 {
            return;
        }
        let (dx, dy, dz) = {
            let o = &self.mobjs[d as usize];
            (o.x, o.y, o.z)
        };
        let sp = self.info(m).speed;
        let mo = &mut self.mobjs[m];
        let exact = angle_to(mo.x, mo.y, dx, dy);
        const T: u32 = 0x0C00_0000;
        if exact != mo.angle {
            if exact.wrapping_sub(mo.angle) > ANG180 {
                mo.angle = mo.angle.wrapping_sub(T);
                if exact.wrapping_sub(mo.angle) < ANG180 {
                    mo.angle = exact;
                }
            } else {
                mo.angle = mo.angle.wrapping_add(T);
                if exact.wrapping_sub(mo.angle) > ANG180 {
                    mo.angle = exact;
                }
            }
        }
        mo.momx = fmul(sp, cosa(mo.angle));
        mo.momy = fmul(sp, sina(mo.angle));
        let dist = (aprox(dx.wrapping_sub(mo.x), dy.wrapping_sub(mo.y)) / sp).max(1);
        let slope = dz.wrapping_add(40 * FU).wrapping_sub(mo.z) / dist;
        if slope < mo.momz {
            mo.momz -= FU / 8;
        } else {
            mo.momz += FU / 8;
        }
    }
    fn fat_shot(&mut self, m: usize, turn: u32) {
        let t = self.mobjs[m].target;
        let n = self.spawn_missile(m, t, 9);
        if turn != 0 {
            let sp = self.d.things[9].speed;
            let mo = &mut self.mobjs[n];
            mo.angle = mo.angle.wrapping_add(turn);
            mo.momx = fmul(sp, cosa(mo.angle));
            mo.momy = fmul(sp, sina(mo.angle));
        }
    }
    fn skull_attack(&mut self, m: usize) {
        let Some(t) = self.target(m) else { return };
        self.mobjs[m].flags |= MF_SKULLFLY;
        let s = self.info(m).attacksound;
        self.start_sound(Org::Mobj(m as i32), s);
        self.face(m);
        let (dx, dy, dz, dh) = {
            let o = &self.mobjs[t];
            (o.x, o.y, o.z, o.height)
        };
        const SP: i32 = 20 * FU;
        let mo = &mut self.mobjs[m];
        mo.momx = fmul(SP, cosa(mo.angle));
        mo.momy = fmul(SP, sina(mo.angle));
        let dist = (aprox(dx.wrapping_sub(mo.x), dy.wrapping_sub(mo.y)) / SP).max(1);
        mo.momz = dz.wrapping_add(dh >> 1).wrapping_sub(mo.z) / dist;
    }
    fn pain_shoot(&mut self, m: usize, an: u32) {
        if self.objects().filter(|&i| self.mobjs[i].typ == 18).count() > 20 {
            return;
        }
        let pre = 4 * FU + 3 * (self.info(m).radius + self.d.things[18].radius) / 2;
        let mo = &self.mobjs[m];
        let (x, y, z, t) =
            (mo.x.wrapping_add(fmul(pre, cosa(an))), mo.y.wrapping_add(fmul(pre, sina(an))), mo.z.wrapping_add(8 * FU), mo.target);
        let n = self.spawn_mobj(x, y, z, 18);
        if !self.try_move(n, x, y) {
            self.damage_mobj(n, m as i32, m as i32, 10000);
            return;
        }
        self.mobjs[n].target = t;
        self.skull_attack(n);
    }
    fn a_vile_chase(&mut self, m: usize) {
        let mo = &self.mobjs[m];
        if mo.movedir != NODIR {
            let sp = self.info(m).speed;
            let tx = mo.x.wrapping_add(sp.wrapping_mul(XSPEED[mo.movedir as usize]));
            let ty = mo.y.wrapping_add(sp.wrapping_mul(YSPEED[mo.movedir as usize]));
            let r = 64 * FU;
            let xl = tx.wrapping_sub(self.l.bmorgx).wrapping_sub(r) >> 23;
            let xh = tx.wrapping_sub(self.l.bmorgx).wrapping_add(r) >> 23;
            let yl = ty.wrapping_sub(self.l.bmorgy).wrapping_sub(r) >> 23;
            let yh = ty.wrapping_sub(self.l.bmorgy).wrapping_add(r) >> 23;
            let vr = self.d.things[3].radius;
            for bx in xl..=xh {
                for by in yl..=yh {
                    let mut found = NONE;
                    self.things_in_cell(bx, by, |g, c| {
                        let co = &g.mobjs[c];
                        if co.flags & MF_CORPSE == 0 || co.tics != -1 || g.info(c).raisestate == 0 {
                            return true;
                        }
                        let md = g.info(c).radius + vr;
                        if co.x.wrapping_sub(tx).wrapping_abs() > md || co.y.wrapping_sub(ty).wrapping_abs() > md {
                            return true;
                        }
                        let (cx, cy) = (co.x, co.y);
                        let co = &mut g.mobjs[c];
                        co.momx = 0;
                        co.momy = 0;
                        co.height <<= 2;
                        let ok = g.check_position(c, cx, cy);
                        g.mobjs[c].height >>= 2;
                        if ok {
                            found = c as i32;
                        }
                        !ok
                    });
                    if found != NONE {
                        let c = found as usize;
                        let t = self.mobjs[m].target;
                        self.mobjs[m].target = found;
                        self.face(m);
                        self.mobjs[m].target = t;
                        self.set_state(m, 266);
                        self.sound(Org::Mobj(found), "slop");
                        let (rs, fl, h) = {
                            let i = self.info(c);
                            (i.raisestate, i.flags, i.health)
                        };
                        self.set_state(c, rs);
                        let co = &mut self.mobjs[c];
                        co.height <<= 2;
                        co.flags = fl;
                        co.health = h;
                        co.target = NONE;
                        return;
                    }
                }
            }
        }
        self.a_chase(m);
    }
    fn a_fire(&mut self, m: usize) {
        let (d, t) = (self.mobjs[m].tracer, self.mobjs[m].target);
        if d < 0 || t < 0 || !self.check_sight(t as usize, d as usize) {
            return;
        }
        let (dx, dy, dz, an) = {
            let o = &self.mobjs[d as usize];
            (o.x, o.y, o.z, o.angle)
        };
        self.unset_position(m);
        let mo = &mut self.mobjs[m];
        mo.x = dx.wrapping_add(fmul(24 * FU, cosa(an)));
        mo.y = dy.wrapping_add(fmul(24 * FU, sina(an)));
        mo.z = dz;
        self.set_position(m);
    }

    // ------------------------------------------------------------ last boss (§7.1)
    fn others_alive(&self, m: usize) -> bool {
        let t = self.mobjs[m].typ;
        self.objects().any(|i| i != m && self.mobjs[i].typ == t && self.mobjs[i].health > 0)
    }
    fn a_boss_death(&mut self, m: usize) {
        let t = self.mobjs[m].typ;
        if self.doom2() {
            if self.map != 7 || (t != 8 && t != 20) {
                return;
            }
        } else if self.ultimate {
            let ok = match (self.episode, self.map) {
                (1, 8) => t == 15,
                (2, 8) => t == 21,
                (3, 8) => t == 19,
                (4, 6) => t == 21,
                (4, 8) => t == 19,
                (1..=4, _) => false,
                (_, 8) => true,
                _ => false,
            };
            if !ok {
                return;
            }
        } else if self.map != 8 || (t == 15 && self.episode != 1) {
            return;
        }
        if !(0..4).any(|i| self.playeringame[i] && self.players[i].health > 0) {
            return;
        }
        if self.others_alive(m) {
            return;
        }
        if self.doom2() {
            if t == 8 {
                self.do_floor(666, None, 1);
            } else {
                self.do_floor(667, None, 5);
            }
            return;
        }
        match (self.episode, self.map) {
            (1, _) => {
                self.do_floor(666, None, 1);
            }
            (4, 6) => {
                self.do_door(666, 6);
            }
            (4, 8) => {
                self.do_floor(666, None, 1);
            }
            _ => self.exit_level(),
        }
    }

    // ------------------------------------------------------------ Icon of Sin (§8)
    fn brain_boom(&mut self, x: i32, y: i32) {
        let z = 128 + self.rnd() * 2 * FU;
        let n = self.spawn_mobj(x, y, z, 33);
        let r = self.rnd();
        self.mobjs[n].momz = r * 512;
        self.set_state(n, 799);
        let r = self.rnd() & 7;
        let mo = &mut self.mobjs[n];
        mo.tics -= r;
        if mo.tics < 1 {
            mo.tics = 1;
        }
    }
    fn a_brain_spit(&mut self, m: usize) {
        self.brain_easy ^= 1;
        if self.skill <= 1 && self.brain_easy == 0 {
            return;
        }
        if self.braintargets.is_empty() {
            return;
        }
        let t = self.braintargets[self.braintargeton];
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();
        let n = self.spawn_missile(m, t, 28);
        let (ty, my) = (self.mobjs[t as usize].y, self.mobjs[m].y);
        let tics = self.d.states[self.mobjs[n].state as usize].tics;
        let mo = &mut self.mobjs[n];
        mo.target = t;
        mo.reaction = if mo.momy != 0 { ty.wrapping_sub(my).wrapping_div(mo.momy) / tics } else { 0 };
        self.sound(Org::Nowhere, "bospit");
    }
    fn a_spawn_fly(&mut self, m: usize) {
        self.mobjs[m].reaction -= 1;
        if self.mobjs[m].reaction != 0 {
            return;
        }
        let t = self.mobjs[m].target;
        let (x, y, z) = if t >= 0 {
            let o = &self.mobjs[t as usize];
            (o.x, o.y, o.z)
        } else {
            (0, 0, 0)
        };
        let f = self.spawn_mobj(x, y, z, 29);
        self.sound(Org::Mobj(f as i32), "telept");
        let typ = match self.rnd() {
            0..=49 => 11,
            50..=89 => 12,
            90..=119 => 13,
            120..=129 => 22,
            130..=159 => 14,
            160..=161 => 3,
            162..=171 => 5,
            172..=191 => 20,
            192..=221 => 8,
            222..=245 => 17,
            _ => 15,
        };
        let n = self.spawn_mobj(x, y, z, typ);
        if self.look_for_players(n, true) {
            let s = self.info(n).seestate;
            self.set_state(n, s);
        }
        let (nx, ny) = (self.mobjs[n].x, self.mobjs[n].y);
        self.teleport_move(n, nx, ny);
        self.remove_mobj(m);
    }
}
/// The shotgun guy's bullets; the mastermind shares the action but keeps its 3 (§6.2)
#[allow(non_snake_case)]
fn SERGEANT_BULLETS_FOR(typ: i32) -> i32 {
    if typ == 19 {
        3
    } else {
        SERGEANT_BULLETS
    }
}
