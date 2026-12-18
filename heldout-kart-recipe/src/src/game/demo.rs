//! Chapter 12 recordings with kart §9 (version 120, 14-byte header).
use super::*;

pub const DEMO_VERSION: u8 = 120;

#[derive(Default)]
pub struct DemoState {
    pub play: Vec<u8>,
    pub pos: usize,
    pub name: String,
    /// started from the command line (-playdemo / -timedemo)
    pub singledemo: bool,
    pub timedemo: bool,
    pub solo_net: bool,
    pub rec: Vec<u8>,
    pub rec_name: String,
    pub maxsize: usize,
    /// the key q is held (set by the input layer)
    pub quit_key_held: bool,
    pub start_time: Option<std::time::Instant>,
    pub start_gametic: i32,
    pub finished_message: Option<String>,
}

impl Game {
    pub fn defer_play_demo(&mut self, name: &str) {
        self.demo.name = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = match self.wad.get(&self.demo.name) {
            Some(d) => d.to_vec(),
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", self.demo.name)),
        };
        if data.is_empty() || data[0] != DEMO_VERSION || data.len() < 14 {
            let v = data.first().copied().unwrap_or(0);
            if self.demo.singledemo {
                crate::fatal(&format!(
                    "Demo is from a different game version!\n(read {}, expected {})",
                    v, DEMO_VERSION
                ));
            }
            // title loop: this step ends at once
            self.flow.advancedemo = true;
            return;
        }
        let skill = data[1] as i32;
        let episode = data[2] as i32;
        let map = data[3] as i32;
        self.deathmatch = data[4] as i32;
        self.respawnparm = data[5] != 0;
        self.fastparm = data[6] != 0;
        self.nomonsters = data[7] != 0;
        self.consoleplayer = (data[8] & 3) as usize;
        for p in 0..4 {
            self.playeringame[p] = data[9 + p] != 0;
        }
        self.rivals_option = Some((data[13] as usize).min(7));
        self.netgame = self.playeringame[1] || self.demo.solo_net;
        self.demo.play = data;
        self.demo.pos = 14;
        self.init_new(skill, episode, map);
        self.demoplayback = true;
        self.usergame = false;
        self.demo.start_time = Some(std::time::Instant::now());
        self.demo.start_gametic = self.gametic;
    }

    pub fn read_demo_cmd(&mut self, p: usize) {
        let d = &self.demo.play;
        let pos = self.demo.pos;
        if pos >= d.len() || d[pos] == 0x80 {
            self.end_demo_playback();
            return;
        }
        let get = |i: usize| d.get(pos + i).copied().unwrap_or(0);
        let c = &mut self.players[p].cmd;
        c.forwardmove = get(0) as i8;
        c.sidemove = get(1) as i8;
        c.angleturn = ((get(2) as i8 as i16) as i32 * 256) as i16;
        c.buttons = get(3);
        self.demo.pos += 4;
    }

    fn end_demo_playback(&mut self) {
        if self.demo.timedemo {
            let real = self.demo.start_time.map(|t| (t.elapsed().as_secs_f64() * 35.0) as i64).unwrap_or(0);
            let msg = format!("timed {} gametics in {} realtics", self.gametic - self.demo.start_gametic, real);
            self.demo.finished_message = Some(msg);
            self.demoplayback = false;
            self.flow.quit = true;
            return;
        }
        self.demoplayback = false;
        if self.demo.singledemo {
            self.flow.quit = true;
            return;
        }
        self.netgame = false;
        self.deathmatch = 0;
        for p in 1..4 {
            self.playeringame[p] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.flow.advancedemo = true;
    }

    pub fn begin_recording(&mut self, name: &str) {
        let mut name = name.to_string();
        if !name.to_ascii_lowercase().ends_with(".lmp") {
            name.push_str(".lmp");
        }
        self.demo.rec_name = name;
        if self.demo.maxsize == 0 {
            self.demo.maxsize = 0x20000;
        }
        let r = &mut self.demo.rec;
        r.clear();
        r.push(DEMO_VERSION);
        r.push(self.gameskill as u8);
        r.push(self.gameepisode as u8);
        r.push(self.gamemap as u8);
        r.push(self.deathmatch as u8);
        r.push(self.respawnparm as u8);
        r.push(self.fastparm as u8);
        r.push(self.nomonsters as u8);
        r.push(self.consoleplayer as u8);
        for p in 0..4 {
            r.push(self.playeringame[p] as u8);
        }
        r.push(self.totalrivals as u8);
        self.demorecording = true;
    }

    pub fn write_demo_cmd(&mut self, p: usize) {
        let c = self.players[p].cmd;
        if self.demo.quit_key_held || self.demo.rec.len() + 16 > self.demo.maxsize || c.forwardmove == -128 {
            self.end_recording();
            return;
        }
        let turn = ((c.angleturn as i32 + 128) >> 8) as i8;
        self.demo.rec.extend_from_slice(&[c.forwardmove as u8, c.sidemove as u8, turn as u8, c.buttons]);
        // act on what a playback would read
        self.players[p].cmd.angleturn = (turn as i16) << 8;
    }

    pub fn end_recording(&mut self) {
        if !self.demorecording {
            return;
        }
        self.demo.rec.push(0x80);
        if let Err(e) = std::fs::write(&self.demo.rec_name, &self.demo.rec) {
            eprintln!("can't write {}: {}", self.demo.rec_name, e);
        }
        self.demorecording = false;
        self.demo.finished_message = Some(format!("Demo {} recorded", self.demo.rec_name));
        self.flow.quit = true;
    }
}
