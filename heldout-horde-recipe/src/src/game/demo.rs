//! Recordings (chapter 12 §1–§3, chapter 16 §16.5.18).
use super::*;
use std::time::Instant;

#[derive(Debug, Default)]
pub struct DemoState {
    pub playback: bool,
    pub recording: bool,
    pub data: Vec<u8>,
    pub pos: usize,
    /// name of the recording to play (lump or file)
    pub defname: String,
    /// file name being recorded
    pub record_name: String,
    pub maxsize: usize,
    /// rest of the rounded turn while recording (12 §2)
    pub turn_carry: i32,
    /// the key q is held (set by the input side)
    pub quit_key_held: bool,
    pub netdemo: bool,
    pub start_time: Option<Instant>,
    pub start_gametic: i32,
}

impl Game {
    pub fn demo_version_byte(&self) -> u8 {
        match self.version {
            Version::V1666 => 106,
            Version::V17 => 107,
            Version::V18 => 108,
            _ => 109,
        }
    }

    pub fn g_defer_play_demo(&mut self, name: &str) {
        self.demo.defname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    /// 12 §3.1
    pub fn g_do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.demo.defname.clone();
        let Some(l) = self.wad.find(&name) else { self.fatal(&format!("W_GetNumForName: {} not found!", name.to_ascii_uppercase())) };
        let data = self.wad.lump(l).to_vec();
        let expected = self.demo_version_byte();
        let first = data.first().copied().unwrap_or(0);
        let (skill, episode, map, dm, resp, fast, nomon, cp, ingame, pos);
        if first <= 4 && self.version == Version::V12 {
            skill = first as i32;
            episode = data.get(1).copied().unwrap_or(1) as i32;
            map = data.get(2).copied().unwrap_or(1) as i32;
            dm = 0;
            resp = false;
            fast = false;
            nomon = false;
            cp = 0;
            ingame = [3usize, 4, 5, 6].map(|i| data.get(i).copied().unwrap_or(0) != 0);
            pos = 7;
        } else {
            let ok = first == expected || (self.version == Version::V12 && first == 109);
            if !ok || data.len() < 13 {
                self.fatal(&format!(
                    "Demo is from a different game version!\n(read {}, should be {})",
                    first, expected
                ));
            }
            skill = data[1] as i32;
            episode = data[2] as i32;
            map = data[3] as i32;
            dm = data[4] as i32;
            resp = data[5] != 0;
            fast = data[6] != 0;
            nomon = data[7] != 0;
            cp = (data[8] & 3) as usize;
            ingame = [9usize, 10, 11, 12].map(|i| data[i] != 0);
            pos = 13;
        }
        self.deathmatch = dm;
        self.respawnparm = resp;
        self.fastparm = fast;
        self.nomonsters = nomon;
        self.consoleplayer = cp;
        self.playeringame = ingame;
        self.netgame = ingame[1] || self.opts.has("-solo-net") || self.opts.has("-netdemo");
        self.demo.netdemo = self.netgame;
        self.demo.data = data;
        self.demo.pos = pos;
        self.g_init_new(skill, episode, map);
        self.usergame = false;
        self.demo.playback = true;
        self.demo.start_time = Some(Instant::now());
        self.demo.start_gametic = self.gametic;
    }

    /// 12 §3.2: returns false when the recording ended here.
    pub fn demo_read_cmd(&mut self, i: usize) -> bool {
        let d = &self.demo;
        if d.pos >= d.data.len() || d.data[d.pos] == 0x80 {
            self.g_check_demo_status();
            return false;
        }
        let b = |k: usize| d.data.get(d.pos + k).copied().unwrap_or(0);
        let (f, s, t, bt) = (b(0), b(1), b(2), b(3));
        self.demo.pos += 4;
        let c = &mut self.players[i].cmd;
        c.forwardmove = f as i8;
        c.sidemove = s as i8;
        c.angleturn = ((t as u16) << 8) as i16;
        c.buttons = bt;
        true
    }

    /// 12 §2
    pub fn g_record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demo.record_name = format!("{}.lmp", name);
        let mut max = 0x20000;
        if let Some(v) = self.opts.value("-maxdemo") {
            max = v.parse::<usize>().unwrap_or(128) * 1024;
        }
        self.demo.maxsize = max;
        self.demo.data.clear();
        self.demo.recording = true;
    }

    pub fn g_begin_recording(&mut self) {
        let mut h = Vec::new();
        if self.version == Version::V12 {
            h.push(self.gameskill as u8);
            h.push(self.gameepisode as u8);
            h.push(self.gamemap as u8);
        } else {
            h.push(self.demo_version_byte());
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
        self.demo.data = h;
        self.demo.turn_carry = 0;
    }

    pub fn demo_write_cmd(&mut self, i: usize) {
        let cmd = self.players[i].cmd;
        if self.demo.quit_key_held || self.demo.data.len() + 16 > self.demo.maxsize || cmd.forwardmove == -128 {
            self.g_check_demo_status();
            return;
        }
        let t = ((cmd.angleturn as u16) >> 8) as u8;
        self.demo.data.extend_from_slice(&[cmd.forwardmove as u8, cmd.sidemove as u8, t, cmd.buttons]);
        // the player acts on what a playback would read
        self.players[i].cmd.angleturn = ((t as u16) << 8) as i16;
    }

    /// Writes the recording being made (on quit or when it ends).
    pub fn g_finish_recording(&mut self) -> Option<String> {
        if !self.demo.recording {
            return None;
        }
        self.demo.recording = false;
        self.demo.data.push(0x80);
        let name = self.demo.record_name.clone();
        if let Err(e) = std::fs::write(&name, &self.demo.data) {
            eprintln!("can't write {}: {}", name, e);
        }
        Some(name)
    }

    /// 12 §2 end of recording, §3.3 end of playback
    pub fn g_check_demo_status(&mut self) {
        if std::env::var_os("HORDE_DEBUG").is_some() {
            let p = &self.players[self.consoleplayer];
            let pos = p.mo.map(|m| (self.lvl.mobjs[m].x >> 16, self.lvl.mobjs[m].y >> 16)).unwrap_or((0, 0));
            eprintln!("[demo] end gametic {} state {:?} map {}/{} leveltime {} health {} kills {}/{} items {} pos {:?}", self.gametic, self.gamestate, self.gameepisode, self.gamemap, self.leveltime, p.health, p.killcount, self.totalkills, p.itemcount, pos);
        }
        if self.timingdemo {
            let real = self.demo.start_time.map(|t| (t.elapsed().as_secs_f64() * 35.0) as i64).unwrap_or(0);
            let gt = self.gametic - self.demo.start_gametic;
            self.quit_message = Some(format!("timed {} gametics in {} realtics", gt, real));
            self.exit_code = Some(0);
            return;
        }
        if self.demo.playback {
            if self.singledemo {
                self.demo.playback = false;
                self.exit_code = Some(0);
                return;
            }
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
            self.d_advance_demo();
            return;
        }
        if self.demo.recording {
            if let Some(n) = self.g_finish_recording() {
                self.quit_message = Some(format!("Demo {} recorded", n));
            }
            self.exit_code = Some(0);
        }
    }
}
