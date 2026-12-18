//! Recordings (chapter 12 §1-3).
use super::*;

impl Game {
    pub fn defer_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub(super) fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let Some(l) = self.wad.check(&self.defdemoname) else { crate::fatal(&format!("W_GetNumForName: {} not found!", self.defdemoname)) };
        let buf = self.wad.data(l).to_vec();
        if buf.is_empty() || buf[0] != 109 {
            let v = buf.first().copied().unwrap_or(0);
            crate::fatal(&format!("Demo is from a different game version!\n(read {}, should be 109)", v));
        }
        if buf.len() < 13 { crate::fatal("Demo is too short"); }
        let skill = buf[1] as i32;
        let episode = buf[2] as i32;
        let map = buf[3] as i32;
        self.deathmatch = buf[4] as i32;
        self.respawnparm = buf[5] != 0;
        self.fastparm = buf[6] != 0;
        self.nomonsters = buf[7] != 0;
        self.consoleplayer = (buf[8] & 3) as usize;
        for i in 0..4 { self.playeringame[i] = buf[9 + i] != 0; }
        if self.playeringame[1] || self.solonet || self.netdemo {
            self.netgame = true;
            self.netdemo = true;
        }
        self.demobuffer = buf;
        self.demo_p = 13;
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.demoplayback = true;
        self.timedemo_start = Some((std::time::Instant::now(), self.gametic));
    }

    /// Reads one command. Returns false when the end marker was read (playback is then over).
    pub(super) fn read_demo_cmd(&mut self, cmd: &mut TicCmd) -> bool {
        if self.demo_p >= self.demobuffer.len() || self.demobuffer[self.demo_p] == 0x80 {
            self.check_demo_status();
            return false;
        }
        let b = &self.demobuffer[self.demo_p..];
        let get = |i: usize| -> u8 { b.get(i).copied().unwrap_or(0) };
        cmd.forwardmove = get(0) as i8;
        cmd.sidemove = get(1) as i8;
        cmd.angleturn = ((get(2) as u16) << 8) as i16;
        cmd.buttons = get(3);
        self.demo_p += 4;
        true
    }

    /// After the marker: true if the rest of the tic must not run (the program ends).
    pub(super) fn demo_ended_stop_tic(&mut self) -> bool { self.quit_request.is_some() }

    /// Starts making a recording (`-record`).
    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demoname = format!("{}.lmp", name);
        self.demobuffer = Vec::with_capacity(self.demo_maxsize);
        self.demorecording = true;
    }

    /// Writes the header; called once before the first tic.
    pub fn begin_recording(&mut self, loadgame_pending: bool) {
        let mut h = vec![109u8];
        if loadgame_pending { h.extend_from_slice(&[0, 0, 0]); } else { h.extend_from_slice(&[self.skill as u8, self.episode as u8, self.map as u8]); }
        h.push(self.deathmatch as u8);
        h.push(self.respawnparm as u8);
        h.push(self.fastparm as u8);
        h.push(self.nomonsters as u8);
        h.push(self.consoleplayer as u8);
        for i in 0..4 { h.push(self.playeringame[i] as u8); }
        self.demobuffer = h;
    }

    pub(super) fn write_demo_cmd(&mut self, cmd: &mut TicCmd, _p: usize) {
        if self.demo_quit_key { self.check_demo_status(); return; }
        if self.demobuffer.len() + 4 > self.demo_maxsize.saturating_sub(16) {
            self.check_demo_status();
            return;
        }
        if cmd.forwardmove == -128 { self.check_demo_status(); return; }
        self.demobuffer.push(cmd.forwardmove as u8);
        self.demobuffer.push(cmd.sidemove as u8);
        let at = (cmd.angleturn as u16).wrapping_add(128) >> 8;
        self.demobuffer.push(at as u8);
        self.demobuffer.push(cmd.buttons);
        // the player acts on what a playback would read
        cmd.angleturn = ((at as u8 as u16) << 8) as i16;
    }

    /// Ends recording or playback (G_CheckDemoStatus).
    pub fn check_demo_status(&mut self) -> bool {
        if self.timingdemo && self.demoplayback {
            let (start, tic0) = self.timedemo_start.unwrap_or((std::time::Instant::now(), self.gametic));
            let realtics = (start.elapsed().as_millis() as i64 * 35 / 1000) as i64;
            let _ = tic0;
            self.quit_request = Some(format!("timed {} gametics in {} realtics", self.gametic, realtics));
            self.demoplayback = false;
            return true;
        }
        if self.demoplayback {
            if self.singledemo {
                self.demoplayback = false;
                self.quit_request = Some(String::new());
                return true;
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..4 { self.playeringame[i] = false; }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.advancedemo = true;
            return true;
        }
        if self.demorecording {
            self.finish_recording();
            self.quit_request = Some(format!("Demo {} recorded", self.demoname));
            return true;
        }
        false
    }

    /// Writes the end marker and the file.
    pub fn finish_recording(&mut self) {
        if !self.demorecording { return; }
        self.demobuffer.push(0x80);
        if let Err(e) = std::fs::write(&self.demoname, &self.demobuffer) {
            eprintln!("could not write {}: {}", self.demoname, e);
        }
        self.demorecording = false;
    }
}
