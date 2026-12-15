//! doom-rs: DOOM v1.9 / Ultimate game engine with the SUPERHOT override (spec/17).
mod am;
mod deh;
mod display;
mod enemy;
mod finale;
mod game;
mod gfx;
mod hash;
mod input;
mod inter;
mod level;
mod map;
mod math;
mod menu;
mod mobj;
mod opts;
mod output;
mod pspr;
mod render;
mod save;
mod sound;
mod spec;
mod st;
mod strings;
mod tables;
mod types;
mod video;
mod wad;
mod wi;
#[cfg(feature = "window")]
mod window;

use game::Game;
use std::io::{BufWriter, Write};
use types::GState;

pub fn create(path: &str) -> BufWriter<std::fs::File> {
    BufWriter::new(std::fs::File::create(path).unwrap_or_else(|e| panic!("{path}: {e}")))
}

impl Game {
    /// One pass of the main loop's game part; the caller advances `gametic`.
    pub fn tic(&mut self) {
        if self.advancedemo {
            self.d_do_advance_demo();
        }
        self.m_ticker();
        self.g_ticker();
    }
}

/// The end of D_DoomMain: what to start with
fn start(g: &mut Game, o: &opts::Opts) {
    let commercial = g.mode == types::GameMode::Commercial;
    if let Err(e) = g.opts.apply_warp(commercial) {
        panic!("{e}");
    }
    if let Some(t) = o.turbo {
        println!("turbo scale: {t}%");
        g.input.turbo(t);
    }
    let (skill, episode, map) = (g.opts.skill, g.opts.episode, g.opts.map);
    if let Some(d) = g.opts.playdemo.clone() {
        g.singledemo = true;
        g.g_defered_play_demo(&d);
    } else if let Some(s) = &o.loadgame {
        let slot = s.bytes().next().unwrap_or(b'0').wrapping_sub(b'0');
        g.loadname = menu::save_name(slot as usize);
        g.gameaction = types::GAction::LoadGame;
    } else if o.autostart || o.record.is_some() || o.headless() {
        g.g_init_new(skill, episode, map);
        if let Some(r) = &o.record {
            g.demorecording = Some(format!("{r}.lmp"));
            g.g_begin_recording();
        }
    } else {
        g.d_start_title();
    }
}

fn run(o: opts::Opts) {
    let mut g = Game::new(o.clone());
    start(&mut g, &o);
    #[cfg(feature = "window")]
    if !o.headless() {
        window::run(&mut g, &o).unwrap_or_else(|e| panic!("{e}"));
        g.g_check_demo_status();
        return;
    }
    let mut hash = o.statehash.as_deref().map(create);
    let mut out = output::Output::new(&mut g, &o);
    let time = std::time::Instant::now();
    let mut tics = 0;
    while o.maxtics.map_or(true, |m| tics < m) {
        g.tic();
        if g.quit {
            break;
        }
        let level = (g.gamestate == GState::Level).then_some(g.gametic);
        if level.is_some() {
            if let Some(h) = &mut hash {
                h.write_all(g.hash_line().as_bytes()).expect("statehash");
            }
            if o.statedump.contains(&g.gametic) {
                let f = format!("{}.{}.json", o.statehash.as_deref().unwrap_or("state"), g.gametic);
                std::fs::write(&f, g.state_json()).unwrap_or_else(|e| panic!("{f}: {e}"));
            }
        }
        g.gametic += 1;
        tics += 1;
        if let Some(out) = &mut out {
            out.frame(&mut g, level);
        }
    }
    if g.demorecording.is_some() {
        g.g_check_demo_status();
    }
    if o.timedemo {
        println!("timed {tics} gametics in {} realtics", (time.elapsed().as_secs_f64() * 35.0) as i64);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let o = opts::Opts::parse(&args).unwrap_or_else(|e| {
        eprintln!("doom-rs: {e}");
        std::process::exit(2)
    });
    std::panic::set_hook(Box::new(|i| eprintln!("Error: {i}")));
    if std::panic::catch_unwind(move || run(o)).is_err() {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use types::*;

    const IWADS: &str = "/home/doombuild11/spec/iwads";

    fn game(args: &str) -> Game {
        let o = opts::Opts::parse(&args.split(' ').map(String::from).collect::<Vec<_>>()).unwrap();
        let mut g = Game::new(o.clone());
        start(&mut g, &o);
        g
    }

    /// Level exits, intermissions, text screens and the cast call run and draw;
    /// with DOOM_SHOTS=<dir> the pictures are written there.
    #[test]
    fn endings() {
        let shots = std::env::var("DOOM_SHOTS").ok();
        for (wad, map, secret) in
            [(1, "1 1", false), (1, "1 8", false), (1, "2 8", false), (1, "3 8", false), (1, "4 8", false), (2, "6", false), (2, "15", true), (2, "30", false)]
        {
            let iwad = format!("{IWADS}/freedoom{wad}.wad");
            if !std::path::Path::new(&iwad).is_file() {
                return;
            }
            let mut g = game(&format!("-iwad {iwad} -warp {map} -maxtics 1"));
            let mut d = display::Display::new(&mut g);
            g.snd.enabled = true;
            let (mut left, mut n, mut last) = (false, 0, GState::Level);
            for t in 0..3000 {
                g.tic();
                g.gametic += 1;
                if t == 10 {
                    if secret {
                        g.g_secret_exit_level();
                    } else {
                        g.g_exit_level();
                    }
                }
                // presses fire now and then to skip ahead
                g.input.cmd.buttons = if t % 200 == 199 { BT_ATTACK } else { 0 };
                d.display(&mut g);
                g.s_update_sounds();
                g.snd.mix(315);
                left |= g.gamestate != GState::Level;
                if let Some(dir) = &shots {
                    if g.gamestate != GState::Level && (t % 190 == 180 || last != g.gamestate) && n < 12 {
                        let mut b = g.v.screen.clone();
                        b.extend(g.rgb_palette(0));
                        std::fs::write(format!("{dir}/end{wad}_{}_{n:02}", map.replace(' ', "")), b).unwrap();
                        n += 1;
                    }
                }
                last = g.gamestate;
            }
            assert!(left, "{wad} {map}");
        }
    }

    /// A loaded game has the saved players, map objects, sectors and specials.
    #[test]
    fn save_and_load() {
        let iwad = format!("{IWADS}/freedoom2.wad");
        if !std::path::Path::new(&iwad).is_file() {
            return;
        }
        let dir = std::env::temp_dir().join("doom-rs-savetest");
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_current_dir(&dir).unwrap();
        let mut g = game(&format!("-iwad {iwad} -playdemo demo2 -maxtics 1"));
        for _ in 0..1500 {
            g.tic();
            g.gametic += 1;
        }
        g.savegameslot = 5;
        g.savedescription = "test".into();
        g.g_do_save_game();
        let mut h = game(&format!("-iwad {iwad} -loadgame 5 -maxtics 1"));
        h.g_do_load_game();
        assert_eq!((h.gamemap, h.leveltime), (g.gamemap, g.leveltime));
        let mobjs = |g: &Game| -> Vec<Mobj> {
            let t = g.thinkers.iter().filter_map(|t| if let Th::M(m) = t { Some(g.mo[*m].clone()) } else { None });
            t.filter(|m| !m.removed).collect()
        };
        let (a, b) = (mobjs(&g), mobjs(&h));
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) {
            let key = |m: &Mobj| {
                (m.x, m.y, m.z, m.angle, m.momx, m.momy, m.momz, m.typ, m.state, m.tics, m.flags, m.subsector)
            };
            assert_eq!(key(a), key(b));
            let key = |m: &Mobj| (m.health, m.movedir, m.movecount, m.reactiontime, m.threshold, m.lastlook, m.player);
            assert_eq!(key(a), key(b));
        }
        for (a, b) in g.sectors.iter().zip(&h.sectors) {
            assert_eq!((a.floorheight >> 16, a.floorpic, a.lightlevel), (b.floorheight >> 16, b.floorpic, b.lightlevel));
            assert_eq!(a.specialdata == NIL, b.specialdata == NIL);
        }
        let (a, b) = (&g.players[0], &h.players[0]);
        assert_eq!((a.health, a.ammo, a.viewz, a.killcount, a.psprites[0].state), (b.health, b.ammo, b.viewz, b.killcount, b.psprites[0].state));
        for _ in 0..500 {
            h.tic();
            h.gametic += 1;
        }
        // floorz and ceilingz are recomputed on load; after that, loading and
        // saving reproduces the file
        for (from, to) in [(5, 4), (4, 3)] {
            let mut h = game(&format!("-iwad {iwad} -loadgame {from} -maxtics 1"));
            h.g_do_load_game();
            h.savegameslot = to;
            h.savedescription = "test".into();
            h.g_do_save_game();
        }
        assert!(std::fs::read("doomsav4.dsg").unwrap() == std::fs::read("doomsav3.dsg").unwrap());
    }
}
