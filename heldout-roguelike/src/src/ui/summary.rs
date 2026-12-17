//! The run summary screen of the roguelike variant (VARIANT §6.2).
use super::font;
use crate::wad::Wad;

/// The numbers of a run as shown by the summary (VARIANT §5, §6.2).
#[derive(Clone, Debug, Default)]
pub struct RunSummary {
    /// `run complete` if true, `run over` otherwise
    pub complete: bool,
    pub seed: u32,
    /// the map reached (last level entered)
    pub episode: i32,
    pub map: i32,
    pub commercial: bool,
    pub maps_cleared: i32,
    pub kills: i32,
    pub total_kills: i32,
    pub items: i32,
    pub total_items: i32,
    pub secrets: i32,
    pub total_secrets: i32,
    /// added level clocks, in tics
    pub time_tics: i64,
    pub cheats_used: bool,
    /// the summary clock
    pub clock: i32,
    pub next_seed: u32,
}

fn centered(screen: &mut [u8], wad: &Wad, y: i32, text: &str) {
    font::draw_text(screen, wad, font::centered_x(wad, text), y, text);
}

fn row(screen: &mut [u8], wad: &Wad, y: i32, label: &str, value: &str) {
    font::draw_text(screen, wad, 64, y, label);
    font::draw_text(screen, wad, 256 - font::text_width(wad, value), y, value);
}

/// Draws the whole summary picture (VARIANT §6.2).
pub fn draw_summary(screen: &mut [u8], wad: &Wad, s: &RunSummary) {
    super::draw_flat_tiled(screen, wad, if s.commercial { "RROCK14" } else { "FLOOR4_8" });
    centered(screen, wad, 20, if s.complete { "run complete" } else { "run over" });
    row(screen, wad, 44, "seed", &s.seed.to_string());
    row(screen, wad, 56, "reached", &super::map_name(s.commercial, s.episode, s.map));
    row(screen, wad, 68, "maps cleared", &s.maps_cleared.to_string());
    row(screen, wad, 80, "kills", &format!("{} / {}", s.kills, s.total_kills));
    row(screen, wad, 92, "items", &format!("{} / {}", s.items, s.total_items));
    row(screen, wad, 104, "secrets", &format!("{} / {}", s.secrets, s.total_secrets));
    let secs = s.time_tics / 35;
    row(screen, wad, 116, "time", &format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60));
    if s.cheats_used {
        centered(screen, wad, 140, "cheats used");
    }
    if s.clock > 70 {
        centered(screen, wad, 172, "press fire for the next run");
        centered(screen, wad, 184, &format!("next seed {}", s.next_seed));
    }
}

pub fn uitest(t: &mut super::uitest::Ctx) {
    let commercial = t.game.commercial();
    let mut s = RunSummary {
        complete: true,
        seed: 123456789,
        episode: 2,
        map: 4,
        commercial,
        maps_cleared: 11,
        kills: 432,
        total_kills: 517,
        items: 120,
        total_items: 133,
        secrets: 9,
        total_secrets: 20,
        time_tics: 35 * (3600 + 5 * 60 + 7) + 20,
        cheats_used: true,
        clock: 71,
        next_seed: 123456790,
    };
    if commercial {
        s.map = 14;
    }
    draw_summary(&mut t.video.screens[0], &t.wad, &s);
    t.save("summary_complete", 0);
    s.complete = false;
    s.cheats_used = false;
    s.clock = 70;
    s.seed = 0;
    s.next_seed = 1;
    s.time_tics = 35 * 59;
    draw_summary(&mut t.video.screens[0], &t.wad, &s);
    t.save("summary_over", 0);
}
