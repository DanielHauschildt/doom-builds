//! Sound effect mixing to 16-bit stereo (chapter 11): independent of SDL,
//! used by the window's audio callback and by `-wavout`.
use crate::game::sound::{SfxData, SoundCmd};
use std::sync::Arc;

pub const OUT_RATE: i32 = 44100;
pub const NUM_MIX_CHANNELS: usize = 16;

#[derive(Clone, Default)]
pub struct MixChannel {
    pub samples: Option<Arc<Vec<u8>>>,
    /// position in source samples, 16.16 fixed point
    pos: u64,
    /// step per output sample, 16.16
    step: u64,
    left: i32,
    right: i32,
}

pub struct Mixer {
    pub channels: Vec<MixChannel>,
}

pub fn side_volumes(vol: i32, sep: i32) -> (i32, i32) {
    let vol = vol.clamp(0, 127);
    let sep = sep.clamp(0, 254);
    ((254 - sep) * vol / 127, sep * vol / 127)
}

impl Mixer {
    pub fn new() -> Mixer {
        Mixer { channels: vec![MixChannel::default(); NUM_MIX_CHANNELS] }
    }

    pub fn apply(&mut self, cmd: &SoundCmd) {
        match cmd {
            SoundCmd::Start { channel, data, vol, sep, pitch } => {
                if *channel >= NUM_MIX_CHANNELS {
                    return;
                }
                let SfxData { rate, samples } = data;
                // a sound lasts (2 - pitch / 128) times as long
                let pitch = (*pitch).clamp(0, 255) as f64;
                let factor = 1.0 / (2.0 - pitch / 128.0);
                let step = ((*rate as f64) * factor / OUT_RATE as f64 * 65536.0) as u64;
                let (l, r) = side_volumes(*vol, *sep);
                self.channels[*channel] = MixChannel { samples: Some(samples.clone()), pos: 0, step: step.max(1), left: l, right: r };
            }
            SoundCmd::Update { channel, vol, sep } => {
                if let Some(c) = self.channels.get_mut(*channel) {
                    let (l, r) = side_volumes(*vol, *sep);
                    c.left = l;
                    c.right = r;
                }
            }
            SoundCmd::Stop { channel } => {
                if let Some(c) = self.channels.get_mut(*channel) {
                    c.samples = None;
                }
            }
            _ => {}
        }
    }

    /// Mixes interleaved stereo frames into `out`.
    pub fn mix(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        let mut acc = vec![0i32; frames * 2];
        for ch in self.channels.iter_mut() {
            let s = match &ch.samples {
                Some(s) => s.clone(),
                None => continue,
            };
            let n = s.len() as u64;
            for f in 0..frames {
                let i = (ch.pos >> 16) as usize;
                if i as u64 >= n {
                    ch.samples = None;
                    break;
                }
                let frac = (ch.pos & 0xffff) as i32;
                let a = s[i] as i32 - 128;
                let b = if (i + 1) < s.len() { s[i + 1] as i32 - 128 } else { a };
                let v = a + (((b - a) * frac) >> 16);
                // 8-bit sample to 16 bits, times side / 255
                let v16 = v << 8;
                acc[f * 2] += v16 * ch.left / 255;
                acc[f * 2 + 1] += v16 * ch.right / 255;
                ch.pos += ch.step;
            }
        }
        for (o, a) in out.iter_mut().zip(acc.iter()) {
            *o = (*a).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        }
    }
}
