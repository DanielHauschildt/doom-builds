//! Hidden test hook: `doom-rs -soundtest <command> ...` renders sounds and music to WAV files.
//!
//! - `sfx <iwad> <name|number> <out.wav> [rate]`           one sound effect, from nowhere
//! - `music <iwad> <lump> <seconds> <out.wav> [vol] [rate]`  a music lump (e.g. D_E1M1), volume setting 0..15 (8)
//! - `scene <iwad> <out.wav>`                               pistol shots from left, center, right, near and far
//! - `info <iwad>`                                          parse every music lump and report events and length
use super::*;

fn load_wad(path: &str) -> crate::wad::Wad {
    let mut w = crate::wad::Wad::new();
    if let Err(e) = w.add_file(path) { crate::fatal(&e); }
    w
}

fn render(s: &Sound, seconds: f64, out: &mut Vec<i16>) {
    let m = s.mixer();
    let mut m = m.lock().unwrap();
    let frames = (seconds * m.rate() as f64) as usize;
    let mut buf = vec![0i16; 2048];
    let mut done = 0;
    while done < frames {
        let n = (frames - done).min(1024);
        m.fill(&mut buf[..n * 2]);
        out.extend_from_slice(&buf[..n * 2]);
        done += n;
    }
}

fn write_wav(path: &str, rate: u32, data: &[i16]) {
    let spec = hound::WavSpec { channels: 2, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(path, spec).unwrap_or_else(|e| crate::fatal(&format!("{}: {}", path, e)));
    for &s in data { w.write_sample(s).unwrap(); }
    w.finalize().unwrap();
    let peak = data.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0);
    let clipped = data.iter().filter(|&&s| s == i16::MAX || s == i16::MIN).count();
    println!("{}: {} frames at {} Hz ({:.2} s), peak {}, clipped samples {}", path, data.len() / 2, rate, data.len() as f64 / 2.0 / rate as f64, peak, clipped);
}

fn sfx_number(s: &str) -> i32 {
    if let Ok(n) = s.parse::<i32>() { return n; }
    let s = s.to_ascii_lowercase();
    let s = s.strip_prefix("ds").filter(|r| SFX.iter().any(|i| i.name == *r)).unwrap_or(&s).to_string();
    SFX.iter().position(|i| i.name == s).map(|i| i as i32).unwrap_or_else(|| crate::fatal(&format!("no sound {}", s)))
}

pub fn sound_test_main(args: &[String]) {
    let a = |i: usize| -> &str { args.get(i).map(|s| s.as_str()).unwrap_or("") };
    let usage = "usage: -soundtest sfx <iwad> <sound> <out.wav> [rate] | music <iwad> <lump> <seconds> <out.wav> [vol] [rate] | scene <iwad> <out.wav> | info <iwad>";
    let mut rng = Random::default();
    match a(0) {
        "sfx" => {
            let wad = load_wad(a(1));
            let rate = a(4).parse().unwrap_or(DEFAULT_RATE);
            let mut s = Sound::new();
            s.init(&wad, true);
            s.set_output_rate(rate);
            let n = sfx_number(a(2));
            s.start(&mut rng, None, n, None);
            let mut out = Vec::new();
            let len = match &s.sfx[n as usize] { SfxLump::Data(d) => d.samples.len() as f64 / d.rate as f64, _ => 0.0 };
            render(&s, len + 0.1, &mut out);
            write_wav(a(3), rate, &out);
        }
        "music" => {
            let wad = load_wad(a(1));
            let secs: f64 = a(3).parse().unwrap_or(10.0);
            let vol: i32 = a(5).parse().unwrap_or(8);
            let rate = a(6).parse().unwrap_or(DEFAULT_RATE);
            let mut s = Sound::new();
            s.init(&wad, true);
            s.set_output_rate(rate);
            s.set_music_volume(vol);
            let i = wad.check(a(2)).unwrap_or_else(|| crate::fatal(&format!("no lump {}", a(2))));
            let data = wad.data(i).to_vec();
            s.play_music_data(&data, true);
            let mut out = Vec::new();
            render(&s, secs, &mut out);
            write_wav(a(4), rate, &out);
        }
        "scene" => {
            let wad = load_wad(a(1));
            let mut s = Sound::new();
            s.init(&wad, true);
            let l = Listener { x: 0, y: 0, angle: 0, origin: Some(mobj_origin(1)) };
            let mut out = Vec::new();
            let u = FRACUNIT;
            // left (north), ahead, right (south), then ahead at 400, 800, 1100 units
            let spots = [(0, 300), (300, 0), (0, -300), (400, 0), (800, 0), (1100, 0)];
            for (k, &(x, y)) in spots.iter().enumerate() {
                s.start(&mut rng, Some((mobj_origin(10 + k as u32), x * u, y * u)), crate::tables::SFX_PISTOL, Some(&l));
                println!("shot at ({}, {}): channel {:?}", x, y, s.channels.iter().map(|c| c.sfx).collect::<Vec<_>>());
                render(&s, 0.6, &mut out);
            }
            write_wav(a(2), DEFAULT_RATE, &out);
        }
        "note" => {
            // note <iwad> <program 0..127 | 128+perc> <note> <out.wav>: one note held 1 s, then released
            let wad = load_wad(a(1));
            let prog: u8 = a(2).parse().unwrap_or(0);
            let note: u8 = a(3).parse().unwrap_or(60);
            let g = opl::Genmidi::parse(wad.lump("GENMIDI")).unwrap();
            let ins = g.instrs[prog as usize];
            println!("instrument {}: flags {} fine {} fixed {} base notes {} {}", prog, ins.flags, ins.fine_tune, ins.fixed_note,
                     ins.voices[0].base_note, ins.voices[1].base_note);
            let ch = if prog >= 128 { 9 } else { 0 };
            let mut ev = vec![(0.0, music::MEv::Program { ch: 0, prog: prog & 127 }), (0.0, music::MEv::Ctrl { ch, num: 7, val: 127 }),
                              (0.0, music::MEv::NoteOn { ch, note: if ch == 9 { prog - 128 + 35 } else { note }, vel: 127 })];
            ev.push((1.0, music::MEv::NoteOff { ch, note: if ch == 9 { prog - 128 + 35 } else { note } }));
            ev.push((2.0, music::MEv::End));
            let song = music::Song { events: ev, cmp: [0; 16] };
            let mut s = Sound::new();
            s.init(&wad, true);
            s.set_music_volume(15);
            s.push(Cmd::PlayMusic { song: Arc::new(song), looping: false });
            let mut out = Vec::new();
            render(&s, 2.0, &mut out);
            write_wav(a(4), DEFAULT_RATE, &out);
        }
        "info" => {
            let wad = load_wad(a(1));
            let mut lv = [127u8; 16];
            for i in 0..wad.lumps.len() {
                let name = wad.name(i);
                if !name.starts_with("D_") { continue; }
                match music::load_song(wad.data(i), &mut lv) {
                    Some(song) => {
                        let notes = song.events.iter().filter(|e| matches!(e.1, music::MEv::NoteOn { .. })).count();
                        println!("{:8} {:6} events {:6} notes {:7.1} s", name, song.events.len(), notes, song.events.last().map(|e| e.0).unwrap_or(0.0));
                    }
                    None => println!("{:8} INVALID", name),
                }
            }
        }
        _ => println!("{}", usage),
    }
}
