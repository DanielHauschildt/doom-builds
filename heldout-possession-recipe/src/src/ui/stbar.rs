//! Status bar (chapter 10 §1, VARIANT §8).
use crate::fixed::*;
use crate::game::*;
use crate::ui::display::Frontend;
use crate::video::{patch_size, Screen, SCREENWIDTH};
use crate::wad::Wad;

/// Top row of the bar.
pub const ST_Y: i32 = 168;

/// Lump numbers of the bar's graphics, looked up once.
pub struct Pics {
    /// `stbar`, or `stmbarl` and `stmbarr`
    pub bar: Vec<(i32, usize)>,
    pub tallnum: [usize; 10],
    pub shortnum: [usize; 10],
    pub minus: Option<usize>,
    pub percent: usize,
    pub keys: [usize; 6],
    pub armsbg: usize,
    /// [i][0] not owned (`stgnum`), [i][1] owned (`stysnum`)
    pub arms: [[usize; 2]; 6],
    pub faces: Vec<usize>,
    /// face backgrounds `stfb0`..`stfb3` (only needed in a network game)
    pub faceback: [Option<usize>; 4],
}

impl Pics {
    fn load(w: &Wad) -> Pics {
        let bar = match w.check("STBAR") {
            Some(l) => vec![(0, l)],
            None => vec![(0, w.get("STMBARL")), (104, w.get("STMBARR"))],
        };
        let tallnum = std::array::from_fn(|i| w.get(&format!("STTNUM{}", i)));
        let shortnum = std::array::from_fn(|i| w.get(&format!("STYSNUM{}", i)));
        let keys = std::array::from_fn(|i| w.get(&format!("STKEYS{}", i)));
        let arms = std::array::from_fn(|i| [w.get(&format!("STGNUM{}", i + 2)), w.get(&format!("STYSNUM{}", i + 2))]);
        let mut faces = Vec::with_capacity(42);
        for p in 0..5 {
            for s in 0..3 { faces.push(w.get(&format!("STFST{}{}", p, s))); }
            faces.push(w.get(&format!("STFTR{}0", p)));
            faces.push(w.get(&format!("STFTL{}0", p)));
            faces.push(w.get(&format!("STFOUCH{}", p)));
            faces.push(w.get(&format!("STFEVL{}", p)));
            faces.push(w.get(&format!("STFKILL{}", p)));
        }
        faces.push(w.get("STFGOD0"));
        faces.push(w.get("STFDEAD0"));
        Pics {
            bar, tallnum, shortnum, minus: w.check("STTMINUS"), percent: w.get("STTPRCNT"), keys, armsbg: w.get("STARMS"), arms, faces,
            faceback: std::array::from_fn(|i| w.check(&format!("STFB{}", i))),
        }
    }
}

const FACESTRIDE: i32 = 8;
const TURNOFFSET: i32 = 3;
const OUCHOFFSET: i32 = 5;
const EVILGRINOFFSET: i32 = 6;
const RAMPAGEOFFSET: i32 = 7;
const GODFACE: i32 = 40;
const DEADFACE: i32 = 41;
const MUCHPAIN: i32 = 20;

pub struct StBarState {
    pub pics: Option<Pics>,
    /// the empty bar (rows 0..32 hold rows 168..199 of the screen)
    pub bg: Screen,
    /// next picture is a complete drawing (§1.2)
    pub firsttime: bool,
    pub statusbaron: bool,
    // face (§1.4): kept from the program start
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    /// fire count, -1 = none
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub randomnumber: i32,
    /// -1 or the key graphic per color
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    // what was drawn last (-1 = nothing since the body was created)
    pub old_arms: [i32; 6],
    pub old_face: i32,
    pub old_keys: [i32; 3],
    /// palette number set last, -1 = forgotten (§1.5)
    pub palette: i32,
    /// local player's number at the first start (for `stfb`n)
    pub start_player: Option<usize>,
}

impl Default for StBarState {
    fn default() -> Self {
        StBarState {
            pics: None, bg: Screen::default(), firsttime: true, statusbaron: true,
            faceindex: 0, facecount: 0, priority: 0, lastattackdown: -1, oldhealth: -1, oldweaponsowned: [false; 9], randomnumber: 0,
            keyboxes: [-1; 3], fragscount: 0, old_arms: [-1; 6], old_face: -1, old_keys: [-1; 3], palette: -1, start_player: None,
        }
    }
}

/// A level starts or the local player's body is created anew.
pub fn start(g: &mut Game) {
    g.st_reset = false;
    if g.stbar.pics.is_none() { g.stbar.pics = Some(Pics::load(&g.wad)); }
    if g.stbar.start_player.is_none() { g.stbar.start_player = Some(if g.demoplayback { 0 } else { g.consoleplayer }); }
    let owned = g.players[g.consoleplayer].weaponowned;
    let s = &mut g.stbar;
    s.firsttime = true;
    s.statusbaron = true;
    s.faceindex = 0;
    s.palette = -1;
    s.oldhealth = -1;
    s.oldweaponsowned = owned;
    s.keyboxes = [-1; 3];
    s.old_arms = [-1; 6];
    s.old_face = -1;
    s.old_keys = [-1; 3];
}

fn pain_offset(health: i32) -> i32 {
    let h = health.min(100);
    FACESTRIDE * (((100 - h) * 5) / 101)
}

/// Once per tic of a level (also while paused or halted by the menu).
pub fn ticker(g: &mut Game) {
    // a body created during this tic (rebirth): chapter 10 §1.4, §2.1
    if g.st_reset {
        start(g);
        crate::ui::hud::start(g);
    }
    g.stbar.randomnumber = g.rng.m();
    let cp = g.consoleplayer;
    let mo_pos = g.players[cp].mo.map(|m| (g.level.mobjs[m].x, g.level.mobjs[m].y, g.level.mobjs[m].angle));
    let att_pos = g.players[cp].attacker.filter(|&a| Some(a) != g.players[cp].mo).map(|a| (g.level.mobjs[a].x, g.level.mobjs[a].y));
    let p = &g.players[cp];
    let s = &mut g.stbar;
    // keys
    for i in 0..3 {
        s.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
        if p.cards[i + 3] { s.keyboxes[i] = i as i32 + 3; }
    }
    // face
    let health = p.health;
    if s.priority < 10 && health == 0 {
        s.priority = 9;
        s.faceindex = DEADFACE;
        s.facecount = 1;
    }
    if s.priority < 9 && p.bonuscount != 0 {
        let mut grin = false;
        for i in 0..9 {
            if s.oldweaponsowned[i] != p.weaponowned[i] { grin = true; s.oldweaponsowned[i] = p.weaponowned[i]; }
        }
        if grin {
            s.priority = 8;
            s.facecount = 70;
            s.faceindex = pain_offset(health) + EVILGRINOFFSET;
        }
    }
    if s.priority < 8 && p.damagecount != 0 {
        if let Some((ax, ay)) = att_pos {
            s.priority = 7;
            if health - s.oldhealth > MUCHPAIN {
                s.facecount = 35;
                s.faceindex = pain_offset(health) + OUCHOFFSET;
            } else {
                let (mx, my, mang) = mo_pos.unwrap_or((0, 0, 0));
                let bad = point_to_angle2(mx, my, ax, ay);
                let (diff, i) = if bad > mang { let d = bad.wrapping_sub(mang); (d, d > ANG180) } else { let d = mang.wrapping_sub(bad); (d, d <= ANG180) };
                s.facecount = 35;
                s.faceindex = pain_offset(health);
                if diff < ANG45 { s.faceindex += RAMPAGEOFFSET; }
                else if i { s.faceindex += TURNOFFSET; }
                else { s.faceindex += TURNOFFSET + 1; }
            }
        }
    }
    if s.priority < 7 && p.damagecount != 0 {
        if health - s.oldhealth > MUCHPAIN {
            s.priority = 7;
            s.facecount = 35;
            s.faceindex = pain_offset(health) + OUCHOFFSET;
        } else {
            s.priority = 6;
            s.facecount = 35;
            s.faceindex = pain_offset(health) + RAMPAGEOFFSET;
        }
    }
    if s.priority < 6 {
        if p.attackdown {
            if s.lastattackdown == -1 { s.lastattackdown = 70; }
            else {
                s.lastattackdown -= 1;
                if s.lastattackdown == 0 {
                    s.priority = 5;
                    s.faceindex = pain_offset(health) + RAMPAGEOFFSET;
                    s.facecount = 1;
                    s.lastattackdown = 1;
                }
            }
        } else {
            s.lastattackdown = -1;
        }
    }
    if s.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
        s.priority = 4;
        s.faceindex = GODFACE;
        s.facecount = 1;
    }
    if s.facecount == 0 {
        s.faceindex = pain_offset(health) + s.randomnumber % 3;
        s.facecount = 17;
        s.priority = 0;
    }
    s.facecount -= 1;
    // frags
    s.fragscount = 0;
    for i in 0..4 {
        if i != cp { s.fragscount += p.frags[i]; } else { s.fragscount -= p.frags[i]; }
    }
    s.oldhealth = health;
}

/// Palette for this picture (§1.5).
pub fn choose_palette(p: &Player) -> usize {
    let mut cnt = p.damagecount;
    if p.powers[PW_STRENGTH] != 0 {
        let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
        if bzc > cnt { cnt = bzc; }
    }
    if cnt != 0 {
        (((cnt + 7) >> 3).min(7) + 1) as usize
    } else if p.bonuscount != 0 {
        (((p.bonuscount + 7) >> 3).min(3) + 9) as usize
    } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
        13
    } else {
        0
    }
}

/// Restores a rectangle of the screen from the empty bar (y in screen rows).
fn restore(bg: &Screen, scr: &mut Screen, x: i32, y: i32, w: i32, h: i32) {
    if y < ST_Y { crate::fatal("updateMultIcon: y - ST_Y < 0"); }
    for r in y.max(0)..(y + h).min(200) {
        for c in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
            scr.pixels[r as usize * SCREENWIDTH + c as usize] = bg.pixels[(r - ST_Y) as usize * SCREENWIDTH + c as usize];
        }
    }
}

/// A number of `digits` places, right edge at x (§1.3).
fn draw_num(wad: &Wad, bg: &Screen, scr: &mut Screen, nums: &[usize; 10], minus: Option<usize>, x: i32, y: i32, digits: i32, value: i32) {
    let p0 = wad.data(nums[0]);
    let (w, h, _, _) = patch_size(p0);
    let mut num = value;
    let neg = num < 0;
    if neg {
        if digits == 2 && num < -9 { num = -9; } else if digits == 3 && num < -99 { num = -99; }
        num = -num;
    }
    let left = x - digits * w;
    restore(bg, scr, left, y, w * digits, h);
    if num == 1994 { return; }
    let mut xx = x;
    if num == 0 { scr.draw_patch(xx - w, y, p0); }
    let mut n = digits;
    while num != 0 && n > 0 {
        n -= 1;
        xx -= w;
        scr.draw_patch(xx, y, wad.data(nums[(num % 10) as usize]));
        num /= 10;
    }
    if neg { if let Some(m) = minus { scr.draw_patch(xx - 8, y, wad.data(m)); } }
}

/// A graphic that changes: restores the field of the old one from the empty bar, then draws the new one.
fn update_icon(wad: &Wad, bg: &Screen, scr: &mut Screen, old: &mut i32, new: i32, pics: &[usize], x: i32, y: i32, on: bool, refresh: bool) {
    if on && (*old != new || refresh) && new != -1 {
        if *old != -1 {
            let (w, h, lo, to) = patch_size(wad.data(pics[*old as usize]));
            restore(bg, scr, x - lo, y - to, w, h);
        }
        scr.draw_patch(x, y, wad.data(pics[new as usize]));
        *old = new;
    }
}

/// Draws the status bar (when the view isn't full screen) and chooses the palette in `f.palette`.
///
/// `fullscreen`: the view is 320 x 200 (size 11). `refresh`: draw completely (§1.2): the picture began with a melt,
/// the last level picture had a full-screen view and now it is smaller, or the second picture after a help page.
/// Body creation and opening the automap ask for a complete drawing by themselves.
pub fn drawer(g: &mut Game, f: &mut Frontend, fullscreen: bool, refresh: bool) {
    if g.stbar.pics.is_none() { start(g); }
    let cp = g.consoleplayer;
    let p = &g.players[cp];
    // §1.5
    let pal = choose_palette(p) as i32;
    if pal != g.stbar.palette {
        g.stbar.palette = pal;
        f.palette = pal as usize;
    }
    let s = &mut g.stbar;
    let wad = &g.wad;
    let pics = s.pics.as_ref().unwrap();
    s.statusbaron = !fullscreen || g.automapactive;
    let refresh = s.firsttime || refresh;
    s.firsttime = false;
    let on = s.statusbaron;
    let scr = &mut f.screen;
    if refresh && on {
        for &(x, l) in &pics.bar { s.bg.draw_patch(x, 0, wad.data(l)); }
        if g.netgame {
            let n = s.start_player.unwrap_or(0);
            match pics.faceback[n] {
                Some(l) => s.bg.draw_patch(143, 0, wad.data(l)),
                None => crate::fatal(&format!("W_GetNumForName: STFB{} not found!", n)),
            }
        }
        scr.pixels[ST_Y as usize * SCREENWIDTH..].copy_from_slice(&s.bg.pixels[..32 * SCREENWIDTH]);
    }
    let dm = g.deathmatch != 0;
    let armson = on && !dm;
    let fragson = on && dm;
    let bg = &s.bg;
    if on {
        // ammo of the weapon
        let ready = if p.host.is_some() {
            (p.possess_time + 34) / 35
        } else {
            let am = g.info.weapons[p.readyweapon].ammo;
            if am < 0 || am >= 4 { 1994 } else { p.ammo[am as usize] }
        };
        draw_num(wad, bg, scr, &pics.tallnum, pics.minus, 44, 171, 3, ready);
        const AMMO_Y: [i32; 4] = [173, 179, 191, 185];
        for i in 0..4 {
            draw_num(wad, bg, scr, &pics.shortnum, pics.minus, 288, AMMO_Y[i], 3, p.ammo[i]);
            draw_num(wad, bg, scr, &pics.shortnum, pics.minus, 314, AMMO_Y[i], 3, p.maxammo[i]);
        }
        let health = match p.host { Some(h) => g.level.mobjs[h].health, None => p.health };
        if refresh { scr.draw_patch(90, 171, wad.data(pics.percent)); }
        draw_num(wad, bg, scr, &pics.tallnum, pics.minus, 90, 171, 3, health);
        if refresh { scr.draw_patch(221, 171, wad.data(pics.percent)); }
        draw_num(wad, bg, scr, &pics.tallnum, pics.minus, 221, 171, 3, p.armorpoints);
    }
    if refresh && armson { scr.draw_patch(104, 168, wad.data(pics.armsbg)); }
    for i in 0..6 {
        let owned = p.weaponowned[i + 1] as i32;
        update_icon(wad, bg, scr, &mut s.old_arms[i], owned, &pics.arms[i], 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, armson, refresh);
    }
    update_icon(wad, bg, scr, &mut s.old_face, s.faceindex, &pics.faces, 143, 168, on, refresh);
    for i in 0..3 {
        update_icon(wad, bg, scr, &mut s.old_keys[i], s.keyboxes[i], &pics.keys, 239, 171 + 10 * i as i32, on, refresh);
    }
    if fragson { draw_num(wad, bg, scr, &pics.tallnum, pics.minus, 138, 171, 2, s.fragscount); }
}
