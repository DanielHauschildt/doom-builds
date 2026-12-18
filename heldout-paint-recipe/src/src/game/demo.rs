//! Recordings (chapter 12 §1-§3).
use super::*;

pub const DEMOMARKER: u8 = 0x80;

#[derive(Clone, Debug, Default)]
pub struct DemoState {
    pub playback: bool,
    pub data: Vec<u8>,
    pub pos: usize,
    pub name: String,
    /// -playdemo / -timedemo: the program ends after it
    pub singledemo: bool,
    pub timedemo: bool,
    pub netdemo: bool,
    pub recording: bool,
    pub record_name: String,
    pub record_buf: Vec<u8>,
    pub record_max: usize,
    /// set by the platform: key q held
    pub q_held: bool,
    /// recording turn rounding rest
    pub turn_rest: i16,
    /// requested playback (lump name or file data)
    pub pending: Option<String>,
    /// gametic when the playback level started (timedemo)
    pub start_gametic: i32,
    pub start_time: Option<std::time::Instant>,
}

/// Result of the end of a recording/playback, to the outer program.
#[derive(Clone, Debug)]
pub enum DemoEnd {
    /// the program ends with this message
    Quit(String),
}

impl Game {
    /// `-playdemo`/`-timedemo`/title loop: playback becomes the pending change.
    pub fn defer_play_demo(&mut self, name: &str) {
        self.demo.pending = Some(name.to_string());
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.demo.pending.take().unwrap_or_default();
        let lump = match self.wad.check_num(&name) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        let data = self.wad.lump(lump).to_vec();
        if data.is_empty() {
            fatal("Demo is empty");
        }
        let get = |i: usize| -> u8 { data.get(i).copied().unwrap_or(0) };
        if get(0) != 109 {
            fatal(&format!("Demo is from a different game version! (found {}, expected 109)", get(0)));
        }
        let skill = get(1) as i32;
        let episode = get(2) as i32;
        let map = get(3) as i32;
        self.deathmatch = get(4) as i32;
        self.respawnparm = get(5) != 0;
        self.fastparm = get(6) != 0;
        self.nomonsters = get(7) != 0;
        self.consoleplayer = get(8) as usize & 3;
        for i in 0..4 {
            self.playeringame[i] = get(9 + i) != 0;
        }
        if self.playeringame[1] || self.solo_net || self.demo.netdemo {
            self.netgame = true;
            self.demo.netdemo = true;
        }
        self.demo.data = data;
        self.demo.pos = 13;
        self.demo.name = name;
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.demo.playback = true;
        self.demo.start_gametic = self.gametic;
        self.demo.start_time = Some(std::time::Instant::now());
    }

    /// Reads one command; returns false if the marker ended the playback.
    pub fn read_demo_cmd(&mut self, pn: usize) -> bool {
        let d = &self.demo;
        if d.pos >= d.data.len() || d.data[d.pos] == DEMOMARKER {
            self.check_demo_status();
            return false;
        }
        let b = |i: usize| d.data.get(d.pos + i).copied().unwrap_or(0);
        let cmd = &mut self.players[pn].cmd;
        cmd.forwardmove = b(0) as i8;
        cmd.sidemove = b(1) as i8;
        cmd.angleturn = ((b(2) as u16) << 8) as i16;
        cmd.buttons = b(3);
        self.demo.pos += 4;
        true
    }

    pub fn write_demo_cmd(&mut self, pn: usize) {
        if self.demo.q_held {
            self.check_demo_status();
            return;
        }
        if self.demo.record_buf.len() + 16 > self.demo.record_max {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[pn].cmd;
        if cmd.forwardmove as u8 == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        self.demo.record_buf.push(cmd.forwardmove as u8);
        self.demo.record_buf.push(cmd.sidemove as u8);
        self.demo.record_buf.push(((cmd.angleturn as u16).wrapping_add(128) >> 8) as u8);
        self.demo.record_buf.push(cmd.buttons);
        // the player acts on what a playback would read
        let l = self.demo.record_buf.len();
        let c = &mut self.players[pn].cmd;
        c.angleturn = ((self.demo.record_buf[l - 2] as u16) << 8) as i16;
    }

    pub fn record_demo(&mut self, name: &str, maxdemo_kb: Option<usize>) {
        self.demo.record_name = format!("{}.lmp", name);
        self.demo.record_max = maxdemo_kb.map(|k| k * 1024).unwrap_or(0x20000);
        self.demo.recording = true;
        self.demo.record_buf.clear();
    }

    pub fn begin_recording(&mut self) {
        let mut h = vec![109u8, self.gameskill as u8, self.gameepisode as u8, self.gamemap as u8, self.deathmatch as u8, self.respawnparm as u8, self.fastparm as u8, self.nomonsters as u8, self.consoleplayer as u8];
        for i in 0..4 {
            h.push(self.playeringame[i] as u8);
        }
        self.demo.record_buf = h;
    }

    /// The turn of a command while recording (§2): rounded to a multiple of 256.
    pub fn round_turn_for_recording(&mut self, turn: i16) -> i16 {
        let exact = turn.wrapping_add(self.demo.turn_rest);
        let rounded = (exact as u16).wrapping_add(128) & 0xff00;
        let rounded = rounded as i16;
        self.demo.turn_rest = exact.wrapping_sub(rounded);
        rounded
    }

    /// Writes the recording file. Returns the message.
    pub fn finish_recording(&mut self) -> Option<String> {
        if !self.demo.recording {
            return None;
        }
        self.demo.recording = false;
        let mut buf = std::mem::take(&mut self.demo.record_buf);
        buf.push(DEMOMARKER);
        let _ = std::fs::write(&self.demo.record_name, &buf);
        Some(format!("Demo {} recorded", self.demo.record_name))
    }

    /// G_CheckDemoStatus: end of playback or recording.
    pub fn check_demo_status(&mut self) {
        if self.demo.timedemo && self.demo.playback {
            let realtics = self.demo.start_time.map(|t| (t.elapsed().as_secs_f64() * 35.0) as i64).unwrap_or(0);
            let gametics = self.gametic - self.demo.start_gametic;
            self.demo.playback = false;
            self.events.push(GameEvent::Quit(format!("timed {} gametics in {} realtics", gametics, realtics)));
            self.game_exit_requested = true;
            return;
        }
        if self.demo.playback {
            self.demo.playback = false;
            self.demo.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..4 {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            if self.demo.singledemo {
                self.events.push(GameEvent::Quit(String::new()));
                self.game_exit_requested = true;
                return;
            }
            self.events.push(GameEvent::DemoEnded);
            self.advance_demo();
            return;
        }
        if self.demo.recording {
            let msg = self.finish_recording().unwrap_or_default();
            self.events.push(GameEvent::Quit(msg));
            self.game_exit_requested = true;
        }
    }
}
