//! Chapter 12 recordings with the variant's 14-byte header, version 120.
#![allow(dead_code)]
use super::*;
use crate::assets::Assets;
use crate::wad::Wad;

pub const DEMO_VERSION: u8 = 120;

#[derive(Default)]
pub struct DemoState {
    pub buffer: Vec<u8>,
    pub pos: usize,
    pub pending: Option<Vec<u8>>,
    pub pending_name: String,
    pub record_name: Option<String>,
    pub maxsize: usize,
    pub start_time: Option<std::time::Instant>,
    pub start_tic: i32,
    /// set by the platform: the key q is held
    pub quit_key_held: bool,
    pub solo_net: bool,
}

impl Game {
    /// Request a playback (from -playdemo / -timedemo).
    pub fn defer_play_demo(&mut self, data: Vec<u8>, name: &str) {
        self.demo.pending = Some(data);
        self.demo.pending_name = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn do_play_demo(&mut self, wad: &Wad, assets: &Assets) {
        self.gameaction = GameAction::Nothing;
        let data = self.demo.pending.take().unwrap_or_default();
        let v = data.first().copied().unwrap_or(0);
        if v != DEMO_VERSION || data.len() < 14 {
            if self.singledemo {
                crate::fatal(&format!(
                    "Demo is from a different game version!\n(read {}, expected {})",
                    v, DEMO_VERSION
                ));
            }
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
        for i in 0..4 {
            self.playeringame[i] = data[9 + i] != 0;
        }
        self.rivals_param = (data[13] as i32).min(7);
        self.netgame = self.playeringame[1] || self.demo.solo_net;
        self.compute_rivals();
        self.num_rivals = (data[13] as usize).min(7);
        self.demo.buffer = data;
        self.demo.pos = 14;
        self.init_new(wad, assets, skill, episode, map);
        self.demoplayback = true;
        self.usergame = false;
        self.demo.start_time = Some(std::time::Instant::now());
        self.demo.start_tic = self.gametic;
    }

    /// Returns false at the end mark.
    pub fn read_demo_cmd(&mut self, p: usize) -> bool {
        let b = &self.demo.buffer;
        let i = self.demo.pos;
        if i >= b.len() || b[i] == 0x80 || i + 4 > b.len() {
            return false;
        }
        let c = &mut self.players[p].cmd;
        c.forwardmove = b[i] as i8;
        c.sidemove = b[i + 1] as i8;
        c.angleturn = ((b[i + 2] as i8 as i16) as i32 * 256) as i16;
        c.buttons = b[i + 3];
        self.demo.pos += 4;
        true
    }

    /// End of a playback (chapter 12 §3.3).
    pub fn check_demo_status(&mut self) {
        if self.timingdemo {
            let real = self.demo.start_time.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
            let realtics = (real * 35.0) as i64;
            let gametics = self.gametic - self.demo.start_tic;
            self.flow.quit = Some(format!("timed {} gametics in {} realtics", gametics, realtics));
            return;
        }
        self.demoplayback = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..4 {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        if self.singledemo {
            self.flow.quit = Some(String::new());
            return;
        }
        self.flow.advancedemo = true;
    }

    pub fn begin_recording(&mut self) {
        let mut h = vec![
            DEMO_VERSION,
            self.gameskill as u8,
            self.gameepisode as u8,
            self.gamemap as u8,
            self.deathmatch as u8,
            self.respawnparm as u8,
            self.fastparm as u8,
            self.nomonsters as u8,
            self.consoleplayer as u8,
        ];
        for i in 0..4 {
            h.push(self.playeringame[i] as u8);
        }
        h.push(self.num_rivals.min(7) as u8);
        self.demo.buffer = h;
        if self.demo.maxsize == 0 {
            self.demo.maxsize = 131072;
        }
    }

    /// Returns false when the recording ended (the program ends).
    pub fn write_demo_cmd(&mut self, p: usize) -> bool {
        if self.demo.quit_key_held
            || self.demo.buffer.len() + 16 > self.demo.maxsize
            || self.players[p].cmd.forwardmove == -128
        {
            self.end_recording();
            return false;
        }
        let c = self.players[p].cmd;
        let turn = ((c.angleturn as i32 + 128) >> 8) as u8;
        self.demo.buffer.extend_from_slice(&[c.forwardmove as u8, c.sidemove as u8, turn, c.buttons]);
        // the player acts on what a playback would read
        self.players[p].cmd.angleturn = ((turn as i8 as i32) * 256) as i16;
        true
    }

    pub fn end_recording(&mut self) {
        if !self.demorecording {
            return;
        }
        self.demorecording = false;
        self.demo.buffer.push(0x80);
        let name = self.demo.record_name.clone().unwrap_or_else(|| "demo".into());
        let file = format!("{}.lmp", name);
        if let Err(e) = std::fs::write(&file, &self.demo.buffer) {
            eprintln!("could not write {}: {}", file, e);
        }
        self.flow.quit = Some(format!("Demo {} recorded", file));
    }
}
