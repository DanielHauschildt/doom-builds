//! Chapter 11 §1 to §5: which sounds start, where they come from, and the music. No device here: the front end
//! takes the commands out of `Sound::cmds` (see `mixer.rs`).
use crate::math::*;
use crate::tables::*;
use crate::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Src { None, Obj(Id), Sector(u32), Button(u32) }
#[derive(Clone, Copy, Debug)]
pub enum SndCmd {
    Start { ch: usize, sfx: i32, vol: i32, sep: i32, pitch: i32 },
    Update { ch: usize, vol: i32, sep: i32 },
    Stop { ch: usize },
    Music { num: i32, looping: bool },
    Pause(bool),
}
#[derive(Clone, Copy)]
pub struct Chan { pub sfx: i32, pub src: Src }
pub struct Sound {
    pub chans: Vec<Option<Chan>>,
    pub cmds: Vec<SndCmd>,
    /// set by the front end: somebody takes the commands
    pub wanted: bool,
    /// set by the front end: channels whose sound has ended
    pub finished: u64,
    pub music: i32,
}
impl Default for Sound {
    fn default() -> Self { Sound { chans: vec![None; 8], cmds: Vec::new(), wanted: false, finished: 0, music: 0 } }
}

impl Game {
    fn snd_cmd(&mut self, c: SndCmd) {
        if self.snd.wanted {
            self.snd.cmds.push(c);
        }
    }
    fn src_pos(&self, s: Src) -> (i32, i32) {
        match s {
            Src::None => (0, 0),
            Src::Obj(o) => (self.obj[o].x, self.obj[o].y),
            Src::Sector(i) => (self.sectors[i as usize].cx, self.sectors[i as usize].cy),
            Src::Button(k) => (self.buttons.get(k as usize + 1).map_or(0, |b| b.timer), 0),
        }
    }
    fn sfx_volume(&self) -> i32 { self.set.sfx_volume * 8 }
    /// §2: volume and direction, or nothing if it can't be heard.
    fn hear(&self, src: Src) -> Option<(i32, i32)> {
        let l = self.local_body()?;
        let (x, y) = self.src_pos(src);
        let mut d = approx_dist(l.x.wrapping_sub(x), l.y.wrapping_sub(y));
        let far = 1200 * U;
        if d > far {
            if self.map != 8 {
                return None;
            }
            d = far;
        }
        let a = point_to_angle(l.x, l.y, x, y);
        let a = if a > l.angle { a.wrapping_sub(l.angle) } else { a.wrapping_sub(l.angle).wrapping_sub(1) };
        let sep = 128 - (fmul(96 * U, sine(a)) >> 16);
        let v = self.sfx_volume();
        let n = (far - d) >> 16;
        let vol = if d < 200 * U {
            v
        } else if self.map == 8 {
            15 + (v - 15) * n / 1000
        } else {
            v * n / 1000
        };
        if vol > 0 { Some((vol, sep)) } else { None }
    }
    fn at_listener(&self, src: Src) -> bool { src == Src::None || matches!(src, Src::Obj(o) if o == self.players[self.localplayer].mo) }
    /// §3
    pub fn sound(&mut self, src: Src, sfx: i32) {
        if !(1..SOUNDS.len() as i32).contains(&sfx) {
            fatal(format!("bad sound number {sfx}"));
        }
        let s = &SOUNDS[sfx as usize];
        let mut vol = self.sfx_volume();
        let mut sep = 128;
        let mut pitch = 128;
        if s.link != 0 {
            pitch = s.pitch;
            vol = (vol + s.volume).min(self.sfx_volume());
            if vol < 1 {
                return;
            }
        }
        if !self.at_listener(src) {
            let Some((v, d)) = self.hear(src) else { return };
            vol = v;
            sep = d;
            if let Some(l) = self.local_body() {
                if (l.x, l.y) == self.src_pos(src) {
                    sep = 128;
                }
            }
        }
        if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            let d = self.display_draw();
            if self.set.snd_pitchshift != 0 {
                pitch += if (SFX_SAWUP..=SFX_SAWHIT).contains(&sfx) { 8 - (d & 15) } else { 16 - (d & 31) };
                pitch = pitch.clamp(0, 255);
            }
        }
        self.sound_stop(src);
        let ch = match self.snd.chans.iter().position(|c| c.is_none()) {
            Some(c) => c,
            None => {
                let Some(c) = self.snd.chans.iter().position(|c| c.is_some_and(|c| SOUNDS[c.sfx as usize].priority >= s.priority)) else { return };
                self.snd_cmd(SndCmd::Stop { ch: c });
                c
            }
        };
        self.snd.chans[ch] = Some(Chan { sfx, src });
        self.snd.finished &= !(1 << (ch & 63));
        let sfx = if s.link != 0 { s.link } else { sfx };
        self.snd_cmd(SndCmd::Start { ch, sfx, vol, sep, pitch });
    }
    pub fn sound_stop(&mut self, src: Src) {
        if let Some(c) = self.snd.chans.iter().position(|c| c.is_some_and(|c| c.src == src)) {
            self.snd.chans[c] = None;
            self.snd_cmd(SndCmd::Stop { ch: c });
        }
    }
    /// §4: once per picture.
    pub fn sound_update(&mut self) {
        for ch in 0..self.snd.chans.len() {
            let Some(c) = self.snd.chans[ch] else { continue };
            if self.snd.finished >> (ch & 63) & 1 != 0 {
                self.snd.chans[ch] = None;
                self.snd.finished &= !(1 << (ch & 63));
                self.snd_cmd(SndCmd::Stop { ch });
            } else if !self.at_listener(c.src) {
                match self.hear(c.src) {
                    Some((vol, sep)) => self.snd_cmd(SndCmd::Update { ch, vol, sep }),
                    None => {
                        self.snd.chans[ch] = None;
                        self.snd_cmd(SndCmd::Stop { ch });
                    }
                }
            }
        }
    }
    pub fn set_channels(&mut self) {
        self.snd.chans = vec![None; self.set.snd_channels.clamp(1, 64) as usize];
    }
    // ---- §5 ----
    pub fn music(&mut self, num: i32, looping: bool) {
        if !(1..MUSIC.len() as i32).contains(&num) {
            fatal(format!("bad music number {num}"));
        }
        if self.snd.music == num {
            return;
        }
        if self.wad.find(&format!("D_{}", MUSIC[num as usize])).is_none() {
            fatal(format!("music D_{} not found", MUSIC[num as usize].to_uppercase()));
        }
        self.snd.music = num;
        self.snd_cmd(SndCmd::Music { num, looping });
    }
    /// All sounds stop, and the music of the level starts.
    pub fn sound_level_start(&mut self) {
        for ch in 0..self.snd.chans.len() {
            if self.snd.chans[ch].take().is_some() {
                self.snd_cmd(SndCmd::Stop { ch });
            }
        }
        let n = if self.doom2() {
            MUS_RUNNIN + self.map - 1
        } else if self.episode >= 4 {
            [MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9][(self.map - 1) as usize]
        } else {
            MUS_E1M1 + (self.episode - 1) * 9 + self.map - 1
        };
        self.music(n, true);
    }
}
