//! User-interface screens of chapter 10 (status bar, messages, automap, menus, intermission,
//! finale) and the roguelike run summary (VARIANT §6.2). Nothing here depends on SDL2; all
//! drawing goes into the 320x200 palette-index screens of `Video`.
pub mod automap;
pub mod finale;
pub mod font;
pub mod hud;
pub mod intermission;
pub mod menu;
pub mod pages;
pub mod stbar;
pub mod summary;
pub mod uitest;

use crate::info::{GameMode, Version};
use crate::video::{Patch, SCREENHEIGHT, SCREENWIDTH};
use crate::wad::Wad;

/// What the UI components need from the rest of the program while they run. The integrator
/// implements it on whatever owns the display random sequence and the sound system, so that
/// display draws of sounds (chapter 11 §3 step 4) happen in exactly the order the UI asks for them.
pub trait UiHost {
    /// One display draw (`Rng::m_random`).
    fn m_random(&mut self) -> i32;
    /// Starts a sound from nowhere (chapter 11). `sfx` is the index in `data::SFX`.
    fn start_sound(&mut self, sfx: i32);
    /// Changes the music (chapter 11 §5.1). `name` as in `data::MUSIC_NAMES` (without `D_`).
    fn change_music(&mut self, name: &str, looping: bool);
}

/// Which game of an edition (needed for map titles and finale texts of Final Doom).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    Doom,
    Doom2,
    Plutonia,
    Tnt,
}

/// Game identification used by all UI components.
#[derive(Clone, Copy, Debug)]
pub struct GameId {
    pub mode: GameMode,
    pub version: Version,
    pub mission: Mission,
}
impl GameId {
    pub fn commercial(&self) -> bool {
        self.mode == GameMode::Commercial
    }
    pub fn ultimate_or_later(&self) -> bool {
        self.version >= Version::Ultimate
    }
}

/// Sound number of a name of `data::SFX` (e.g. "pistol"). Panics on an unknown name (programming error).
pub fn sfx(name: &str) -> i32 {
    match crate::data::SFX.iter().position(|s| s.name == name) {
        Some(i) => i as i32,
        None => panic!("unknown sound {}", name),
    }
}

/// A graphic that must exist (chapter 10 §0.2: a missing one is a fatal error).
pub fn patch<'a>(wad: &'a Wad, name: &str) -> &'a [u8] {
    match wad.lump_by_name(name) {
        Some(d) => d,
        None => crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_ascii_uppercase())),
    }
}

/// Width, height, left offset, top offset of a graphic.
pub fn patch_dims(data: &[u8]) -> (i32, i32, i32, i32) {
    let p = Patch::new(data);
    (p.width, p.height, p.leftoffset, p.topoffset)
}

/// Draws a graphic at (x, y) (offsets applied). A graphic that doesn't lie completely inside the
/// picture is a fatal error (chapter 10 §0.2).
pub fn draw(screen: &mut [u8], x: i32, y: i32, data: &[u8]) {
    let p = Patch::new(data);
    let x0 = x - p.leftoffset;
    let y0 = y - p.topoffset;
    if x0 < 0 || y0 < 0 || x0 + p.width > SCREENWIDTH as i32 || y0 + p.height > SCREENHEIGHT as i32 {
        crate::fatal(&format!("Bad V_DrawPatch (x={} y={} w={} h={})", x0, y0, p.width, p.height));
    }
    crate::video::draw_patch(screen, x, y, data);
}

/// Draws the named graphic at (x, y), fatal if missing or outside.
pub fn draw_named(screen: &mut [u8], wad: &Wad, x: i32, y: i32, name: &str) {
    draw(screen, x, y, patch(wad, name));
}

/// Draws the named graphic if the game file has it.
pub fn draw_if_present(screen: &mut [u8], wad: &Wad, x: i32, y: i32, name: &str) {
    if let Some(d) = wad.lump_by_name(name) {
        draw(screen, x, y, d);
    }
}

/// Covers the whole picture with a flat in tiles of 64x64 from the top left corner.
pub fn draw_flat_tiled(screen: &mut [u8], wad: &Wad, flatname: &str) {
    let flat = match wad.lump_by_name(flatname) {
        Some(d) if d.len() >= 4096 => d,
        _ => crate::fatal(&format!("W_GetNumForName: {} not found!", flatname.to_ascii_uppercase())),
    };
    for y in 0..SCREENHEIGHT {
        let row = &flat[(y & 63) * 64..(y & 63) * 64 + 64];
        for x in 0..SCREENWIDTH {
            screen[y * SCREENWIDTH + x] = row[x & 63];
        }
    }
}

/// Palette of the picture for the local player (chapter 10 §1.5, steps 1-4). Chex Quest
/// (green instead of red) is not supported.
pub fn palette_for(player: &crate::play::world::Player) -> usize {
    use crate::play::world::{PW_IRONFEET, PW_STRENGTH};
    let mut cnt = player.damagecount;
    if player.powers[PW_STRENGTH] != 0 {
        let bzc = 12 - (player.powers[PW_STRENGTH] >> 6);
        if bzc > cnt {
            cnt = bzc;
        }
    }
    if cnt != 0 {
        let mut p = (cnt + 7) >> 3;
        if p >= 8 {
            p = 7;
        }
        return (p + 1) as usize;
    }
    if player.bonuscount != 0 {
        let mut p = (player.bonuscount + 7) >> 3;
        if p >= 4 {
            p = 3;
        }
        return (p + 9) as usize;
    }
    let rad = player.powers[PW_IRONFEET];
    if rad > 4 * 32 || rad & 8 != 0 {
        return 13;
    }
    0
}

/// Map lump-style name `E1M1` / `MAP01` for display.
pub fn map_name(commercial: bool, episode: i32, map: i32) -> String {
    if commercial {
        format!("MAP{:02}", map)
    } else {
        format!("E{}M{}", episode, map)
    }
}
