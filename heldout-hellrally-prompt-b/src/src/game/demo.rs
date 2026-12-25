//! Demo (input recording) format.
//! Header: "KDEM" (4), version u8, game (1 = freedoom1, 2 = freedoom2), episode u8, map u8, skill u8,
//! seed u32 LE, then 4 bytes per tic: throttle i8, steer i8, buttons u8, 0. Ends with 0x80 0x80 0x80 0x80.
use super::TicCmd;

pub const VERSION: u8 = 1;

#[derive(Clone, Debug)]
pub struct Demo {
    pub game: u8,
    pub episode: u8,
    pub map: u8,
    pub skill: u8,
    pub seed: u32,
    pub tics: Vec<TicCmd>,
}

impl Demo {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut v = b"KDEM".to_vec();
        v.extend_from_slice(&[VERSION, self.game, self.episode, self.map, self.skill]);
        v.extend_from_slice(&self.seed.to_le_bytes());
        for t in &self.tics {
            v.extend_from_slice(&[t.throttle as u8, t.steer as u8, t.buttons, 0]);
        }
        v.extend_from_slice(&[0x80, 0x80, 0x80, 0x80]);
        v
    }
    pub fn from_bytes(d: &[u8]) -> Result<Demo, String> {
        if d.len() < 13 || &d[0..4] != b"KDEM" {
            return Err("not a demo file".into());
        }
        if d[4] != VERSION {
            return Err(format!("demo version {} not supported", d[4]));
        }
        let seed = u32::from_le_bytes([d[9], d[10], d[11], d[12]]);
        let mut tics = Vec::new();
        let mut o = 13;
        while o + 4 <= d.len() {
            if d[o..o + 4] == [0x80, 0x80, 0x80, 0x80] {
                break;
            }
            tics.push(TicCmd { throttle: d[o] as i8, steer: d[o + 1] as i8, buttons: d[o + 2] });
            o += 4;
        }
        Ok(Demo { game: d[5], episode: d[6], map: d[7], skill: d[8], seed, tics })
    }
}
