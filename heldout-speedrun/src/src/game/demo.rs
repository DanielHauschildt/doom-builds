//! Recordings (chapter 12 §1-§3).
use super::*;

pub const DEMOMARKER: u8 = 0x80;

#[derive(Clone, Debug, Default)]
pub struct DemoState {
    pub playback: bool,
    pub recording: bool,
    pub netdemo: bool,
    /// lump or file name of the recording to play next
    pub defdemoname: String,
    pub data: Vec<u8>,
    pub pos: usize,
    /// recording
    pub name: String,
    pub out: Vec<u8>,
    pub maxsize: usize,
}

fn version_byte(v: GameVersion) -> u8 {
    match v {
        GameVersion::V1666 => 106,
        GameVersion::V17 => 107,
        GameVersion::V18 => 108,
        _ => 109,
    }
}

impl Game {
    /// G_DeferedPlayDemo
    pub fn defer_play_demo(&mut self, name: &str) {
        self.demo.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    /// G_DoPlayDemo (§3.1)
    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.demo.defdemoname.clone();
        let lumpname = std::path::Path::new(&name)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let lumpname = if lumpname.to_ascii_lowercase().ends_with(".lmp") {
            lumpname[..lumpname.len() - 4].to_string()
        } else {
            lumpname
        };
        let data = match self.wad.check_num(&lumpname) {
            Some(i) => self.wad.lump(i).to_vec(),
            None => fatal(&format!("W_GetNumForName: {} not found!", lumpname)),
        };
        if data.is_empty() {
            fatal("Demo is empty");
        }
        let mut p = 0usize;
        let rd = |p: &mut usize| -> u8 {
            let v = data.get(*p).copied().unwrap_or(0);
            *p += 1;
            v
        };
        let first = rd(&mut p);
        let (skill, episode, map);
        if first <= 4 {
            if self.version != GameVersion::V12 {
                fatal(&format!(
                    "Demo is from a different game version!\n(read {}, should be {})",
                    first,
                    version_byte(self.version)
                ));
            }
            skill = first as i32;
            episode = rd(&mut p) as i32;
            map = rd(&mut p) as i32;
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
        } else {
            let want = version_byte(self.version);
            let ok = first == want || (self.version == GameVersion::V12 && first == 109);
            if !ok {
                fatal(&format!("Demo is from a different game version!\n(read {}, should be {})", first, want));
            }
            skill = rd(&mut p) as i32;
            episode = rd(&mut p) as i32;
            map = rd(&mut p) as i32;
            self.deathmatch = rd(&mut p) as i32;
            self.respawnparm = rd(&mut p) != 0;
            self.fastparm = rd(&mut p) != 0;
            self.nomonsters = rd(&mut p) != 0;
            self.consoleplayer = (rd(&mut p) & 3) as usize;
        }
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = rd(&mut p) != 0;
        }
        if self.playeringame[1] || self.solonet || self.args.has("-netdemo") {
            self.netgame = true;
            self.demo.netdemo = true;
        }
        self.demo.data = data;
        self.demo.pos = p;
        self.precache = false;
        self.init_new(skill, episode, map);
        self.precache = true;
        self.demo_starttime_ms = self.clock_ms;
        self.usergame = false;
        self.demo.playback = true;
    }

    /// G_ReadDemoTiccmd (§3.2, §3.3)
    pub fn read_demo_ticcmd(&mut self, pn: usize) {
        let d = &self.demo;
        if d.pos >= d.data.len() || d.data[d.pos] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let b = |i: usize| d.data.get(d.pos + i).copied().unwrap_or(0);
        let (f, s, t, bt) = (b(0), b(1), b(2), b(3));
        self.demo.pos += 4;
        let c = &mut self.players[pn].cmd;
        c.forwardmove = f as i8;
        c.sidemove = s as i8;
        c.angleturn = ((t as u16) << 8) as i16;
        c.buttons = bt;
    }

    /// G_WriteDemoTiccmd (§2)
    pub fn write_demo_ticcmd(&mut self, pn: usize) {
        if self.cfg.key_demo_quit >= 0
            && (self.cfg.key_demo_quit as usize) < self.input.gamekeydown.len()
            && self.input.gamekeydown[self.cfg.key_demo_quit as usize]
        {
            self.check_demo_status();
            return;
        }
        if self.demo.out.len() + 16 > self.demo.maxsize {
            self.check_demo_status();
            return;
        }
        let c = self.players[pn].cmd;
        let bytes = [c.forwardmove as u8, c.sidemove as u8, ((c.angleturn as i32 + 128) >> 8) as u8, c.buttons];
        if bytes[0] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        self.demo.out.extend_from_slice(&bytes);
        // the player acts on what a playback would read
        let cm = &mut self.players[pn].cmd;
        cm.forwardmove = bytes[0] as i8;
        cm.sidemove = bytes[1] as i8;
        cm.angleturn = ((bytes[2] as u16) << 8) as i16;
        cm.buttons = bytes[3];
    }

    /// G_RecordDemo
    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demo.name = format!("{}.lmp", name);
        let mut maxsize = 0x20000usize;
        if let Some(v) = self.args.value("-maxdemo") {
            let n = gameloop::atoi(&v);
            if n > 0 {
                maxsize = n as usize * 1024;
            }
        }
        self.demo.maxsize = maxsize;
        self.demo.out.clear();
        self.demo.recording = true;
    }

    /// G_BeginRecording: the header (§1.1).
    pub fn begin_recording(&mut self) {
        let mut h = Vec::new();
        if self.version == GameVersion::V12 {
            h.push(self.gameskill as u8);
            h.push(self.gameepisode as u8);
            h.push(self.gamemap as u8);
        } else {
            h.push(version_byte(self.version));
            h.push(self.gameskill as u8);
            h.push(self.gameepisode as u8);
            h.push(self.gamemap as u8);
            h.push(self.deathmatch as u8);
            h.push(self.respawnparm as u8);
            h.push(self.fastparm as u8);
            h.push(self.nomonsters as u8);
            h.push(self.consoleplayer as u8);
        }
        for i in 0..MAXPLAYERS {
            h.push(self.playeringame[i] as u8);
        }
        self.demo.out = h;
    }

    /// Write the recording with its end mark.
    pub fn end_recording(&mut self) {
        if !self.demo.recording {
            return;
        }
        self.demo.out.push(DEMOMARKER);
        let _ = std::fs::write(&self.demo.name, &self.demo.out);
        self.demo.recording = false;
    }

    /// G_CheckDemoStatus (§3.3, §2)
    pub fn check_demo_status(&mut self) {
        if self.timingdemo {
            let realtics = (self.clock_ms.saturating_sub(self.demo_starttime_ms)) * 35 / 1000;
            self.exit_message = Some(format!("timed {} gametics in {} realtics", self.gametic, realtics));
            self.demo.playback = false;
            self.quit_now();
            return;
        }
        if self.demo.playback {
            if self.singledemo {
                self.demo.playback = false;
                self.quit_now();
                return;
            }
            self.demo.playback = false;
            self.demo.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.advance_demo();
            return;
        }
        if self.demo.recording {
            let name = self.demo.name.clone();
            self.end_recording();
            self.exit_message = Some(format!("Demo {} recorded", name));
            self.quit_now();
        }
    }

    /// End the program at the end of this tic (settings are written).
    pub fn quit_now(&mut self) {
        self.quit();
    }
}
