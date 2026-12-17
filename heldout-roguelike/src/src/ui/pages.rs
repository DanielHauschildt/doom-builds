//! Title pages and the pause graphic (chapter 10 §0.4, chapter 01 §7).
use crate::wad::Wad;

/// A full page graphic (TITLEPIC, CREDIT, HELP2, ...) at (0, 0).
pub fn draw_page(screen: &mut [u8], wad: &Wad, name: &str) {
    super::draw_named(screen, wad, 0, 0, name);
}

/// The pause graphic `m_pause` (chapter 10 §0.4 step 7). `view_x`, `view_y`, `view_width`: left
/// edge, top edge and width of the 3D view (chapter 09).
pub fn draw_pause(screen: &mut [u8], wad: &Wad, view_x: i32, view_width: i32, view_y: i32, automap_open: bool) {
    let y = if automap_open { 4 } else { view_y + 4 };
    super::draw_named(screen, wad, view_x + (view_width - 68) / 2, y, "M_PAUSE");
}

/// The pages of the title loop (chapter 01 §7) for a step, counted from 1, if it shows a page:
/// (lump name, tics shown, music to start).
pub fn title_page(commercial: bool, ultimate_or_later: bool, step: i32) -> Option<(&'static str, i32, Option<&'static str>)> {
    match (commercial, step) {
        (false, 1) => Some(("TITLEPIC", 170, Some("intro"))),
        (true, 1) | (true, 5) => Some(("TITLEPIC", 385, Some("dm2ttl"))),
        (_, 3) => Some(("CREDIT", 200, None)),
        (false, 5) => Some((if ultimate_or_later { "CREDIT" } else { "HELP2" }, 200, None)),
        _ => None,
    }
}

pub fn uitest(t: &mut super::uitest::Ctx) {
    draw_page(&mut t.video.screens[0], &t.wad, "TITLEPIC");
    draw_pause(&mut t.video.screens[0], &t.wad, 0, 320, 0, false);
    t.save("page_title_paused", 0);
    draw_page(&mut t.video.screens[0], &t.wad, "CREDIT");
    t.save("page_credit", 0);
}
