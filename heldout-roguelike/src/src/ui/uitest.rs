//! Hidden test hook `-uitest <iwad> <outprefix>`: renders the UI screens to PNG files.
use super::{GameId, Mission, UiHost};
use crate::fixed::Rng;
use crate::info::{GameMode, Info, Version};
use crate::video::Video;
use crate::wad::Wad;

/// A host that records sounds and music and owns a display sequence.
pub struct TestHost {
    pub rng: Rng,
    pub log: Vec<String>,
}
impl UiHost for TestHost {
    fn m_random(&mut self) -> i32 {
        self.rng.m_random()
    }
    fn start_sound(&mut self, sfx: i32) {
        self.rng.m_random();
        self.log.push(format!("sound {}", crate::data::SFX[sfx as usize].name));
    }
    fn change_music(&mut self, name: &str, looping: bool) {
        self.log.push(format!("music {} {}", name, looping));
    }
}

pub struct Ctx {
    pub wad: Wad,
    pub info: Info,
    pub game: GameId,
    pub video: Video,
    pub host: TestHost,
    pub prefix: String,
    playpal: Vec<u8>,
}

impl Ctx {
    /// Writes screen 0 with the given palette as `<prefix><name>.png`.
    pub fn save(&self, name: &str, palette: usize) {
        self.save_screen(name, &self.video.screens[0], palette);
    }
    pub fn save_screen(&self, name: &str, screen: &[u8], palette: usize) {
        let pal = &self.playpal[palette * 768..palette * 768 + 768];
        let mut out = format!("P6\n320 200\n255\n").into_bytes();
        for &c in screen.iter() {
            out.extend_from_slice(&pal[c as usize * 3..c as usize * 3 + 3]);
        }
        let ppm = format!("{}{}.ppm", self.prefix, name);
        let png = format!("{}{}.png", self.prefix, name);
        std::fs::write(&ppm, &out).unwrap_or_else(|e| crate::fatal(&format!("can't write {}: {}", ppm, e)));
        let mut cmd = std::process::Command::new("convert");
        cmd.arg(&ppm);
        if let Ok(sc) = std::env::var("UITEST_SCALE") {
            cmd.arg("-scale").arg(format!("{}%", sc));
        }
        let ok = cmd.arg(&png).status().map(|s| s.success()).unwrap_or(false);
        if ok {
            let _ = std::fs::remove_file(&ppm);
        }
        println!("wrote {}", if ok { &png } else { &ppm });
    }
    pub fn clear(&mut self, color: u8) {
        for s in self.video.screens.iter_mut() {
            s.fill(color);
        }
    }
}

pub fn run(iwad: &str, prefix: &str) {
    let mut wad = Wad::default();
    wad.add_file(iwad).unwrap_or_else(|e| crate::fatal(&e));
    wad.iwad_path = iwad.to_string();
    let commercial = wad.check_num("MAP01").is_some();
    let game = if commercial {
        GameId { mode: GameMode::Commercial, version: Version::V19, mission: Mission::Doom2 }
    } else {
        let mode = if wad.check_num("E4M1").is_some() {
            GameMode::Retail
        } else if wad.check_num("E3M1").is_some() {
            GameMode::Registered
        } else {
            GameMode::Shareware
        };
        let version = if mode == GameMode::Retail { Version::Ultimate } else { Version::V19 };
        GameId { mode, version, mission: Mission::Doom }
    };
    let playpal = wad.lump_by_name("PLAYPAL").unwrap_or_else(|| crate::fatal("no PLAYPAL")).to_vec();
    let mut ctx = Ctx {
        wad,
        info: Info::new(),
        game,
        video: Video::new(),
        host: TestHost { rng: Rng::default(), log: Vec::new() },
        prefix: prefix.to_string(),
        playpal,
    };
    let only = std::env::var("UITEST_ONLY").unwrap_or_default();
    let want = |n: &str| only.is_empty() || only.split(',').any(|o| o == n);
    if want("font") {
        ctx.clear(0);
        super::font::draw_text(&mut ctx.video.screens[0], &ctx.wad, 4, 4, "the quick brown fox\njumps over the lazy dog!\n0123456789 %$#@ [] _");
        ctx.save("font", 0);
    }
    if want("stbar") {
        super::stbar::uitest(&mut ctx);
    }
    if want("hud") {
        super::hud::uitest(&mut ctx);
    }
    if want("automap") {
        super::automap::uitest(&mut ctx);
    }
    if want("menu") {
        super::menu::uitest(&mut ctx);
    }
    if want("intermission") {
        super::intermission::uitest(&mut ctx);
    }
    if want("finale") {
        super::finale::uitest(&mut ctx);
    }
    if want("summary") {
        super::summary::uitest(&mut ctx);
    }
    if want("pages") {
        super::pages::uitest(&mut ctx);
    }
}
