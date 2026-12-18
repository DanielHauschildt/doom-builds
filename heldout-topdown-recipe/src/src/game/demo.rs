//! Recordings (chapter 12 §1–3, variant §6: version 110, 5 bytes per command).
use super::defs::*;
use super::Game;

pub const DEMO_VERSION: u8 = 110;
const DEMOMARKER: u8 = 0x80;

#[derive(Clone, Debug, Default)]
pub struct DemoState {
    pub recording: bool,
    pub playback: bool,
    pub netdemo: bool,
    pub buf: Vec<u8>,
    pub pos: usize,
    pub name: String,
    pub defdemoname: String,
    /// game clock and wall-clock time when the recording's level was loaded
    pub starttic: i32,
    pub starttime: Option<std::time::Instant>,
    /// set when -playdemo/-timedemo has ended: the program ends with this message
    pub finished_message: Option<String>,
}

impl Game {
    /// -playdemo / -timedemo: the file is added as a lump (chapter 12 §3.1).
    pub fn load_demo_lump(&mut self, name: &str) -> Result<(), String> {
        let file = if name.to_ascii_lowercase().ends_with(".lmp") { name.to_string() } else { format!("{}.lmp", name) };
        if let Ok(d) = std::fs::read(&file) {
            let base = std::path::Path::new(&file)
                .file_stem()
                .map(|s| s.to_string_lossy().to_ascii_uppercase())
                .unwrap_or_default();
            self.wad.add_lump(&base, d);
        }
        Ok(())
    }

    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demo.name = format!("{}.lmp", name);
        self.demo.buf = Vec::with_capacity(self.maxdemo_size);
        self.demo.recording = true;
    }

    pub fn begin_recording(&mut self) {
        let d = &mut self.demo.buf;
        d.clear();
        d.push(DEMO_VERSION);
        d.push(self.gameskill as u8);
        d.push(self.gameepisode as u8);
        d.push(self.gamemap as u8);
        d.push(self.deathmatch as u8);
        d.push(self.respawnparm as u8);
        d.push(self.fastparm as u8);
        d.push(self.nomonsters as u8);
        d.push(self.consoleplayer as u8);
        for i in 0..MAXPLAYERS {
            d.push(self.playeringame[i] as u8);
        }
    }

    pub fn read_demo_ticcmd(&mut self, pn: usize) {
        let d = &self.demo.buf;
        let p = self.demo.pos;
        if p >= d.len() || d[p] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let get = |k: usize| d.get(p + k).copied().unwrap_or(0);
        let classic = self.classic;
        let cmd = &mut self.players[pn].cmd;
        if classic {
            // version 109: forward, sideways, turn (high byte), buttons
            cmd.north = get(0) as i8;
            cmd.east = get(1) as i8;
            cmd.facing = (get(2) as u16) << 8;
            cmd.buttons = get(3);
            self.demo.pos += 4;
            return;
        }
        cmd.north = get(0) as i8;
        cmd.east = get(1) as i8;
        cmd.facing = get(2) as u16 | ((get(3) as u16) << 8);
        cmd.buttons = get(4);
        self.demo.pos += 5;
    }

    pub fn write_demo_ticcmd(&mut self, pn: usize) {
        if self.input.gamekeydown[self.cfg.key_demo_quit.clamp(0, 255) as usize] {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[pn].cmd;
        if cmd.north == -128 {
            self.check_demo_status();
            return;
        }
        let limit = if self.maxdemo_size > 0 { self.maxdemo_size } else { 0x20000 };
        if self.demo.buf.len() + 16 > limit {
            self.check_demo_status();
            return;
        }
        let f = cmd.facing;
        self.demo.buf.extend_from_slice(&[cmd.north as u8, cmd.east as u8, (f & 255) as u8, (f >> 8) as u8, cmd.buttons]);
    }

    /// Writes a recording being made (on quit or error).
    pub fn finish_recording(&mut self) -> Option<String> {
        if !self.demo.recording {
            return None;
        }
        self.demo.recording = false;
        self.demo.buf.push(DEMOMARKER);
        let _ = std::fs::write(&self.demo.name, &self.demo.buf);
        Some(format!("Demo {} recorded", self.demo.name))
    }

    /// End of a recording (chapter 12 §2, §3.3).
    pub fn check_demo_status(&mut self) {
        if self.timedemo && self.demo.playback {
            let realtics = self
                .demo
                .starttime
                .map(|t| (t.elapsed().as_millis() as i64 * 35 / 1000) as i32)
                .unwrap_or(0);
            let gametics = self.gametic - self.demo.starttic;
            self.demo.finished_message = Some(format!("timed {} gametics in {} realtics", gametics, realtics));
            self.demo.playback = false;
            self.quit_requested = true;
            return;
        }
        if self.demo.playback {
            self.demo.playback = false;
            self.demo.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..MAXPLAYERS {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            if self.singledemo {
                self.demo.finished_message = Some(String::new());
                self.quit_requested = true;
            } else {
                self.title.advancedemo = true;
            }
            return;
        }
        if self.demo.recording {
            let m = self.finish_recording().unwrap_or_default();
            self.demo.finished_message = Some(m);
            self.quit_requested = true;
        }
    }

    /// A requested playback starts (chapter 12 §3.1).
    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.demo.defdemoname.clone();
        let Some(data) = self.wad.get(&name).map(|d| d.to_vec()) else {
            super::mobj::fatal_error(format!("W_GetNumForName: {} not found!", name));
        };
        let version = data.first().copied().unwrap_or(0);
        if self.classic && version == 109 {
        } else if version != DEMO_VERSION {
            if !self.singledemo {
                // variant §6: skipped in the title loop
                self.title.advancedemo = true;
                return;
            }
            super::mobj::fatal_error(format!(
                "Demo is from a different game version!\n(read {}, should be {})",
                version, DEMO_VERSION
            ));
        }
        let g = |k: usize| data.get(k).copied().unwrap_or(0);
        let skill = g(1) as i8 as i32;
        let episode = g(2) as i32;
        let map = g(3) as i32;
        self.deathmatch = g(4) as i32;
        self.respawnparm = g(5) != 0;
        self.fastparm = g(6) != 0;
        self.nomonsters = g(7) != 0;
        self.consoleplayer = (g(8) & 3) as usize;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = g(9 + i) != 0;
        }
        if self.playeringame[1] || self.solonet || self.demo.netdemo {
            self.netgame = true;
            self.demo.netdemo = true;
        }
        self.init_new(skill, episode, map);
        self.demo.buf = data;
        self.demo.pos = 13;
        self.demo.starttic = self.gametic;
        self.demo.starttime = Some(std::time::Instant::now());
        self.usergame = false;
        self.demo.playback = true;
    }
}
