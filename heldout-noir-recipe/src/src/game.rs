// The whole game state in one structure (the original's globals).
#![allow(dead_code)]
use crate::defs::*;
use crate::math::*;
use crate::rdata::GfxData;
use crate::tables::*;
use crate::wad::Wad;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundOrigin {
    None,
    Mobj(MobjId),
    Sector(usize),
    /// returning switch: index into button list
    Button(usize),
}

#[derive(Clone, Copy, Default)]
pub struct AnimDef {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(Clone, Default)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

#[derive(Clone, Default)]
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
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

#[derive(Default)]
pub struct Game {
    pub wad: Wad,
    pub iwad_name: String,
    pub mode: GameMode,
    pub version: GameVersion,
    pub mission: GameMission,
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: HashMap<&'static str, String>,
    pub cheat_codes: HashMap<&'static str, Vec<u8>>,
    pub bgflats: HashMap<&'static str, String>,
    pub gfx: GfxData,

    pub level: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<Mover>,
    pub thinkers_dirty: bool,

    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub rng: Rng,

    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub leveltime: i32,
    pub gametic: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub skytexture: i32,
    pub skyflatnum: i32,

    // p_map / p_maputl results
    pub tmthing: Option<MobjId>,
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
    pub linetarget: Option<MobjId>,
    pub attackrange: Fixed,
    pub shootthing: Option<MobjId>,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub la_damage: i32,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub crushchange: bool,
    pub nofit: bool,
    pub bombsource: Option<MobjId>,
    pub bombspot: Option<MobjId>,
    pub bombdamage: i32,
    pub usething: Option<MobjId>,
    pub validcount: i32,
    pub onground: bool,
    pub bulletslope: Fixed,
    pub in_change_sector: bool,
    // slide
    pub slidemo: Option<MobjId>,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    // trace
    pub trace: crate::maputl::Divline,
    pub intercepts: Vec<crate::maputl::Intercept>,
    // sight
    pub sightzstart: Fixed,
    pub st_topslope: Fixed,
    pub st_bottomslope: Fixed,
    pub strace: crate::maputl::Divline,
    pub st2x: Fixed,
    pub st2y: Fixed,
    // enemy
    pub soundtarget: Option<MobjId>,
    pub corpsehit: Option<MobjId>,
    pub vileobj: Option<MobjId>,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // specials
    pub activeceilings: [Option<u32>; 30],
    pub activeplats: [Option<u32>; 30],
    pub buttonlist: [Button; 16],
    pub linespeciallist: Vec<usize>,
    pub anims: Vec<AnimDef>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub switchlist: Vec<i32>,
    pub numswitches: usize,
    pub level_timer: bool,
    pub level_time_count: i32,

    pub itemrespawnque: Vec<MapThing>,
    pub itemrespawntime: Vec<i32>,
    pub iquehead: usize,
    pub iquetail: usize,
    pub bodyque: [Option<MobjId>; 32],
    pub bodyqueslot: usize,
    pub playerstarts: [MapThing; 4],
    pub playerstart_set: [bool; 4],
    pub deathmatchstarts: Vec<MapThing>,

    // game flow
    pub gameaction: GameAction,
    pub gamestate: GameState,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub menuactive: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub nodrawers: bool,
    pub netdemo: bool,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub prev_skill: i32,
    pub gamemap_next_cache: i32,
    pub wipegamestate_force: bool,
    pub sendpause: bool,
    pub sendsave: bool,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_name: String,
    pub demoname: String,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demo_max: usize,
    pub defdemoname: String,
    pub turbodetected: [bool; 4],
    pub precache: bool,
    pub statcopy: bool,
    pub timelimit: i32,
    pub nodeh: bool,
    pub player_msgs_pending: Vec<(usize, String)>,
    pub levelstarttic: i32,
    pub starttime: Clock,
    pub consistancy: Vec<Vec<i16>>,
    pub nomonsters_parm: bool,
    pub savegamedir: String,
    pub exit_requested: Option<i32>,
    pub quit_message: Option<String>,
    pub demo_ended: bool,

    pub input: crate::input::InputState,
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub quit_now: bool,
    pub quit_code: i32,
    pub screenshot_requested: bool,
    pub wipe_pending: bool,
    pub starttime_tics: i32,
    pub maketic: i32,
    pub ticdup: i32,
    pub netcmds: Vec<Vec<TicCmd>>,
    pub shorttics: bool,
    pub solonet: bool,
    pub netdemo_parm: bool,
    pub cheat_state: HashMap<&'static str, crate::cheats::CheatState>,
    pub deh_initial_health: i32,
    pub deh_initial_bullets: i32,
    pub deh_god_health: i32,
    pub deh_idfa_armor: i32,
    pub deh_idfa_armor_class: i32,
    pub devparm: bool,
    pub screen: Vec<u8>,
    pub palette_index: usize,
    pub usegamma: usize,

    // subsystems
    pub snd: crate::sound::SoundState,
    pub ui: crate::ui::Ui,
    pub view: crate::render::RenderState,
}

pub struct Clock(pub std::time::Instant);
impl Default for Clock {
    fn default() -> Self {
        Clock(std::time::Instant::now())
    }
}
impl Clock {
    pub fn elapsed(&self) -> std::time::Duration {
        self.0.elapsed()
    }
}

pub const BACKUPTICS: usize = 128;

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }
    #[inline]
    pub fn info(&self, id: MobjId) -> &MobjInfo {
        &self.mobjinfo[self.mobjs[id as usize].type_]
    }
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        self.rng.p_subrandom()
    }
    pub fn text(&self, key: &str) -> String {
        match self.texts.get(key) {
            Some(s) => s.clone(),
            None => panic!("missing text {}", key),
        }
    }
    pub fn is_commercial(&self) -> bool {
        self.mode == GameMode::Commercial
    }
    pub fn add_thinker(&mut self, t: Thinker) {
        self.thinkers.push(t);
    }
    pub fn add_mover(&mut self, m: Mover) -> u32 {
        let id = self.movers.len() as u32;
        self.movers.push(m);
        self.thinkers.push(Thinker::Mover(id));
        id
    }
    pub fn remove_mover(&mut self, id: u32) {
        self.movers[id as usize] = Mover::Removed;
        self.thinkers_dirty = true;
    }
    pub fn sector_of_point(&self, x: Fixed, y: Fixed) -> usize {
        let ss = crate::maputl::point_in_subsector(&self.level, x, y);
        self.level.subsectors[ss].sector
    }
}
