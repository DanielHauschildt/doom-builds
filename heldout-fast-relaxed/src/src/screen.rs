// Whole pictures: border, status bar, messages, palette, output (chapter 09 §13-14, chapter 10).
use crate::frame::*;
use crate::gfx::*;
use crate::render::*;
use crate::wad::*;

pub struct UiGfx {
    pub stbar: Option<Patch>,
    pub stmbarl: Option<Patch>,
    pub stmbarr: Option<Patch>,
    pub stfb0: Option<Patch>,
    pub tallnum: Vec<Patch>,
    pub tallpercent: Patch,
    pub sttminus: Option<Patch>,
    pub shortnum: Vec<Patch>,
    pub armsbg: Patch,
    pub arms: Vec<[Patch; 2]>,
    pub faces: Vec<Patch>,
    pub keys: Vec<Patch>,
    pub font: Vec<Option<Patch>>,
    pub border_flat: u32,
    pub brdr: [Patch; 8], // t b l r tl tr bl br
    pub pause: Option<Patch>,
}

fn need(wad: &Wad, g: &Gfx, n: &str) -> Patch {
    match patch(wad, g, n) {
        Some(p) => p,
        None => fatal(&format!("W_GetNumForName: {} not found!", n)),
    }
}

impl UiGfx {
    pub fn new(wad: &Wad, g: &Gfx, commercial: bool) -> UiGfx {
        let tallnum = (0..10).map(|i| need(wad, g, &format!("STTNUM{}", i))).collect();
        let shortnum = (0..10).map(|i| need(wad, g, &format!("STYSNUM{}", i))).collect();
        let arms = (0..6).map(|i| [need(wad, g, &format!("STGNUM{}", i + 2)), need(wad, g, &format!("STYSNUM{}", i + 2))]).collect();
        let mut faces = Vec::new();
        for i in 0..5 {
            for j in 0..3 {
                faces.push(need(wad, g, &format!("STFST{}{}", i, j)));
            }
            faces.push(need(wad, g, &format!("STFTR{}0", i)));
            faces.push(need(wad, g, &format!("STFTL{}0", i)));
            faces.push(need(wad, g, &format!("STFOUCH{}", i)));
            faces.push(need(wad, g, &format!("STFEVL{}", i)));
            faces.push(need(wad, g, &format!("STFKILL{}", i)));
        }
        faces.push(need(wad, g, "STFGOD0"));
        faces.push(need(wad, g, "STFDEAD0"));
        let keys = (0..6).map(|i| need(wad, g, &format!("STKEYS{}", i))).collect();
        let font = (33..=95).map(|c| patch(wad, g, &format!("STCFN{:03}", c))).collect();
        let flatname = if commercial { "GRNROCK" } else { "FLOOR7_2" };
        let fl = wad.check(flatname).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {} not found!", flatname)));
        // arena offset of the flat
        let base = wad.file_base[wad.lumps[fl].file];
        let border_flat = base + wad.lumps[fl].offset as u32;
        let brdr = ["BRDR_T", "BRDR_B", "BRDR_L", "BRDR_R", "BRDR_TL", "BRDR_TR", "BRDR_BL", "BRDR_BR"].map(|n| need(wad, g, n));
        UiGfx {
            stbar: patch(wad, g, "STBAR"),
            stmbarl: patch(wad, g, "STMBARL"),
            stmbarr: patch(wad, g, "STMBARR"),
            stfb0: patch(wad, g, "STFB0"),
            tallnum,
            tallpercent: need(wad, g, "STTPRCNT"),
            sttminus: patch(wad, g, "STTMINUS"),
            shortnum,
            armsbg: need(wad, g, "STARMS"),
            arms,
            faces,
            keys,
            font,
            border_flat,
            brdr,
            pause: patch(wad, g, "M_PAUSE"),
        }
    }
}

pub fn draw_patch(g: &Gfx, screen: &mut [u8], x: i32, y: i32, p: &Patch) {
    let x0 = x - p.left;
    let y0 = y - p.top;
    if x0 < 0 || y0 < 0 || x0 + p.width > 320 || y0 + p.height > 200 {
        fatal(&format!("Bad V_DrawPatch x={} y={}", x, y));
    }
    let a = &g.arena;
    let base = p.off as usize;
    for c in 0..p.width {
        let co = base + 8 + 4 * c as usize;
        let mut col = base + u32::from_le_bytes([a[co], a[co + 1], a[co + 2], a[co + 3]]) as usize;
        loop {
            if col >= a.len() {
                break;
            }
            let td = a[col];
            if td == 0xff {
                break;
            }
            let len = a[col + 1] as usize;
            let mut d = ((y0 + td as i32) as usize) * SCREENWIDTH + (x0 + c) as usize;
            for k in 0..len {
                if d < screen.len() {
                    screen[d] = a[col + 3 + k];
                }
                d += SCREENWIDTH;
            }
            col += len + 4;
        }
    }
}

fn draw_num(g: &Gfx, ui: &UiGfx, screen: &mut [u8], x: i32, y: i32, digits: i32, mut num: i32, font: &[Patch]) {
    let w = font[0].width;
    let neg = num < 0;
    if neg {
        if digits == 2 && num < -9 {
            num = -9;
        } else if digits == 3 && num < -99 {
            num = -99;
        }
        num = -num;
    }
    if num == 1994 {
        return;
    }
    let mut x = x;
    if num == 0 {
        draw_patch(g, screen, x - w, y, &font[0]);
    }
    let mut n = digits;
    while num != 0 && n > 0 {
        x -= w;
        draw_patch(g, screen, x, y, &font[(num % 10) as usize]);
        num /= 10;
        n -= 1;
    }
    if neg {
        if let Some(m) = &ui.sttminus {
            draw_patch(g, screen, x - 8, y, m);
        }
    }
}

/// The status bar background (bar picture and, in net games, the face background) is the
/// same in every picture; it is drawn once and then copied.
pub type StbarCache = Option<(bool, Vec<u8>)>;

fn draw_status_bg(g: &Gfx, ui: &UiGfx, screen: &mut [u8], s: &StatusInfo) {
    if let Some(b) = &ui.stbar {
        draw_patch(g, screen, 0, 168, b);
    } else {
        if let Some(b) = &ui.stmbarl {
            draw_patch(g, screen, 0, 168, b);
        }
        if let Some(b) = &ui.stmbarr {
            draw_patch(g, screen, 104, 168, b);
        }
    }
    if s.netgame {
        if let Some(b) = &ui.stfb0 {
            draw_patch(g, screen, 143, 168, b);
        }
    }
}

pub fn draw_status_bar(g: &Gfx, ui: &UiGfx, screen: &mut [u8], s: &StatusInfo, cache: &mut StbarCache) {
    match cache {
        Some((k, rows)) if *k == s.netgame => screen[168 * 320..].copy_from_slice(rows),
        _ => {
            draw_status_bg(g, ui, screen, s);
            *cache = Some((s.netgame, screen[168 * 320..].to_vec()));
        }
    }
    draw_num(g, ui, screen, 44, 171, 3, s.ready_ammo, &ui.tallnum);
    let ys = [173, 179, 191, 185];
    for i in 0..4 {
        draw_num(g, ui, screen, 288, ys[i], 3, s.ammo[i], &ui.shortnum);
        draw_num(g, ui, screen, 314, ys[i], 3, s.maxammo[i], &ui.shortnum);
    }
    draw_patch(g, screen, 90, 171, &ui.tallpercent);
    draw_num(g, ui, screen, 90, 171, 3, s.health, &ui.tallnum);
    draw_patch(g, screen, 221, 171, &ui.tallpercent);
    draw_num(g, ui, screen, 221, 171, 3, s.armor, &ui.tallnum);
    if !s.deathmatch {
        draw_patch(g, screen, 104, 168, &ui.armsbg);
        for i in 0..6 {
            let owned = s.weaponowned[i + 1] as usize;
            draw_patch(g, screen, 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, &ui.arms[i][owned]);
        }
    }
    if s.faceindex >= 0 && (s.faceindex as usize) < ui.faces.len() {
        draw_patch(g, screen, 143, 168, &ui.faces[s.faceindex as usize]);
    }
    for i in 0..3 {
        if s.keyboxes[i] >= 0 {
            draw_patch(g, screen, 239, 171 + 10 * i as i32, &ui.keys[s.keyboxes[i] as usize]);
        }
    }
    if s.deathmatch {
        draw_num(g, ui, screen, 138, 171, 2, s.frags, &ui.tallnum);
    }
}

/// Precomputes the complete view border picture (rows 0..168); only the part outside the
/// view window is ever copied to the screen.
pub fn make_border(g: &Gfx, ui: &UiGfx, v: &View) -> Vec<u8> {
    let flat = &g.arena[ui.border_flat as usize..ui.border_flat as usize + 4096];
    let (l, t, w, h) = (v.viewwindowx, v.viewwindowy, v.scaledviewwidth, v.viewheight);
    let mut tmp = vec![0u8; 320 * 200];
    for y in 0..168i32 {
        for x in 0..320i32 {
            tmp[y as usize * 320 + x as usize] = flat[((y & 63) * 64 + (x & 63)) as usize];
        }
    }
    let mut x = l;
    while x < l + w {
        draw_patch(g, &mut tmp, x, t - 8, &ui.brdr[0]);
        draw_patch(g, &mut tmp, x, t + h, &ui.brdr[1]);
        x += 8;
    }
    let mut y = t;
    while y < t + h {
        draw_patch(g, &mut tmp, l - 8, y, &ui.brdr[2]);
        draw_patch(g, &mut tmp, l + w, y, &ui.brdr[3]);
        y += 8;
    }
    draw_patch(g, &mut tmp, l - 8, t - 8, &ui.brdr[4]);
    draw_patch(g, &mut tmp, l + w, t - 8, &ui.brdr[5]);
    draw_patch(g, &mut tmp, l - 8, t + h, &ui.brdr[6]);
    draw_patch(g, &mut tmp, l + w, t + h, &ui.brdr[7]);
    tmp.truncate(320 * 168);
    tmp
}

pub fn draw_border(border: &[u8], screen: &mut [u8], v: &View) {
    let (l, t, w, h) = (v.viewwindowx as usize, v.viewwindowy as usize, v.scaledviewwidth as usize, v.viewheight as usize);
    for y in 0..168usize {
        let r = y * 320..y * 320 + 320;
        if y >= t && y < t + h {
            screen[y * 320..y * 320 + l].copy_from_slice(&border[y * 320..y * 320 + l]);
            screen[y * 320 + l + w..y * 320 + 320].copy_from_slice(&border[y * 320 + l + w..y * 320 + 320]);
        } else {
            screen[r.clone()].copy_from_slice(&border[r]);
        }
    }
}

pub fn draw_text(g: &Gfx, ui: &UiGfx, screen: &mut [u8], x0: i32, y: i32, text: &str) {
    let mut x = x0;
    for (n, ch) in text.bytes().enumerate() {
        if n >= 80 {
            break;
        }
        let c = ch.to_ascii_uppercase();
        if c != b' ' && (33..=95).contains(&c) {
            if let Some(p) = &ui.font[(c - 33) as usize] {
                if x + p.width > 320 {
                    break;
                }
                draw_patch(g, screen, x, y, p);
                x += p.width;
                continue;
            }
        }
        x += 4;
        if x >= 320 {
            break;
        }
    }
}

/// Draws one complete level picture.
pub fn draw_level_picture(r: &mut Renderer, g: &Gfx, ui: &UiGfx, border: &[u8], f: &Frame, screen: &mut [u8]) {
    let v_setblocks = r.view.setblocks;
    if v_setblocks < 11 {
        draw_status_bar(g, ui, screen, &f.status, &mut r.stbar_cache);
    }
    r.render(f, g, screen);
    if r.view.scaledviewwidth != 320 {
        draw_border(border, screen, &r.view);
    }
    if let Some(m) = &f.message {
        draw_text(g, ui, screen, 0, 0, m);
    }
    if f.paused {
        if let Some(p) = &ui.pause {
            let v = &r.view;
            draw_patch(g, screen, v.viewwindowx + (v.scaledviewwidth - 68) / 2, v.viewwindowy + 4, p);
        }
    }
}

pub fn to_rgb(g: &Gfx, screen: &[u8], palette: usize, out: &mut [u8]) {
    let pal = &g.palettes[palette];
    let mut lut = [0u32; 256];
    for (i, e) in lut.iter_mut().enumerate() {
        *e = pal[i * 3] as u32 | (pal[i * 3 + 1] as u32) << 8 | (pal[i * 3 + 2] as u32) << 16;
    }
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512vbmi", target_feature = "avx512bw"))]
    {
        if out.len() >= screen.len() * 3 {
            unsafe { to_rgb_avx512(&lut, screen, out) };
            return;
        }
    }
    // four pixels -> twelve bytes
    for (src, dst) in screen.chunks_exact(4).zip(out.chunks_exact_mut(12)) {
        let a = lut[src[0] as usize];
        let b = lut[src[1] as usize];
        let c = lut[src[2] as usize];
        let d = lut[src[3] as usize];
        dst[0..4].copy_from_slice(&(a | b << 24).to_le_bytes());
        dst[4..8].copy_from_slice(&(b >> 8 | c << 16).to_le_bytes());
        dst[8..12].copy_from_slice(&(c >> 16 | d << 8).to_le_bytes());
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512vbmi", target_feature = "avx512bw"))]
unsafe fn to_rgb_avx512(lut: &[u32; 256], screen: &[u8], out: &mut [u8]) {
    use std::arch::x86_64::*;
    unsafe {
        // per-channel 256-byte tables as four 64-byte registers each
        let mut tab = [[0u8; 256]; 3];
        for i in 0..256 {
            for c in 0..3 {
                tab[c][i] = (lut[i] >> (8 * c)) as u8;
            }
        }
        let t = |c: usize, q: usize| _mm512_loadu_si512(tab[c][q * 64..].as_ptr() as *const _);
        let tr = [t(0, 0), t(0, 1), t(0, 2), t(0, 3)];
        let tg = [t(1, 0), t(1, 1), t(1, 2), t(1, 3)];
        let tb = [t(2, 0), t(2, 1), t(2, 2), t(2, 3)];
        // interleave patterns for the three 64-byte output blocks of 64 pixels
        let mut irg = [[0u8; 64]; 3];
        let mut ib = [[0u8; 64]; 3];
        let mut mb = [0u64; 3];
        for j in 0..3 {
            for k in 0..64 {
                let gidx = 64 * j + k;
                let (p, ch) = (gidx / 3, gidx % 3);
                irg[j][k] = (p + if ch == 1 { 64 } else { 0 }) as u8;
                ib[j][k] = p as u8;
                if ch == 2 {
                    mb[j] |= 1 << k;
                }
            }
        }
        let irg = irg.map(|v| _mm512_loadu_si512(v.as_ptr() as *const _));
        let ib = ib.map(|v| _mm512_loadu_si512(v.as_ptr() as *const _));
        let look = |t: &[__m512i; 4], idx: __m512i, hi: __mmask64| {
            let lo = _mm512_permutex2var_epi8(t[0], idx, t[1]);
            let up = _mm512_permutex2var_epi8(t[2], idx, t[3]);
            _mm512_mask_blend_epi8(hi, lo, up)
        };
        let n = screen.len() / 64;
        let sp = screen.as_ptr();
        let op = out.as_mut_ptr();
        for i in 0..n {
            let idx = _mm512_loadu_si512(sp.add(i * 64) as *const _);
            let hi = _mm512_movepi8_mask(idx);
            let r = look(&tr, idx, hi);
            let g = look(&tg, idx, hi);
            let b = look(&tb, idx, hi);
            for j in 0..3 {
                let rg = _mm512_permutex2var_epi8(r, irg[j], g);
                let bb = _mm512_permutexvar_epi8(ib[j], b);
                let o = _mm512_mask_blend_epi8(mb[j], rg, bb);
                _mm512_storeu_si512(op.add(i * 192 + j * 64) as *mut _, o);
            }
        }
        // rest (screen sizes not a multiple of 64)
        for i in n * 64..screen.len() {
            let v = lut[screen[i] as usize];
            out[i * 3..i * 3 + 3].copy_from_slice(&v.to_le_bytes()[..3]);
        }
    }
}
