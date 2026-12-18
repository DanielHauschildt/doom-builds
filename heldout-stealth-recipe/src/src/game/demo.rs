//! Recordings (chapter 12 §1-§3).
use crate::game::*;

#[derive(Default, Clone)]
pub struct DemoState {
    pub playback: bool,
    pub recording: bool,
    pub data: Vec<u8>,
    pub pos: usize,
    /// lump or file name for a deferred playback
    pub defer_name: String,
    /// -playdemo / -timedemo: the program ends after the playback
    pub singledemo: bool,
    pub timedemo: bool,
    pub netdemo: bool,
    pub solonet: bool,
    pub record_name: String,
    pub maxsize: usize,
    /// set when the program should end (message to print)
    pub exit_request: Option<String>,
    /// the key q is held (set by the frontend each tic)
    pub quit_key_held: bool,
    /// remainder of the turn rounding (12 §2)
    pub turn_rest: i16,
    /// gametic when the recording's level was loaded (timedemo)
    pub starttic: i32,
}

/// Round a turn value for recording (01 §2.5 step 14 / 12 §2).
pub fn round_turn(rest: &mut i16, turn: i16) -> i16 {
    let sum = turn.wrapping_add(*rest);
    let rounded = (sum as i32 + 128) & !255;
    let r = rounded as i16;
    *rest = sum.wrapping_sub(r);
    r
}

impl Game {
    pub fn defer_play_demo(&mut self, name: &str) {
        self.demo.defer_name = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    /// Load a recording file or lump.
    pub fn load_demo_data(&self, name: &str) -> Vec<u8> {
        let lname = name.to_ascii_lowercase();
        let file = if lname.ends_with(".lmp") { name.to_string() } else { format!("{}.lmp", name) };
        if let Ok(d) = std::fs::read(&file) { return d; }
        match self.wad.check(name) {
            Some(i) => self.wad.data(i).to_vec(),
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    /// G_DoPlayDemo (12 §3.1).
    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.demo.defer_name.clone();
        let d = self.load_demo_data(&name);
        if d.is_empty() || d[0] != 109 {
            crate::fatal(&format!("Demo is from a different game version! (read {}, should be 109)", d.first().copied().unwrap_or(0)));
        }
        if d.len() < 13 { crate::fatal("Demo too short"); }
        let skill = d[1] as i32; let ep = d[2] as i32; let map = d[3] as i32;
        self.deathmatch = d[4] as i32;
        self.opts.respawnparm = d[5] != 0; self.opts.fastparm = d[6] != 0; self.opts.nomonsters = d[7] != 0;
        self.consoleplayer = (d[8] & 3) as usize;
        for i in 0..4 { self.playeringame[i] = d[9 + i] != 0; }
        self.netgame = self.playeringame[1] || self.demo.solonet;
        self.demo.netdemo = self.netgame;
        self.demo.data = d; self.demo.pos = 13;
        self.init_new(skill, ep, map);
        self.usergame = false;
        self.demo.playback = true;
        self.demo.starttic = self.gametic;
    }

    /// Returns false if the program must end now.
    pub fn read_demo_ticcmd(&mut self, i: usize) -> bool {
        let d = &self.demo.data; let p = self.demo.pos;
        if p >= d.len() || d[p] == 0x80 || p + 4 > d.len() { return self.check_demo_status(); }
        let c = &mut self.players[i].cmd;
        c.forwardmove = d[p] as i8; c.sidemove = d[p + 1] as i8;
        c.angleturn = ((d[p + 2] as i8 as i16) as i32 * 256) as i16;
        c.buttons = d[p + 3];
        self.demo.pos += 4;
        true
    }

    /// G_CheckDemoStatus at the end of a playback. Returns false if the program must end.
    pub fn check_demo_status(&mut self) -> bool {
        if self.demo.timedemo {
            self.demo.exit_request = Some(format!("timed {} gametics in {{REALTICS}} realtics", self.gametic - self.demo.starttic));
            self.demo.playback = false;
            return false;
        }
        if self.demo.playback {
            if self.demo.singledemo { self.demo.exit_request = Some(String::new()); self.demo.playback = false; return false; }
            self.demo.playback = false; self.demo.netdemo = false; self.netgame = false; self.deathmatch = 0;
            self.playeringame = [true, false, false, false];
            self.opts.respawnparm = false; self.opts.fastparm = false; self.opts.nomonsters = false;
            self.consoleplayer = 0;
            self.title.advancedemo = true;
        }
        true
    }

    /// G_BeginRecording (12 §2): header with the values that hold now.
    pub fn begin_recording(&mut self, name: &str, maxsize: usize) {
        let mut d = vec![109u8, self.gameskill as u8, self.gameepisode as u8, self.gamemap as u8, self.deathmatch as u8,
            self.opts.respawnparm as u8, self.opts.fastparm as u8, self.opts.nomonsters as u8, self.consoleplayer as u8];
        for i in 0..4 { d.push(self.playeringame[i] as u8); }
        self.demo.data = d;
        self.demo.recording = true;
        self.demo.record_name = name.to_string();
        self.demo.maxsize = maxsize;
        self.demo.turn_rest = 0;
    }

    /// Write the command of player i, then read it back. Returns false if the program must end.
    pub fn write_demo_ticcmd(&mut self, i: usize) -> bool {
        let c = self.players[i].cmd;
        if self.demo.quit_key_held || self.demo.data.len() + 16 > self.demo.maxsize || c.forwardmove == -128 {
            self.finish_recording();
            return false;
        }
        let bytes = [c.forwardmove as u8, c.sidemove as u8, ((c.angleturn as i32 + 128) >> 8) as u8, c.buttons];
        self.demo.data.extend_from_slice(&bytes);
        if let Ok(mut r) = crate::RECORDING.lock() {
            match r.as_mut() {
                Some((_, d)) => d.extend_from_slice(&bytes),
                None => *r = Some((format!("{}.lmp", self.demo.record_name), self.demo.data.clone())),
            }
        }
        let p = self.demo.data.len() - 4;
        let cmd = &mut self.players[i].cmd;
        cmd.angleturn = ((self.demo.data[p + 2] as i8 as i32) * 256) as i16;
        true
    }

    /// End a recording: marker, file, message (12 §2).
    pub fn finish_recording(&mut self) {
        if !self.demo.recording { return; }
        self.demo.recording = false;
        if let Ok(mut r) = crate::RECORDING.lock() { *r = None; }
        self.demo.data.push(0x80);
        let name = format!("{}.lmp", self.demo.record_name);
        if let Err(e) = std::fs::write(&name, &self.demo.data) { eprintln!("can't write {}: {}", name, e); }
        self.demo.exit_request = Some(format!("Demo {} recorded", name));
    }
}
