//! Sound effects (chapter 11). Music is only chosen, not played.
use crate::data::*;
use crate::fatal;
use crate::game::*;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Chan {
    pub org: Org,
    pub sfx: usize,
    pub vol: i32,
    pub sep: i32,
    /// position in 65536ths of a sample
    pos: u64,
    step: u64,
    pcm: Rc<Vec<u8>>,
}
pub struct Sound {
    pub ch: Vec<Option<Chan>>,
    /// setting x 8
    pub volume: i32,
    /// false: nobody listens, the sounds aren't loaded
    pub on: bool,
    pub music: String,
    cache: HashMap<usize, (Rc<Vec<u8>>, u64)>,
}
impl Sound {
    pub fn new(channels: usize, on: bool) -> Sound {
        Sound { ch: (0..channels).map(|_| None).collect(), volume: 64, on, music: String::new(), cache: HashMap::new() }
    }
    pub fn stop_all(&mut self) {
        self.ch.iter_mut().for_each(|c| *c = None);
    }
    pub fn stop(&mut self, org: Org) {
        if let Some(c) = self.ch.iter_mut().find(|c| c.as_ref().is_some_and(|c| c.org == org)) {
            *c = None;
        }
    }
    /// mixes n stereo frames at 11025 Hz and lets the sounds go on
    pub fn mix(&mut self, n: usize) -> Vec<i16> {
        let mut sum = vec![0i32; n * 2];
        for (i, c) in self.ch.iter_mut().enumerate() {
            let Some(c) = c else { continue };
            let (l, r) = ((254 - c.sep) * c.vol / 127, c.sep * c.vol / 127);
            for f in 0..n {
                let Some(&s) = c.pcm.get((c.pos >> 16) as usize) else { break };
                if i < 16 {
                    let s = (s as i32 - 128) * 256;
                    sum[f * 2] += s * l / 255;
                    sum[f * 2 + 1] += s * r / 255;
                }
                c.pos += c.step;
            }
        }
        sum.iter().map(|&s| s.clamp(-32768, 32767) as i16).collect()
    }
}

impl Game {
    pub fn sound(&mut self, org: Org, name: &str) {
        let n = self.sfx_num(name);
        self.start_sound(org, n);
    }
    pub fn sfx_num(&self, name: &str) -> i32 {
        self.d.sfx.iter().position(|s| s.name == name).unwrap_or_else(|| fatal(&format!("unknown sound {name}"))) as i32
    }
    fn org_pos(&self, o: Org) -> (i32, i32) {
        match o {
            Org::Nowhere => (0, 0),
            Org::Mobj(m) => (self.mobjs[m as usize].x, self.mobjs[m as usize].y),
            Org::Sector(s) => self.l.sectors[s].soundorg,
            Org::Button(i) => (self.buttons.get(i + 1).map_or(0, |b| b.timer), 0),
        }
    }
    fn is_listener(&self, o: Org) -> bool {
        let mo = self.players[self.consoleplayer].mo;
        o == Org::Nowhere || mo < 0 || o == Org::Mobj(mo)
    }
    /// volume and direction of a sound from another source, None: not audible (§2.2, §2.3)
    fn hear(&self, o: Org) -> Option<(i32, i32)> {
        let m = &self.mobjs[self.players[self.consoleplayer].mo as usize];
        let (x, y) = self.org_pos(o);
        let v = self.snd.volume;
        let mut dist = aprox(m.x.wrapping_sub(x), m.y.wrapping_sub(y));
        if dist > 1200 * FU {
            if self.map != 8 {
                return None;
            }
            dist = 1200 * FU;
        }
        let mut a = angle_to(m.x, m.y, x, y);
        a = if a > m.angle { a.wrapping_sub(m.angle) } else { a.wrapping_sub(m.angle).wrapping_sub(1) };
        let sep = 128 - (fmul(96 * FU, sina(a)) >> 16);
        let n = (1200 * FU - dist) >> 16;
        let vol = if dist < 200 * FU {
            v
        } else if self.map == 8 {
            15 + (v - 15) * n / 1000
        } else {
            v * n / 1000
        };
        (vol > 0).then_some((vol, sep))
    }
    pub fn start_sound(&mut self, org: Org, n: i32) {
        if n < 1 || n > 109 {
            fatal(&format!("Bad sfx #: {n}"));
        }
        let mut n = n as usize;
        if n >= self.d.sfx.len() {
            return;
        }
        let mut vol = self.snd.volume;
        let prio = self.d.sfx[n].prio;
        let id = n;
        if self.d.sfx[n].link > 0 {
            vol += self.d.sfx[n].volume;
            if vol < 1 {
                return;
            }
            vol = vol.min(self.snd.volume);
            n = self.d.sfx[n].link as usize;
        }
        let mut sep = 128;
        if !self.is_listener(org) {
            let Some((v, s)) = self.hear(org) else { return };
            vol = v;
            let m = &self.mobjs[self.players[self.consoleplayer].mo as usize];
            if self.org_pos(org) != (m.x, m.y) {
                sep = s;
            }
        }
        if id != 32 && id != 87 {
            self.mrandom();
        }
        self.snd.stop(org);
        let free = self.snd.ch.iter().position(|c| c.is_none()).or_else(|| {
            self.snd.ch.iter().position(|c| c.as_ref().is_some_and(|c| self.d.sfx[c.sfx].prio >= prio))
        });
        let Some(c) = free else { return };
        let (pcm, step) = if self.snd.on { self.load_sfx(n) } else { (Rc::new(vec![]), 65536) };
        self.snd.ch[c] = Some(Chan { org, sfx: id, vol, sep, pos: 0, step, pcm });
    }
    fn load_sfx(&mut self, n: usize) -> (Rc<Vec<u8>>, u64) {
        if let Some(x) = self.snd.cache.get(&n) {
            return x.clone();
        }
        let b = self.wad.get(&format!("DS{}", self.d.sfx[n].name));
        let mut r = (Rc::new(vec![]), 65536);
        if b.len() >= 8 && b[0] == 3 && b[1] == 0 {
            let rate = u16::from_le_bytes([b[2], b[3]]) as u64;
            let c = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
            if c <= b.len() - 8 && c > 48 {
                r = (Rc::new(b[8 + 16..8 + c - 16].to_vec()), rate * 65536 / 11025);
            }
        }
        self.snd.cache.insert(n, r.clone());
        r
    }
    /// Once per picture (§4)
    pub fn update_sounds(&mut self) {
        for i in 0..self.snd.ch.len() {
            let Some(c) = &self.snd.ch[i] else { continue };
            if (c.pos >> 16) as usize >= c.pcm.len() {
                self.snd.ch[i] = None;
                continue;
            }
            if self.is_listener(c.org) {
                continue;
            }
            let h = self.hear(c.org);
            match (h, &mut self.snd.ch[i]) {
                (Some((v, s)), Some(c)) => {
                    c.vol = v;
                    c.sep = s;
                }
                _ => self.snd.ch[i] = None,
            }
        }
    }

    // ------------------------------------------------------------ music (§5)
    pub fn change_music(&mut self, name: &str, _looping: bool) {
        if self.snd.music != name {
            self.snd.music = name.to_string();
        }
    }
    pub fn level_music(&mut self) {
        let n = if self.doom2() {
            let first = self.d.music.iter().position(|m| m == "runnin").unwrap_or(0);
            self.d.music.get(first + self.map as usize - 1).cloned().unwrap_or_else(|| fatal("Bad music number"))
        } else if self.episode < 4 {
            format!("e{}m{}", self.episode, self.map)
        } else {
            ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"][(self.map as usize - 1) % 9].to_string()
        };
        self.change_music(&n, true);
    }
}
