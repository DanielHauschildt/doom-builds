//! Status bar, automap, intermission, finale, horde lines (chapter 10 §1, §3, §5, §6, VARIANT §6). OWNER: UI-B agent.
use crate::game::fixed::*;
use crate::game::level::*;
use crate::game::*;
use crate::render::video::{Font, Patch, Screen, SCREENHEIGHT, SCREENWIDTH};
use crate::ui::finale::CAST;
use crate::ui::intermission::WiPhase;
use crate::ui::stbar::*;

fn lump<'a>(g: &'a Game, name: &str) -> &'a [u8] {
    match g.wad.get(name) {
        Some(d) => d,
        None => panic!("FATAL: W_GetNumForName: {} not found!", name.to_ascii_uppercase()),
    }
}

fn pw(g: &Game, name: &str) -> i32 {
    Patch::new(lump(g, name)).width()
}
fn ph(g: &Game, name: &str) -> i32 {
    Patch::new(lump(g, name)).height()
}

fn draw(g: &Game, scr: &mut Screen, x: i32, y: i32, name: &str) {
    scr.draw_patch(x, y, lump(g, name));
}

/// Copies a rectangle of `src` to the same place in `dst` (clipped to the screen).
fn copy_rect(src: &Screen, dst: &mut Screen, x: i32, y: i32, w: i32, h: i32) {
    for yy in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
        for xx in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
            let i = yy as usize * SCREENWIDTH + xx as usize;
            dst.pixels[i] = src.pixels[i];
        }
    }
}

// ------------------------------------------------------------------ status bar (§1)

fn face_name(f: i32) -> String {
    match f {
        FACE_GOD => "STFGOD0".into(),
        FACE_DEAD => "STFDEAD0".into(),
        _ => {
            let (p, k) = (f / FACE_STRIDE, f % FACE_STRIDE);
            match k {
                0..=2 => format!("STFST{}{}", p, k),
                3 => format!("STFTR{}0", p),
                4 => format!("STFTL{}0", p),
                5 => format!("STFOUCH{}", p),
                6 => format!("STFEVL{}", p),
                _ => format!("STFKILL{}", p),
            }
        }
    }
}

/// STlib number: clears its field from the empty bar, then draws (§1.3).
fn st_num(g: &Game, scr: &mut Screen, bg: &Screen, x: i32, y: i32, digits: i32, val: i32, tall: bool) {
    let pre = if tall { "STTNUM" } else { "STYSNUM" };
    let d0 = lump(g, &format!("{}0", pre));
    let (w, h) = (Patch::new(d0).width(), Patch::new(d0).height());
    let mut num = val;
    let neg = num < 0;
    if neg {
        if digits == 2 && num < -9 {
            num = -9;
        } else if digits == 3 && num < -99 {
            num = -99;
        }
        num = -num;
    }
    copy_rect(bg, scr, x - digits * w, y, w * digits, h);
    if num == 1994 {
        return;
    }
    let mut xx = x;
    if num == 0 {
        draw(g, scr, xx - w, y, &format!("{}0", pre));
    }
    let mut n = digits;
    while num != 0 && n > 0 {
        n -= 1;
        xx -= w;
        draw(g, scr, xx, y, &format!("{}{}", pre, num % 10));
        num /= 10;
    }
    if neg {
        if let Some(m) = g.wad.get("STTMINUS") {
            scr.draw_patch(xx - 8, y, m);
        }
    }
}

fn st_multicon(g: &Game, scr: &mut Screen, bg: &Screen, x: i32, y: i32, old: &mut i32, inum: i32, refresh: bool, name: impl Fn(i32) -> String) {
    if (*old != inum || refresh) && inum != -1 {
        if *old != -1 {
            let p = Patch::new(lump(g, &name(*old)));
            copy_rect(bg, scr, x - p.leftoffset(), y - p.topoffset(), p.width(), p.height());
        }
        draw(g, scr, x, y, &name(inum));
        *old = inum;
    }
}

/// ST_Drawer: the status bar of the local player (§1.2), with the palette of §1.5.
/// `bg` holds the empty bar in rows 168..200.
pub fn st_drawer(g: &mut Game, scr: &mut Screen, bg: &mut Screen, fullscreen: bool, refresh: bool, faceback: usize) {
    let statusbaron = !fullscreen || g.ui.am.active;
    g.ui.st.firsttime = g.ui.st.firsttime || refresh;
    g.st_do_palette();
    let refresh = g.ui.st.firsttime;
    if refresh {
        g.ui.st.firsttime = false;
        if statusbaron {
            if let Some(d) = g.wad.get("STBAR") {
                bg.draw_patch(0, 168, d);
            } else {
                draw(g, bg, 0, 168, "STMBARL");
                draw(g, bg, 104, 168, "STMBARR");
            }
            if g.netgame {
                draw(g, bg, 143, 168, &format!("STFB{}", faceback));
            }
            copy_rect(bg, scr, 0, 168, 320, 32);
        }
    }
    if !statusbaron {
        return;
    }
    let cp = g.consoleplayer;
    let p = g.players[cp].clone();
    let dm = g.deathmatch != 0;
    // ammo of the ready weapon
    let rw = p.readyweapon.clamp(0, 8) as usize;
    let at = g.info.weapons[rw].ammo;
    let ready = if at == AM_NOAMMO || !(0..4).contains(&at) { 1994 } else { p.ammo[at as usize] };
    st_num(g, scr, bg, 44, 171, 3, ready, true);
    const AMMO_Y: [i32; 4] = [173, 179, 191, 185];
    for i in 0..4 {
        st_num(g, scr, bg, 288, AMMO_Y[i], 3, p.ammo[i], false);
        st_num(g, scr, bg, 314, AMMO_Y[i], 3, p.maxammo[i], false);
    }
    if refresh {
        draw(g, scr, 90, 171, "STTPRCNT");
    }
    st_num(g, scr, bg, 90, 171, 3, p.health, true);
    if refresh {
        draw(g, scr, 221, 171, "STTPRCNT");
    }
    st_num(g, scr, bg, 221, 171, 3, p.armorpoints, true);
    // arms panel
    if refresh {
        if !dm {
            draw(g, scr, 104, 168, "STARMS");
        } else {
            let pa = Patch::new(lump(g, "STARMS"));
            copy_rect(bg, scr, 104 - pa.leftoffset(), 168 - pa.topoffset(), pa.width(), pa.height());
        }
    }
    let mut st = g.ui.st.clone();
    if !dm {
        for i in 0..6 {
            let x = 111 + (i as i32 % 3) * 12;
            let y = 172 + (i as i32 / 3) * 10;
            let inum = p.weaponowned[i + 1] as i32;
            let n = i + 2;
            st_multicon(g, scr, bg, x, y, &mut st.old_arms[i], inum, refresh, |v| {
                if v != 0 {
                    format!("STYSNUM{}", n)
                } else {
                    format!("STGNUM{}", n)
                }
            });
        }
    }
    st_multicon(g, scr, bg, 143, 168, &mut st.old_face, st.faceindex, refresh, face_name);
    for i in 0..3 {
        st_multicon(g, scr, bg, 239, 171 + 10 * i as i32, &mut st.old_keys[i], st.keyboxes[i], refresh, |v| format!("STKEYS{}", v));
    }
    if dm {
        st_num(g, scr, bg, 138, 171, 2, st.fragscount, true);
    }
    g.ui.st.old_arms = st.old_arms;
    g.ui.st.old_face = st.old_face;
    g.ui.st.old_keys = st.old_keys;
}

// ------------------------------------------------------------------ automap (§3)

const AM_FW: i32 = 320;
const AM_FH: i32 = 168;

const PLAYER_ARROW: [(i32, i32, i32, i32); 7] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 299593),
    (1198372, 0, 599186, -299593),
    (-1048576, 0, -1348168, 299593),
    (-1048576, 0, -1348168, -299593),
    (-748983, 0, -1048576, 299593),
    (-748983, 0, -1048576, -299593),
];
const CHEAT_ARROW: [(i32, i32, i32, i32); 16] = [
    (-1048576, 0, 1198372, 0),
    (1198372, 0, 599186, 199728),
    (1198372, 0, 599186, -199728),
    (-1048576, 0, -1348168, 199728),
    (-1048576, 0, -1348168, -199728),
    (-748983, 0, -1048576, 199728),
    (-748983, 0, -1048576, -199728),
    (-599186, 0, -599186, -199728),
    (-599186, -199728, -399458, -199728),
    (-399458, -199728, -399458, 299593),
    (-199728, 0, -199728, -199728),
    (-199728, -199728, 0, -199728),
    (0, -199728, 0, 299593),
    (199728, 299593, 199728, -171196),
    (199728, -171196, 237177, -208645),
    (237177, -208645, 319565, -171196),
];
const THING_TRI: [(i32, i32, i32, i32); 3] =
    [(-524288, -734000, 1048576, 0), (1048576, 0, -524288, 734000), (-524288, 734000, -524288, -734000)];

struct AmView<'a> {
    am: &'a crate::ui::automap::AmState,
}

impl<'a> AmView<'a> {
    fn draw_mline(&self, scr: &mut Screen, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, color: u8) {
        const LEFT: i32 = 1;
        const RIGHT: i32 = 2;
        const BOTTOM: i32 = 4;
        const TOP: i32 = 8;
        let am = self.am;
        let m_x2 = am.m_x.wrapping_add(am.m_w);
        let m_y2 = am.m_y.wrapping_add(am.m_h);
        let mut o1 = 0;
        let mut o2 = 0;
        if ay > m_y2 {
            o1 = TOP;
        } else if ay < am.m_y {
            o1 = BOTTOM;
        }
        if by > m_y2 {
            o2 = TOP;
        } else if by < am.m_y {
            o2 = BOTTOM;
        }
        if o1 & o2 != 0 {
            return;
        }
        if ax < am.m_x {
            o1 |= LEFT;
        } else if ax > m_x2 {
            o1 |= RIGHT;
        }
        if bx < am.m_x {
            o2 |= LEFT;
        } else if bx > m_x2 {
            o2 |= RIGHT;
        }
        if o1 & o2 != 0 {
            return;
        }
        let mut a = (am.cxmtof(ax), am.cymtof(ay));
        let mut b = (am.cxmtof(bx), am.cymtof(by));
        let outcode = |x: i32, y: i32| {
            let mut oc = 0;
            if y < 0 {
                oc |= TOP;
            } else if y >= AM_FH {
                oc |= BOTTOM;
            }
            if x < 0 {
                oc |= LEFT;
            } else if x >= AM_FW {
                oc |= RIGHT;
            }
            oc
        };
        o1 = outcode(a.0, a.1);
        o2 = outcode(b.0, b.1);
        if o1 & o2 != 0 {
            return;
        }
        while o1 | o2 != 0 {
            let outside = if o1 != 0 { o1 } else { o2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = a.1.wrapping_sub(b.1);
                let dx = b.0.wrapping_sub(a.0);
                if dy == 0 {
                    return;
                }
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1).wrapping_div(dy)), 0);
            } else if outside & BOTTOM != 0 {
                let dy = a.1.wrapping_sub(b.1);
                let dx = b.0.wrapping_sub(a.0);
                if dy == 0 {
                    return;
                }
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1 - AM_FH).wrapping_div(dy)), AM_FH - 1);
            } else if outside & RIGHT != 0 {
                let dy = b.1.wrapping_sub(a.1);
                let dx = b.0.wrapping_sub(a.0);
                if dx == 0 {
                    return;
                }
                tmp = (AM_FW - 1, a.1.wrapping_add(dy.wrapping_mul(AM_FW - 1 - a.0).wrapping_div(dx)));
            } else {
                let dy = b.1.wrapping_sub(a.1);
                let dx = b.0.wrapping_sub(a.0);
                if dx == 0 {
                    return;
                }
                tmp = (0, a.1.wrapping_add(dy.wrapping_mul(-a.0).wrapping_div(dx)));
            }
            if outside == o1 {
                a = tmp;
                o1 = outcode(a.0, a.1);
            } else {
                b = tmp;
                o2 = outcode(b.0, b.1);
            }
            if o1 & o2 != 0 {
                return;
            }
        }
        draw_fline(scr, a, b, color);
    }

    fn draw_char(&self, scr: &mut Screen, shape: &[(i32, i32, i32, i32)], angle: Angle, color: u8, x: Fixed, y: Fixed) {
        let rot = |px: Fixed, py: Fixed| -> (Fixed, Fixed) {
            if angle == 0 {
                return (px, py);
            }
            let f = fine(angle);
            let (c, s) = (finecosine(f), finesine(f));
            (fmul(px, c).wrapping_sub(fmul(py, s)), fmul(px, s).wrapping_add(fmul(py, c)))
        };
        for &(ax, ay, bx, by) in shape {
            let (ax, ay) = rot(ax, ay);
            let (bx, by) = rot(bx, by);
            self.draw_mline(scr, ax.wrapping_add(x), ay.wrapping_add(y), bx.wrapping_add(x), by.wrapping_add(y), color);
        }
    }
}

fn draw_fline(scr: &mut Screen, a: (i32, i32), b: (i32, i32), color: u8) {
    if a.0 < 0 || a.0 >= AM_FW || a.1 < 0 || a.1 >= AM_FH || b.0 < 0 || b.0 >= AM_FW || b.1 < 0 || b.1 >= AM_FH {
        return;
    }
    let dx = b.0 - a.0;
    let ax = 2 * dx.abs();
    let sx = if dx < 0 { -1 } else { 1 };
    let dy = b.1 - a.1;
    let ay = 2 * dy.abs();
    let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = a;
    if ax > ay {
        let mut d = ay - ax / 2;
        loop {
            scr.put(x, y, color);
            if x == b.0 {
                return;
            }
            if d >= 0 {
                y += sy;
                d -= ax;
            }
            x += sx;
            d += ay;
        }
    } else {
        let mut d = ax - ay / 2;
        loop {
            scr.put(x, y, color);
            if y == b.1 {
                return;
            }
            if d >= 0 {
                x += sx;
                d -= ay;
            }
            y += sy;
            d += ax;
        }
    }
}

/// AM_Drawer (§3.5).
pub fn am_drawer(g: &Game, scr: &mut Screen) {
    let am = &g.ui.am;
    if !am.active {
        return;
    }
    let v = AmView { am };
    scr.fill(0, 0, AM_FW, AM_FH, 0);
    let unit = 128 << FRACBITS;
    if am.grid {
        let mut start = am.m_x;
        let r = start.wrapping_sub(g.lvl.bmaporgx) % unit;
        if r != 0 {
            start = start.wrapping_add(unit - r);
        }
        let end = am.m_x.wrapping_add(am.m_w);
        let mut x = start;
        while x < end {
            v.draw_mline(scr, x, am.m_y, x, am.m_y.wrapping_add(am.m_h), 104);
            x = match x.checked_add(unit) {
                Some(n) => n,
                None => break,
            };
        }
        let mut start = am.m_y;
        let r = start.wrapping_sub(g.lvl.bmaporgy) % unit;
        if r != 0 {
            start = start.wrapping_add(unit - r);
        }
        let end = am.m_y.wrapping_add(am.m_h);
        let mut y = start;
        while y < end {
            v.draw_mline(scr, am.m_x, y, am.m_x.wrapping_add(am.m_w), y, 104);
            y = match y.checked_add(unit) {
                Some(n) => n,
                None => break,
            };
        }
    }
    let plr = &g.players[am.plr];
    let cheating = am.cheating != 0;
    for l in &g.lvl.lines {
        let a = &g.lvl.vertexes[l.v1];
        let b = &g.lvl.vertexes[l.v2];
        let color = if cheating || l.flags & ML_MAPPED != 0 {
            if l.flags & ML_DONTDRAW != 0 && !cheating {
                continue;
            }
            match l.backsector {
                None => 176,
                Some(bs) => {
                    let fs = &g.lvl.sectors[l.frontsector];
                    let bsec = &g.lvl.sectors[bs];
                    if l.special == 39 {
                        184
                    } else if l.flags & ML_SECRET != 0 {
                        176
                    } else if bsec.floorheight != fs.floorheight {
                        64
                    } else if bsec.ceilingheight != fs.ceilingheight {
                        231
                    } else if cheating {
                        96
                    } else {
                        continue;
                    }
                }
            }
        } else if plr.powers[PW_ALLMAP] != 0 {
            if l.flags & ML_DONTDRAW != 0 {
                continue;
            }
            99
        } else {
            continue;
        };
        v.draw_mline(scr, a.x, a.y, b.x, b.y, color);
    }
    // players
    if !g.netgame {
        if let Some(m) = plr.mo {
            let mo = &g.lvl.mobjs[m];
            let shape: &[(i32, i32, i32, i32)] = if cheating { &CHEAT_ARROW } else { &PLAYER_ARROW };
            v.draw_char(scr, shape, mo.angle, 209, mo.x, mo.y);
        }
    } else {
        const COLORS: [u8; 4] = [112, 96, 64, 176];
        for i in 0..4 {
            if g.deathmatch != 0 && !g.singledemo && i != am.plr {
                continue;
            }
            if !g.playeringame[i] {
                continue;
            }
            let p = &g.players[i];
            let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
            if let Some(m) = p.mo {
                let mo = &g.lvl.mobjs[m];
                v.draw_char(scr, &PLAYER_ARROW, mo.angle, color, mo.x, mo.y);
            }
        }
    }
    if am.cheating == 2 {
        for s in &g.lvl.sectors {
            let mut t = s.thinglist;
            let mut guard = 0;
            while let Some(i) = t {
                let mo = &g.lvl.mobjs[i];
                v.draw_char(scr, &THING_TRI, mo.angle, 112, mo.x, mo.y);
                t = mo.snext;
                guard += 1;
                if guard > 100000 {
                    break;
                }
            }
        }
    }
    scr.put(160, 84, 96);
    for (i, &(mx, my)) in am.markpoints.iter().enumerate() {
        if mx == -1 {
            continue;
        }
        let fx = am.cxmtof(mx);
        let fy = am.cymtof(my);
        if fx >= 0 && fx <= AM_FW - 5 && fy >= 0 && fy <= AM_FH - 6 {
            draw(g, scr, fx, fy, &format!("AMMNUM{}", i));
        }
    }
}

// ------------------------------------------------------------------ intermission (§5)

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn wi_lname(g: &Game, map: i32) -> String {
    if g.is_doom2() {
        format!("CWILV{:02}", map)
    } else {
        format!("WILV{}{}", g.wminfo.epsd, map)
    }
}

/// WI_drawNum: right-aligned at x; digits < 0 means as many as needed. Returns the new left x.
fn wi_num(g: &Game, scr: &mut Screen, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
    let fw = pw(g, "WINUM0");
    if digits < 0 {
        if n == 0 {
            digits = 1;
        } else {
            digits = 0;
            let mut t = n;
            while t != 0 {
                t /= 10;
                digits += 1;
            }
        }
    }
    let neg = n < 0;
    if neg {
        n = n.wrapping_neg();
    }
    if n == 1994 {
        return 0;
    }
    while digits > 0 {
        digits -= 1;
        x -= fw;
        draw(g, scr, x, y, &format!("WINUM{}", (n % 10).abs()));
        n /= 10;
    }
    if neg {
        if let Some(m) = g.wad.get("WIMINUS") {
            x -= 8;
            scr.draw_patch(x, y, m);
        }
    }
    x
}

fn wi_percent(g: &Game, scr: &mut Screen, x: i32, y: i32, p: i32) {
    if p < 0 {
        return;
    }
    draw(g, scr, x, y, "WIPCNT");
    wi_num(g, scr, x, y, p, -1);
}

fn wi_time(g: &Game, scr: &mut Screen, mut x: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }
    if t <= 61 * 59 {
        let cw = pw(g, "WICOLON");
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = wi_num(g, scr, x, y, n, 2) - cw;
            div *= 60;
            if div == 60 || t / div != 0 {
                draw(g, scr, x, y, "WICOLON");
            }
            if t / div == 0 {
                break;
            }
        }
    } else {
        let w = pw(g, "WISUCKS");
        draw(g, scr, x - w, y, "WISUCKS");
    }
}

fn wi_draw_lf(g: &Game, scr: &mut Screen) {
    let last = g.wminfo.last;
    if g.is_doom2() && last == 32 {
        draw(g, scr, (320 - pw(g, "WIF")) / 2, 2, "WIF");
        return;
    }
    if g.is_doom2() && last > 32 {
        panic!("FATAL: WI_drawLF: no name for MAP{:02}", last + 1);
    }
    let n = wi_lname(g, last);
    draw(g, scr, (320 - pw(g, &n)) / 2, 2, &n);
    let y = 2 + (5 * ph(g, &n)) / 4;
    draw(g, scr, (320 - pw(g, "WIF")) / 2, y, "WIF");
}

fn wi_draw_el(g: &Game, scr: &mut Screen) {
    let n = wi_lname(g, g.wminfo.next);
    if g.wad.get(&n).is_none() {
        // no name graphic for this map (e.g. beyond MAP32): leave it out
        draw(g, scr, (320 - pw(g, "WIENTER")) / 2, 2, "WIENTER");
        return;
    }
    draw(g, scr, (320 - pw(g, "WIENTER")) / 2, 2, "WIENTER");
    let y = 2 + (5 * ph(g, &n)) / 4;
    draw(g, scr, (320 - pw(g, &n)) / 2, y, &n);
}

fn wi_on_lnode(g: &Game, scr: &mut Screen, n: i32, names: &[&str]) {
    let e = g.wminfo.epsd as usize;
    if e > 2 || !(0..9).contains(&n) {
        return;
    }
    let (x, y) = LNODES[e][n as usize];
    for name in names {
        let p = Patch::new(lump(g, name));
        let left = x - p.leftoffset();
        let top = y - p.topoffset();
        if left >= 0 && left + p.width() < 320 && top >= 0 && top + p.height() < 200 {
            draw(g, scr, x, y, name);
            return;
        }
    }
}

fn wi_background(g: &Game, scr: &mut Screen) {
    let bg = if !g.is_doom2() && g.wminfo.epsd <= 2 { format!("WIMAP{}", g.wminfo.epsd) } else { "INTERPIC".into() };
    draw(g, scr, 0, 0, &bg);
    for (i, a) in g.ui.wi.anims.iter().enumerate() {
        let _ = i;
        if a.ctr >= 0 {
            draw(g, scr, a.x, a.y, &format!("WIA{}{:02}{:02}", g.wminfo.epsd, a.pic_of, a.ctr));
        }
    }
}

/// WI_Drawer (§5.3–§5.7).
pub fn wi_drawer(g: &mut Game, scr: &mut Screen) {
    wi_background(g, scr);
    match g.ui.wi.phase {
        WiPhase::Stats => {
            if g.deathmatch != 0 {
                wi_draw_dm(g, scr);
            } else if g.netgame {
                wi_draw_net(g, scr);
            } else {
                wi_draw_stats(g, scr);
            }
        }
        WiPhase::Map | WiPhase::End => {
            if g.ui.wi.phase == WiPhase::End {
                g.ui.wi.pointeron = true;
            }
            let g = &*g;
            if !g.is_doom2() {
                if g.wminfo.epsd > 2 {
                    wi_draw_el(g, scr);
                    return;
                }
                let last = if g.wminfo.last == 8 { g.wminfo.next - 1 } else { g.wminfo.last };
                for i in 0..=last {
                    wi_on_lnode(g, scr, i, &["WISPLAT"]);
                }
                if g.wminfo.didsecret {
                    wi_on_lnode(g, scr, 8, &["WISPLAT"]);
                }
                if g.ui.wi.pointeron {
                    wi_on_lnode(g, scr, g.wminfo.next, &["WIURH0", "WIURH1"]);
                }
            }
            if !g.is_doom2() || g.wminfo.next != 30 {
                wi_draw_el(g, scr);
            }
        }
    }
}

fn wi_draw_stats(g: &Game, scr: &mut Screen) {
    let lh = (3 * ph(g, "WINUM0")) / 2;
    let w = &g.ui.wi;
    wi_draw_lf(g, scr);
    draw(g, scr, 50, 50, "WIOSTK");
    wi_percent(g, scr, 270, 50, w.cnt_kills[0]);
    draw(g, scr, 50, 50 + lh, "WIOSTI");
    wi_percent(g, scr, 270, 50 + lh, w.cnt_items[0]);
    draw(g, scr, 50, 50 + 2 * lh, "WISCRT2");
    wi_percent(g, scr, 270, 50 + 2 * lh, w.cnt_secret[0]);
    draw(g, scr, 16, 168, "WITIME");
    wi_time(g, scr, 144, 168, w.cnt_time);
    if g.wminfo.epsd < 3 {
        draw(g, scr, 176, 168, "WIPAR");
        wi_time(g, scr, 304, 168, w.cnt_par);
    }
}

fn wi_draw_net(g: &Game, scr: &mut Screen) {
    let w = &g.ui.wi;
    let star_w = pw(g, "STFST01");
    let l = 32 + star_w / 2 + if w.dofrags == 0 { 32 } else { 0 };
    let pwid = pw(g, "WIPCNT");
    wi_draw_lf(g, scr);
    let items = if g.wad.get("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
    draw(g, scr, l + 64 - pw(g, "WIOSTK"), 50, "WIOSTK");
    draw(g, scr, l + 128 - pw(g, items), 50, items);
    draw(g, scr, l + 192 - pw(g, "WIOSTS"), 50, "WIOSTS");
    if w.dofrags != 0 {
        draw(g, scr, l + 256 - pw(g, "WIFRGS"), 50, "WIFRGS");
    }
    let mut y = 50 + ph(g, "WIOSTK");
    for i in 0..4 {
        if !g.playeringame[i] {
            continue;
        }
        let pn = format!("STPB{}", i);
        let x = l - pw(g, &pn);
        draw(g, scr, x, y, &pn);
        if i == g.wminfo.pnum {
            draw(g, scr, x, y, "STFST01");
        }
        wi_percent(g, scr, l + 64 - pwid, y + 10, w.cnt_kills[i]);
        wi_percent(g, scr, l + 128 - pwid, y + 10, w.cnt_items[i]);
        wi_percent(g, scr, l + 192 - pwid, y + 10, w.cnt_secret[i]);
        if w.dofrags != 0 {
            wi_num(g, scr, l + 256, y + 10, w.cnt_frags[i], -1);
        }
        y += 33;
    }
}

fn wi_draw_dm(g: &Game, scr: &mut Screen) {
    let w = &g.ui.wi;
    wi_draw_lf(g, scr);
    draw(g, scr, 269 - pw(g, "WIMSTT") / 2, 45, "WIMSTT");
    draw(g, scr, 10, 100, "WIKILRS");
    draw(g, scr, 5, 50, "WIVCTMS");
    for i in 0..4 {
        let x = 82 + 40 * i as i32;
        let y = 68 + 33 * i as i32;
        if g.playeringame[i] {
            let pn = format!("STPB{}", i);
            let hw = pw(g, &pn) / 2;
            draw(g, scr, x - hw, 35, &pn);
            draw(g, scr, 42 - hw, y, &pn);
            if i == g.wminfo.pnum {
                draw(g, scr, x - hw, 35, "STFDEAD0");
                draw(g, scr, 42 - hw, y, "STFST01");
            }
        }
    }
    let nw = pw(g, "WINUM0");
    for i in 0..4 {
        let y = 68 + 10 + 33 * i as i32;
        if !g.playeringame[i] {
            continue;
        }
        for j in 0..4 {
            if g.playeringame[j] {
                wi_num(g, scr, 82 + 40 * j as i32 + nw, y, w.dm_frags[i][j], 2);
            }
        }
        wi_num(g, scr, 269 + nw, y, w.dm_totals[i], 2);
    }
}

// ------------------------------------------------------------------ finale (§6)

fn sprite_lump(g: &Game, sprite: i32, frame: i32) -> Option<(usize, bool)> {
    let name = g.info.sprnames.get(sprite as usize)?.to_ascii_uppercase();
    let start = g.wad.find("S_START")?;
    let end = g.wad.find("S_END")?;
    let fc = b'A' + frame as u8;
    let mut found = None;
    for i in start + 1..end.min(g.wad.lumps.len()) {
        let n = g.wad.name(i).to_ascii_uppercase();
        let b = n.as_bytes();
        if b.len() < 6 || &n[..4] != name.as_str() {
            continue;
        }
        if b[4] == fc && (b[5] == b'0' || b[5] == b'1') {
            found = Some((i, false));
        } else if b.len() >= 8 && b[6] == fc && (b[7] == b'0' || b[7] == b'1') {
            found = Some((i, true));
        }
    }
    found
}

/// F_Drawer (§6).
pub fn f_drawer(g: &mut Game, scr: &mut Screen, font: &Font) {
    match g.ui.fin.stage {
        2 => {
            let bb = g.info.bg_flats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
            draw(g, scr, 0, 0, &bb);
            let name = g.text(CAST[g.ui.fin.castnum].1);
            let w = font.text_width(&name);
            font.draw(scr, 160 - w / 2, 180, &name);
            let st = &g.info.states[g.ui.fin.caststate as usize];
            if let Some((l, flip)) = sprite_lump(g, st.sprite, st.frame & 0x7fff) {
                let d = g.wad.lump(l);
                if flip {
                    scr.draw_patch_flipped(160, 170, d);
                } else {
                    scr.draw_patch(160, 170, d);
                }
            }
        }
        0 => {
            let flat = g.ui.fin.flat.clone();
            if let Some(d) = g.wad.get(&flat) {
                scr.tile_flat(d, 0, 0, 320, 200);
            }
            let mut count = (g.ui.fin.count - 10) / 3;
            if count < 0 {
                count = 0;
            }
            let (mut cx, mut cy) = (10, 10);
            for &c in g.ui.fin.text.as_bytes() {
                if count == 0 {
                    break;
                }
                count -= 1;
                if c == b'\n' {
                    cx = 10;
                    cy += 11;
                    continue;
                }
                let u = c.to_ascii_uppercase();
                if !(33..=95).contains(&u) || font.chars[(u - 33) as usize].is_none() {
                    cx += 4;
                    continue;
                }
                let d = font.chars[(u - 33) as usize].as_ref().unwrap();
                let w = Patch::new(d).width();
                if cx + w > 320 {
                    break;
                }
                scr.draw_patch(cx, cy, d);
                cx += w;
            }
        }
        _ => match g.gameepisode {
            1 => {
                let n = if g.version >= Version::Ultimate { "CREDIT" } else { "HELP2" };
                draw(g, scr, 0, 0, n);
            }
            2 => draw(g, scr, 0, 0, "VICTORY2"),
            3 => bunny_scroll(g, scr),
            4 => draw(g, scr, 0, 0, "ENDPIC"),
            _ => {}
        },
    }
}

fn bunny_scroll(g: &mut Game, scr: &mut Screen) {
    let count = g.ui.fin.count;
    let scrolled = (320 - (count - 230) / 2).clamp(0, 320);
    {
        let p1 = Patch::new(lump(g, "PFUB2"));
        let p2 = Patch::new(lump(g, "PFUB1"));
        for x in 0..320 {
            let (p, c) = if x + scrolled < 320 { (&p1, x + scrolled) } else { (&p2, x + scrolled - 320) };
            if c < p.width() {
                p.column(c, |row, v| scr.put(x, row, v));
            }
        }
    }
    if count < 1130 {
        return;
    }
    if count < 1180 {
        draw(g, scr, 108, 68, "END0");
        g.ui.fin.laststage = 0;
        return;
    }
    let stage = ((count - 1180) / 5).min(6);
    if stage > g.ui.fin.laststage {
        let n = g.info.sfx_num("pistol") as i32;
        g.s_start_sound(SndOrigin::None, n);
        g.ui.fin.laststage = stage;
    }
    draw(g, scr, 108, 68, &format!("END{}", stage));
}

// ------------------------------------------------------------------ title page, horde lines

/// D_PageDrawer: the page of the title loop at (0, 0).
pub fn page_drawer(g: &Game, scr: &mut Screen) {
    if !g.pagename.is_empty() {
        draw(g, scr, 0, 0, &g.pagename);
    }
}

/// Rows (y, height) of the two horde lines, if they are shown (VARIANT §6).
pub fn horde_rows(g: &Game, font: &Font) -> Vec<(i32, i32)> {
    if g.horde_hud_lines().is_none() {
        return vec![];
    }
    let h = font.height + 1;
    vec![(3 * h, h), (4 * h, h)]
}

/// The two horde lines at the top right, right-aligned to end at x 318 (VARIANT §6).
pub fn horde_drawer(g: &Game, scr: &mut Screen, font: &Font) {
    if let Some((a, b)) = g.horde_hud_lines() {
        let h = font.height + 1;
        if std::env::var_os("HUD_DEBUG").is_some() { eprintln!("horde hud {:?} w {} {}", a, font.text_width(&a), font.text_width(&b)); }
        font.draw(scr, 318 - font.text_width(&a), 3 * h, &a);
        font.draw(scr, 318 - font.text_width(&b), 4 * h, &b);
    }
}
