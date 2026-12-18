//! Pure-Rust mixer for sound effects (chapter 11 §6) and music (§7, §8). No SDL here: the window's audio
//! callback calls [`Mixer::render`]; the game's commands arrive through [`Mixer::apply`].
pub mod music;
mod opl;

use crate::game::sound::{parse_sound_lump, pitch_speed, SoundCmd, AUDIBLE_CHANNELS};
use crate::game::wad::Wad;
use std::collections::HashMap;
use std::sync::Arc;

/// A decoded sound lump: signed samples (−128..127) and their rate.
struct Sample {
    data: Vec<i8>,
    rate: u32,
}

struct Voice {
    sample: Arc<Sample>,
    /// position in source samples
    pos: f64,
    /// source samples per output sample
    step: f64,
    left: i32,
    right: i32,
    handle: u32,
}

pub struct Mixer {
    rate: u32,
    lumps: Vec<Arc<Vec<u8>>>,
    cache: HashMap<usize, Option<Arc<Sample>>>,
    voices: Vec<Option<Voice>>,
    music: music::MusicPlayer,
    mix_buf: Vec<f64>,
}

/// Loudness left and right (§6.2), each 0..254 meaning n ÷ 255 of full scale.
pub fn side_levels(volume: i32, sep: i32) -> (i32, i32) {
    let v = volume.clamp(0, 127);
    let d = sep.clamp(0, 254);
    ((254 - d) * v / 127, d * v / 127)
}

impl Mixer {
    pub fn new(wad: &Wad, rate: u32) -> Mixer {
        Mixer {
            rate: rate.max(1),
            lumps: wad.lumps.iter().map(|l| l.data.clone()).collect(),
            cache: HashMap::new(),
            voices: (0..AUDIBLE_CHANNELS).map(|_| None).collect(),
            music: music::MusicPlayer::new(wad.get("GENMIDI"), rate.max(1)),
            mix_buf: Vec::new(),
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Changes the output rate (when the device didn't accept the one asked for).
    pub fn set_rate(&mut self, rate: u32) {
        let rate = rate.max(1);
        for v in self.voices.iter_mut().flatten() {
            v.step = v.step * self.rate as f64 / rate as f64;
        }
        self.rate = rate;
        self.music.set_rate(rate);
    }

    /// Is music being played (false also when the lump was invalid)?
    pub fn music_playing(&self) -> bool {
        self.music.is_playing()
    }

    fn sample(&mut self, lump: usize) -> Option<Arc<Sample>> {
        if let Some(s) = self.cache.get(&lump) {
            return s.clone();
        }
        let s = self.lumps.get(lump).and_then(|d| {
            let (rate, n) = parse_sound_lump(d)?;
            // the first and the last 16 sample bytes are not played
            let data = d[8 + 16..8 + 16 + n].iter().map(|&b| (b as i32 - 128) as i8).collect();
            Some(Arc::new(Sample { data, rate }))
        });
        self.cache.insert(lump, s.clone());
        s
    }

    /// Carries out the game's commands, in order.
    pub fn apply(&mut self, cmds: Vec<SoundCmd>) {
        for c in cmds {
            match c {
                SoundCmd::Start { channel, lump, volume, sep, pitch, handle } => {
                    if channel >= self.voices.len() {
                        continue;
                    }
                    let s = lump.and_then(|l| self.sample(l));
                    self.voices[channel] = s.map(|sample| {
                        let (left, right) = side_levels(volume, sep);
                        let step = sample.rate as f64 / self.rate as f64 * pitch_speed(pitch);
                        Voice { sample, pos: 0.0, step, left, right, handle }
                    });
                }
                SoundCmd::Update { channel, volume, sep, handle } => {
                    if let Some(Some(v)) = self.voices.get_mut(channel) {
                        if v.handle == handle {
                            let (l, r) = side_levels(volume, sep);
                            v.left = l;
                            v.right = r;
                        }
                    }
                }
                SoundCmd::Stop { channel } => {
                    if let Some(v) = self.voices.get_mut(channel) {
                        *v = None;
                    }
                }
                SoundCmd::MusicPlay { lump, looping } => match self.lumps.get(lump) {
                    Some(d) => {
                        let d = d.clone();
                        self.music.play(&d, looping);
                    }
                    None => self.music.stop(),
                },
                SoundCmd::MusicStop => self.music.stop(),
                SoundCmd::MusicPause => self.music.pause(),
                SoundCmd::MusicResume => self.music.resume(),
                SoundCmd::MusicVolume(v) => self.music.set_volume(v),
            }
        }
    }

    /// Number of sound effects playing now.
    pub fn playing(&self) -> usize {
        self.voices.iter().filter(|v| v.is_some()).count()
    }

    /// Mixes into `out`, interleaved stereo (left, right, left, …). Overwrites `out`.
    pub fn render(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        let mut acc = vec![0i32; frames * 2];
        self.mix_buf.clear();
        self.mix_buf.resize(frames, 0.0);
        self.music.render_add(&mut self.mix_buf);
        for (f, m) in self.mix_buf.iter().enumerate() {
            let m = *m as i32;
            acc[2 * f] += m;
            acc[2 * f + 1] += m;
        }
        for slot in self.voices.iter_mut() {
            let Some(v) = slot else { continue };
            let data = &v.sample.data;
            let n = data.len();
            // gain: sample × 256 × level ÷ 255 (level 0..254)
            let gl = v.left as f64 * 256.0 / 255.0;
            let gr = v.right as f64 * 256.0 / 255.0;
            let mut f = 0;
            while f < frames {
                let i = v.pos as usize;
                if i >= n {
                    break;
                }
                let frac = v.pos - i as f64;
                let a = data[i] as f64;
                let b = if i + 1 < n { data[i + 1] as f64 } else { a };
                let s = a + (b - a) * frac;
                acc[2 * f] += (s * gl) as i32;
                acc[2 * f + 1] += (s * gr) as i32;
                v.pos += v.step;
                f += 1;
            }
            if v.pos as usize >= n {
                *slot = None;
            }
        }
        for (o, a) in out.iter_mut().zip(acc.iter()) {
            *o = (*a).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        }
        for o in out.iter_mut().skip(frames * 2) {
            *o = 0;
        }
    }
}

/// Writes interleaved stereo i16 samples as a WAV file.
#[allow(dead_code)]
pub fn write_wav(path: &std::path::Path, rate: u32, samples: &[i16]) -> std::io::Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&2u16.to_le_bytes()); // stereo
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(path, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::data::{mt, sfx};
    use crate::game::defs::TicCmd;
    use crate::game::fixed::FRACUNIT;
    use crate::game::sound::Origin;
    use crate::game::Game;

    const RATE: u32 = 44100;

    fn new_game(iwad: &str) -> Game {
        let args = crate::game::flow::Args::new(vec![
            "-iwad".into(),
            format!("/home/doombuild83/spec/iwads/{}", iwad),
            "-warp".into(),
            "1".into(),
        ])
        .unwrap();
        let mut g = Game::new(&args).unwrap();
        g.snd.manual_clock_ms = Some(0.0);
        g
    }

    /// Runs `tics` tics (calling `f` before each), feeding the mixer and rendering 1/35 s per tic.
    fn run(g: &mut Game, m: &mut Mixer, tics: usize, mut f: impl FnMut(&mut Game, usize) -> TicCmd) -> Vec<i16> {
        let mut out = Vec::new();
        let mut t = 0.0;
        let mut frac = 0usize;
        for i in 0..tics {
            let cmd = f(g, i);
            g.run_tic(cmd);
            g.update_sounds();
            m.apply(g.snd.take_commands());
            frac += RATE as usize;
            let frames = frac / 35;
            frac %= 35;
            let mut buf = vec![0i16; frames * 2];
            m.render(&mut buf);
            out.extend_from_slice(&buf);
            t += 1000.0 / 35.0;
            g.snd.manual_clock_ms = Some(t);
        }
        out
    }

    fn rms(s: impl Iterator<Item = i16>) -> f64 {
        let (mut sum, mut n) = (0.0, 0usize);
        for x in s {
            sum += (x as f64) * (x as f64);
            n += 1;
        }
        (sum / n.max(1) as f64).sqrt()
    }

    #[test]
    fn firing_makes_sound() {
        let mut g = new_game("freedoom2.wad");
        g.cfg.music_volume = 0;
        let mut m = Mixer::new(&g.wad, RATE);
        let out = run(&mut g, &mut m, 105, |_, i| TicCmd { buttons: if i >= 10 && i < 70 { 1 } else { 0 }, ..TicCmd::default() });
        write_wav(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/sfx_fire.wav"), RATE, &out).unwrap();
        let peak = out.iter().map(|&s| (s as i32).abs()).max().unwrap();
        let r = rms(out.iter().copied());
        assert!(r > 200.0, "rms {}", r);
        assert!(peak < 32767, "clipped: {}", peak);
        assert!(peak > 2000, "peak {}", peak);
    }

    #[test]
    fn east_is_right() {
        let mut g = new_game("freedoom2.wad");
        g.cfg.music_volume = 0;
        let mut m = Mixer::new(&g.wad, RATE);
        run(&mut g, &mut m, 2, |_, _| TicCmd::default());
        let p = g.players[g.consoleplayer].mo.unwrap();
        let (px, py) = (g.mobjs[p].x, g.mobjs[p].y);
        let mut out = Vec::new();
        let mut place = |g: &mut Game, dx: i32| {
            let b = g.spawn_mobj(px + dx * FRACUNIT, py, 0, mt::BARREL);
            g.start_sound(Origin::Mobj(b), sfx::BAREXP);
            b
        };
        let east = place(&mut g, 400);
        let ch = g.snd.channels.iter().find(|c| c.origin == Some(Origin::Mobj(east))).unwrap();
        assert_eq!(ch.volume, 64 * (1200 - 400) / 1000);
        assert_eq!(ch.sep, 224);
        out.extend(run(&mut g, &mut m, 35, |_, _| TicCmd::default()));
        let l = rms(out.iter().step_by(2).copied());
        let r = rms(out.iter().skip(1).step_by(2).copied());
        assert!(r > 3.0 * l && r > 100.0, "east: left {} right {}", l, r);
        let west = place(&mut g, -400);
        let w = run(&mut g, &mut m, 35, |_, _| TicCmd::default());
        let l = rms(w.iter().step_by(2).copied());
        let r = rms(w.iter().skip(1).step_by(2).copied());
        assert!(l > 3.0 * r && l > 100.0, "west: left {} right {}", l, r);
        let _ = west;
        out.extend(w);
        write_wav(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/sfx_east_west.wav"), RATE, &out).unwrap();
    }

    #[test]
    fn channel_rules_and_draws() {
        let mut g = new_game("freedoom2.wad");
        let mut m = Mixer::new(&g.wad, RATE);
        run(&mut g, &mut m, 2, |_, _| TicCmd::default());
        g.snd.take_commands();
        // itemup and tink make no display draw, others one
        let r0 = g.rng.rndindex;
        g.start_sound(Origin::None, sfx::ITEMUP);
        g.start_sound(Origin::None, sfx::TINK);
        assert_eq!(g.rng.rndindex, r0);
        g.start_sound(Origin::None, sfx::PISTOL);
        assert_eq!(g.rng.rndindex, (r0 + 1) & 0xff);
        // one source → one sound
        assert_eq!(g.snd.channels.iter().filter(|c| c.origin == Some(Origin::None)).count(), 1);
        // fill all 8 channels with distinct sources around the player (sectors at the player's spot are fine)
        let n = g.snd.channels.len();
        assert_eq!(n, 8);
        let p = g.players[g.consoleplayer].mo.unwrap();
        for i in 0..n {
            g.start_sound(Origin::Mobj(if i == 0 { p } else { 10_000 + i }), sfx::PISTOL);
        }
        // all busy now; a more important sound (lower number) takes the lowest channel with ≥ priority
        let p0 = g.snd.channels[0].priority;
        g.start_sound(Origin::Sector(0), sfx::RLAUNC);
        let busy = g.snd.channels.iter().filter(|c| c.origin.is_some()).count();
        assert_eq!(busy, n);
        assert_eq!(p0, 64);
        assert_eq!(g.snd.channels[0].origin, Some(Origin::Sector(0)));
        assert_eq!(g.snd.channels[1].origin, Some(Origin::Mobj(p)));
        // a less important sound (higher number) finds no channel and is dropped, but still draws
        let r = g.rng.rndindex;
        let low = (1..crate::game::data::NUM_SOUNDS).find(|&s| crate::game::data::SOUNDS[s].priority > 64 && crate::game::data::SOUNDS[s].link == 0).unwrap();
        g.start_sound(Origin::Sector(1), low);
        assert_eq!(g.rng.rndindex, (r + 1) & 0xff);
        assert!(g.snd.channels.iter().all(|c| c.origin != Some(Origin::Sector(1))));
        // nodraw: draws still happen, no commands
        g.snd.take_commands();
        g.nodraw = true;
        let r1 = g.rng.rndindex;
        g.start_sound(Origin::None, sfx::PISTOL);
        assert_eq!(g.rng.rndindex, (r1 + 1) & 0xff);
        assert!(g.snd.take_commands().is_empty());
    }

    #[test]
    fn level_music_plays() {
        for (wad, name) in [("freedoom2.wad", "music_map01"), ("freedoom1.wad", "music_e1m1")] {
            let mut g = new_game(wad);
            let mut m = Mixer::new(&g.wad, RATE);
            let t0 = std::time::Instant::now();
            let out = run(&mut g, &mut m, 35 * 12, |_, _| TicCmd::default());
            let took = t0.elapsed().as_secs_f64();
            assert!(m.music_playing(), "{}", wad);
            write_wav(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("out/{}.wav", name)), RATE, &out).unwrap();
            let peak = out.iter().map(|&s| (s as i32).abs()).max().unwrap();
            let r = rms(out.iter().copied());
            eprintln!("{}: rms {:.0} peak {} rendered 12 s in {:.2} s", wad, r, peak, took);
            assert!(r > 300.0 && peak < 32767, "{} rms {} peak {}", wad, r, peak);
        }
    }

    #[test]
    fn mus_parse() {
        // header: MUS\x1a, len, offset 16, 1 primary, 0 secondary, 0 instruments
        let mut d = b"MUS\x1a".to_vec();
        for v in [0u16, 16, 1, 0, 0, 0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        // ch0: controller 0 (instrument) 30; play note 60 vol 100, wait 70; release 60; play 62 (last vol), wait 70; end
        d.extend_from_slice(&[0x40, 0, 30, 0x90, 0x80 | 60, 100, 70, 0x00, 60, 0x90, 62, 70, 0x60]);
        let s = music::parse(&d).unwrap();
        assert!((s.end - 1.0).abs() < 1e-9);
        let ons: Vec<_> = s.events.iter().filter_map(|e| match e.k {
            music::EvKind::NoteOn { note, vel, .. } => Some((note, vel)),
            _ => None,
        }).collect();
        assert_eq!(ons, vec![(60, Some(100)), (62, None)]);
        // type 5 is invalid
        let mut bad = d.clone();
        bad[16] = 0x50;
        assert!(music::parse(&bad).is_none());
        // truncated (no end of score)
        assert!(music::parse(&d[..d.len() - 1]).is_none());
        // the player renders it
        let mut m = Mixer::new(&{
            let mut w = crate::game::wad::Wad::new();
            w.add_file("/home/doombuild83/spec/iwads/freedoom2.wad").unwrap();
            w.add_lump("D_TEST", d.clone());
            w
        }, RATE);
        let idx = m.lumps.len() - 1;
        m.apply(vec![SoundCmd::MusicVolume(64), SoundCmd::MusicPlay { lump: idx, looping: false }]);
        let mut buf = vec![0i16; RATE as usize * 2];
        m.render(&mut buf);
        assert!(rms(buf.iter().copied()) > 100.0);
    }

    #[test]
    fn freq_numbers() {
        assert_eq!(music::freq_for_index(667 + 384), (876, 1));
        assert_eq!(music::freq_for_index(284).1, 0);
        assert_eq!(music::freq_for_index(284 + 384 * 9).1, 7);
        assert_eq!(music::freq_for_index(-5), music::freq_for_index(0));
    }
}
