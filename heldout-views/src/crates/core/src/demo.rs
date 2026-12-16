//! Chapter 12 §1 to §3: recordings.
use crate::*;

#[derive(Default)]
pub struct Demo {
    pub data: Vec<u8>,
    pub pos: usize,
    pub playing: bool,
    /// lump to play (the pending change)
    pub name: String,
    /// started by -playdemo or -timedemo: the program ends after it
    pub single: bool,
    pub timed: bool,
    /// the marker was read and the program ends: this tic doesn't count
    pub ended: bool,
    /// set when the level of the recording has been loaded
    pub started: bool,
    pub recording: bool,
    pub out: Vec<u8>,
    pub out_name: String,
    pub out_max: usize,
}

impl Game {
    /// The header: skill, episode, map, deathmatch, respawn, fast, no monsters, local player, players; and its length.
    fn demo_header(&self, d: &[u8]) -> ([i32; 12], usize) {
        let first = d.first().copied().unwrap_or(0);
        let want = self.version.demo_number();
        let short = first <= 4;
        let ok = if short { self.version == Version::V12 } else { first == want };
        if !ok {
            fatal(format!("Demo is from a different game version! (read {first}, should be {want})"));
        }
        let g = |i: usize| d.get(i).copied().unwrap_or(0) as i32;
        if short {
            ([g(0), g(1), g(2), 0, 0, 0, 0, 0, g(3), g(4), g(5), g(6)], 7)
        } else {
            (std::array::from_fn(|i| g(i + 1)), 13)
        }
    }
    pub(crate) fn do_play_demo(&mut self) {
        let name = self.demo.name.clone();
        let Some(l) = self.wad.find(&name) else { fatal(format!("recording {name} not found")) };
        let data = self.wad.data(l).to_vec();
        let (h, len) = self.demo_header(&data);
        self.demo.data = data;
        self.demo.pos = len;
        self.pending = Pending::None;
        self.deathmatch = h[3];
        self.opt.respawn = h[4] != 0;
        self.opt.fast = h[5] != 0;
        self.opt.nomonsters = h[6] != 0;
        self.localplayer = (h[7] & 3) as usize;
        for i in 0..4 {
            self.ingame[i] = h[8 + i] != 0;
        }
        if self.ingame[1] || self.opt.solonet {
            self.netgame = true;
        }
        self.init_new(h[0], h[1], h[2]);
        self.usergame = false;
        self.demo.playing = true;
        self.demo.started = true;
    }
    /// Reads the command of a player. False: the program ends here.
    pub(crate) fn read_demo_cmd(&mut self, i: usize) -> bool {
        let d = &self.demo;
        let end = d.pos >= d.data.len() || d.data[d.pos] == 0x80;
        if end {
            return self.end_playback();
        }
        let g = |k: usize| d.data.get(d.pos + k).copied().unwrap_or(0);
        let b = [g(0), g(1), g(2), g(3)];
        self.demo.pos += 4;
        let c = &mut self.players[i].cmd;
        c.forward = b[0] as i8;
        c.side = b[1] as i8;
        c.turn = ((b[2] as u16) << 8) as i16;
        c.buttons = b[3];
        true
    }
    fn end_playback(&mut self) -> bool {
        self.demo.playing = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..4 {
            self.ingame[i] = false;
        }
        self.opt.respawn = false;
        self.opt.fast = false;
        self.opt.nomonsters = false;
        self.localplayer = 0;
        if self.demo.single {
            self.demo.ended = true;
            self.quit = true;
            return false;
        }
        self.title.advance = true;
        true
    }
    // ---- §2 ----
    pub fn begin_recording(&mut self, name: &str, max: usize) {
        self.demo.recording = true;
        self.demo.out_name = format!("{name}.lmp");
        self.demo.out_max = max;
        let mut h = Vec::new();
        if self.version != Version::V12 {
            h.push(self.version.demo_number());
        }
        h.extend([self.skill as u8, self.episode as u8, self.map as u8]);
        if self.version != Version::V12 {
            h.extend([self.deathmatch as u8, self.opt.respawn as u8, self.opt.fast as u8, self.opt.nomonsters as u8, self.localplayer as u8]);
        }
        h.extend(self.ingame.map(|b| b as u8));
        self.demo.out = h;
    }
    /// Writes a command and lets the player act on what a playback would read. False: the recording ended.
    pub(crate) fn write_demo_cmd(&mut self, i: usize) -> bool {
        let q = self.set.key_demo_quit;
        let c = &mut self.players[i].cmd;
        if (q > 0 && self.input.keys[(q & 255) as usize]) || self.demo.out.len() + 16 > self.demo.out_max || c.forward == -128 {
            self.finish_recording();
            return false;
        }
        let turn = ((c.turn as i32 + 128) >> 8) as u8;
        self.demo.out.extend([c.forward as u8, c.side as u8, turn, c.buttons]);
        c.turn = ((turn as u16) << 8) as i16;
        true
    }
    /// Ends a recording with its mark. Also called at a fatal error.
    pub fn finish_recording(&mut self) {
        if !self.demo.recording {
            return;
        }
        self.demo.recording = false;
        self.demo.out.push(0x80);
        let (n, d) = (self.demo.out_name.clone(), std::mem::take(&mut self.demo.out));
        self.store.write(&n, &d);
        self.demo.ended = true;
        self.quit = true;
        self.quit_msg = format!("Demo {n} recorded");
    }
}
