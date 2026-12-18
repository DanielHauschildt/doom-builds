//! The Horde variant (VARIANT.md): after the exit is reached, six waves of monsters.
use super::fixed::*;
use super::info::{mf, mt};
use super::level::*;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HordeState {
    #[default]
    NotBegun,
    Pause,
    Wave,
    Won,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
}

#[derive(Clone, Debug, Default)]
pub struct Horde {
    pub state: HordeState,
    pub secret: bool,
    pub wave: i32,
    /// monsters of the wave's list that have left it
    pub arrived: usize,
    pub list: Vec<usize>,
    pub countdown: i32,
    pub timer: i32,
    pub next_spot: usize,
    pub spots: Vec<Spot>,
    /// monsters left, for the screen (§6)
    pub left: i32,
}

const WAVES_DOOM2: [&[(usize, i32)]; 6] = [
    &[(mt::POSSESSED, 3), (mt::SHOTGUY, 3), (mt::TROOP, 3)],
    &[(mt::SHOTGUY, 3), (mt::CHAINGUY, 2), (mt::TROOP, 4), (mt::SERGEANT, 2)],
    &[(mt::CHAINGUY, 2), (mt::TROOP, 4), (mt::SERGEANT, 3), (mt::HEAD, 2), (mt::KNIGHT, 1)],
    &[(mt::CHAINGUY, 2), (mt::TROOP, 3), (mt::SHADOWS, 2), (mt::HEAD, 2), (mt::UNDEAD, 2), (mt::KNIGHT, 2)],
    &[(mt::CHAINGUY, 2), (mt::UNDEAD, 2), (mt::HEAD, 2), (mt::PAIN, 1), (mt::KNIGHT, 2), (mt::FATSO, 1), (mt::BABY, 1)],
    &[(mt::UNDEAD, 3), (mt::FATSO, 2), (mt::BABY, 1), (mt::PAIN, 1), (mt::BRUISER, 2), (mt::VILE, 1)],
];

const WAVES_DOOM1: [&[(usize, i32)]; 6] = [
    &[(mt::POSSESSED, 4), (mt::TROOP, 2)],
    &[(mt::POSSESSED, 3), (mt::SHOTGUY, 3), (mt::TROOP, 3)],
    &[(mt::SHOTGUY, 2), (mt::TROOP, 4), (mt::SERGEANT, 3), (mt::SKULL, 2)],
    &[(mt::SHOTGUY, 3), (mt::TROOP, 4), (mt::SERGEANT, 2), (mt::SHADOWS, 2), (mt::HEAD, 2)],
    &[(mt::TROOP, 4), (mt::SHADOWS, 3), (mt::HEAD, 3), (mt::SKULL, 3), (mt::BRUISER, 1)],
    &[(mt::SHOTGUY, 4), (mt::TROOP, 4), (mt::SHADOWS, 2), (mt::HEAD, 3), (mt::BRUISER, 2)],
];

const SUPPLIES: [&[usize]; 5] = [
    &[mt::STIM, mt::CLIP, mt::SHELL],
    &[mt::MEDI, mt::AMMOBOX, mt::SHELLBOX, mt::ROCKETAMMO],
    &[mt::MEDI, mt::MEDI, mt::SHELLBOX, mt::ROCKETBOX, mt::CELL, mt::GREENARMOR],
    &[mt::MEDI, mt::AMMOBOX, mt::SHELLBOX, mt::ROCKETBOX, mt::CELLPACK],
    &[mt::SOULSPHERE, mt::SHELLBOX, mt::ROCKETBOX, mt::CELLPACK, mt::BLUEARMOR],
];

impl Game {
    /// A summary of the game state for comparing runs (testing).
    pub fn state_hash(&self) -> String {
        let mut h: u64 = 1469598103934665603;
        let mut mix = |v: i64| {
            h ^= v as u64;
            h = h.wrapping_mul(1099511628211);
        };
        for m in &self.lvl.mobjs {
            if m.removed {
                continue;
            }
            for v in [m.x, m.y, m.z, m.health, m.state, m.type_ as i32, m.horde as i32] {
                mix(v as i64);
            }
        }
        for s in &self.lvl.sectors {
            mix(s.floorheight as i64);
            mix(s.ceilingheight as i64);
        }
        mix(self.rng.prnd as i64);
        format!(
            "{:016x} gametic {} map {}/{} leveltime {} horde {:?} wave {} kills {} health {}",
            h, self.gametic, self.gameepisode, self.gamemap, self.leveltime, self.horde.state, self.horde.wave,
            self.players[self.consoleplayer].killcount, self.players[self.consoleplayer].health
        )
    }

    pub fn horde_applies(&self) -> bool {
        self.deathmatch == 0 && !self.nomonsters
    }

    fn horde_message(&mut self, s: String) {
        if std::env::var_os("HORDE_DEBUG").is_some() {
            eprintln!("[horde] gametic {} leveltime {} msg '{}' left {} totalkills {}", self.gametic, self.leveltime, s, self.horde_left(), self.totalkills);
        }
        let c = self.consoleplayer;
        self.players[c].message = Some(s);
    }

    /// §1 step 1. Also used after loading a saved game.
    pub fn horde_make_spots(&mut self) {
        let mut spots = Vec::new();
        for m in &self.lvl.mobjs {
            if m.type_ == mt::TELEPORTMAN && !m.removed {
                spots.push(Spot { x: m.spawnpoint.x, y: m.spawnpoint.y, angle: m.spawnpoint.angle });
            }
        }
        if spots.is_empty() {
            for d in &self.lvl.deathmatchstarts {
                spots.push(Spot { x: d.x, y: d.y, angle: d.angle });
            }
        }
        if spots.is_empty() {
            let name = self.map_name(self.gameepisode, self.gamemap);
            if let Some(l) = self.wad.find(&name) {
                let data = self.wad.lump(l + 1).to_vec();
                for e in data.chunks_exact(10) {
                    let num = wad::i16le(e, 6) as i32;
                    let ty = self.info.mobjinfo.iter().position(|i| i.doomednum == num);
                    if let Some(t) = ty {
                        if self.info.mobjinfo[t].flags & mf::COUNTKILL != 0 || t == mt::SKULL {
                            spots.push(Spot { x: wad::i16le(e, 0), y: wad::i16le(e, 2), angle: wad::i16le(e, 4) });
                        }
                    }
                }
            }
        }
        if spots.is_empty() {
            let s = self.levelstarts[0];
            spots.push(Spot { x: s.x, y: s.y, angle: s.angle });
        }
        self.horde.spots = spots;
    }

    pub fn horde_begin(&mut self, secret: bool) {
        self.horde.secret = secret;
        self.horde_make_spots();
        self.horde.next_spot = 0;
        self.horde.wave = 0;
        self.horde.countdown = 175;
        self.horde.state = HordeState::Pause;
        self.horde.list.clear();
        self.horde.arrived = 0;
        self.horde.timer = 0;
        self.horde_message("the exit is sealed. hold it!".into());
        if std::env::var_os("HORDE_DEBUG").is_some() {
            eprintln!("[horde] begin gametic {} leveltime {} map E{}M{} secret {} spots {}", self.gametic, self.leveltime, self.gameepisode, self.gamemap, secret, self.horde.spots.len());
        }
    }

    /// §2: the list of monsters of a wave
    pub fn horde_wave_list(&self, wave: i32) -> Vec<usize> {
        let table = if self.is_doom2() { &WAVES_DOOM2 } else { &WAVES_DOOM1 };
        let mut f = match self.gameskill {
            i32::MIN..=1 => 2,
            2 => 4,
            _ => 6,
        };
        if self.netgame {
            let n = self.playeringame.iter().filter(|&&b| b).count() as i32;
            f += 2 * (n - 1).max(0);
        }
        let mut v = Vec::new();
        if !(1..=6).contains(&wave) {
            return v;
        }
        for &(t, n) in table[(wave - 1) as usize] {
            let t = if t == mt::HEAD && self.edition == Edition::Shareware { mt::SHADOWS } else { t };
            let c = (n * f / 4).max(1);
            for _ in 0..c {
                v.push(t);
            }
        }
        v
    }

    fn spot_floor(&self, s: Spot) -> Fixed {
        let x = (s.x as i32) << FRACBITS;
        let y = (s.y as i32) << FRACBITS;
        let ss = self.lvl.point_in_subsector(x, y);
        self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight
    }

    /// §4: does a monster of this type fit at the spot?
    fn horde_fits(&mut self, s: Spot, type_: usize) -> bool {
        let saved_tm = self.tm.clone();
        let info = &self.info.mobjinfo[type_];
        let x = (s.x as i32) << FRACBITS;
        let y = (s.y as i32) << FRACBITS;
        let ss = self.lvl.point_in_subsector(x, y);
        let floor = self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight;
        let ceil = self.lvl.sectors[self.lvl.subsectors[ss].sector].ceilingheight;
        let m = Mobj {
            x,
            y,
            z: floor,
            radius: info.radius,
            height: info.height,
            flags: info.flags,
            type_,
            health: info.spawnhealth,
            subsector: ss,
            floorz: floor,
            ceilingz: ceil,
            removed: false,
            ..Default::default()
        };
        let id = self.lvl.mobjs.len();
        self.lvl.mobjs.push(m);
        let ok = self.check_position(id, x, y);
        self.lvl.mobjs.pop();
        self.tm = saved_tm;
        ok
    }

    fn horde_arrive(&mut self) {
        let type_ = self.horde.list[self.horde.arrived];
        let n = self.horde.spots.len();
        for k in 0..n {
            let si = (self.horde.next_spot + k) % n;
            let s = self.horde.spots[si];
            if !self.horde_fits(s, type_) {
                continue;
            }
            let x = (s.x as i32) << FRACBITS;
            let y = (s.y as i32) << FRACBITS;
            let fz = self.spot_floor(s);
            let fog = self.spawn_mobj(x, y, fz, mt::TFOG);
            let snd = self.info.sfx_num("telept") as i32;
            self.s_start_sound(SndOrigin::Mobj(fog), snd);
            let mo = self.spawn_mobj(x, y, mobj::ONFLOORZ, type_);
            let doomednum = self.info.mobjinfo[type_].doomednum;
            {
                let m = &mut self.lvl.mobjs[mo];
                m.angle = ANG45.wrapping_mul((s.angle as i32 / 45) as u32);
                m.spawnpoint = MapThing { x: s.x, y: s.y, angle: s.angle, type_: doomednum as i16, options: 7 };
                m.horde = true;
            }
            if type_ != mt::SKULL {
                self.totalkills += 1;
            }
            // nearest living player
            let mut best: Option<(Fixed, usize)> = None;
            for p in 0..4 {
                if !self.playeringame[p] || self.players[p].playerstate != PlayerState::Live {
                    continue;
                }
                let Some(b) = self.players[p].mo else { continue };
                if self.lvl.mobjs[b].health <= 0 {
                    continue;
                }
                let d = approx_dist(self.lvl.mobjs[b].x.wrapping_sub(x), self.lvl.mobjs[b].y.wrapping_sub(y));
                if best.map_or(true, |(bd, _)| d < bd) {
                    best = Some((d, b));
                }
            }
            if let Some((_, b)) = best {
                self.lvl.mobjs[mo].target = Some(b);
                let see = self.info.mobjinfo[type_].seestate;
                self.set_mobj_state(mo, see);
            }
            self.horde.arrived += 1;
            self.horde.next_spot = (si + 1) % n;
            return;
        }
    }

    fn horde_supplies(&mut self, wave: i32) {
        let n = self.horde.spots.len();
        for &t in SUPPLIES[(wave - 1) as usize] {
            if self.edition == Edition::Shareware && (t == mt::CELL || t == mt::CELLPACK) {
                continue;
            }
            let s = self.horde.spots[self.horde.next_spot];
            self.horde.next_spot = (self.horde.next_spot + 1) % n;
            let x = (s.x as i32) << FRACBITS;
            let y = (s.y as i32) << FRACBITS;
            let fz = self.spot_floor(s);
            let fog = self.spawn_mobj(x, y, fz, mt::IFOG);
            let snd = self.info.sfx_num("itmbk") as i32;
            self.s_start_sound(SndOrigin::Mobj(fog), snd);
            let it = self.spawn_mobj(x, y, mobj::ONFLOORZ, t);
            let doomednum = self.info.mobjinfo[t].doomednum;
            let m = &mut self.lvl.mobjs[it];
            m.angle = ANG45.wrapping_mul((s.angle as i32 / 45) as u32);
            m.spawnpoint = MapThing { x: s.x, y: s.y, angle: s.angle, type_: doomednum as i16, options: 7 };
        }
    }

    pub fn horde_left(&self) -> i32 {
        let waiting = self.horde.list.len().saturating_sub(self.horde.arrived) as i32;
        let alive = self.lvl.mobjs.iter().filter(|m| m.horde && !m.removed && m.health > 0).count() as i32;
        waiting + alive
    }

    /// §3, once per level tic.
    pub fn horde_tick(&mut self) {
        match self.horde.state {
            HordeState::NotBegun => return,
            HordeState::Pause => {
                self.horde.countdown -= 1;
                if self.horde.countdown != 0 {
                    return;
                }
                self.horde.wave += 1;
                self.horde.list = self.horde_wave_list(self.horde.wave);
                self.horde.arrived = 0;
                self.horde.timer = 0;
                self.horde.state = HordeState::Wave;
                let w = self.horde.wave;
                self.horde_message(format!("wave {} of 6", w));
                if std::env::var_os("HORDE_DEBUG").is_some() {
                    eprintln!("[horde] wave {} starts leveltime {} list {}", w, self.leveltime, self.horde.list.len());
                }
            }
            HordeState::Won => {
                self.horde.countdown -= 1;
                if self.horde.countdown == 0 && self.gameaction == GameAction::Nothing {
                    if self.horde.secret {
                        self.g_secret_exit_level();
                    } else {
                        self.g_exit_level();
                    }
                }
                return;
            }
            HordeState::Wave => {}
        }
        // wave
        if self.horde.arrived < self.horde.list.len() {
            if self.horde.timer == 0 {
                self.horde_arrive();
                self.horde.timer = 10;
            } else {
                self.horde.timer -= 1;
            }
        }
        let left = self.horde_left();
        self.horde.left = left;
        if left == 0 {
            let w = self.horde.wave;
            if w < 6 {
                self.horde_supplies(w);
                self.horde_message(format!("wave {} cleared. supplies are in.", w));
                self.horde.countdown = 350;
                self.horde.state = HordeState::Pause;
            } else {
                self.horde_message("the horde is beaten!".into());
                self.horde.countdown = 105;
                self.horde.state = HordeState::Won;
            }
        }
    }

    /// §6: the two lines on the screen, or None
    pub fn horde_hud_lines(&self) -> Option<(String, String)> {
        let h = &self.horde;
        match h.state {
            HordeState::NotBegun => None,
            HordeState::Pause => Some((format!("wave {}/6", h.wave + 1), format!("next in {}", (h.countdown + 34) / 35))),
            HordeState::Wave => Some((format!("wave {}/6", h.wave), format!("left {}", self.horde_left()))),
            HordeState::Won => Some(("wave 6/6".into(), "cleared".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(wad: &str) -> Game {
        let home = std::env::var("HOME").unwrap();
        let opts = Options { args: vec![] };
        Game::new(opts, &format!("{}/spec/iwads/{}", home, wad)).unwrap()
    }

    #[test]
    fn wave_counts() {
        let mut g = game("freedoom2.wad");
        let count = |g: &Game, w| g.horde_wave_list(w).len();
        g.gameskill = 2;
        assert_eq!(count(&g, 1), 9);
        assert_eq!(count(&g, 6), 10);
        g.gameskill = 0;
        // 3,3,3 -> 1 each; wave 6: 3,2,1,1,2,1 -> 1,1,1(min),1,1,1
        assert_eq!(count(&g, 1), 3);
        assert_eq!(count(&g, 6), 6);
        g.gameskill = 4;
        assert_eq!(count(&g, 1), 12); // 3*6/4 = 4
        g.gameskill = 2;
        g.netgame = true;
        g.playeringame = [true, true, true, false];
        assert_eq!(count(&g, 1), 18); // f = 8
        // order: all of the first type, then the next
        g.netgame = false;
        let l = g.horde_wave_list(1);
        assert_eq!(&l[..], &[mt::POSSESSED, mt::POSSESSED, mt::POSSESSED, mt::SHOTGUY, mt::SHOTGUY, mt::SHOTGUY, mt::TROOP, mt::TROOP, mt::TROOP]);
    }

    #[test]
    fn shareware_spectres() {
        let mut g = game("freedoom1.wad");
        g.gameskill = 2;
        assert!(g.horde_wave_list(5).contains(&mt::HEAD));
        g.edition = Edition::Shareware;
        let l = g.horde_wave_list(5);
        assert!(!l.contains(&mt::HEAD));
        assert_eq!(l.iter().filter(|&&t| t == mt::SHADOWS).count(), 6);
    }

    #[test]
    fn hud_lines() {
        let mut g = game("freedoom2.wad");
        assert!(g.horde_hud_lines().is_none());
        g.horde.state = HordeState::Pause;
        g.horde.wave = 0;
        g.horde.countdown = 175;
        assert_eq!(g.horde_hud_lines().unwrap(), ("wave 1/6".to_string(), "next in 5".to_string()));
        g.horde.countdown = 141;
        assert_eq!(g.horde_hud_lines().unwrap().1, "next in 5");
        g.horde.state = HordeState::Won;
        assert_eq!(g.horde_hud_lines().unwrap(), ("wave 6/6".to_string(), "cleared".to_string()));
    }
}
