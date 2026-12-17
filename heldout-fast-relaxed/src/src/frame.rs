// A snapshot of everything a picture needs (variant §1: each picture from the state at its tic alone).
use crate::fixed::*;
use crate::game::*;
use crate::level::*;
use crate::snap::*;


#[derive(Clone, Copy, Default, PartialEq)]
pub struct RSector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub things_start: u32,
    pub things_end: u32,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct RSide {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: i32,
}

#[derive(Clone, Copy, Default)]
pub struct RThing {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub flags: u32,
    pub id: u32,
    pub sector: u32,
}

#[derive(Clone, Copy, Default)]
pub struct RLine {
    pub flags: i32,
}

pub struct Geom {
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub lines: Vec<RLine>,
}

#[derive(Clone, Copy, Default)]
pub struct RPsp {
    pub on: bool,
    pub sprite: i32,
    pub frame: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Clone, Default)]
pub struct StatusInfo {
    pub health: i32,
    pub armor: i32,
    pub ready_ammo: i32, // 1994 for none
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub weaponowned: [bool; 9],
    pub keyboxes: [i32; 3],
    pub faceindex: i32,
    pub frags: i32,
    pub deathmatch: bool,
    pub netgame: bool,
}

pub struct Frame {
    pub gametic: i32,
    pub level_seq: u32,
    pub geom: &'static Geom,
    pub sectors: Vec<RSector>,
    pub sides: Vec<RSide>,
    pub things: Vec<RThing>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub viewx: Fixed,
    pub viewy: Fixed,
    pub viewz: Fixed,
    pub viewangle: Angle,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub player_light: i32,
    pub invis: i32,
    pub psp: [RPsp; 2],
    pub status: StatusInfo,
    pub palette: usize,
    pub message: Option<String>,
    pub paused: bool,
    pub commercial: bool,
    // compact forms of the tables above; the drawing thread fills the tables from them
    pub sec_snap: Snap<RSector>,
    pub side_snap: Snap<RSide>,
    pub tt_snap: Snap<i32>,
    pub ft_snap: Snap<i32>,
}

pub struct Snapper {
    pub sec: SnapSrc<RSector>,
    pub side: SnapSrc<RSide>,
    pub tt: SnapSrc<i32>,
    pub ft: SnapSrc<i32>,
    side_ver: Option<u32>,
    trans_ver: Option<u32>,
    scratch: Vec<RThing>,
}

impl Snapper {
    pub fn new() -> Snapper {
        Snapper { sec: SnapSrc::new(), side: SnapSrc::new(), tt: SnapSrc::new(), ft: SnapSrc::new(), side_ver: None, trans_ver: None, scratch: Vec::new() }
    }
}

/// Drawing-thread side: rebuilds the full tables of a frame.
pub struct Unsnapper {
    sec: SnapDst<RSector>,
    side: SnapDst<RSide>,
    tt: SnapDst<i32>,
    ft: SnapDst<i32>,
}

impl Unsnapper {
    pub fn new() -> Unsnapper {
        Unsnapper { sec: SnapDst::new(), side: SnapDst::new(), tt: SnapDst::new(), ft: SnapDst::new() }
    }

    /// Fills the frame's tables (swapping in this unsnapper's buffers); call `take_back` after drawing.
    pub fn fill(&mut self, f: &mut Frame) {
        self.sec.apply(&f.sec_snap);
        self.side.apply(&f.side_snap);
        self.tt.apply(&f.tt_snap);
        self.ft.apply(&f.ft_snap);
        // thing ranges: things are listed sector by sector
        let secs = &mut self.sec.local;
        let mut i = 0usize;
        let n = f.things.len();
        while i < n {
            let s = f.things[i].sector as usize;
            let st = i;
            while i < n && f.things[i].sector as usize == s {
                i += 1;
            }
            secs[s].things_start = st as u32;
            secs[s].things_end = i as u32;
        }
        std::mem::swap(&mut f.sectors, &mut self.sec.local);
        std::mem::swap(&mut f.sides, &mut self.side.local);
        std::mem::swap(&mut f.texturetranslation, &mut self.tt.local);
        std::mem::swap(&mut f.flattranslation, &mut self.ft.local);
    }

    pub fn take_back(&mut self, f: &mut Frame) {
        std::mem::swap(&mut f.sectors, &mut self.sec.local);
        std::mem::swap(&mut f.sides, &mut self.side.local);
        std::mem::swap(&mut f.texturetranslation, &mut self.tt.local);
        std::mem::swap(&mut f.flattranslation, &mut self.ft.local);
        // undo thing ranges so the next fill starts from base values
        for t in f.things.iter() {
            let s = &mut self.sec.local[t.sector as usize];
            s.things_start = 0;
            s.things_end = 0;
        }
    }
}

impl Game {
    /// One per level, leaked (see snap.rs).
    pub fn make_geom(&self) -> &'static Geom {
        Box::leak(Box::new(Geom {
            segs: self.lv.segs.clone(),
            subsectors: self.lv.subsectors.clone(),
            nodes: self.lv.nodes.clone(),
            lines: self.lv.lines.iter().map(|l| RLine { flags: l.flags }).collect(),
        }))
    }

    /// Builds the snapshot for one picture; `old` is a finished snapshot whose buffers are reused.
    pub fn make_frame(&self, geom: &'static Geom, level_seq: u32, sn: &mut Snapper, old: Option<Frame>) -> Frame {
        let (mut things, mut sec_snap, mut side_snap, mut tt_snap, mut ft_snap) = match old {
            Some(o) => (o.things, o.sec_snap, o.side_snap, o.tt_snap, o.ft_snap),
            None => Default::default(),
        };
        things.clear();
        sn.scratch.clear();
        sn.sec.cur.clear();
        for (si, s) in self.lv.sectors.iter().enumerate() {
            let mut t = s.thinglist;
            while t >= 0 {
                let m = &self.mobjs[t as usize];
                sn.scratch.push(RThing { x: m.x, y: m.y, z: m.z, angle: m.angle, sprite: m.sprite, frame: m.frame, flags: m.flags, id: t as u32, sector: si as u32 });
                t = m.snext;
            }
            sn.sec.cur.push(RSector {
                floorheight: s.floorheight,
                ceilingheight: s.ceilingheight,
                floorpic: s.floorpic,
                ceilingpic: s.ceilingpic,
                lightlevel: s.lightlevel,
                things_start: 0,
                things_end: 0,
            });
        }
        stream_copy(&mut things, &sn.scratch);
        sn.sec.snap(&mut sec_snap);
        let rside = |s: &Side| RSide {
            textureoffset: s.textureoffset,
            rowoffset: s.rowoffset,
            toptexture: s.toptexture,
            bottomtexture: s.bottomtexture,
            midtexture: s.midtexture,
            sector: s.sector,
        };
        // sides change only through switches (sides_version) and scrolling lines (special 48)
        let rebase = sn.side_ver != Some(self.sides_version);
        if rebase {
            sn.side.cur.clear();
            sn.side.cur.extend(self.lv.sides.iter().map(rside));
            sn.side_ver = Some(self.sides_version);
        }
        let scroll = self.linespeciallist.iter().filter_map(|&li| {
            let l = &self.lv.lines[li as usize];
            (l.special == 48).then(|| (l.sidenum[0] as u32, rside(&self.lv.sides[l.sidenum[0] as usize])))
        });
        sn.side.snap_known(&mut side_snap, rebase, scroll);
        // animated textures and flats: whole new tables when they change (every few tics)
        let rebase = sn.trans_ver != Some(self.trans_version);
        if rebase {
            sn.tt.cur.clear();
            sn.tt.cur.extend_from_slice(&self.texturetranslation);
            sn.ft.cur.clear();
            sn.ft.cur.extend_from_slice(&self.flattranslation);
            sn.trans_ver = Some(self.trans_version);
        }
        sn.tt.snap_known(&mut tt_snap, rebase, std::iter::empty());
        sn.ft.snap_known(&mut ft_snap, rebase, std::iter::empty());
        let p = &self.players[self.displayplayer];
        let mo = &self.mobjs[p.mo as usize];
        let mut psp = [RPsp::default(); 2];
        for i in 0..2 {
            let ps = &p.psprites[i];
            if ps.state >= 0 {
                let st = &self.states[ps.state as usize];
                psp[i] = RPsp { on: true, sprite: st.sprite as i32, frame: st.frame as i32, sx: ps.sx, sy: ps.sy };
            }
        }
        // status bar of the local player
        let cp = &self.players[self.consoleplayer];
        let ammo_t = self.weaponinfo[cp.readyweapon as usize].ammo;
        let ready_ammo = if ammo_t >= 0 && (ammo_t as usize) < NUMAMMO { cp.ammo[ammo_t as usize] } else { 1994 };
        let mut keyboxes = [-1i32; 3];
        for i in 0..3 {
            if cp.cards[i] {
                keyboxes[i] = i as i32;
            }
            if cp.cards[i + 3] {
                keyboxes[i] = i as i32 + 3;
            }
        }
        let mut frags = 0;
        for i in 0..MAXPLAYERS {
            if i != self.consoleplayer {
                frags += cp.frags[i];
            } else {
                frags -= cp.frags[i];
            }
        }
        let status = StatusInfo {
            health: cp.health,
            armor: cp.armorpoints,
            ready_ammo,
            ammo: cp.ammo,
            maxammo: cp.maxammo,
            weaponowned: cp.weaponowned,
            keyboxes: self.st.keyboxes,
            faceindex: self.st.faceindex,
            frags,
            deathmatch: self.deathmatch != 0,
            netgame: self.netgame,
        };
        let _ = keyboxes;
        // palette (chapter 10 §1.5)
        let mut cnt = cp.damagecount;
        if cp.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (cp.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let palette = if cnt != 0 {
            (((cnt + 7) >> 3).min(7) + 1) as usize
        } else if cp.bonuscount != 0 {
            (((cp.bonuscount + 7) >> 3).min(3) + 9) as usize
        } else if cp.powers[PW_IRONFEET] > 4 * 32 || cp.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        Frame {
            gametic: self.gametic,
            level_seq,
            geom,
            sectors: Vec::new(),
            sides: Vec::new(),
            things,
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            sec_snap,
            side_snap,
            tt_snap,
            ft_snap,
            skytexture: self.skytexture,
            skyflatnum: self.skyflatnum,
            viewx: mo.x,
            viewy: mo.y,
            viewz: p.viewz,
            viewangle: mo.angle,
            extralight: p.extralight,
            fixedcolormap: p.fixedcolormap,
            player_light: self.lv.sectors[mo.sector as usize].lightlevel,
            invis: p.powers[PW_INVISIBILITY],
            psp,
            status,
            palette,
            message: if self.hu.message_on { self.hu.message.clone() } else { None },
            paused: self.paused,
            commercial: self.gamemode == GameMode::Commercial,
        }
    }
}

/// Copies with non-temporal stores: the destination was last read by a drawing thread on
/// another core, and normal stores would first have to fetch those cache lines.
pub fn stream_copy<T: Copy>(dst: &mut Vec<T>, src: &[T]) {
    dst.clear();
    dst.reserve(src.len());
    let bytes = std::mem::size_of_val(src);
    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f"))]
    unsafe {
        use std::arch::x86_64::*;
        let d = dst.as_mut_ptr() as *mut u8;
        let s = src.as_ptr() as *const u8;
        let mis = (d as usize).wrapping_neg() & 63;
        let head = mis.min(bytes);
        std::ptr::copy_nonoverlapping(s, d, head);
        let mut o = head;
        while o + 64 <= bytes {
            let v = _mm512_loadu_si512(s.add(o) as *const _);
            _mm512_stream_si512(d.add(o) as *mut _, v);
            o += 64;
        }
        std::ptr::copy_nonoverlapping(s.add(o), d.add(o), bytes - o);
        _mm_sfence();
        dst.set_len(src.len());
        return;
    }
    #[allow(unreachable_code)]
    dst.extend_from_slice(src);
}
