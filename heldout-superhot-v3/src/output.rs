//! Headless rendering: -framedump, -videoout and -audioout (spec/14).
use crate::create;
use crate::display::Display;
use crate::game::Game;
use crate::opts::Opts;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};

const RATE: u32 = 11025;
/// sample frames per tic
const TICFRAMES: usize = 315;

/// 11025 Hz stereo s16 file; the sizes are filled in when it is dropped.
struct Wav {
    f: BufWriter<File>,
    bytes: u32,
}

impl Wav {
    fn new(path: &str) -> Wav {
        let mut w = Wav { f: create(path), bytes: 0 };
        w.header().expect("audioout");
        w
    }
    fn header(&mut self) -> std::io::Result<()> {
        let mut h = Vec::with_capacity(44);
        h.extend(b"RIFF");
        h.extend((36 + self.bytes).to_le_bytes());
        h.extend(b"WAVEfmt ");
        h.extend(16u32.to_le_bytes());
        h.extend(1u16.to_le_bytes());
        h.extend(2u16.to_le_bytes());
        h.extend(RATE.to_le_bytes());
        h.extend((RATE * 4).to_le_bytes());
        h.extend(4u16.to_le_bytes());
        h.extend(16u16.to_le_bytes());
        h.extend(b"data");
        h.extend(self.bytes.to_le_bytes());
        self.f.seek(SeekFrom::Start(0))?;
        self.f.write_all(&h)
    }
    fn write(&mut self, s: &[i16]) {
        let b: Vec<u8> = s.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.f.write_all(&b).expect("audioout");
        self.bytes += b.len() as u32;
    }
}

impl Drop for Wav {
    fn drop(&mut self) {
        let _ = self.header();
        let _ = self.f.flush();
    }
}

pub struct Output {
    display: Display,
    dumps: Vec<(i32, String)>,
    video: Option<BufWriter<File>>,
    audio: Option<Wav>,
}

impl Output {
    /// None with -nodraw, or when nothing is to be written.
    pub fn new(g: &mut Game, o: &Opts) -> Option<Output> {
        if o.nodraw || (o.framedump.is_empty() && o.videoout.is_none() && o.audioout.is_none() && !o.timedemo) {
            return None;
        }
        g.snd.enabled = true;
        Some(Output {
            display: Display::new(g),
            dumps: o.framedump.clone(),
            video: o.videoout.as_deref().map(create),
            audio: o.audioout.as_deref().map(Wav::new),
        })
    }

    /// Runs after every tic; `level` is the gametic of its hash line, if it has one.
    pub fn frame(&mut self, g: &mut Game, level: Option<i32>) {
        // the first tic of the program is never displayed
        if g.gametic == 1 {
            g.snd.mix(TICFRAMES);
            return;
        }
        g.s_update_sounds();
        // a melt ends on the complete new screen, which is what the buffer holds
        self.display.display(g);
        let sound = g.snd.mix(TICFRAMES);
        let Some(tic) = level else { return };
        for (_, path) in self.dumps.iter().filter(|d| d.0 == tic) {
            let mut b = g.v.screen.clone();
            b.extend(g.rgb_palette(0));
            std::fs::write(path, b).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        if let Some(v) = &mut self.video {
            let pal = g.rgb_palette(0);
            let b: Vec<u8> =
                g.v.screen.iter().flat_map(|&c| pal[c as usize * 3..c as usize * 3 + 3].iter().copied()).collect();
            v.write_all(&b).expect("videoout");
        }
        if let Some(a) = &mut self.audio {
            a.write(&sound);
        }
    }
}
