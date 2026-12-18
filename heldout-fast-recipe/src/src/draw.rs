// Drawing of everything besides the 3D view, and the order of a picture (chapter 10 §0.4, chapter 09 §13-14).
use crate::defs::*;
use crate::game::G;
use crate::render::{Rend, SH, SW};
use crate::wad::*;
use crate::wi::WiPhase;

const ST_Y: i32 = 168;

pub struct UiLumps {
    sttnum: [usize; 10],
    stysnum: [usize; 10],
    stgnum: [usize; 10],
    faces: Vec<usize>,
    keys: [usize; 6],
    font: [Option<usize>; 128],
}

impl UiLumps {
    pub fn new(g: &G) -> Self {
        let d = |p: &str| -> [usize; 10] { std::array::from_fn(|i| lump(g, &format!("{}{}", p, i))) };
        let mut font = [None; 128];
        for c in b'!'..=b'_' {
            font[c as usize] = Some(lump(g, &format!("STCFN{:03}", c)));
        }
        UiLumps {
            sttnum: d("STTNUM"),
            stysnum: d("STYSNUM"),
            stgnum: d("STGNUM"),
            faces: (0..42).map(|i| lump(g, &face_name(i))).collect(),
            keys: std::array::from_fn(|i| lump(g, &format!("STKEYS{}", i))),
            font,
        }
    }
}

pub fn lump(g: &G, name: &str) -> usize {
    match g.wad.check_num(name) {
        Some(l) => l,
        None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
    }
}

pub fn pw(g: &G, l: usize) -> i32 {
    rd16(g.wad.lump(l), 0) as i32
}
pub fn ph(g: &G, l: usize) -> i32 {
    rd16(g.wad.lump(l), 2) as i32
}
fn plo(g: &G, l: usize) -> i32 {
    rd16(g.wad.lump(l), 4) as i32
}
fn pto(g: &G, l: usize) -> i32 {
    rd16(g.wad.lump(l), 6) as i32
}

/// V_DrawPatch into a 320-wide buffer.
pub fn draw_patch_buf(buf: &mut [u8], g: &G, x: i32, y: i32, l: usize, flip: bool) {
    let d = g.wad.lump(l);
    let w = rd16(d, 0) as i32;
    let h = rd16(d, 2) as i32;
    let x = x - rd16(d, 4) as i32;
    let y = y - rd16(d, 6) as i32;
    let rows = (buf.len() / SW) as i32;
    if x < 0 || x + w > SW as i32 || y < 0 || y + h > rows {
        crate::fatal(&format!("Bad V_DrawPatch (x={} y={} lump {})", x, y, name_str(&g.wad.lumps[l].name)));
    }
    for c in 0..w {
        let sc = if flip { w - 1 - c } else { c };
        let mut p = rd32(d, 8 + 4 * sc as usize) as usize;
        while p < d.len() && d[p] != 0xff {
            let top = d[p] as i32;
            let len = *d.get(p + 1).unwrap_or(&0) as usize;
            let mut dest = ((y + top) as usize) * SW + (x + c) as usize;
            for k in 0..len {
                if dest < buf.len() {
                    buf[dest] = *d.get(p + 3 + k).unwrap_or(&0);
                }
                dest += SW;
            }
            p += len + 4;
        }
    }
}

pub fn draw_patch(r: &mut Rend, g: &G, x: i32, y: i32, name: &str) {
    let l = lump(g, name);
    draw_patch_fb(r, g, x, y, l, false);
}

/// Draw into the screen. After the 3D view of a frame made by a game copy, the pixels drawn are marked.
pub fn draw_patch_fb(r: &mut Rend, g: &G, x: i32, y: i32, l: usize, flip: bool) {
    if !r.ovl_on {
        draw_patch_buf(&mut r.fb, g, x, y, l, flip);
        return;
    }
    r.ovl_used = true;
    draw_patch_buf(&mut r.fb, g, x, y, l, flip);
    let st = r.stamp;
    draw_patch_mark(&mut r.ovl, g, x, y, l, flip, st);
}

fn draw_patch_mark(buf: &mut [u8], g: &G, x: i32, y: i32, l: usize, flip: bool, st: u8) {
    let d = g.wad.lump(l);
    let w = rd16(d, 0) as i32;
    let x = x - rd16(d, 4) as i32;
    let y = y - rd16(d, 6) as i32;
    for c in 0..w {
        let sc = if flip { w - 1 - c } else { c };
        let mut p = rd32(d, 8 + 4 * sc as usize) as usize;
        while p < d.len() && d[p] != 0xff {
            let top = d[p] as i32;
            let len = *d.get(p + 1).unwrap_or(&0) as usize;
            let mut dest = ((y + top) as usize) * SW + (x + c) as usize;
            for _ in 0..len {
                if dest < buf.len() {
                    buf[dest] = st;
                }
                dest += SW;
            }
            p += len + 4;
        }
    }
}

fn copy_rect_from_bar(r: &mut Rend, x: i32, y: i32, w: i32, h: i32) {
    for yy in y..y + h {
        if !(ST_Y..SH as i32).contains(&yy) {
            continue;
        }
        for xx in x..x + w {
            if (0..SW as i32).contains(&xx) {
                let i = yy as usize * SW + xx as usize;
                r.fb[i] = r.stbg[(yy - ST_Y) as usize * SW + xx as usize];
            }
        }
    }
}

fn copy_rect_from_back(r: &mut Rend, ofs: usize, n: usize) {
    let e = (ofs + n).min(SW * SH);
    if ofs < e {
        r.fb[ofs..e].copy_from_slice(&r.back[ofs..e]);
    }
}

// ------------------------------------------------------------------ font
fn font_lump(g: &G, c: u8) -> Option<usize> {
    let c = c.to_ascii_uppercase();
    if c > b' ' && c <= b'_' {
        FONT.with(|f| {
            let mut f = f.borrow_mut();
            if f.is_none() {
                let mut t = [None; 128];
                for c in b'!'..=b'_' {
                    t[c as usize] = Some(lump(g, &format!("STCFN{:03}", c)));
                }
                *f = Some(t);
            }
            f.unwrap()[c as usize]
        })
    } else {
        None
    }
}

thread_local! {
    static FONT: std::cell::RefCell<Option<[Option<usize>; 128]>> = const { std::cell::RefCell::new(None) };
}

pub fn font_height(g: &G) -> i32 {
    ph(g, lump(g, "STCFN033"))
}

pub fn text_width(g: &G, s: &str) -> i32 {
    s.bytes().map(|c| font_lump(g, c).map(|l| pw(g, l)).unwrap_or(4)).sum()
}

/// A message line (chapter 10 §2.1).
fn draw_text_line(r: &mut Rend, g: &G, x0: i32, y: i32, s: &str) {
    let mut x = x0;
    for c in s.bytes() {
        match font_lump(g, c) {
            Some(l) => {
                let w = pw(g, l);
                if x + w > SW as i32 {
                    break;
                }
                draw_patch_fb(r, g, x, y, l, false);
                x += w;
            }
            None => {
                x += 4;
                if x >= SW as i32 {
                    break;
                }
            }
        }
    }
}

// ------------------------------------------------------------------ view border
pub fn fill_back_screen(r: &mut Rend, g: &G) {
    if r.scaledviewwidth == SW as i32 {
        return;
    }
    let name = if g.commercial { "GRNROCK" } else { "FLOOR7_2" };
    let f = g.wad.lump(lump(g, name)).to_vec();
    for y in 0..(SH - 32) {
        for x in 0..SW {
            r.back[y * SW + x] = *f.get((y & 63) * 64 + (x & 63)).unwrap_or(&0);
        }
    }
    let (vx, vy, vw, vh) = (r.viewwindowx, r.viewwindowy, r.scaledviewwidth, r.viewheight);
    let mut back = std::mem::take(&mut r.back);
    let t = lump(g, "BRDR_T");
    let b = lump(g, "BRDR_B");
    let mut x = vx;
    while x < vx + vw {
        draw_patch_buf(&mut back, g, x, vy - 8, t, false);
        x += 8;
    }
    let mut x = vx;
    while x < vx + vw {
        draw_patch_buf(&mut back, g, x, vy + vh, b, false);
        x += 8;
    }
    let l = lump(g, "BRDR_L");
    let rr = lump(g, "BRDR_R");
    let mut y = vy;
    while y < vy + vh {
        draw_patch_buf(&mut back, g, vx - 8, y, l, false);
        y += 8;
    }
    let mut y = vy;
    while y < vy + vh {
        draw_patch_buf(&mut back, g, vx + vw, y, rr, false);
        y += 8;
    }
    draw_patch_buf(&mut back, g, vx - 8, vy - 8, lump(g, "BRDR_TL"), false);
    draw_patch_buf(&mut back, g, vx + vw, vy - 8, lump(g, "BRDR_TR"), false);
    draw_patch_buf(&mut back, g, vx - 8, vy + vh, lump(g, "BRDR_BL"), false);
    draw_patch_buf(&mut back, g, vx + vw, vy + vh, lump(g, "BRDR_BR"), false);
    r.back = back;
}

fn draw_view_border(r: &mut Rend) {
    if r.scaledviewwidth == SW as i32 {
        return;
    }
    let top = ((SH as i32 - 32) - r.viewheight) / 2;
    let side = (SW as i32 - r.scaledviewwidth) / 2;
    copy_rect_from_back(r, 0, (top * SW as i32 + side) as usize);
    let ofs = (r.viewheight + top) * SW as i32 - side;
    copy_rect_from_back(r, ofs as usize, (top * SW as i32 + side) as usize);
    let mut ofs = top * SW as i32 + SW as i32 - side;
    let side2 = side << 1;
    for _ in 1..r.viewheight {
        copy_rect_from_back(r, ofs as usize, side2 as usize);
        ofs += SW as i32;
    }
}

fn erase_text_line(r: &mut Rend, y0: i32, lh: i32) {
    for y in y0..y0 + lh {
        let yoff = (y * SW as i32) as usize;
        if y < r.viewwindowy || y >= r.viewwindowy + r.viewheight {
            copy_rect_from_back(r, yoff, SW);
        } else {
            copy_rect_from_back(r, yoff, r.viewwindowx as usize);
            copy_rect_from_back(r, yoff + (r.viewwindowx + r.viewwidth) as usize, r.viewwindowx as usize);
        }
    }
}

// ------------------------------------------------------------------ status bar
fn st_num(r: &mut Rend, g: &G, x0: i32, y: i32, num: i32, digits: i32, font: &[usize; 10]) {
    let z = font[0];
    let w = pw(g, z);
    let h = ph(g, z);
    let mut numdigits = digits;
    let mut num = num;
    let neg = num < 0;
    if neg {
        if numdigits == 2 && num < -9 {
            num = -9;
        } else if numdigits == 3 && num < -99 {
            num = -99;
        }
        num = -num;
    }
    let mut x = x0 - numdigits * w;
    copy_rect_from_bar(r, x, y, w * numdigits, h);
    if num == 1994 {
        return;
    }
    x = x0;
    if num == 0 {
        draw_patch_fb(r, g, x - w, y, font[0], false);
    }
    while num != 0 && numdigits != 0 {
        numdigits -= 1;
        x -= w;
        draw_patch_fb(r, g, x, y, font[(num % 10) as usize], false);
        num /= 10;
    }
    if neg {
        if let Some(m) = g.wad.check_num("STTMINUS") {
            draw_patch_buf(&mut r.fb, g, x - 8, y, m, false);
        }
    }
}

fn multicon(r: &mut Rend, g: &G, x: i32, y: i32, old: &mut i32, inum: i32, names: &dyn Fn(i32) -> usize, refresh: bool) {
    if (*old != inum || refresh) && inum != -1 {
        if *old != -1 {
            let l = names(*old);
            let xx = x - plo(g, l);
            let yy = y - pto(g, l);
            copy_rect_from_bar(r, xx, yy, pw(g, l), ph(g, l));
        }
        draw_patch_fb(r, g, x, y, names(inum), false);
        *old = inum;
    }
}

fn face_name(i: i32) -> String {
    if i == 40 {
        return "STFGOD0".into();
    }
    if i == 41 {
        return "STFDEAD0".into();
    }
    let p = i / 8;
    match i % 8 {
        0..=2 => format!("STFST{}{}", p, i % 8),
        3 => format!("STFTR{}0", p),
        4 => format!("STFTL{}0", p),
        5 => format!("STFOUCH{}", p),
        6 => format!("STFEVL{}", p),
        _ => format!("STFKILL{}", p),
    }
}

fn st_palette(g: &mut G) {
    let p = &g.players[g.consoleplayer];
    let mut cnt = p.damagecount;
    if p.powers[PW_STRENGTH] != 0 {
        let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
        if bzc > cnt {
            cnt = bzc;
        }
    }
    let pal = if cnt != 0 {
        ((cnt + 7) >> 3).min(7) + 1
    } else if p.bonuscount != 0 {
        ((p.bonuscount + 7) >> 3).min(3) + 9
    } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
        13
    } else {
        0
    };
    if pal != g.ui.st.palette {
        g.ui.st.palette = pal;
        g.ui.palette = pal;
    }
}

fn st_drawer(r: &mut Rend, g: &mut G, fullscreen: bool, refresh: bool) {
    g.ui.st.statusbaron = !fullscreen || g.automapactive;
    g.ui.st.firsttime = g.ui.st.firsttime || refresh;
    st_palette(g);
    let refresh = if g.ui.st.firsttime {
        g.ui.st.firsttime = false;
        if g.ui.st.statusbaron {
            // the empty bar
            let mut bg = std::mem::take(&mut r.stbg);
            match g.wad.check_num("STBAR") {
                Some(l) => draw_patch_buf(&mut bg, g, 0, 0, l, false),
                None => {
                    draw_patch_buf(&mut bg, g, 0, 0, lump(g, "STMBARL"), false);
                    draw_patch_buf(&mut bg, g, 104, 0, lump(g, "STMBARR"), false);
                }
            }
            if g.netgame {
                draw_patch_buf(&mut bg, g, 143, 0, lump(g, &format!("STFB{}", g.ui.startplayer)), false);
            }
            r.fb[ST_Y as usize * SW..].copy_from_slice(&bg);
            r.stbg = bg;
        }
        true
    } else {
        false
    };
    if !g.ui.st.statusbaron {
        return;
    }
    let cp = g.consoleplayer;
    let p = g.players[cp].clone();
    let dm = g.deathmatch != 0;
    // ready ammo
    let ammo = g.t.weaponinfo[p.readyweapon as usize].ammo;
    let readyval = if ammo == AM_NOAMMO as i32 { 1994 } else { p.ammo[ammo as usize] };
    let ul = r.ui_lumps.take().unwrap_or_else(|| Box::new(UiLumps::new(g)));
    st_num(r, g, 44, 171, readyval, 3, &ul.sttnum);
    for i in 0..4 {
        let y = [173, 179, 191, 185][i];
        st_num(r, g, 288, y, p.ammo[i], 3, &ul.stysnum);
        st_num(r, g, 314, y, p.maxammo[i], 3, &ul.stysnum);
    }
    if refresh {
        draw_patch(r, g, 90, 171, "STTPRCNT");
    }
    st_num(r, g, 90, 171, p.health, 3, &ul.sttnum);
    if refresh {
        draw_patch(r, g, 221, 171, "STTPRCNT");
    }
    st_num(r, g, 221, 171, p.armorpoints, 3, &ul.sttnum);
    // arms background
    let notdm = !dm;
    if g.ui.st.armsbg_old != notdm || refresh {
        let l = lump(g, "STARMS");
        if notdm {
            draw_patch_buf(&mut r.fb, g, 104, 168, l, false);
        } else {
            copy_rect_from_bar(r, 104 - plo(g, l), 168 - pto(g, l), pw(g, l), ph(g, l));
        }
        g.ui.st.armsbg_old = notdm;
    }
    if notdm {
        for i in 0..6 {
            let x = 111 + (i as i32 % 3) * 12;
            let y = 172 + (i as i32 / 3) * 10;
            let mut old = g.ui.st.arms_old[i];
            let names = |v: i32| if v != 0 { ul.stysnum[i + 2] } else { ul.stgnum[i + 2] };
            multicon(r, g, x, y, &mut old, p.weaponowned[i + 1] as i32, &names, refresh);
            g.ui.st.arms_old[i] = old;
        }
    }
    let mut old = g.ui.st.face_old;
    multicon(r, g, 143, 168, &mut old, g.ui.st.faceindex, &|v| ul.faces[v as usize], refresh);
    g.ui.st.face_old = old;
    for i in 0..3 {
        let mut old = g.ui.st.keys_old[i];
        multicon(r, g, 239, [171, 181, 191][i], &mut old, g.ui.st.keyboxes[i], &|v| ul.keys[v as usize], refresh);
        g.ui.st.keys_old[i] = old;
    }
    if dm {
        st_num(r, g, 138, 171, g.ui.st.fragscount, 2, &ul.sttnum);
    }
    r.ui_lumps = Some(ul);
}

// ------------------------------------------------------------------ intermission
const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn wi_num(r: &mut Rend, g: &G, x0: i32, y: i32, n: i32, digits: i32) -> i32 {
    let fw = pw(g, lump(g, "WINUM0"));
    let mut digits = digits;
    let mut n = n;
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
        n = -n;
    }
    if n == 1994 {
        return 0;
    }
    let mut x = x0;
    while digits > 0 {
        digits -= 1;
        x -= fw;
        draw_patch(r, g, x, y, &format!("WINUM{}", n % 10));
        n /= 10;
    }
    if neg {
        if let Some(m) = g.wad.check_num("WIMINUS") {
            x -= 8;
            draw_patch_buf(&mut r.fb, g, x, y, m, false);
        }
    }
    x
}

fn wi_percent(r: &mut Rend, g: &G, x: i32, y: i32, p: i32) {
    if p < 0 {
        return;
    }
    draw_patch(r, g, x, y, "WIPCNT");
    wi_num(r, g, x, y, p, -1);
}

fn wi_time(r: &mut Rend, g: &G, x0: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }
    let mut x = x0;
    if t <= 61 * 59 {
        let colon = lump(g, "WICOLON");
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = wi_num(r, g, x, y, n, 2) - pw(g, colon);
            div *= 60;
            if div == 60 || t / div != 0 {
                draw_patch_buf(&mut r.fb, g, x, y, colon, false);
            }
            if t / div == 0 {
                break;
            }
        }
    } else {
        let s = lump(g, "WISUCKS");
        draw_patch_buf(&mut r.fb, g, x - pw(g, s), y, s, false);
    }
}

fn lname(g: &G, m: i32) -> String {
    if g.commercial {
        format!("CWILV{:02}", m)
    } else {
        format!("WILV{}{}", g.wminfo.epsd, m)
    }
}

fn wi_draw_lf(r: &mut Rend, g: &G) {
    let mut y = 2;
    let last = g.wminfo.last;
    let fin = lump(g, "WIF");
    if !g.commercial || last < 32 {
        let l = lump(g, &lname(g, last));
        draw_patch_buf(&mut r.fb, g, (320 - pw(g, l)) / 2, y, l, false);
        y += (5 * ph(g, l)) / 4;
        draw_patch_buf(&mut r.fb, g, (320 - pw(g, fin)) / 2, y, fin, false);
    } else if last == 32 {
        draw_patch_buf(&mut r.fb, g, (320 - pw(g, fin)) / 2, y, fin, false);
    } else {
        crate::fatal(&format!("WI_Drawer: wbs->last > NUMCMAPS ({})", last));
    }
}

fn wi_draw_el(r: &mut Rend, g: &G) {
    let mut y = 2;
    let e = lump(g, "WIENTER");
    draw_patch_buf(&mut r.fb, g, (320 - pw(g, e)) / 2, y, e, false);
    let l = lump(g, &lname(g, g.wminfo.next));
    y += (5 * ph(g, l)) / 4;
    draw_patch_buf(&mut r.fb, g, (320 - pw(g, l)) / 2, y, l, false);
}

fn wi_background(r: &mut Rend, g: &G) {
    let name = if g.commercial || g.wminfo.epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", g.wminfo.epsd) };
    draw_patch(r, g, 0, 0, &name);
    if g.commercial || g.wminfo.epsd > 2 {
        return;
    }
    let ep = g.wminfo.epsd;
    for (i, a) in g.ui.wi.anims.iter().enumerate() {
        if a.ctr >= 0 {
            let ai = if ep == 1 && i == 8 { 4 } else { i };
            draw_patch(r, g, a.x, a.y, &format!("WIA{}{:02}{:02}", ep, ai, a.ctr));
        }
    }
}

fn wi_on_lnode(r: &mut Rend, g: &G, n: i32, names: &[&str]) {
    let (x, y) = LNODES[g.wminfo.epsd as usize][n as usize];
    for nm in names {
        let l = lump(g, nm);
        let left = x - plo(g, l);
        let top = y - pto(g, l);
        let right = left + pw(g, l);
        let bottom = top + ph(g, l);
        if left >= 0 && right < 320 && top >= 0 && bottom < 200 {
            draw_patch_buf(&mut r.fb, g, x, y, l, false);
            return;
        }
    }
}

fn wi_show_next_loc(r: &mut Rend, g: &G) {
    wi_background(r, g);
    if !g.commercial {
        if g.wminfo.epsd > 2 {
            wi_draw_el(r, g);
            return;
        }
        let last = if g.wminfo.last == 8 { g.wminfo.next - 1 } else { g.wminfo.last };
        for i in 0..=last {
            wi_on_lnode(r, g, i, &["WISPLAT"]);
        }
        if g.wminfo.didsecret {
            wi_on_lnode(r, g, 8, &["WISPLAT"]);
        }
        if g.ui.wi.snl_pointeron {
            wi_on_lnode(r, g, g.wminfo.next, &["WIURH0", "WIURH1"]);
        }
    }
    if !g.commercial || g.wminfo.next != 30 {
        wi_draw_el(r, g);
    }
}

fn wi_drawer(r: &mut Rend, g: &mut G) {
    match g.ui.wi.phase {
        WiPhase::StatCount => {
            if g.deathmatch != 0 {
                wi_dm_stats(r, g)
            } else if g.netgame {
                wi_net_stats(r, g)
            } else {
                wi_sp_stats(r, g)
            }
        }
        WiPhase::ShowNextLoc => wi_show_next_loc(r, g),
        WiPhase::NoState => {
            g.ui.wi.snl_pointeron = true;
            wi_show_next_loc(r, g)
        }
    }
}

fn wi_sp_stats(r: &mut Rend, g: &G) {
    let lh = (3 * ph(g, lump(g, "WINUM0"))) / 2;
    wi_background(r, g);
    wi_draw_lf(r, g);
    let w = &g.ui.wi;
    draw_patch(r, g, 50, 50, "WIOSTK");
    wi_percent(r, g, 270, 50, w.cnt_kills[0]);
    draw_patch(r, g, 50, 50 + lh, "WIOSTI");
    wi_percent(r, g, 270, 50 + lh, w.cnt_items[0]);
    draw_patch(r, g, 50, 50 + 2 * lh, "WISCRT2");
    wi_percent(r, g, 270, 50 + 2 * lh, w.cnt_secret[0]);
    draw_patch(r, g, 16, 168, "WITIME");
    wi_time(r, g, 160 - 16, 168, w.cnt_time);
    if g.wminfo.epsd < 3 {
        draw_patch(r, g, 160 + 16, 168, "WIPAR");
        wi_time(r, g, 320 - 16, 168, w.cnt_par);
    }
}

fn wi_net_stats(r: &mut Rend, g: &G) {
    let star = lump(g, "STFST01");
    let pwidth = pw(g, lump(g, "WIPCNT"));
    let dofrags = g.ui.wi.dofrags != 0;
    let statsx = 32 + pw(g, star) / 2 + if dofrags { 0 } else { 32 };
    wi_background(r, g);
    wi_draw_lf(r, g);
    let kills = lump(g, "WIOSTK");
    let items = g.wad.check_num("WIOBJ").unwrap_or_else(|| lump(g, "WIOSTI"));
    let secret = lump(g, "WIOSTS");
    draw_patch_buf(&mut r.fb, g, statsx + 64 - pw(g, kills), 50, kills, false);
    draw_patch_buf(&mut r.fb, g, statsx + 128 - pw(g, items), 50, items, false);
    draw_patch_buf(&mut r.fb, g, statsx + 192 - pw(g, secret), 50, secret, false);
    if dofrags {
        let f = lump(g, "WIFRGS");
        draw_patch_buf(&mut r.fb, g, statsx + 256 - pw(g, f), 50, f, false);
    }
    let mut y = 50 + ph(g, kills);
    for i in 0..MAXPLAYERS {
        if !g.playeringame[i] {
            continue;
        }
        let p = lump(g, &format!("STPB{}", i));
        let mut x = statsx;
        draw_patch_buf(&mut r.fb, g, x - pw(g, p), y, p, false);
        if i == g.consoleplayer {
            draw_patch_buf(&mut r.fb, g, x - pw(g, p), y, star, false);
        }
        x += 64;
        wi_percent(r, g, x - pwidth, y + 10, g.ui.wi.cnt_kills[i]);
        x += 64;
        wi_percent(r, g, x - pwidth, y + 10, g.ui.wi.cnt_items[i]);
        x += 64;
        wi_percent(r, g, x - pwidth, y + 10, g.ui.wi.cnt_secret[i]);
        x += 64;
        if dofrags {
            wi_num(r, g, x, y + 10, g.ui.wi.cnt_frags[i], -1);
        }
        y += 33;
    }
}

fn wi_dm_stats(r: &mut Rend, g: &G) {
    wi_background(r, g);
    wi_draw_lf(r, g);
    let total = lump(g, "WIMSTT");
    draw_patch_buf(&mut r.fb, g, 269 - pw(g, total) / 2, 68 - 33 + 10, total, false);
    draw_patch(r, g, 10, 100, "WIKILRS");
    draw_patch(r, g, 5, 50, "WIVCTMS");
    let star = lump(g, "STFST01");
    let bstar = lump(g, "STFDEAD0");
    let mut x = 42 + 40;
    let mut y = 68;
    for i in 0..MAXPLAYERS {
        if g.playeringame[i] {
            let p = lump(g, &format!("STPB{}", i));
            draw_patch_buf(&mut r.fb, g, x - pw(g, p) / 2, 35, p, false);
            draw_patch_buf(&mut r.fb, g, 42 - pw(g, p) / 2, y, p, false);
            if i == g.consoleplayer {
                draw_patch_buf(&mut r.fb, g, x - pw(g, p) / 2, 35, bstar, false);
                draw_patch_buf(&mut r.fb, g, 42 - pw(g, p) / 2, y, star, false);
            }
        }
        x += 40;
        y += 33;
    }
    let mut y = 68 + 10;
    let w = pw(g, lump(g, "WINUM0"));
    for i in 0..MAXPLAYERS {
        let mut x = 42 + 40;
        if g.playeringame[i] {
            for j in 0..MAXPLAYERS {
                if g.playeringame[j] {
                    wi_num(r, g, x + w, y, g.ui.wi.dm_frags[i][j], 2);
                }
                x += 40;
            }
            wi_num(r, g, 269 + w, y, g.ui.wi.dm_totals[i], 2);
        }
        y += 33;
    }
}

// ------------------------------------------------------------------ finale
fn finale_text(r: &mut Rend, g: &G) {
    let fl = lump(g, &g.ui.finale.flat);
    let f = g.wad.lump(fl).to_vec();
    for y in 0..SH {
        for x in 0..SW {
            r.fb[y * SW + x] = *f.get((y & 63) * 64 + (x & 63)).unwrap_or(&0);
        }
    }
    let mut cx = 10;
    let mut cy = 10;
    let mut count = (g.ui.finale.count - 10) / 3;
    if count < 0 {
        count = 0;
    }
    for c in g.ui.finale.text.bytes() {
        if count == 0 {
            break;
        }
        count -= 1;
        if c == b'\n' {
            cx = 10;
            cy += 11;
            continue;
        }
        match font_lump(g, c) {
            None => cx += 4,
            Some(l) => {
                let w = pw(g, l);
                if cx + w > SW as i32 {
                    break;
                }
                draw_patch_buf(&mut r.fb, g, cx, cy, l, false);
                cx += w;
            }
        }
    }
}

fn patch_col(r: &mut Rend, g: &G, x: i32, l: usize, col: i32) {
    let d = g.wad.lump(l);
    let mut p = rd32(d, 8 + 4 * col as usize) as usize;
    while p < d.len() && d[p] != 0xff {
        let top = d[p] as usize;
        let len = d[p + 1] as usize;
        for k in 0..len {
            let y = top + k;
            if y < SH {
                r.fb[y * SW + x as usize] = *d.get(p + 3 + k).unwrap_or(&0);
            }
        }
        p += len + 4;
    }
}

fn bunny_scroll(r: &mut Rend, g: &mut G) {
    let p1 = lump(g, "PFUB2");
    let p2 = lump(g, "PFUB1");
    let fc = g.ui.finale.count;
    let scrolled = (320 - (fc - 230) / 2).clamp(0, 320);
    for x in 0..320 {
        if x + scrolled < 320 {
            patch_col(r, g, x, p1, x + scrolled);
        } else {
            patch_col(r, g, x, p2, x + scrolled - 320);
        }
    }
    if fc < 1130 {
        return;
    }
    if fc < 1180 {
        draw_patch(r, g, (320 - 13 * 8) / 2, (200 - 8 * 8) / 2, "END0");
        g.ui.finale.laststage = 0;
        return;
    }
    let stage = ((fc - 1180) / 5).min(6);
    if stage > g.ui.finale.laststage {
        g.start_sound(crate::sound::Origin::None, crate::data::SFX_PISTOL);
        g.ui.finale.laststage = stage;
    }
    draw_patch(r, g, (320 - 13 * 8) / 2, (200 - 8 * 8) / 2, &format!("END{}", stage));
}

fn cast_drawer(r: &mut Rend, g: &G) {
    let bg = g.t.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".to_string());
    draw_patch(r, g, 0, 0, &bg);
    let name = g.text(crate::finale::CASTORDER[g.ui.finale.castnum].0);
    let w = text_width(g, &name);
    let mut cx = 160 - w / 2;
    for c in name.bytes() {
        match font_lump(g, c) {
            None => cx += 4,
            Some(l) => {
                draw_patch_buf(&mut r.fb, g, cx, 180, l, false);
                cx += pw(g, l);
            }
        }
    }
    let st = &g.t.states[g.ui.finale.caststate as usize];
    let fr = &r.sprites[st.sprite as usize][(st.frame & 0x7fff) as usize];
    let l = r.sprite_lump(fr.lump[0]);
    let flip = fr.flip[0];
    let mut fb = std::mem::take(&mut r.fb);
    draw_patch_buf(&mut fb, g, 160, 170, l, flip);
    r.fb = fb;
}

fn finale_drawer(r: &mut Rend, g: &mut G) {
    match g.ui.finale.stage {
        2 => cast_drawer(r, g),
        0 => finale_text(r, g),
        _ => match g.gameepisode {
            1 => {
                let n = if g.gamemode == GameMode::Retail { "CREDIT" } else { "HELP2" };
                draw_patch(r, g, 0, 0, n)
            }
            2 => draw_patch(r, g, 0, 0, "VICTORY2"),
            3 => bunny_scroll(r, g),
            4 => draw_patch(r, g, 0, 0, "ENDPIC"),
            _ => {}
        },
    }
}

// ------------------------------------------------------------------ the whole picture
/// D_Display. Returns true if the picture begins with a melt.
pub fn display(r: &mut Rend, g: &mut G) -> bool {
    let mut setsize = false;
    if r.setblocks != g.screenblocks || r.setdetail != g.detaillevel {
        r.execute_set_view_size(g.screenblocks, g.detaillevel);
        g.ui.oldgamestate = -1;
        g.ui.borderdrawcount = 3;
        setsize = true;
    }
    let gs = g.gamestate as i32;
    let wipe = gs != g.wipegamestate;
    if wipe {
        r.old.copy_from_slice(&r.fb);
    }
    let level = g.gamestate == GameState::Level;
    if level && g.gametic != 0 && !g.automapactive && r.viewwindowx != 0 {
        let lh = font_height(g) + 1;
        erase_text_line(r, 0, lh);
        if g.ui.chat_on {
            erase_text_line(r, lh, lh);
        }
    }
    let mut redrawsbar = false;
    match g.gamestate {
        GameState::Level => {
            if g.gametic != 0 {
                if g.automapactive {
                    crate::am::drawer(r, g);
                }
                if wipe || (r.viewheight != 200 && g.ui.st.fullscreen) {
                    redrawsbar = true;
                }
                if g.ui.inhelpscreensstate && !g.ui.inhelpscreens {
                    redrawsbar = true;
                }
                let full = r.viewheight == 200;
                st_drawer(r, g, full, redrawsbar);
                g.ui.st.fullscreen = full;
            }
        }
        GameState::Intermission => wi_drawer(r, g),
        GameState::Finale => finale_drawer(r, g),
        GameState::DemoScreen => {
            let n = g.pagename;
            draw_patch(r, g, 0, 0, n)
        }
    }
    r.has3d = false;
    if level && !g.automapactive && g.gametic != 0 && r.owned {
        let dp = g.displayplayer;
        r.render_player_view(g, dp);
        r.ovl_on = r.replica;
    }
    if level && g.gametic != 0 {
        // messages and map title
        if g.ui.hu.message_on {
            let t = g.ui.hu.text.clone();
            draw_text_line(r, g, 0, 0, &t);
        }
        if g.automapactive {
            let t = g.ui.hu.title.clone();
            let y = 167 - font_height(g);
            draw_text_line(r, g, 0, y, &t);
        }
    }
    if gs != g.ui.oldgamestate && !level {
        g.ui.palette = 0;
    }
    if level && g.ui.oldgamestate != GameState::Level as i32 {
        g.ui.viewactivestate = false;
        fill_back_screen(r, g);
    }
    let _ = setsize;
    if level && !g.automapactive && r.scaledviewwidth != 320 {
        if g.menuactive || g.ui.menuactivestate || !g.ui.viewactivestate {
            g.ui.borderdrawcount = 3;
        }
        if g.ui.borderdrawcount != 0 {
            draw_view_border(r);
            g.ui.borderdrawcount -= 1;
        }
    }
    g.ui.menuactivestate = g.menuactive;
    g.ui.viewactivestate = g.viewactive;
    g.ui.inhelpscreensstate = g.ui.inhelpscreens;
    g.ui.oldgamestate = gs;
    g.wipegamestate = gs;
    if g.paused {
        let y = if g.automapactive { 4 } else { r.viewwindowy + 4 };
        let x = r.viewwindowx + (r.scaledviewwidth - 68) / 2;
        draw_patch(r, g, x, y, "M_PAUSE");
    }
    crate::menu::drawer(r, g);
    r.ovl_on = false;
    if wipe {
        // the melt's start values: 320 display draws
        let mut y = [0i32; 320];
        y[0] = -(g.rng.m_random() % 16);
        for i in 1..320 {
            let rr = (g.rng.m_random() % 3) - 1;
            y[i] = y[i - 1] + rr;
            if y[i] > 0 {
                y[i] = 0;
            } else if y[i] == -16 {
                y[i] = -15;
            }
        }
        r.melt = y;
    }
    wipe
}
