// Recordings (chapter 12 §1-3).
use crate::game::*;
use std::sync::Mutex;
use std::time::Instant;

pub struct DemoState {
    pub data: Vec<u8>,
    pub pos: usize,
    pub name: String,
    pub pending: Option<String>,
    pub start: Option<Instant>,
    pub rec: Vec<u8>,
    pub rec_name: String,
    pub rec_max: usize,
    pub turn_carry: i16,
    pub quit_key_held: bool,
    pub timedemo_start_tic: i32,
}

/// The recording being made, so that a fatal error can still write it.
pub static RECORDING: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);

impl DemoState {
    pub fn new() -> DemoState {
        DemoState {
            data: vec![],
            pos: 0,
            name: String::new(),
            pending: None,
            start: None,
            rec: vec![],
            rec_name: String::new(),
            rec_max: 0x20000,
            turn_carry: 0,
            quit_key_held: false,
            timedemo_start_tic: 0,
        }
    }
}

pub fn finish_recording_global() -> Option<String> {
    let mut r = RECORDING.lock().ok()?;
    if let Some((name, mut data)) = r.take() {
        data.push(0x80);
        let _ = std::fs::write(&name, &data);
        return Some(name);
    }
    None
}

impl Game {
    pub fn defer_play_demo(&mut self, name: &str) {
        self.demo.pending = Some(name.to_string());
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn version_byte(&self) -> u8 {
        match self.version {
            Version::V1666 => 106,
            Version::V17 => 107,
            Version::V18 => 108,
            _ => 109,
        }
    }

    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.demo.pending.take().unwrap_or_default();
        let Some(lump) = self.wad.check_num(&name) else {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase()));
        };
        let data = self.wad.lump(lump).to_vec();
        if data.is_empty() {
            crate::fatal("Demo is from a different game version!");
        }
        let mut p = 0;
        let first = data[0];
        let (skill, episode, map, dm, respawn, fast, nomon, cp);
        let get = |i: usize| -> u8 { data.get(i).copied().unwrap_or(0) };
        if first <= 4 {
            if self.version != Version::V12 {
                crate::fatal(&format!("Demo is from a different game version!\n(read {}, should be {})", first, self.version_byte()));
            }
            skill = get(0) as i32;
            episode = get(1) as i32;
            map = get(2) as i32;
            dm = 0;
            respawn = false;
            fast = false;
            nomon = false;
            cp = 0usize;
            p += 3;
        } else {
            let ok = first == self.version_byte() || (self.version == Version::V12 && first == 109);
            if !ok {
                crate::fatal(&format!("Demo is from a different game version!\n(read {}, should be {})", first, self.version_byte()));
            }
            skill = get(1) as i32;
            episode = get(2) as i32;
            map = get(3) as i32;
            dm = get(4) as i32;
            respawn = get(5) != 0;
            fast = get(6) != 0;
            nomon = get(7) != 0;
            cp = (get(8) & 3) as usize;
            p += 9;
        }
        for i in 0..4 {
            self.playeringame[i] = get(p + i) != 0;
        }
        p += 4;
        self.deathmatch = dm;
        self.respawnparm = respawn;
        self.fastparm = fast;
        self.nomonsters = nomon;
        self.consoleplayer = cp;
        if self.playeringame[1] || self.solonet || self.netdemo_option {
            self.netgame = true;
            self.netdemo = true;
        }
        self.demo.data = data;
        self.demo.pos = p;
        self.demo.name = name;
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.demoplayback = true;
        self.demo.start = Some(Instant::now());
        self.demo.timedemo_start_tic = self.gametic;
    }

    /// Returns false when the recording ended at this point.
    pub fn read_demo_ticcmd(&mut self, cmd: &mut TicCmd) -> bool {
        let d = &self.demo.data;
        let p = self.demo.pos;
        if p >= d.len() || d[p] == 0x80 {
            self.check_demo_status();
            return false;
        }
        cmd.forwardmove = d[p] as i8;
        cmd.sidemove = d.get(p + 1).copied().unwrap_or(0) as i8;
        cmd.angleturn = ((d.get(p + 2).copied().unwrap_or(0) as u16) << 8) as i16;
        cmd.buttons = d.get(p + 3).copied().unwrap_or(0);
        self.demo.pos = p + 4;
        true
    }

    /// G_CheckDemoStatus at the end of a playback.
    pub fn check_demo_status(&mut self) {
        if self.timingdemo {
            let realtics = self.demo.start.map(|s| (s.elapsed().as_millis() as u64 * 35 / 1000) as i64).unwrap_or(0);
            println!("timed {} gametics in {} realtics", self.gametic, realtics);
            if self.debug_tics {
                eprintln!("end: state {:?} map E{}M{} leveltime {}", self.gamestate, self.gameepisode, self.gamemap, self.leveltime);
                for i in 0..4 {
                    if self.playeringame[i] {
                        let p = &self.players[i];
                        let (x, y) = p.mo.map(|m| (self.mobjs[m].x >> 16, self.mobjs[m].y >> 16)).unwrap_or((0, 0));
                        eprintln!("  p{} {:?} health {} armor {} kills {}/{} items {} secrets {} pos {},{} weapon {}", i, p.playerstate, p.health, p.armorpoints, p.killcount, self.totalkills, p.itemcount, p.secretcount, x, y, p.readyweapon);
                    }
                }
            }
            self.quit = Some(0);
            return;
        }
        if self.demoplayback {
            if self.singledemo {
                self.quit = Some(0);
                return;
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.title.advancedemo = true;
        }
    }

    // ---------- recording §2 ----------
    pub fn record_demo(&mut self, name: &str, maxdemo_kb: Option<usize>) {
        let mut n = name.to_string();
        if !n.to_lowercase().ends_with(".lmp") {
            n.push_str(".lmp");
        }
        self.demo.rec_name = n;
        if let Some(k) = maxdemo_kb {
            self.demo.rec_max = k * 1024;
        }
        self.usergame = false;
    }

    pub fn begin_recording(&mut self) {
        let mut h = Vec::new();
        if self.version == Version::V12 {
            h.push(self.gameskill as u8);
            h.push(self.gameepisode as u8);
            h.push(self.gamemap as u8);
        } else {
            h.push(self.version_byte());
            h.push(self.gameskill as u8);
            h.push(self.gameepisode as u8);
            h.push(self.gamemap as u8);
            h.push(self.deathmatch as u8);
            h.push(self.respawnparm as u8);
            h.push(self.fastparm as u8);
            h.push(self.nomonsters as u8);
            h.push(self.consoleplayer as u8);
        }
        for i in 0..4 {
            h.push(self.playeringame[i] as u8);
        }
        self.demo.rec = h;
        self.demorecording = true;
        self.sync_recording();
    }

    fn sync_recording(&self) {
        if let Ok(mut r) = RECORDING.lock() {
            *r = Some((self.demo.rec_name.clone(), self.demo.rec.clone()));
        }
    }

    pub fn write_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        if self.demo.quit_key_held || cmd.forwardmove as i8 == -128 || self.demo.rec.len() + 16 > self.demo.rec_max {
            self.end_recording();
            return;
        }
        self.demo.rec.push(cmd.forwardmove as u8);
        self.demo.rec.push(cmd.sidemove as u8);
        let hi = ((cmd.angleturn as u16).wrapping_add(128) >> 8) as u8;
        cmd.angleturn = ((hi as u16) << 8) as i16;
        self.demo.rec.push(hi);
        self.demo.rec.push(cmd.buttons);
        // the game uses what a playback would read
        if let Ok(mut r) = RECORDING.lock() {
            if let Some((_, d)) = r.as_mut() {
                d.extend_from_slice(&self.demo.rec[self.demo.rec.len() - 4..]);
            }
        }
    }

    pub fn end_recording(&mut self) {
        self.demorecording = false;
        if let Some(name) = finish_recording_global() {
            println!("Demo {} recorded", name);
        }
        self.quit = Some(0);
    }
}
