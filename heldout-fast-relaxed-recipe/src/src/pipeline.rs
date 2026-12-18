// Drawing pictures: serially, or on worker threads while the game goes on (pictures are
// independent of each other under VARIANT §1; only the melt needs the picture before it).
use crate::assets::Assets;
use crate::render::Frame3D;
use crate::ui::{self, Picture, Ui, FBSIZE};
use crate::wad::Wad;
use std::collections::BTreeMap;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// A drawn picture on its way to the screen.
struct Drawn {
    seq: u64,
    fb: Vec<u8>,
    palette: u8,
    gametic: i32,
    melt: Option<Box<[i32; 160]>>,
}

/// Puts drawn pictures on the "screen" in order; runs the melt.
struct Screen {
    screen: Vec<u8>,
    out: Output,
}

impl Screen {
    fn show(&mut self, d: Drawn) -> Vec<u8> {
        match d.melt {
            Some(mut offs) => {
                let old = std::mem::replace(&mut self.screen, vec![0u8; FBSIZE]);
                loop {
                    let changed = ui::melt_step(&mut offs);
                    ui::melt_compose(&mut self.screen, &old, &d.fb, &offs);
                    self.out.emit(&self.screen, d.palette, d.gametic);
                    if !changed {
                        break;
                    }
                }
                d.fb
            }
            None => {
                let fb = std::mem::replace(&mut self.screen, d.fb);
                self.out.emit(&self.screen, d.palette, d.gametic);
                fb
            }
        }
    }
}

const BATCH: usize = 4;

/// Hands pictures of one game instance to the workers.
pub struct Feeder {
    tx: SyncSender<Vec<(u64, Picture)>>,
    batch: Vec<(u64, Picture)>,
    spare: Arc<Mutex<Receiver<Frame3D>>>,
}

impl Feeder {
    pub fn reuse(&mut self) -> Option<Frame3D> {
        self.spare.lock().unwrap().try_recv().ok()
    }
    pub fn submit(&mut self, seq: u64, pic: Picture) {
        self.batch.push((seq, pic));
        if self.batch.len() >= BATCH {
            let _ = self.tx.send(std::mem::replace(&mut self.batch, Vec::with_capacity(BATCH)));
        }
    }
}

impl Drop for Feeder {
    fn drop(&mut self) {
        if !self.batch.is_empty() {
            let _ = self.tx.send(std::mem::take(&mut self.batch));
        }
    }
}

pub enum Painter {
    Serial {
        ui: Box<Ui>,
        screen: Screen,
        fb: Vec<u8>,
        spare: Option<Frame3D>,
    },
    Parallel {
        work: Option<SyncSender<Vec<(u64, Picture)>>>,
        batch: Vec<(u64, Picture)>,
        workers: Vec<JoinHandle<(u64, u64, u64)>>,
        output: Option<JoinHandle<Output>>,
        seq: u64,
        setblocks: i32,
        spare: Arc<Mutex<Receiver<Frame3D>>>,
    },
}

impl Painter {
    pub fn new(threads: usize, wad: &'static Wad, assets: &'static Assets, commercial: bool, out: Output) -> Painter {
        if threads <= 1 {
            return Painter::Serial {
                ui: Box::new(Ui::new(wad, assets, commercial)),
                screen: Screen { screen: vec![0u8; FBSIZE], out },
                fb: vec![0u8; FBSIZE],
                spare: None,
            };
        }
        let nworkers = threads - 1;
        let (work_tx, work_rx) = sync_channel::<Vec<(u64, Picture)>>(nworkers * 2);
        let work_rx = Arc::new(Mutex::new(work_rx));
        let (done_tx, done_rx) = sync_channel::<Vec<Drawn>>(nworkers * 2);
        // spare buffers go back to the workers
        let (spare_tx, spare_rx) = sync_channel::<Vec<u8>>(nworkers * 8);
        let spare_rx = Arc::new(Mutex::new(spare_rx));
        let (f3d_tx, f3d_rx) = sync_channel::<Frame3D>(nworkers * 8);
        let mut workers = Vec::new();
        for _ in 0..nworkers {
            let rx = work_rx.clone();
            let tx = done_tx.clone();
            let spare = spare_rx.clone();
            let f3d_tx = f3d_tx.clone();
            workers.push(std::thread::spawn(move || {
                let mut ui = Ui::new(wad, assets, commercial);
                loop {
                    let job = { rx.lock().unwrap().recv() };
                    let Ok(jobs) = job else { break };
                    let mut done = Vec::with_capacity(jobs.len());
                    for (seq, pic) in jobs {
                        let mut fb = spare.lock().unwrap().try_recv().unwrap_or_else(|_| vec![0u8; FBSIZE]);
                        ui.prepare(&pic, &mut fb);
                        ui.draw(&pic, &mut fb);
                        let Picture { palette, gametic, melt, scene, .. } = pic;
                        done.push(Drawn { seq, fb, palette, gametic, melt });
                        if let ui::Scene::Level(lp) = scene {
                            let _ = f3d_tx.try_send(lp.f3d);
                        }
                    }
                    if tx.send(done).is_err() {
                        break;
                    }
                }
                let (a, b) = ui.r.stats.get();
                (a, b, ui.r.below.get())
            }));
        }
        drop(done_tx);
        let output = std::thread::spawn(move || {
            let mut screen = Screen { screen: vec![0u8; FBSIZE], out };
            let rx: Receiver<Vec<Drawn>> = done_rx;
            if screen.out.wants_pictures() {
                // strictly in order
                let mut waiting: BTreeMap<u64, Drawn> = BTreeMap::new();
                let mut next = 0u64;
                for ds in rx.iter() {
                    for d in ds {
                        waiting.insert(d.seq, d);
                    }
                    while let Some(d) = waiting.remove(&next) {
                        let fb = screen.show(d);
                        let _ = spare_tx.try_send(fb);
                        next += 1;
                    }
                }
            } else {
                // nothing is shown: only melts need the picture before them, so keep a picture
                // until its successor has arrived and is done
                let mut held: BTreeMap<u64, (Drawn, bool)> = BTreeMap::new();
                let mut zero = Drawn { seq: u64::MAX, fb: vec![0u8; FBSIZE], palette: 0, gametic: 0, melt: None };
                for ds in rx.iter() {
                    let mut touched = Vec::new();
                    for d in ds {
                        touched.push(d.seq);
                        touched.push(d.seq + 1);
                        held.insert(d.seq, (d, false));
                    }
                    for p in touched {
                        // run picture p if it is here and its predecessor is too
                        let ready = match held.get(&p) {
                            Some((d, false)) => d.melt.is_none() || p == 0 || held.contains_key(&(p - 1)),
                            _ => false,
                        };
                        if ready {
                            let (mut d, _) = held.remove(&p).unwrap();
                            if let Some(mut offs) = d.melt.take() {
                                let old = if p == 0 { &zero.fb } else { &held.get(&(p - 1)).unwrap().0.fb };
                                let mut tmp = vec![0u8; FBSIZE];
                                loop {
                                    let changed = ui::melt_step(&mut offs);
                                    ui::melt_compose(&mut tmp, old, &d.fb, &offs);
                                    if !changed {
                                        break;
                                    }
                                }
                            }
                            held.insert(p, (d, true));
                        }
                        // drop pictures no longer needed: done, and successor done
                        for q in [p.wrapping_sub(1), p] {
                            let free = matches!(held.get(&q), Some((_, true))) && matches!(held.get(&(q + 1)), Some((_, true)));
                            if free {
                                let (d, _) = held.remove(&q).unwrap();
                                let _ = spare_tx.try_send(d.fb);
                            }
                        }
                    }
                }
                zero.fb.clear();
            }
            screen.out
        });
        Painter::Parallel { work: Some(work_tx), batch: Vec::new(), workers, output: Some(output), seq: 0, setblocks: 9, spare: Arc::new(Mutex::new(f3d_rx)) }
    }

    /// A feeder for another game instance (parallel painter only).
    pub fn feeder(&self) -> Option<Feeder> {
        match self {
            Painter::Parallel { work, spare, .. } => Some(Feeder { tx: work.as_ref().unwrap().clone(), batch: Vec::new(), spare: spare.clone() }),
            _ => None,
        }
    }

    pub fn setblocks(&self) -> i32 {
        match self {
            Painter::Serial { ui, .. } => ui.r.setblocks,
            Painter::Parallel { setblocks, .. } => *setblocks,
        }
    }

    /// A used snapshot buffer, to be filled again.
    pub fn reuse(&mut self) -> Option<Frame3D> {
        match self {
            Painter::Serial { spare, .. } => spare.take(),
            Painter::Parallel { spare, .. } => spare.lock().unwrap().try_recv().ok(),
        }
    }

    pub fn submit(&mut self, pic: Picture) {
        match self {
            Painter::Serial { ui, screen, fb, spare } => {
                let mut b = std::mem::take(fb);
                ui.prepare(&pic, &mut b);
                ui.draw(&pic, &mut b);
                let Picture { palette, gametic, melt, scene, .. } = pic;
                *fb = screen.show(Drawn { seq: 0, fb: b, palette, gametic, melt });
                if let ui::Scene::Level(lp) = scene {
                    *spare = Some(lp.f3d);
                }
            }
            Painter::Parallel { work, seq, batch, .. } => {
                batch.push((*seq, pic));
                *seq += 1;
                if batch.len() >= BATCH {
                    let _ = work.as_ref().unwrap().send(std::mem::replace(batch, Vec::with_capacity(BATCH)));
                }
            }
        }
    }

    /// Wait for all pictures; returns the shadow statistics.
    pub fn finish(self) -> (u64, u64, u64) {
        match self {
            Painter::Serial { ui, screen, .. } => {
                screen.out.finish();
                let (a, b) = ui.r.stats.get();
                (a, b, ui.r.below.get())
            }
            Painter::Parallel { mut work, workers, mut output, batch, .. } => {
                if !batch.is_empty() {
                    let _ = work.as_ref().unwrap().send(batch);
                }
                drop(work.take());
                let mut st = (0, 0, 0);
                for w in workers {
                    let (a, b, c) = w.join().unwrap();
                    st.0 += a;
                    st.1 += b;
                    st.2 += c;
                }
                let out = output.take().unwrap().join().unwrap();
                out.finish();
                st
            }
        }
    }
}

/// Where finished pictures go: a hash per picture, or files.
pub struct Output {
    hash: bool,
    dir: Option<String>,
    playpal: &'static [u8],
    n: u64,
    total: u64,
}

impl Output {
    pub fn new(hash: bool, dir: Option<String>, playpal: &'static [u8]) -> Output {
        if let Some(d) = &dir {
            let _ = std::fs::create_dir_all(d);
        }
        Output { hash, dir, playpal, n: 0, total: 0xcbf2_9ce4_8422_2325 }
    }
    pub fn wants_pictures(&self) -> bool {
        self.hash || self.dir.is_some()
    }
    pub fn emit(&mut self, fb: &[u8], palette: u8, gametic: i32) {
        if self.hash || self.dir.is_some() {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for c in fb.chunks_exact(8) {
                h = (h ^ u64::from_le_bytes(c.try_into().unwrap())).wrapping_mul(0x0000_0100_0000_01b3);
                h ^= h >> 29;
            }
            h = (h ^ palette as u64).wrapping_mul(0x0000_0100_0000_01b3);
            self.total = (self.total ^ h).wrapping_mul(0x0000_0100_0000_01b3);
            if self.hash {
                println!("frame {} tic {} pal {} {:016x}", self.n, gametic, palette, h);
            }
            if let Some(d) = &self.dir {
                let pal = &self.playpal[palette as usize * 768..palette as usize * 768 + 768];
                let mut v = format!("P6\n320 200\n255\n").into_bytes();
                for &p in fb {
                    v.extend_from_slice(&pal[p as usize * 3..p as usize * 3 + 3]);
                }
                let _ = std::fs::write(format!("{}/f{:06}.ppm", d, self.n), v);
            }
        }
        self.n += 1;
    }
    pub fn finish(&self) {
        if self.hash {
            println!("frames {} total {:016x}", self.n, self.total);
        }
    }
}
