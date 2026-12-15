//! D_Display: composes the 3D view, its border, the status bar and the HUD message line
//! (d_main.c, v_video.c, st_stuff.c, st_lib.c, hu_lib.c) in a persistent frame buffer.
//! Like the original, most parts are only redrawn when they change.
use crate::defs::*;
use crate::game::Game;
use crate::render::{Renderer, SCREENHEIGHT, SCREENWIDTH};
use crate::res::Res;
use crate::wad::*;

const ST_Y: i32 = 168;
const FONTSTART: u8 = b'!';
const FONTEND: u8 = b'_';

/// V_DrawPatch
fn draw_patch(dest: &mut [u8], p: &[u8], x: i32, y: i32) {
    let x = x - i16at(p, 4);
    let y = y - i16at(p, 6);
    for col in 0..i16at(p, 0) {
        let mut o = i32at(p, 8 + col as usize * 4) as usize;
        while p[o] != 0xff {
            let (top, len) = (p[o] as i32, p[o + 1] as usize);
            for i in 0..len {
                let (dx, dy) = (x + col, y + top + i as i32);
                if (0..SCREENWIDTH as i32).contains(&dx) && (0..SCREENHEIGHT as i32).contains(&dy) {
                    dest[dy as usize * SCREENWIDTH + dx as usize] = p[o + 3 + i];
                }
            }
            o += len + 4;
        }
    }
}

/// Gamma table for usegamma 0, which is not quite the identity.
fn gamma0(c: u8) -> u8 {
    if c < 127 { c + 1 } else { c.max(128) }
}

struct StatusPatches {
    tallnum: Vec<usize>,
    shortnum: Vec<usize>,
    greynum: Vec<usize>,
    minus: usize,
    percent: usize,
    keys: Vec<usize>,
    faces: Vec<usize>,
    bar: usize,
    armsbg: usize,
    facebacks: Vec<usize>,
}

impl StatusPatches {
    fn load(w: &Wad) -> StatusPatches {
        let seq = |p: &str, r: std::ops::Range<i32>| r.map(|i| w.num(&format!("{p}{i}"))).collect::<Vec<_>>();
        let mut faces = Vec::new();
        for i in 0..5 {
            faces.extend((0..3).map(|j| w.num(&format!("STFST{i}{j}"))));
            for n in ["TR", "TL", "OUCH", "EVL", "KILL"] {
                let suffix = if n.len() == 2 { "0" } else { "" };
                faces.push(w.num(&format!("STF{n}{i}{suffix}")));
            }
        }
        faces.push(w.num("STFGOD0"));
        faces.push(w.num("STFDEAD0"));
        StatusPatches {
            tallnum: seq("STTNUM", 0..10),
            shortnum: seq("STYSNUM", 0..10),
            greynum: seq("STGNUM", 0..10),
            minus: w.num("STTMINUS"),
            percent: w.num("STTPRCNT"),
            keys: seq("STKEYS", 0..6),
            faces,
            bar: w.num("STBAR"),
            armsbg: w.num("STARMS"),
            facebacks: seq("STFB", 0..4),
        }
    }
}

pub struct Display {
    r: Renderer,
    pat: StatusPatches,
    font: Vec<usize>,
    pause: usize,
    /// Border background (screens[1]).
    background: Vec<u8>,
    /// Pristine status bar background; only the bottom 32 rows are used.
    backing: Vec<u8>,
    playpal: Vec<u8>,
    pal: usize,
    pal_out: Vec<u8>,
    oldgamestate: Option<GameState>,
    wipegamestate: GameState,
    viewactive: bool,
    borderdrawcount: i32,
    /// Last drawn icon of the 6 arms, the face and the 3 key boxes; -1 for none.
    icons: [i32; 10],
}

impl Display {
    pub fn new(res: &Res, screenblocks: i32, detail: i32) -> Display {
        let w = &res.wad;
        let mut d = Display {
            r: Renderer::new(res, screenblocks, detail),
            pat: StatusPatches::load(w),
            font: (FONTSTART..=FONTEND).map(|c| w.num(&format!("STCFN{c:03}"))).collect(),
            pause: w.num("M_PAUSE"),
            background: vec![0; SCREENWIDTH * SCREENHEIGHT],
            backing: vec![0; SCREENWIDTH * SCREENHEIGHT],
            playpal: w.get("PLAYPAL").to_vec(),
            pal: usize::MAX,
            pal_out: Vec::new(),
            oldgamestate: None,
            wipegamestate: GameState::DemoScreen,
            viewactive: false,
            borderdrawcount: 3,
            icons: [-1; 10],
        };
        d.set_palette(0);
        d
    }

    /// The current frame as palette indices.
    pub fn frame(&self) -> &[u8] {
        &self.r.screen
    }

    /// The palette in effect, as the VGA shows it.
    pub fn palette(&self) -> &[u8] {
        &self.pal_out
    }

    pub fn rgb(&self) -> Vec<u8> {
        self.r.screen.iter().flat_map(|&c| &self.pal_out[c as usize * 3..c as usize * 3 + 3]).copied().collect()
    }

    fn set_palette(&mut self, n: usize) {
        if n != self.pal {
            self.pal = n;
            self.pal_out = self.playpal[n * 768..(n + 1) * 768].iter().map(|&c| gamma0(c) & 0xfc).collect();
        }
    }

    /// D_Display, called after each tic.
    pub fn display(&mut self, g: &mut Game) {
        let in_level = g.gamestate == GameState::Level;
        // A screen melt only matters for the random numbers it consumes: the last frame
        // shown before the next tic is the final image.
        let wipe = g.hu.wipe_pending || g.gamestate != self.wipegamestate;
        if wipe {
            g.hu.wipe_pending = false;
            self.wipegamestate = g.gamestate;
        }
        if in_level {
            self.hu_erase(g);
            self.st_drawer(g, wipe);
            self.r.render_player_view(g);
            self.hu_drawer(g);
            if self.oldgamestate != Some(GameState::Level) {
                self.viewactive = false;
                self.fill_back_screen(g);
            }
            // see if the border needs to be updated to the screen
            if self.r.scaledviewwidth != 320 {
                if !self.viewactive {
                    self.borderdrawcount = 3;
                }
                if self.borderdrawcount > 0 {
                    self.draw_view_border();
                    self.borderdrawcount -= 1;
                }
            }
            self.viewactive = true;
            if g.paused {
                let x = self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2;
                draw_patch(&mut self.r.screen, g.res.wad.lump(self.pause), x, self.r.viewwindowy + 4);
            }
        }
        self.oldgamestate = Some(g.gamestate);
        if wipe {
            for _ in 0..SCREENWIDTH {
                g.mrandom(); // wipe_initMelt
            }
        }
    }

    // ---- view border (r_draw.c) ----

    /// R_FillBackScreen
    fn fill_back_screen(&mut self, g: &Game) {
        let r = &self.r;
        if r.scaledviewwidth == 320 {
            return;
        }
        let w = &g.res.wad;
        let flat = w.get(if g.res.commercial { "GRNROCK" } else { "FLOOR7_2" });
        for y in 0..ST_Y as usize {
            for x in 0..SCREENWIDTH {
                self.background[y * SCREENWIDTH + x] = flat[((y & 63) << 6) + (x & 63)];
            }
        }
        let (vx, vy, vw, vh) = (r.viewwindowx, r.viewwindowy, r.scaledviewwidth, r.viewheight);
        let b = &mut self.background;
        for x in (0..vw).step_by(8) {
            draw_patch(b, w.get("BRDR_T"), vx + x, vy - 8);
        }
        for x in (0..vw).step_by(8) {
            draw_patch(b, w.get("BRDR_B"), vx + x, vy + vh);
        }
        for y in (0..vh).step_by(8) {
            draw_patch(b, w.get("BRDR_L"), vx - 8, vy + y);
        }
        for y in (0..vh).step_by(8) {
            draw_patch(b, w.get("BRDR_R"), vx + vw, vy + y);
        }
        draw_patch(b, w.get("BRDR_TL"), vx - 8, vy - 8);
        draw_patch(b, w.get("BRDR_TR"), vx + vw, vy - 8);
        draw_patch(b, w.get("BRDR_BL"), vx - 8, vy + vh);
        draw_patch(b, w.get("BRDR_BR"), vx + vw, vy + vh);
    }

    /// Restores the part of rows y0..y1 that lies outside of the view from the background.
    fn erase_rows(&mut self, y0: i32, y1: i32) {
        let r = &mut self.r;
        for y in y0..y1 {
            let o = y as usize * SCREENWIDTH;
            let side = if y < r.viewwindowy || y >= r.viewwindowy + r.viewheight {
                SCREENWIDTH / 2
            } else {
                r.viewwindowx as usize
            };
            for s in [o..o + side, o + SCREENWIDTH - side..o + SCREENWIDTH] {
                r.screen[s.clone()].copy_from_slice(&self.background[s]);
            }
        }
    }

    fn draw_view_border(&mut self) {
        self.erase_rows(0, ST_Y);
    }

    // ---- message line (hu_lib.c) ----

    fn hu_erase(&mut self, g: &mut Game) {
        let lh = i16at(g.res.wad.lump(self.font[0]), 2) + 1;
        let h = &mut g.hu;
        if h.laston && !h.message_on {
            h.line.needsupdate = 4;
        }
        h.laston = h.message_on;
        if h.chat_laston {
            h.chat_needsupdate = 4;
        }
        h.chat_laston = false;
        for (y, needsupdate) in [(0, &mut h.line.needsupdate), (lh, &mut h.chat_needsupdate)] {
            if *needsupdate > 0 {
                if self.r.viewwindowx != 0 {
                    self.erase_rows(y, y + lh);
                }
                *needsupdate -= 1;
            }
        }
    }

    fn hu_drawer(&mut self, g: &Game) {
        if !g.hu.message_on {
            return;
        }
        let mut x = 0;
        for &c in &g.hu.line.text {
            let c = c.to_ascii_uppercase();
            if c != b' ' && (FONTSTART..=FONTEND).contains(&c) {
                let p = g.res.wad.lump(self.font[(c - FONTSTART) as usize]);
                let w = i16at(p, 0);
                if x + w > SCREENWIDTH as i32 {
                    break;
                }
                draw_patch(&mut self.r.screen, p, x, 0);
                x += w;
            } else {
                x += 4;
                if x >= SCREENWIDTH as i32 {
                    break;
                }
            }
        }
    }

    // ---- status bar (st_stuff.c, st_lib.c) ----

    /// ST_doPaletteStuff
    fn palette_stuff(&mut self, p: &Player) {
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            // slowly fade the berzerk out
            cnt = cnt.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let n = if cnt != 0 {
            1 + ((cnt + 7) >> 3).min(7)
        } else if p.bonuscount != 0 {
            9 + ((p.bonuscount + 7) >> 3).min(3)
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        self.set_palette(n as usize);
    }

    fn copy_backing(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
            let o = yy as usize * SCREENWIDTH;
            let s = o + x.max(0) as usize..o + (x + w).min(SCREENWIDTH as i32) as usize;
            self.r.screen[s.clone()].copy_from_slice(&self.backing[s]);
        }
    }

    /// STlib_drawNum; `x` is the right edge.
    fn draw_num(&mut self, w: &Wad, tall: bool, mut x: i32, y: i32, mut digits: i32, num: i32) {
        let font = if tall { &self.pat.tallnum } else { &self.pat.shortnum };
        let font: [usize; 10] = font[..].try_into().unwrap();
        let zero = w.lump(font[0]);
        let (fw, fh) = (i16at(zero, 0), i16at(zero, 2));
        let neg = num < 0;
        let mut num = match digits {
            2 => num.max(-9),
            3 => num.max(-99),
            _ => num,
        }
        .abs();
        self.copy_backing(x - digits * fw, y, digits * fw, fh);
        if num == 0 {
            draw_patch(&mut self.r.screen, zero, x - fw, y);
        }
        while num != 0 && digits > 0 {
            x -= fw;
            digits -= 1;
            draw_patch(&mut self.r.screen, w.lump(font[(num % 10) as usize]), x, y);
            num /= 10;
        }
        if neg {
            draw_patch(&mut self.r.screen, w.lump(self.pat.minus), x - 8, y);
        }
    }

    /// STlib_updateMultIcon; `patches[inum]` is the icon to show, -1 leaves everything as it is.
    fn mult_icon(&mut self, w: &Wad, slot: usize, x: i32, y: i32, inum: i32, patches: &[usize], refresh: bool) {
        let old = self.icons[slot];
        if inum == -1 || (old == inum && !refresh) {
            return;
        }
        if old != -1 {
            let p = w.lump(patches[old as usize]);
            self.copy_backing(x - i16at(p, 4), y - i16at(p, 6), i16at(p, 0), i16at(p, 2));
        }
        draw_patch(&mut self.r.screen, w.lump(patches[inum as usize]), x, y);
        self.icons[slot] = inum;
    }

    /// ST_Drawer
    fn st_drawer(&mut self, g: &mut Game, refresh: bool) {
        let started = std::mem::take(&mut g.st.firsttime);
        let refresh = refresh || started;
        if started {
            self.icons = [-1; 10]; // ST_createWidgets
        }
        let g = &*g;
        let w = &g.res.wad;
        let p = &g.players[g.consoleplayer];
        self.palette_stuff(p);
        if self.r.viewheight == SCREENHEIGHT as i32 {
            return; // full screen view: no status bar
        }
        if refresh {
            // ST_refreshBackground
            draw_patch(&mut self.backing, w.lump(self.pat.bar), 0, ST_Y);
            if g.netgame {
                draw_patch(&mut self.backing, w.lump(self.pat.facebacks[g.consoleplayer]), 143, ST_Y);
            }
            self.copy_backing(0, ST_Y, 320, 32);
        }
        // ready weapon ammo, nothing for weapons without ammo
        let ammo = WEAPONINFO[p.readyweapon as usize].ammo;
        if ammo != AM_NOAMMO {
            self.draw_num(w, true, 44, 171, 3, p.ammo[ammo as usize]);
        }
        for (i, y) in [173, 179, 191, 185].into_iter().enumerate() {
            self.draw_num(w, false, 288, y, 3, p.ammo[i]);
            self.draw_num(w, false, 314, y, 3, p.maxammo[i]);
        }
        for (x, n) in [(90, p.health), (221, p.armorpoints)] {
            if refresh {
                draw_patch(&mut self.r.screen, w.lump(self.pat.percent), x, 171);
            }
            self.draw_num(w, true, x, 171, 3, n);
        }
        if g.deathmatch == 0 {
            if refresh {
                draw_patch(&mut self.r.screen, w.lump(self.pat.armsbg), 104, ST_Y);
            }
            for i in 0..6usize {
                let icons = [self.pat.greynum[i + 2], self.pat.shortnum[i + 2]];
                let (x, y) = (111 + 12 * (i as i32 % 3), 172 + 10 * (i as i32 / 3));
                self.mult_icon(w, i, x, y, p.weaponowned[i + 1] as i32, &icons, refresh);
            }
        }
        let faces = std::mem::take(&mut self.pat.faces);
        self.mult_icon(w, 6, 143, ST_Y, g.st.faceindex, &faces, refresh);
        self.pat.faces = faces;
        let keys = std::mem::take(&mut self.pat.keys);
        for i in 0..3usize {
            let key = if p.cards[i + 3] {
                i as i32 + 3
            } else if p.cards[i] {
                i as i32
            } else {
                -1
            };
            self.mult_icon(w, 7 + i, 239, 171 + 10 * i as i32, key, &keys, refresh);
        }
        self.pat.keys = keys;
        if g.deathmatch != 0 {
            let frags: i32 = (0..4).map(|i| if i == g.consoleplayer { -p.frags[i] } else { p.frags[i] }).sum();
            self.draw_num(w, true, 138, 171, 2, frags);
        }
    }
}
