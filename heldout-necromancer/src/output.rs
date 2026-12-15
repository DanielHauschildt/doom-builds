//! Frame, video and audio files of the headless modes (spec ch14 "Frame output").
use crate::game::Game;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};

/// Sample frames per video frame (11025 Hz / 35).
pub const SAMPLES: usize = 315;

#[derive(Default)]
pub struct Output {
    pub framedumps: Vec<(i32, String)>,
    video: Option<BufWriter<File>>,
    audio: Option<BufWriter<File>>,
    audiobytes: u32,
    pub frames: u64,
}

fn wav_header(bytes: u32) -> Vec<u8> {
    let rate = crate::sound::RATE as u32;
    let mut h = b"RIFF".to_vec();
    h.extend((36 + bytes).to_le_bytes());
    h.extend(b"WAVEfmt ");
    h.extend(16u32.to_le_bytes());
    h.extend(1u16.to_le_bytes());
    h.extend(2u16.to_le_bytes());
    h.extend(rate.to_le_bytes());
    h.extend((rate * 4).to_le_bytes());
    h.extend(4u16.to_le_bytes());
    h.extend(16u16.to_le_bytes());
    h.extend(b"data");
    h.extend(bytes.to_le_bytes());
    h
}

fn create(p: &str) -> Result<BufWriter<File>, String> {
    File::create(p).map(|f| BufWriter::with_capacity(1 << 20, f)).map_err(|e| format!("could not create {p}: {e}"))
}

fn check(r: std::io::Result<()>, what: &str) {
    if let Err(e) = r {
        panic!("writing the {what} file: {e}");
    }
}

impl Output {
    pub fn open(&mut self, video: Option<&str>, audio: Option<&str>) -> Result<(), String> {
        self.video = video.map(create).transpose()?;
        self.audio = audio.map(create).transpose()?;
        if let Some(a) = &mut self.audio {
            a.write_all(&wav_header(0)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Called after every tic; `shown` = a frame belongs to this tic.
    pub fn tic(&mut self, g: &mut Game, tic: i32, shown: bool) {
        let mut pcm = Vec::with_capacity(SAMPLES * 2);
        g.s_mix(SAMPLES, &mut pcm); // always advances the voices
        if !shown {
            return;
        }
        self.frames += 1;
        let scr = &g.vid.screens[0];
        if let Some(a) = &mut self.audio {
            let b: Vec<u8> = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
            check(a.write_all(&b), "audio");
            self.audiobytes += b.len() as u32;
        }
        if self.video.is_none() && self.framedumps.is_empty() {
            return;
        }
        let pal = g.vid.rgb_palette(&g.gfx.playpal);
        if let Some(v) = &mut self.video {
            let mut rgb = vec![0u8; scr.len() * 3];
            for (o, &p) in rgb.chunks_exact_mut(3).zip(scr) {
                o.copy_from_slice(&pal[p as usize * 3..][..3]);
            }
            check(v.write_all(&rgb), "video");
        }
        self.framedumps.retain(|(t, path)| {
            if *t == tic {
                let mut d = scr.clone();
                d.extend_from_slice(&pal);
                check(std::fs::write(path, d), "frame");
            }
            *t != tic
        });
    }

    pub fn finish(&mut self) {
        if let Some(v) = &mut self.video {
            check(v.flush(), "video");
        }
        if let Some(a) = &mut self.audio {
            check(a.flush(), "audio");
            // not possible on a pipe; the header then keeps length 0
            if a.seek(SeekFrom::Start(0)).is_ok() {
                check(a.write_all(&wav_header(self.audiobytes)).and_then(|_| a.flush()), "audio");
            }
        }
        for (t, p) in &self.framedumps {
            eprintln!("warning: no frame was displayed for tic {t}; {p} not written");
        }
    }
}
