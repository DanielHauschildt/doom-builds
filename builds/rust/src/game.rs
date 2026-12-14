//! Core game state, G_Ticker, demo playback (spec chapters 01, 04, 12).
#![allow(dead_code)]
use crate::fixed::*;
use crate::level::*;
use crate::tables::*;
use crate::wad::Wad;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
    Indetermined,
}

pub const GS_LEVEL: i32 = 0;
pub const GS_INTERMISSION: i32 = 1;
pub const GS_FINALE: i32 = 2;
pub const GS_DEMOSCREEN: i32 = 3;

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
}

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const SK_BABY: i32 = 0;
pub const SK_EASY: i32 = 1;
pub const SK_MEDIUM: i32 = 2;
pub const SK_HARD: i32 = 3;
pub const SK_NIGHTMARE: i32 = 4;

pub const MAXPLAYERS: usize = 4;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MAXHEALTH: i32 = 100;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 0x38;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_SPECIAL: u8 = 0x80;
pub const BT_SPECIALMASK: u8 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

// weapons
pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8;
pub const NUMWEAPONS: usize = 9;
pub const WP_NOCHANGE: i32 = 10;
pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const NUMAMMO: usize = 4;
pub const AM_NOAMMO: usize = 5;
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];

// mobj flags
pub const MF_SPECIAL: i32 = 0x1;
pub const MF_SOLID: i32 = 0x2;
pub const MF_SHOOTABLE: i32 = 0x4;
pub const MF_NOSECTOR: i32 = 0x8;
pub const MF_NOBLOCKMAP: i32 = 0x10;
pub const MF_AMBUSH: i32 = 0x20;
pub const MF_JUSTHIT: i32 = 0x40;
pub const MF_JUSTATTACKED: i32 = 0x80;
pub const MF_SPAWNCEILING: i32 = 0x100;
pub const MF_NOGRAVITY: i32 = 0x200;
pub const MF_DROPOFF: i32 = 0x400;
pub const MF_PICKUP: i32 = 0x800;
pub const MF_NOCLIP: i32 = 0x1000;
pub const MF_SLIDE: i32 = 0x2000;
pub const MF_FLOAT: i32 = 0x4000;
pub const MF_TELEPORT: i32 = 0x8000;
pub const MF_MISSILE: i32 = 0x10000;
pub const MF_DROPPED: i32 = 0x20000;
pub const MF_SHADOW: i32 = 0x40000;
pub const MF_NOBLOOD: i32 = 0x80000;
pub const MF_CORPSE: i32 = 0x100000;
pub const MF_INFLOAT: i32 = 0x200000;
pub const MF_COUNTKILL: i32 = 0x400000;
pub const MF_COUNTITEM: i32 = 0x800000;
pub const MF_SKULLFLY: i32 = 0x1000000;
pub const MF_NOTDMATCH: i32 = 0x2000000;
pub const MF_TRANSLATION: i32 = 0xC000000;
pub const MF_TRANSSHIFT: i32 = 26;

pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;

#[derive(Clone, Copy, Default, Debug)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp {
    pub state: Option<usize>,
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}

#[derive(Clone, Default, Debug)]
pub struct Player {
    pub mo: Option<usize>,
    pub playerstate: i32,
    pub cmd: TicCmd,
    pub viewz: i32,
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: Option<usize>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
}

#[derive(Clone, Default, Debug)]
pub struct Mobj {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub snext: Option<usize>,
    pub sprev: Option<usize>,
    pub angle: u32,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: Option<usize>,
    pub bprev: Option<usize>,
    pub subsector: usize,
    pub floorz: i32,
    pub ceilingz: i32,
    pub radius: i32,
    pub height: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub validcount: i32,
    pub type_: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<usize>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<usize>,
    pub thinker: usize,
    pub removed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThinkFn {
    Active,
    Null,
    Removed,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct VlDoor {
    pub type_: i32,
    pub sector: usize,
    pub topheight: i32,
    pub speed: i32,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct FloorMove {
    pub type_: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: i32,
    pub speed: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Ceiling {
    pub type_: i32,
    pub sector: usize,
    pub bottomheight: i32,
    pub topheight: i32,
    pub speed: i32,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Plat {
    pub sector: usize,
    pub speed: i32,
    pub low: i32,
    pub high: i32,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
    pub type_: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum TData {
    Cap,
    Mobj(usize),
    Door(VlDoor),
    Floor(FloorMove),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

#[derive(Clone, Copy, Debug)]
pub struct Thinker {
    pub prev: usize,
    pub next: usize,
    pub func: ThinkFn,
    pub data: TData,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: i32,
    pub isaline: bool,
    pub line: usize,
    pub thing: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Button {
    pub line: Option<usize>,
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: Option<usize>, // sector index whose soundorg is used
}

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SoundOrigin {
    None,
    Mobj(usize),
    Sector(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum SoundEvent {
    Start(SoundOrigin, i32),
    Stop(usize),
}

#[derive(Clone, Debug)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<(i32, i32, i32)>, // originx, originy, lump (-1 missing)
}

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct WbStart {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: i32,
    pub plyr: [WbPlayer; 4],
}

pub struct Game {
    pub wad: Wad,
    pub gamemode: GameMode,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub strings: std::collections::HashMap<String, String>,
    pub pars: [[i32; 10]; 4],
    pub cpars: [i32; 32],
    // rng
    pub prndindex: usize,
    pub rndindex: usize,
    // game globals
    pub gametic: i32,
    pub leveltime: i32,
    pub levelstarttic: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub gameskill: i32,
    pub gamestate: i32,
    pub gameaction: GameAction,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub netdemo: bool,
    pub demoplayback: bool,
    pub singledemo: bool,
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playeringame: [bool; 4],
    pub paused: bool,
    pub usergame: bool,
    pub menuactive: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub players: [Player; 4],
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub quit: bool,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub netcmds: [TicCmd; 4],
    // demo
    pub defdemoname: String,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    // level
    pub lv: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    // graphics data used by game logic
    pub textures: Vec<Texture>,
    pub textureheight: Vec<i32>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub firstflat: usize,
    pub numflats: usize,
    // setup
    pub playerstarts: [MapThing; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [Option<usize>; 32],
    pub bodyqueslot: i32,
    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize,
    pub iquetail: usize,
    // specials
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttonlist: [Button; 16],
    pub linespeciallist: Vec<usize>,
    pub anims: Vec<Anim>,
    pub switchlist: Vec<i32>,
    pub level_timer: bool,
    pub level_time_count: i32,
    // tm / map globals
    pub tmthing: usize,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub tmbbox: [i32; 4],
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: Option<usize>,
    pub floatok: bool,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub crushchange: i32,
    pub nofit: i32,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub linetarget: Option<usize>,
    pub shootthing: usize,
    pub shootz: i32,
    pub la_damage: i32,
    pub attackrange: i32,
    pub aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    pub trace: DivLine,
    pub intercepts: Vec<Intercept>,
    pub earlyout: bool,
    pub validcount: i32,
    pub bulletslope: i32,
    pub bestslidefrac: i32,
    pub secondslidefrac: i32,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: usize,
    pub tmxmove: i32,
    pub tmymove: i32,
    pub sightzstart: i32,
    pub strace: DivLine,
    pub t2x: i32,
    pub t2y: i32,
    pub onground: bool,
    pub soundtarget: Option<usize>,
    pub usething: usize,
    pub bombspot: usize,
    pub bombsource: Option<usize>,
    pub bombdamage: i32,
    pub corpsehit: Option<usize>,
    pub vileobj: usize,
    pub viletryx: i32,
    pub viletryy: i32,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy: i32,
    pub wi_count: i32,
    pub sounds: Vec<SoundEvent>,
    pub record_sounds: bool,
    pub ui: crate::ui::UiState,
    pub snd: crate::sound::SoundState,
}

impl Game {
    pub fn new(wad: Wad) -> Game {
        let gamemode = if wad.check_num("MAP01").is_some() {
            GameMode::Commercial
        } else if wad.check_num("E4M1").is_some() {
            GameMode::Retail
        } else if wad.check_num("E3M1").is_some() {
            GameMode::Registered
        } else if wad.check_num("E1M1").is_some() {
            GameMode::Shareware
        } else {
            GameMode::Indetermined
        };
        let mut g = Game {
            wad,
            gamemode,
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            strings: Default::default(),
            pars: [
                [0; 10],
                [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
                [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
                [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
            ],
            cpars: [
                30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240,
                150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
            ],
            prndindex: 0,
            rndindex: 0,
            gametic: 0,
            leveltime: 0,
            levelstarttic: 0,
            gameepisode: 1,
            gamemap: 1,
            gameskill: 0,
            gamestate: GS_DEMOSCREEN,
            gameaction: GameAction::Nothing,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            deathmatch: 0,
            netgame: false,
            netdemo: false,
            demoplayback: false,
            singledemo: false,
            consoleplayer: 0,
            displayplayer: 0,
            playeringame: [true, false, false, false],
            paused: false,
            usergame: false,
            menuactive: false,
            viewactive: true,
            automapactive: false,
            players: Default::default(),
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            secretexit: false,
            wminfo: Default::default(),
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            quit: false,
            skytexture: 0,
            skyflatnum: 0,
            netcmds: [TicCmd::default(); 4],
            defdemoname: String::new(),
            demobuffer: Vec::new(),
            demo_p: 0,
            lv: Level::default(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            textures: Vec::new(),
            textureheight: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            firstflat: 0,
            numflats: 0,
            playerstarts: [MapThing::default(); 4],
            deathmatchstarts: Vec::new(),
            bodyque: [None; 32],
            bodyqueslot: 0,
            itemrespawnque: [MapThing::default(); 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttonlist: [Button::default(); 16],
            linespeciallist: Vec::new(),
            anims: Vec::new(),
            switchlist: Vec::new(),
            level_timer: false,
            level_time_count: 0,
            tmthing: 0,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            floatok: false,
            spechit: Vec::new(),
            numspechit: 0,
            crushchange: 0,
            nofit: 0,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            linetarget: None,
            shootthing: 0,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            trace: DivLine::default(),
            intercepts: Vec::new(),
            earlyout: false,
            validcount: 1,
            bulletslope: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            slidemo: 0,
            tmxmove: 0,
            tmymove: 0,
            sightzstart: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            onground: false,
            soundtarget: None,
            usething: 0,
            bombspot: 0,
            bombsource: None,
            bombdamage: 0,
            corpsehit: None,
            vileobj: 0,
            viletryx: 0,
            viletryy: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: 0,
            wi_count: 0,
            sounds: Vec::new(),
            record_sounds: false,
            ui: Default::default(),
            snd: Default::default(),
        };
        g.init_strings();
        g.apply_dehacked();
        g.init_data();
        g.init_switch_list();
        g.init_pic_anims();
        g
    }

    // ---------------- RNG ----------------
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex]
    }
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex]
    }
    /// (P_Random() - P_Random()), left first
    #[inline]
    pub fn p_random_diff(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }

    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        if self.record_sounds {
            self.sounds.push(SoundEvent::Start(origin, sfx));
        }
        self.s_start_sound(origin, sfx);
    }
    pub fn start_sound_mo(&mut self, mo: usize, sfx: i32) {
        self.start_sound(SoundOrigin::Mobj(mo), sfx)
    }
    pub fn stop_sound(&mut self, mo: usize) {
        if self.record_sounds {
            self.sounds.push(SoundEvent::Stop(mo));
        }
        self.s_stop_sound(SoundOrigin::Mobj(mo));
    }

    // ---------------- game flow ----------------
    pub fn g_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        let mut skill = skill;
        let mut episode = episode;
        let mut map = map;
        if self.paused {
            self.paused = false;
        }
        if skill > SK_NIGHTMARE {
            skill = SK_NIGHTMARE;
        }
        if episode < 1 {
            episode = 1;
        }
        match self.gamemode {
            GameMode::Retail => episode = episode.min(4),
            GameMode::Shareware => episode = episode.min(1),
            _ => episode = episode.min(3),
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.gamemode != GameMode::Commercial {
            map = 9;
        }
        self.rndindex = 0;
        self.prndindex = 0;
        self.respawnmonsters = skill == SK_NIGHTMARE || self.respawnparm;
        if self.fastparm || (skill == SK_NIGHTMARE && self.gameskill != SK_NIGHTMARE) {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics >>= 1;
            }
            self.mobjinfo[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != SK_NIGHTMARE && self.gameskill == SK_NIGHTMARE {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics <<= 1;
            }
            self.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = PST_REBORN;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.skytexture = if self.gamemode == GameMode::Commercial {
            self.texture_num(if map < 12 {
                "SKY1"
            } else if map < 21 {
                "SKY2"
            } else {
                "SKY3"
            })
        } else {
            self.texture_num(&format!("SKY{}", episode))
        };
        self.g_do_load_level();
    }

    pub fn g_do_load_level(&mut self) {
        self.skyflatnum = self.flat_num("F_SKY1");
        // DOS v1.9 (chapter 13): sky only set in G_InitNew; nothing here
        self.levelstarttic = self.gametic;
        if self.ui.wipegamestate == GS_LEVEL {
            self.ui.wipegamestate = -1;
        }
        self.gamestate = GS_LEVEL;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        self.p_setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
    }

    pub fn g_player_reborn(&mut self, pn: usize) {
        let p = &self.players[pn];
        let frags = p.frags;
        let (k, it, s) = (p.killcount, p.itemcount, p.secretcount);
        let mut np = Player::default();
        np.frags = frags;
        np.killcount = k;
        np.itemcount = it;
        np.secretcount = s;
        np.usedown = true;
        np.attackdown = true;
        np.playerstate = PST_LIVE;
        np.health = MAXHEALTH;
        np.readyweapon = WP_PISTOL;
        np.pendingweapon = WP_PISTOL;
        np.weaponowned[WP_FIST as usize] = true;
        np.weaponowned[WP_PISTOL as usize] = true;
        np.ammo[AM_CLIP] = 50;
        np.maxammo = MAXAMMO;
        self.players[pn] = np;
    }

    pub fn g_player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; 6];
        p.cards = [false; 6];
        if let Some(mo) = p.mo {
            self.mobjs[mo].flags &= !MF_SHADOW;
        }
        let p = &mut self.players[pn];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
    }

    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == GameMode::Commercial && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    pub fn g_do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.g_player_finish_level(i);
            }
        }
        self.automapactive = false;
        if self.gamemode != GameMode::Commercial {
            if self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for i in 0..MAXPLAYERS {
                    self.players[i].didsecret = true;
                }
            }
        }
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = self.gamemap - 1;
        if self.gamemode == GameMode::Commercial {
            if self.secretexit {
                if self.gamemap == 15 {
                    w.next = 30;
                }
                if self.gamemap == 31 {
                    w.next = 31;
                }
            } else if self.gamemap == 31 || self.gamemap == 32 {
                w.next = 15;
            } else {
                w.next = self.gamemap;
            }
        } else if self.secretexit {
            w.next = 8;
        } else if self.gamemap == 9 {
            w.next = match self.gameepisode {
                1 => 3,
                2 => 5,
                3 => 6,
                _ => 2,
            };
        } else {
            w.next = self.gamemap;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.maxfrags = 0;
        w.partime = if self.gamemode == GameMode::Commercial {
            35 * self.cpars[(self.gamemap - 1).clamp(0, 31) as usize]
        } else if self.gameepisode >= 1 && self.gameepisode <= 3 {
            35 * self.pars[self.gameepisode as usize][self.gamemap as usize]
        } else {
            0
        };
        w.pnum = self.consoleplayer as i32;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer {
                in_: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
                score: 0,
            };
        }
        self.gamestate = GS_INTERMISSION;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    pub fn g_world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.gamemode == GameMode::Commercial {
            let m = self.gamemap;
            if ((m == 15 || m == 31) && self.secretexit) || m == 6 || m == 11 || m == 20 || m == 30 {
                self.f_start_finale();
            }
        }
    }

    pub fn g_do_world_done(&mut self) {
        self.gamestate = GS_LEVEL;
        self.gamemap = self.wminfo.next + 1;
        self.g_do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    pub fn g_do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[pn].mo {
            self.mobjs[mo].player = None;
        }
        if self.deathmatch != 0 {
            self.g_deathmatch_spawn_player(pn);
            return;
        }
        let ps = self.playerstarts[pn];
        if self.g_check_spot(pn, &ps) {
            self.p_spawn_player(&ps);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mut st = self.playerstarts[i];
            if self.g_check_spot(pn, &st) {
                st.type_ = pn as i16 + 1;
                self.playerstarts[i].type_ = pn as i16 + 1;
                let st2 = self.playerstarts[i];
                self.p_spawn_player(&st2);
                self.playerstarts[i].type_ = i as i16 + 1;
                return;
            }
        }
        let ps = self.playerstarts[pn];
        self.p_spawn_player(&ps);
    }

    pub fn g_check_spot(&mut self, pn: usize, mt: &MapThing) -> bool {
        if self.players[pn].mo.is_none() {
            for i in 0..pn {
                if let Some(mo) = self.players[i].mo {
                    if self.mobjs[mo].x == (mt.x as i32) << 16 && self.mobjs[mo].y == (mt.y as i32) << 16 {
                        return false;
                    }
                }
            }
            return true;
        }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let pmo = self.players[pn].mo.unwrap();
        if !self.p_check_position(pmo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            if let Some(b) = self.bodyque[(self.bodyqueslot % 32) as usize] {
                self.p_remove_mobj(b);
            }
        }
        self.bodyque[(self.bodyqueslot % 32) as usize] = Some(pmo);
        self.bodyqueslot += 1;
        let ss = self.lv.point_in_subsector(x, y);
        let an = (ANG45.wrapping_mul((mt.angle as i32 / 45) as u32) >> ANGLETOFINESHIFT) as usize;
        let fz = self.lv.sectors[self.lv.subsectors[ss].sector].floorheight;
        let mo = self.p_spawn_mobj(
            x.wrapping_add(20i32.wrapping_mul(finecosine(an))),
            y.wrapping_add(20i32.wrapping_mul(finesine(an))),
            fz,
            MT_TFOG,
        );
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound_mo(mo, sfx_telept);
        }
        true
    }

    pub fn g_deathmatch_spawn_player(&mut self, pn: usize) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            panic!("Only {} deathmatch spots, 4 required", selections);
        }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % selections;
            let st = self.deathmatchstarts[i];
            if self.g_check_spot(pn, &st) {
                self.deathmatchstarts[i].type_ = pn as i16 + 1;
                let st = self.deathmatchstarts[i];
                self.p_spawn_player(&st);
                return;
            }
        }
        let ps = self.playerstarts[pn];
        self.p_spawn_player(&ps);
    }

    // ---------------- demos ----------------
    pub fn g_defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn g_do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.defdemoname.clone();
        let data = if let Some(n) = self.wad.check_num(&name) {
            self.wad.data(n).to_vec()
        } else {
            std::fs::read(&name).unwrap_or_else(|_| panic!("demo {} not found", name))
        };
        self.demobuffer = data;
        let d = &self.demobuffer;
        let ver = d[0];
        if ver != 109 && ver != 110 {
            eprintln!("Demo is from a different game version! ({})", ver);
            return;
        }
        let skill = d[1] as i32;
        let episode = d[2] as i32;
        let map = d[3] as i32;
        self.deathmatch = d[4] as i32;
        self.respawnparm = d[5] != 0;
        self.fastparm = d[6] != 0;
        self.nomonsters = d[7] != 0;
        self.consoleplayer = d[8] as usize;
        for i in 0..4 {
            self.playeringame[i] = d[9 + i] != 0;
        }
        self.demo_p = 13;
        if self.playeringame[1] {
            self.netgame = true;
            self.netdemo = true;
        }
        self.g_init_new(skill, episode, map);
        self.usergame = false;
        self.demoplayback = true;
    }

    /// returns false if the demo ended
    fn g_read_demo_ticcmd(&mut self, pn: usize) -> bool {
        if self.demo_p >= self.demobuffer.len() || self.demobuffer[self.demo_p] == 0x80 {
            self.g_check_demo_status();
            return false;
        }
        let d = &self.demobuffer;
        let p = self.demo_p;
        let get = |i: usize| if p + i < d.len() { d[p + i] } else { 0 };
        let cmd = &mut self.players[pn].cmd;
        cmd.forwardmove = get(0) as i8;
        cmd.sidemove = get(1) as i8;
        cmd.angleturn = ((get(2) as u16) << 8) as i16;
        cmd.buttons = get(3);
        self.demo_p += 4;
        true
    }

    pub fn g_check_demo_status(&mut self) -> bool {
        if self.demoplayback {
            if self.singledemo {
                self.quit = true;
                return true;
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.d_advance_demo();
            return true;
        }
        false
    }

    pub fn d_advance_demo(&mut self) {
        // attract loop not needed for -playdemo; quit
        self.quit = true;
    }

    // ---------------- ticker ----------------
    pub fn g_ticker(&mut self) {
        if let Ok(v) = std::env::var("RNDSHIFT") {
            let p: Vec<i64> = v.split(',').map(|x| x.parse().unwrap()).collect();
            if p[0] == self.gametic as i64 {
                self.rndindex = ((self.rndindex as i64 + p[1]).rem_euclid(256)) as usize;
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.g_do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.g_do_load_level(),
                GameAction::NewGame => self.g_do_new_game(),
                GameAction::PlayDemo => self.g_do_play_demo(),
                GameAction::Completed => self.g_do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.g_do_world_done(),
                _ => self.gameaction = GameAction::Nothing,
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let consist = self.players[i].cmd.consistancy;
                let chat = self.players[i].cmd.chatchar;
                self.players[i].cmd = self.netcmds[i];
                if self.demoplayback {
                    self.players[i].cmd.consistancy = consist;
                    self.players[i].cmd.chatchar = chat;
                    if !self.g_read_demo_ticcmd(i) {
                        if self.quit {
                            return;
                        }
                    }
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                match self.players[i].cmd.buttons & BT_SPECIALMASK {
                    BTS_PAUSE => self.paused = !self.paused,
                    BTS_SAVEGAME => { /* savegames not implemented */ }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GS_LEVEL => {
                self.p_ticker();
                self.st_ticker();
                self.hu_ticker();
            }
            GS_INTERMISSION => self.wi_ticker(),
            GS_FINALE => self.f_ticker(),
            _ => {}
        }
    }

    pub fn g_do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame[1] = false;
        self.playeringame[2] = false;
        self.playeringame[3] = false;
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.g_init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    pub fn g_defered_init_new(&mut self, skill: i32, ep: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = ep;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.p_player_think(i);
            }
        }
        self.p_run_thinkers();
        self.p_update_specials();
        self.p_respawn_specials();
        self.leveltime += 1;
    }
}
