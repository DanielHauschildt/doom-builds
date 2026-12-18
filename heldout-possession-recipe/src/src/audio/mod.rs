//! Sound output (chapter 11 §5.1, §6-8): mixing of the sound channels decided in
//! `crate::sound`, and music played by an emulated OPL2 FM chip with the GENMIDI
//! instruments. Pure Rust, no platform code: the platform calls `Mixer::mix` from its
//! audio callback.
pub mod fm;
pub mod opl;
pub mod score;

use opl::OPL_RATE;

/// A valid sound lump (§6.1): the played samples (first and last 16 dropped) and their rate.
struct Sfx { rate: u32, samples: Vec<u8> }

fn parse_sfx(d: &[u8]) -> Option<Sfx> {
    if d.len() < 8 { return None; }
    let format = u16::from_le_bytes([d[0], d[1]]);
    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if format != 3 || c > d.len() - 8 || c <= 48 || rate == 0 { return None; }
    Some(Sfx { rate, samples: d[8 + 16..8 + c - 16].to_vec() })
}

#[derive(Clone, Copy, Default)]
struct SfxVoice {
    serial: u32,
    sfx: usize,
    /// Position in samples, 32.32 fixed point.
    pos: u64,
    step: u64,
    left: i32,
    right: i32,
    active: bool,
    known: bool,
}

/// Scale of the chip output (one operator at full level is about ±4084).
const MUSIC_GAIN: i32 = 2;

/// Only the first 16 channels can be heard (§1).
const MAX_CHANNELS: usize = 16;

pub struct Mixer {
    rate: u32,
    sfx: Vec<Option<Sfx>>,
    voices: Vec<SfxVoice>,
    music: Option<fm::Music>,
    music_setting: i32,
    // resampling of the chip output
    opl_frac: u64,
    opl_step: u64,
    opl_prev: i32,
    opl_cur: i32,
}

impl Mixer {
    /// sfx[i] = raw bytes of lump DS<name> for sound number i (None if missing); genmidi = GENMIDI lump
    pub fn new(sample_rate: u32, sfx: Vec<Option<Vec<u8>>>, genmidi: Option<Vec<u8>>) -> Mixer {
        let rate = sample_rate.max(1);
        let music = genmidi.as_deref().and_then(fm::parse_genmidi).map(fm::Music::new);
        let mut m = Mixer {
            rate,
            sfx: sfx.iter().map(|s| s.as_deref().and_then(parse_sfx)).collect(),
            voices: vec![SfxVoice::default(); MAX_CHANNELS],
            music,
            music_setting: 8,
            opl_frac: 0,
            opl_step: ((OPL_RATE as u64) << 32) / rate as u64,
            opl_prev: 0,
            opl_cur: 0,
        };
        m.set_music_volume(8);
        m
    }

    /// Called after each group of tics: start sounds whose (channel, serial) is new, update vol/sep of
    /// running ones, stop channels with playing == false. sfx_volume is the 0..15 setting (the channel
    /// volumes already include it, so it isn't applied again).
    pub fn sync_sounds(&mut self, chans: &[crate::sound::Channel], _sfx_volume: i32) {
        for (i, c) in chans.iter().enumerate().take(MAX_CHANNELS) {
            let v = &mut self.voices[i];
            let (left, right) = {
                let vol = c.vol.clamp(0, 127);
                let d = c.sep.clamp(0, 254);
                ((254 - d) * vol / 127, d * vol / 127)
            };
            if !c.playing {
                if v.known && v.serial == c.serial { v.active = false; }
                continue;
            }
            if v.known && v.serial == c.serial {
                v.left = left;
                v.right = right;
                continue;
            }
            // a new sound on this channel
            *v = SfxVoice { serial: c.serial, sfx: c.sfx, pos: 0, step: 0, left, right, active: false, known: true };
            if let Some(Some(s)) = self.sfx.get(c.sfx) {
                // §3.1: the sound lasts (2 - pitch/128) times as long.
                let len_factor = (2.0 - c.pitch.clamp(0, 255) as f64 / 128.0).max(1.0 / 128.0);
                let step = s.rate as f64 / self.rate as f64 / len_factor;
                v.step = (step * 4294967296.0) as u64;
                v.active = true;
            }
        }
        for v in self.voices.iter_mut().skip(chans.len()) { v.active = false; }
    }

    /// True if the sound with this serial on channel ch has played to its end (or was never started).
    pub fn finished(&self, ch: usize, serial: u32) -> bool {
        match self.voices.get(ch) {
            Some(v) if v.known && v.serial == serial => !v.active,
            _ => true,
        }
    }

    /// New track (MUS lump bytes; None = silence). Starts at the beginning.
    pub fn play_music(&mut self, lump: Option<Vec<u8>>, looping: bool) {
        if let Some(m) = &mut self.music {
            m.play(lump.as_deref().and_then(score::parse), looping);
        }
    }

    pub fn set_music_paused(&mut self, paused: bool) {
        if let Some(m) = &mut self.music { m.set_paused(paused); }
    }

    pub fn set_music_volume(&mut self, setting: i32) {
        self.music_setting = setting.clamp(0, 15);
        let v = self.music_setting * 8;
        if let Some(m) = &mut self.music { m.set_volume(v); }
    }

    /// Fill interleaved stereo i16 samples.
    pub fn mix(&mut self, out: &mut [i16]) {
        let music_on = self.music.is_some() && self.music_setting > 0;
        for frame in out.chunks_mut(2) {
            let mut l: i32 = 0;
            let mut r: i32 = 0;
            if let Some(m) = &mut self.music {
                self.opl_frac += self.opl_step;
                while self.opl_frac >= 1 << 32 {
                    self.opl_frac -= 1 << 32;
                    self.opl_prev = self.opl_cur;
                    self.opl_cur = m.sample();
                }
                if music_on {
                    let f = (self.opl_frac >> 16) as i64;
                    let s = self.opl_prev as i64 + (((self.opl_cur - self.opl_prev) as i64 * f) >> 16);
                    l += s as i32 * MUSIC_GAIN;
                    r += s as i32 * MUSIC_GAIN;
                }
            }
            for v in self.voices.iter_mut() {
                if !v.active { continue; }
                let Some(Some(s)) = self.sfx.get(v.sfx) else { v.active = false; continue };
                let i = (v.pos >> 32) as usize;
                if i >= s.samples.len() { v.active = false; continue; }
                let a = s.samples[i] as i32 - 128;
                let b = s.samples.get(i + 1).map(|&x| x as i32 - 128).unwrap_or(a);
                let f = ((v.pos >> 16) & 0xffff) as i32;
                let x = (a * 256) + (((b - a) * 256 * f) >> 16);
                l += x * v.left / 255;
                r += x * v.right / 255;
                v.pos += v.step;
                if (v.pos >> 32) as usize >= s.samples.len() { v.active = false; }
            }
            frame[0] = l.clamp(-32768, 32767) as i16;
            if frame.len() > 1 { frame[1] = r.clamp(-32768, 32767) as i16; }
        }
    }
}

/// Lump name for a music track (§5.1): `intro` becomes `introa` if the game files have it, as
/// the music is played by FM synthesis.
pub fn music_lump_name(track: usize, wad: &crate::wad::Wad) -> String {
    let name = crate::data::tables::MUSIC.get(track).copied().unwrap_or("");
    if name == "intro" && wad.check("D_INTROA").is_some() { return "D_INTROA".into(); }
    format!("D_{}", name.to_ascii_uppercase())
}

/// Writes 16-bit stereo PCM as a WAV file.
pub fn write_wav(path: &str, rate: u32, samples: &[i16]) -> std::io::Result<()> {
    let mut v = Vec::with_capacity(44 + samples.len() * 2);
    let data_len = (samples.len() * 2) as u32;
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 4).to_le_bytes());
    v.extend_from_slice(&4u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples { v.extend_from_slice(&s.to_le_bytes()); }
    std::fs::write(path, v)
}

/// Makes a mixer with all sound lumps and GENMIDI of a WAD.
pub fn mixer_from_wad(rate: u32, wad: &crate::wad::Wad) -> Mixer {
    let sfx = crate::data::tables::SOUNDS.iter().enumerate().map(|(i, s)| {
        if i == 0 { return None; }
        wad.check(&format!("DS{}", s.name)).map(|l| wad.data(l).to_vec())
    }).collect();
    let genmidi = wad.check("GENMIDI").map(|l| wad.data(l).to_vec());
    Mixer::new(rate, sfx, genmidi)
}

/// Renders `seconds` of a music lump at `rate` (stereo interleaved).
pub fn render_music(wad: &crate::wad::Wad, lump: &str, rate: u32, seconds: f64, looping: bool) -> Option<Vec<i16>> {
    let l = wad.check(lump)?;
    let mut m = mixer_from_wad(rate, wad);
    m.play_music(Some(wad.data(l).to_vec()), looping);
    let mut out = vec![0i16; (seconds * rate as f64) as usize * 2];
    m.mix(&mut out);
    Some(out)
}

/// Hidden test options: `-musicwav <D_NAME> <out.wav> <seconds>` and `-sfxwav <DSNAME> <out.wav>`
/// (with `-iwad <file>` and optional `-file <pwad>`). Returns true if one was handled.
pub fn cli_test(args: &[String]) -> bool {
    let pos = |n: &str| args.iter().position(|a| a.eq_ignore_ascii_case(n));
    let (mi, si) = (pos("-musicwav"), pos("-sfxwav"));
    if mi.is_none() && si.is_none() { return false; }
    let mut wad = crate::wad::Wad::default();
    let iwad = pos("-iwad").and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| "doom2.wad".into());
    if let Err(e) = wad.add_file(&iwad) { eprintln!("{}", e); return true; }
    if let Some(i) = pos("-file") {
        for f in args[i + 1..].iter().take_while(|a| !a.starts_with('-')) {
            if let Err(e) = wad.add_file(f) { eprintln!("{}", e); }
        }
    }
    let rate = 44100;
    if let Some(i) = mi {
        let (Some(name), Some(path)) = (args.get(i + 1), args.get(i + 2)) else { eprintln!("usage: -musicwav <D_NAME> <out.wav> <seconds>"); return true };
        let secs: f64 = args.get(i + 3).and_then(|s| s.parse().ok()).unwrap_or(30.0);
        let t = std::time::Instant::now();
        match render_music(&wad, name, rate, secs, true) {
            Some(s) => {
                eprintln!("rendered {} s of {} in {:.3} s", secs, name, t.elapsed().as_secs_f64());
                if let Err(e) = write_wav(path, rate, &s) { eprintln!("{}", e); }
            }
            None => eprintln!("lump {} not found", name),
        }
    }
    if let Some(i) = si {
        let (Some(name), Some(path)) = (args.get(i + 1), args.get(i + 2)) else { eprintln!("usage: -sfxwav <DSNAME> <out.wav>"); return true };
        let Some(l) = wad.check(name) else { eprintln!("lump {} not found", name); return true };
        let mut m = Mixer::new(rate, vec![None, Some(wad.data(l).to_vec())], None);
        let ch = crate::sound::Channel { sfx: 1, vol: 127, sep: 128, pitch: 128, serial: 1, playing: true, ..Default::default() };
        m.sync_sounds(&[ch], 15);
        let mut out = Vec::new();
        let mut buf = vec![0i16; 1024];
        while !m.finished(0, 1) && out.len() < rate as usize * 2 * 60 {
            m.mix(&mut buf);
            out.extend_from_slice(&buf);
        }
        if let Err(e) = write_wav(path, rate, &out) { eprintln!("{}", e); }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::Channel;

    fn sfx_lump(n: usize, rate: u16) -> Vec<u8> {
        let mut v = vec![3, 0];
        v.extend_from_slice(&rate.to_le_bytes());
        v.extend_from_slice(&(n as u32).to_le_bytes());
        v.extend((0..n).map(|i| if i % 2 == 0 { 255 } else { 0 }));
        v
    }

    #[test]
    fn sfx_validity() {
        assert!(parse_sfx(&sfx_lump(48, 11025)).is_none());
        assert_eq!(parse_sfx(&sfx_lump(49, 11025)).unwrap().samples.len(), 17);
        let mut bad = sfx_lump(100, 11025);
        bad[0] = 2;
        assert!(parse_sfx(&bad).is_none());
        let short = sfx_lump(100, 11025);
        assert!(parse_sfx(&short[..90]).is_none());
    }

    #[test]
    fn sfx_mixing() {
        let mut m = Mixer::new(11025, vec![None, Some(sfx_lump(132, 11025)), Some(sfx_lump(10, 11025))], None);
        let mut chans = vec![Channel::default(); 8];
        chans[0] = Channel { sfx: 1, vol: 127, sep: 0, serial: 5, playing: true, ..Default::default() };
        chans[1] = Channel { sfx: 2, vol: 127, serial: 6, playing: true, ..Default::default() };
        m.sync_sounds(&chans, 15);
        assert!(!m.finished(0, 5));
        assert!(m.finished(1, 6)); // invalid lump: silent, finished
        assert!(m.finished(2, 0));
        let mut out = vec![0i16; 2 * 50];
        m.mix(&mut out);
        // left only: (254-0)*127/127 = 254 -> 127*256*254/255
        assert_eq!(out[0], (127 * 256 * 254 / 255) as i16);
        assert_eq!(out[1], 0);
        m.mix(&mut out);
        assert!(m.finished(0, 5)); // 100 samples played
        chans[0].serial = 7;
        m.sync_sounds(&chans, 15);
        assert!(!m.finished(0, 7));
        chans[0].playing = false;
        m.sync_sounds(&chans, 15);
        assert!(m.finished(0, 7));
    }

    fn rms_windows(s: &[i16], rate: usize, win: f64) -> Vec<f64> {
        let n = (rate as f64 * win) as usize * 2;
        s.chunks(n).map(|c| (c.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / c.len() as f64).sqrt()).collect()
    }

    fn iwad(name: &str) -> Option<crate::wad::Wad> {
        let p = format!("{}/spec/iwads/{}", std::env::var("HOME").ok()?, name);
        if !std::path::Path::new(&p).exists() { return None; }
        let mut w = crate::wad::Wad::default();
        w.add_file(&p).ok()?;
        Some(w)
    }

    #[test]
    fn render_iwad_music() {
        for (wadname, lump) in [("freedoom1.wad", "D_E1M1"), ("freedoom2.wad", "D_RUNNIN")] {
            let Some(w) = iwad(wadname) else { continue };
            let t = std::time::Instant::now();
            let s = render_music(&w, lump, 44100, 8.0, true).unwrap();
            let el = t.elapsed().as_secs_f64();
            let r = rms_windows(&s, 44100, 0.5);
            let peak = s.iter().map(|&x| (x as i32).abs()).max().unwrap();
            let clipped = s.iter().filter(|&&x| x == i16::MAX || x == i16::MIN).count();
            eprintln!("{} {}: {:.2}s render, peak {}, clipped {}, rms {:?}", wadname, lump, el, peak, clipped,
                r.iter().map(|x| *x as i32).collect::<Vec<_>>());
            assert!(r.iter().skip(1).all(|&x| x > 100.0), "silent window");
            assert!(clipped < s.len() / 1000);
        }
    }

    #[test]
    fn music_pipeline_pitch_and_timing() {
        // GENMIDI with instrument 0 = plain sine on the carrier, silent modulator (additive)
        let mut g = vec![0u8; 8 + 175 * 36 + 175 * 32];
        let b = 8;
        g[b + 4..b + 10].copy_from_slice(&[0x01, 0xf0, 0x0f, 0, 0, 0x3f]);
        g[b + 10] = 0x01;
        g[b + 11..b + 17].copy_from_slice(&[0x01, 0xf0, 0x0f, 0, 0, 0]);
        // MUS: play note 57 vol 127 on ch 0, wait 70 ticks, release, wait 70, end
        let score = [0x90u8, 0x80 | 57, 127, 70, 0x80, 57, 70, 0x60];
        let mut mus = b"MUS\x1a".to_vec();
        mus.extend_from_slice(&(score.len() as u16).to_le_bytes());
        mus.extend_from_slice(&16u16.to_le_bytes());
        mus.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0]);
        mus.extend_from_slice(&score);
        let mut m = Mixer::new(48000, vec![], Some(g));
        m.set_music_volume(15);
        m.play_music(Some(mus.clone()), false);
        let mut out = vec![0i16; 48000 * 2];
        m.mix(&mut out);
        let left: Vec<i16> = out.iter().step_by(2).copied().collect();
        let first = &left[1000..24000];
        let crossings = first.windows(2).filter(|w| w[0] <= 0 && w[1] > 0).count();
        // A3 = 440 Hz on the chip by the §8.2 formula (index 64 + 32 * 57 -> octave 4, fnum 580)
        let expect = 440.0 * 23000.0 / 48000.0;
        assert!((crossings as f64 - expect).abs() < 4.0, "{} vs {}", crossings, expect);
        let rms = |s: &[i16]| (s.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt();
        assert!(rms(first) > 1000.0);
        assert!(rms(&left[26000..48000]) < 50.0, "release at 0.5 s");
        // pause: melodic voices go silent, and the clock halts
        m.play_music(Some(mus.clone()), true);
        let mut a = vec![0i16; 4800 * 2];
        m.mix(&mut a);
        m.set_music_paused(true);
        let mut p = vec![0i16; 48000 * 2];
        m.mix(&mut p);
        assert!(rms(&p[4000..]) < 50.0);
        m.set_music_paused(false);
        let mut q = vec![0i16; 4800 * 2];
        m.mix(&mut q);
        assert!(rms(&q) < 50.0, "keyed-off note stays off until the next note");
        m.mix(&mut out);
        assert!(rms(&out[48000..]) > 1000.0, "loops after 1 s of score time");
        m.set_music_volume(0);
        m.mix(&mut out);
        assert!(out.iter().all(|&x| x == 0));
    }

    #[test]
    fn intro_name() {
        let Some(w) = iwad("freedoom1.wad") else { return };
        let intro = crate::data::tables::MUSIC.iter().position(|&n| n == "intro").unwrap();
        let n = music_lump_name(intro, &w);
        assert!(n == "D_INTROA" || (n == "D_INTRO" && w.check("D_INTROA").is_none()));
        assert_eq!(music_lump_name(1, &w), "D_E1M1");
    }
}
