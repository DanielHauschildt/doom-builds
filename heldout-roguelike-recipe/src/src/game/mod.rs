//! The game: everything that decides the game state, plus the state machines of the user interface.
//! Nothing here depends on SDL; the drawing reads this state, the platform feeds events in.

pub mod automap;
pub mod enemy;
pub mod finale;
pub mod flow;
pub mod hud;
pub mod input;
pub mod inter;
pub mod map;
pub mod menu;
pub mod mobj;
pub mod pspr;
pub mod sound;
pub mod spec;
pub mod types;
pub mod variant;
pub mod wi;

use crate::defs::Defs;
use crate::fixed::*;
use crate::level::*;
use crate::wad::Wad;
use std::rc::Rc;
use types::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    Doom,
    Doom2,
    Tnt,
    Plutonia,
    Chex,
    Hacx,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
    Summary,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction {
    Nothing,
    LoadLevel,
    NewGame,
    LoadGame,
    SaveGame,
    PlayDemo,
    Completed,
    Victory,
    WorldDone,
    Screenshot,
    /// Roguelike: end of the run (complete or not)
    EndRun(bool),
    /// Roguelike: the next run from the summary
    NextRun,
}

/// Playback / recording of a recording.
pub struct Demo {
    pub data: Vec<u8>,
    pub pos: usize,
}

pub struct Game {
    // data
    pub wad: Wad,
    pub gfx: Rc<Graphics>,
    pub defs: Defs,
    pub level: Level,
    pub edition: Edition,
    pub mission: Mission,
    pub version: i32,
    pub has_map01: bool,

    // objects
    pub mobjs: Vec<types::Mobj>,
    pub thinkers: Vec<Thinker>,
    pub pickups: Vec<inter::Pickup>,

    // players
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playerstarts: [Option<MapThing>; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: Vec<MobjId>,
    pub bodyqueslot: usize,
    pub initial_health: i32,
    pub initial_bullets: i32,

    // game settings
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub wminfo_next: i32,
    pub leveltime: i32,
    pub gametic: i32,
    pub prndindex: usize,
    pub rndindex: usize,
    pub netgame: bool,
    pub deathmatch: i32,
    pub respawnparm: bool,
    pub respawnmonsters: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub timelimit: i32,
    pub level_timer: Option<i32>,
    pub paused: bool,
    pub usergame: bool,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub secretexit: bool,
    pub prev_skill_for_fast: i32,
    pub turbo_scale: i32,
    pub ticdup: i32,
    pub nodraw: bool,
    pub devparm: bool,
    pub solo_net: bool,
    pub skytexture: i32,
    pub wipe_requested: bool,
    /// sounds asked for by the drawing (bunny scroll)
    pub pending_draw_sounds: std::cell::Cell<i32>,

    // totals
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,

    // collision globals (chapter 05)
    pub tmthing: MobjId,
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
    pub validcount: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_change_sector: bool,
    pub onground: bool,

    pub slidemo: MobjId,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: usize,
    pub secondslideline: Option<usize>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub intercepts: Vec<map::Intercept>,
    pub trace: map::DivLine,
    pub earlyout: bool,

    pub linetarget: MobjId,
    pub attackrange: Fixed,
    pub shootthing: MobjId,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub bulletslope: Fixed,
    pub usething: MobjId,

    pub bombspot: MobjId,
    pub bombsource: MobjId,
    pub bombdamage: i32,

    pub strace: map::DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub sightzstart: Fixed,
    pub stopslope: Fixed,
    pub sbottomslope: Fixed,

    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub corpsehit: MobjId,
    pub soundtarget: MobjId,

    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize,
    pub iquetail: usize,

    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // specials (chapter 08)
    pub activeceilings: [Option<usize>; spec::MAXCEILINGS],
    pub activeplats: [Option<usize>; spec::MAXPLATS],
    pub buttons: [Option<SwitchButton>; spec::MAXBUTTONS],
    pub switchlist: Vec<i32>,
    pub anims: Vec<spec::Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub scrollers: Vec<usize>,

    // recordings
    pub demoplayback: bool,
    pub demorecording: bool,
    pub demo: Option<Demo>,
    pub demoname: String,
    pub record_name: String,
    pub record_max: usize,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub netdemo: bool,
    pub demo_ended: bool,
    pub quit_requested: Option<String>,
    pub turn_carry: i16,
    pub consistancy: [[i16; 128]; 4],

    // title loop
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,

    // variant (roguelike)
    pub variant: bool,
    pub run: variant::Run,

    // user interface state
    pub input: input::InputState,
    pub sound: sound::SoundState,
    pub st: hud::StatusBar,
    pub hu: hud::Hud,
    pub am: automap::Automap,
    pub automapactive: bool,
    pub menu: menu::Menu,
    pub wi: wi::Inter,
    pub fin: finale::Finale,
    pub viewactive: bool,
    pub screenblocks: i32,
    pub detail_low: bool,
    pub usegamma: i32,
    pub show_messages: bool,
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
}

impl Game {
    pub fn commercial(&self) -> bool {
        self.edition == Edition::Commercial
    }

    /// One text, possibly replaced by a patch.
    pub fn text(&self, key: &str) -> String {
        self.defs.text(key).to_string()
    }

    pub fn new(wad: Wad, defs: Defs, edition: Edition, mission: Mission, version: i32) -> Game {
        let gfx = Rc::new(Graphics::load(&wad));
        let numtex = gfx.textures.len();
        let numflats = gfx.numflats;
        let has_map01 = wad.check_num("MAP01").is_some();
        let zero_mt = MapThing { x: 0, y: 0, angle: 0, type_: 0, options: 0 };
        let mut g = Game {
            wad,
            gfx,
            defs,
            level: Level::empty(),
            edition,
            mission,
            version,
            has_map01,
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            pickups: inter::pickup_table(),
            players: [Player::new(), Player::new(), Player::new(), Player::new()],
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            playerstarts: [None; 4],
            deathmatchstarts: Vec::new(),
            bodyque: vec![NOMOBJ; 32],
            bodyqueslot: 0,
            initial_health: 100,
            initial_bullets: 50,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            wminfo_next: 0,
            leveltime: 0,
            gametic: 0,
            prndindex: 0,
            rndindex: 0,
            netgame: false,
            deathmatch: 0,
            respawnparm: false,
            respawnmonsters: false,
            fastparm: false,
            nomonsters: false,
            timelimit: 0,
            level_timer: None,
            paused: false,
            usergame: false,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            secretexit: false,
            prev_skill_for_fast: 0,
            turbo_scale: 100,
            ticdup: 1,
            nodraw: false,
            devparm: false,
            solo_net: false,
            skytexture: 0,
            wipe_requested: false,
            pending_draw_sounds: std::cell::Cell::new(0),
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            tmthing: NOMOBJ,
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
            validcount: 1,
            crushchange: false,
            nofit: false,
            in_change_sector: false,
            onground: false,
            slidemo: NOMOBJ,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: 0,
            secondslideline: None,
            tmxmove: 0,
            tmymove: 0,
            intercepts: Vec::new(),
            trace: map::DivLine::default(),
            earlyout: false,
            linetarget: NOMOBJ,
            attackrange: 0,
            shootthing: NOMOBJ,
            shootz: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            la_damage: 0,
            bulletslope: 0,
            usething: NOMOBJ,
            bombspot: NOMOBJ,
            bombsource: NOMOBJ,
            bombdamage: 0,
            strace: map::DivLine::default(),
            t2x: 0,
            t2y: 0,
            sightzstart: 0,
            stopslope: 0,
            sbottomslope: 0,
            viletryx: 0,
            viletryy: 0,
            corpsehit: NOMOBJ,
            soundtarget: NOMOBJ,
            itemrespawnque: [zero_mt; 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            activeceilings: [None; spec::MAXCEILINGS],
            activeplats: [None; spec::MAXPLATS],
            buttons: [None; spec::MAXBUTTONS],
            switchlist: Vec::new(),
            anims: Vec::new(),
            texturetranslation: (0..numtex as i32 + 1).collect(),
            flattranslation: (0..numflats as i32 + 1).collect(),
            scrollers: Vec::new(),
            demoplayback: false,
            demorecording: false,
            demo: None,
            demoname: String::new(),
            record_name: String::new(),
            record_max: 131072,
            singledemo: false,
            timingdemo: false,
            netdemo: false,
            demo_ended: false,
            quit_requested: None,
            turn_carry: 0,
            consistancy: [[0; 128]; 4],
            demosequence: -1,
            pagetic: 0,
            pagename: String::new(),
            advancedemo: false,
            variant: true,
            run: variant::Run::default(),
            input: input::InputState::default(),
            sound: sound::SoundState::default(),
            st: hud::StatusBar::default(),
            hu: hud::Hud::default(),
            am: automap::Automap::default(),
            automapactive: false,
            menu: menu::Menu::default(),
            wi: wi::Inter::default(),
            fin: finale::Finale::default(),
            viewactive: true,
            screenblocks: 9,
            detail_low: false,
            usegamma: 0,
            show_messages: true,
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
        };
        g.init_switch_list();
        g.init_picanims();
        g
    }
}
