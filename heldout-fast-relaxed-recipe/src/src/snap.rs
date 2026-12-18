// Snapshot of what one picture shows, taken after a tic (so pictures can be drawn apart from the game).
use crate::defs::*;
use crate::game::Game;
use crate::render::*;
use crate::ui::*;
use std::sync::Arc;

pub struct SnapCache {
    serial: u32,
    level: Option<Arc<Level>>,
    last_kind: Kind,
    tex_tr: Option<Arc<Vec<i32>>>,
    flat_tr: Option<Arc<Vec<i32>>>,
    sectors: Arc<Chunked<RSector>>,
    sides: Arc<Chunked<RSide>>,
    sides_serial: u32,
    tr_serial: u32,
}

impl SnapCache {
    pub fn new() -> SnapCache {
        SnapCache { serial: u32::MAX, level: None, last_kind: Kind::Page, tex_tr: None, flat_tr: None, sectors: Arc::new(Chunked::default()), sides: Arc::new(Chunked::default()), sides_serial: u32::MAX, tr_serial: u32::MAX }
    }
}

impl Game {
    fn build_level(&self) -> Level {
        let segs = self
            .segs
            .iter()
            .map(|s| RSeg {
                v1: self.vertexes[s.v1],
                v2: self.vertexes[s.v2],
                offset: s.offset,
                angle: s.angle,
                sidedef: s.sidedef,
                linedef: s.linedef,
                frontsector: s.frontsector,
                backsector: s.backsector,
            })
            .collect();
        let mut side_scroll = vec![u32::MAX; self.sides.len()];
        let mut scroll_sides = Vec::new();
        for l in &self.lines {
            if l.special == 48 && l.sidenum[0] >= 0 && side_scroll[l.sidenum[0] as usize] == u32::MAX {
                side_scroll[l.sidenum[0] as usize] = scroll_sides.len() as u32;
                scroll_sides.push(l.sidenum[0] as u32);
            }
        }
        Level {
            side_scroll,
            scroll_sides,
            segs,
            subsectors: self.subsectors.clone(),
            nodes: self.nodes.clone(),
            line_flags: self.lines.iter().map(|l| l.flags).collect(),
            numlines: self.lines.len(),
        }
    }

    pub fn frame3d(&mut self, out: &mut Frame3D, c: &mut SnapCache) {
        let p1 = crate::prof::Scope::new(15);
        out.things.clear();
        out.sector_things.clear();
        let n = self.numsectors;
        for s in self.sectors.iter().take(n) {
            out.sector_things.push(out.things.len() as u32);
            let mut m = s.thinglist;
            while m != NONE {
                let mo = &self.mobjs[m as usize];
                out.things.push(RThing { x: mo.x, y: mo.y, z: mo.z, angle: mo.angle, sprite: mo.sprite, frame: mo.frame, flags: mo.flags, id: m });
                m = mo.snext;
            }
        }
        out.sector_things.push(out.things.len() as u32);
        drop(p1);
        let p2 = crate::prof::Scope::new(16);
        let new_level = c.sides.len != self.sides.len() || c.sides_serial != self.level_serial;
        let secs = &self.sectors;
        c.sectors = Chunked::update(&c.sectors, n, |i| {
            let s = &secs[i];
            RSector {
                floorheight: s.floorheight,
                ceilingheight: s.ceilingheight,
                floorpic: s.floorpic,
                ceilingpic: s.ceilingpic,
                lightlevel: s.lightlevel,
            }
        });
        drop(p2);
        let p3 = crate::prof::Scope::new(17);
        let sides = &self.sides;
        let side = |i: usize| {
            let s = &sides[i];
            RSide {
                textureoffset: s.textureoffset,
                rowoffset: s.rowoffset,
                toptexture: s.toptexture,
                bottomtexture: s.bottomtexture,
                midtexture: s.midtexture,
            }
        };
        if new_level {
            c.sides = Chunked::update(&Arc::new(Chunked::default()), sides.len(), side);
            c.sides_serial = self.level_serial;
        } else {
            c.sides = Chunked::patch(&c.sides, &self.sides_dirty, side);
        }
        self.sides_dirty.clear();
        if let Some(l) = &c.level {
            out.scroll.clear();
            out.scroll.extend(l.scroll_sides.iter().map(|&i| sides[i as usize].textureoffset));
        }
        out.sectors = c.sectors.clone();
        out.sides = c.sides.clone();
        // translations change rarely: share them while equal
        drop(p3);
        let _p4 = crate::prof::Scope::new(18);
        // only animated entries change while a level runs
        let same = |a: &Vec<i32>, b: &Vec<i32>, tex: bool| -> bool {
            a.len() == b.len()
                && self.anims.iter().all(|&(istex, _, base, num)| {
                    istex != tex || (base.max(0)..(base + num).max(0)).all(|i| a.get(i as usize) == b.get(i as usize))
                })
        };
        let new_level = c.tr_serial != self.level_serial;
        c.tr_serial = self.level_serial;
        match &c.tex_tr {
            Some(a) if !new_level && same(a, &self.texturetranslation, true) => {}
            _ => c.tex_tr = Some(Arc::new(self.texturetranslation.clone())),
        }
        match &c.flat_tr {
            Some(a) if !new_level && same(a, &self.flattranslation, false) => {}
            _ => c.flat_tr = Some(Arc::new(self.flattranslation.clone())),
        }
        out.texturetranslation = c.tex_tr.clone().unwrap();
        out.flattranslation = c.flat_tr.clone().unwrap();
        let p = &self.players[self.displayplayer];
        let mo = &self.mobjs[p.mo as usize];
        let mut v = ViewInfo {
            x: mo.x,
            y: mo.y,
            z: p.viewz,
            angle: mo.angle,
            extralight: p.extralight,
            fixedcolormap: p.fixedcolormap,
            invis: p.powers[PW_INVISIBILITY],
            player_sector_light: self.sectors[self.subsectors[mo.subsector].sector].lightlevel,
            psp: [RPsp::default(); 2],
        };
        for i in 0..2 {
            let ps = &p.psprites[i];
            v.psp[i] = if ps.state == 0 {
                RPsp { state_sprite: -1, frame: 0, sx: 0, sy: 0 }
            } else {
                let st = &self.states[ps.state];
                RPsp { state_sprite: st.sprite as i32, frame: st.frame as i32, sx: ps.sx, sy: ps.sy }
            };
        }
        out.view = v;
        out.skytexture = self.skytexture;
        out.skyflatnum = self.skyflatnum;
        out.gametic = self.gametic;
    }

    fn palette_num(&self) -> u8 {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        if cnt != 0 {
            (((cnt + 7) >> 3).min(7) + 1) as u8
        } else if p.bonuscount != 0 {
            (((p.bonuscount + 7) >> 3).min(3) + 9) as u8
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        }
    }

    fn sbar_pic(&self) -> SBarPic {
        let p = &self.players[self.consoleplayer];
        let am = self.weaponinfo[p.readyweapon as usize].ammo;
        SBarPic {
            ready_ammo: if am == AM_NOAMMO { 1994 } else { p.ammo[am as usize] },
            ammo: p.ammo,
            maxammo: p.maxammo,
            health: p.health,
            armor: p.armorpoints,
            weaponowned: p.weaponowned,
            faceindex: self.hud.faceindex,
            keyboxes: self.hud.keyboxes,
            frags: self.hud.fragscount,
            deathmatch: self.deathmatch != 0,
            netgame: self.netgame,
        }
    }

    /// The picture after this tic. Makes the display draws of a melt.
    /// With `full` false only the display state is carried on (melt draws), no snapshot is made.
    pub fn picture(&mut self, c: &mut SnapCache, setblocks: i32, reuse: Option<Frame3D>, full: bool) -> Option<Picture> {
        let _p = crate::prof::Scope::new(14);
        let kind = match self.gamestate {
            GameState::Level => Kind::Level,
            GameState::Intermission => Kind::Inter,
            GameState::Finale => Kind::Finale,
            GameState::DemoScreen => Kind::Page,
        };
        let melt = if kind != c.last_kind || self.wipe_requested {
            self.wipe_requested = false;
            let mut offs = [0i32; 320];
            offs[0] = -(self.m_random_melt() % 16);
            for i in 1..320 {
                let r = (self.m_random_melt() % 3) - 1;
                let mut v = offs[i - 1] + r;
                if v > 0 {
                    v = 0;
                } else if v == -16 {
                    v = -15;
                }
                offs[i] = v;
            }
            let mut o = Box::new([0i32; 160]);
            o.copy_from_slice(&offs[..160]);
            Some(o)
        } else {
            None
        };
        c.last_kind = kind;
        if !full {
            return None;
        }
        let palette = if kind == Kind::Level { self.palette_num() } else { 0 };
        let scene = match kind {
            Kind::Level => {
                if c.serial != self.level_serial || c.level.is_none() {
                    c.level = Some(Arc::new(self.build_level()));
                    c.serial = self.level_serial;
                }
                let mut f3d = reuse.unwrap_or_default();
                if self.gametic != 0 {
                    self.frame3d(&mut f3d, c);
                }
                Scene::Level(Box::new(LevelPic {
                    level: c.level.clone().unwrap(),
                    f3d,
                    sbar: if setblocks < 11 { Some(self.sbar_pic()) } else { None },
                    message: if self.hud.message_on { Some(self.hud.message_text.clone()) } else { None },
                }))
            }
            Kind::Inter => Scene::Inter(Box::new(InterPic {
                inter: self.inter.clone(),
                wminfo: self.wminfo.clone(),
                commercial: self.commercial,
                deathmatch: self.deathmatch != 0,
                netgame: self.netgame,
                playeringame: self.playeringame,
            })),
            Kind::Finale => {
                let f = &self.finale;
                let cs = &self.states[f.cast.state.min(self.states.len() - 1)];
                Scene::Finale(Box::new(FinalePic {
                    stage: f.stage,
                    count: f.count,
                    text: f.text.clone(),
                    flat: f.flat.clone(),
                    episode: self.gameepisode,
                    retail: self.gamemode == GameMode::Retail,
                    cast_name: if f.stage == 2 {
                        self.texts.key(crate::finale::CAST_ORDER[f.cast.num % 17].0).to_string()
                    } else {
                        String::new()
                    },
                    cast_sprite: cs.sprite as i32,
                    cast_frame: cs.frame as i32,
                    castback: self
                        .bg_names
                        .iter()
                        .find(|(n, _)| n == "BGCASTCALL")
                        .map(|(_, v)| v.clone())
                        .unwrap_or("BOSSBACK".to_string()),
                }))
            }
            Kind::Page => Scene::Page(None),
        };
        Some(Picture { gametic: self.gametic, kind, palette, paused: self.paused, melt, scene })
    }
}
