// The game: state, level loading (chapter 03), game flow (chapter 01).
use crate::assets::{rd16, rd32, Assets};
use crate::defs::*;
use crate::fixed::*;
use crate::info::*;
use crate::tables::*;
use crate::wad::Wad;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Version {
    V19,
    Ultimate,
}

#[derive(Clone, Copy, Default)]
pub struct Intercept {
    pub frac: Fixed,
    pub isaline: bool,
    pub idx: u32,
}

#[derive(Clone)]
pub struct Game {
    pub wad: &'static Wad,
    pub assets: &'static Assets,
    pub gamemode: GameMode,
    pub version: Version,
    pub commercial: bool,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: crate::texts::Texts,

    // level geometry
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub sector_lines: Vec<usize>,
    pub rejectmatrix: Vec<u8>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<MobjId>,

    // objects and movers
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub ceilings: Vec<Ceiling>,
    pub doors: Vec<Door>,
    pub floors: Vec<Floor>,
    pub plats: Vec<Plat>,
    pub lights: Vec<Light>,
    pub activeceilings: [i32; 30],
    pub activeplats: [i32; 30],
    pub buttonlist: [SwitchButton; 16],

    // players
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playerstarts: [MapThing; 4],
    pub playerstart_set: [bool; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [MobjId; 32],
    pub bodyqueslot: i32,
    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize,
    pub iquetail: usize,

    pub rng_game: u8,
    pub rng_face: u8,
    pub rng_melt: u8,
    pub rng_inter: u8,
    pub rng_sound: u8,

    // game flow
    pub gametic: i32,
    pub leveltime: i32,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub prev_skill: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub solonet: bool,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub paused: bool,
    pub usergame: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub timingdemo: bool,
    pub singledemo: bool,
    pub nodrawers: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub viewactive: bool,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub turbodetected: [bool; 4],
    pub levelstarttic: i32,
    pub timelimit: i32,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub maxammo: [i32; 4],
    pub initial_health: i32,
    pub initial_bullets: i32,
    pub infighting: bool,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub leveltime_start: i32,
    pub demo_data: Vec<u8>,
    pub demo_pos: usize,
    pub demo_rec: Vec<u8>,
    pub demo_rec_name: String,
    pub demo_maxsize: usize,
    pub demo_ended: bool,
    pub frags_shown_last: bool,
    pub nextmap_unchanged: i32,

    // results that outlive a rule (chapter 05 §0.2)
    pub tmthing: MobjId,
    pub tmflags: u32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: i32,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: MobjId,
    pub shootthing: MobjId,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub la_damage: i32,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub bulletslope: Fixed,
    pub onground: bool,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_change_sector: bool,
    pub validcount: i32,
    pub intercepts: Vec<Intercept>,
    pub trace_x: Fixed,
    pub trace_y: Fixed,
    pub trace_dx: Fixed,
    pub trace_dy: Fixed,
    pub usething: MobjId,
    pub bombsource: MobjId,
    pub bombspot: MobjId,
    pub bombdamage: i32,
    pub slidemo: MobjId,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: i32,
    pub secondslideline: i32,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub corpsehit: MobjId,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub sight_zstart: Fixed,
    pub sight_topslope: Fixed,
    pub sight_bottomslope: Fixed,
    pub strace: (Fixed, Fixed, Fixed, Fixed),
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub soundtarget_cur: MobjId,

    // specials
    pub linespeciallist: Vec<usize>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub anims: Vec<(bool, i32, i32, i32)>, // istexture, picnum, basepic, numpics
    pub switchlist: Vec<i32>,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // sound and messages produced by the game, consumed by the front end
    pub sound: crate::sound::SoundState,
    pub hud: crate::hud::HudState,
    pub level_serial: u32,
    /// what the position check reads of each line
    pub line_hot: Vec<LineHot>,
    /// validcount of each line
    pub line_valid: Vec<i32>,
    /// a thinker or object was removed since the last compaction
    pub thinkers_dirty: bool,
    /// sides changed since the last snapshot
    pub sides_dirty: Vec<u32>,
    pub st_must_reinit: bool,
    pub hu_must_reinit: bool,
    pub wipe_requested: bool,
    pub exit_message: Option<String>,
    pub cheat_progress: crate::cheat::CheatState,
    pub map_bounds: Option<()>,
    pub bg_names: Vec<(String, String)>,
    pub inter: crate::flow::Inter,
    pub finale: crate::flow::Finale,
    pub quit_key_down: bool,
    pub demo_starttime: i64,
    pub timed_result: Option<(i32, i64)>,
    pub automap_hides_view: bool,
    pub pagetic: i32,
    pub advancedemo: bool,
}

impl Game {
    pub fn new(wad: &'static Wad, assets: &'static Assets, gamemode: GameMode, version: Version) -> Game {
        let commercial = gamemode == GameMode::Commercial;
        let mut g = Game {
            wad,
            assets,
            gamemode,
            version,
            commercial,
            states: STATES_INIT.to_vec(),
            mobjinfo: MOBJINFO_INIT.to_vec(),
            weaponinfo: WEAPONINFO_INIT.to_vec(),
            texts: crate::texts::Texts::new(),
            vertexes: Vec::new(),
            sectors: Vec::new(),
            numsectors: 0,
            sides: Vec::new(),
            lines: Vec::new(),
            segs: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            sector_lines: Vec::new(),
            rejectmatrix: Vec::new(),
            blockmap: Vec::new(),
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: Vec::new(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            ceilings: Vec::new(),
            doors: Vec::new(),
            floors: Vec::new(),
            plats: Vec::new(),
            lights: Vec::new(),
            activeceilings: [-1; 30],
            activeplats: [-1; 30],
            buttonlist: [SwitchButton { line: 0, where_: 0, btexture: 0, btimer: 0, sector: 0, used: false }; 16],
            players: [Player::new(), Player::new(), Player::new(), Player::new()],
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            playerstarts: [MapThing::default(); 4],
            playerstart_set: [false; 4],
            deathmatchstarts: Vec::new(),
            bodyque: [NONE; 32],
            bodyqueslot: 0,
            itemrespawnque: [MapThing::default(); 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
            rng_game: 0,
            rng_face: 0,
            rng_melt: 0,
            rng_inter: 0,
            rng_sound: 0,
            gametic: 0,
            leveltime: 0,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            prev_skill: 0,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            deathmatch: 0,
            netgame: false,
            solonet: false,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            paused: false,
            usergame: false,
            demoplayback: false,
            demorecording: false,
            timingdemo: false,
            singledemo: false,
            nodrawers: false,
            menuactive: false,
            automapactive: false,
            viewactive: true,
            secretexit: false,
            wminfo: WbStart::default(),
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            turbodetected: [false; 4],
            levelstarttic: 0,
            timelimit: 0,
            level_timer: false,
            level_time_count: 0,
            maxammo: [200, 50, 300, 50],
            initial_health: 100,
            initial_bullets: 50,
            infighting: false,
            skytexture: 0,
            skyflatnum: 0,
            leveltime_start: 0,
            demo_data: Vec::new(),
            demo_pos: 0,
            demo_rec: Vec::new(),
            demo_rec_name: String::new(),
            demo_maxsize: 0x20000,
            demo_ended: false,
            frags_shown_last: false,
            nextmap_unchanged: 0,
            tmthing: NONE,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: -1,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: NONE,
            shootthing: NONE,
            shootz: 0,
            aimslope: 0,
            la_damage: 0,
            topslope: 0,
            bottomslope: 0,
            bulletslope: 0,
            onground: false,
            crushchange: false,
            nofit: false,
            in_change_sector: false,
            validcount: 1,
            intercepts: Vec::with_capacity(256),
            trace_x: 0,
            trace_y: 0,
            trace_dx: 0,
            trace_dy: 0,
            usething: NONE,
            bombsource: NONE,
            bombspot: NONE,
            bombdamage: 0,
            slidemo: NONE,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: -1,
            secondslideline: -1,
            tmxmove: 0,
            tmymove: 0,
            corpsehit: NONE,
            viletryx: 0,
            viletryy: 0,
            sight_zstart: 0,
            sight_topslope: 0,
            sight_bottomslope: 0,
            strace: (0, 0, 0, 0),
            t2x: 0,
            t2y: 0,
            soundtarget_cur: NONE,
            linespeciallist: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            anims: Vec::new(),
            switchlist: Vec::new(),
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            sound: crate::sound::SoundState::new(),
            hud: crate::hud::HudState::new(),
            level_serial: 0,
            line_hot: Vec::new(),
            line_valid: Vec::new(),
            thinkers_dirty: false,
            sides_dirty: Vec::new(),
            st_must_reinit: false,
            hu_must_reinit: false,
            wipe_requested: false,
            exit_message: None,
            cheat_progress: crate::cheat::CheatState::new(),
            map_bounds: None,
            bg_names: Vec::new(),
            inter: crate::flow::Inter::new(),
            finale: crate::flow::Finale {
                stage: 0,
                count: 0,
                text: String::new(),
                flat: String::new(),
                cast: crate::finale::Cast::default(),
            },
            quit_key_down: false,
            demo_starttime: 0,
            timed_result: None,
            automap_hides_view: false,
            pagetic: 0,
            advancedemo: false,
        };
        let nt = assets.textures.len();
        g.texturetranslation = (0..nt as i32 + 1).collect();
        g.flattranslation = (0..assets.numflats.max(0) + 1).collect();
        g.skyflatnum = assets.flat_num(wad, b"F_SKY1");
        g.init_picanims();
        g.init_switchlist();
        g
    }

    // ---------------- random numbers (chapter 02 §9) ----------------
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.rng_game = self.rng_game.wrapping_add(1);
        RNDTABLE[self.rng_game as usize] as i32
    }
    pub fn m_random_face(&mut self) -> i32 {
        self.rng_face = self.rng_face.wrapping_add(1);
        RNDTABLE[self.rng_face as usize] as i32
    }
    pub fn m_random_melt(&mut self) -> i32 {
        self.rng_melt = self.rng_melt.wrapping_add(1);
        RNDTABLE[self.rng_melt as usize] as i32
    }
    pub fn m_random_inter(&mut self) -> i32 {
        self.rng_inter = self.rng_inter.wrapping_add(1);
        RNDTABLE[self.rng_inter as usize] as i32
    }
    pub fn m_random_sound(&mut self) -> i32 {
        self.rng_sound = self.rng_sound.wrapping_add(1);
        RNDTABLE[self.rng_sound as usize] as i32
    }
    pub fn clear_random(&mut self) {
        self.rng_game = 0;
        self.rng_face = 0;
        self.rng_melt = 0;
        self.rng_inter = 0;
        self.rng_sound = 0;
    }
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }

    // ---------------- level loading (chapter 03 §2) ----------------
    pub fn load_map(&mut self, lumpnum: usize) {
        let wad = self.wad;
        let assets = self.assets;
        // vertexes
        let d = wad.data(lumpnum + 4);
        self.vertexes = (0..d.len() / 4)
            .map(|i| Vertex { x: (rd16(d, i * 4) as i32) << 16, y: (rd16(d, i * 4 + 2) as i32) << 16 })
            .collect();
        // sectors
        let d = wad.data(lumpnum + 8);
        let ns = d.len() / 26;
        self.numsectors = ns;
        self.sectors = Vec::with_capacity(ns + 1);
        for i in 0..ns {
            let o = i * 26;
            self.sectors.push(Sector {
                floorheight: (rd16(d, o) as i32) << 16,
                ceilingheight: (rd16(d, o + 2) as i32) << 16,
                floorpic: assets.flat_num(wad, &d[o + 4..o + 12]),
                ceilingpic: assets.flat_num(wad, &d[o + 12..o + 20]),
                lightlevel: rd16(d, o + 20) as i32,
                special: rd16(d, o + 22) as i32,
                tag: rd16(d, o + 24) as i32,
                soundtraversed: 0,
                soundtarget: NONE,
                blockbox: [0; 4],
                soundorg_x: 0,
                soundorg_y: 0,
                validcount: 0,
                thinglist: NONE,
                specialdata: MoverRef::None,
                linecount: 0,
                lines_start: 0,
            });
        }
        // the made-up sector for two-sided pieces without a back side
        self.sectors.push(Sector {
            floorheight: 1675863,
            ceilingheight: 7341812,
            floorpic: 0,
            ceilingpic: 0,
            lightlevel: 0,
            special: 0,
            tag: 0,
            soundtraversed: 0,
            soundtarget: NONE,
            blockbox: [0; 4],
            soundorg_x: 0,
            soundorg_y: 0,
            validcount: 0,
            thinglist: NONE,
            specialdata: MoverRef::None,
            linecount: 0,
            lines_start: 0,
        });
        // sides
        let d = wad.data(lumpnum + 3);
        self.sides = (0..d.len() / 30)
            .map(|i| {
                let o = i * 30;
                Side {
                    textureoffset: (rd16(d, o) as i32) << 16,
                    rowoffset: (rd16(d, o + 2) as i32) << 16,
                    toptexture: assets.texture_num(&d[o + 4..o + 12]),
                    bottomtexture: assets.texture_num(&d[o + 12..o + 20]),
                    midtexture: assets.texture_num(&d[o + 20..o + 28]),
                    sector: rd16(d, o + 28) as u16 as usize,
                }
            })
            .collect();
        // lines
        let d = wad.data(lumpnum + 2);
        let nl = d.len() / 14;
        self.lines = Vec::with_capacity(nl);
        for i in 0..nl {
            let o = i * 14;
            let v1 = rd16(d, o) as u16 as usize;
            let v2 = rd16(d, o + 2) as u16 as usize;
            let p1 = self.vertexes[v1];
            let p2 = self.vertexes[v2];
            let dx = p2.x.wrapping_sub(p1.x);
            let dy = p2.y.wrapping_sub(p1.y);
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let s0 = rd16(d, o + 10) as i32;
            let s1 = rd16(d, o + 12) as i32;
            if s0 == -1 {
                crate::fatal("line without a front side");
            }
            let frontsector = self.sides[s0 as usize].sector;
            let backsector = if s1 != -1 { Some(self.sides[s1 as usize].sector) } else { None };
            self.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd16(d, o + 4) as i32,
                special: rd16(d, o + 6) as i32,
                tag: rd16(d, o + 8) as i32,
                sidenum: [s0, s1],
                bbox: [p1.y.max(p2.y), p1.y.min(p2.y), p1.x.min(p2.x), p1.x.max(p2.x)],
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        self.line_hot = self
            .lines
            .iter()
            .map(|l| {
                let v1 = self.vertexes[l.v1];
                LineHot { bbox: l.bbox, v1x: v1.x, v1y: v1.y, dx: l.dx, dy: l.dy, slope: l.slopetype as u8 }
            })
            .collect();
        self.line_valid = vec![0; self.lines.len()];
        // segs
        let d = wad.data(lumpnum + 5);
        self.segs = Vec::with_capacity(d.len() / 12);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = rd16(d, o + 6) as u16 as usize;
            let side = rd16(d, o + 8) as i32;
            let ldef = &self.lines[linedef];
            let sn = ldef.sidenum[(side & 1) as usize];
            if sn < 0 {
                crate::fatal("seg on a side that doesn't exist");
            }
            let frontsector = self.sides[sn as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[((side ^ 1) & 1) as usize];
                if other < 0 { Some(self.numsectors) } else { Some(self.sides[other as usize].sector) }
            } else {
                None
            };
            self.segs.push(Seg {
                v1: rd16(d, o) as u16 as usize,
                v2: rd16(d, o + 2) as u16 as usize,
                angle: ((rd16(d, o + 4) as i32) << 16) as u32,
                linedef,
                sidedef: sn as usize,
                offset: (rd16(d, o + 10) as i32) << 16,
                frontsector,
                backsector,
            });
        }
        // subsectors
        let d = wad.data(lumpnum + 6);
        self.subsectors = (0..d.len() / 4)
            .map(|i| {
                let numlines = rd16(d, i * 4) as u16 as usize;
                let firstline = rd16(d, i * 4 + 2) as u16 as usize;
                Subsector { sector: 0, numlines, firstline }
            })
            .collect();
        for ss in self.subsectors.iter_mut() {
            ss.sector = self.segs[ss.firstline].frontsector;
        }
        // nodes
        let d = wad.data(lumpnum + 7);
        self.nodes = (0..d.len() / 28)
            .map(|i| {
                let o = i * 28;
                let mut bbox = [[0; 4]; 2];
                for j in 0..2 {
                    for k in 0..4 {
                        bbox[j][k] = (rd16(d, o + 8 + j * 8 + k * 2) as i32) << 16;
                    }
                }
                Node {
                    x: (rd16(d, o) as i32) << 16,
                    y: (rd16(d, o + 2) as i32) << 16,
                    dx: (rd16(d, o + 4) as i32) << 16,
                    dy: (rd16(d, o + 6) as i32) << 16,
                    bbox,
                    children: [rd16(d, o + 24) as u16, rd16(d, o + 26) as u16],
                }
            })
            .collect();
        // blockmap
        let d = wad.data(lumpnum + 10);
        self.blockmap = (0..d.len() / 2).map(|i| rd16(d, i * 2)).collect();
        if self.blockmap.len() < 4 {
            crate::fatal("blockmap too short");
        }
        self.bmaporgx = (self.blockmap[0] as i32) << 16;
        self.bmaporgy = (self.blockmap[1] as i32) << 16;
        self.bmapwidth = self.blockmap[2] as i32;
        self.bmapheight = self.blockmap[3] as i32;
        let ncells = (self.bmapwidth.max(0) * self.bmapheight.max(0)) as usize;
        self.blocklinks = vec![NONE; ncells];
        // group lines
        self.group_lines();
        // reject
        let d = wad.data(lumpnum + 9);
        let need = (ns * ns + 7) / 8;
        let mut rej = d.to_vec();
        if rej.len() < need {
            let total = self.sector_lines.len() as u32;
            let mut pad = Vec::new();
            pad.extend_from_slice(&(4 * total + 24).to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&50u32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
            let mut k = 0;
            while rej.len() < need {
                rej.push(if k < 16 { pad[k] } else { 0 });
                k += 1;
            }
        }
        self.rejectmatrix = rej;
    }

    fn group_lines(&mut self) {
        let ns = self.numsectors;
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); ns];
        for (i, l) in self.lines.iter().enumerate() {
            lists[l.frontsector].push(i);
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    lists[b].push(i);
                }
            }
        }
        // lines in line order within each sector already
        self.sector_lines.clear();
        for s in 0..ns {
            let start = self.sector_lines.len();
            self.sector_lines.extend_from_slice(&lists[s]);
            let sec = &mut self.sectors[s];
            sec.lines_start = start;
            sec.linecount = lists[s].len();
            // bounding box with the "only otherwise" mistake
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &lists[s] {
                let l = &self.lines[li];
                for v in [l.v1, l.v2] {
                    let p = self.vertexes[v];
                    if p.x < bbox[BOXLEFT] {
                        bbox[BOXLEFT] = p.x;
                    } else if p.x > bbox[BOXRIGHT] {
                        bbox[BOXRIGHT] = p.x;
                    }
                    if p.y < bbox[BOXBOTTOM] {
                        bbox[BOXBOTTOM] = p.y;
                    } else if p.y > bbox[BOXTOP] {
                        bbox[BOXTOP] = p.y;
                    }
                }
            }
            if lists[s].is_empty() {
                self.sectors[s].soundorg_x = 0;
                self.sectors[s].soundorg_y = 0;
            } else {
                self.sectors[s].soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                self.sectors[s].soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mut b = (bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b >= self.bmapheight {
                b = self.bmapheight - 1;
            }
            self.sectors[s].blockbox[BOXTOP] = b;
            let mut b = (bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b < 0 {
                b = 0;
            }
            self.sectors[s].blockbox[BOXBOTTOM] = b;
            let mut b = (bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b >= self.bmapwidth {
                b = self.bmapwidth - 1;
            }
            self.sectors[s].blockbox[BOXRIGHT] = b;
            let mut b = (bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b < 0 {
                b = 0;
            }
            self.sectors[s].blockbox[BOXLEFT] = b;
        }
    }

    /// The line of a sector's list by position, reading on into the following lists.
    #[inline]
    pub fn sector_line(&self, sec: usize, i: usize) -> usize {
        self.sector_lines[self.sectors[sec].lines_start + i]
    }

    #[inline]
    pub fn line_v1(&self, l: usize) -> Vertex {
        self.vertexes[self.lines[l].v1]
    }

    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.commercial {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", episode, map)
        }
    }

    /// Level start (chapter 03 §3, chapter 01 §4.2).
    pub fn setup_level(&mut self) {
        self.level_serial = self.level_serial.wrapping_add(1);
        // totals
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in 0..MAXPLAYERS {
            self.players[p].killcount = 0;
            self.players[p].secretcount = 0;
            self.players[p].itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.stop_all_sounds();
        // remove everything
        self.mobjs.clear();
        self.thinkers.clear();
        self.ceilings.clear();
        self.doors.clear();
        self.floors.clear();
        self.plats.clear();
        self.lights.clear();
        let name = self.map_lump_name(self.gameepisode, self.gamemap);
        let lumpnum = match self.wad.check(&name) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.leveltime = 0;
        self.load_map(lumpnum);
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        self.load_things(lumpnum);
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = NONE;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
    }

    fn load_things(&mut self, lumpnum: usize) {
        let d = self.wad.data(lumpnum + 1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            let mt = MapThing {
                x: rd16(d, o),
                y: rd16(d, o + 2),
                angle: rd16(d, o + 4),
                type_: rd16(d, o + 6),
                options: rd16(d, o + 8),
            };
            if !self.commercial {
                match mt.type_ {
                    64 | 65 | 66 | 67 | 68 | 69 | 71 | 84 | 88 | 89 => break,
                    _ => {}
                }
            }
            self.spawn_map_thing(mt);
        }
    }

    // ---------------- game flow (chapter 01) ----------------

    /// Start a game (chapter 01 §4.1).
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.resume_music();
        }
        let mut skill = skill;
        if skill > 4 {
            skill = 4;
        }
        let mut episode = episode;
        if self.version >= Version::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            if episode < 1 {
                episode = 1;
            }
            if episode > 3 {
                episode = 3;
            }
        }
        if self.gamemode == GameMode::Shareware && episode > 1 {
            episode = 1;
        }
        let mut map = map;
        if map < 1 {
            map = 1;
        }
        if map > 9 && !self.commercial {
            map = 9;
        }
        self.clear_random();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        // fast monsters
        if self.fastparm || (skill == 4 && self.prev_skill != 4) {
            for i in 477..=489 {
                self.states[i].tics >>= 1;
            }
            self.mobjinfo[crate::tables::mt::BARON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.prev_skill == 4 {
            for i in 477..=489 {
                self.states[i].tics <<= 1;
            }
            self.mobjinfo[crate::tables::mt::BARON_SHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::IMP_SHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill = skill;
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        // sky
        let skyname = if self.commercial {
            if map < 12 {
                "SKY1"
            } else if map < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match episode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.assets.texture_num(skyname.as_bytes());
        self.do_load_level();
    }

    /// Chapter 01 §4.2.
    pub fn do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        self.gamestate = GameState::Level;
        self.wipe_requested = true;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.turbodetected = [false; 4];
        let t0 = std::time::Instant::now();
        self.setup_level();
        if std::env::var_os("LOADTIME").is_some() {
            eprintln!("setup_level {:?}", t0.elapsed());
        }
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        // level timer etc. are set up by spawn_specials
    }

    pub fn player_reborn(&mut self, p: usize) {
        let frags = self.players[p].frags;
        let killcount = self.players[p].killcount;
        let itemcount = self.players[p].itemcount;
        let secretcount = self.players[p].secretcount;
        let pl = &mut self.players[p];
        *pl = Player::new();
        pl.frags = frags;
        pl.killcount = killcount;
        pl.itemcount = itemcount;
        pl.secretcount = secretcount;
        pl.usedown = true;
        pl.attackdown = true;
        pl.playerstate = PlayerState::Live;
        pl.health = self.initial_health;
        pl.readyweapon = WP_PISTOL;
        pl.pendingweapon = WP_PISTOL;
        pl.weaponowned[WP_FIST as usize] = true;
        pl.weaponowned[WP_PISTOL as usize] = true;
        pl.ammo[AM_CLIP] = self.initial_bullets;
        pl.maxammo = self.maxammo;
    }

    /// Chapter 01 §5.1, chapter 04 §7.2.
    pub fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
        } else {
            let mo = self.players[p].mo;
            if mo != NONE {
                self.mobjs[mo as usize].player = -1;
            }
            if self.deathmatch != 0 {
                self.deathmatch_spawn_player(p, false);
                return;
            }
            if self.check_spot(p, self.playerstarts[p]) {
                let ms = self.playerstarts[p];
                self.spawn_player(ms, p);
                return;
            }
            for i in 0..MAXPLAYERS {
                if self.check_spot(p, self.playerstarts[i]) {
                    let mut ms = self.playerstarts[i];
                    ms.type_ = p as i16 + 1;
                    self.spawn_player(ms, p);
                    return;
                }
            }
            let ms = self.playerstarts[p];
            self.spawn_player(ms, p);
        }
    }

    /// Testing a start (chapter 04 §7.2), also the version during level loading (§7.3).
    pub fn check_spot(&mut self, playernum: usize, mthing: MapThing) -> bool {
        let x = (mthing.x as i32) << 16;
        let y = (mthing.y as i32) << 16;
        if self.players[playernum].mo == NONE {
            // first spawn of level, before corpses
            for i in 0..playernum {
                if !self.playeringame[i] {
                    continue;
                }
                let mo = self.players[i].mo;
                if mo == NONE {
                    continue;
                }
                let m = &self.mobjs[mo as usize];
                if m.x == x && m.y == y {
                    return false;
                }
            }
            return true;
        }
        let mo = self.players[playernum].mo;
        if !self.check_position(mo, x, y) {
            return false;
        }
        // flush an old corpse if needed
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[(self.bodyqueslot % 32) as usize];
            self.remove_mobj(old);
        }
        self.bodyque[(self.bodyqueslot % 32) as usize] = mo;
        self.bodyqueslot += 1;
        // spawn a teleport fog
        let ss = self.point_in_subsector(x, y);
        const FOGSHIFT: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let dir = (((mthing.angle as i32 / 45) % 8 + 8) % 8) as usize;
        let fx = x.wrapping_add(FOGSHIFT[dir].0);
        let fy = y.wrapping_add(FOGSHIFT[dir].1);
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(fx, fy, fz, crate::tables::mt::TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::TELEPT);
        }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, p: usize, loading: bool) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % selections;
            let ms = self.deathmatchstarts[i];
            if self.check_spot(p, ms) {
                let mut ms = ms;
                ms.type_ = p as i16 + 1;
                self.spawn_player(ms, p);
                return;
            }
        }
        if self.playerstart_set[p] {
            let ms = self.playerstarts[p];
            self.spawn_player(ms, p);
        } else if loading {
            crate::fatal("no player start for deathmatch fallback");
        }
    }

    /// Chapter 01 §6.
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        if self.commercial && self.wad.check("MAP31").is_none() {
            self.secretexit = false;
        } else {
            self.secretexit = true;
        }
        self.gameaction = GameAction::Completed;
    }
}

