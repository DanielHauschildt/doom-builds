//! Chapter 14: playing without a window, writing checksums, pictures and sound.
use crate::args::{atoi, Args};
use doom_core::mixer::Mixer;
use doom_core::{fatal, Game, Phase};
use doom_render::Display;
use std::io::{Seek, Write};

pub fn wanted(a: &Args) -> bool { ["-statehash", "-statedump", "-framedump", "-videoout", "-audioout"].iter().any(|o| a.get(o).is_some()) || a.has("-bench") || a.has("-nodraw") && a.has("-playdemo") }

fn create(path: &str) -> std::io::BufWriter<std::fs::File> {
    std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path).unwrap_or_else(|e| fatal(format!("{path}: {e}"))))
}
fn check<T>(r: std::io::Result<T>, path: &str) -> T { r.unwrap_or_else(|e| fatal(format!("{path}: {e}"))) }

/// The sound effects as a WAV file: 315 sample frames for each picture.
struct Audio { file: std::io::BufWriter<std::fs::File>, path: String, mixer: Mixer, bytes: u32 }
impl Audio {
    fn new(path: &str) -> Audio {
        let mut a = Audio { file: create(path), path: path.into(), mixer: Mixer::new(11025), bytes: 0 };
        a.header();
        a
    }
    fn header(&mut self) {
        let mut h = Vec::new();
        h.extend(b"RIFF");
        h.extend((self.bytes + 36).to_le_bytes());
        h.extend(b"WAVEfmt ");
        h.extend(16u32.to_le_bytes());
        h.extend(1u16.to_le_bytes());
        h.extend(2u16.to_le_bytes());
        h.extend(11025u32.to_le_bytes());
        h.extend((11025u32 * 4).to_le_bytes());
        h.extend(4u16.to_le_bytes());
        h.extend(16u16.to_le_bytes());
        h.extend(b"data");
        h.extend(self.bytes.to_le_bytes());
        check(self.file.write_all(&h), &self.path);
    }
    /// What is heard while one picture is shown. Nothing is written outside a level, but sounds go on.
    fn picture(&mut self, game: &mut Game, write: bool) {
        for c in std::mem::take(&mut game.snd.cmds) {
            game.snd.finished |= self.mixer.command(&game.wad, c);
        }
        let mut out = [0i16; 630];
        game.snd.finished |= self.mixer.mix(&mut out);
        if write {
            let b: Vec<u8> = out.iter().flat_map(|s| s.to_le_bytes()).collect();
            check(self.file.write_all(&b), &self.path);
            self.bytes += b.len() as u32;
        }
    }
    fn finish(mut self) {
        check(self.file.flush().and_then(|_| self.file.seek(std::io::SeekFrom::Start(0))), &self.path);
        self.header();
        check(self.file.flush(), &self.path);
    }
}
fn rgb(d: &Display, g: &Game) -> Vec<u8> {
    let pal = d.palette(g, g.set.usegamma);
    d.scr.px.iter().flat_map(|&c| <[u8; 3]>::try_from(&pal[c as usize * 3..][..3]).unwrap()).collect()
}

pub fn run(game: &mut Game, args: &Args) {
    let draw = !args.has("-nodraw");
    let frame = args.two("-framedump").map(|(t, f)| (atoi(t), f.to_string()));
    let mut video = args.get("-videoout").filter(|_| draw).map(|p| (create(p), p));
    let mut audio = args.get("-audioout").filter(|_| draw).map(Audio::new);
    game.snd.wanted = audio.is_some();
    let mut display = (frame.is_some() || video.is_some() || audio.is_some() || args.has("-bench")).then(|| Display::new(game)).filter(|_| draw);
    let mut drawing = std::time::Duration::ZERO;
    let mut pictures = 0u32;
    let hash_name = args.get("-statehash");
    let mut hash = hash_name.map(create);
    let hash_name = hash_name.unwrap_or("state");
    let dump = args.num("-statedump");
    let max = args.num("-maxtics").unwrap_or(i32::MAX);
    let start = std::time::Instant::now();
    let mut n = 0;
    while n < max && !game.quit {
        let tic = game.gametic;
        game.build_cmd();
        if !game.tic() {
            break;
        }
        n += 1;
        game.menu_tick();
        if let Some(d) = &mut display {
            d.after_tic(game);
            // the first tic is never shown
            if n > 1 {
                game.sound_update();
                let t = std::time::Instant::now();
                d.draw(game);
                d.skip_melt();
                drawing += t.elapsed();
                pictures += 1;
                let level = game.phase == Phase::Level;
                if let Some((f, p)) = video.as_mut().filter(|_| level) {
                    check(f.write_all(&rgb(d, game)), p);
                }
                if let Some((_, f)) = frame.as_ref().filter(|f| f.0 == tic && level) {
                    let mut b = d.scr.px.clone();
                    b.extend(d.palette(game, 0));
                    check(std::fs::write(f, b), f);
                }
                if let Some(a) = &mut audio {
                    a.picture(game, level);
                }
            }
        }
        if game.phase == Phase::Level {
            if let Some(h) = &mut hash {
                check(h.write_all(game.hash_line(tic).as_bytes()), hash_name);
            }
            if dump == Some(tic) {
                let f = format!("{hash_name}.{tic}.json");
                check(std::fs::write(&f, game.dump_json(tic)), &f);
            }
        }
    }
    if let Some(mut h) = hash {
        check(h.flush(), hash_name);
    }
    if let Some((mut f, p)) = video {
        check(f.flush(), p);
    }
    if let Some(a) = audio {
        a.finish();
    }
    if args.has("-bench") && pictures > 0 {
        let t = drawing.as_secs_f64() / pictures as f64;
        eprintln!("{pictures} pictures, {:.3} ms each, {:.0} per second", t * 1000.0, 1.0 / t);
    }
    if game.demo.timed {
        let t = start.elapsed().as_secs_f64();
        game.quit_msg = format!("timed {} gametics in {} realtics", game.gametic, (t * 35.0) as i64);
    }
}
