//! The game state as one structure.
#![allow(dead_code)]
use crate::defs::*;
use crate::fixed::*;
use crate::info::*;
use crate::wad::Wad;

#[derive(Clone, Debug, Default)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub patches: Vec<(i32, i32, i32)>,
    pub collump: Vec<i32>,
    pub colofs: Vec<u16>,
    pub composite: Vec<u8>,
    pub composite_ext: std::rc::Rc<Vec<u8>>,
}

#[derive(Clone, Debug, Default)]
pub struct SpriteFrame { pub rotate: bool, pub lump: [i32; 8], pub flip: [bool; 8] }
#[derive(Clone, Debug, Default)]
pub struct SpriteDef { pub frames: Vec<SpriteFrame> }

pub struct Options {
    pub nomonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub devparm: bool,
    pub nodraw: bool,
    pub timedemo: bool,
    pub singledemo: bool,
    pub netgame: bool,
    pub deathmatch: i32,
    pub timelimit: i32,
    pub turbo: i32,
    pub ticdup: i32,
    pub solonet: bool,
    pub nocheats: bool,
    pub shorttics: bool,
}

pub struct Game {
    pub wad: Wad,
    pub mode: GameMode,
    pub mission: GameMission,
    pub version: GameVersion,
    pub opts: Options,
    pub iwad_name: String,
    pub wad_file_count: usize,
    pub players_spawned_this_level: [bool; 4],

    // patched tables
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: Vec<String>,
    pub bgflats: std::collections::HashMap<String, String>,
    pub cheat_codes: Vec<(String, Vec<u8>)>,
    pub cheatprog: crate::cheat::CheatProgress,
    pub initial_health: i32,
    pub initial_bullets: i32,
    pub infighting: bool,

    // resources
    pub textures: Vec<Texture>,
    pub texture_map: std::collections::HashMap<[u8; 8], usize>,
    pub texturetranslation: Vec<i32>,
    pub firstflat: i32,
    pub numflats: i32,
    pub flattranslation: Vec<i32>,
    pub firstspritelump: i32,
    pub numspritelumps: i32,
    pub sprites: Vec<SpriteDef>,
    pub spritewidth: Vec<Fixed>,
    pub spriteoffset: Vec<Fixed>,
    pub spritetopoffset: Vec<Fixed>,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub switchlist: Vec<i32>,
    pub numswitches: usize,
    pub anims: Vec<(bool, i32, i32, i32)>, // istexture, picnum, basepic, numpics

    // level
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub dummy_sector: Sector,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<usize>,
    pub rejectmatrix: Vec<u8>,
    pub validcount: i32,

    // objects and thinkers
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<Mover>,
    pub mover_thinker: Vec<usize>,
    pub mover_stasis: Vec<bool>,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttonlist: [Button; 16],
    pub linespeciallist: Vec<usize>,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub itemrespawnque: Vec<(MapThing, i32)>,
    pub bodyque: Vec<usize>,
    pub bodyqueslot: usize,
    pub deathmatchstarts: Vec<MapThing>,
    pub playerstarts: [MapThing; 4],
    pub playerstart_set: [bool; 4],
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // global results of map rules (05 §0.2)
    pub tmthing: usize,
    pub tmflags: i32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: Option<usize>,
    pub crushchange: bool,
    pub nofit: bool,
    pub onground: bool,
    pub bestslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub slidemo: usize,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub intercepts: Vec<Intercept>,
    pub trace: DivLine,
    pub earlyout: bool,
    pub shootthing: usize,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub usething: usize,
    pub bombsource: Option<usize>,
    pub bombspot: usize,
    pub bombdamage: i32,
    pub corpsehit: usize,
    pub vileobj: usize,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub soundtarget: Option<usize>,
    pub bulletslope: Fixed,
    pub sightzstart: Fixed,
    pub strace: DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub sightcounts: [i32; 2],

    // game flow
    pub rng: Rng,
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub respawnmonsters: bool,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub menuactive: bool,
    pub leveltime: i32,
    pub gametic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: WbStart,
    pub secretexit: bool,
    pub wipegamestate_force: bool,
    pub turbodetected: [bool; 4],
    pub sendpause: bool,
    pub sendsave: bool,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_slot: i32,
    pub prev_skill: i32,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub netdemo: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub defdemoname: String,
    pub demo_maxsize: usize,
    pub demo_starttic: i64,
    pub carry_turn: i16,
    pub consistancy: [[i16; 128]; 4],
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub frags_max: i32,
    pub quit: bool,
    pub savedir: String,

    pub local_cmd: TicCmd,
    pub input: crate::input::InputState,
    pub sound: crate::sound::SoundState,
    pub r: crate::render::RState,
    pub ui: crate::ui::UiState,
    pub platform: crate::app::Platform,
}

pub fn fatal(msg: &str) -> ! {
    crate::fatal(msg)
}

impl Game {
    pub fn txt(&self, i: usize) -> String { self.texts[i].clone() }
    pub fn sector_of(&self, mo: usize) -> usize { self.subsectors[self.mobjs[mo].subsector].sector }
    pub fn is_doom2(&self) -> bool { self.mode == GameMode::Commercial }

    pub fn new_mobj_id(&mut self, m: Mobj) -> usize {
        self.mobjs.push(m);
        self.mobjs.len() - 1
    }

    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    pub fn add_mover(&mut self, m: Mover) -> usize {
        let idx = self.movers.len();
        self.movers.push(m);
        let t = self.add_thinker(Thinker::Mover(idx));
        self.mover_thinker.push(t);
        self.mover_stasis.push(false);
        idx
    }

    pub fn remove_mover(&mut self, idx: usize) {
        let t = self.mover_thinker[idx];
        if t != NIL { self.thinkers[t] = Thinker::Removed; }
        self.mover_thinker[idx] = NIL;
    }

    pub fn mover_alive(&self, idx: usize) -> bool { self.mover_thinker[idx] != NIL }

    /// Compacts the thinker list between tics (keeps order).
    pub fn compact_thinkers(&mut self) {
        if self.thinkers.iter().filter(|t| **t == Thinker::Removed).count() < 256 { return; }
        let mut out = Vec::with_capacity(self.thinkers.len());
        for t in self.thinkers.iter() {
            match *t {
                Thinker::Removed => {}
                Thinker::Mover(m) => { self.mover_thinker[m] = out.len(); out.push(*t); }
                Thinker::Mobj(_) => out.push(*t),
            }
        }
        self.thinkers = out;
    }

    pub fn p_random(&mut self) -> i32 { self.rng.p_random() }
    pub fn p_subrandom(&mut self) -> i32 { self.rng.p_subrandom() }
}

impl Game {
    pub fn new() -> Game {
        let mut cheat_codes = Vec::new();
        for (n, c) in crate::dehacked::CHEAT_NAMES.iter() { cheat_codes.push((n.to_string(), c.as_bytes().to_vec())); }
        Game {
            wad: Wad::new(),
            mode: GameMode::Registered,
            mission: GameMission::Doom,
            version: GameVersion::V1_9,
            opts: Options {
                nomonsters: false, respawnparm: false, fastparm: false, devparm: false, nodraw: false, timedemo: false, singledemo: false,
                netgame: false, deathmatch: 0, timelimit: 0, turbo: 100, ticdup: 1, solonet: false, nocheats: false, shorttics: false,
            },
            iwad_name: String::new(),
            wad_file_count: 1,
            players_spawned_this_level: [false; 4],
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weaponinfo: WEAPONINFO.to_vec(),
            texts: TEXTS.iter().map(|t| t.1.to_string()).collect(),
            bgflats: Default::default(),
            cheat_codes,
            cheatprog: Default::default(),
            initial_health: 100,
            initial_bullets: 50,
            infighting: false,
            textures: Vec::new(),
            texture_map: Default::default(),
            texturetranslation: Vec::new(),
            firstflat: 0,
            numflats: 0,
            flattranslation: Vec::new(),
            firstspritelump: 0,
            numspritelumps: 0,
            sprites: Vec::new(),
            spritewidth: Vec::new(),
            spriteoffset: Vec::new(),
            spritetopoffset: Vec::new(),
            skyflatnum: 0,
            skytexture: 0,
            switchlist: Vec::new(),
            numswitches: 0,
            anims: Vec::new(),
            vertexes: Vec::new(),
            sectors: Vec::new(),
            dummy_sector: Sector::default(),
            sides: Vec::new(),
            lines: Vec::new(),
            segs: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            linebuffer: Vec::new(),
            blockmap: Vec::new(),
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: Vec::new(),
            rejectmatrix: Vec::new(),
            validcount: 1,
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            movers: Vec::new(),
            mover_thinker: Vec::new(),
            mover_stasis: Vec::new(),
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttonlist: [Button::default(); 16],
            linespeciallist: Vec::new(),
            levelTimer: false,
            levelTimeCount: 0,
            itemrespawnque: Vec::new(),
            bodyque: vec![NIL; 32],
            bodyqueslot: 0,
            deathmatchstarts: Vec::new(),
            playerstarts: [MapThing::default(); 4],
            playerstart_set: [false; 4],
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            tmthing: 0,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: None,
            crushchange: false,
            nofit: false,
            onground: false,
            bestslidefrac: 0,
            bestslideline: None,
            slidemo: 0,
            tmxmove: 0,
            tmymove: 0,
            intercepts: Vec::new(),
            trace: DivLine::default(),
            earlyout: false,
            shootthing: 0,
            shootz: 0,
            la_damage: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            usething: 0,
            bombsource: None,
            bombspot: 0,
            bombdamage: 0,
            corpsehit: 0,
            vileobj: 0,
            viletryx: 0,
            viletryy: 0,
            soundtarget: None,
            bulletslope: 0,
            sightzstart: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            sightcounts: [0; 2],
            rng: Rng { prndindex: 0, rndindex: 0 },
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            gameskill: 0,
            gameepisode: 1,
            gamemap: 1,
            d_skill: 0,
            d_episode: 0,
            d_map: 0,
            respawnmonsters: false,
            paused: false,
            usergame: false,
            viewactive: false,
            automapactive: false,
            menuactive: false,
            leveltime: 0,
            gametic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo: WbStart::default(),
            secretexit: false,
            wipegamestate_force: false,
            turbodetected: [false; 4],
            sendpause: false,
            sendsave: false,
            savegameslot: 0,
            savedescription: String::new(),
            loadgame_slot: 0,
            prev_skill: 0,
            demoplayback: false,
            demorecording: false,
            netdemo: false,
            demobuffer: Vec::new(),
            demo_p: 0,
            demoname: String::new(),
            defdemoname: String::new(),
            demo_maxsize: 0x20000,
            demo_starttic: 0,
            carry_turn: 0,
            consistancy: [[0; 128]; 4],
            advancedemo: false,
            demosequence: 0,
            pagetic: 0,
            pagename: String::new(),
            frags_max: 0,
            quit: false,
            savedir: ".".into(),
            local_cmd: TicCmd::default(),
            input: Default::default(),
            sound: Default::default(),
            r: Default::default(),
            ui: Default::default(),
            platform: Default::default(),
        }
    }
}
