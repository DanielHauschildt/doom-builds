//! The speedrun variant (VARIANT.md): runs, track, splits, best run files,
//! the ghost, the restart key and the texts on the screen.
//!
//! Nothing here changes the game state: no draws, no sounds, no objects.
use super::fixed::*;
use super::*;

/// What the drawing side needs to show the ghost (variant §3.1).
#[derive(Clone, Copy, Debug)]
pub struct GhostView {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub sprite: i32,
    /// picture number, plus 0x8000 when full bright
    pub frame: i32,
    /// sector of the subsector that holds x and y
    pub sector: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackEntry {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub angle: u32,
    pub sprite: u16,
    /// frame number, +128 when full bright
    pub frame: u8,
    /// 1 when the body exists
    pub flags: u8,
}

/// A best run file (variant §6).
#[derive(Clone, Debug, Default)]
pub struct GhostFile {
    pub skill: u8,
    pub episode: u8,
    pub map: u8,
    pub time: u32,
    pub track: Vec<TrackEntry>,
    pub splits: Vec<i32>,
}

impl GhostFile {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(20 + 20 * self.track.len() + 4 * self.splits.len());
        b.extend_from_slice(b"DGHO");
        b.push(1);
        b.push(self.skill);
        b.push(self.episode);
        b.push(self.map);
        b.extend_from_slice(&self.time.to_le_bytes());
        b.extend_from_slice(&(self.track.len() as u32).to_le_bytes());
        b.extend_from_slice(&(self.splits.len() as u32).to_le_bytes());
        for e in &self.track {
            b.extend_from_slice(&e.x.to_le_bytes());
            b.extend_from_slice(&e.y.to_le_bytes());
            b.extend_from_slice(&e.z.to_le_bytes());
            b.extend_from_slice(&e.angle.to_le_bytes());
            b.extend_from_slice(&e.sprite.to_le_bytes());
            b.push(e.frame);
            b.push(e.flags);
        }
        for s in &self.splits {
            b.extend_from_slice(&s.to_le_bytes());
        }
        b
    }

    /// Reads a file and checks the rules of §6 against the run.
    pub fn parse(d: &[u8], skill1: u8, episode: u8, map: u8, numsectors: usize) -> Option<GhostFile> {
        if d.len() < 20 || &d[0..4] != b"DGHO" || d[4] != 1 {
            return None;
        }
        let u32at = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
        let (skill, ep, mp) = (d[5], d[6], d[7]);
        let time = u32at(8);
        let n = u32at(12) as usize;
        let s = u32at(16) as usize;
        if !(1..=5).contains(&skill) || n != time as usize || s != numsectors {
            return None;
        }
        if (d.len() as u64) != 20 + 20 * n as u64 + 4 * s as u64 {
            return None;
        }
        if skill != skill1 || ep != episode || mp != map {
            return None;
        }
        let mut track = Vec::with_capacity(n);
        for i in 0..n {
            let o = 20 + 20 * i;
            let flags = d[o + 19];
            if flags > 1 {
                return None;
            }
            track.push(TrackEntry {
                x: u32at(o) as i32,
                y: u32at(o + 4) as i32,
                z: u32at(o + 8) as i32,
                angle: u32at(o + 12),
                sprite: u16::from_le_bytes([d[o + 16], d[o + 17]]),
                frame: d[o + 18],
                flags,
            });
        }
        let so = 20 + 20 * n;
        let splits = (0..s).map(|i| u32at(so + 4 * i) as i32).collect();
        Some(GhostFile { skill, episode: ep, map: mp, time, track, splits })
    }
}

#[derive(Clone, Debug, Default)]
pub struct Speedrun {
    /// a run is going on
    pub active: bool,
    pub loaded_game: bool,
    pub cheated: bool,
    /// a disqualifying option or a playback was seen during the run
    pub tainted: bool,
    pub track: Vec<TrackEntry>,
    /// split time per sector, -1 when not noted
    pub splits: Vec<i32>,
    pub first_sector: Option<usize>,
    pub ghost: Option<GhostFile>,
    /// split shown: value and the level clock when it was set
    pub split_shown: Option<(i32, i32)>,
    /// result for the intermission line
    pub new_best: bool,
    pub last_ghost_time: Option<u32>,
    pub last_run_had_ghost: bool,
    /// last written or rejected best run file (for tests)
    pub last_file: Option<String>,
}

/// Time as m:ss.hh (variant §5).
pub fn format_time(t: i32) -> String {
    let t = t.max(0);
    let secs = t / 35;
    let hund = (t % 35) * 100 / 35;
    format!("{}:{:02}.{:02}", secs / 60, secs % 60, hund)
}

impl Game {
    /// Network game, deathmatch or more than one player: the variant is off (§7).
    pub fn sr_off(&self) -> bool {
        self.netgame || self.deathmatch != 0 || self.playeringame.iter().filter(|&&p| p).count() > 1
    }

    /// The pictures are exactly as specified during a playback without -ghost.
    fn sr_quiet(&self) -> bool {
        self.sr_off() || (self.demo.playback && !self.args.has("-ghost"))
    }

    pub fn sr_key(&self) -> String {
        let name = std::path::Path::new(&self.iwad_name)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let lower = name.to_ascii_lowercase();
        let base = if lower.ends_with(".wad") { &lower[..lower.len() - 4] } else { &lower[..] };
        let map = if self.mode == GameMode::Commercial {
            format!("map{:02}", self.gamemap)
        } else {
            format!("e{}m{}", self.gameepisode, self.gamemap)
        };
        format!("{}-{}-{}", base, map, self.gameskill + 1)
    }

    pub fn sr_ghost_dir(&self) -> std::path::PathBuf {
        let p = std::path::Path::new(&self.config_path);
        let dir = match p.parent() {
            Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
            _ => std::path::PathBuf::from("."),
        };
        dir.join("ghosts")
    }

    pub fn sr_best_path(&self) -> std::path::PathBuf {
        self.sr_ghost_dir().join(format!("{}.ghost", self.sr_key()))
    }

    fn sr_episode_byte(&self) -> u8 {
        if self.mode == GameMode::Commercial {
            1
        } else {
            self.gameepisode as u8
        }
    }

    /// Since the last new game no cheat may have taken effect (§1).
    pub fn sr_new_game(&mut self) {
        self.speedrun.cheated = false;
    }

    pub fn sr_cheat_used(&mut self) {
        self.speedrun.cheated = true;
    }

    /// A loaded game began this run (§1).
    pub fn sr_mark_loaded(&mut self) {
        self.speedrun.loaded_game = true;
    }

    fn sr_options_bad(&self) -> bool {
        self.nomonsters || self.respawnparm || self.args.has("-turbo") || self.demo.playback
    }

    /// Every level start begins a run (§1) and chooses the ghost (§3).
    pub fn sr_level_start(&mut self) {
        let numsectors = self.lvl.numsectors;
        let bad = self.sr_options_bad();
        let sr = &mut self.speedrun;
        sr.active = true;
        sr.loaded_game = false;
        sr.track.clear();
        sr.splits = vec![-1; numsectors];
        sr.first_sector = None;
        sr.split_shown = None;
        sr.ghost = None;
        sr.new_best = false;
        sr.last_ghost_time = None;
        sr.last_run_had_ghost = false;
        sr.tainted = bad;
        self.speedrun.ghost = self.sr_choose_ghost();
    }

    fn sr_choose_ghost(&self) -> Option<GhostFile> {
        if self.sr_off() || self.args.has("-noghost") {
            return None;
        }
        let skill1 = (self.gameskill + 1).clamp(0, 255) as u8;
        let (ep, map) = (self.sr_episode_byte(), self.gamemap as u8);
        let n = self.lvl.numsectors;
        if let Some(f) = self.args.value("-ghost") {
            let d = std::fs::read(&f).ok()?;
            return GhostFile::parse(&d, skill1, ep, map, n);
        }
        if self.demo.playback {
            return None;
        }
        if !(0..=4).contains(&self.gameskill) {
            return None;
        }
        let d = std::fs::read(self.sr_best_path()).ok()?;
        GhostFile::parse(&d, skill1, ep, map, n)
    }

    /// End of a tic in which the level ran (§1.1, §4).
    pub fn sr_after_level_tic(&mut self) {
        if !self.speedrun.active || self.sr_off() {
            return;
        }
        if self.sr_options_bad() {
            self.speedrun.tainted = true;
        }
        let n = (self.leveltime - 1).max(0) as usize;
        let mut entry = TrackEntry::default();
        let mut sector = None;
        if let Some(m) = self.players[0].mo {
            let mo = &self.mobjs[m];
            let st = &self.info.states[mo.state.max(0) as usize];
            entry = TrackEntry {
                x: mo.x,
                y: mo.y,
                z: mo.z,
                angle: mo.angle,
                sprite: st.sprite as u16,
                frame: ((st.frame & 0x7f) | if st.frame & 0x8000 != 0 { 128 } else { 0 }) as u8,
                flags: 1,
            };
            let ss = self.lvl.point_in_subsector(mo.x, mo.y);
            sector = Some(self.lvl.subsectors[ss].sector);
        }
        let sr = &mut self.speedrun;
        if sr.track.len() <= n {
            sr.track.resize(n + 1, TrackEntry::default());
        }
        sr.track[n] = entry;
        if let Some(sec) = sector {
            if n == 0 && sr.first_sector.is_none() {
                sr.first_sector = Some(sec);
            }
            if sec < sr.splits.len() && sr.splits[sec] < 0 {
                sr.splits[sec] = self.leveltime;
                if Some(sec) != sr.first_sector {
                    if let Some(g) = &sr.ghost {
                        if let Some(&gt) = g.splits.get(sec) {
                            if gt >= 0 {
                                sr.split_shown = Some((self.leveltime - gt, self.leveltime));
                            }
                        }
                    }
                }
            }
        }
    }

    /// The level is completed (§1.2): the run ends and may become the best run.
    pub fn sr_level_completed(&mut self) {
        if !self.speedrun.active {
            return;
        }
        self.speedrun.active = false;
        let had_ghost = self.speedrun.ghost.as_ref().map(|g| g.time);
        self.speedrun.last_run_had_ghost = had_ghost.is_some();
        self.speedrun.last_ghost_time = had_ghost;
        self.speedrun.new_best = false;
        if !self.sr_run_counts() {
            return;
        }
        let time = self.leveltime as u32;
        let path = self.sr_best_path();
        let skill1 = (self.gameskill + 1) as u8;
        let (ep, map) = (self.sr_episode_byte(), self.gamemap as u8);
        if let Ok(d) = std::fs::read(&path) {
            if let Some(old) = GhostFile::parse(&d, skill1, ep, map, self.lvl.numsectors) {
                if time >= old.time {
                    return;
                }
            }
        }
        let mut track = self.speedrun.track.clone();
        track.resize(time as usize, TrackEntry::default());
        let file = GhostFile { skill: skill1, episode: ep, map, time, track, splits: self.speedrun.splits.clone() };
        let bytes = file.to_bytes();
        let dir = self.sr_ghost_dir();
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let tmp = dir.join(format!(".{}.tmp", self.sr_key()));
        if std::fs::write(&tmp, &bytes).is_ok() && std::fs::rename(&tmp, &path).is_ok() {
            self.speedrun.new_best = true;
            self.speedrun.last_file = Some(path.to_string_lossy().into_owned());
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }

    /// The rules of §1 for a run that counts.
    pub fn sr_run_counts(&self) -> bool {
        let sr = &self.speedrun;
        !self.sr_off()
            && self.playeringame[0]
            && !self.demo.playback
            && !sr.loaded_game
            && (0..=4).contains(&self.gameskill)
            && !self.modified_files
            && !sr.tainted
            && !sr.cheated
    }

    /// The restart key (§2). Returns true when it was used up.
    pub fn sr_restart_key(&mut self, key: i32) -> bool {
        if key != self.cfg.key_restart || self.paused {
            return false;
        }
        if self.demo.playback || self.demo.recording || self.sr_off() {
            return false;
        }
        self.defer_new_game(self.gameskill, self.gameepisode, self.gamemap);
        true
    }

    /// The ghost, if it is shown now (§3).
    pub fn sr_ghost(&self) -> Option<GhostView> {
        if self.gamestate != GameState::Level {
            return None;
        }
        let g = self.speedrun.ghost.as_ref()?;
        let c = self.leveltime as usize;
        if c < 1 || c > g.track.len() {
            return None;
        }
        let e = g.track[c - 1];
        if e.flags & 1 == 0 {
            return None;
        }
        let ss = self.lvl.point_in_subsector(e.x, e.y);
        Some(GhostView {
            x: e.x,
            y: e.y,
            z: e.z,
            angle: e.angle,
            sprite: e.sprite as i32,
            frame: (e.frame & 0x7f) as i32 | if e.frame & 0x80 != 0 { 0x8000 } else { 0 },
            sector: self.lvl.subsectors[ss].sector,
        })
    }

    /// Timer, best and split texts (§5), each if shown.
    pub fn sr_hud_lines(&self) -> [Option<String>; 3] {
        if self.sr_quiet() || self.gamestate != GameState::Level {
            return [None, None, None];
        }
        let timer = Some(format_time(self.leveltime));
        let best = self.speedrun.ghost.as_ref().map(|g| format!("BEST {}", format_time(g.time as i32)));
        let split = match self.speedrun.split_shown {
            Some((v, at)) if self.leveltime < at + 70 => {
                Some(format!("{}{}", if v >= 0 { "+" } else { "-" }, format_time(v.abs())))
            }
            _ => None,
        };
        [timer, best, split]
    }

    /// The line of the single-player intermission (§5.1).
    pub fn sr_intermission_line(&self) -> Option<String> {
        if self.sr_quiet() {
            return None;
        }
        if self.speedrun.new_best {
            return Some("NEW BEST".into());
        }
        self.speedrun.last_ghost_time.map(|t| format!("BEST {}", format_time(t as i32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times() {
        assert_eq!(format_time(0), "0:00.00");
        assert_eq!(format_time(35), "0:01.00");
        assert_eq!(format_time(1500), "0:42.85");
        assert_eq!(format_time(21000), "10:00.00");
    }
}
