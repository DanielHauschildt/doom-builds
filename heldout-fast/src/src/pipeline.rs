// Picture pipeline: game thread -> render workers (3D view, in parallel) -> compositor (in order) -> output
use crate::game::Game;
use crate::render::{SceneCache, Geom, PrevFrame, Renderer, Res, Scene};
use crate::video::{rgb_convert, UiSnap, Video};
use std::io::Write;
use crate::ring::{backoff, Ring};
use std::sync::atomic::{AtomicI64, AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub struct Output {
    pub vout: Option<std::fs::File>,
    pub framedump: Option<(i32, String)>,
    rgb: Vec<u8>,
    lut: [u32; 256],
}

impl Output {
    pub fn new(vout: Option<std::fs::File>, framedump: Option<(i32, String)>) -> Output {
        Output { vout, framedump, rgb: Vec::with_capacity(192004), lut: [0; 256] }
    }
    fn dump(&mut self, v: &Video, write: bool, tic: i32) {
        if !write { return; }
        if let Some((t, f)) = &self.framedump {
            if *t == tic {
                let mut d = v.screen.clone();
                d.extend_from_slice(&v.palette_rgb());
                std::fs::write(f, d).unwrap_or_else(|_| crate::fatal("can't write framedump"));
            }
        }
    }
    fn emit(&mut self, v: &Video, write: bool, tic: i32) {
        if !write { return; }
        if let Some(o) = self.vout.as_mut() {
            let pal = v.palette_rgb();
            for i in 0..256 { self.lut[i] = u32::from_le_bytes([pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], 0]); }
            rgb_convert(&v.screen, &self.lut, &mut self.rgb);
            o.write_all(&self.rgb).unwrap_or_else(|_| crate::fatal("write error"));
        }
        if let Some((t, f)) = &self.framedump {
            if *t == tic {
                let mut d = v.screen.clone();
                d.extend_from_slice(&v.palette_rgb());
                std::fs::write(f, d).unwrap_or_else(|_| crate::fatal("can't write framedump"));
            }
        }
    }
}

struct Job { tic: i32, write: bool, ui: UiSnap, scene: Option<Scene> }
struct Done { tic: i32, write: bool, ui: UiSnap, scene: Option<Scene>, buf: Vec<u16>, ops: Vec<crate::render::ColOp> }

struct Shared {
    jobs: Ring<Job>,
    done: Ring<Done>,
    out: Ring<(Vec<u8>, [u32; 256])>,
    total: AtomicU64,       // number of pictures (known at the end)
    total_out: AtomicU64,   // number of written pictures (known at the end)
    finished: AtomicI64,    // last picture finished by the compositor
    fuzzpos: AtomicUsize,
    screen: AtomicPtr<u8>,
    free_bufs: Mutex<Vec<Vec<u16>>>,
    free_scenes: Mutex<Vec<Scene>>,
    free_rgb: Mutex<Vec<Vec<u8>>>,
    free_ops: Mutex<Vec<Vec<crate::render::ColOp>>>,
}

impl PrevFrame for Shared {
    fn wait(&self, frame: u64) -> (usize, *const u8) {
        let mut spins = 0;
        while self.finished.load(Ordering::Acquire) < frame as i64 - 1 { backoff(&mut spins); }
        (self.fuzzpos.load(Ordering::Acquire), self.screen.load(Ordering::Acquire))
    }
}

enum Mode {
    Serial { vid: Box<Video>, out: Output },
    Parallel { sh: Arc<Shared>, threads: Vec<std::thread::JoinHandle<()>> },
}

pub struct Pipeline {
    mode: Mode,
    ui: UiSnap,
    wipegamestate: i32,
    geom: Option<Arc<Geom>>,
    geom_serial: u32,
    scene: Option<Scene>,
    n: u64,
    pub cap_time: f64,
    cache: SceneCache,
    private_capture: bool,
}

impl Pipeline {
    pub fn new(g: &Game, threads: usize, setblocks: i32, detail: i32, out: Output) -> Pipeline {
        let t0 = std::time::Instant::now();
        let res = Arc::new(Res::new(g));
        let t1 = t0.elapsed().as_secs_f64();
        let vid = Box::new(Video::new(g, res.clone(), setblocks, detail));
        if std::env::var("DOOMPROF").is_ok() { eprintln!("res {:.4} video {:.4}", t1, t0.elapsed().as_secs_f64() - t1); }
        let mode = if threads <= 1 {
            Mode::Serial { vid, out }
        } else {
            let plan = if std::env::var("DOOMNOPIN").is_ok() { None } else { crate::affinity::plan() };
            // game thread + compositor + writer + render workers
            let mut workers = threads.saturating_sub(3).max(1);
            if let Some(p) = &plan {
                crate::affinity::pin(&p.main);
                workers = workers.min(p.others.len().saturating_sub(2).max(1));
            }
            let others: Vec<usize> = plan.as_ref().map(|p| p.others.clone()).unwrap_or_default();
            let sh = Arc::new(Shared {
                jobs: Ring::new(64), done: Ring::new(64), out: Ring::new(16),
                total: AtomicU64::new(u64::MAX), total_out: AtomicU64::new(u64::MAX),
                finished: AtomicI64::new(-1), fuzzpos: AtomicUsize::new(0), screen: AtomicPtr::new(std::ptr::null_mut()),
                free_bufs: Mutex::new(Vec::new()), free_scenes: Mutex::new(Vec::new()), free_rgb: Mutex::new(Vec::new()), free_ops: Mutex::new(Vec::new()),
            });
            let mut hs = Vec::new();
            for _ in 0..workers {
                let sh = sh.clone();
                let mut r = Renderer::new(res.clone());
                r.set_view_size(setblocks, detail);
                r.record = true;
                let o = others.clone();
                hs.push(std::thread::spawn(move || { if !o.is_empty() { crate::affinity::pin(&o); } worker(r, sh) }));
            }
            let mut file = out.vout;
            let fd = out.framedump;
            {
                let sh = sh.clone();
                let has_video = file.is_some();
                let o = others.clone();
                hs.push(std::thread::spawn(move || { if !o.is_empty() { crate::affinity::pin(&o); } compositor(vid, fd, has_video, sh) }));
            }
            {
                let sh = sh.clone();
                let o = others.clone();
                hs.push(std::thread::spawn(move || { if !o.is_empty() { crate::affinity::pin(&o); } writer(file.take(), sh) }));
            }
            Mode::Parallel { sh, threads: hs }
        };
        Pipeline { mode, ui: UiSnap::default(), wipegamestate: 3, geom: None, geom_serial: u32::MAX, scene: None, n: 0, cap_time: 0.0, cache: SceneCache::new(), private_capture: threads > 1 && std::env::var("NOPRIV").is_err() }
    }

    fn capture_scene(&mut self, g: &Game, mut scene: Option<Scene>) -> Option<Scene> {
        let level = self.ui.gs == 0 && self.ui.gametic_nonzero && !self.ui.automapactive;
        if !level { return scene; }
        if self.geom_serial != g.level_serial || self.geom.is_none() {
            self.geom = Some(Arc::new(Geom::capture(g)));
            self.geom_serial = g.level_serial;
        }
        let geom = self.geom.as_ref().unwrap();
        let mut sc = match scene.take() {
            Some(mut s) => { if !Arc::ptr_eq(&s.geom, geom) { s.geom = geom.clone(); } s }
            None => Scene::new(geom.clone()),
        };
        if self.private_capture {
            let mut pv = self.scene.take().unwrap_or_else(|| Scene::new(geom.clone()));
            pv.capture(g, g.displayplayer, &mut self.cache);
            sc.copy_from(&pv);
            self.scene = Some(pv);
        } else {
            sc.capture(g, g.displayplayer, &mut self.cache);
        }
        Some(sc)
    }

    /// one picture after a tic (tic = game clock before that tic)
    pub fn frame(&mut self, g: &mut Game, tic: i32) {
        self.ui.capture(g, &mut self.wipegamestate);
        let write = g.gamestate == crate::defs::GameState::Level;
        let n = self.n;
        self.n += 1;
        let t0 = std::time::Instant::now();
        match &mut self.mode {
            Mode::Serial { .. } => {
                let s = self.scene.take();
                let sc = self.capture_scene(g, s);
                self.cap_time += t0.elapsed().as_secs_f64();
                let Mode::Serial { vid, out } = &mut self.mode else { unreachable!() };
                let ui = &self.ui;
                vid.compose(ui, |r, scr| { if let Some(sc) = &sc { r.render_player_view(sc, scr); } });
                out.emit(vid, write, tic);
                self.scene = sc;
            }
            Mode::Parallel { sh, .. } => {
                let recycled = sh.free_scenes.lock().unwrap().pop();
                let sc = self.capture_scene(g, recycled);
                self.cap_time += t0.elapsed().as_secs_f64();
                let Mode::Parallel { sh, .. } = &mut self.mode else { unreachable!() };
                sh.jobs.put(n, Job { tic, write, ui: self.ui.clone(), scene: sc });
            }
        }
    }

    pub fn finish(mut self) {
        if std::env::var("DOOMPROF").is_ok() {
            eprintln!("capture {:.3}", self.cap_time);
            if let Mode::Serial { vid, .. } = &self.mode { eprintln!("walls {:.3} planes {:.3} masked {:.3}", vid.r.prof[0], vid.r.prof[1], vid.r.prof[2]); }
        }
        match &mut self.mode {
            Mode::Serial { out, .. } => { if let Some(o) = out.vout.as_mut() { o.flush().unwrap(); } }
            Mode::Parallel { sh, threads } => {
                sh.total.store(self.n, Ordering::Release);
                for h in threads.drain(..) { h.join().unwrap(); }
            }
        }
    }
}

fn worker(mut r: Renderer, sh: Arc<Shared>) {
    loop {
        let n = sh.jobs.claim();
        let Some(job) = sh.jobs.get(n, &sh.total) else { return };
        let mut ops = sh.free_ops.lock().unwrap().pop().unwrap_or_default();
        ops.clear();
        let buf = if let Some(sc) = &job.scene {
            let mut buf = sh.free_bufs.lock().unwrap().pop().unwrap_or_else(|| vec![0u16; 64000]);
            let y0 = r.viewwindowy as usize;
            let y1 = y0 + r.viewheight as usize;
            buf[y0 * 320..y1 * 320].fill(0);
            r.frame_no = n;
            r.render_player_view(sc, &mut buf);
            if !r.ops.is_empty() { std::mem::swap(&mut ops, &mut r.ops); }
            buf
        } else { Vec::new() };
        sh.done.put(n, Done { tic: job.tic, write: job.write, ui: job.ui, scene: job.scene, buf, ops });
    }
}

fn writer(mut file: Option<std::fs::File>, sh: Arc<Shared>) {
    let mut n = 0u64;
    let mut rgb = Vec::with_capacity(192064);
    while let Some((sc, lut)) = sh.out.get(n, &sh.total_out) {
        rgb_convert(&sc, &lut, &mut rgb);
        if let Some(f) = file.as_mut() { f.write_all(&rgb).unwrap_or_else(|_| crate::fatal("write error")); }
        sh.free_rgb.lock().unwrap().push(sc);
        n += 1;
    }
    if let Some(f) = file.as_mut() { f.flush().unwrap(); }
}

fn compositor(mut vid: Box<Video>, framedump: Option<(i32, String)>, has_video: bool, sh: Arc<Shared>) {
    sh.screen.store(vid.screen.as_mut_ptr(), Ordering::Release);
    let mut out = Output::new(None, framedump);
    let mut fuzzpos = 0usize;
    let mut nfuzz = 0u64;
    let mut busy = 0f64;
    let mut prof = [0f64; 3];
    let mut wseq = 0u64;
    let mut n = 0u64;
    while let Some(mut d) = sh.done.get(n, &sh.total) {
        let t0 = std::time::Instant::now();
        let buf = &d.buf;
        let ops = std::mem::take(&mut d.ops);
        if !ops.is_empty() { nfuzz += 1; }
        let mut tres = 0f64;
        let tc0 = std::time::Instant::now();
        vid.compose(&d.ui, |r, scr| {
            if let Some(sc) = &d.scene {
                let x0 = r.viewwindowx as usize;
                let x1 = x0 + r.scaledviewwidth as usize;
                let y0 = r.viewwindowy as usize;
                let y1 = y0 + r.viewheight as usize;
                for y in y0..y1 {
                    let row = &buf[y * 320 + x0..y * 320 + x1];
                    let dst = &mut scr[y * 320 + x0..y * 320 + x1];
                    for (o, &v) in dst.iter_mut().zip(row) {
                        let keep = (((v >> 8) & 1) as u8).wrapping_sub(1); // 0xff if not drawn
                        *o = (*o & keep) | (v as u8 & !keep);
                    }
                }
                let tm = std::time::Instant::now();
                if !ops.is_empty() { r.replay(scr, &ops); }
                let _ = sc;
                tres += tm.elapsed().as_secs_f64();
            }
        });
        prof[0] += tc0.elapsed().as_secs_f64() - tres;
        prof[1] += tres;
        sh.fuzzpos.store(fuzzpos, Ordering::Release);
        sh.finished.store(n as i64, Ordering::Release);
        out.dump(&vid, d.write, d.tic);
        if d.write && has_video {
            let pal = vid.palette_rgb();
            let mut lut = [0u32; 256];
            for i in 0..256 { lut[i] = u32::from_le_bytes([pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], 0]); }
            let mut sc = sh.free_rgb.lock().unwrap().pop().unwrap_or_else(|| vec![0u8; 64000]);
            let tq = std::time::Instant::now();
            sc.copy_from_slice(&vid.screen);
            prof[2] += tq.elapsed().as_secs_f64();
            sh.out.put(wseq, (sc, lut));
            wseq += 1;
        }
        n += 1;
        busy += t0.elapsed().as_secs_f64();
        if let Some(s) = d.scene { sh.free_scenes.lock().unwrap().push(s); }
        if !d.buf.is_empty() { sh.free_bufs.lock().unwrap().push(d.buf); }
        sh.free_ops.lock().unwrap().push(ops);
    }
    sh.total_out.store(wseq, Ordering::Release);
    if std::env::var("DOOMPROF").is_ok() { eprintln!("frames with shadows: {} compositor busy {:.3} (compose {:.3} resume {:.3} rgb {:.3})", nfuzz, busy, prof[0], prof[1], prof[2]); }
}
