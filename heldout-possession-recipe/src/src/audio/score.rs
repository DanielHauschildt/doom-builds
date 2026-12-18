//! Music lumps (chapter 11 §7): MUS scores and ordinary MIDI files, both turned into
//! a list of MIDI-like events with their time in seconds.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ev {
    NoteOff { ch: u8, note: u8 },
    /// `vol` None: the last note volume of this MIDI channel (MUS without volume byte).
    /// `mus`: the volume (if given) becomes the channel's last note volume.
    NoteOn { ch: u8, note: u8, vol: Option<u8>, mus: bool },
    /// 14-bit pitch wheel, 8192 = none.
    Bend { ch: u8, value: u16 },
    Controller { ch: u8, num: u8, val: u8 },
    Program { ch: u8, prog: u8 },
}

pub struct Score {
    pub events: Vec<(f64, Ev)>,
    /// Time of the end of the score (seconds).
    pub end: f64,
    /// For each MIDI channel the channel number used for voice priority (§8.2): the MUS number.
    pub prio: [u8; 16],
}

/// Parses a music lump: MIDI if it starts with `MThd` and is shorter than 98304 bytes, MUS otherwise.
/// None if invalid (no music plays).
pub fn parse(d: &[u8]) -> Option<Score> {
    if d.len() >= 4 && &d[0..4] == b"MThd" && d.len() < 98304 { parse_midi(d) } else { parse_mus(d) }
}

const MUS_CTRL: [u8; 10] = [0, 32, 1, 7, 10, 11, 91, 93, 64, 67];
const MUS_SYS: [u8; 5] = [120, 123, 126, 127, 121];

pub fn parse_mus(d: &[u8]) -> Option<Score> {
    if d.len() < 16 { return None; }
    let mut p = u16::from_le_bytes([d[6], d[7]]) as usize;
    let byte = |p: &mut usize| -> Option<u8> { let b = *d.get(*p)?; *p += 1; Some(b) };
    let mut events = Vec::new();
    let mut ticks: u64 = 0;
    let mut map = [-1i32; 16];
    let mut next_ch = 0u8;
    let mut prio = [0u8; 16];
    for (i, x) in prio.iter_mut().enumerate() { *x = i as u8; }
    loop {
        let e = byte(&mut p)?;
        let t = ticks as f64 / 140.0;
        let kind = (e >> 4) & 7;
        let mc = e & 15;
        if kind == 6 { return Some(Score { events, end: t, prio }); }
        if kind == 5 || kind == 7 { return None; }
        let ch = if mc == 15 { 9 } else {
            if map[mc as usize] < 0 {
                if next_ch == 9 { next_ch += 1; }
                map[mc as usize] = next_ch as i32;
                next_ch += 1;
                events.push((t, Ev::Controller { ch: map[mc as usize] as u8, num: 123, val: 0 }));
            }
            map[mc as usize] as u8
        };
        prio[ch as usize] = mc;
        let ev = match kind {
            0 => Ev::NoteOff { ch, note: byte(&mut p)? & 0x7f },
            1 => {
                let n = byte(&mut p)?;
                let vol = if n & 0x80 != 0 { Some(byte(&mut p)? & 0x7f) } else { None };
                Ev::NoteOn { ch, note: n & 0x7f, vol, mus: true }
            }
            2 => Ev::Bend { ch, value: byte(&mut p)? as u16 * 64 },
            3 => {
                let s = byte(&mut p)?;
                if !(10..=14).contains(&s) { return None; }
                Ev::Controller { ch, num: MUS_SYS[s as usize - 10], val: 0 }
            }
            _ => {
                let num = byte(&mut p)?;
                let val = byte(&mut p)?;
                if num > 9 { return None; }
                if num == 0 { Ev::Program { ch, prog: val & 0x7f } } else { Ev::Controller { ch, num: MUS_CTRL[num as usize], val: val.min(127) } }
            }
        };
        events.push((t, ev));
        if e & 0x80 != 0 {
            let mut delay: u64 = 0;
            loop {
                let b = byte(&mut p)?;
                delay = (delay << 7) | (b & 0x7f) as u64;
                if b & 0x80 == 0 { break; }
            }
            ticks += delay;
        }
    }
}

fn be32(d: &[u8], p: usize) -> Option<u32> { Some(u32::from_be_bytes(d.get(p..p + 4)?.try_into().ok()?)) }

pub fn parse_midi(d: &[u8]) -> Option<Score> {
    if be32(d, 4)? < 6 { return None; }
    let ntrks = u16::from_be_bytes([*d.get(10)?, *d.get(11)?]) as usize;
    let div = u16::from_be_bytes([*d.get(12)?, *d.get(13)?]);
    // seconds per tick at tempo 500000 us/beat, or fixed for SMPTE time
    let smpte = div & 0x8000 != 0;
    let tps = if smpte { (-((div >> 8) as u8 as i8) as f64) * (div & 0xff) as f64 } else { div.max(1) as f64 };
    let mut p = 8 + be32(d, 4)? as usize;
    // (tick, order, event or tempo)
    let mut raw: Vec<(u64, usize, Result<Ev, u32>)> = Vec::new();
    let mut order = 0usize;
    let mut tracks = 0;
    while tracks < ntrks && p + 8 <= d.len() {
        let len = be32(d, p + 4)? as usize;
        let start = p + 8;
        let end = (start + len).min(d.len());
        let is_trk = &d[p..p + 4] == b"MTrk";
        p = start + len;
        if !is_trk { continue; }
        tracks += 1;
        let t = &d[start..end];
        let mut q = 0;
        let mut tick = 0u64;
        let mut status = 0u8;
        let vlq = |q: &mut usize| -> Option<u64> {
            let mut v = 0u64;
            for _ in 0..4 { let b = *t.get(*q)?; *q += 1; v = (v << 7) | (b & 0x7f) as u64; if b & 0x80 == 0 { return Some(v); } }
            Some(v)
        };
        while q < t.len() {
            tick += vlq(&mut q)?;
            let mut b = *t.get(q)?;
            if b & 0x80 != 0 { q += 1; } else { b = status; }
            if b == 0xFF {
                let ty = *t.get(q)?; q += 1;
                let l = vlq(&mut q)? as usize;
                let data = t.get(q..q + l)?;
                q += l;
                if ty == 0x51 && l == 3 { raw.push((tick, order, Err(((data[0] as u32) << 16) | ((data[1] as u32) << 8) | data[2] as u32))); order += 1; }
                if ty == 0x2F { break; }
                continue;
            }
            if b == 0xF0 || b == 0xF7 { let l = vlq(&mut q)? as usize; q += l; continue; }
            if b < 0x80 { return None; }
            status = b;
            let ch = b & 15;
            let a = *t.get(q)? & 0x7f; q += 1;
            let ev = match b & 0xF0 {
                0xC0 => Some(Ev::Program { ch, prog: a }),
                0xD0 => None,
                hi => {
                    let c = *t.get(q)? & 0x7f; q += 1;
                    match hi {
                        0x80 => Some(Ev::NoteOff { ch, note: a }),
                        0x90 => Some(if c == 0 { Ev::NoteOff { ch, note: a } } else { Ev::NoteOn { ch, note: a, vol: Some(c), mus: false } }),
                        0xB0 => Some(Ev::Controller { ch, num: a, val: c }),
                        0xE0 => Some(Ev::Bend { ch, value: ((c as u16) << 7) | a as u16 }),
                        _ => None,
                    }
                }
            };
            if let Some(e) = ev { raw.push((tick, order, Ok(e))); order += 1; }
        }
    }
    if tracks == 0 { return None; }
    raw.sort_by_key(|r| (r.0, r.1));
    let mut events = Vec::with_capacity(raw.len());
    let mut tempo = 500000.0f64;
    let mut last_tick = 0u64;
    let mut secs = 0.0f64;
    for (tick, _, e) in raw {
        let spt = if smpte { 1.0 / tps } else { tempo / 1e6 / tps };
        secs += (tick - last_tick) as f64 * spt;
        last_tick = tick;
        match e { Ok(ev) => events.push((secs, ev)), Err(t) => tempo = t.max(1) as f64 }
    }
    let mut prio = [0u8; 16];
    for (i, x) in prio.iter_mut().enumerate() { *x = match i { 9 => 15, 15 => 9, _ => i as u8 }; }
    Some(Score { events, end: secs, prio })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mus(score: &[u8]) -> Vec<u8> {
        let mut v = b"MUS\x1a".to_vec();
        v.extend_from_slice(&(score.len() as u16).to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0]);
        v.extend_from_slice(score);
        v
    }
    #[test]
    fn mus_events() {
        // ch 3: controller 0 (instrument 30), play note 60 vol 100 with delay 140, ch 15 play note 36,
        // ch 3 release 60 with delay 0x81 0x00 (=128), bend 0 on ch 0, end
        let s = mus(&[0x43, 0, 30, 0x93, 0x80 | 60, 100, 0x81, 0x0C, 0x1F, 36, 0x83, 60, 0x81, 0x00, 0x20, 0, 0x60]);
        let sc = parse(&s).unwrap();
        let e: Vec<_> = sc.events.iter().map(|x| x.1).collect();
        assert_eq!(e[0], Ev::Controller { ch: 0, num: 123, val: 0 });
        assert_eq!(e[1], Ev::Program { ch: 0, prog: 30 });
        assert_eq!(e[2], Ev::NoteOn { ch: 0, note: 60, vol: Some(100), mus: true });
        assert_eq!(sc.events[3].0, 1.0);
        assert_eq!(e[3], Ev::NoteOn { ch: 9, note: 36, vol: None, mus: true });
        assert_eq!(e[4], Ev::NoteOff { ch: 0, note: 60 });
        assert_eq!(e[5], Ev::Controller { ch: 1, num: 123, val: 0 });
        assert_eq!(e[6], Ev::Bend { ch: 1, value: 0 });
        assert!((sc.end - 268.0 / 140.0).abs() < 1e-9);
        assert_eq!(sc.prio[0], 3);
        assert_eq!(sc.prio[9], 15);
        assert_eq!(sc.prio[1], 0);
    }
    #[test]
    fn mus_invalid() {
        assert!(parse(&mus(&[0x50, 0x60])).is_none()); // type 5
        assert!(parse(&mus(&[0x30, 9, 0x60])).is_none()); // system 9
        assert!(parse(&mus(&[0x40, 10, 0, 0x60])).is_none()); // controller 10
        assert!(parse(&mus(&[0x10, 60])).is_none()); // no end
    }
    #[test]
    fn midi_file() {
        let mut v = b"MThd\0\0\0\x06\0\0\0\x01\0\x60".to_vec();
        let trk = [0x00, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20, 0x00, 0x90, 60, 100, 0x60, 60, 0, 0x00, 0xFF, 0x2F, 0];
        v.extend_from_slice(b"MTrk");
        v.extend_from_slice(&(trk.len() as u32).to_be_bytes());
        v.extend_from_slice(&trk);
        let sc = parse(&v).unwrap();
        assert_eq!(sc.events.len(), 2);
        assert_eq!(sc.events[1].1, Ev::NoteOff { ch: 0, note: 60 });
        assert!((sc.events[1].0 - 0.5).abs() < 1e-9);
        assert_eq!(sc.prio[9], 15);
    }
}
