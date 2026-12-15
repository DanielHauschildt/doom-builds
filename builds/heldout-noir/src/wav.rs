//! Minimal 16-bit stereo WAV writer.
use std::fs::File;
use std::io::{BufWriter, Result, Seek, SeekFrom, Write};

pub struct Wav {
    f: BufWriter<File>,
    bytes: u32,
}

fn header(bytes: u32) -> Vec<u8> {
    let rate = crate::sound::RATE as u32;
    let mut h = vec![];
    h.extend(b"RIFF");
    h.extend((36 + bytes).to_le_bytes());
    h.extend(b"WAVEfmt ");
    h.extend(16u32.to_le_bytes());
    h.extend(1u16.to_le_bytes()); // PCM
    h.extend(2u16.to_le_bytes()); // channels
    h.extend(rate.to_le_bytes());
    h.extend((rate * 4).to_le_bytes());
    h.extend(4u16.to_le_bytes());
    h.extend(16u16.to_le_bytes());
    h.extend(b"data");
    h.extend(bytes.to_le_bytes());
    h
}

impl Wav {
    pub fn create(path: &str) -> Result<Wav> {
        let mut f = BufWriter::new(File::create(path)?);
        f.write_all(&header(0))?;
        Ok(Wav { f, bytes: 0 })
    }
    pub fn write(&mut self, s: &[i16]) -> Result<()> {
        for v in s {
            self.f.write_all(&v.to_le_bytes())?;
        }
        self.bytes += s.len() as u32 * 2;
        Ok(())
    }
    pub fn finish(mut self) -> Result<()> {
        self.f.seek(SeekFrom::Start(0))?;
        self.f.write_all(&header(self.bytes))?;
        self.f.flush()
    }
}
