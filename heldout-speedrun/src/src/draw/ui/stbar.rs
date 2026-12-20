//! Drawing of the status bar (chapter 10 §1.2, §1.3), lazy like the
//! original widget library: what isn't redrawn keeps its pixels.
use super::patch;
use crate::draw::video::{patch_header, Screen, SCREENWIDTH};
use crate::game::defs::*;
use crate::game::ui::stbar::face_name;
use crate::game::{Game, GameVersion};

const ST_Y: i32 = 168;
const ST_H: i32 = 32;

/// What the bar remembers between pictures.
pub struct StBarDraw {
    /// the empty bar, rows 168 to 199 of a full screen
    pub bg: Screen,
    /// graphic last drawn for each weapon number, -1 none
    arms_old: [i32; 6],
    face_old: i32,
    keys_old: [i32; 3],
    armsbg_old: bool,
    generation: u32,
    /// face background number: the local player when the program started
    pub faceback: usize,
}

impl StBarDraw {
    pub fn new(g: &Game) -> StBarDraw {
        StBarDraw {
            bg: Screen::default(),
            arms_old: [-1; 6],
            face_old: -1,
            keys_old: [-1; 3],
            armsbg_old: false,
            generation: u32::MAX,
            faceback: g.consoleplayer,
        }
    }
}

/// Restores a rectangle of rows 168.. from the empty bar.
fn restore(scr: &mut Screen, bg: &Screen, x: i32, y: i32, w: i32, h: i32) {
    if y - ST_Y < 0 {
        crate::fatal("drawNum: n->y - ST_Y < 0");
    }
    scr.copy_rect(bg, x, y, w, h);
}

fn draw_num(g: &Game, scr: &mut Screen, bg: &Screen, x: i32, y: i32, digits: i32, num: i32, big: bool) {
    let digit = |d: i32| if big { format!("STTNUM{}", d) } else { format!("STYSNUM{}", d) };
    let p0 = patch(g, &digit(0));
    let h0 = patch_header(p0);
    let (w, h) = (h0.width, h0.height);
    let mut num = num;
    let neg = num < 0;
    if neg {
        if digits == 2 && num < -9 {
            num = -9;
        } else if digits == 3 && num < -99 {
            num = -99;
        }
        num = -num;
    }
    let left = x - digits * w;
    restore(scr, bg, left, y, w * digits, h);
    if g.version == GameVersion::V12 {
        // 1.2: a negative number isn't drawn, 1994 is (chapter 16 §16.6)
        if neg {
            return;
        }
    } else if num == 1994 {
        return;
    }
    let mut cx = x;
    if num == 0 {
        scr.draw_patch(cx - w, y, p0);
    }
    let mut n = digits;
    while num != 0 && n > 0 {
        n -= 1;
        cx -= w;
        scr.draw_patch(cx, y, patch(g, &digit(num % 10)));
        num /= 10;
    }
    if neg {
        if let Some(l) = g.wad.check_num("STTMINUS") {
            scr.draw_patch(cx - 8, y, g.wad.lump(l));
        }
    }
}

/// Multi-icon: restore the old graphic's field, draw the new one.
fn update_multicon(g: &Game, scr: &mut Screen, bg: &Screen, old: &mut i32, new: i32, x: i32, y: i32, refresh: bool, name: &dyn Fn(i32) -> String) {
    if (*old != new || refresh) && new != -1 {
        if *old != -1 {
            let h = patch_header(patch(g, &name(*old)));
            let rx = x - h.leftoffset;
            let ry = y - h.topoffset;
            restore(scr, bg, rx, ry, h.width, h.height);
        }
        scr.draw_patch(x, y, patch(g, &name(new)));
        *old = new;
    }
}

/// ST_Drawer: `fullscreen` is a view of 200 rows; `refresh` asks for a
/// complete drawing (it is also done when `g.ui.st.firsttime` is set).
pub fn draw(g: &mut Game, d: &mut StBarDraw, scr: &mut Screen, fullscreen: bool, refresh: bool) {
    if d.generation != g.ui.st.generation {
        d.generation = g.ui.st.generation;
        d.arms_old = [-1; 6];
        d.face_old = -1;
        d.keys_old = [-1; 3];
        d.armsbg_old = false;
    }
    let statusbaron = !fullscreen || g.ui.am.active;
    let refresh = g.ui.st.firsttime || refresh;
    if refresh {
        g.ui.st.firsttime = false;
        // the empty bar
        if statusbaron {
            let mut bgfull = Screen::default();
            if let Some(l) = g.wad.check_num("STBAR") {
                bgfull.draw_patch(0, ST_Y, g.wad.lump(l));
            } else {
                bgfull.draw_patch(0, ST_Y, patch(g, "STMBARL"));
                bgfull.draw_patch(104, ST_Y, patch(g, "STMBARR"));
            }
            if g.netgame {
                bgfull.draw_patch(143, ST_Y, patch(g, &format!("STFB{}", d.faceback)));
            }
            let o = ST_Y as usize * SCREENWIDTH;
            d.bg.pixels[o..].copy_from_slice(&bgfull.pixels[o..]);
            scr.copy_rect(&d.bg, 0, ST_Y, SCREENWIDTH as i32, ST_H);
        }
    }
    if !statusbaron {
        return;
    }
    let g: &Game = g;
    let bg = &d.bg;
    let p = &g.players[g.consoleplayer];
    let deathmatch = g.deathmatch != 0;

    // ready ammo
    let ammo = g.info.weapons[p.readyweapon as usize].ammo;
    let ready = if ammo < 0 || ammo as usize >= NUMAMMO { 1994 } else { p.ammo[ammo as usize] };
    draw_num(g, scr, bg, 44, 171, 3, ready, true);
    // ammo and maximums: bullets, shells, cells, rockets
    for (i, &(a, y)) in [(0usize, 173), (1, 179), (2, 191), (3, 185)].iter().enumerate() {
        let _ = i;
        draw_num(g, scr, bg, 288, y, 3, p.ammo[a], false);
        draw_num(g, scr, bg, 314, y, 3, p.maxammo[a], false);
    }
    // health and armor with their percent signs
    if refresh {
        scr.draw_patch(90, 171, patch(g, "STTPRCNT"));
    }
    draw_num(g, scr, bg, 90, 171, 3, p.health, true);
    if refresh {
        scr.draw_patch(221, 171, patch(g, "STTPRCNT"));
    }
    draw_num(g, scr, bg, 221, 171, 3, p.armorpoints, true);
    // arms panel (bin icon)
    let notdm = !deathmatch;
    if d.armsbg_old != notdm || refresh {
        let pa = patch(g, "STARMS");
        if notdm {
            scr.draw_patch(104, 168, pa);
        } else {
            let h = patch_header(pa);
            restore(scr, bg, 104 - h.leftoffset, 168 - h.topoffset, h.width, h.height);
        }
        d.armsbg_old = notdm;
    }
    // weapon numbers
    if !deathmatch {
        for i in 0..6 {
            let owned = p.weaponowned[i + 1] as i32;
            let x = 111 + (i as i32 % 3) * 12;
            let y = 172 + (i as i32 / 3) * 10;
            let name = move |v: i32| if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
            update_multicon(g, scr, bg, &mut d.arms_old[i], owned, x, y, refresh, &name);
        }
    }
    // face
    let fi = g.ui.st.faceindex;
    update_multicon(g, scr, bg, &mut d.face_old, fi, 143, 168, refresh, &|v| face_name(v));
    // keys
    for i in 0..3 {
        let k = g.ui.st.keyboxes[i];
        update_multicon(g, scr, bg, &mut d.keys_old[i], k, 239, 171 + 10 * i as i32, refresh, &|v| format!("STKEYS{}", v));
    }
    // frags
    if deathmatch {
        draw_num(g, scr, bg, 138, 171, 2, g.ui.st.fragscount, true);
    }
}
