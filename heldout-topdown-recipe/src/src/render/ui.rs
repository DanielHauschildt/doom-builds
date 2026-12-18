//! Status bar, messages, menus, automap, intermission, finale, title pages, melt (chapter 10, Views §2).
//! Everything is laid out on the 320×200 screen of chapter 10 and each pixel becomes 2×2 pixels.
use super::{Frame, SCREENHEIGHT, SCREENWIDTH};
use crate::game::automap::{F_H, F_W};
use crate::game::defs::*;
use crate::game::finale::{FinaleStage, CAST};
use crate::game::fixed::*;
use crate::game::intermission::{anim_table, WiState, LNODES};
use crate::game::menu::{ItemKind, MenuId};
use crate::game::Game;

// ------------------------------------------------------------------ pictures

/// A picture in the format of chapter 03 §4.1.
#[derive(Clone, Copy)]
pub struct Patch<'a> {
    pub data: &'a [u8],
    pub w: i32,
    pub h: i32,
    pub lo: i32,
    pub to: i32,
}

impl<'a> Patch<'a> {
    pub fn parse(data: &'a [u8]) -> Option<Patch<'a>> {
        if data.len() < 8 {
            return None;
        }
        let w = i16::from_le_bytes([data[0], data[1]]) as i32;
        let h = i16::from_le_bytes([data[2], data[3]]) as i32;
        let lo = i16::from_le_bytes([data[4], data[5]]) as i32;
        let to = i16::from_le_bytes([data[6], data[7]]) as i32;
        if w <= 0 || h < 0 || data.len() < 8 + 4 * w as usize {
            return None;
        }
        Some(Patch { data, w, h, lo, to })
    }

    fn col_ofs(&self, c: i32) -> usize {
        let o = 8 + 4 * c as usize;
        u32::from_le_bytes([self.data[o], self.data[o + 1], self.data[o + 2], self.data[o + 3]]) as usize
    }

    /// Calls `f(row, pixel)` for every pixel of column c.
    #[inline]
    fn column(&self, c: i32, mut f: impl FnMut(i32, u8)) {
        let d = self.data;
        let mut o = self.col_ofs(c);
        while o < d.len() {
            let top = d[o];
            if top == 255 {
                break;
            }
            if o + 1 >= d.len() {
                break;
            }
            let len = d[o + 1] as usize;
            let start = o + 3;
            let end = (start + len).min(d.len());
            for (k, &p) in d[start..end].iter().enumerate() {
                f(top as i32 + k as i32, p);
            }
            o += len + 4;
        }
    }
}

pub fn patch<'a>(g: &'a Game, name: &str) -> Option<Patch<'a>> {
    g.wad.get(name).and_then(Patch::parse)
}

/// A drawing surface: a buffer of `bw`×`bh` pixels showing a logical area with `scale` pixels per logical pixel.
pub struct Surf<'a> {
    pub px: &'a mut [u8],
    pub bw: i32,
    pub bh: i32,
    pub scale: i32,
}

impl<'a> Surf<'a> {
    pub fn frame(f: &'a mut Frame) -> Surf<'a> {
        Surf { px: &mut f.pixels, bw: SCREENWIDTH as i32, bh: SCREENHEIGHT as i32, scale: 2 }
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        let s = self.scale;
        let (px, py) = (x * s, y * s);
        if px < 0 || py < 0 || px + s > self.bw || py + s > self.bh {
            return;
        }
        for dy in 0..s {
            let o = ((py + dy) * self.bw + px) as usize;
            for dx in 0..s as usize {
                self.px[o + dx] = c;
            }
        }
    }

    /// Draws a picture at (x, y), offsets subtracted.
    pub fn draw(&mut self, p: &Patch, x: i32, y: i32, flip: bool) {
        let x0 = x - p.lo;
        let y0 = y - p.to;
        for c in 0..p.w {
            let src = if flip { p.w - 1 - c } else { c };
            let sx = x0 + c;
            p.column(src, |r, v| self.put(sx, y0 + r, v));
        }
    }

    pub fn draw_name(&mut self, g: &Game, name: &str, x: i32, y: i32) {
        if let Some(p) = patch(g, name) {
            self.draw(&p, x, y, false);
        }
    }

    pub fn fill(&mut self, c: u8) {
        self.px.iter_mut().for_each(|p| *p = c);
    }
}

// ------------------------------------------------------------------ fonts and texts

fn font_char<'a>(g: &'a Game, c: u8) -> Option<Patch<'a>> {
    let c = c.to_ascii_uppercase();
    if (b'!'..=b'_').contains(&c) {
        patch(g, &format!("STCFN{:03}", c))
    } else {
        None
    }
}

pub fn font_height(g: &Game) -> i32 {
    patch(g, "STCFN033").map(|p| p.h).unwrap_or(7)
}

/// A line of the heads-up texts (chapter 10 §2.1).
fn draw_text_line(s: &mut Surf, g: &Game, text: &str, x0: i32, y: i32, cursor: bool) {
    let mut x = x0;
    for &c in text.as_bytes().iter().take(80) {
        let cu = c.to_ascii_uppercase();
        if cu != b' ' && (b'!'..=b'_').contains(&cu) {
            if let Some(p) = font_char(g, cu) {
                if x + p.w > 320 {
                    break;
                }
                s.draw(&p, x, y, false);
                x += p.w;
                continue;
            }
        }
        x += 4;
        if x >= 320 {
            break;
        }
    }
    if cursor {
        if let Some(p) = font_char(g, b'_') {
            if x + p.w <= 320 {
                s.draw(&p, x, y, false);
            }
        }
    }
}

/// Menu text (chapter 10 §4.1): line breaks go 12 down.
fn write_text(s: &mut Surf, g: &Game, text: &str, x0: i32, y0: i32) {
    let (mut x, mut y) = (x0, y0);
    for &c in text.as_bytes() {
        if c == b'\n' {
            x = x0;
            y += 12;
            continue;
        }
        let Some(p) = font_char(g, c) else {
            x += 4;
            continue;
        };
        if x + p.w > 320 {
            break;
        }
        s.draw(&p, x, y, false);
        x += p.w;
    }
}

fn string_width(g: &Game, text: &str) -> i32 {
    text.bytes().map(|c| font_char(g, c).map(|p| p.w).unwrap_or(4)).sum()
}

// ------------------------------------------------------------------ entry points

/// Draws everything of chapter 10 over the frame (rows 0..335 hold the level picture).
pub fn draw_ui(g: &Game, f: &mut Frame) {
    {
        let mut s = Surf::frame(f);
        match g.gamestate {
            GameState::Level => {
                if g.am.active {
                    draw_automap(g, &mut s);
                }
                draw_status_bar(g, &mut s);
                draw_hud(g, &mut s);
            }
            GameState::Intermission => draw_intermission(g, &mut s),
            GameState::Finale => draw_finale(g, &mut s),
            GameState::DemoScreen => {
                s.fill(0);
                s.draw_name(g, &g.title.pagename, 0, 0);
            }
        }
        if g.paused {
            s.draw_name(g, "M_PAUSE", (320 - 68) / 2, 4);
        }
    }
    draw_menu(g, f);
}

/// Which PLAYPAL palette to show (chapter 10 §1.5).
pub fn palette_index(g: &Game) -> usize {
    if g.gamestate != GameState::Level {
        return 0;
    }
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
    if pal != g.stbar.st_palette.get() {
        g.stbar.st_palette.set(pal);
        g.stbar.shown_palette.set(pal as usize);
    }
    g.stbar.shown_palette.get()
}

// ------------------------------------------------------------------ status bar (§1)

fn draw_status_bar(g: &Game, s: &mut Surf) {
    // the empty bar
    let mut bgbuf = vec![0u8; 320 * 32];
    {
        let mut bg = Surf { px: &mut bgbuf, bw: 320, bh: 32, scale: 1 };
        if let Some(p) = patch(g, "STBAR") {
            bg.draw(&p, 0, 0, false);
        } else {
            bg.draw_name(g, "STMBARL", 0, 0);
            bg.draw_name(g, "STMBARR", 104, 0);
        }
        if g.netgame {
            let n = g.stbar.faceback.unwrap_or(g.consoleplayer);
            bg.draw_name(g, &format!("STFB{}", n), 143, 0);
        }
    }
    let restore = |s: &mut Surf, x: i32, y: i32, w: i32, h: i32| {
        for yy in y.max(168)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(320) {
                s.put(xx, yy, bgbuf[((yy - 168) * 320 + xx) as usize]);
            }
        }
    };
    restore(s, 0, 168, 320, 32);

    let p = &g.players[g.consoleplayer];
    let tall: Vec<Option<Patch>> = (0..10).map(|i| patch(g, &format!("STTNUM{}", i))).collect();
    let small: Vec<Option<Patch>> = (0..10).map(|i| patch(g, &format!("STYSNUM{}", i))).collect();
    let minus = patch(g, "STTMINUS");

    let draw_num = |s: &mut Surf, digits: &[Option<Patch>], x: i32, y: i32, mut num: i32, mut nd: i32| {
        let Some(d0) = digits[0] else { return };
        let w = d0.w;
        let neg = num < 0;
        if neg {
            if nd == 2 && num < -9 {
                num = -9;
            } else if nd == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        if num == 1994 {
            return;
        }
        let mut x = x;
        if num == 0 {
            s.draw(&d0, x - w, y, false);
        }
        while num != 0 && nd > 0 {
            nd -= 1;
            x -= w;
            if let Some(d) = digits[(num % 10) as usize] {
                s.draw(&d, x, y, false);
            }
            num /= 10;
        }
        if neg {
            if let Some(m) = minus {
                s.draw(&m, x - 8, y, false);
            }
        }
    };

    // ammo of the weapon
    let wa = g.weaponinfo[p.readyweapon.min(8)].ammo;
    let ready = if wa as usize >= NUMAMMO { 1994 } else { p.ammo[wa as usize] };
    draw_num(s, &tall, 44, 171, ready, 3);
    // ammo list: bullets, shells, cells, rockets
    const ROWS: [i32; 4] = [173, 179, 191, 185];
    for i in 0..4 {
        draw_num(s, &small, 288, ROWS[i], p.ammo[i], 3);
        draw_num(s, &small, 314, ROWS[i], p.maxammo[i], 3);
    }
    s.draw_name(g, "STTPRCNT", 90, 171);
    draw_num(s, &tall, 90, 171, p.health, 3);
    s.draw_name(g, "STTPRCNT", 221, 171);
    draw_num(s, &tall, 221, 171, p.armorpoints, 3);
    if g.deathmatch == 0 {
        s.draw_name(g, "STARMS", 104, 168);
        let mut old = g.stbar.arms_old.get();
        for i in 0..6 {
            let x = 111 + (i as i32 % 3) * 12;
            let y = 172 + (i as i32 / 3) * 10;
            let name_of = |v: i32| if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
            if old[i] != -1 {
                if let Some(op) = patch(g, &name_of(old[i])) {
                    restore(s, x - op.lo, y - op.to, op.w, op.h);
                }
            }
            let v = p.weaponowned[i + 1] as i32;
            s.draw_name(g, &name_of(v), x, y);
            old[i] = v;
        }
        g.stbar.arms_old.set(old);
    }
    // face
    s.draw_name(g, &crate::game::stbar::face_name(g.stbar.faceindex), 143, 168);
    // keys
    for i in 0..3 {
        let k = g.stbar.keyboxes[i];
        if k >= 0 {
            s.draw_name(g, &format!("STKEYS{}", k), 239, 171 + 10 * i as i32);
        }
    }
    if g.deathmatch != 0 {
        draw_num(s, &tall, 138, 171, g.stbar.fragscount, 2);
    }
}

// ------------------------------------------------------------------ messages (§2)

fn draw_hud(g: &Game, s: &mut Surf) {
    let fh = font_height(g);
    if g.hud.message_on {
        draw_text_line(s, g, &g.hud.message_text, 0, 0, false);
    }
    if g.hud.chat_on {
        draw_text_line(s, g, &g.hud.chat_line, 0, fh + 1, true);
    }
    if g.am.active {
        draw_text_line(s, g, &g.hud.map_title, 0, 167 - fh, false);
    }
}

// ------------------------------------------------------------------ automap (§3)

struct AmBuf {
    px: Vec<u8>,
}

impl AmBuf {
    #[inline]
    fn dot(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < F_W && y < F_H {
            self.px[(y * F_W + x) as usize] = c;
        }
    }
}

fn am_draw_mline(g: &Game, b: &mut AmBuf, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, color: u8) {
    let am = &g.am;
    let (m_x, m_y) = (am.m_x, am.m_y);
    let m_x2 = am.m_x.wrapping_add(am.m_w);
    let m_y2 = am.m_y.wrapping_add(am.m_h);
    // 1. outside the window
    if (ay > m_y2 && by > m_y2) || (ay < m_y && by < m_y) || (ax > m_x2 && bx > m_x2) || (ax < m_x && bx < m_x) {
        return;
    }
    const TOP: i32 = 1;
    const BOTTOM: i32 = 2;
    const LEFT: i32 = 4;
    const RIGHT: i32 = 8;
    let outcode = |x: i64, y: i64| -> i32 {
        let mut oc = 0;
        if y < 0 {
            oc |= TOP;
        } else if y >= F_H as i64 {
            oc |= BOTTOM;
        }
        if x < 0 {
            oc |= LEFT;
        } else if x >= F_W as i64 {
            oc |= RIGHT;
        }
        oc
    };
    let mut a = (am.cxmtof(ax) as i64, am.cymtof(ay) as i64);
    let mut bb = (am.cxmtof(bx) as i64, am.cymtof(by) as i64);
    let mut oc1 = outcode(a.0, a.1);
    let mut oc2 = outcode(bb.0, bb.1);
    if oc1 & oc2 != 0 {
        return;
    }
    while oc1 | oc2 != 0 {
        let outside = if oc1 != 0 { oc1 } else { oc2 };
        let tmp;
        if outside & TOP != 0 {
            let dy = a.1 - bb.1;
            let dx = bb.0 - a.0;
            if dy == 0 {
                return;
            }
            tmp = (a.0 + dx * a.1 / dy, 0);
        } else if outside & BOTTOM != 0 {
            let dy = a.1 - bb.1;
            let dx = bb.0 - a.0;
            if dy == 0 {
                return;
            }
            tmp = (a.0 + dx * (a.1 - F_H as i64) / dy, F_H as i64 - 1);
        } else if outside & RIGHT != 0 {
            let dy = bb.1 - a.1;
            let dx = bb.0 - a.0;
            if dx == 0 {
                return;
            }
            tmp = (F_W as i64 - 1, a.1 + dy * (F_W as i64 - 1 - a.0) / dx);
        } else {
            let dy = bb.1 - a.1;
            let dx = bb.0 - a.0;
            if dx == 0 {
                return;
            }
            tmp = (0, a.1 + dy * (-a.0) / dx);
        }
        if outside == oc1 {
            a = tmp;
            oc1 = outcode(a.0, a.1);
        } else {
            bb = tmp;
            oc2 = outcode(bb.0, bb.1);
        }
        if oc1 & oc2 != 0 {
            return;
        }
    }
    // 4. pixels
    let (mut x, mut y) = (a.0 as i32, a.1 as i32);
    let (x2, y2) = (bb.0 as i32, bb.1 as i32);
    let dx = x2 - x;
    let ax2 = 2 * dx.abs();
    let sx = if dx < 0 { -1 } else { 1 };
    let dy = y2 - y;
    let ay2 = 2 * dy.abs();
    let sy = if dy < 0 { -1 } else { 1 };
    if ax2 > ay2 {
        let mut d = ay2 - ax2 / 2;
        loop {
            b.dot(x, y, color);
            if x == x2 {
                return;
            }
            if d >= 0 {
                y += sy;
                d -= ax2;
            }
            x += sx;
            d += ay2;
        }
    } else {
        let mut d = ax2 - ay2 / 2;
        loop {
            b.dot(x, y, color);
            if y == y2 {
                return;
            }
            if d >= 0 {
                x += sx;
                d -= ay2;
            }
            y += sy;
            d += ax2;
        }
    }
}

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

fn am_rotate(x: Fixed, y: Fixed, a: Angle) -> (Fixed, Fixed) {
    let c = cos_a(a);
    let s = sin_a(a);
    (fixed_mul(x, c).wrapping_sub(fixed_mul(y, s)), fixed_mul(x, s).wrapping_add(fixed_mul(y, c)))
}

fn am_draw_character(g: &Game, b: &mut AmBuf, shape: &[(i32, i32, i32, i32)], angle: Angle, color: u8, x: Fixed, y: Fixed) {
    for &(ax, ay, bx, by) in shape {
        let (mut ax, mut ay, mut bx, mut by) = (ax, ay, bx, by);
        if angle != 0 {
            (ax, ay) = am_rotate(ax, ay, angle);
            (bx, by) = am_rotate(bx, by, angle);
        }
        am_draw_mline(g, b, ax.wrapping_add(x), ay.wrapping_add(y), bx.wrapping_add(x), by.wrapping_add(y), color);
    }
}

fn draw_automap(g: &Game, s: &mut Surf) {
    let am = &g.am;
    let mut b = AmBuf { px: vec![0u8; (F_W * F_H) as usize] };
    // grid
    if am.grid {
        let unit = 128 << FRACBITS;
        let mut start = am.m_x;
        let r = am.m_x.wrapping_sub(g.map.bmaporgx) % unit;
        if r != 0 {
            start = start.wrapping_add(unit - r);
        }
        let end = am.m_x.wrapping_add(am.m_w);
        let mut x = start;
        while x < end {
            am_draw_mline(g, &mut b, x, am.m_y, x, am.m_y.wrapping_add(am.m_h), 104);
            x = match x.checked_add(unit) {
                Some(v) => v,
                None => break,
            };
        }
        let mut start = am.m_y;
        let r = am.m_y.wrapping_sub(g.map.bmaporgy) % unit;
        if r != 0 {
            start = start.wrapping_add(unit - r);
        }
        let end = am.m_y.wrapping_add(am.m_h);
        let mut y = start;
        while y < end {
            am_draw_mline(g, &mut b, am.m_x, y, am.m_x.wrapping_add(am.m_w), y, 104);
            y = match y.checked_add(unit) {
                Some(v) => v,
                None => break,
            };
        }
    }
    // lines
    let plr = g.am_player();
    let allmap = g.players[plr].powers[PW_ALLMAP] != 0;
    let cheating = am.cheating != 0;
    for l in &g.map.lines {
        let flags = l.flags as i32;
        let mapped = flags & 256 != 0;
        let never = flags & 128 != 0;
        if !cheating && never {
            continue;
        }
        let color = if !cheating && !mapped {
            if allmap {
                99
            } else {
                continue;
            }
        } else if l.backsector.is_none() {
            176
        } else if l.special == 39 {
            184
        } else if flags & 32 != 0 {
            176
        } else {
            let fs = &g.map.sectors[l.frontsector];
            let bs = &g.map.sectors[l.backsector.unwrap()];
            if fs.floorheight != bs.floorheight {
                64
            } else if fs.ceilingheight != bs.ceilingheight {
                231
            } else if cheating {
                96
            } else {
                continue;
            }
        };
        let v1 = g.map.vertexes[l.v1];
        let v2 = g.map.vertexes[l.v2];
        am_draw_mline(g, &mut b, v1.x, v1.y, v2.x, v2.y, color);
    }
    // players
    if !g.netgame {
        if let Some(mo) = g.players[plr].mo {
            let m = &g.mobjs[mo];
            let shape: &[(i32, i32, i32, i32)] = if cheating { &CHEAT_ARROW } else { &PLAYER_ARROW };
            am_draw_character(g, &mut b, shape, m.angle, 209, m.x, m.y);
        }
    } else {
        const COLORS: [u8; 4] = [112, 96, 64, 176];
        for i in 0..MAXPLAYERS {
            let p = &g.players[i];
            if g.deathmatch != 0 && !g.singledemo && i != plr {
                continue;
            }
            if !g.playeringame[i] {
                continue;
            }
            let Some(mo) = p.mo else { continue };
            let color = if p.powers[PW_INVISIBILITY] != 0 { 246 } else { COLORS[i] };
            let m = &g.mobjs[mo];
            am_draw_character(g, &mut b, &PLAYER_ARROW, m.angle, color, m.x, m.y);
        }
    }
    // things
    if am.cheating == 2 {
        for sec in &g.map.sectors {
            let mut t = sec.thinglist;
            let mut guard = 0;
            while let Some(id) = t {
                let m = &g.mobjs[id];
                am_draw_character(g, &mut b, &THING_TRI, m.angle, 112, m.x, m.y);
                t = m.snext;
                guard += 1;
                if guard > 100000 {
                    break;
                }
            }
        }
    }
    b.dot(160, 84, 96);
    // copy to the frame
    for y in 0..F_H {
        for x in 0..F_W {
            s.put(x, y, b.px[(y * F_W + x) as usize]);
        }
    }
    // marks
    for i in 0..10 {
        if let Some((mx, my)) = am.marks[i] {
            let fx = am.cxmtof(mx);
            let fy = am.cymtof(my);
            if (0..=315).contains(&fx) && (0..=162).contains(&fy) {
                s.draw_name(g, &format!("AMMNUM{}", i), fx, fy);
            }
        }
    }
}

// ------------------------------------------------------------------ menus (§4)

fn draw_thermo(s: &mut Surf, g: &Game, x: i32, y: i32, w: i32, dot: i32) {
    let mut xx = x;
    s.draw_name(g, "M_THERML", xx, y);
    xx += 8;
    for _ in 0..w {
        s.draw_name(g, "M_THERMM", xx, y);
        xx += 8;
    }
    s.draw_name(g, "M_THERMR", xx, y);
    s.draw_name(g, "M_THERMO", x + 8 + dot * 8, y);
}

/// Draws the menu or a note/question on top (chapter 10 §4).
pub fn draw_menu(g: &Game, f: &mut Frame) {
    let mut s = Surf::frame(f);
    let s = &mut s;
    if !g.menu.active {
        return;
    }
    if let Some(m) = &g.menu.message {
        let fh = font_height(g);
        let lines: Vec<&str> = m.text.split('\n').collect();
        let mut y = 100 - (lines.len() as i32 * fh) / 2;
        for l in lines {
            let x = 160 - string_width(g, l) / 2;
            write_text(s, g, l, x, y);
            y += fh;
        }
        return;
    }
    let id = g.menu.current;
    let def = g.menu_def(id);
    match id {
        MenuId::Main => s.draw_name(g, "M_DOOM", 94, 2),
        MenuId::Episode => s.draw_name(g, "M_EPISOD", 54, 38),
        MenuId::Skill => {
            s.draw_name(g, "M_NEWG", 96, 14);
            s.draw_name(g, "M_SKILL", 54, 38);
        }
        MenuId::Options => {
            s.draw_name(g, "M_OPTTTL", 108, 15);
            s.draw_name(g, if g.cfg.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" }, 60 + 175, 37 + 16 * 2);
            s.draw_name(g, if g.cfg.show_messages == 0 { "M_MSGOFF" } else { "M_MSGON" }, 60 + 120, 37 + 16);
            draw_thermo(s, g, 60, 37 + 16 * 6, 10, g.cfg.mouse_sensitivity);
            draw_thermo(s, g, 60, 37 + 16 * 4, 9, g.cfg.screenblocks - 3);
        }
        MenuId::Sound => {
            s.draw_name(g, "M_SVOL", 60, 38);
            draw_thermo(s, g, 80, 64 + 16, 16, g.cfg.sfx_volume);
            draw_thermo(s, g, 80, 64 + 16 * 3, 16, g.cfg.music_volume);
        }
        MenuId::Load | MenuId::Save => {
            s.draw_name(g, if id == MenuId::Load { "M_LOADG" } else { "M_SAVEG" }, 72, 28);
            for i in 0..6 {
                let y = 54 + 16 * i as i32;
                let mut x = 80;
                s.draw_name(g, "M_LSLEFT", x - 8, y + 7);
                for _ in 0..24 {
                    s.draw_name(g, "M_LSCNTR", x, y + 7);
                    x += 8;
                }
                s.draw_name(g, "M_LSRGHT", x, y + 7);
                write_text(s, g, &g.menu.savegamestrings[i], 80, y);
            }
            if id == MenuId::Save && g.menu.save_string_enter {
                let slot = g.menu.save_slot;
                let w = string_width(g, &g.menu.savegamestrings[slot]);
                write_text(s, g, "_", 80 + w, 54 + 16 * slot as i32);
            }
        }
        MenuId::Read1 | MenuId::Read2 => {
            if let Some(page) = g.menu_help_page(id) {
                s.draw_name(g, page, 0, 0);
            }
        }
    }
    let mut y = def.y;
    for it in def.items {
        if it.kind != ItemKind::Empty && !it.name.is_empty() {
            s.draw_name(g, it.name, def.x, y);
        }
        y += 16;
    }
    let skull = if g.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
    s.draw_name(g, skull, def.x - 32, def.y - 5 + g.menu.item_on as i32 * 16);
}

// ------------------------------------------------------------------ intermission (§5)

fn wi_num(s: &mut Surf, g: &Game, x: i32, y: i32, n: i32, digits: i32) -> i32 {
    let Some(d0) = patch(g, "WINUM0") else { return x };
    let fw = d0.w;
    let mut digits = digits;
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
    let mut n = if neg { n.wrapping_neg() } else { n };
    if n == 1994 {
        return 0;
    }
    let mut x = x;
    while digits > 0 {
        digits -= 1;
        x -= fw;
        s.draw_name(g, &format!("WINUM{}", (n % 10).abs()), x, y);
        n /= 10;
    }
    if neg {
        if let Some(m) = patch(g, "WIMINUS") {
            x -= 8;
            s.draw(&m, x, y, false);
        }
    }
    x
}

fn wi_percent(s: &mut Surf, g: &Game, x: i32, y: i32, p: i32) {
    if p < 0 {
        return;
    }
    s.draw_name(g, "WIPCNT", x, y);
    wi_num(s, g, x, y, p, -1);
}

fn wi_time(s: &mut Surf, g: &Game, x: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }
    let colon_w = patch(g, "WICOLON").map(|p| p.w).unwrap_or(0);
    let mut x = x;
    if t <= 61 * 59 {
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = wi_num(s, g, x, y, n, 2) - colon_w;
            div *= 60;
            if div == 60 || t / div != 0 {
                s.draw_name(g, "WICOLON", x, y);
            }
            if t / div == 0 {
                break;
            }
        }
    } else if let Some(p) = patch(g, "WISUCKS") {
        s.draw(&p, x - p.w, y, false);
    }
}

fn lname(g: &Game, map: i32) -> String {
    if g.gamemode == GameMode::Commercial {
        format!("CWILV{:02}", map)
    } else {
        format!("WILV{}{}", g.wminfo.epsd, map)
    }
}

fn wi_draw_lf(s: &mut Surf, g: &Game) {
    let mut y = 2;
    let last = g.wminfo.last;
    if g.gamemode != GameMode::Commercial || last < 32 {
        if let Some(p) = patch(g, &lname(g, last)) {
            s.draw(&p, (320 - p.w) / 2, y, false);
            y += (5 * p.h) / 4;
        }
        if let Some(p) = patch(g, "WIF") {
            s.draw(&p, (320 - p.w) / 2, y, false);
        }
    } else if last == 32 {
        if let Some(p) = patch(g, "WIF") {
            s.draw(&p, (320 - p.w) / 2, y, false);
        }
    }
}

fn wi_draw_el(s: &mut Surf, g: &Game) {
    if g.gamemode == GameMode::Commercial && g.wminfo.next == 30 {
        return;
    }
    let mut y = 2;
    if let Some(p) = patch(g, "WIENTER") {
        s.draw(&p, (320 - p.w) / 2, y, false);
    }
    if let Some(p) = patch(g, &lname(g, g.wminfo.next)) {
        y += (5 * p.h) / 4;
        s.draw(&p, (320 - p.w) / 2, y, false);
    }
}

fn wi_draw_on_lnode(s: &mut Surf, g: &Game, n: i32, names: &[&str]) {
    let epsd = g.wminfo.epsd as usize;
    if epsd > 2 || !(0..9).contains(&n) {
        return;
    }
    let (x, y) = LNODES[epsd][n as usize];
    for name in names {
        if let Some(p) = patch(g, name) {
            let left = x - p.lo;
            let top = y - p.to;
            if left >= 0 && left + p.w < 320 && top >= 0 && top + p.h < 200 {
                s.draw(&p, x, y, false);
                return;
            }
        }
    }
}

fn draw_intermission(g: &Game, s: &mut Surf) {
    let epsd = g.wi_epsd();
    let bg = if g.gamemode == GameMode::Commercial || !(0..3).contains(&epsd) {
        "INTERPIC".to_string()
    } else {
        format!("WIMAP{}", epsd)
    };
    s.fill(0);
    s.draw_name(g, &bg, 0, 0);
    // animations
    for (i, a) in anim_table(epsd).iter().enumerate() {
        let Some(an) = g.wi.anims.get(i) else { break };
        if an.ctr >= 0 {
            let (ai, pic) = if epsd == 1 && i == 8 { (4, 0) } else { (i, an.ctr) };
            s.draw_name(g, &format!("WIA{}{:02}{:02}", epsd, ai, pic), a.0, a.1);
        }
    }
    match g.wi.state {
        WiState::StatCount => {
            if g.deathmatch != 0 {
                draw_dm_stats(g, s);
            } else if g.netgame {
                draw_ng_stats(g, s);
            } else {
                draw_sp_stats(g, s);
            }
        }
        WiState::ShowNextLoc | WiState::NoState => {
            if g.gamemode != GameMode::Commercial && epsd <= 2 {
                let w = &g.wminfo;
                let last = if w.last == 8 { w.next - 1 } else { w.last };
                for i in 0..=last {
                    wi_draw_on_lnode(s, g, i, &["WISPLAT"]);
                }
                if w.didsecret {
                    wi_draw_on_lnode(s, g, 8, &["WISPLAT"]);
                }
                if g.wi.pointer_on || g.wi.state == WiState::NoState {
                    wi_draw_on_lnode(s, g, w.next, &["WIURH0", "WIURH1"]);
                }
            }
            wi_draw_el(s, g);
        }
    }
}

fn draw_sp_stats(g: &Game, s: &mut Surf) {
    let lh = patch(g, "WINUM0").map(|p| 3 * p.h / 2).unwrap_or(18);
    wi_draw_lf(s, g);
    s.draw_name(g, "WIOSTK", 50, 50);
    wi_percent(s, g, 270, 50, g.wi.cnt_kills[0]);
    s.draw_name(g, "WIOSTI", 50, 50 + lh);
    wi_percent(s, g, 270, 50 + lh, g.wi.cnt_items[0]);
    s.draw_name(g, "WISCRT2", 50, 50 + 2 * lh);
    wi_percent(s, g, 270, 50 + 2 * lh, g.wi.cnt_secret[0]);
    s.draw_name(g, "WITIME", 16, 168);
    wi_time(s, g, 144, 168, g.wi.cnt_time);
    if g.gamemode == GameMode::Commercial || g.wminfo.epsd < 3 {
        s.draw_name(g, "WIPAR", 176, 168);
        wi_time(s, g, 304, 168, g.wi.cnt_par);
    }
}

fn draw_ng_stats(g: &Game, s: &mut Surf) {
    let star = patch(g, "STFST01");
    let star_w = star.map(|p| p.w).unwrap_or(0);
    let dofrags = g.wi.dofrags != 0;
    let l = 32 + star_w / 2 + if dofrags { 0 } else { 32 };
    wi_draw_lf(s, g);
    let kills = patch(g, "WIOSTK");
    let items_name = if g.wad.check("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
    let heads = [("WIOSTK", 64), (items_name, 128), ("WIOSTS", 192)];
    for (n, dx) in heads {
        if let Some(p) = patch(g, n) {
            s.draw(&p, l + dx - p.w, 50, false);
        }
    }
    if dofrags {
        if let Some(p) = patch(g, "WIFRGS") {
            s.draw(&p, l + 256 - p.w, 50, false);
        }
    }
    let pw = patch(g, "WIPCNT").map(|p| p.w).unwrap_or(0);
    let mut y = 50 + kills.map(|p| p.h).unwrap_or(0);
    for i in 0..MAXPLAYERS {
        if !g.playeringame[i] {
            continue;
        }
        let mut x = l;
        if let Some(p) = patch(g, &format!("STPB{}", i)) {
            s.draw(&p, x - p.w, y, false);
            if i == g.wi.me {
                if let Some(st) = star {
                    s.draw(&st, x - p.w, y, false);
                }
            }
        }
        x += 64;
        wi_percent(s, g, x - pw, y + 10, g.wi.cnt_kills[i]);
        x += 64;
        wi_percent(s, g, x - pw, y + 10, g.wi.cnt_items[i]);
        x += 64;
        wi_percent(s, g, x - pw, y + 10, g.wi.cnt_secret[i]);
        x += 64;
        if dofrags {
            wi_num(s, g, x, y + 10, g.wi.cnt_frags[i], -1);
        }
        y += 33;
    }
}

fn draw_dm_stats(g: &Game, s: &mut Surf) {
    wi_draw_lf(s, g);
    if let Some(p) = patch(g, "WIMSTT") {
        s.draw(&p, 269 - p.w / 2, 45, false);
    }
    s.draw_name(g, "WIKILRS", 10, 100);
    s.draw_name(g, "WIVCTMS", 5, 50);
    let mut x = 82;
    let mut y = 68;
    for i in 0..MAXPLAYERS {
        if g.playeringame[i] {
            if let Some(p) = patch(g, &format!("STPB{}", i)) {
                s.draw(&p, x - p.w / 2, 35, false);
                s.draw(&p, 42 - p.w / 2, y, false);
                if i == g.wi.me {
                    s.draw_name(g, "STFDEAD0", x - p.w / 2, 35);
                    s.draw_name(g, "STFST01", 42 - p.w / 2, y);
                }
            }
        }
        x += 40;
        y += 33;
    }
    let w = patch(g, "WINUM0").map(|p| p.w).unwrap_or(0);
    let mut y = 78;
    for i in 0..MAXPLAYERS {
        let mut x = 82;
        if g.playeringame[i] {
            for j in 0..MAXPLAYERS {
                if g.playeringame[j] {
                    wi_num(s, g, x + w, y, g.wi.dm_frags[i][j], 2);
                }
                x += 40;
            }
            wi_num(s, g, 269 + w, y, g.wi.dm_totals[i], 2);
        }
        y += 33;
    }
}

// ------------------------------------------------------------------ finale (§6)

/// Finds the sprite lump of a state's picture for angle 0 (or all angles): (lump data, mirrored).
fn sprite_lump<'a>(g: &'a Game, sprite: i32, frame: i32) -> Option<(&'a [u8], bool)> {
    let name = crate::game::data::SPRITE_NAMES.get(sprite as usize)?.as_bytes();
    let fl = b'A' + (frame & 0x7fff) as u8;
    for l in g.wad.lumps.iter().rev() {
        let n = &l.name;
        if n[..4] != name[..4] {
            continue;
        }
        if n[4] == fl && (n[5] == b'0' || n[5] == b'1') {
            return Some((&l.data[..], false));
        }
        if n[6] == fl && (n[7] == b'0' || n[7] == b'1') {
            return Some((&l.data[..], true));
        }
    }
    None
}

fn draw_finale(g: &Game, s: &mut Surf) {
    match g.fin.stage {
        FinaleStage::Text => {
            // background flat
            if let Some(flat) = g.wad.get(&g.fin.flat) {
                if flat.len() >= 4096 {
                    for y in 0..200 {
                        for x in 0..320 {
                            s.put(x, y, flat[((y & 63) * 64 + (x & 63)) as usize]);
                        }
                    }
                }
            } else {
                s.fill(0);
            }
            let mut count = (g.fin.count - 10) / 3;
            if count < 0 {
                count = 0;
            }
            let (mut cx, mut cy) = (10, 10);
            for &c in g.fin.text.as_bytes() {
                if count == 0 {
                    break;
                }
                count -= 1;
                if c == b'\n' {
                    cx = 10;
                    cy += 11;
                    continue;
                }
                let Some(p) = font_char(g, c) else {
                    cx += 4;
                    continue;
                };
                if cx + p.w > 320 {
                    break;
                }
                s.draw(&p, cx, cy, false);
                cx += p.w;
            }
        }
        FinaleStage::ArtScreen => match g.gameepisode {
            1 => {
                let n = if g.gamemode == GameMode::Retail || g.gameversion >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" };
                s.draw_name(g, n, 0, 0);
            }
            2 => s.draw_name(g, "VICTORY2", 0, 0),
            3 => draw_bunny(g, s),
            4 => s.draw_name(g, "ENDPIC", 0, 0),
            _ => {}
        },
        FinaleStage::Cast => {
            let bg = g.texts.map.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
            s.draw_name(g, &bg, 0, 0);
            let name = g.text(CAST[g.fin.castnum].1);
            write_text(s, g, &name, 160 - string_width(g, &name) / 2, 180);
            let st = &g.states[g.fin.caststate];
            if let Some((data, flip)) = sprite_lump(g, st.sprite, st.frame) {
                if let Some(p) = Patch::parse(data) {
                    s.draw(&p, 160, 170, flip);
                }
            }
        }
    }
}

fn draw_bunny(g: &Game, s: &mut Surf) {
    let p1 = patch(g, "PFUB2");
    let p2 = patch(g, "PFUB1");
    let scrolled = (320 - (g.fin.count - 230) / 2).clamp(0, 320);
    for x in 0..320 {
        let (p, col) = if x + scrolled < 320 { (p1, x + scrolled) } else { (p2, x + scrolled - 320) };
        if let Some(p) = p {
            if col < p.w {
                p.column(col, |r, v| s.put(x, r, v));
            }
        }
    }
    if g.fin.count < 1130 {
        return;
    }
    if g.fin.count < 1180 {
        s.draw_name(g, "END0", 108, 68);
        return;
    }
    let stage = ((g.fin.count - 1180) / 5).min(6);
    s.draw_name(g, &format!("END{}", stage), 108, 68);
}

// ------------------------------------------------------------------ melt (§7)

pub struct Melt {
    old: Vec<u8>,
    new: Vec<u8>,
    y: [i32; 160],
}

impl Melt {
    pub fn start(old: &Frame, new: &Frame, g: &mut Game) -> Melt {
        let mut y = [0i32; 160];
        y[0] = -(g.rng.m_random() % 16);
        for i in 1..160 {
            let r = (g.rng.m_random() % 3) - 1;
            y[i] = y[i - 1] + r;
            if y[i] > 0 {
                y[i] = 0;
            } else if y[i] == -16 {
                y[i] = -15;
            }
        }
        for _ in 0..160 {
            g.rng.m_random();
        }
        Melt { old: old.pixels.clone(), new: new.pixels.clone(), y }
    }

    /// Makes `tics` steps (at least one). Returns true when the melt is over.
    pub fn step(&mut self, tics: i32) -> bool {
        let mut done = true;
        for _ in 0..tics.max(1) {
            for v in self.y.iter_mut() {
                if *v < 0 {
                    *v += 1;
                    done = false;
                } else if *v < 200 {
                    let dy = if *v < 16 { *v + 1 } else { 8 };
                    *v = (*v + dy).min(200);
                    done = false;
                }
            }
        }
        done
    }

    pub fn draw(&self, f: &mut Frame) {
        let w = SCREENWIDTH;
        let h = SCREENHEIGHT;
        for (i, &v) in self.y.iter().enumerate() {
            let v2 = (v.max(0) * 2) as usize;
            let x0 = i * 4;
            for row in 0..h {
                let o = row * w + x0;
                let src: &[u8] = if row < v2 { &self.new[o..o + 4] } else { &self.old[(row - v2) * w + x0..(row - v2) * w + x0 + 4] };
                f.pixels[o..o + 4].copy_from_slice(src);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::flow::Args;
    use crate::game::{Event, Game};

    fn game(wad: &str) -> Game {
        let path = format!("{}/spec/iwads/{}", std::env::var("HOME").unwrap(), wad);
        Game::new(&Args::new(vec!["-iwad".into(), path]).unwrap()).unwrap()
    }

    fn shot(g: &Game, name: &str) {
        let mut f = Frame::new();
        draw_ui(g, &mut f);
        let rgb = crate::render::to_rgb(&g.wad, &f, palette_index(g), 0);
        let png = crate::render::png::encode_rgb(SCREENWIDTH, SCREENHEIGHT, &rgb);
        std::fs::create_dir_all("out").unwrap();
        std::fs::write(format!("out/{}.png", name), png).unwrap();
    }

    fn tics(g: &mut Game, n: i32, cmd: TicCmd) {
        for _ in 0..n {
            g.run_tic(cmd);
        }
    }

    #[test]
    fn ui_doom2() {
        let mut g = game("freedoom2.wad");
        tics(&mut g, 2, TicCmd::default());
        shot(&g, "d2_title");
        g.responder(Event::KeyDown(1));
        shot(&g, "d2_menu_main");
        g.responder(Event::KeyDown(28)); // new game -> skill
        shot(&g, "d2_menu_skill");
        g.responder(Event::KeyDown(28)); // hurt me plenty
        tics(&mut g, 40, TicCmd::default());
        g.players[0].message = Some("Picked up a stimpack.".into());
        g.players[0].damagecount = 10;
        g.players[0].cards[0] = true;
        g.players[0].cards[5] = true;
        tics(&mut g, 2, TicCmd::default());
        shot(&g, "d2_level");
        g.responder(Event::KeyDown(15)); // tab
        tics(&mut g, 2, TicCmd::default());
        shot(&g, "d2_automap");
        g.am.cheating = 2;
        g.responder(Event::KeyDown(34)); // grid
        tics(&mut g, 2, TicCmd::default());
        shot(&g, "d2_automap_cheat");
        g.responder(Event::KeyDown(15));
        g.responder(Event::KeyDown(1));
        g.responder(Event::KeyDown(80));
        g.responder(Event::KeyDown(28)); // options
        shot(&g, "d2_menu_options");
        g.responder(Event::KeyDown(1));
        g.responder(Event::KeyDown(60)); // F2 save
        shot(&g, "d2_menu_save");
        g.responder(Event::KeyDown(28));
        g.responder(Event::KeyDown(30));
        g.responder(Event::KeyDown(31));
        shot(&g, "d2_menu_save_typing");
        g.responder(Event::KeyDown(1));
        g.responder(Event::KeyDown(1));
        g.responder(Event::KeyDown(68)); // F10 quit
        shot(&g, "d2_menu_quit");
        g.responder(Event::KeyDown(49)); // n
        // cheats
        for k in [23, 32, 32, 16, 32] {
            g.responder(Event::KeyDown(k)); // iddqd
        }
        tics(&mut g, 2, TicCmd::default());
        shot(&g, "d2_god");
        // intermission
        g.exit_level();
        tics(&mut g, 5, TicCmd::default());
        shot(&g, "d2_inter_start");
        tics(&mut g, 300, TicCmd::default());
        shot(&g, "d2_inter_counted");
        let fire = TicCmd { buttons: BT_ATTACK, ..Default::default() };
        tics(&mut g, 1, fire);
        tics(&mut g, 1, TicCmd::default());
        tics(&mut g, 1, fire);
        tics(&mut g, 3, TicCmd::default());
        shot(&g, "d2_inter_entering");
        tics(&mut g, 20, TicCmd::default());
        assert_eq!(g.gamestate, GameState::Level);
        assert_eq!(g.gamemap, 2);
        // finale text
        g.gamemap = 6;
        g.f_start_finale();
        tics(&mut g, 400, TicCmd::default());
        shot(&g, "d2_finale_text");
        g.gamemap = 30;
        tics(&mut g, 1, TicCmd { buttons: 1, ..Default::default() });
        tics(&mut g, 30, TicCmd::default());
        shot(&g, "d2_cast");
    }

    #[test]
    fn ui_doom1() {
        let mut g = game("freedoom1.wad");
        tics(&mut g, 2, TicCmd::default());
        g.responder(Event::KeyDown(1));
        g.responder(Event::KeyDown(28));
        shot(&g, "d1_menu_episode");
        g.responder(Event::KeyDown(1));
        g.responder(Event::KeyDown(59));
        shot(&g, "d1_help");
        g.responder(Event::KeyDown(1));
        g.defered_init_new(2, 1, 3);
        tics(&mut g, 40, TicCmd::default());
        shot(&g, "d1_level");
        g.exit_level();
        tics(&mut g, 300, TicCmd::default());
        shot(&g, "d1_inter_stats");
        let fire = TicCmd { buttons: BT_ATTACK, ..Default::default() };
        tics(&mut g, 1, fire);
        tics(&mut g, 1, TicCmd::default());
        tics(&mut g, 1, fire);
        tics(&mut g, 3, TicCmd::default());
        shot(&g, "d1_inter_map");
        g.gameepisode = 3;
        g.f_start_finale();
        tics(&mut g, 3000, TicCmd::default());
        shot(&g, "d1_bunny");
        // melt
        let mut a = Frame::new();
        draw_ui(&g, &mut a);
        let b = Frame::new();
        let mut m = Melt::start(&a, &b, &mut g);
        m.step(20);
        let mut f = Frame::new();
        m.draw(&mut f);
        let rgb = crate::render::to_rgb(&g.wad, &f, 0, 0);
        std::fs::write("out/d1_melt.png", crate::render::png::encode_rgb(SCREENWIDTH, SCREENHEIGHT, &rgb)).unwrap();
    }
}
