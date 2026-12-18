//! Recordings (chapter 12 §1-§3).
use super::*;

const DEMOMARKER: u8 = 0x80;

impl Game {
    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let lump = match self.wad.check_num(&self.defdemoname) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", self.defdemoname)),
        };
        let data = self.wad.lump(lump).to_vec();
        self.demobuffer = data;
        self.demo_p = 0;
        let b = |g: &mut Game| -> u8 {
            let v = g.demobuffer.get(g.demo_p).copied().unwrap_or(DEMOMARKER);
            g.demo_p += 1;
            v
        };
        let ver = b(self);
        if ver != 109 && !(self.version == Version::V12 && ver <= 4) {
            fatal(&format!(
                "Demo is from a different game version!\n(read {}, should be 109)\n\n*** You may need to upgrade your version of Doom to v1.9. ***\n    See: https://www.doomworld.com/classicdoom/info/patches.php\n    This appears to be v1.9.",
                ver
            ));
        }
        let (skill, episode, map);
        if self.version == Version::V12 && ver <= 4 {
            // version 1.2: no version byte, 7 byte header
            skill = ver as i32;
            episode = b(self) as i32;
            map = b(self) as i32;
            for i in 0..4 {
                self.playeringame[i] = b(self) != 0;
            }
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
        } else {
            skill = b(self) as i32;
            episode = b(self) as i32;
            map = b(self) as i32;
            self.deathmatch = b(self) as i32;
            self.respawnparm = b(self) != 0;
            self.fastparm = b(self) != 0;
            self.nomonsters = b(self) != 0;
            self.consoleplayer = (b(self) & 3) as usize;
            for i in 0..4 {
                self.playeringame[i] = b(self) != 0;
            }
        }
        if self.playeringame[1] || self.netdemo {
            self.netgame = true;
            self.netdemo = true;
        }
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.demoplayback = true;
        self.timedemo_start = Some(std::time::Instant::now());
        self.timedemo_starttic = self.gametic;
    }

    pub fn read_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        if self.demobuffer.get(self.demo_p).copied().unwrap_or(DEMOMARKER) == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let g = |s: &Game, i: usize| s.demobuffer.get(s.demo_p + i).copied().unwrap_or(0);
        cmd.forwardmove = g(self, 0) as i8;
        cmd.sidemove = g(self, 1) as i8;
        cmd.angleturn = ((g(self, 2) as u16) << 8) as i16;
        cmd.buttons = g(self, 3);
        self.demo_p += 4;
    }

    pub fn write_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        if self.inp.keydown[self.ctl.key_demo_quit as usize] {
            self.check_demo_status();
            return;
        }
        let start = self.demo_p;
        let bytes = [cmd.forwardmove as u8, cmd.sidemove as u8, ((cmd.angleturn as i32 + 128) >> 8) as u8, cmd.buttons];
        if self.demo_p + 16 > self.demo_maxsize {
            self.check_demo_status();
            return;
        }
        self.demobuffer.truncate(start);
        self.demobuffer.extend_from_slice(&bytes);
        if bytes[0] == DEMOMARKER {
            // forward -128 is the end mark: the recording ends before this command
            self.demobuffer.truncate(start);
            self.check_demo_status();
            return;
        }
        // the game uses what a later playback would read
        cmd.forwardmove = bytes[0] as i8;
        cmd.sidemove = bytes[1] as i8;
        cmd.angleturn = ((bytes[2] as u16) << 8) as i16;
        cmd.buttons = bytes[3];
        self.demo_p += 4;
    }

    pub fn record_demo(&mut self, name: &str, maxdemo_kb: Option<i32>) {
        self.usergame = false;
        self.demoname = format!("{}.lmp", name);
        self.demo_maxsize = match maxdemo_kb {
            Some(k) => (k.max(0) as usize) * 1024,
            None => 0x20000,
        };
        self.demobuffer.clear();
        self.demo_p = 0;
        self.demorecording = true;
    }

    pub fn begin_recording(&mut self) {
        self.demobuffer.clear();
        let mut h = vec![
            109u8,
            self.skill as u8,
            self.episode as u8,
            self.map as u8,
            self.deathmatch as u8,
            self.respawnparm as u8,
            self.fastparm as u8,
            self.nomonsters as u8,
            self.consoleplayer as u8,
        ];
        for i in 0..4 {
            h.push(self.playeringame[i] as u8);
        }
        self.demobuffer = h;
        self.demo_p = self.demobuffer.len();
    }

    /// Writes the recording being made (on quitting or a fatal error).
    pub fn finish_recording(&mut self) {
        if self.demorecording {
            self.demobuffer.truncate(self.demo_p);
            self.demobuffer.push(DEMOMARKER);
            let _ = std::fs::write(&self.demoname, &self.demobuffer);
            self.demorecording = false;
        }
    }

    /// G_CheckDemoStatus
    pub fn check_demo_status(&mut self) -> bool {
        if self.timingdemo {
            let real = self.timedemo_start.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
            let realtics = (real * 35.0) as i64;
            let fps = if real > 0.0 { (self.gametic - self.timedemo_starttic) as f64 / real } else { 0.0 };
            self.quit_message = Some(format!("timed {} gametics in {} realtics ({:.1} fps)", self.gametic, realtics, fps));
            self.quit_requested = true;
            self.demoplayback = false;
            return true;
        }
        if self.demoplayback {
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
            if self.singledemo {
                self.quit_requested = true;
            } else {
                self.advance_demo();
            }
            return true;
        }
        if self.demorecording {
            self.finish_recording();
            self.quit_message = Some(format!("Demo {} recorded", self.demoname));
            self.quit_requested = true;
        }
        false
    }
}
