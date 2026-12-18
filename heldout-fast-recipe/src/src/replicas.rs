// -timedemo with drawing on several threads (see REPORT.md): each thread runs its own copy of the whole game, tic by
// tic, and draws everything except the 3D view of frames that other copies make. A copy makes the 3D view of every
// n-th frame and hands the finished screen to the main thread, which puts the frames together in their order.
use crate::exec::{Cmd, Job, K_FUZZ};
use crate::game::G;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};

const SW: usize = 320;
const SH: usize = 200;

pub struct Frame {
    gametic: i32,
    palette: i32,
    fb: Vec<u8>,
    has3d: bool,
    complete: bool,
    full3d: bool,
    ovl_used: bool,
    cov: Vec<u8>,
    ovl: Vec<u8>,
    stamp: u8,
    pre: Vec<u8>,
    tail: Vec<Cmd>,
    job: Job,
    view: (usize, usize, usize, usize),
}
unsafe impl Send for Frame {}

pub enum Msg {
    Frame(Box<Frame>),
    End(i32),
}

fn replica(args: Vec<String>, k: usize, n: usize, tx: SyncSender<Msg>, back: Receiver<Box<Frame>>) {
    let mut g = G::new(args);
    g.replica = true;
    let mut r = crate::render::Rend::new(&g, 1);
    r.replica = true;
    r.mask = vec![0; SW * SH];
    r.ovl = vec![0; SW * SH];
    g.rend = Some(r);
    g.run_tic();
    let mut frame: usize = 0;
    loop {
        g.run_tic();
        if let Some(t) = g.replica_end {
            let _ = tx.send(Msg::End(t));
            loop {
                std::thread::park();
            }
        }
        let owned = frame % n == k;
        {
            let r = g.rend.as_mut().unwrap();
            r.owned = owned;
            if owned {
                r.stamp = if r.stamp == 255 { 1 } else { r.stamp + 1 };
                if r.stamp == 1 {
                    r.mask.iter_mut().for_each(|v| *v = 0);
                    r.ovl.iter_mut().for_each(|v| *v = 0);
                }
                r.ovl_used = false;
            }
        }
        g.display();
        if owned {
            let r = g.rend.as_mut().unwrap();
            let mut f = back.try_recv().unwrap_or_else(|_| {
                Box::new(Frame {
                    gametic: 0,
                    palette: 0,
                    fb: vec![0; SW * SH],
                    has3d: false,
                    complete: true,
                    full3d: false,
                    ovl_used: false,
                    cov: vec![0; SW * SH],
                    ovl: vec![0; SW * SH],
                    stamp: 0,
                    pre: Vec::new(),
                    tail: Vec::new(),
                    job: r.job_template(),
                    view: (0, 0, 0, 0),
                })
            });
            f.gametic = g.gametic;
            f.palette = g.ui.palette;
            f.fb.copy_from_slice(&r.fb);
            f.has3d = r.has3d;
            let (vx, vy, vw, vh) = (r.viewwindowx as usize, r.viewwindowy as usize, r.scaledviewwidth as usize, r.viewheight as usize);
            let st = r.stamp;
            // does the 3D view (without the commands left to the main thread) cover the whole view window?
            let full3d = r.has3d
                && (vy..vy + vh).all(|y| {
                    let a = y * SW + vx;
                    r.mask[a..a + vw].iter().fold(true, |acc, &c| acc & (c == st))
                });
            f.full3d = full3d;
            f.ovl_used = r.ovl_used;
            f.complete = !r.has3d
                || (r.tail.is_empty()
                    && (full3d
                        || (vy..vy + vh).all(|y| {
                            let a = y * SW + vx;
                            r.mask[a..a + vw].iter().zip(&r.ovl[a..a + vw]).fold(true, |acc, (&c, &o)| acc & ((c == st) | (o == st)))
                        })));
            if !f.complete {
                f.stamp = st;
                f.tail.clear();
                f.tail.extend_from_slice(&r.tail);
                if !full3d {
                    f.cov.copy_from_slice(&r.mask);
                }
                if !full3d || r.ovl_used {
                    f.ovl.copy_from_slice(&r.ovl);
                }
                if !r.tail.is_empty() {
                    std::mem::swap(&mut f.pre, &mut r.pre);
                }
                f.job = r.job_template();
                f.view = (vx, vy, vw, vh);
            }
            if tx.send(Msg::Frame(f)).is_err() {
                return;
            }
        }
        frame += 1;
    }
}

pub fn run(args: Vec<String>, threads: usize) -> ! {
    let start = std::time::Instant::now();
    let n = (threads - 1).max(1);
    let mut rxs = Vec::new();
    let mut backs = Vec::new();
    for k in 0..n {
        let (tx, rx) = sync_channel::<Msg>(6);
        let (btx, brx) = sync_channel::<Box<Frame>>(8);
        let a = args.clone();
        std::thread::spawn(move || replica(a, k, n, tx, brx));
        rxs.push(rx);
        backs.push(btx);
    }
    let mut hashfile = std::env::var("DOOM_FRAMEHASH").ok().and_then(|p| std::fs::File::create(p).ok());
    let mut fb = vec![0u8; SW * SH];
    let mut fuzzpos = 0usize;
    let mut frame = 0usize;
    loop {
        let k = frame % n;
        let msg = rxs[k].recv();
        let msg = match msg {
            Ok(m) => m,
            Err(_) => loop {
                std::thread::park();
            },
        };
        match msg {
            Msg::End(t) => {
                let realtics = start.elapsed().as_millis() as u64 * 35 / 1000;
                println!("timed {} gametics in {} realtics", t, realtics);
                crate::finish(0);
            }
            Msg::Frame(mut f) => {
                compose(&mut fb, &mut f, &mut fuzzpos);
                if let Some(h) = hashfile.as_mut() {
                    use std::io::Write;
                    let mut x: u64 = 0xcbf29ce484222325;
                    for &b in fb.iter().chain(std::iter::once(&(f.palette as u8))) {
                        x ^= b as u64;
                        x = x.wrapping_mul(0x100000001b3);
                    }
                    let _ = writeln!(h, "{} {:016x}", f.gametic, x);
                }
                let _ = backs[k].try_send(f);
            }
        }
        frame += 1;
    }
}

fn compose(fb: &mut Vec<u8>, f: &mut Frame, fuzzpos: &mut usize) {
    if f.complete {
        // the copy's screen is the whole new picture
        std::mem::swap(fb, &mut f.fb);
        return;
    }
    let (vx, vy, vw, vh) = f.view;
    let st = f.stamp;
    let tail = !f.tail.is_empty();
    if tail && f.full3d {
        // the copy's screen after its 3D commands is right inside the view window; outside it the final screen
        std::mem::swap(fb, &mut f.pre);
        for y in 0..SH {
            let row = y * SW;
            if y < vy || y >= vy + vh {
                fb[row..row + SW].copy_from_slice(&f.fb[row..row + SW]);
            } else {
                fb[row..row + vx].copy_from_slice(&f.fb[row..row + vx]);
                fb[row + vx + vw..row + SW].copy_from_slice(&f.fb[row + vx + vw..row + SW]);
            }
        }
        run_tail(fb, f, fuzzpos);
        if f.ovl_used {
            for y in vy..vy + vh {
                let r = y * SW + vx..y * SW + vx + vw;
                blend1(&mut fb[r.clone()], &f.fb[r.clone()], &f.ovl[r], st);
            }
        }
        return;
    }
    for y in 0..SH {
        let row = y * SW;
        if y < vy || y >= vy + vh {
            fb[row..row + SW].copy_from_slice(&f.fb[row..row + SW]);
            continue;
        }
        fb[row..row + vx].copy_from_slice(&f.fb[row..row + vx]);
        fb[row + vx + vw..row + SW].copy_from_slice(&f.fb[row + vx + vw..row + SW]);
        let r = row + vx..row + vx + vw;
        if tail {
            blend1(&mut fb[r.clone()], &f.pre[r.clone()], &f.cov[r], st);
        } else {
            blend2(&mut fb[r.clone()], &f.fb[r.clone()], &f.cov[r.clone()], &f.ovl[r], st);
        }
    }
    if tail {
        run_tail(fb, f, fuzzpos);
        for y in vy..vy + vh {
            let r = y * SW + vx..y * SW + vx + vw;
            blend1(&mut fb[r.clone()], &f.fb[r.clone()], &f.ovl[r], st);
        }
    }
}

fn run_tail(fb: &mut Vec<u8>, f: &mut Frame, fuzzpos: &mut usize) {
    for c in f.tail.iter_mut() {
        if c.kind == K_FUZZ {
            c.a = *fuzzpos as i32;
            *fuzzpos = (*fuzzpos + (c.yh - c.yl) as usize + 1) % 50;
        }
    }
    let job = Job { cmds: f.tail.as_ptr(), ncmds: f.tail.len(), fb: fb.as_mut_ptr(), mask: std::ptr::null_mut(), ..f.job };
    unsafe { crate::exec::execute(&job, 0, job.viewwidth) };
}

#[inline(always)]
fn blend1(d: &mut [u8], s: &[u8], m: &[u8], st: u8) {
    for ((d, &s), &m) in d.iter_mut().zip(s).zip(m) {
        *d = if m == st { s } else { *d };
    }
}

#[inline(always)]
fn blend2(d: &mut [u8], s: &[u8], m: &[u8], o: &[u8], st: u8) {
    for (((d, &s), &m), &o) in d.iter_mut().zip(s).zip(m).zip(o) {
        *d = if m == st || o == st { s } else { *d };
    }
}
