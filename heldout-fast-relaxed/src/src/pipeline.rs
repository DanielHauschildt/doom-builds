//! Picture pipeline: the game thread produces frame snapshots, worker threads draw them
//! (each picture is independent in the relaxed display variant) and the pictures are
//! written to the video stream in tic order.

use crate::frame::Frame;
use crate::gfx::Gfx;
use crate::render::Renderer;
use crate::screen::{self, UiGfx};
use std::collections::BTreeMap;
use std::io::Write;
use crate::ring::Ring;
use std::sync::Mutex;

pub struct Job {
    pub frame: Frame,
    pub video: bool,
    pub dump: Option<String>,
}

struct Worker<'a> {
    r: Renderer,
    g: &'a Gfx,
    ui: &'a UiGfx,
    border: &'a [u8],
    screen: Vec<u8>,
    un: crate::frame::Unsnapper,
}

impl<'a> Worker<'a> {
    /// Draws one picture; returns the RGB picture if it goes to the video.
    fn draw(&mut self, job: &mut Job, rgb: &mut Vec<u8>) -> bool {
        self.un.fill(&mut job.frame);
        let r = self.draw2(job, rgb);
        self.un.take_back(&mut job.frame);
        r
    }

    fn draw2(&mut self, job: &Job, rgb: &mut Vec<u8>) -> bool {
        // Pixels no wall/flat covers (map errors) would otherwise keep whatever this thread drew
        // before; clearing them makes the output independent of the thread count.
        let v = &self.r.view;
        for y in v.viewwindowy..v.viewwindowy + v.viewheight {
            let o = (y * 320 + v.viewwindowx) as usize;
            self.screen[o..o + v.scaledviewwidth as usize].fill(0);
        }
        screen::draw_level_picture(&mut self.r, self.g, self.ui, self.border, &job.frame, &mut self.screen);
        if let Some(path) = &job.dump {
            let mut out = self.screen.clone();
            out.extend_from_slice(&self.g.palettes[job.frame.palette]);
            let _ = std::fs::write(path, out);
        }
        if job.video {
            rgb.resize(320 * 200 * 3, 0);
            screen::to_rgb(self.g, &self.screen, job.frame.palette, rgb);
        }
        job.video
    }
}

struct Out<'w> {
    next: u64,
    pending: BTreeMap<u64, Option<Vec<u8>>>,
    pool: Vec<Vec<u8>>,
    video: Option<&'w mut (dyn Write + Send)>,
}

impl<'w> Out<'w> {
    fn put(&mut self, seq: u64, pic: Option<Vec<u8>>) {
        self.pending.insert(seq, pic);
        while let Some(p) = self.pending.remove(&self.next) {
            if let Some(buf) = p {
                if let Some(v) = self.video.as_mut() {
                    v.write_all(&buf).unwrap();
                }
                self.pool.push(buf);
            }
            self.next += 1;
        }
    }
}

/// Graphics made by `init` (on a helper thread when there are several threads, so the game
/// can start at once).
pub type Init<'a> = &'a (dyn Fn() -> (Gfx, UiGfx) + Sync);

pub fn run(
    threads: usize,
    setblocks: i32,
    detail: i32,
    init: Init,
    video: Option<&mut (dyn Write + Send)>,
    produce: &mut dyn FnMut(&mut dyn FnMut(Job) -> Option<Frame>),
) {
    let view = crate::render::View::new(setblocks, detail);
    let make_border = |g: &Gfx, ui: &UiGfx| if view.scaledviewwidth != 320 { screen::make_border(g, ui, &view) } else { Vec::new() };
    if threads <= 1 {
        let (g, ui) = init();
        let border = make_border(&g, &ui);
        let mut w = Worker { r: Renderer::new(setblocks, detail), g: &g, ui: &ui, border: &border, screen: vec![0u8; 320 * 200], un: crate::frame::Unsnapper::new() };
        let mut rgb = Vec::new();
        let mut video = video;
        produce(&mut |mut job| {
            if w.draw(&mut job, &mut rgb) {
                if let Some(v) = video.as_mut() {
                    v.write_all(&rgb).unwrap();
                }
            }
            Some(job.frame)
        });
        return;
    }
    // the game thread counts as one of the threads
    let place = crate::affinity::split();
    // More drawing threads than the game thread can keep busy only cost start-up time and
    // memory traffic: a picture takes about 10 game tics of time, so 20 are plenty.
    const MAX_WORKERS: usize = 20;
    let workers = match &place {
        Some((_, rest)) => (threads - 1).min(crate::affinity::count(rest)).min(MAX_WORKERS).max(1),
        None => (threads - 1).min(MAX_WORKERS).max(1),
    };
    if let Some((main, _)) = &place {
        crate::affinity::set(main);
    }
    let ring: Ring<Job> = Ring::new((workers * 4).max(16));
    let (ftx, frx) = std::sync::mpsc::channel::<Frame>();
    let out = Mutex::new(Out { next: 0, pending: BTreeMap::new(), pool: Vec::new(), video });
    let res: std::sync::OnceLock<(Gfx, UiGfx, Vec<u8>)> = std::sync::OnceLock::new();
    std::thread::scope(|s| {
        let (ring, out, place, res) = (&ring, &out, &place, &res);
        s.spawn(move || {
            if let Some((_, rest)) = place {
                crate::affinity::set(rest);
            }
            let (g, ui) = init();
            let border = make_border(&g, &ui);
            let _ = res.set((g, ui, border));
            let (g, ui, border) = res.get().unwrap();
            for _ in 0..workers {
                let ftx = ftx.clone();
                s.spawn(move || {
                    if let Some((_, rest)) = place {
                        crate::affinity::set(rest);
                    }
                    let mut w = Worker { r: Renderer::new(setblocks, detail), g, ui, border, screen: vec![0u8; 320 * 200], un: crate::frame::Unsnapper::new() };
                    while let Some((seq, mut job)) = ring.pop() {
                        let mut buf = out.lock().unwrap().pool.pop().unwrap_or_default();
                        let pic = if w.draw(&mut job, &mut buf) { Some(buf) } else { None };
                        let _ = ftx.send(job.frame);
                        out.lock().unwrap().put(seq, pic);
                    }
                });
            }
        });
        let mut seq = 0u64;
        produce(&mut |job| {
            ring.push(seq, job);
            seq += 1;
            frx.try_recv().ok()
        });
        ring.close();
    });
}
