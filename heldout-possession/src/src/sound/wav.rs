//! Minimal 16-bit PCM WAV writer (RIFF header written by hand), e.g. for `-audioout`.

use std::fs::File;
use std::io::{self, Seek, SeekFrom, Write};

/// Streams interleaved 16-bit samples into a WAV file; `finish` (or drop) fixes the sizes in the header.
pub struct WavWriter {
    file: File,
    data_bytes: u32,
    finished: bool,
}

fn header(channels: u16, rate: u32, data_bytes: u32) -> Vec<u8> {
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&channels.to_le_bytes());
    h.extend_from_slice(&rate.to_le_bytes());
    h.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
    h.extend_from_slice(&(channels * 2).to_le_bytes());
    h.extend_from_slice(&16u16.to_le_bytes());
    h.extend_from_slice(b"data");
    h.extend_from_slice(&data_bytes.to_le_bytes());
    h
}

impl WavWriter {
    /// Creates the file with a stereo 11025 Hz header (sizes patched later).
    pub fn create(path: &str) -> io::Result<WavWriter> {
        let mut file = File::create(path)?;
        file.write_all(&header(2, super::OUTPUT_RATE, 0))?;
        Ok(WavWriter { file, data_bytes: 0, finished: false })
    }

    /// Appends interleaved samples.
    pub fn write(&mut self, samples: &[i16]) -> io::Result<()> {
        let mut b = Vec::with_capacity(samples.len() * 2);
        for s in samples {
            b.extend_from_slice(&s.to_le_bytes());
        }
        self.file.write_all(&b)?;
        self.data_bytes += b.len() as u32;
        Ok(())
    }

    /// Writes the final sizes into the header.
    pub fn finish(&mut self) -> io::Result<()> {
        if self.finished {
            return Ok(());
        }
        self.finished = true;
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&header(2, super::OUTPUT_RATE, self.data_bytes))?;
        self.file.flush()
    }
}

impl Drop for WavWriter {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// Writes a whole stereo 11025 Hz WAV file.
pub fn write_wav(path: &str, samples: &[i16]) -> io::Result<()> {
    let mut w = WavWriter::create(path)?;
    w.write(samples)?;
    w.finish()
}
