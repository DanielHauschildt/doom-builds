//! WAV writing and the `-audioout` option (TEST-INTERFACE.md §5).
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};

/// A 16-bit stereo PCM WAV file; the sizes in the header are fixed by `finish`.
pub struct WavWriter {
    f: Option<BufWriter<File>>,
    frames: u64,
}

impl WavWriter {
    pub fn create(path: &str, rate: u32) -> std::io::Result<WavWriter> {
        let mut f = BufWriter::new(File::create(path)?);
        let mut h = Vec::with_capacity(44);
        h.extend_from_slice(b"RIFF");
        h.extend_from_slice(&36u32.to_le_bytes());
        h.extend_from_slice(b"WAVEfmt ");
        h.extend_from_slice(&16u32.to_le_bytes());
        h.extend_from_slice(&1u16.to_le_bytes()); // PCM
        h.extend_from_slice(&2u16.to_le_bytes()); // stereo
        h.extend_from_slice(&rate.to_le_bytes());
        h.extend_from_slice(&(rate * 4).to_le_bytes()); // bytes per second
        h.extend_from_slice(&4u16.to_le_bytes()); // block align
        h.extend_from_slice(&16u16.to_le_bytes()); // bits
        h.extend_from_slice(b"data");
        h.extend_from_slice(&0u32.to_le_bytes());
        f.write_all(&h)?;
        Ok(WavWriter { f: Some(f), frames: 0 })
    }

    /// Appends interleaved stereo samples.
    pub fn write(&mut self, samples: &[i16]) {
        if let Some(f) = self.f.as_mut() {
            let mut b = Vec::with_capacity(samples.len() * 2);
            for s in samples {
                b.extend_from_slice(&s.to_le_bytes());
            }
            let _ = f.write_all(&b);
            self.frames += (samples.len() / 2) as u64;
        }
    }

    pub fn finish(&mut self) -> std::io::Result<()> {
        if let Some(mut f) = self.f.take() {
            let data = (self.frames * 4).min(u32::MAX as u64 - 36) as u32;
            f.seek(SeekFrom::Start(4))?;
            f.write_all(&(36 + data).to_le_bytes())?;
            f.seek(SeekFrom::Start(40))?;
            f.write_all(&data.to_le_bytes())?;
            f.flush()?;
        }
        Ok(())
    }
}

impl Drop for WavWriter {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// `-audioout <file.wav>`: the sound effects (no music) as 16-bit stereo at 11025 Hz, 315 frames per written picture.
pub struct AudioOut {
    w: WavWriter,
    buf: Vec<i16>,
}

pub const AUDIOOUT_RATE: u32 = 11025;
pub const AUDIOOUT_FRAMES_PER_PICTURE: usize = 315;

impl AudioOut {
    pub fn create(path: &str) -> std::io::Result<AudioOut> {
        Ok(AudioOut { w: WavWriter::create(path, AUDIOOUT_RATE)?, buf: vec![0; AUDIOOUT_FRAMES_PER_PICTURE * 2] })
    }

    /// Call once for every picture that `-videoout` writes, after `SoundSystem::update` of that picture.
    pub fn push_picture(&mut self, snd: &mut super::SoundSystem) {
        snd.mix_sfx(&mut self.buf, AUDIOOUT_RATE);
        self.w.write(&self.buf);
    }

    /// Fixes the header. Also done when dropped.
    pub fn finish(&mut self) -> std::io::Result<()> {
        self.w.finish()
    }
}
